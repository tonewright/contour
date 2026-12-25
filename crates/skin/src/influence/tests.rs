// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn kept(pairs: &[(u16, f64)], keep: usize) -> Vec<(u16, f64)> {
    let mut out = Vec::new();
    heaviest(pairs.iter().copied(), keep, &mut out);
    out
}

#[test]
fn only_a_finite_weight_above_zero_counts() {
    assert!(counts(1e-30));
    assert!([0.0, -0.5, f64::NAN, f64::INFINITY].into_iter().all(|w| !counts(w)));
}

#[test]
fn a_bone_named_twice_is_one_influence_and_the_kept_weigh_one_in_the_order_they_came() {
    assert_eq!(kept(&[(9, 0.25), (3, f64::NAN), (5, 0.5), (9, 0.25), (4, 0.0), (6, -1.0)], 8), [(9, 0.5), (5, 0.5)]);
    assert_eq!(kept(&[(2, 3.0), (1, 1.0)], 8), [(2, 0.75), (1, 0.25)]);
}

#[test]
fn what_is_dropped_is_said_as_a_share_of_the_whole_and_half_a_byte_of_it_is_felt() {
    let mut out = Vec::new();
    assert_eq!(heaviest([(1u16, 3.0), (2, 1.0)], 1, &mut out), 0.25);
    assert_eq!(heaviest([(1u16, 3.0), (2, 1.0)], 2, &mut out), 0.0);
    assert_eq!(heaviest([(1u16, 3.0)], 0, &mut out), 0.0);
    assert!(felt(0.5 / 255.0) && !felt(0.49 / 255.0));
}

#[test]
fn past_keep_the_lightest_go_and_of_two_alike_the_higher_bone() {
    assert_eq!(kept(&[(7, 0.2), (1, 0.1), (4, 0.4), (2, 0.1), (5, 0.2)], 3), [(7, 0.25), (4, 0.5), (5, 0.25)]);
    assert_eq!(kept(&[(6, 1.0), (3, 1.0), (8, 1.0)], 2), [(6, 0.5), (3, 0.5)]);
}

#[test]
fn nothing_that_counts_is_no_influence_and_no_bytes() {
    assert!(kept(&[(1, 0.0), (2, f64::NAN)], 8).is_empty());
    let mut out = [9u8; 3];
    bytes::<u16>(&[], &mut out[..0]);
    shares(&[0, 0, 0], &mut out);
    assert_eq!(out, [0; 3]);
}

#[test]
fn shares_are_rounded_then_brought_to_255_where_rounding_moved_furthest_the_earlier_first() {
    let shared = |parts: &[u64]| {
        let mut out = vec![0u8; parts.len()];
        shares(parts, &mut out);
        out
    };
    assert_eq!(shared(&[1, 1, 1, 1]), [63, 64, 64, 64]);
    assert_eq!(shared(&[1; 7]), [37, 37, 37, 36, 36, 36, 36]);
}

#[test]
fn float_weights_take_the_shares_of_their_parts() {
    let mut out = [0u8; 3];
    bytes(&[(0u16, 0.5), (1, 0.5), (2, 0.0)], &mut out);
    assert_eq!(out, [127, 128, 0]);
    bytes(&[(0u16, 0.3), (1, 0.6), (2, 0.1)], &mut out);
    assert_eq!(out, [76, 153, 26]);
}
