// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use contour_math::{add, cross, norm, scale, sub, Vec3};

use crate::{Smoothing, Surface};

const RINGS: usize = 41;
const AROUND: usize = 24;
const RADIUS: f64 = 0.05;
const SMOOTHING: Smoothing = Smoothing { reach: 0.12 };

fn tube(split: bool) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let columns = if split { AROUND + 1 } else { AROUND };
    let at = |ring: usize, k: usize| (ring * columns + k) as u32;
    let mut points = Vec::new();
    for ring in 0..RINGS {
        let z = -0.2 + 0.01 * ring as f64;
        for k in 0..columns {
            let turn = std::f64::consts::TAU * (k % AROUND) as f64 / AROUND as f64;
            points.push([RADIUS * turn.cos(), RADIUS * turn.sin(), z]);
        }
    }
    let mut triangles = Vec::new();
    for ring in 0..RINGS - 1 {
        for k in 0..AROUND {
            let next = if split { k + 1 } else { (k + 1) % AROUND };
            triangles.push([at(ring, k), at(ring, next), at(ring + 1, next)]);
            triangles.push([at(ring, k), at(ring + 1, next), at(ring + 1, k)]);
        }
    }
    (points, triangles)
}

fn turned(p: Vec3, degrees: f64) -> Vec3 {
    let (s, c) = degrees.to_radians().sin_cos();
    [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]
}

fn bent(rest: &[Vec3], degrees: f64) -> Vec<Vec3> {
    rest.iter()
        .map(|&p| {
            let share = contour_falloff::rise((p[2] + 0.04) / 0.08);
            add(scale(p, 1.0 - share), scale(turned(p, degrees), share))
        })
        .collect()
}

fn ring_area(at: &[Vec3], ring: usize) -> f64 {
    let p = |k: usize| at[ring * AROUND + k % AROUND];
    norm((0..AROUND).fold([0.0; 3], |sum, k| add(sum, cross(p(k), p(k + 1))))) / 2.0
}

fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    a.iter().zip(b).map(|(&a, &b)| norm(sub(a, b))).fold(0.0, f64::max)
}

#[test]
fn a_rest_and_a_rigid_move_of_it_come_back_as_posed_and_a_loose_vertex_stays_put_with_no_normal() {
    let (mut rest, triangles) = tube(false);
    rest.push([0.3, 0.0, 0.0]);
    let surface = Surface::new(&rest, &triangles, SMOOTHING);
    let mush = surface.mush(&rest);
    assert!(apart(&mush.posed(&rest), &rest) < 1e-9);
    let normals = surface.normals(&rest);
    assert!((AROUND..(RINGS - 1) * AROUND)
        .all(|v| norm(sub(normals[v], scale([rest[v][0], rest[v][1], 0.0], 1.0 / RADIUS))) < 0.02));
    assert_eq!(*normals.last().unwrap(), [0.0; 3]);
    let mut moved: Vec<Vec3> = rest.iter().map(|&p| add(turned(p, 70.0), [0.4, -1.0, 2.0])).collect();
    *moved.last_mut().unwrap() = [9.0, 9.0, 9.0];
    assert!(apart(&mush.posed(&moved), &moved) < 1e-9);
}

#[test]
fn a_bend_gets_back_the_volume_blending_lost() {
    let (rest, triangles) = tube(false);
    let posed = bent(&rest, 90.0);
    let mushed = Surface::new(&rest, &triangles, SMOOTHING).mush(&rest).posed(&posed);
    let whole = ring_area(&rest, RINGS / 2);
    let (blended, kept) = (ring_area(&posed, RINGS / 2) / whole, ring_area(&mushed, RINGS / 2) / whole);
    assert!((blended - 0.5_f64.sqrt()).abs() < 0.01, "{blended}");
    assert!(kept > 0.95, "{kept}");
}

#[test]
fn a_seam_s_split_vertices_move_as_one_point() {
    let (welded_rest, welded_triangles) = tube(false);
    let (split_rest, split_triangles) = tube(true);
    let welded =
        Surface::new(&welded_rest, &welded_triangles, SMOOTHING).mush(&welded_rest).posed(&bent(&welded_rest, 60.0));
    let split =
        Surface::new(&split_rest, &split_triangles, SMOOTHING).mush(&split_rest).posed(&bent(&split_rest, 60.0));
    for ring in 0..RINGS {
        for k in 0..=AROUND {
            let one = welded[ring * AROUND + k % AROUND];
            assert!(norm(sub(split[ring * (AROUND + 1) + k], one)) < 1e-9, "{ring} {k}");
        }
    }
}

#[test]
fn a_field_s_slope_is_read_across_the_surface_with_nothing_along_its_normal_and_borrowed_where_a_point_spans_no_plane()
{
    let side = 5;
    let mut rest: Vec<Vec3> =
        (0..side * side).map(|i| [0.01 * (i % side) as f64, 0.01 * (i / side) as f64, 0.0]).collect();
    rest.extend([[0.05, 0.0, 0.0], [0.5, 0.5, 0.5]]);
    let at = |x: usize, y: usize| (y * side + x) as u32;
    let mut triangles: Vec<[u32; 3]> = (0..side - 1)
        .flat_map(|y| {
            (0..side - 1).flat_map(move |x| {
                [[at(x, y), at(x + 1, y), at(x + 1, y + 1)], [at(x, y), at(x + 1, y + 1), at(x, y + 1)]]
            })
        })
        .collect();
    triangles.push([at(3, 0), at(4, 0), (side * side) as u32]);
    let field: Vec<Vec3> = rest.iter().map(|p| [2.0 * p[0] + p[1] + 7.0 * p[2], 0.0, 3.0 * p[1]]).collect();
    let surface = Surface::new(&rest, &triangles, SMOOTHING);
    let slopes = surface.slopes(&rest);
    let slope = slopes.of(&field);
    let expected = [[2.0, 1.0, 0.0], [0.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
    for v in 0..=side * side {
        let j = slope.at(v);
        assert!(j.iter().flatten().zip(expected.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-9), "{v}: {j:?}");
    }
    assert_eq!(slope.at(side * side + 1), [[0.0; 3]; 3]);
}

#[test]
fn zero_reach_preserves_the_pose_and_split_normals_are_shared() {
    let rest = [[0.; 3], [1., 0., 0.], [0., 1., 0.], [0.; 3]];
    let surface = Surface::new(&rest, &[[0, 1, 2]], Smoothing { reach: 0. });
    assert_eq!(surface.normals(&rest), [[0., 0., 1.]; 4]);
    let pose = rest.map(|v| add(v, [0., 0., 2.]));
    assert_eq!(surface.mush(&rest).posed(&pose), pose);
    let flat = Surface::new(&rest[..3], &[[0, 1, 2]], Smoothing { reach: 0. });
    assert_eq!(flat.normals(&rest[..3]), [[0., 0., 1.]; 3]);
}

#[test]
#[should_panic(expected = "one value per rest vertex")]
fn partial_fields_are_rejected_instead_of_truncated() {
    Surface::new(&[[0.; 3]], &[], SMOOTHING).mush(&[]);
}
