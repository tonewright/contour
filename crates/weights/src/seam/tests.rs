// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::Piece;

const UP: Vec3 = [0.0, 0.0, 1.0];

fn strip(xs: &[f64], y: f64, weights: impl Fn(f64) -> Weights) -> (Vec<Vec3>, Vec<[u32; 3]>, Vec<Weights>) {
    let positions: Vec<Vec3> = xs.iter().flat_map(|&x| [[x, y, 0.0], [x, y + 0.1, 0.0]]).collect();
    let corners = (0..xs.len() as u32 - 1)
        .flat_map(|i| [[2 * i, 2 * i + 2, 2 * i + 1], [2 * i + 1, 2 * i + 2, 2 * i + 3]])
        .collect();
    let weighed = positions.iter().map(|p| weights(p[0])).collect();
    (positions, corners, weighed)
}

fn surface(xs: &[f64], weights: impl Fn(f64) -> Weights) -> Surface {
    let (positions, corners, weighed) = strip(xs, 0.0, weights);
    reached(&positions, vec![UP; positions.len()], corners, weighed)
}

fn piece(rows: usize, weights: impl Fn(Vec3) -> Weights) -> Piece {
    let at = |r: usize, c: usize| [c as f64 * 0.1, 0.1 + r as f64 * 0.1, 0.0];
    let positions: Vec<Vec3> = (0..rows).flat_map(|r| (0..2).map(move |c| at(r, c))).collect();
    let indices =
        (0..rows as u32 - 1).flat_map(|r| [2 * r, 2 * r + 1, 2 * r + 2, 2 * r + 2, 2 * r + 1, 2 * r + 3]).collect();
    let weights = positions.iter().map(|&p| weights(p)).collect();
    Piece { normals: vec![UP; positions.len()], positions, indices, weights }
}

fn reached(positions: &[Vec3], normals: Vec<Vec3>, corners: Vec<[u32; 3]>, weights: Vec<Weights>) -> Surface {
    Surface::new(positions, normals, corners, weights, 0.02, 30f64.to_radians().cos())
}

fn matched(piece: &Weighted, surface: &Surface, selected: &[usize], rings: usize, limit: usize) -> Matched {
    let (shape, _) = Shape::of(std::slice::from_ref(piece));
    super::matched(&shape, piece, surface, &touches(&shape, piece, surface, selected), rings, limit)
}

fn of(m: &Matched, v: usize) -> &Weights {
    &m.vertices.iter().find(|x| x.0 == v).unwrap().1
}

#[test]
fn a_vertex_on_a_corner_takes_that_corners_weights_exactly_and_between_two_their_shares() {
    let surface = surface(&[0.0, 0.1], |x| vec![(if x == 0.0 { 3 } else { 4 }, 1.0)]);
    let p = piece(2, |_| vec![(9, 1.0)]);
    assert_eq!(matched(&p.weighted(), &surface, &[0], 0, 8).vertices, vec![(0, vec![(3, 1.0)])]);
    let between = surface.weights_at([0.025, 0.0, 0.0], 8).unwrap();
    assert_eq!(between, vec![(3, 0.75), (4, 0.25)]);
}

#[test]
fn a_surface_weighed_after_its_points_were_found_reads_only_their_triangles_corners() {
    let (positions, corners, weighed) = strip(&[0.0, 0.1, 0.2], 0.0, |x| vec![((x * 10.0).round() as usize, 1.0)]);
    let bare = reached(&positions, vec![UP; positions.len()], corners, vec![Vec::new(); positions.len()]);
    let points: Vec<Point> =
        [[0.02, 0.01, 0.0], [0.03, 0.01, 0.0], [0.5, 0.0, 0.0]].map(|p| bare.nearest(p).unwrap()).to_vec();
    assert_eq!(bare.corners_of(&points), [0, 1, 2, 3, 4]);
    assert_eq!(bare.corners_of(&points[..2]), [0, 1, 2]);
    assert!(bare.weights_of(&points[0], 8).is_empty());
    let surface = bare.weighed(weighed);
    assert!(!surface.weights_of(&points[0], 8).is_empty());
    assert_eq!(surface.weights_of(&points[0], 8), surface.weights_at([0.02, 0.01, 0.0], 8).unwrap());
    assert_eq!(surface.weights_of(&points[2], 8), surface.weights_at([0.5, 0.0, 0.0], 8).unwrap());
}

#[test]
fn a_seam_reads_the_weights_of_its_vertices_their_twins_and_one_ring_more_than_it_fills() {
    let mut p = piece(5, |_| vec![(2, 1.0)]);
    p.positions.push(p.positions[0]);
    p.normals.push(UP);
    p.weights.push(Vec::new());
    let (shape, _) = Shape::of(std::slice::from_ref(&p.weighted()));
    assert_eq!(read_by(&shape, &[10], 0), [0, 1, 2, 10]);
    assert_eq!(read_by(&shape, &[0, 10], 1), [0, 1, 2, 3, 4, 10]);
}

