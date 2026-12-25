// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! How much of an edit a point takes by `t`, its share of the edit's reach, each held to `0..=1` outside it.

/// `t²(3 − 2t)`: 0 at 0 rising to 1 at 1, flat at both ends.
#[inline]
pub fn rise(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// [`rise`] in `f32`, of many points in step.
#[inline]
pub fn rise_single(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `1 − t²(3 − 2t)`: a brush's ease, flat at both ends but bending at once, which a large step shows as a ring.
#[inline]
pub fn ease(t: f64) -> f64 {
    1.0 - rise(t)
}

/// `1 − t³(10 − 15t + 6t²)`: falls from 1 to 0 with its slope and its bend both 0 at either end.
#[inline]
pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

/// [`smooth`] in `f32`, of many points in step.
#[inline]
pub fn smooth_single(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - t * t * t * (10.0 - 15.0 * t + 6.0 * t * t)
}

/// The slope of [`rise`] by `t`: `6t(1 − t)`, and 0 outside `0..=1`.
#[inline]
pub fn rise_slope(t: f64) -> f64 {
    if (0.0..=1.0).contains(&t) {
        6.0 * t * (1.0 - t)
    } else {
        0.0
    }
}

/// The slope of [`smooth`] by `t`: `−30t²(1 − t)²`, and 0 outside `0..=1`.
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
