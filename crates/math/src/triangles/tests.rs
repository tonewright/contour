// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

fn floor(at: f64, across: usize) -> Vec<[Vec3; 3]> {
    (0..across)
        .flat_map(|x| {
            (0..across).flat_map(move |y| {
                let (x, y) = (x as f64, y as f64);
                [
                    [[x, y, at], [x + 1.0, y, at], [x, y + 1.0, at]],
                    [[x + 1.0, y, at], [x + 1.0, y + 1.0, at], [x, y + 1.0, at]],
                ]
            })
        })
        .collect()
}

#[test]
fn a_point_finds_the_triangle_under_it_at_its_barycentric_weights() {
    let found = Triangles::new(floor(0.0, 8)).nearest([2.25, 3.25, 1.0], f64::INFINITY, |_, _| true).unwrap();
    assert_eq!(found.distance, 1.0);
    assert_eq!(found.shares, [0.5, 0.25, 0.25]);
}

#[test]
fn a_triangle_much_wider_than_the_rest_is_found_from_past_its_vertices() {
    let mut all = floor(0.0, 8);
    all.push([[-100.0, -100.0, 5.0], [100.0, -100.0, 5.0], [0.0, 100.0, 5.0]]);
    let grid = Triangles::new(all);
    assert_eq!(grid.nearest([40.0, 0.0, 5.5], 1.0, |_, _| true).map(|f| f.triangle), Some(128));
}

#[test]
fn nothing_past_the_reach_is_found_and_a_point_far_past_them_finds_their_edge() {
    let grid = Triangles::new(floor(0.0, 4));
    assert_eq!(grid.nearest([2.0, 2.0, 3.0], 2.5, |_, _| true), None);
    assert!(grid.nearest([2.0, 2.0, 3.0], 3.0, |_, _| true).is_some());
    assert!(grid.nearest([200.0, 2.0, 0.0], f64::INFINITY, |_, _| true).is_some());
}

#[test]
fn a_point_is_taken_only_as_keep_says_and_a_nearer_one_it_turns_down_does_not_end_the_search() {
    let mut all = floor(0.0, 4);
    let first_far = all.len();
    all.extend(floor(0.5, 4));
    let grid = Triangles::new(all);
    let found = grid.nearest([1.25, 1.25, 0.45], 2.0, |t, _| t < first_far).unwrap();
    assert!(found.triangle < first_far && (found.distance - 0.45).abs() < 1e-12);
    assert_eq!(grid.nearest([1.25, 1.25, 0.45], 2.0, |_, _| false), None);
}

#[test]
fn of_two_alike_far_the_lower_triangle_wins_and_a_box_of_a_tie_is_still_opened() {
    let side = |x: f64| [[x, 0.0, 0.0], [x, 1.0, 0.0], [x, 0.0, 1.0]];
    let mut all: Vec<[Vec3; 3]> = (0..4).map(|n| side(10.0 + n as f64)).collect();
    all.push(side(1.0));
    all.extend((0..4).map(|n| side(-10.0 - n as f64)));
    all.push(side(-1.0));
    let grid = Triangles::new(all.clone());
    assert_eq!(grid.nearest([0.0, 0.25, 0.25], f64::INFINITY, |_, _| true).map(|f| f.triangle), Some(4));
    assert_eq!(grid.nearest([0.0, 0.25, 0.25], f64::INFINITY, |t, _| t != 4).map(|f| f.triangle), Some(9));
    let turned = Triangles::new(all.iter().map(|t| t.map(|p| [-p[0], p[1], p[2]])).collect());
    assert_eq!(turned.nearest([0.0, 0.25, 0.25], f64::INFINITY, |_, _| true).map(|f| f.triangle), Some(4));
}

#[test]
fn a_point_in_the_middle_of_a_long_row_opens_the_boxes_nearest_it_first() {
    let along = |n: usize| {
        let z = 4.0 * (256 - n) as f64 * if n.is_multiple_of(2) { 1.0 } else { -1.0 };
        [[0.001, 5000.0, z], [3.0, 5000.0, z], [0.001, 5010.0, z]]
    };
    let row = Triangles::new((0..256).map(along).collect());
    let asked = std::cell::Cell::new(0);
    let found = row.nearest([1.0, 5001.0, 0.0], f64::INFINITY, |_, _| {
        asked.set(asked.get() + 1);
        true
    });
    assert_eq!(found.map(|f| f.triangle), Some(255));
    assert!(asked.get() <= LEAF, "{}", asked.get());
}