#[test]
fn what_a_vertex_takes_is_cut_to_the_limit_and_weighs_one() {
    let surface = surface(&[0.0, 0.1], |x| if x == 0.0 { vec![(1, 0.5), (2, 0.5)] } else { vec![(3, 0.6), (4, 0.4)] });
    let weights = surface.weights_at([0.05, 0.05, 0.0], 3).unwrap();
    assert_eq!(weights.len(), 3);
    assert!((weights.iter().map(|w| w.1).sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn a_vertex_past_the_reach_stays_and_is_left_with_its_twin() {
    let surface = surface(&[0.0, 0.1], |_| vec![(3, 1.0)]);
    let mut p = piece(2, |_| vec![(9, 1.0)]);
    p.positions[0][1] = 0.5;
    p.positions.push(p.positions[0]);
    p.normals.push(UP);
    p.weights.push(vec![(9, 1.0)]);
    let m = matched(&p.weighted(), &surface, &[0], 2, 8);
    assert_eq!((m.left.clone(), m.seam, m.vertices.len()), (vec![0, 4], 0, 0));
}

#[test]
fn a_surface_turned_away_gives_way_to_one_beside_it_that_faces_and_is_taken_where_nothing_near_faces() {
    let (near, far) = (0.002, 0.0035);
    let positions =
        [[0.0, 0.0, near], [1.0, 0.0, near], [0.0, 1.0, near], [0.0, 0.0, -far], [1.0, 0.0, -far], [0.0, 1.0, -far]];
    let normals = vec![[0.0, 0.0, -1.0], [0.0, 0.0, -1.0], [0.0, 0.0, -1.0], UP, UP, UP];
    let weights: Vec<Weights> = (0..6).map(|v| vec![(if v < 3 { 1 } else { 2 }, 1.0)]).collect();
    let both = reached(&positions, normals.clone(), vec![[0, 1, 2], [3, 4, 5]], weights.clone());
    let p = Piece {
        positions: vec![[0.1, 0.1, 0.0]],
        normals: vec![UP],
        weights: vec![vec![(9, 1.0)]],
        ..Piece::default()
    };
    assert_eq!(of(&matched(&p.weighted(), &both, &[0], 0, 8), 0), &vec![(2, 1.0)]);
    let turned = reached(&positions, normals.clone(), vec![[0, 1, 2]], weights.clone());
    assert_eq!(of(&matched(&p.weighted(), &turned, &[0], 0, 8), 0), &vec![(1, 1.0)]);
    let far: Vec<Vec3> =
        positions.iter().enumerate().map(|(v, at)| if v < 3 { *at } else { [at[0], at[1], -0.0045] }).collect();
    let apart = reached(&far, normals, vec![[0, 1, 2], [3, 4, 5]], weights);
    assert_eq!(of(&matched(&p.weighted(), &apart, &[0], 0, 8), 0), &vec![(1, 1.0)]);
}

#[test]
fn a_point_on_a_surface_takes_it_though_it_faces_away_and_another_near_faces() {
    let positions = [
        [0.0, 0.0, 0.0005],
        [1.0, 0.0, 0.0005],
        [0.0, 1.0, 0.0005],
        [0.0, 0.0, -0.01],
        [1.0, 0.0, -0.01],
        [0.0, 1.0, -0.01],
    ];
    let normals = vec![[1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], UP, UP, UP];
    let weights: Vec<Weights> = (0..6).map(|v| vec![(if v < 3 { 1 } else { 2 }, 1.0)]).collect();
    let both = reached(&positions, normals, vec![[0, 1, 2], [3, 4, 5]], weights);
    let p = Piece {
        positions: vec![[0.1, 0.1, 0.0]],
        normals: vec![UP],
        weights: vec![vec![(9, 1.0)]],
        ..Piece::default()
    };
    assert_eq!(of(&matched(&p.weighted(), &both, &[0], 0, 8), 0), &vec![(1, 1.0)]);
}

#[test]
fn a_rings_weights_lie_between_the_seam_and_the_weights_beyond_it_and_the_next_ring_is_untouched() {
    let surface = surface(&[0.0, 0.1], |_| vec![(1, 1.0)]);
    let p = piece(4, |_| vec![(2, 1.0)]);
    let m = matched(&p.weighted(), &surface, &[0, 1], 1, 8);
    assert_eq!(m.seam, 2);
    assert_eq!(m.vertices.iter().map(|x| x.0).collect::<Vec<_>>(), [0, 1, 2, 3]);
    let share = |w: &Weights| w.iter().find(|x| x.0 == 1).map_or(0.0, |x| x.1);
    assert!((0.2..0.8).contains(&share(of(&m, 2))), "{:?}", of(&m, 2));
}

#[test]
fn a_selected_vertex_that_touched_nothing_is_no_seam_for_a_ring_to_grow_from() {
    let surface = surface(&[0.0, 0.1], |_| vec![(1, 1.0)]);
    let mut p = piece(3, |_| vec![(2, 1.0)]);
    p.positions.iter_mut().for_each(|v| v[2] = 1.0);
    let m = matched(&p.weighted(), &surface, &[0, 1], 2, 8);
    assert!(m.vertices.is_empty());
}

#[test]
fn a_surface_nobody_weighted_is_touched_but_gives_nothing_and_the_vertex_stays() {
    let surface = surface(&[0.0, 0.1], |_| Vec::new());
    let p = piece(2, |_| vec![(2, 1.0)]);
    let m = matched(&p.weighted(), &surface, &[0], 2, 8);
    assert_eq!((m.left, m.seam, m.vertices.len()), (vec![0], 0, 0));
}

#[test]
fn a_selected_vertex_is_no_ring_of_another() {
    let surface = surface(&[0.0, 0.1], |_| vec![(1, 1.0)]);
    let mut p = piece(3, |_| vec![(2, 1.0)]);
    p.positions[0][2] = 1.0;
    let m = matched(&p.weighted(), &surface, &[0, 1], 1, 8);
    assert_eq!(m.left, vec![0]);
    assert!(m.vertices.iter().all(|x| x.0 != 0));
}

#[test]
fn a_vertexs_twin_takes_what_it_takes_though_only_one_was_selected() {
    let surface = surface(&[0.0, 0.1], |_| vec![(1, 1.0)]);
    let mut p = piece(2, |_| vec![(2, 1.0)]);
    p.positions.push(p.positions[0]);
    p.normals.push(UP);
    p.weights.push(vec![(2, 1.0)]);
    let m = matched(&p.weighted(), &surface, &[4], 0, 8);
    assert_eq!((of(&m, 0), of(&m, 4), m.seam), (&vec![(1, 1.0)], &vec![(1, 1.0)], 2));
}

#[test]
fn a_seam_over_the_part_of_a_piece_it_reaches_answers_as_over_the_whole_and_a_part_past_half_of_it_is_none() {
    let surface = surface(&[0.0, 0.1], |_| vec![(1, 1.0)]);
    let mut p = piece(20, |at| vec![((at[1] * 10.0).round() as usize + 2, 1.0)]);
    p.positions.push(p.positions[0]);
    p.normals.push(UP);
    p.weights.push(vec![(2, 1.0)]);
    let part = around(&p.weighted(), &[40], 1).unwrap();
    assert_eq!(part.vertices, [0, 1, 2, 3, 4, 5, 6, 40]);
    let positions: Vec<Vec3> = part.vertices.iter().map(|&v| p.positions[v]).collect();
    let weights: Vec<Weights> = part.vertices.iter().map(|&v| p.weights[v].clone()).collect();
    let culled = Weighted {
        positions: &positions,
        normals: &vec![UP; positions.len()],
        indices: &part.indices,
        weights: &weights,
    };
    let whole = matched(&p.weighted(), &surface, &[40], 1, 8);
    let mut seen = matched(&culled, &surface, &[7], 1, 8);
    seen.vertices.iter_mut().for_each(|(v, _)| *v = part.vertices[*v]);
    assert_eq!(seen, whole);
    assert_eq!(around(&p.weighted(), &[20], 1).unwrap().vertices, (14..=26).collect::<Vec<_>>());
    assert_eq!(around(&piece(21, |_| vec![(2, 1.0)]).weighted(), &[20], 3).map(|part| part.vertices.len()), Some(21));
    assert!(around(&p.weighted(), &[0], 9).is_none());
}

#[test]
fn absent_normals_and_an_unlimited_request_still_transfer_weights() {
    let (positions, corners, weights) = strip(&[0., 1.], 0., |_| vec![(3, 1.)]);
    let s = Surface::new(&positions, vec![], corners, weights, 1., 0.5);
    let hit = s.under([0.; 3], UP).unwrap();
    assert!(!hit.faces);
    assert_eq!(s.weights_at([0.; 3], usize::MAX).unwrap(), [(3, 1.)]);
}

#[test]
fn matching_needs_only_the_weights_in_the_declared_read_set() {
    let source = surface(&[0., 0.1], |_| vec![(3, 1.)]);
    let piece = piece(24, |_| vec![(2, 1.)]);
    let full = piece.weighted();
    let shape = Shape::of(&[full]).0;
    let read = read_by(&shape, &[0], 1);
    let prefix = read.into_iter().max().unwrap() + 1;
    let partial = Weighted { weights: &full.weights[..prefix], ..full };
    assert_eq!(matched(&full, &source, &[0], 1, usize::MAX), matched(&partial, &source, &[0], 1, usize::MAX));
}
