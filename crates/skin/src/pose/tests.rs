// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

const UP: Place = (STILL, [0.0, 1.0, 0.0]);
const DOUBLE: Place = ([[2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0]], [0.0; 3]);

#[test]
fn a_vertex_no_weight_counts_for_stays_at_rest() {
    let at = [1.0, 2.0, 3.0];
    for weights in [vec![], vec![(0, 0.0)], vec![(0, f64::NAN), (0, -1.0)], vec![(0, f64::INFINITY)]] {
        assert_eq!(posed(at, &weights, |_| Some(UP)), at);
        assert_eq!(blended(&weights, |_| Some(DOUBLE.0)), STILL);
    }
}

#[test]
fn weights_that_count_are_shares_of_their_sum_and_the_rest_are_dropped() {
    let weights = [(0, 1.0), (1, f64::NAN), (1, 3.0), (2, 0.0)];
    let place = |b: usize| [Some(UP), Some(DOUBLE), Some(DOUBLE)][b];
    assert_eq!(posed([1.0, 0.0, 0.0], &weights, place), [1.75, 0.25, 0.0]);
    assert_eq!(blended(&weights, |b| place(b).map(|p| p.0))[0][0], 1.75);
}

#[test]
fn a_bone_the_pose_lacks_stands_still() {
    let weights = [(0, 0.5), (9, 0.5)];
    assert_eq!(posed([0.0; 3], &weights, |b| (b == 0).then_some(UP)), [0.0, 0.5, 0.0]);
    assert_eq!(blended(&weights, |b| (b == 0).then_some(DOUBLE.0))[1][1], 1.5);
}
