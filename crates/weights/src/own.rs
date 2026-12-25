// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A piece's vertices with no weight given what the paint of their own welded island gives them.

use crate::influence::{blended, W};
use crate::weld::{fill, Shape};
use crate::{Weighted, Weights};

/// What a piece's vertices with no weight take from their own island.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Own {
    /// Each vertex with no weight on an island some vertex of which holds weight, with what it takes there.
    pub vertices: Vec<(usize, Weights)>,
    /// The vertices with no weight on an island none of whose vertices holds any.
    pub left: Vec<usize>,
}

/// The vertices of `piece` with no weight filled between the vertices of their island that hold some, each on the
/// labels its weights name; an island is welded by position, so a vertex split at a UV seam stays one with its twin.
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
