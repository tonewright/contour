// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{held, Hold, Vec3};

fn sheet(n: usize) -> (Vec<Vec3>, Vec<u32>) {
    let positions: Vec<Vec3> = (0..n * n).map(|v| [(v % n) as f64 * 0.1, (v / n) as f64 * 0.1, 0.0]).collect();
    let mut indices = Vec::new();
    for y in 0..n as u32 - 1 {
        for x in 0..n as u32 - 1 {
            let at = y * n as u32 + x;
            indices.extend([at, at + 1, at + n as u32, at + 1, at + n as u32 + 1, at + n as u32]);
        }
    }
    (positions, indices)
}

#[test]
fn a_target_that_only_turns_and_moves_the_piece_is_held_exactly() {
    let (rest, indices) = sheet(5);
    let target: Vec<Vec3> = rest.iter().map(|p| [-p[1] + 1.0, p[0] + 2.0, p[2] - 0.5]).collect();
    let out = held(&rest, &indices, &target, &[], &vec![0.1; rest.len()], &[], Hold { rounds: 10 }).unwrap();
    assert!(out.iter().zip(&target).all(|(a, b)| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6)));
}

#[test]
fn a_crumpled_target_is_smoothed_into_the_rest_shape_and_a_seam_moves_as_one() {
    let (mut rest, mut indices) = sheet(7);
    rest.push(rest[24]);
    indices.iter_mut().filter(|i| **i == 24).take(2).for_each(|i| *i = 49);
    let mut target = rest.clone();
    target[24][2] = 0.3;
    target[49][2] = 0.3;
    let out = held(&rest, &indices, &target, &[], &vec![0.1; rest.len()], &[], Hold { rounds: 30 }).unwrap();
    assert!(out[24][2] < 0.15 && out[24][2] > 0.0, "{:?}", out[24]);
    assert_eq!(out[24], out[49]);
    assert!(out[23][2] > 0.0 && out[0][2].abs() < out[23][2]);
}

#[test]
fn a_surface_tied_to_another_stays_on_its_side_where_untied_it_would_pass_through() {
    let (skin, indices) = sheet(5);
    let cloth: Vec<Vec3> = skin.iter().map(|p| [p[0], p[1], 0.01]).collect();
    let rest: Vec<Vec3> = skin.iter().chain(&cloth).copied().collect();
    let both: Vec<u32> = indices.iter().copied().chain(indices.iter().map(|i| i + 25)).collect();
    let mut target = rest.clone();
    target.iter_mut().take(25).for_each(|p| p[2] += 0.2);
    let tied: Vec<(usize, usize)> = (0..25).map(|v| (v + 25, v)).collect();
    let loose = held(&rest, &both, &target, &[], &vec![0.01; rest.len()], &[], Hold { rounds: 30 }).unwrap();
    let joined = held(&rest, &both, &target, &[], &vec![0.01; rest.len()], &tied, Hold { rounds: 30 }).unwrap();
    let gap = |out: &[Vec3]| out[25 + 12][2] - out[12][2];
    assert!(gap(&loose) < 0.0 && gap(&joined) > 0.0, "{} {}", gap(&loose), gap(&joined));
}

#[test]
fn a_stretch_along_one_way_lengthens_the_piece_that_way_and_keeps_its_width() {
    let (rest, indices) = sheet(6);
    let target: Vec<Vec3> = rest.iter().map(|p| [p[0] * 1.5, p[1], p[2]]).collect();
    let along = [[1.5, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let out =
        held(&rest, &indices, &target, &vec![along; rest.len()], &vec![0.001; rest.len()], &[], Hold { rounds: 20 })
            .unwrap();
    let span = |at: usize| {
        out.iter().map(|p| p[at]).fold(f64::MIN, f64::max) - out.iter().map(|p| p[at]).fold(f64::MAX, f64::min)
    };
    assert!((span(0) - 0.75).abs() < 1e-3 && (span(1) - 0.5).abs() < 1e-3, "{} {}", span(0), span(1));
}
