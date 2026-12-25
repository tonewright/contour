// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Pieces welded by position into one surface, and the passes weights take over it: the fill from the points that hold
//! them, the pieces lying on others and the smoothing, each over the whole surface or only where weights changed.

use std::collections::VecDeque;
use std::sync::OnceLock;

use contour_math::triangles::{Bounds, Triangles};
use contour_math::{add, dot, scale, sub, unit, Vec3};
use fx_hash::FxMap;
use rayon::prelude::*;

use crate::influence::{blended, W};
use crate::Weighted;

pub use contour_math::weld::{near_key, Key};

/// The triangle a point lies over and where on it, as barycentric shares; `None` where it lies over nothing.
pub type Lies = Option<([usize; 3], [f64; 3])>;

// Each piece is read through its own object's transform, so a point two of them share, or a piece's twins either side of
// a key's cell, can fall a hair apart.
/// Round to 1e-6 input units before welding to reduce differences from separate transforms.
pub fn placed(points: &[Vec3]) -> Vec<Vec3> {
    points.iter().map(|p| p.map(|x| (x * 1e6).round() / 1e6)).collect()
}

/// Pieces welded into points: each piece's vertices as points, each point's vertices and neighbours, the triangles
/// between points, and the groups of points their edges join.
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
    /// `pieces` welded by [`near_key`], with the point each key names.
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

    /// Whether `pieces` have the vertices and triangles this was welded from, wherever they now stand.
    pub fn fits(&self, pieces: &[Weighted]) -> bool {
        self.node.len() == pieces.len()
            && pieces
                .iter()
                .zip(&self.node)
                .zip(&self.indices)
                .all(|((p, node), indices)| p.positions.len() == node.len() && p.indices == indices.as_slice())
    }

    /// Where point `n` stands in `pieces`.
    pub fn at(&self, pieces: &[Weighted], n: usize) -> Vec3 {
        let (k, v) = self.members[n][0];
        pieces[k].positions[v]
    }

    /// Point `n`'s normal in `pieces`, its vertices' summed and made unit; zero where they cancel or have none.
    pub fn normal(&self, pieces: &[Weighted], n: usize) -> Vec3 {
        let sum = self.members[n]
            .iter()
            .fold([0.0; 3], |s, &(k, v)| add(s, pieces[k].normals.get(v).copied().unwrap_or([0.0; 3])));
        unit(sum).unwrap_or([0.0; 3])
    }

    /// How many pieces were welded.
    pub fn pieces(&self) -> usize {
        self.node.len()
    }

    /// How many points.
    pub fn points(&self) -> usize {
        self.members.len()
    }

    /// The point each vertex of piece `k` is.
    pub fn node(&self, k: usize) -> &[usize] {
        &self.node[k]
    }

    /// The vertices of point `n`, as piece and vertex.
    pub fn members(&self, n: usize) -> &[(usize, usize)] {
        &self.members[n]
    }

    /// The points an edge joins to point `n`.
    pub fn next(&self, n: usize) -> &[usize] {
        &self.next[n]
    }

    /// Every triangle, by its points.
    pub fn tris(&self) -> &[[usize; 3]] {
        &self.tris
    }

    /// The groups of points their edges join, each by its points.
    pub fn groups(&self) -> &[Vec<usize>] {
        &self.groups
    }

    /// The group point `n` is in.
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

// A pass hands its points to the pool: 28 µs idle and up to 25 ms a pass where the cores are taken, against some 0.3 µs
// of work a point, so a fill of fewer points than this stays on its thread.
const CHUNK: usize = 4096;

// Exact against the whole surface's fill for any `inside` closed under edges between free points: no edge leaves it
// but to a fixed point, so its seeds reach it in the order a fill of every free point would.
/// The points `inside` given the weights of the `fixed` points beside them, spread outward and then evened 50 times.
pub fn fill(shape: &Shape, cur: &mut [W], fixed: &[bool], inside: &[usize]) {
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
    for _ in 0..50 {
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

/// The points whose weights a move may have changed: those `moved`, and those within `reach` of a triangle touching one,
/// where it stood or stands, or of a triangle `gone`.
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
    let close: Vec<bool> = at.par_iter().map(|&p| tree.nearest(p, reach, |_, _| true).is_some()).collect();
    (0..at.len()).filter(|&n| mark[n] || close[n]).collect()
}

/// What each of `nodes` lies over within `reach`: the nearest triangle of another group it stands outside of, its normal
/// turned no more than `facing`, a cosine, from the point's; `None` for a `loose` point.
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
                    let q = (0..3).fold([0.0; 3], |acc, k| add(acc, scale(at[tri[k]], bary[k])));
                    let normal_there = (0..3).fold([0.0; 3], |acc, k| add(acc, scale(normal[tri[k]], bary[k])));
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

/// Each point lying over another group given the weights `lying` holds where it lies, where its group lies over that
/// one more than that one over it; every other point keeps its own.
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

fn evened<'a>(shape: &Shape, n: usize, at: impl Fn(usize) -> &'a W) -> W {
    blended(shape.next[n].iter().map(|&m| at(m)).chain([at(n), at(n)]).flat_map(|l| l.get().iter().copied()))
}

