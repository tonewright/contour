// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A surface's weights read at a point, and a piece's vertices given what they touch of it, the rings behind them
//! refilled so no step is left in the weights.

use contour_math::triangles::{Point, Triangles};
use contour_math::{add, dot, scale, unit, Vec3};
use contour_skin::heaviest;
use fx_hash::FxMap;

use crate::influence::{blended, W};
use crate::weld::{fill, near_key, rings_behind, Key, Shape};
use crate::{Weighted, Weights};

/// How near a surface a point lies on it, whatever its normal: thinner than any layer, as a seam's two sides often face
/// apart where they close, and a surface a little farther that faces took 12 mm gaps on a real body's seams.
const ON_IT: f64 = 0.001;

/// How much farther than the nearest surface one may lie and still be taken for facing `p`: two layers beside it lie
/// alike far, and a surface farther off is not what it touches.
const BESIDE: f64 = 2.0;

/// Triangles, with the normals and weights at their corners: what a vertex may take its weights from, and how near it
/// and how turned from it a vertex may stand and still take them.
pub struct Surface {
    triangles: Triangles,
    corners: Vec<[u32; 3]>,
    normals: Vec<Vec3>,
    weights: Vec<Weights>,
    reach: f64,
    facing: f64,
}

/// What a point within reach of a surface takes of it.
#[derive(Clone, Copy)]
pub struct Under {
    /// The weights at the nearest point.
    pub weights: W,
    /// Whether the surface there faces as the point does.
    pub faces: bool,
}

impl Surface {
    /// The surface of `corners` over `positions`, a vertex's `normals` and `weights` by the same index, taken within
    /// `reach` by a vertex whose normal turns from the surface's by an angle of cosine `facing` or less.
    pub fn new(
        positions: &[Vec3],
        normals: Vec<Vec3>,
        corners: Vec<[u32; 3]>,
        weights: Vec<Weights>,
        reach: f64,
        facing: f64,
    ) -> Surface {
        let triangles = Triangles::new(corners.iter().map(|t| t.map(|v| positions[v as usize])).collect());
        Surface { triangles, corners, normals, weights, reach, facing }
    }

    /// This surface reading `weights` at its vertices, by the same index: a surface made before its weights were read,
    /// so only the vertices an answer's points need are read.
    pub fn weighed(self, weights: Vec<Weights>) -> Surface {
        Surface { weights, ..self }
    }

    /// The vertices whose weights an answer at `points` reads: each point's triangle's corners, once each, in order.
    pub fn corners_of<'a>(&self, points: impl IntoIterator<Item = &'a Point>) -> Vec<u32> {
        let mut out: Vec<u32> = points.into_iter().flat_map(|p| self.corners[p.triangle]).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn normal_at(&self, point: (usize, [f64; 3])) -> Vec3 {
        (0..3).fold([0.0; 3], |at, k| {
            add(at, scale(self.normals.get(self.corners[point.0][k] as usize).copied().unwrap_or_default(), point.1[k]))
        })
    }

    fn faces(&self, normal: Vec3, facing: Vec3) -> bool {
        unit(normal).zip(unit(facing)).is_some_and(|(a, b)| dot(a, b) >= self.facing)
    }

    fn touched(&self, p: Vec3, normal: Vec3) -> Option<Point> {
        let nearest = self.triangles.nearest(p, self.reach, |_, _| true)?;
        if nearest.distance <= ON_IT {
            return Some(nearest);
        }
        let turned = |t: usize, shares: [f64; 3]| self.faces(self.normal_at((t, shares)), normal);
        self.triangles.nearest(p, self.reach.min(nearest.distance * BESIDE), turned).or(Some(nearest))
    }

    fn corners_at<'a>(&'a self, point: &'a Point) -> impl Iterator<Item = (usize, f64)> + use<'a> {
        let corners = self.corners[point.triangle].map(|v| self.weights[v as usize].as_slice());
        (0..3).flat_map(move |k| corners[k].iter().map(move |&(b, w)| (b, w * point.shares[k])))
    }

    fn weights_there(&self, point: &Point, limit: usize, out: &mut Weights) {
        heaviest(self.corners_at(point), limit, out);
    }

    /// The point of this surface nearest `p`, however far; `None` for a surface of nothing.
    pub fn nearest(&self, p: Vec3) -> Option<Point> {
        self.triangles.nearest(p, f64::INFINITY, |_, _| true)
    }

    /// The weights at `point` of this surface, at most `limit` of them.
    pub fn weights_of(&self, point: &Point, limit: usize) -> Weights {
        let mut out = Vec::with_capacity(limit.min(crate::influence::INFLUENCES));
        self.weights_there(point, limit, &mut out);
        out
    }

    /// The weights at the point of this surface nearest `p`, at most `limit` of them; `None` for a surface of nothing.
    pub fn weights_at(&self, p: Vec3, limit: usize) -> Option<Weights> {
        Some(self.weights_of(&self.nearest(p)?, limit))
    }

    /// What `p`, its normal `normal`, takes of the nearest point within reach; `None` where nothing is within it.
    pub fn under(&self, p: Vec3, normal: Vec3) -> Option<Under> {
        let hit = self.triangles.nearest(p, self.reach, |_, _| true)?;
        let faces = self.faces(self.normal_at((hit.triangle, hit.shares)), normal);
        Some(Under { weights: blended(self.corners_at(&hit)), faces })
    }
}

