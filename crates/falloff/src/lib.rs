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
mod tests {
    use super::*;

    fn slope(f: fn(f64) -> f64, t: f64) -> f64 {
        (f(t + 1e-4) - f(t - 1e-4)) / 2e-4
    }

    fn bend(f: fn(f64) -> f64, t: f64) -> f64 {
        (f(t + 1e-3) - 2.0 * f(t) + f(t - 1e-3)) / 1e-6
    }

    #[test]
    fn rise_runs_from_none_to_all_through_a_half_and_holds_outside() {
        assert_eq!((rise(-1.0), rise(0.0), rise(0.5), rise(1.0), rise(2.0)), (0.0, 0.0, 0.5, 1.0, 1.0));
        assert!((rise(0.25) - 0.15625).abs() < 1e-12);
        assert!((-10..=110)
            .map(|t| f64::from(t) / 100.0)
            .all(|t| (f64::from(rise_single(t as f32)) - rise(t)).abs() < 1e-6));
        assert!((ease(0.25) - 0.84375).abs() < 1e-12);
    }

    #[test]
    fn smooth_falls_through_a_half_with_no_slope_or_bend_at_its_ends() {
        assert_eq!((smooth(-1.0), smooth(0.0), smooth(0.5), smooth(1.0), smooth(2.0)), (1.0, 1.0, 0.5, 0.0, 0.0));
        assert!((smooth(0.25) - 0.896484375).abs() < 1e-12);
        assert!((-10..=110)
            .map(|t| f64::from(t) / 100.0)
            .all(|t| (f64::from(smooth_single(t as f32)) - smooth(t)).abs() < 1e-6));
        for t in [0.0, 1.0] {
            assert!(slope(smooth, t).abs() < 1e-3 && bend(smooth, t).abs() < 0.05, "{t}");
        }
        assert!(bend(ease, 0.0).abs() > 1.0);
    }

    #[test]
    fn each_slope_is_its_falloff_s_derivative_and_none_outside() {
        for t in [0.1, 0.3, 0.5, 0.7, 0.9] {
            assert!(
                (smooth_slope(t) - slope(smooth, t)).abs() < 1e-5 && (rise_slope(t) - slope(rise, t)).abs() < 1e-5,
                "{t}"
            );
        }
        assert_eq!((smooth_slope(-0.5), smooth_slope(1.5), rise_slope(-0.5), rise_slope(1.5)), (0.0, 0.0, 0.0, 0.0));
    }
}