/// `pre` evened over the surface `passes` times, each point weighing itself twice against its neighbours.
pub fn smooth(shape: &Shape, pre: &[W], passes: usize) -> Vec<W> {
    smooth_only(shape, pre, &vec![true; pre.len()], passes)
}

/// [`smooth`] of the points `free` only, the rest held.
pub fn smooth_only(shape: &Shape, pre: &[W], free: &[bool], passes: usize) -> Vec<W> {
    passed(pre, free, passes, |n, seen| evened(shape, n, |m| &seen[m]))
}

/// [`smooth_only`] of offsets: each free point's evened against its neighbours', itself counted twice.
pub fn moved_only(shape: &Shape, pre: &[Vec3], free: &[bool], passes: usize) -> Vec<Vec3> {
    passed(pre, free, passes, |n, seen| {
        let sum = shape.next[n].iter().fold([0.0; 3], |a, &m| add(a, seen[m]));
        [0, 1, 2].map(|k| (sum[k] + 2.0 * seen[n][k]) / (shape.next[n].len() + 2) as f64)
    })
}

fn passed<T: Copy + Default + Send + Sync>(
    pre: &[T],
    free: &[bool],
    passes: usize,
    even: impl Fn(usize, &[T]) -> T + Sync,
) -> Vec<T> {
    let list: Vec<usize> = (0..pre.len()).filter(|&n| free[n]).collect();
    let mut cur = pre.to_vec();
    if list.len() == cur.len() {
        let mut next = vec![T::default(); cur.len()];
        for _ in 0..passes {
            let seen = &*cur;
            next.par_iter_mut().enumerate().for_each(|(n, v)| *v = even(n, seen));
            std::mem::swap(&mut cur, &mut next);
        }
        return cur;
    }
    let mut next = vec![T::default(); list.len()];
    for _ in 0..passes {
        let seen = &*cur;
        let step = |(v, &n): (&mut T, &usize)| *v = even(n, seen);
        match list.len() < CHUNK {
            true => next.iter_mut().zip(&list).for_each(step),
            false => next.par_iter_mut().zip(&list).for_each(step),
        }
        list.iter().zip(&next).for_each(|(&n, &v)| cur[n] = v);
    }
    cur
}

// A point `passes` edges from every change smooths to what it did; one within it needs `pre` from `passes` edges further.
/// [`smooth`] of `pre` again where it `changed` since the smoothing that made `last`; `None` where that reaches most of
/// the surface.
pub fn smoothed_near(shape: &Shape, pre: &[W], last: &[W], changed: &[usize], passes: usize) -> Option<Vec<W>> {
    let reach = 2 * passes;
    let mut depth = vec![usize::MAX; pre.len()];
    let mut list: Vec<usize> = Vec::new();
    for &n in changed {
        if depth[n] == usize::MAX {
            depth[n] = 0;
            list.push(n);
        }
    }
    let mut i = 0;
    while i < list.len() {
        let n = list[i];
        i += 1;
        if depth[n] == reach {
            continue;
        }
        for &m in &shape.next[n] {
            if depth[m] == usize::MAX {
                depth[m] = depth[n] + 1;
                list.push(m);
            }
        }
    }
    if list.len() * 2 > pre.len() {
        return None;
    }
    let mut local = vec![u32::MAX; pre.len()];
    for (i, &n) in list.iter().enumerate() {
        local[n] = i as u32;
    }
    let (mut vals, mut next): (Vec<W>, Vec<W>) =
        (list.iter().map(|&n| pre[n]).collect(), vec![W::default(); list.len()]);
    for pass in 1..=passes {
        let upto = list.partition_point(|&n| depth[n] <= reach - pass);
        let seen = &vals;
        next[..upto]
            .par_iter_mut()
            .enumerate()
            .for_each(|(i, w)| *w = evened(shape, list[i], |m| &seen[local[m] as usize]));
        std::mem::swap(&mut vals, &mut next);
    }
    let mut out = last.to_vec();
    let upto = list.partition_point(|&n| depth[n] <= passes);
    for (&n, &w) in list[..upto].iter().zip(&vals) {
        out[n] = w;
    }
    Some(out)
}

/// The points up to `rings` edges out from `from`, ring by ring, none `taken`.
pub fn rings_behind(shape: &Shape, from: &[usize], taken: &[bool], rings: usize) -> Vec<usize> {
    let (mut seen, mut edge, mut out) = (taken.to_vec(), from.to_vec(), Vec::new());
    for _ in 0..rings {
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
