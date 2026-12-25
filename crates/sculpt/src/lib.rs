// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shape edits over a mesh's surface: how far an edit reaches, measured along the
//! surface so one lip never drags the other, and an edit made on a posed frame carried back to the rest pose through
//! the inverse of each vertex's blended skinning.

mod held;

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

pub use held::{held, Hold};

/// A point or an offset.
pub type Vec3 = [f64; 3];

/// How a pose turns and scales a bone's points, row by row; the move it adds does not change an offset.
pub type Turn = [[f64; 3]; 3];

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

/// The vertices of a piece within `radius` of its vertex `centre` along its surface, each with how much of an edit
/// it takes: all of it at the centre, easing to none at `radius` (`1 - 3t² + 2t³` of the share of the radius), by
/// the shortest path over the piece's edges. Vertices that stand at one point, as a seam splits them, are one point
/// of the surface.
pub fn falloff(positions: &[Vec3], indices: &[u32], centre: usize, radius: f64) -> Vec<(usize, f64)> {
    let mut point_of = vec![0usize; positions.len()];
    let mut points: HashMap<[u64; 3], usize> = HashMap::new();
    let mut at: Vec<Vec3> = Vec::new();
    for (v, p) in positions.iter().enumerate() {
        point_of[v] = *points.entry(contour_math::point_key(*p)).or_insert_with(|| {
            at.push(*p);
            at.len() - 1
        });
    }
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); at.len()];
    for t in indices.as_chunks::<3>().0 {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (point_of[a as usize], point_of[b as usize]);
            if a != b {
                next[a].push(b);
                next[b].push(a);
            }
        }
    }
    let Some(&start) = point_of.get(centre) else { return Vec::new() };
    let mut best = vec![f64::INFINITY; at.len()];
    best[start] = 0.0;
    let mut queue = BinaryHeap::from([Reached(0.0, start)]);
    while let Some(Reached(d, p)) = queue.pop() {
        if d > best[p] {
            continue;
        }
        for &q in &next[p] {
            let further = d + contour_math::norm(contour_math::sub(at[p], at[q]));
            if further < best[q] && further <= radius {
                best[q] = further;
                queue.push(Reached(further, q));
            }
        }
    }
    (0..positions.len())
        .filter(|&v| best[point_of[v]] <= radius)
        .map(|v| {
            let t = if radius > 0.0 { best[point_of[v]] / radius } else { 0.0 };
            (v, contour_falloff::ease(t))
        })
        .collect()
}

/// The offset at rest that a pose skinning a vertex by its `weights` (bone and weight) over `turns` carries onto
/// `by`, an offset made in that pose: the inverse of the vertex's blended turn ([`contour_skin::blended`]). None where
/// the blend flattens a direction.
pub fn unposed(by: Vec3, weights: &[(usize, f64)], turns: &[Turn]) -> Option<Vec3> {
    let back = contour_math::inverse(&contour_skin::blended(weights, |b| turns.get(b).copied()))?;
    Some([0, 1, 2].map(|r| back[r][0] * by[0] + back[r][1] * by[1] + back[r][2] * by[2]))
}

#[cfg(test)]
mod tests;
