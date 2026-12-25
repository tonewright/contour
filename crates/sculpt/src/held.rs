// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use contour_sparse::Cholesky;
use fx_hash::FxMap;
use rayon::prelude::*;

use contour_math::{cross, dot, mat_vec as times, nearest, norm as length, point_key, sub, IDENTITY3};

use crate::{Turn, Vec3};

// How many times each vertex's stretch is averaged with its neighbours': a stretch that changes from one vertex to the
// next, as at the edge of what one bone carries, bends the surface it should only lengthen.
const SMOOTHED: usize = 10;

/// How a shape is held: how many rounds of turning each neighbourhood and solving for every position it takes.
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

/// Positions that keep the shape `rest` gives each vertex's triangles, every edge of them, each vertex's cell turned as
/// a whole after `stretched` stretches it, a symmetric stretch a vertex, none taken as none (as-rigid-as-possible over
/// the surface with spokes and rims, Chao et al. 2010, which holds a fold's angle as well as an edge's length), while
/// each vertex keeps near where `target` puts it as strongly as `pulled` says, against its own edges. `tied` pairs of
/// vertices, as a garment's and the skin it lies over, are held to their rest offset as an edge is, so separate
/// surfaces move as one. Vertices at one point at rest, as a seam splits them, move as one; none where the system
/// cannot be solved.
pub fn held(
    rest: &[Vec3],
    indices: &[u32],
    target: &[Vec3],
    stretched: &[Turn],
    pulled: &[f64],
    tied: &[(usize, usize)],
    hold: Hold,
) -> Option<Vec<Vec3>> {
    let mut node_of = vec![0usize; rest.len()];
    // Only points equal to the bit are one: a seam's split vertices are copies, and modelled detail can sit 0.05 mm
    // apart, which a rounded key would fold into one point.
    let mut nodes: FxMap<[u64; 3], usize> = FxMap::default();
    let mut members: Vec<Vec<usize>> = Vec::new();
    for (v, p) in rest.iter().enumerate() {
        let next = members.len();
        let n = *nodes.entry(point_key(*p)).or_insert(next);
        if n == next {
            members.push(Vec::new());
        }
        members[n].push(v);
        node_of[v] = n;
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
        let cot = (dot(u, v) / length(cross(u, v)).max(1e-30)).max(0.0) + 1e-6;
        n.map(|cell| (cell, a, b, cot / 6.0))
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
    let typical = if tied.is_empty() { 1.0 } else { typical(terms.iter().map(|t| t.3 * 6.0).collect()) };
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
    // In one order whatever the machine, so a mesh is held the same to the bit each time it is.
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
    for _ in 0..SMOOTHED {
        let was = grown.clone();
        grown = (0..count)
            .into_par_iter()
            .map(|i| {
                let n = (1 + next[i].len()) as f64;
                [0, 1, 2]
                    .map(|r| [0, 1, 2].map(|c| (was[i][r][c] + next[i].iter().map(|&j| was[j][r][c]).sum::<f64>()) / n))
            })
            .collect();
    }
    let pull: Vec<f64> = (0..count)
        .map(|i| {
            members[i].iter().map(|&v| pulled.get(v).copied().unwrap_or(0.0)).fold(0.0, f64::max).max(1e-6)
                * degree[i].max(1e-6)
        })
        .collect();
    let mut lower: Vec<(usize, usize, f64)> = (0..count).map(|i| (i, i, degree[i] + pull[i])).collect();
    lower.extend(edges.iter().map(|&((a, b), w)| (b, a, -w)));
    let solver = Cholesky::factor(count, &lower)?;
    let mut x = t.clone();
    for _ in 0..hold.rounds {
        let turns: Vec<Turn> = cells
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
            .collect();
        let mut rhs: Vec<Vec3> = (0..count).map(|i| t[i].map(|v| pull[i] * v)).collect();
        let pushes: Vec<Vec3> = terms
            .par_iter()
            .map(|&(cell, a, b, w)| times(&turns[cell], times(&grown[cell], sub(p[a], p[b]))).map(|r| w * r))
            .collect();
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
