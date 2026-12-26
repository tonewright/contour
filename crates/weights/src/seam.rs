// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Transfer skin weights across a seam and blend the result into adjacent edge rings.

use contour_math::triangles::{Point, Triangles};
use contour_math::{add, dot, scale, unit, Vec3};
use contour_skin::heaviest;
use fx_hash::FxMap;

use crate::influence::{blended, W};
use crate::weld::{fill, near_key, rings_behind, Key, Shape};
use crate::{Weighted, Weights};

// Near a seam, opposing normals are common. Within this distance, prefer the nearest surface.
const ON_IT: f64 = 0.001;

// Beyond close contact, search for a facing triangle up to twice the nearest distance.
const BESIDE: f64 = 2.0;

/// Indexed triangles with per-vertex normals and skin weights for projection queries.
pub struct Surface {
    triangles: Triangles,
    corners: Vec<[u32; 3]>,
    normals: Vec<Vec3>,
    weights: Vec<Weights>,
    reach: f64,
    facing: f64,
}

/// Interpolated weights and normal agreement at a nearby point.
#[derive(Clone, Copy)]
pub struct Under {
    /// The weights at the nearest point.
    pub weights: W,
    /// Whether the interpolated and query normals meet the cosine threshold.
    pub faces: bool,
}

impl Surface {
    /// Build a surface using vertex indices in `corners`. Use the same indexing for all attributes.
    /// `reach` is a distance in position units and `facing` is the minimum normal dot product.
    /// Weights may be supplied later with [`Self::weighed`].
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

    /// Replace the per-vertex weights without rebuilding the triangle index.
    pub fn weighed(self, weights: Vec<Weights>) -> Surface {
        Surface { weights, ..self }
    }

    /// Return the unique vertex indices needed to interpolate `points`, sorted in ascending order.
    pub fn corners_of<'a>(&self, points: impl IntoIterator<Item = &'a Point>) -> Vec<u32> {
        let mut out: Vec<u32> = points.into_iter().flat_map(|p| self.corners[p.triangle]).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn normal_at(&self, triangle: usize, shares: [f64; 3]) -> Vec3 {
        (0..3).fold([0.0; 3], |at, k| {
            add(at, scale(self.normals.get(self.corners[triangle][k] as usize).copied().unwrap_or_default(), shares[k]))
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
        let turned = |t: usize, shares: [f64; 3]| self.faces(self.normal_at(t, shares), normal);
        self.triangles.nearest(p, self.reach.min(nearest.distance * BESIDE), turned).or(Some(nearest))
    }

    fn corners_at<'a>(&'a self, point: &'a Point) -> impl Iterator<Item = (usize, f64)> + use<'a> {
        let corners = self.corners[point.triangle].map(|v| self.weights[v as usize].as_slice());
        (0..3).flat_map(move |k| corners[k].iter().map(move |&(b, w)| (b, w * point.shares[k])))
    }

    fn weights_there(&self, point: &Point, limit: usize, out: &mut Weights) {
        heaviest(self.corners_at(point), limit, out);
    }

    /// Find the closest point without a distance limit. Returns `None` on an empty surface.
    pub fn nearest(&self, p: Vec3) -> Option<Point> {
        self.triangles.nearest(p, f64::INFINITY, |_, _| true)
    }

    /// Interpolate up to `limit` influences at a point returned by this surface.
    pub fn weights_of(&self, point: &Point, limit: usize) -> Weights {
        let mut out = Vec::with_capacity(limit.min(crate::influence::INFLUENCES));
        self.weights_there(point, limit, &mut out);
        out
    }

    /// Interpolate at the nearest point without a distance limit. Returns `None` on an empty surface.
    pub fn weights_at(&self, p: Vec3, limit: usize) -> Option<Weights> {
        Some(self.weights_of(&self.nearest(p)?, limit))
    }

    /// Return the nearest sample within reach and whether its normal meets the facing threshold.
    pub fn under(&self, p: Vec3, normal: Vec3) -> Option<Under> {
        let hit = self.triangles.nearest(p, self.reach, |_, _| true)?;
        let faces = self.faces(self.normal_at(hit.triangle, hit.shares), normal);
        Some(Under { weights: blended(self.corners_at(&hit)), faces })
    }
}

/// Updated vertices and unmatched selections after seam transfer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Matched {
    /// Updated vertex indices and their new weights.
    pub vertices: Vec<(usize, Weights)>,
    /// Number of initial entries in `vertices` on the seam. The rest belong to the fill region.
    pub seam: usize,
    /// Selected vertices with no usable source weights, in ascending order.
    pub left: Vec<usize>,
}

/// Project each selected welded point once, in point ID order. Outside the close-contact
/// threshold, prefer a facing triangle within twice the nearest distance and within reach.
pub fn touches(shape: &Shape, piece: &Weighted, surface: &Surface, selected: &[usize]) -> Vec<(usize, Option<Point>)> {
    let mut chosen: Vec<usize> = selected.iter().map(|&v| shape.node[0][v]).collect();
    chosen.sort_unstable();
    chosen.dedup();
    let pieces = std::slice::from_ref(piece);
    chosen.into_iter().map(|n| (n, surface.touched(shape.at(pieces, n), shape.normal(pieces, n)))).collect()
}

/// Return all vertex indices that [`matched`] can read, sorted in ascending order.
/// Include split vertices and one ring beyond the fill region for boundary weights.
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

/// Transfer up to `limit` influences from the projections returned by [`touches`].
/// Fill `rings` adjacent edge layers using the transferred weights and the fixed outer boundary.
/// Only the vertex weights listed by [`read_by`] need to be populated.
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
    let mut cut = found;
    for &n in seam.iter().chain(&band) {
        heaviest(cur[n].get().iter().copied(), limit, &mut cut);
        vertices.extend(members(n).map(|v| (v, cut.clone())));
    }
    left.sort_unstable();
    Matched { seam: seam.iter().map(|&n| shape.members[n].len()).sum(), vertices, left }
}

/// A subset of the input mesh with local triangle indices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Around {
    /// Original vertex indices in ascending order.
    pub vertices: Vec<usize>,
    /// Flat triangle indices into [`Self::vertices`].
    pub indices: Vec<u32>,
}

/// Extract the region needed for a local weld, including split vertices and two extra
/// rings of neighbours. Return `None` when the region exceeds half the mesh or `rings + 2`
/// overflows. In that case, weld the full mesh.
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
