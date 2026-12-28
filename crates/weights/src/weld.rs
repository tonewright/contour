// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Weld mesh pieces by position, then fill, transfer or smooth weights on the resulting graph.

use std::collections::VecDeque;
use std::sync::OnceLock;

use contour_math::triangles::{Bounds, Triangles};
use contour_math::{add, dot, scale, sub, unit, Vec3};
use fx_hash::FxMap;
use rayon::prelude::*;

use crate::influence::{blended, W};
use crate::Weighted;

pub use contour_math::weld::{near_key, Key};

/// A projected triangle and its barycentric weights, or `None` if the projection failed.
pub type Lies = Option<([usize; 3], [f64; 3])>;

/// Round to 1e-6 input units before welding to reduce differences from separate transforms.
pub fn placed(points: &[Vec3]) -> Vec<Vec3> {
    points.iter().map(|p| p.map(|x| (x * 1e6).round() / 1e6)).collect()
}

/// Welded topology with vertex-to-point mappings, adjacency lists and connected components.
pub struct Shape {
    pub(crate) node: Vec<Vec<usize>>,
    pub(crate) members: Vec<Vec<(usize, usize)>>,
    pub(crate) next: Vec<Vec<usize>>,
    pub(crate) tris: Vec<[usize; 3]>,
    pub(crate) touching: Vec<Vec<u32>>,
    pub(crate) groups: Vec<Vec<usize>>,
    pub(crate) group: Vec<usize>,
    indices: Vec<Vec<u32>>,
}

impl Shape {
    /// Weld `pieces` using [`near_key`] and return the topology and key-to-point map.
    /// Points are numbered on first encounter. Map iteration order is unspecified.
    pub fn of(pieces: &[Weighted]) -> (Shape, FxMap<Key, usize>) {
        let (mut keys, mut node, mut members): (FxMap<Key, usize>, Vec<_>, Vec<Vec<_>>) = Default::default();
        for (k, p) in pieces.iter().enumerate() {
            let mut of = Vec::with_capacity(p.positions.len());
            for (v, &at) in p.positions.iter().enumerate() {
                let n = *keys.entry(near_key(at)).or_insert_with(|| {
                    members.push(Vec::new());
                    members.len() - 1
                });
                members[n].push((k, v));
                of.push(n);
            }
            node.push(of);
        }
        let (mut next, mut tris, mut touching): (Vec<Vec<usize>>, Vec<_>, Vec<Vec<u32>>) =
            (vec![Vec::new(); members.len()], Vec::new(), vec![Vec::new(); members.len()]);
        for (k, p) in pieces.iter().enumerate() {
            for t in p.indices.as_chunks::<3>().0 {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let (a, b) = (node[k][a as usize], node[k][b as usize]);
                    if a != b && !next[a].contains(&b) {
                        next[a].push(b);
                        next[b].push(a);
                    }
                }
                let tri = [0, 1, 2].map(|i| node[k][t[i] as usize]);
                for n in tri {
                    touching[n].push(tris.len() as u32);
                }
                tris.push(tri);
            }
        }
        let groups = joined(&next);
        let mut group = vec![0; members.len()];
        for (g, of) in groups.iter().enumerate() {
            for &n in of {
                group[n] = g;
            }
        }
        let indices = pieces.iter().map(|p| p.indices.to_vec()).collect();
        (Shape { node, members, next, tris, touching, groups, group, indices }, keys)
    }

    /// Check vertex counts and triangle indices. Check weld membership separately after moving vertices.
    pub fn fits(&self, pieces: &[Weighted]) -> bool {
        self.node.len() == pieces.len()
            && pieces
                .iter()
                .zip(&self.node)
                .zip(&self.indices)
                .all(|((p, node), indices)| p.positions.len() == node.len() && p.indices == indices.as_slice())
    }

    /// Position of the first vertex mapped to point `n`.
    pub fn at(&self, pieces: &[Weighted], n: usize) -> Vec3 {
        let (k, v) = self.members[n][0];
        pieces[k].positions[v]
    }

    /// Unit sum of all normals at point `n`, or zero if the sum vanishes.
    pub fn normal(&self, pieces: &[Weighted], n: usize) -> Vec3 {
        let sum = self.members[n]
            .iter()
            .fold([0.0; 3], |s, &(k, v)| add(s, pieces[k].normals.get(v).copied().unwrap_or([0.0; 3])));
        unit(sum).unwrap_or([0.0; 3])
    }

    /// Number of input mesh pieces.
    pub fn pieces(&self) -> usize {
        self.node.len()
    }

    /// Number of welded points.
    pub fn points(&self) -> usize {
        self.members.len()
    }

    /// Point ID for each vertex of piece `k`.
    pub fn node(&self, k: usize) -> &[usize] {
        &self.node[k]
    }

    /// Pairs of piece and vertex indices at point `n`.
    pub fn members(&self, n: usize) -> &[(usize, usize)] {
        &self.members[n]
    }

    /// Point IDs adjacent to point `n`.
    pub fn next(&self, n: usize) -> &[usize] {
        &self.next[n]
    }

    /// Triangle corners as point IDs.
    pub fn tris(&self) -> &[[usize; 3]] {
        &self.tris
    }

    /// Connected components, each listed by point ID.
    pub fn groups(&self) -> &[Vec<usize>] {
        &self.groups
    }

    /// Connected component ID of point `n`.
    pub fn group(&self, n: usize) -> usize {
        self.group[n]
    }
}

