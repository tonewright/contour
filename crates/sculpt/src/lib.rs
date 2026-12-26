// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Sample brush strokes along mesh edges, deform surfaces and convert posed edits to rest space.

mod brush;
mod held;

pub use brush::{falloff, Brush};
pub use held::{held, Hold};

/// A position or displacement.
pub type Vec3 = contour_math::Vec3;

/// The linear part of a bone transform, in row-major order.
pub type Turn = contour_math::Mat3;

// Both sculpt operations merge exact duplicates, including signed zeros. Grid rounding would merge nearby detail.
fn point_ids(positions: &[Vec3]) -> impl Iterator<Item = usize> + '_ {
    let mut ids = fx_hash::FxMap::default();
    ids.reserve(positions.len());
    positions.iter().map(move |&position| {
        let next = ids.len();
        *ids.entry(contour_math::point_key(position)).or_insert(next)
    })
}

/// Convert a posed displacement `by` to rest space using the inverse blended bone transform.
/// Missing bones use identity. Returns `None` if the blend is singular.
pub fn unposed(by: Vec3, weights: &[(usize, f64)], turns: &[Turn]) -> Option<Vec3> {
    let back = contour_math::inverse(&contour_skin::blended(weights, |b| turns.get(b).copied()))?;
    Some(contour_math::mat_vec(&back, by))
}

#[cfg(test)]
mod tests;