/// What a seam changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Matched {
    /// Each vertex given new weights, with them.
    pub vertices: Vec<(usize, Weights)>,
    /// How many of them are of the selection; the rest are the rings behind it.
    pub seam: usize,
    /// The selected vertices that touch nothing, which keep their weights.
    pub left: Vec<usize>,
}

/// The points of `piece`, welded into `shape`, its `selected` vertices stand at, in order, each with what it touches of
/// `surface`; a vertex's twins, standing where it stands, go with it.
pub fn touches(shape: &Shape, piece: &Weighted, surface: &Surface, selected: &[usize]) -> Vec<(usize, Option<Point>)> {
    let mut chosen: Vec<usize> = selected.iter().map(|&v| shape.node[0][v]).collect();
    chosen.sort_unstable();
    chosen.dedup();
    let pieces = std::slice::from_ref(piece);
    chosen.into_iter().map(|n| (n, surface.touched(shape.at(pieces, n), shape.normal(pieces, n)))).collect()
}

/// The vertices of the piece welded into `shape` whose weights a seam of its `selected` vertices reads, `rings` behind
/// them: those within one ring more, which the rings are filled between, a vertex's twins with it.
pub fn read_by(shape: &Shape, selected: &[usize], rings: usize) -> Vec<usize> {
    let mut seen = vec![false; shape.members.len()];
    let from: Vec<usize> =
        selected.iter().map(|&v| shape.node[0][v]).filter(|&n| !std::mem::replace(&mut seen[n], true)).collect();
    let around = rings_behind(shape, &from, &seen, rings.saturating_add(1));
    let mut out: Vec<usize> =
        from.iter().chain(&around).flat_map(|&n| shape.members[n].iter().map(|&(_, v)| v)).collect();
    out.sort_unstable();
    out
}

/// The points `touched`, as [`touches`] found them on `surface`, of `piece`, welded into `shape`, given the weights there,
/// each at most `limit`, and `rings` of edges behind those that touched something filled between them and the weights
/// beyond. A vertex reads only the weights [`read_by`] names.
pub fn matched(
    shape: &Shape,
    piece: &Weighted,
    surface: &Surface,
    touched: &[(usize, Option<Point>)],
    rings: usize,
    limit: usize,
) -> Matched {
    let members = |n: usize| shape.members[n].iter().map(|&(_, v)| v);
    let mut chosen = vec![false; shape.members.len()];
    touched.iter().for_each(|&(n, _)| chosen[n] = true);
    let mut cur = vec![W::default(); shape.points()];
    let (mut seam, mut left, mut found) =
        (Vec::new(), Vec::new(), Vec::with_capacity(limit.min(crate::influence::INFLUENCES)));
    for (n, point) in touched {
        match point {
            Some(point) => surface.weights_there(point, limit, &mut found),
            None => found.clear(),
        }
        match found.is_empty() {
            true => left.extend(members(*n)),
            false => {
                cur[*n] = blended(found.iter().copied());
                seam.push(*n);
            }
        }
    }
    let band = rings_behind(shape, &seam, &chosen, rings);
    let mut fixed = vec![true; cur.len()];
    band.iter().for_each(|&n| fixed[n] = false);
    // Only fixed neighbours seed the fill. The caller can leave distant weights unread.
    for &m in band.iter().flat_map(|&n| &shape.next[n]) {
        if fixed[m] && cur[m].is_empty() {
            cur[m] = blended(piece.weights[shape.members[m][0].1].iter().copied());
        }
    }
    fill(shape, &mut cur, &fixed, &band);
    let mut vertices = Vec::new();
    for &n in seam.iter().chain(&band) {
        let mut cut = Vec::with_capacity(limit.min(crate::influence::INFLUENCES));
        heaviest(cur[n].get().iter().copied(), limit, &mut cut);
        vertices.extend(members(n).map(|v| (v, cut.clone())));
    }
    left.sort_unstable();
    Matched { seam: seam.iter().map(|&n| shape.members[n].len()).sum(), vertices, left }
}

