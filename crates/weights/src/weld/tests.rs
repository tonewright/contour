// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::Piece;

fn layer(y: f64, dx: f64) -> Piece {
    let side = 6;
    let positions: Vec<Vec3> =
        (0..side * side).map(|i| [dx + (i % side) as f64 * 0.01, y, (i / side) as f64 * 0.01]).collect();
    let indices = (0..(side - 1) * (side - 1))
        .flat_map(|c| {
            let at = (c / (side - 1) * side + c % (side - 1)) as u32;
            let s = side as u32;
            [at, at + 1, at + s, at + s, at + 1, at + s + 1]
        })
        .collect();
    Piece { normals: vec![[0.0, -1.0, 0.0]; positions.len()], indices, positions, ..Piece::default() }
}

#[test]
fn a_point_finds_the_nearest_layer_of_another_group_over_which_it_lies_never_its_own() {
    let layers = [layer(0.0, 0.0), layer(-0.01, 0.0), layer(-0.02, 0.0)];
    let pieces: Vec<Weighted> = layers.iter().map(Piece::weighted).collect();
    let (shape, _) = Shape::of(&pieces);
    let at: Vec<Vec3> = (0..shape.members.len()).map(|n| shape.at(&pieces, n)).collect();
    let normal: Vec<Vec3> = (0..shape.members.len()).map(|n| shape.normal(&pieces, n)).collect();
    let every: Vec<usize> = (0..at.len()).collect();
    let found = under(&shape, &at, &normal, &vec![false; at.len()], &every, 0.03, 0.5);
    for (n, hit) in found.iter().enumerate() {
        let (k, _) = shape.members[n][0];
        match (k, hit) {
            (0, None) => {}
            (k, Some((tri, _))) => assert_eq!(shape.group[tri[0]], shape.group[shape.node[k - 1][0]], "piece {k}"),
            (k, None) => panic!("piece {k} found nothing"),
        }
    }
}

#[test]
fn layers_in_one_plane_lie_over_nothing() {
    let layers = [layer(0.0, 0.0), layer(0.0, 0.005)];
    let pieces: Vec<Weighted> = layers.iter().map(Piece::weighted).collect();
    let (shape, _) = Shape::of(&pieces);
    let at: Vec<Vec3> = (0..shape.members.len()).map(|n| shape.at(&pieces, n)).collect();
    let normal: Vec<Vec3> = (0..shape.members.len()).map(|n| shape.normal(&pieces, n)).collect();
    let every: Vec<usize> = (0..at.len()).collect();
    assert!(under(&shape, &at, &normal, &vec![false; at.len()], &every, 0.03, 0.5).iter().all(Option::is_none));
}

fn welded(layers: &[Piece]) -> Shape {
    Shape::of(&layers.iter().map(Piece::weighted).collect::<Vec<_>>()).0
}

fn held(w: &W) -> Vec<(usize, f64)> {
    let mut out: Vec<(usize, f64)> = w.get().iter().copied().filter(|p| p.1 > 0.0).collect();
    out.sort_by_key(|p| p.0);
    out
}

#[test]
fn pieces_sharing_an_edge_weld_into_one_group_by_their_points_and_a_piece_apart_is_a_group_of_its_own() {
    let shape = welded(&[layer(0.0, 0.0), layer(0.0, 0.05), layer(0.5, 0.0)]);
    assert_eq!(shape.points(), 3 * 36 - 6);
    assert_eq!(shape.node(1)[0], shape.node(0)[5]);
    assert_eq!(shape.next(1), [0, 6, 7, 2]);
    assert_eq!(shape.group(shape.node(0)[0]), shape.group(shape.node(1)[35]));
    assert_ne!(shape.group(shape.node(0)[0]), shape.group(shape.node(2)[0]));
    assert_eq!(shape.tris().len(), 3 * 50);
    assert_eq!(shape.tris()[50], [0, 1, 6].map(|v| shape.node(1)[v]));
}

