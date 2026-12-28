// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use contour_sparse::Cholesky;
use rayon::prelude::*;

use contour_math::{cross, dot, mat_vec as times, nearest, norm as length, sub, IDENTITY3};

use crate::{Turn, Vec3};

// Average stretch across neighbouring vertices to prevent sharp bends at bone boundaries.
const SMOOTHED: usize = 10;
const MIN_DOUBLE_AREA: f64 = 1e-30;
const COTANGENT_REGULARIZATION: f64 = 1e-6;
const MIN_PULL: f64 = 1e-6;
const MIN_DEGREE: f64 = 1e-6;

// Split the half-cotangent weight across three vertex rotations.
const COTANGENT_DIVISOR: f64 = 6.0;

/// Iteration settings for as-rigid-as-possible deformation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hold {
    /// Number of local rotation and global solve iterations.
    pub rounds: usize,
}

fn typical(mut spread: Vec<f64>) -> f64 {
    let mid = spread.len() / 2;
    if spread.is_empty() {
        1.0
    } else {
        *spread.select_nth_unstable_by(mid, f64::total_cmp).1
    }
}

/// Fit a mesh to `target` while preserving local shape using the spokes-and-rims ARAP method (Chao et al., 2010).
///
/// Give one target position per rest vertex and three vertex indices per triangle.
/// Coincident rest vertices share a point and use their mean target. A point uses the first
/// member's stretch matrix (default identity) and the largest pull weight (default zero).
/// Higher pull weights favour the target. Each `tied` pair links two vertices across surfaces
/// and penalizes changes to their relative offset. Returns `None` if factorization fails.
///
/// # Panics
/// Panics if a triangle or tie references a missing vertex or `target` is shorter than `rest`.
pub fn held(
    rest: &[Vec3],
    indices: &[u32],
    target: &[Vec3],
    stretched: &[Turn],
    pulled: &[f64],
    tied: &[(usize, usize)],
    hold: Hold,
) -> Option<Vec<Vec3>> {
    let node_of: Vec<_> = crate::point_ids(rest).collect();
    let mut members: Vec<Vec<usize>> = Vec::new();
    for (v, &n) in node_of.iter().enumerate() {
        if n == members.len() {
            members.push(Vec::new());
        }
        members[n].push(v);
    }
    let count = members.len();
    let p: Vec<Vec3> = members.iter().map(|m| rest[m[0]]).collect();
    let t: Vec<Vec3> = members
        .iter()
        .map(|m| m.iter().fold([0.0; 3], |a, &v| [0, 1, 2].map(|k| a[k] + target[v][k] / m.len() as f64)))
        .collect();
    let edge = |n: [usize; 3], k: usize| {
        let (a, b, o) = (n[k], n[(k + 1) % 3], n[(k + 2) % 3]);
        let (u, v) = (sub(p[a], p[o]), sub(p[b], p[o]));
        let cot = (dot(u, v) / length(cross(u, v)).max(MIN_DOUBLE_AREA)).max(0.0) + COTANGENT_REGULARIZATION;
        n.map(|cell| (cell, a, b, cot / COTANGENT_DIVISOR))
    };
    let corners: Vec<[usize; 3]> = indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|tri| tri.map(|v| node_of[v as usize]))
        .filter(|n| n[0] != n[1] && n[1] != n[2] && n[2] != n[0])
        .collect();
    let mut terms: Vec<(usize, usize, usize, f64)> =
        corners.par_iter().flat_map_iter(|&n| (0..3).flat_map(move |k| edge(n, k))).collect();
    // Recover full cotangents before taking the median for ties.
    let typical = if tied.is_empty() { 1.0 } else { typical(terms.iter().map(|t| t.3 * COTANGENT_DIVISOR).collect()) };
    for &(a, b) in tied {
        let (a, b) = (node_of[a], node_of[b]);
        if a != b {
            terms.push((a, a, b, typical / 2.0));
            terms.push((b, a, b, typical / 2.0));
        }
    }
    let mut cells: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut degree = vec![0.0; count];
    let mut edges: Vec<((usize, usize), f64)> = Vec::with_capacity(terms.len());
    for (k, &(cell, a, b, w)) in terms.iter().enumerate() {
        cells[cell].push(k);
        degree[a] += w;
        degree[b] += w;
        edges.push(((a.min(b), a.max(b)), w));
    }
    // Keep the accumulation order deterministic across worker counts.
    edges.par_sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    edges.dedup_by(|one, held| {
        one.0 == held.0 && {
            held.1 += one.1;
            true
        }
    });
    let mut next: Vec<Vec<usize>> = vec![Vec::new(); count];
    for &((a, b), _) in &edges {
        next[a].push(b);
        next[b].push(a);
    }
    let mut grown: Vec<Turn> = members.iter().map(|m| stretched.get(m[0]).copied().unwrap_or(IDENTITY3)).collect();
    let mut scratch = Vec::with_capacity(count);
    for _ in 0..SMOOTHED {
        (0..count)
            .into_par_iter()
            .map(|i| {
                let n = (1 + next[i].len()) as f64;
                [0, 1, 2].map(|r| {
                    [0, 1, 2].map(|c| (grown[i][r][c] + next[i].iter().map(|&j| grown[j][r][c]).sum::<f64>()) / n)
                })
            })
            .collect_into_vec(&mut scratch);
        std::mem::swap(&mut grown, &mut scratch);
    }
    let pull: Vec<f64> = (0..count)
        .map(|i| {
            members[i].iter().map(|&v| pulled.get(v).copied().unwrap_or(0.0)).fold(0.0, f64::max).max(MIN_PULL)
                * degree[i].max(MIN_DEGREE)
        })
        .collect();
    let mut lower: Vec<(usize, usize, f64)> = (0..count).map(|i| (i, i, degree[i] + pull[i])).collect();
    lower.extend(edges.iter().map(|&((a, b), w)| (b, a, -w)));
    let solver = Cholesky::factor(count, &lower)?;
    let mut x = t.clone();
    let mut turns = scratch;
    let mut pushes = Vec::new();
    let mut rhs = Vec::new();
    for _ in 0..hold.rounds {
        cells
            .par_iter()
            .map(|own| {
                let mut s = [[0.0; 3]; 3];
                for &k in own {
                    let (cell, a, b, w) = terms[k];
                    let (e, f) = (times(&grown[cell], sub(p[a], p[b])), sub(x[a], x[b]));
                    for r in 0..3 {
                        for c in 0..3 {
                            s[r][c] += w * f[r] * e[c];
                        }
                    }
                }
                nearest(&s).unwrap_or(IDENTITY3)
            })
            .collect_into_vec(&mut turns);
        rhs.clear();
        rhs.extend((0..count).map(|i| t[i].map(|v| pull[i] * v)));
        terms
            .par_iter()
            .map(|&(cell, a, b, w)| times(&turns[cell], times(&grown[cell], sub(p[a], p[b]))).map(|r| w * r))
            .collect_into_vec(&mut pushes);
        for (&(_, a, b, _), push) in terms.iter().zip(&pushes) {
            for k in 0..3 {
                rhs[a][k] += push[k];
                rhs[b][k] -= push[k];
            }
        }
        x = solver.solve(&rhs);
    }
    Some(node_of.iter().map(|&n| x[n]).collect())
}

#[cfg(test)]
mod tests;