/// The part of a piece a seam reaches: its vertices, in order, and its triangles' corners by a vertex's place among them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Around {
    /// Original vertex indices in ascending order.
    pub vertices: Vec<usize>,
    /// Flat triangle indices into [`Self::vertices`].
    pub indices: Vec<u32>,
}

/// The part of `piece` a seam of its `selected` vertices, `rings` behind them, reaches: every vertex within `rings + 2`
/// edges of one selected, a vertex's twins at its [`near_key`] with it, and every triangle of those within one edge fewer,
/// so the part welds into the points, edges and order a weld of the whole piece gives them; `None` where that is most of
/// the piece.
pub fn around(piece: &Weighted, selected: &[usize], rings: usize) -> Option<Around> {
    let count = piece.positions.len();
    let mut keys: FxMap<Key, u32> = FxMap::default();
    let point: Vec<u32> =
        piece.positions.iter().enumerate().map(|(v, &p)| *keys.entry(near_key(p)).or_insert(v as u32)).collect();
    let triangles = piece.indices.as_chunks::<3>().0;
    let twins = grouped(count, |put| point.iter().enumerate().for_each(|(v, &p)| put(p as usize, v as u32)));
    let touching = grouped(count, |put| {
        triangles.iter().enumerate().for_each(|(t, corners)| corners.iter().for_each(|&v| put(v as usize, t as u32)))
    });
    let (reach, mut depth, mut list, mut held) = (rings.checked_add(2)?, vec![usize::MAX; count], Vec::new(), 0);
    for &v in selected {
        let p = point[v] as usize;
        if depth[p] == usize::MAX {
            depth[p] = 0;
            list.push(p);
        }
    }
    let mut at = 0;
    while let Some(&p) = list.get(at) {
        at += 1;
        held += twins.of(p).len();
        if held * 2 > count {
            return None;
        }
        if depth[p] == reach {
            continue;
        }
        for &t in twins.of(p).iter().flat_map(|&v| touching.of(v as usize)) {
            for &u in &triangles[t as usize] {
                let q = point[u as usize] as usize;
                if depth[q] == usize::MAX {
                    depth[q] = depth[p] + 1;
                    list.push(q);
                }
            }
        }
    }
    let mut vertices: Vec<usize> = list.iter().flat_map(|&p| twins.of(p).iter().map(|&v| v as usize)).collect();
    vertices.sort_unstable();
    let mut local = vec![u32::MAX; count];
    vertices.iter().enumerate().for_each(|(at, &v)| local[v] = at as u32);
    let inside = |corners: &[u32; 3]| corners.iter().any(|&v| depth[point[v as usize] as usize] < reach);
    let indices = triangles.iter().filter(|t| inside(t)).flat_map(|t| t.map(|v| local[v as usize])).collect();
    Some(Around { vertices, indices })
}

struct Grouped {
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grouped {
    fn of(&self, key: usize) -> &[u32] {
        &self.items[self.start[key] as usize..self.start[key + 1] as usize]
    }
}

fn grouped(count: usize, pairs: impl Fn(&mut dyn FnMut(usize, u32))) -> Grouped {
    let mut start = vec![0u32; count + 1];
    pairs(&mut |key, _| start[key + 1] += 1);
    for key in 0..count {
        start[key + 1] += start[key];
    }
    let (mut next, mut items) = (start.clone(), vec![0; start[count] as usize]);
    pairs(&mut |key, item| {
        items[next[key] as usize] = item;
        next[key] += 1;
    });
    Grouped { start, items }
}

#[cfg(test)]
mod tests;