fn joined(next: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; next.len()];
    let mut out = Vec::new();
    for start in 0..next.len() {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut stack, mut group) = (vec![start], Vec::new());
        while let Some(n) = stack.pop() {
            group.push(n);
            for &m in &next[n] {
                if !seen[m] {
                    seen[m] = true;
                    stack.push(m);
                }
            }
        }
        out.push(group);
    }
    out
}

// Below this threshold, scheduling a parallel fill can cost more than updating the points.
const CHUNK: usize = 4096;
const FILL_SMOOTHING_PASSES: usize = 50;

/// Propagate weights from fixed neighbours into `inside`, then smooth for 50 iterations.
/// For the same result as a full fill, include every free point reachable from `inside`
/// without crossing a fixed point.
pub fn fill(shape: &Shape, cur: &mut [W], fixed: &[bool], inside: &[usize]) {
    if inside.is_empty() {
        return;
    }
    let mut reached = vec![true; cur.len()];
    for &n in inside {
        reached[n] = false;
    }
    let mut seeds: Vec<usize> =
        inside.iter().flat_map(|&n| shape.next[n].iter().copied()).filter(|&m| fixed[m]).collect();
    seeds.sort_unstable();
    seeds.dedup();
    let mut queue: VecDeque<usize> = seeds.into();
    while let Some(n) = queue.pop_front() {
        for &m in &shape.next[n] {
            if !reached[m] {
                reached[m] = true;
                cur[m] = cur[n];
                queue.push_back(m);
            }
        }
    }
    let free: Vec<usize> = inside.iter().copied().filter(|&n| !shape.next[n].is_empty()).collect();
    let mut next: Vec<W> = vec![W::default(); free.len()];
    for _ in 0..FILL_SMOOTHING_PASSES {
        let seen = &*cur;
        next.par_iter_mut()
            .zip(&free)
            .with_min_len(CHUNK)
            .for_each(|(w, &n)| *w = blended(shape.next[n].iter().flat_map(|&m| seen[m].get().iter().copied())));
        for (&n, &w) in free.iter().zip(&next) {
            cur[n] = w;
        }
    }
}

/// Return moved points and points within `reach` of an affected triangle.
/// /// Check both the old and new triangle positions and any removed triangles in `gone`.
pub fn stale(shape: &Shape, at: &[Vec3], was: &[Vec3], moved: &[usize], gone: &[[Vec3; 3]], reach: f64) -> Vec<usize> {
    let mut seen = vec![false; shape.tris.len()];
    let mut corners: Vec<[Vec3; 3]> = gone.to_vec();
    for &n in moved {
        for &t in &shape.touching[n] {
            if !std::mem::replace(&mut seen[t as usize], true) {
                let tri = shape.tris[t as usize];
                corners.push(tri.map(|m| at[m]));
                corners.push(tri.map(|m| was[m]));
            }
        }
    }
    let tree = Triangles::new(corners);
    let mut mark = vec![false; at.len()];
    for &n in moved {
        mark[n] = true;
    }
    mark.par_iter_mut().zip(at).for_each(|(marked, &p)| {
        if !*marked {
            *marked = tree.nearest(p, reach, |_, _| true).is_some();
        }
    });
    (0..at.len()).filter(|&n| mark[n]).collect()
}

