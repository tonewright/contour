// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Groups, Near};
use crate::Vec3;

const LCG_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const LCG_INCREMENT: u64 = 1_442_695_040_888_963_407;

fn scattered(n: usize, seed: u64) -> Vec<Vec3> {
    let mut s = seed;
    let mut next = || {
        s = s.wrapping_mul(LCG_MULTIPLIER).wrapping_add(LCG_INCREMENT);
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    (0..n).map(|_| [next() * 2.0 - 1.0, next() * 0.4, next() * 1.7]).collect()
}

fn brute(points: &[Vec3], p: Vec3, reach: f64, keep: impl Fn(usize) -> bool) -> Option<usize> {
    let d = |i: usize| (0..3).map(|a| (points[i][a] - p[a]).powi(2)).sum::<f64>();
    (0..points.len())
        .filter(|&i| d(i).sqrt() <= reach && keep(i))
        .min_by(|&a, &b| d(a).total_cmp(&d(b)).then(a.cmp(&b)))
}

#[test]
fn the_nearest_kept_point_within_reach_is_the_one_every_point_compared_finds() {
    let points = scattered(5000, 7);
    let near = Near::new(points.clone());
    for (k, p) in scattered(400, 11).into_iter().enumerate() {
        assert_eq!(near.nearest(p), brute(&points, p, f64::MAX, |_| true), "query {k}");
        assert_eq!(near.nearest_where(p, 0.05, |_| true), brute(&points, p, 0.05, |_| true), "query {k} within reach");
        assert_eq!(
            near.nearest_where(p, f64::MAX, |i| i % 7 == 3),
            brute(&points, p, f64::MAX, |i| i % 7 == 3),
            "query {k} kept"
        );
    }
}

#[test]
fn of_points_equally_near_the_lowest_is_found_and_none_among_none() {
    let mut points = vec![[0.5, 0.5, 0.5]; 20];
    points.extend(scattered(100, 3));
    points.push([0.5, 0.5, 0.5]);
    assert_eq!(Near::new(points.clone()).nearest([0.5, 0.5, 0.5]), Some(0));
    assert_eq!(Near::new(points).nearest_where([0.5, 0.5, 0.5], 1.0, |i| i >= 1), Some(1));
    assert_eq!(Near::new(Vec::new()).nearest([0.0; 3]), None);
    assert_eq!(Near::new(vec![[3.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]).nearest([1.8, 0.0, 0.0]), Some(2));
    let mut grid: Vec<Vec3> = (0..216).map(|k| [(k % 6) as f64, (k / 6 % 6) as f64, (k / 36) as f64]).collect();
    let mut s = 5u64;
    for at in (1..grid.len()).rev() {
        s = s.wrapping_mul(LCG_MULTIPLIER).wrapping_add(LCG_INCREMENT);
        grid.swap(at, (s >> 33) as usize % (at + 1));
    }
    let near = Near::new(grid.clone());
    for k in 0..125 {
        let p = [(k % 5) as f64 + 0.5, (k / 5 % 5) as f64 + 0.5, (k / 25) as f64 + 0.5];
        assert_eq!(near.nearest(p), brute(&grid, p, f64::MAX, |_| true), "{p:?}");
        assert_eq!(
            near.nearest_where(p, 0.75f64.sqrt(), |_| true),
            brute(&grid, p, 0.75f64.sqrt(), |_| true),
            "{p:?} at its reach"
        );
        for a in 0..3 {
            let mut q = p.map(f64::floor);
            q[a] += 0.5;
            assert_eq!(near.nearest_where(q, 0.5, |_| true), brute(&grid, q, 0.5, |_| true), "{q:?} across a plane");
        }
    }
}

#[test]
fn a_point_is_found_by_its_group_and_index_the_first_of_any_equally_near() {
    let (a, b) = (vec![[0.0, 0.0, 3.0], [1.0, 0.0, 3.0]], vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
    let groups = Groups::new([a.as_slice(), b.as_slice(), b.as_slice()]);
    assert_eq!(groups.nearest([0.9, 0.1, 0.0]), Some((1, 1)));
    assert_eq!(groups.nearest([0.5, 0.0, 0.0]), Some((1, 0)));
    assert_eq!(groups.nearest([0.0, 0.0, 2.9]), Some((0, 0)));
    assert_eq!(Groups::new([[].as_slice()]).nearest([0.0; 3]), None);
}
