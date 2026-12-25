// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use fx_hash::FxMap;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::Vec3;

#[derive(PartialEq)]
struct Reached(f64, usize);

impl Eq for Reached {}

impl Ord for Reached {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.total_cmp(&self.0).then(other.1.cmp(&self.1))
    }
}

impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A fixed surface and reusable shortest-path search for repeated brush samples.
/// Rebuild when positions or indices change. Split vertices at the same position
/// share a point. Edge lengths are measured in the supplied coordinate system.
///
/// ```
/// use contour_sculpt::Brush;
/// let mut brush = Brush::new(&[[0.,0.,0.], [1.,0.,0.], [0.,1.,0.]], &[0,1,2]);
/// assert_eq!(brush.sample(0, 0.5), &[(0, 1.0)]);
/// assert_eq!(brush.sample(2, 0.5), &[(2, 1.0)]);
/// ```
pub struct Brush {
    point_of: Vec<usize>,
    first: Vec<usize>,
    twin: Vec<usize>,
    starts: Vec<usize>,
    edges: Vec<(usize, f64)>,
    best: Vec<f64>,
    queue: BinaryHeap<Reached>,
    hits: Vec<(usize, f64)>,
}

impl Brush {
    /// Build from positions and a flat list of triangle indices. Ignore an incomplete trailing triangle.
    ///
    /// # Panics
    /// Panics if a triangle refers to a missing position.
    pub fn new(positions: &[Vec3], indices: &[u32]) -> Self {
        let mut points = FxMap::default();
        points.reserve(positions.len());
        let mut point_of = Vec::with_capacity(positions.len());
        let mut first = Vec::new();
        let mut twin = Vec::with_capacity(positions.len());
        for (v, &p) in positions.iter().enumerate() {
            let id = *points.entry(contour_math::point_key(p)).or_insert_with(|| {
                first.push(usize::MAX);
                first.len() - 1
            });
            point_of.push(id);
            twin.push(std::mem::replace(&mut first[id], v));
        }
        let count = first.len();
        drop(points);
        let pairs = indices
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|t| {
                let [a, b, c] = t.map(|v| point_of[v as usize]);
                [(a, b), (b, c), (c, a)]
            })
            .filter(|(a, b)| a != b);
        let mut starts = vec![0usize; count + 1];
        for (a, b) in pairs.clone() {
            starts[a + 1] += 1;
            starts[b + 1] += 1;
        }
        for i in 0..count {
            starts[i + 1] += starts[i];
        }
        let mut edges = vec![(0, 0.0); starts[count]];
        let mut next = starts[..count].to_vec();
        for (a, b) in pairs {
            let length = contour_math::norm(contour_math::sub(positions[first[a]], positions[first[b]]));
            edges[next[a]] = (b, length);
            edges[next[b]] = (a, length);
            next[a] += 1;
            next[b] += 1;
        }
        Self {
            point_of,
            first,
            twin,
            starts,
            edges,
            best: vec![f64::INFINITY; count],
            queue: BinaryHeap::new(),
            hits: Vec::new(),
        }
    }

    /// Return vertices within the inclusive edge distance, sorted by original vertex index.
    /// A zero radius selects the centre and its twins. An invalid centre, negative radius or
    /// NaN radius gives no hits. Infinite radius selects the connected component.
    /// The next sample reuses the result buffer.
    pub fn sample(&mut self, centre: usize, radius: f64) -> &[(usize, f64)] {
        self.hits.clear();
        let Some(&start) = self.point_of.get(centre) else { return &[] };
        if radius < 0. || radius.is_nan() {
            return &[];
        }
        self.best[start] = 0.;
        self.queue.push(Reached(0., start));
        while let Some(Reached(d, p)) = self.queue.pop() {
            if d > self.best[p] {
                continue;
            }
            let amount = contour_falloff::ease(if radius > 0. { d / radius } else { 0. });
            let mut v = self.first[p];
            while v != usize::MAX {
                self.hits.push((v, amount));
                v = self.twin[v];
            }
            for &(q, length) in &self.edges[self.starts[p]..self.starts[p + 1]] {
                let further = d + length;
                if further < self.best[q] && further <= radius {
                    self.best[q] = further;
                    self.queue.push(Reached(further, q));
                }
            }
        }
        for &(v, _) in &self.hits {
            self.best[self.point_of[v]] = f64::INFINITY;
        }
        self.hits.sort_unstable_by_key(|h| h.0);
        &self.hits
    }
}

/// Compute a single brush stroke with the same edge distances and easing as [`Brush::sample`].
/// For repeated strokes on a fixed surface, reuse a [`Brush`].
///
/// # Panics
/// Panics if a triangle refers to a missing position.
pub fn falloff(positions: &[Vec3], indices: &[u32], centre: usize, radius: f64) -> Vec<(usize, f64)> {
    if centre >= positions.len() || radius < 0. || radius.is_nan() {
        return Vec::new();
    }
    let mut brush = Brush::new(positions, indices);
    brush.sample(centre, radius);
    brush.hits
}
