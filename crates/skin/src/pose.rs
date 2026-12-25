// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Linear blend skinning of a vertex on the CPU.
//!
//! A vertex is moved by the weights that [count](crate::counts), each its share of their sum. One with none stays at
//! rest, and a bone the pose holds no place for stands still.

use crate::counts;

/// A bone's place in a pose: the turn and scale it applies to a point, then the move.
pub type Place = ([[f64; 3]; 3], [f64; 3]);

const STILL: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn counted(weights: &[(usize, f64)]) -> impl Iterator<Item = (usize, f64)> + '_ {
    let total: f64 = weights.iter().filter(|w| counts(w.1)).map(|w| w.1).sum();
    weights.iter().filter(|w| counts(w.1)).map(move |&(b, w)| (b, w / total))
}

fn turned(m: &[[f64; 3]; 3], p: [f64; 3]) -> [f64; 3] {
    m.map(|row| row[0] * p[0] + row[1] * p[1] + row[2] * p[2])
}

/// Where a vertex at rest at `at`, weighted to bones by `weights`, stands in the pose that `place` gives each bone.
pub fn posed(at: [f64; 3], weights: &[(usize, f64)], place: impl Fn(usize) -> Option<Place>) -> [f64; 3] {
    let mut out = None::<[f64; 3]>;
    for (b, w) in counted(weights) {
        let moved = place(b).map_or(at, |(m, t)| {
            let p = turned(&m, at);
            [p[0] + t[0], p[1] + t[1], p[2] + t[2]]
        });
        let sum = out.get_or_insert([0.0; 3]);
        (0..3).for_each(|k| sum[k] += w * moved[k]);
    }
    out.unwrap_or(at)
}

/// The turn and scale a vertex weighted to bones by `weights` takes from the turn `turn` gives each bone: what moves its
/// normal and its offsets.
pub fn blended(weights: &[(usize, f64)], turn: impl Fn(usize) -> Option<[[f64; 3]; 3]>) -> [[f64; 3]; 3] {
    let mut out = None::<[[f64; 3]; 3]>;
    for (b, w) in counted(weights) {
        let m = turn(b).unwrap_or(STILL);
        let sum = out.get_or_insert([[0.0; 3]; 3]);
        (0..3).for_each(|r| (0..3).for_each(|c| sum[r][c] += w * m[r][c]));
    }
    out.unwrap_or(STILL)
}

#[cfg(test)]
mod tests {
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
}