#[test]
fn a_shape_fits_its_pieces_wherever_they_stand_and_never_pieces_of_other_vertices_or_triangles() {
    let pieces = [layer(0.0, 0.0), layer(-0.01, 0.0)];
    let shape = welded(&pieces);
    let fits = |of: &[Piece]| shape.fits(&of.iter().map(Piece::weighted).collect::<Vec<_>>());
    assert!(fits(&[layer(0.3, 0.2), layer(0.1, 0.0)]));
    let (mut turned, mut fewer) = (layer(-0.01, 0.0), layer(-0.01, 0.0));
    turned.indices.swap(0, 1);
    fewer.positions.pop();
    assert!(!fits(&[layer(0.0, 0.0), turned]) && !fits(&[layer(0.0, 0.0), fewer]) && !fits(&pieces[..1]));
}

#[test]
fn a_group_lying_over_another_more_than_under_it_takes_its_weights_where_it_lies_and_two_alike_keep_their_own() {
    let shape = welded(&[layer(0.0, 0.0), layer(0.5, 0.0)]);
    let lying: Vec<W> = (0..shape.points()).map(|n| blended([(n, 1.0)].into_iter())).collect();
    let (a, b) = (shape.node(0), shape.node(1));
    let mut under: Vec<Lies> = vec![None; shape.points()];
    for &n in &a[..3] {
        under[n] = Some(([b[0], b[1], b[6]], [0.25, 0.75, 0.0]));
    }
    under[b[20]] = Some(([a[0], a[1], a[6]], [1.0, 0.0, 0.0]));
    let taken = lied(&shape, &lying, &under);
    assert!(a[..3].iter().all(|&n| held(&taken[n]) == [(b[0], 0.25), (b[1], 0.75)]));
    assert!(taken[b[20]].same(&lying[b[20]]) && taken[a[3]].same(&lying[a[3]]));
    under[a[1]] = None;
    under[a[2]] = None;
    let alike = lied(&shape, &lying, &under);
    assert!(alike[a[0]].same(&lying[a[0]]) && alike[b[20]].same(&lying[b[20]]));
}

#[test]
fn smoothing_again_near_a_change_gives_what_smoothing_the_whole_surface_gives_and_none_where_it_reaches_most() {
    let shape = welded(&[layer(0.0, 0.0)]);
    let mut pre: Vec<W> = (0..shape.points()).map(|n| blended([(n % 3, 1.0), (3, 0.5)].into_iter())).collect();
    let last = smooth(&shape, &pre, 1);
    let corner = shape.node(0)[0];
    pre[corner] = blended([(7, 1.0)].into_iter());
    let near = smoothed_near(&shape, &pre, &last, &[corner], 1).unwrap();
    assert!(near.iter().zip(smooth(&shape, &pre, 1)).all(|(a, b)| a.same(&b)));
    assert!(smoothed_near(&shape, &pre, &last, &(0..shape.points()).collect::<Vec<_>>(), 1).is_none());
}

#[test]
fn offsets_smooth_over_the_free_points_alone_each_against_its_neighbours_and_itself_twice() {
    let shape = welded(&[layer(0.0, 0.0)]);
    let mut pre = vec![[0.0; 3]; shape.points()];
    pre[0] = [0.6, 0.0, 0.0];
    let mut free = vec![false; shape.points()];
    free[1] = true;
    let (once, twice) = (moved_only(&shape, &pre, &free, 1), moved_only(&shape, &pre, &free, 2));
    assert_eq!((once[1], twice[1]), ([0.6 / 6.0, 0.0, 0.0], [(0.6 + 2.0 * (0.6 / 6.0)) / 6.0, 0.0, 0.0]));
    assert!(once.iter().zip(&pre).enumerate().all(|(n, (a, b))| n == 1 || a == b));
}

