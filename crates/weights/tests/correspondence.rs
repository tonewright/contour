// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use contour_math::{cross, sub, triangles::Triangles};
use contour_weights::{influence::blended, seam::Surface, weld, Weighted};

#[test]
fn eligible_sheet_and_competitor_keep_the_original_indices_and_barycentrics() {
    // At the fold, the lower sheet faces away. The next two faces overlap at equal distance.
    let face = |z| [[0., 0., z], [1., 0., z], [0., 1., z]];
    let mut back = face(0.);
    back.swap(1, 2);
    let mut reversed = face(0.125);
    reversed.swap(1, 2);
    let top = face(0.125);
    let fold = [[back[2], back[1], top[2]], [back[2], top[2], top[1]]];
    let triangles = [face(f64::NAN), back, top, top, reversed, face(0.5), fold[0], fold[1]];
    let tree = Triangles::new(triangles.to_vec());
    let p = [0.25, 0.125, 0.];
    let front = |i: usize, _: [f64; 3]| {
        let [a, b, c] = triangles[i];
        cross(sub(b, a), sub(c, a))[2] > 0.
    };
    assert_eq!(tree.nearest(p, 0., |_, _| true).unwrap().triangle, 1);
    assert_eq!(tree.nearest(p, 0., front), None);
    assert_eq!(tree.nearest(p, 0.125_f64.next_down(), front), None);
    let first = tree.nearest(p, 0.125, front).unwrap();
    assert_eq!((first.triangle, first.distance, first.shares), (2, 0.125, [0.625, 0.25, 0.125]));
    assert_eq!(tree.nearest(p, 0.125, |i, b| front(i, b) && b[0] < 0.625), None);
    let region = [0, 0, 1, 2, 2, 2, 0, 0];
    let other = tree.nearest(p, 0.125, |i, b| region[i] != region[first.triangle] && front(i, b)).unwrap();
    assert_eq!((other.triangle, other.distance, other.shares), (3, first.distance, first.shares));
    assert_eq!(tree.nearest(p, 0.125, |i, b| i == 4 && front(i, b)), None);
    assert_eq!(tree.nearest(p, 1., |_, _| false), None);
    let flipped = tree.nearest(p, 0.125, |i, _| i == 4).unwrap();
    assert_eq!(flipped.shares, [0.625, 0.125, 0.25]);
}

#[test]
fn existing_surface_reports_facing_after_projection_and_keeps_eight_influences() {
    let v = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 0.125], [1., 0., 0.125], [0., 1., 0.125]];
    let n = [[0., 0., -1.]; 3].into_iter().chain([[0., 0., 1.]; 3]).collect();
    let mut weights = vec![(0..32).map(|i| (i, 1.)).collect(); 3];
    weights.extend(vec![vec![(99, 1.)]; 3]);
    let surface = Surface::new(&v, n, vec![[0, 2, 1], [3, 4, 5]], weights, 0.25, 0.5);
    let hit = surface.under([0., 0., 0.], [0., 0., 1.]).unwrap();
    assert!(!hit.faces);
    assert_eq!(hit.weights.get(), (0..8).map(|i| (i, 0.125)).collect::<Vec<_>>());
    assert_eq!(surface.weights_at(v[0], 32).unwrap().len(), 32);
    let mut kept = Vec::new();
    let loss = contour_skin::heaviest([(7, 1.), (3, 2.), (7, 1.), (9, 2.)], 2, &mut kept);
    assert_eq!(kept, [(7, 0.5), (3, 0.5)]);
    assert_eq!(loss, 1. / 3.);
}

#[test]
fn existing_weld_and_smoothing_keep_their_grid_and_double_self_weight() {
    let v = [[0.; 3], [1., 0., 0.], [0., 1., 0.], [1e-6, 0., 0.]];
    let piece = Weighted { positions: &v, normals: &[], indices: &[0, 1, 2], weights: &[] };
    let shape = weld::Shape::of(&[piece]).0;
    assert_eq!(shape.node(0), [0, 1, 2, 0]);
    let before: Vec<_> = (0..3).map(|n| blended([(n, 1.)].into_iter())).collect();
    let all = weld::smooth(&shape, &before, 1);
    assert_eq!(all[0].get(), [(1, 0.25), (2, 0.25), (0, 0.5)]);
    let masked = weld::smooth_only(&shape, &before, &[true, false, false], 1);
    assert!(all[0].same(&masked[0]));
    assert!(before[1].same(&masked[1]) && before[2].same(&masked[2]));
}

#[test]
fn legacy_contact_prefers_proximity_through_one_millimetre_then_facing_within_twice_the_gap() {
    let up = [0., 0., 1.];
    let piece = Weighted { positions: &[[0.; 3]], normals: &[up], indices: &[], weights: &[] };
    let shape = weld::Shape::of(&[piece]).0;
    let chosen = |near, far| {
        let v = [[0., 0., near], [1., 0., near], [0., 1., near], [0., 0., far], [1., 0., far], [0., 1., far]];
        let normals = [[0., 0., -1.]; 3].into_iter().chain([up; 3]).collect();
        let surface = Surface::new(&v, normals, vec![[0, 2, 1], [3, 4, 5]], vec![], 1., 0.5);
        contour_weights::seam::touches(&shape, &piece, &surface, &[0])[0].1.as_ref().unwrap().triangle
    };
    assert_eq!(chosen(0.001, 0.0015), 0);
    assert_eq!(chosen(0.001_f64.next_up(), 0.0015), 1);
    assert_eq!(chosen(0.002, 0.004), 1);
    assert_eq!(chosen(0.002, 0.004_f64.next_up()), 0);
}