/// Project each non-loose point onto the nearest qualifying triangle of another component.
/// The point must lie on the positive side of the triangle's interpolated normal, within
/// `reach`. The normal dot product must be at least `facing`. Results follow `nodes` order.
pub fn under(
    shape: &Shape,
    at: &[Vec3],
    normal: &[Vec3],
    loose: &[bool],
    nodes: &[usize],
    reach: f64,
    facing: f64,
) -> Vec<Lies> {
    let mut whole: Vec<Vec<usize>> = vec![Vec::new(); shape.groups.len()];
    for (t, tri) in shape.tris.iter().enumerate() {
        if !loose[tri[0]] {
            whole[shape.group[tri[0]]].push(t);
        }
    }
    let boxes: Vec<Bounds> =
        whole.iter().map(|ids| Bounds::round(ids.iter().flat_map(|&t| shape.tris[t]).map(|m| at[m]))).collect();
    let live: Vec<usize> = (0..whole.len()).filter(|&g| !whole[g].is_empty()).collect();
    let trees: Vec<OnceLock<Triangles>> = whole.iter().map(|_| OnceLock::new()).collect();
    nodes
        .par_iter()
        .map(|&n| {
            if loose[n] {
                return None;
            }
            let p = at[n];
            let mut best: Option<(f64, usize, [f64; 3])> = None;
            for &g in &live {
                let within = best.map_or(reach, |b| b.0);
                if g == shape.group[n] || !boxes[g].reaches(p, within) {
                    continue;
                }
                let tree = trees[g]
                    .get_or_init(|| Triangles::new(whole[g].iter().map(|&t| shape.tris[t].map(|m| at[m])).collect()));
                let lies = |i: usize, bary: [f64; 3]| {
                    let tri = shape.tris[whole[g][i]];
                    let interpolate =
                        |values: &[Vec3]| (0..3).fold([0.0; 3], |acc, k| add(acc, scale(values[tri[k]], bary[k])));
                    let q = interpolate(at);
                    let normal_there = interpolate(normal);
                    dot(sub(p, q), normal_there) > 0.0
                        && unit(normal_there).is_some_and(|u| dot(u, normal[n]) >= facing)
                };
                if let Some(hit) = tree.nearest(p, within, lies) {
                    let found = (hit.distance, whole[g][hit.triangle], hit.shares);
                    if best.is_none_or(|b| found.0.total_cmp(&b.0).then(found.1.cmp(&b.1)).is_lt()) {
                        best = Some(found);
                    }
                }
            }
            best.map(|(_, t, shares)| (shape.tris[t], shares))
        })
        .collect()
}

/// Interpolate weights from component B onto A when more points project from A to B
/// than from B to A. Ties and failed projections preserve the original weights.
pub fn lied(shape: &Shape, lying: &[W], under: &[Lies]) -> Vec<W> {
    let mut over: FxMap<(usize, usize), usize> = FxMap::default();
    for (n, at) in under.iter().enumerate() {
        if let Some((tri, _)) = at {
            *over.entry((shape.group[n], shape.group[tri[0]])).or_default() += 1;
        }
    }
    let outer = |a: usize, b: usize| over.get(&(a, b)).copied().unwrap_or(0) > over.get(&(b, a)).copied().unwrap_or(0);
    (0..lying.len())
        .into_par_iter()
        .map(|n| match under[n] {
            Some((tri, bary)) if outer(shape.group[n], shape.group[tri[0]]) => {
                blended((0..3).flat_map(|k| lying[tri[k]].get().iter().map(move |&(b, w)| (b, w * bary[k]))))
            }
            _ => lying[n],
        })
        .collect()
}

mod smoothing;
pub use smoothing::{moved_only, smooth, smooth_only, smoothed_near};

/// Visit up to `rings` edge layers from the seeds, skipping points marked `taken`.
pub fn rings_behind(shape: &Shape, from: &[usize], taken: &[bool], rings: usize) -> Vec<usize> {
    let (mut seen, mut edge, mut out) = (taken.to_vec(), from.to_vec(), Vec::new());
    for _ in 0..rings {
        if edge.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &m in edge.iter().flat_map(|&n| &shape.next[n]) {
            if !std::mem::replace(&mut seen[m], true) {
                next.push(m);
            }
        }
        out.extend_from_slice(&next);
        edge = next;
    }
    out
}

#[cfg(test)]
mod tests;
