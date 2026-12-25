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
mod tests;
