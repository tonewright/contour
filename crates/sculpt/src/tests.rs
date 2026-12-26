// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{falloff, unposed, Turn, Vec3};

fn lips() -> (Vec<Vec3>, Vec<u32>) {
    let mut positions: Vec<Vec3> = (0..5).map(|v| [v as f64 * 0.01, 0.0, 0.0]).collect();
    positions.extend((0..5).map(|v| [v as f64 * 0.01, 0.0, 0.002]));
    positions.push([0.02, 0.0, 0.0]);
    let mut indices: Vec<u32> = (0..3u32).flat_map(|v| [v, v + 1, v + 2]).collect();
    indices.extend((5..8u32).flat_map(|v| [v, v + 1, v + 2]));
    indices.extend([3, 10, 4]);
    (positions, indices)
}

#[test]
fn an_edit_reaches_along_its_surface_easing_to_nothing_at_its_radius_and_never_to_a_surface_beside_it() {
    let (positions, indices) = lips();
    let reached = falloff(&positions, &indices, 2, 0.015);
    let share = |v: usize| reached.iter().find(|r| r.0 == v).map(|r| r.1);
    assert_eq!(share(2), Some(1.0));
    assert!(share(1).is_some_and(|s| s > 0.0 && s < 1.0) && (share(1).unwrap() - share(3).unwrap()).abs() < 1e-12);
    assert_eq!(share(10), Some(1.0));
    assert_eq!((share(0), share(4)), (None, None));
    assert!((5..10).all(|v| share(v).is_none()));
}

#[test]
fn an_offset_made_on_a_posed_frame_lands_there_exactly_once_skinned_from_rest() {
    let turns: [Turn; 2] =
        [[[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]], [[1.2, 0.0, 0.0], [0.0, 1.0, 0.3], [0.0, 0.0, 0.9]]];
    let weights = [(0, 0.25), (1, 0.75)];
    let skinned = |p: Vec3| {
        let mut out = [0.0; 3];
        for &(b, w) in &weights {
            for r in 0..3 {
                out[r] += w * (turns[b][r][0] * p[0] + turns[b][r][1] * p[1] + turns[b][r][2] * p[2]);
            }
        }
        out
    };
    let (rest, by) = ([0.1, 0.2, 0.3], [0.01, -0.02, 0.005]);
    let back = unposed(by, &weights, &turns).unwrap();
    let (moved, was) = (skinned([0, 1, 2].map(|k| rest[k] + back[k])), skinned(rest));
    assert!((0..3).all(|k| (moved[k] - was[k] - by[k]).abs() < 1e-12));
    assert_eq!(unposed(by, &[(0, 0.5), (2, 0.5)], &[[[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]]), None);
}

#[test]
fn cached_samples_reset_between_centres_and_preserve_split_vertices() {
    let (positions, indices) = lips();
    let mut brush = super::Brush::new(&positions, &indices);
    assert_eq!(brush.sample(10, 0.), [(2, 1.), (10, 1.)]);
    assert!(brush.sample(0, -1.).is_empty());
    assert!(brush.sample(99, 1.).is_empty());
    assert_eq!(brush.sample(7, f64::INFINITY), [(5, 1.), (6, 1.), (7, 1.), (8, 1.), (9, 1.)]);
    for c in [0, 1, 10, 3, 8, 2] {
        let row = if c == 10 { 2 } else { c };
        let expected: Vec<_> = positions
            .iter()
            .enumerate()
            .filter(|(i, _)| (5..10).contains(i) == (5..10).contains(&row))
            .map(|(i, p)| (i, contour_falloff::ease((p[0] - positions[c][0]).abs() / 0.05)))
            .collect();
        let actual = brush.sample(c, 0.05);
        assert_eq!(actual.len(), expected.len());
        for (&(i, w), (j, v)) in actual.iter().zip(expected) {
            assert_eq!(i, j);
            assert!((w - v).abs() < 1e-14);
        }
    }
}

#[test]
fn sculpt_points_merge_signed_zero_but_keep_nearby_detail_in_encounter_order() {
    let positions = [[1., 0., 0.], [0.; 3], [1., -0., 0.], [1. + 1e-8, 0., 0.], [-0.; 3]];
    assert_eq!(super::point_ids(&positions).collect::<Vec<_>>(), [0, 1, 0, 2, 1]);
    let target = [[2.; 3], [0.; 3], [4.; 3], [7.; 3], [2.; 3]];
    let fit = super::held(&positions, &[], &target, &[], &[], &[], super::Hold { rounds: 0 }).unwrap();
    assert_eq!(fit, [[3.; 3], [1.; 3], [3.; 3], [7.; 3], [1.; 3]]);
}