#[test]
fn points_a_hair_apart_either_side_of_a_cell_stand_at_one_place_once_placed_and_a_micrometre_apart_stay_apart() {
    let (low, high) = ([1.5e-5 - 1e-10, 0.0, 0.0], [1.5e-5 + 1e-10, 0.0, 0.0]);
    assert_ne!(near_key(low), near_key(high));
    let placed = placed(&[low, high, [1.6e-5, 0.0, 0.0]]);
    assert_eq!((near_key(placed[0]), placed[0]), (near_key(placed[1]), placed[1]));
    assert_eq!(placed[2], [1.6e-5, 0.0, 0.0]);
}

#[test]
fn the_lookup_keeps_the_first_point_number_across_split_vertices() {
    let a = [1.0, 0.0, 0.0];
    let b = [0.0, 0.0, 0.0];
    let first = Piece { positions: vec![a, b], ..Piece::default() };
    let second = Piece { positions: vec![b, a], ..Piece::default() };
    let (shape, keys): (Shape, fx_hash::FxMap<Key, usize>) = Shape::of(&[first.weighted(), second.weighted()]);
    assert_eq!(keys.len(), 2);
    assert_eq!((keys[&near_key(a)], keys[&near_key(b)]), (0, 1));
    assert_eq!(shape.node(1), [1, 0]);
}

#[test]
fn the_parallel_pass_and_sequential_mask_give_identical_results() {
    let shape = welded(&[layer(0., 0.), layer(1., 0.), layer(2., 0.), layer(3., 0.), layer(4., 0.)]);
    assert_eq!((shape.pieces(), shape.groups().len()), (5, 5));
    let before: Vec<_> = (0..shape.points()).map(|i| blended([(i % 7, 1.)].into_iter())).collect();
    let all = smooth(&shape, &before, 3);
    let mut mask = vec![true; shape.points()];
    mask[0] = false;
    let part = smooth_only(&shape, &before, &mask, 3);
    for &i in shape.node(1) {
        assert!(all[i].same(&part[i]));
    }
    assert!(part[0].same(&before[0]));
    assert_eq!(shape.members(0), [(0, 0)]);
    assert_eq!(crate::influence::kept((0..10).map(|i| (i, 1.))), (0..8).map(|i| (i, 0.125)).collect::<Vec<_>>());
}

#[test]
fn stale_includes_old_new_and_removed_surfaces() {
    let old =
        vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 0.01], [0., 0., 2.01], [10., 0., 0.], [20., 0., 0.]];
    let piece = Piece { positions: old.clone(), indices: vec![0, 1, 2], ..Piece::default() };
    let shape = welded(&[piece]);
    let mut new = old.clone();
    new[0][2] = 2.;
    assert_eq!(stale(&shape, &new, &old, &[0], &[[old[5]; 3]], 0.02), [0, 1, 2, 3, 4, 5]);
}

#[test]
fn smoothing_all_points_matches_a_full_mask_for_small_and_parallel_passes() {
    for count in [0, 1, 5] {
        let layers: Vec<_> = (0..count).map(|i| layer(i as f64, 0.)).collect();
        let shape = welded(&layers);
        let input: Vec<_> = (0..shape.points()).map(|i| blended([(i % 5, 1.)].into_iter())).collect();
        for passes in [0, 1, 3] {
            let full = smooth(&shape, &input, passes);
            let masked = smooth_only(&shape, &input, &vec![true; input.len()], passes);
            assert_eq!(full.len(), input.len());
            assert_eq!(masked.len(), input.len());
            assert!(full.iter().zip(&masked).all(|(a, b)| a.same(b)));
            let mut reference = input.clone();
            for _ in 0..passes {
                reference = (0..input.len())
                    .map(|n| {
                        let points = shape.next[n].iter().copied().chain([n, n]);
                        blended(points.flat_map(|m| reference[m].get().iter().copied()))
                    })
                    .collect();
            }
            assert!(full.iter().zip(&reference).all(|(a, b)| a.same(b)));
        }
    }
}
