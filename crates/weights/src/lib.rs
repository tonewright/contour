// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A mesh's pieces welded by position into one surface, and the weights carried over it: filled from the points that
//! hold them, smoothed, taken from a surface a piece touches or lies on, and cut to the bones a vertex keeps.

pub mod influence;
pub mod own;
pub mod seam;
pub mod weld;

use contour_math::Vec3;

/// A vertex's bones and their weights.
pub type Weights = Vec<(usize, f64)>;

/// A piece as the passes read it: its vertices' positions, normals and weights, and its triangles' corners.
#[derive(Clone, Copy)]
pub struct Weighted<'a> {
    /// Where each vertex stands.
    pub positions: &'a [Vec3],
    /// Unit, or zero; shorter than `positions` where the piece has none.
    pub normals: &'a [Vec3],
    /// Three a triangle, by vertex.
    pub indices: &'a [u32],
    /// Each vertex's bones and weights; empty for a vertex with none.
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
