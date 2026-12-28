// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Explicit seam contacts and smoothing over caller-selected edges.
//!
//! Vertex IDs always refer to the original input. Positions alone never create a link.
//! See the `bounded` example for a complete transfer between split vertices.

use contour_math::{norm, scale, sub, Vec3};
use rayon::prelude::*;
use std::fmt;

const MIN_PARALLEL_ROWS: usize = 512;
const MIN_ROWS_PER_TASK: usize = 256;

/// A caller-supplied boundary pair within the contact radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Original vertex indices in the order supplied.
    pub vertices: (usize, usize),
    /// Euclidean distance in the units of the input positions.
    pub distance: f64,
}

/// Invalid input to a bounded geometry operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A pair or edge refers to a vertex outside the input.
    Vertex(usize),
    /// An eligible endpoint has a nonfinite position.
    Position(usize),
    /// The contact distance is negative or nonfinite.
    Distance,
    /// An equality link would move a fixed vertex.
    FixedSeam(usize),
    /// Strength must be finite and in the closed interval from zero to one.
    Strength,
    /// The channel count is zero or the buffer does not contain one row per vertex.
    Layout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vertex(v) => write!(f, "vertex {v} is outside the input"),
            Self::Position(v) => write!(f, "vertex {v} has a nonfinite coordinate"),
            Self::Distance => f.write_str("contact distance must be finite and nonnegative"),
            Self::FixedSeam(v) => write!(f, "fixed vertex {v} cannot be part of a seam link"),
            Self::Strength => f.write_str("strength must be finite and between zero and one"),
            Self::Layout => f.write_str("expected a positive channel count and one complete row per vertex"),
        }
    }
}

impl std::error::Error for Error {}

fn endpoints((a, b): (usize, usize), count: usize) -> Result<(), Error> {
    for v in [a, b] {
        if v >= count {
            return Err(Error::Vertex(v));
        }
    }
    Ok(())
}

fn contact_distance(mut delta: Vec3) -> f64 {
    // Add the largest square last so axis order cannot change the sum.
    for i in 0..2 {
        if delta[i].abs() > delta[2].abs() {
            delta.swap(i, 2);
        }
    }
    let largest = delta[2].abs();
    if largest == 0. {
        return 0.;
    }
    // Rescale by an exact power of two only when squaring risks underflow or overflow.
    if largest < f64::MIN_POSITIVE.sqrt() {
        return norm(scale(delta, 1. / f64::MIN_POSITIVE)) * f64::MIN_POSITIVE;
    }
    let distance = norm(delta);
    if distance.is_infinite() {
        return norm(scale(delta, f64::MIN_POSITIVE)) / f64::MIN_POSITIVE;
    }
    distance
}

/// Measure candidate boundary pairs without changing any weights.
///
/// Supply positions and `distance` in the same units (metres for metre-space meshes).
/// `eligible` decides whether a pair may cross the caller's region or component barriers.
/// The cutoff includes equality with the computed distance, with no added tolerance.
/// Axis permutations give the same distance. Zero accepts only coincident positions.
/// Self-pairs are ignored.
/// Results retain candidate order, orientation and duplicates. Review them before passing
/// approved links to [`Stencil::new`]. No other vertices are considered.
///
/// Returns an error for invalid indices, an invalid cutoff or nonfinite eligible positions.
pub fn contacts(
    positions: &[Vec3],
    candidates: &[(usize, usize)],
    distance: f64,
    eligible: impl Fn(usize, usize) -> bool,
) -> Result<Vec<Contact>, Error> {
    if !distance.is_finite() || distance < 0. {
        return Err(Error::Distance);
    }
    let mut hits = Vec::new();
    for &(a, b) in candidates {
        endpoints((a, b), positions.len())?;
        if a == b || !eligible(a, b) {
            continue;
        }
        for v in [a, b] {
            if !positions[v].iter().all(|c| c.is_finite()) {
                return Err(Error::Position(v));
            }
        }
        let gap = contact_distance(sub(positions[a], positions[b]));
        if gap <= distance {
            hits.push(Contact { vertices: (a, b), distance: gap });
        }
    }
    Ok(hits)
}

/// Reusable, undirected adjacency over explicit vertex IDs. Rebuild when edges, seam
/// approvals or edit flags change. The stencil has no dependency on the number of channels.
#[derive(Debug)]
pub struct Stencil {
    vertices: usize,
    // (representative, other member), sorted by representative then original vertex.
    splits: Vec<(usize, usize)>,
    rows: Vec<Row>,
    neighbours: Vec<usize>,
}

