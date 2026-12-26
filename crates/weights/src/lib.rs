// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Transfer, fill and smooth skin weights across welded mesh pieces.

pub mod bounded;
pub mod influence;
pub mod own;
pub mod seam;
pub mod weld;

use contour_math::Vec3;

/// A vertex's bones and their weights.
pub type Weights = Vec<(usize, f64)>;

/// Borrowed mesh data. Positions, normals and weight rows use the same vertex indices.
#[derive(Clone, Copy)]
pub struct Weighted<'a> {
    /// Vertex positions in a shared coordinate system.
    pub positions: &'a [Vec3],
    /// Unit normals or zeros. Missing trailing normals count as zero.
    pub normals: &'a [Vec3],
    /// Three vertex indices per triangle.
    pub indices: &'a [u32],
    /// Bone IDs and weights per vertex. An empty row means unweighted.
    pub weights: &'a [Weights],
}

#[cfg(test)]
#[derive(Default)]
pub(crate) struct Piece {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub weights: Vec<Weights>,
}

#[cfg(test)]
impl Piece {
    pub fn weighted(&self) -> Weighted<'_> {
        Weighted { positions: &self.positions, normals: &self.normals, indices: &self.indices, weights: &self.weights }
    }
}
