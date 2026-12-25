// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use contour_math::Vec3;

use crate::Piece;

fn piece(rows: usize, weights: impl Fn(Vec3) -> Weights) -> Piece {
    let at = |r: usize, c: usize| [c as f64 * 0.1, 0.1 + r as f64 * 0.1, 0.0];
    let positions: Vec<Vec3> = (0..rows).flat_map(|r| (0..2).map(move |c| at(r, c))).collect();
    let indices =
        (0..rows as u32 - 1).flat_map(|r| [2 * r, 2 * r + 1, 2 * r + 2, 2 * r + 2, 2 * r + 1, 2 * r + 3]).collect();
    let weights = positions.iter().map(|&p| weights(p)).collect();
    Piece { positions, indices, weights, ..Piece::default() }
}

#[test]
fn a_bare_vertex_takes_the_paint_around_it_leaning_to_the_nearer() {
    let p = piece(5, |at| {
        if at[1] < 0.15 {
            vec![(1, 1.0)]
        } else if at[1] > 0.45 {
            vec![(2, 1.0)]
        } else {
            Vec::new()
        }
    });
    let filled = own(&p.weighted());
    assert_eq!(filled.vertices.iter().map(|x| x.0).collect::<Vec<_>>(), (2..8).collect::<Vec<_>>());
    let share = |v: usize, bone: usize| {
        filled.vertices.iter().find(|x| x.0 == v).unwrap().1.iter().find(|w| w.0 == bone).map_or(0.0, |w| w.1)
    };
    assert!(share(2, 1) > share(4, 1) && share(4, 1) > share(6, 1) && share(6, 1) > 0.0);
    assert!((share(4, 1) + share(4, 2) - 1.0).abs() < 1e-9);
}

#[test]
fn a_bare_row_between_two_painted_rows_takes_each_as_its_neighbours_average_to() {
    let p = piece(3, |at| {
        if at[1] < 0.15 {
            vec![(1, 1.0)]
        } else if at[1] > 0.25 {
            vec![(2, 1.0)]
        } else {
            Vec::new()
        }
    });
    let filled = own(&p.weighted());
    let share =
        |v: usize| filled.vertices.iter().find(|x| x.0 == v).unwrap().1.iter().find(|w| w.0 == 1).map_or(0.0, |w| w.1);
    assert!((share(2) - 0.6).abs() < 1e-9 && (share(3) - 0.4).abs() < 1e-9, "{} {}", share(2), share(3));
}

#[test]
fn an_island_with_no_paint_is_left_a_twin_holds_its_twins_paint_and_paint_crosses_a_seam() {
    let mut p = piece(2, |_| vec![(1, 1.0)]);
    p.weights[2] = vec![(1, 0.0)];
    let beyond = piece(2, |_| Vec::new());
    let lifted = |q: Vec3, z: f64| [q[0], q[1] + 0.1, z];
    let first = p.positions.len() as u32;
    p.indices.extend(beyond.indices.iter().map(|&v| v + first));
    p.positions.extend(beyond.positions.iter().map(|&q| lifted(q, 0.0)));
    p.positions.extend(beyond.positions.iter().map(|&q| lifted(q, 1.0)));
    p.indices.extend(beyond.indices.iter().map(|&v| v + first + 4));
    p.weights.extend([vec![(2, 1.0)]].into_iter().chain(std::iter::repeat_n(Vec::new(), 7)));
    let filled = own(&p.weighted());
    assert_eq!(filled.vertices.iter().map(|x| x.0).collect::<Vec<_>>(), vec![2, 5, 6, 7]);
    assert_eq!((&filled.vertices[0].1, &filled.vertices[1].1), (&vec![(2, 1.0)], &vec![(1, 1.0)]));
    assert_eq!(filled.left, (8..12).collect::<Vec<_>>());
}