#[test]
fn their_scale_is_the_middle_width_unless_they_lie_too_far_apart_for_it() {
    let wide = |at: f64, w: f64| [[at, 0.0, 0.0], [at + w, 0.0, 0.0], [at, w, 0.0]];
    assert_eq!(Triangles::new(vec![wide(0.0, 1.0), wide(0.0, 2.0), wide(0.0, 3.0), wide(0.0, 5.0)]).width(), 3.0);
    assert_eq!(Triangles::new(vec![wide(0.0, 1.0), wide(639.0, 1.0)]).width(), 10.0);
    assert_eq!(Triangles::new(vec![wide(0.0, 1.0), wide(f64::INFINITY, 1.0)]).width(), 1.0);
}

#[test]
fn every_point_finds_what_a_look_at_every_triangle_finds() {
    let mut all = floor(0.0, 16);
    all.extend(floor(0.3, 16).iter().map(|t| t.map(|p| [p[1] * 0.5, p[0] * 0.5, p[2]])));
    let grid = Triangles::new(all.clone());
    for n in 0..200 {
        let p = [(n * 7 % 31) as f64 * 0.7 - 2.0, (n * 13 % 29) as f64 * 0.7 - 2.0, (n * 5 % 11) as f64 * 0.2 - 1.0];
        let every = all
            .iter()
            .map(|t| {
                let d = sub(closest(p, *t).0, p);
                dot(d, d).sqrt()
            })
            .fold(f64::INFINITY, f64::min);
        assert_eq!(grid.nearest(p, f64::INFINITY, |_, _| true).unwrap().distance, every, "{p:?}");
    }
}

#[test]
fn a_triangle_that_is_not_finite_is_never_found() {
    let grid = Triangles::new(vec![
        [[f64::NAN, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]],
    ]);
    assert_eq!(grid.nearest([0.0, 0.0, 0.0], f64::INFINITY, |_, _| true).map(|f| f.triangle), Some(1));
    assert_eq!(Triangles::new(Vec::new()).nearest([0.0; 3], f64::INFINITY, |_, _| true), None);
}

#[test]
fn a_box_reaches_the_points_within_the_reach_of_its_faces_and_corners_and_an_empty_one_none() {
    let cube = Bounds::round([[0.0; 3], [1.0, 2.0, 4.0]].into_iter());
    assert!(cube.reaches([0.5, 1.0, 2.0], 0.0));
    assert!(cube.reaches([1.5, 1.0, 2.0], 0.5));
    assert!(!cube.reaches([1.75, 1.0, 2.0], 0.5));
    assert!(cube.reaches([-0.5, -0.5, 4.5], 0.875));
    assert!(!cube.reaches([-0.5, -0.5, 4.5], 0.85));
    assert!(!Bounds::round(std::iter::empty()).reaches([0.0; 3], 1e100));
}

#[test]
fn collapsed_edges_still_project_onto_the_remaining_segment() {
    let a = [0.; 3];
    let b = [2., 0., 0.];
    let p = [0.5, 1., 0.];
    for corners in [[a, a, b], [a, b, a], [a, b, b], [b, a, a], [b, b, a], [b, a, b]] {
        let hit = Triangles::new(vec![corners]).nearest(p, 1., |_, _| true).unwrap();
        assert_eq!(hit.distance, 1.);
        assert_eq!(hit.shares.iter().sum::<f64>(), 1.);
        assert_eq!((0..3).map(|i| hit.shares[i] * corners[i][0]).sum::<f64>(), 0.5);
    }
    assert_eq!(closest(p, [a; 3]).0, a);
}

#[test]
fn a_rounded_reach_includes_a_corner_even_when_its_square_rounds_down() {
    let p = [1.; 3];
    let reach = 3.0_f64.sqrt();
    assert!(reach * reach < 3.0);
    let at = [0.; 3];
    assert!(Bounds::round([at].into_iter()).reaches(p, reach));
    assert_eq!(crate::kdtree::Near::new(vec![at]).nearest_where(p, reach, |_| true), Some(0));
    assert!(!Bounds::round(std::iter::empty()).reaches(p, f64::INFINITY));
    let tree = Triangles::new(vec![[at; 3]; 10]);
    assert_eq!(tree.nearest(p, reach, |_, _| true).unwrap().triangle, 0);
    for r in [reach.next_down(), reach, reach.next_up()] {
        let expected = r >= reach;
        assert_eq!(tree.nearest(p, r, |_, _| true).is_some(), expected);
        assert_eq!(Bounds::round([at].into_iter()).reaches(p, r), expected);
        assert_eq!(crate::kdtree::Near::new(vec![at]).nearest_where(p, r, |_| true).is_some(), expected);
    }
    for r in [-1., f64::NAN] {
        assert!(!Bounds::round([at].into_iter()).reaches(at, r));
        assert!(tree.nearest(at, r, |_, _| true).is_none());
        assert!(crate::kdtree::Near::new(vec![at]).nearest_where(at, r, |_| true).is_none());
    }
}
