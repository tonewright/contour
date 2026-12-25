// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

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
