// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Cubic and quintic interpolation curves for a normalized distance `t` clamped to `0..=1`.

/// Cubic smoothstep, rising from zero to one with zero slope at both endpoints.
#[inline]
pub fn rise(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Single-precision version of [`rise`].
#[inline]
pub fn rise_single(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Cubic falloff `1 − t²(3 − 2t)` with zero slope at both endpoints.
#[inline]
pub fn ease(t: f64) -> f64 {
    1.0 - rise(t)
}

/// Quintic falloff from one to zero, with zero first and second derivatives at both endpoints.
#[inline]
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

/// Single-precision version of [`smooth`].
#[inline]
pub fn smooth_single(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

/// Derivative of [`rise`], zero outside `0..=1`.
#[inline]
pub fn rise_slope(t: f64) -> f64 {
    if (0.0..=1.0).contains(&t) {
        6.0 * t * (1.0 - t)
    } else {
        0.0
    }
}

/// Derivative of [`smooth`], zero outside `0..=1`.
#[inline]
pub fn smooth_slope(t: f64) -> f64 {
    if (0.0..=1.0).contains(&t) {
        -30.0 * t * t * (1.0 - t) * (1.0 - t)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests;