#[derive(Debug)]
struct Row {
    vertex: usize,
    neighbours: std::ops::Range<usize>,
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while i != parent[i] {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

impl Stencil {
    /// Build a graph from allowed ordinary `edges` and approved `seams`.
    ///
    /// The flag count defines the vertex count. Fixed vertices (`false`) contribute their
    /// unchanged values across ordinary edges. Omit an edge to make a no-flow boundary.
    /// Seam links identify editable vertices as one point, transitively. Approve only links
    /// whose entire connected group may share a value. Fixed seam endpoints are rejected.
    /// Self-edges and duplicate connections have no effect. Point and neighbour order follow
    /// the smallest original vertex index in each group, regardless of input edge order.
    pub fn new(editable: &[bool], edges: &[(usize, usize)], seams: &[(usize, usize)]) -> Result<Self, Error> {
        let vertices = editable.len();
        let mut parent: Vec<_> = (0..vertices).collect();
        for &(a, b) in seams {
            endpoints((a, b), vertices)?;
            if a == b {
                continue;
            }
            for v in [a, b] {
                if !editable[v] {
                    return Err(Error::FixedSeam(v));
                }
            }
            let a = root(&mut parent, a);
            let b = root(&mut parent, b);
            parent[a.max(b)] = a.min(b);
        }
        let mut splits = Vec::new();
        // Each parent precedes its children, so one forward pass resolves every chain.
        for v in 0..vertices {
            if parent[v] != v {
                parent[v] = parent[parent[v]];
                splits.push((parent[v], v));
            }
        }
        splits.sort_unstable();
        let mut links = Vec::new();
        for &(a, b) in edges {
            endpoints((a, b), vertices)?;
            let (a, b) = (parent[a], parent[b]);
            if a != b {
                if editable[a] {
                    links.push((a, b));
                }
                if editable[b] {
                    links.push((b, a));
                }
            }
        }
        links.sort_unstable();
        links.dedup();
        let mut rows = Vec::new();
        let mut neighbours = Vec::with_capacity(links.len());
        for group in links.chunk_by(|a, b| a.0 == b.0) {
            let start = neighbours.len();
            neighbours.extend(group.iter().map(|&(_, v)| v));
            rows.push(Row { vertex: group[0].0, neighbours: start..neighbours.len() });
        }
        Ok(Self { vertices, splits, rows, neighbours })
    }

    /// Smooth vertex-major scalar channels in place. Supply `channels` finite values per
    /// vertex with finite intermediate sums. Channel IDs must mean the same thing on every row.
    /// Sparse callers can process disjoint blocks of channel IDs, treating missing entries as zero.
    /// No channel is discarded, clamped or normalized.
    ///
    /// Zero iterations or zero strength leave every bit untouched. Otherwise first average each
    /// approved seam group in vertex order. This enforces equality even at partial strength.
    /// Each iteration blends the previous value with the mean of distinct neighbouring points,
    /// using `strength` as the fraction of that mean. All rows read the same previous iteration.
    /// Fixed vertices and isolated vertices outside seams are never written.
    ///
    /// Invalid strength or layout returns an error before any write. Scratch space is one
    /// channel block per editable point with neighbours, reused across iterations.
    pub fn smooth(&self, values: &mut [f64], channels: usize, iterations: usize, strength: f64) -> Result<(), Error> {
        if channels == 0 || self.vertices.checked_mul(channels) != Some(values.len()) {
            return Err(Error::Layout);
        }
        if !(0.0..=1.0).contains(&strength) {
            return Err(Error::Strength);
        }
        if iterations == 0 || strength == 0. {
            return Ok(());
        }
        let range = |v: usize| v * channels..(v + 1) * channels;
        for group in self.splits.chunk_by(|a, b| a.0 == b.0) {
            let start = group[0].0 * channels;
            for &(_, v) in group {
                for k in 0..channels {
                    values[start + k] += values[v * channels + k];
                }
            }
            for value in &mut values[start..start + channels] {
                *value /= (group.len() + 1) as f64;
            }
        }
        if !self.rows.is_empty() {
            let mut next = vec![0.; self.rows.len() * channels];
            for _ in 0..iterations {
                let step = |(row, out): (&Row, &mut [f64])| {
                    out.fill(0.);
                    for &v in &self.neighbours[row.neighbours.clone()] {
                        for (sum, &value) in out.iter_mut().zip(&values[range(v)]) {
                            *sum += value;
                        }
                    }
                    for (sum, &old) in out.iter_mut().zip(&values[range(row.vertex)]) {
                        *sum = (1. - strength) * old + strength * (*sum / row.neighbours.len() as f64);
                    }
                };
                if self.rows.len() < MIN_PARALLEL_ROWS {
                    self.rows.iter().zip(next.chunks_exact_mut(channels)).for_each(step);
                } else {
                    self.rows
                        .par_iter()
                        .zip(next.par_chunks_exact_mut(channels))
                        .with_min_len(MIN_ROWS_PER_TASK)
                        .for_each(step);
                }
                for (row, data) in self.rows.iter().zip(next.chunks_exact(channels)) {
                    values[range(row.vertex)].copy_from_slice(data);
                }
            }
        }
        for &(root, v) in &self.splits {
            values.copy_within(range(root), v * channels);
        }
        Ok(())
    }
}
