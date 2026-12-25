// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Cholesky;

fn grid(side: usize, pieces: usize) -> (usize, Vec<(usize, usize, f64)>) {
    let n = side * side * pieces;
    let mut lower = Vec::new();
    let at = |p: usize, x: usize, y: usize| p * side * side + y * side + x;
    for p in 0..pieces {
        for y in 0..side {
            for x in 0..side {
                let v = at(p, x, y);
                lower.push((v, v, 0.01 + (v % 7) as f64 * 0.001));
                for w in [
                    (x + 1 < side).then(|| at(p, x + 1, y)),
                    (y + 1 < side).then(|| at(p, x, y + 1)),
                    (x + 1 < side && y + 1 < side).then(|| at(p, x + 1, y + 1)),
                ]
                .into_iter()
                .flatten()
                {
                    let weight = 0.5 + ((v * 31 + w) % 5) as f64 * 0.1;
                    lower.extend([(v, v, weight / 2.0), (v, v, weight / 2.0), (w, w, weight), (w, v, -weight)]);
                }
            }
        }
    }
    (n, lower)
}

fn filled(n: usize, lower: &[(usize, usize, f64)]) -> usize {
    Cholesky::factor(n, lower).unwrap().blocks.iter().map(|b| b.values.len()).sum()
}

fn strip(long: usize) -> (usize, Vec<(usize, usize, f64)>) {
    let n = 3 * long;
    let mut lower: Vec<(usize, usize, f64)> = (0..n).map(|v| (v, v, 7.0)).collect();
    lower.extend((0..n).filter(|v| v % 3 != 2).map(|v| (v + 1, v, -1.0)));
    lower.extend((3..n).map(|v| (v, v - 3, -1.0)));
    lower.extend((3..n).filter(|v| v % 3 != 0).map(|v| (v, v - 4, -1.0)));
    (n, lower)
}

#[test]
fn a_solve_answers_every_column_over_separate_pieces_and_lone_nodes_with_repeated_entries_summed() {
    let (n, mut lower) = grid(40, 2);
    let n = n + 51;
    lower.extend((n - 51..n - 1).map(|v| (v, v, 2.0)));
    let tied: Vec<usize> = (0..1600).step_by(2).collect();
    lower.push((n - 1, n - 1, tied.len() as f64 + 1.0));
    lower.extend(tied.iter().flat_map(|&v| [(n - 1, v, -1.0), (v, v, 1.0)]));
    let factor = Cholesky::factor(n, &lower).unwrap();
    let x: Vec<[f64; 3]> = (0..n).map(|v| [v as f64 * 0.01, (v % 13) as f64, -1.0]).collect();
    let mut b = vec![[0.0; 3]; n];
    for &(r, c, v) in &lower {
        (0..3).for_each(|k| b[r][k] += v * x[c][k]);
        if r != c {
            (0..3).for_each(|k| b[c][k] += v * x[r][k]);
        }
    }
    let solved = factor.solve(&b);
    assert!(solved.iter().zip(&x).all(|(s, x)| (0..3).all(|k| (s[k] - x[k]).abs() < 1e-8)));
}

#[test]
fn columns_of_a_strip_are_merged_only_while_few_zeros_join_them() {
    let (n, lower) = strip(300);
    assert!(filled(n, &lower) < 40 * n);
}

#[test]
fn l_stays_sparse_beside_a_node_tied_across_the_surface() {
    let (n, mut lower) = grid(80, 1);
    lower.push((n, n, 16.0));
    lower.extend((0..16).map(|k| (n, k * 397 % n, -1.0)));
    assert!(filled(n + 1, &lower) < 100 * n);
}

#[test]
fn an_entry_outside_the_lower_triangle_or_a_matrix_not_positive_definite_has_no_factor() {
    assert!(Cholesky::factor(2, &[(0, 0, 1.0), (1, 1, 1.0), (1, 0, 2.0)]).is_none());
    assert!(Cholesky::factor(2, &[(0, 0, 1.0), (1, 1, 1.0), (0, 1, 0.5)]).is_none());
    assert!(Cholesky::factor(2, &[(0, 0, 1.0), (2, 2, 1.0)]).is_none());
    assert!(Cholesky::factor(1, &[(0, 0, f64::INFINITY)]).is_none());
}
