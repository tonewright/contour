// SPDX-License-Identifier: GPL-3.0-or-later

use contour_math::{norm, sub};
use contour_sculpt::Brush;

#[test]
fn repeated_strokes_match_all_pairs_shortest_paths() {
    // A folded strip, a detached triangle and an isolated vertex.
    let points: Vec<_> = (0..16).map(|i| [f64::from(i / 2), f64::from(i % 2), f64::from(i * i % 5)]).collect();
    let mut triangles: Vec<_> = (0..10u32).map(|i| [i, i + 1, i + 2]).collect();
    triangles.push([12, 13, 14]);
    let n = points.len();
    let mut paths = vec![vec![f64::INFINITY; n]; n];
    for (i, row) in paths.iter_mut().enumerate() {
        row[i] = 0.;
    }
    for &[a, b, c] in &triangles {
        for (u, v) in [(a, b), (b, c), (c, a)] {
            let (i, j) = (u as usize, v as usize);
            let d = norm(sub(points[i], points[j]));
            paths[i][j] = d;
            paths[j][i] = d;
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                paths[i][j] = paths[i][j].min(paths[i][k] + paths[k][j]);
            }
        }
    }
    let mut brush = Brush::new(&points, triangles.as_flattened());
    for (i, row) in paths.iter().enumerate() {
        for radius in [1.25, 4.75, 11.25, 30.5] {
            let hits = brush.sample(i, radius);
            let expected: Vec<_> = row.iter().enumerate().filter(|(_, d)| **d <= radius).collect();
            assert_eq!(hits.len(), expected.len());
            for (&(j, weight), (index, &distance)) in hits.iter().zip(expected) {
                assert_eq!(j, index);
                let t = distance / radius;
                assert!((weight - (1. - 3. * t * t + 2. * t * t * t)).abs() < 1e-12);
            }
        }
    }
}
