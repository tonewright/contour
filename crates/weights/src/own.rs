// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Fill missing weights within each connected component.

use crate::influence::{blended, W};
use crate::weld::{fill, Shape};
use crate::{Weighted, Weights};

/// Results of filling unweighted vertices on a welded mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Own {
    /// Filled vertex indices and their new weights.
    pub vertices: Vec<(usize, Weights)>,
    /// Vertices in components with no painted weights.
    pub left: Vec<usize>,
}

/// Fill missing weights using painted neighbours in the same component.
/// Vertices split at a UV seam share a point if their weld keys match.
pub fn own(piece: &Weighted) -> Own {
    let (shape, _) = Shape::of(std::slice::from_ref(piece));
    let weighs = |v: usize| blended(piece.weights[v].iter().copied());
    let painted =
        |n: usize| shape.members[n].iter().map(|&(_, v)| weighs(v)).find(|w| !w.is_empty()).unwrap_or_default();
    let mut cur: Vec<W> = (0..shape.members.len()).map(painted).collect();
    let held: Vec<bool> = cur.iter().map(|w| !w.is_empty()).collect();
    let island: Vec<bool> = shape.groups.iter().map(|g| g.iter().any(|&n| held[n])).collect();
    let inside: Vec<usize> = (0..held.len()).filter(|&n| !held[n] && island[shape.group[n]]).collect();
    fill(&shape, &mut cur, &held, &inside);
    let mut out = Own::default();
    for (n, members) in shape.members.iter().enumerate() {
        let bare = members.iter().map(|&(_, v)| v).filter(|&v| weighs(v).is_empty());
        if !island[shape.group[n]] {
            out.left.extend(bare);
            continue;
        }
        out.vertices.extend(bare.map(|v| (v, cur[n].get().to_vec())));
    }
    out.vertices.sort_unstable_by_key(|w| w.0);
    out.left.sort_unstable();
    out
}

#[cfg(test)]
mod tests;
