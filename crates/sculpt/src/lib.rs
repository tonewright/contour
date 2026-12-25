// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Shape edits over a mesh's surface: how far an edit reaches, measured along the
//! surface so one lip never drags the other, and an edit made on a posed frame carried back to the rest pose through
//! the inverse of each vertex's blended skinning.

mod brush;
mod held;

pub use brush::{falloff, Brush};
pub use held::{held, Hold};

/// A point or an offset.
pub type Vec3 = [f64; 3];

/// How a pose turns and scales a bone's points, row by row; the move it adds does not change an offset.
pub type Turn = [[f64; 3]; 3];

/// The offset at rest that a pose skinning a vertex by its `weights` (bone and weight) over `turns` carries onto
/// `by`, an offset made in that pose: the inverse of the vertex's blended turn ([`contour_skin::blended`]). None where
/// the blend flattens a direction.
pub fn unposed(by: Vec3, weights: &[(usize, f64)], turns: &[Turn]) -> Option<Vec3> {
    let back = contour_math::inverse(&contour_skin::blended(weights, |b| turns.get(b).copied()))?;
    Some([0, 1, 2].map(|r| back[r][0] * by[0] + back[r][1] * by[1] + back[r][2] * by[2]))
}

#[cfg(test)]
mod tests;
