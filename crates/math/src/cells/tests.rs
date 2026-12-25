// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn an_item_is_found_in_every_cell_of_its_box_and_a_cells_items_keep_their_order_whether_the_grid_is_dense_or_sparse() {
    let boxes = [([0, 0, 0], [1, 0, 0]), ([1, 0, 0], [1, 0, 0]), ([5, -3, 2], [5, -3, 2]), ([1, 0, 0], [1, 1, 0])];
    let far = [boxes.to_vec(), vec![([90_000, 0, 0], [90_000, 0, 0])]].concat();
    for cells in [Cells::new(boxes), Cells::new(far)] {
        assert_eq!(cells.at([1, 0, 0]), [0, 1, 3]);
        assert_eq!(cells.at([5, -3, 2]), [2]);
        assert!(cells.at([2, 0, 0]).is_empty() && cells.at([-1, 0, 0]).is_empty());
        assert_eq!(cells.all().map(<[u32]>::len).sum::<usize>(), 6 + cells.at([90_000, 0, 0]).len());
    }
}

#[test]
fn a_ring_is_the_shell_of_a_cube_by_x_then_y_then_z() {
    assert_eq!(ring(0).collect::<Vec<_>>(), [[0, 0, 0]]);
    let one: Vec<[i64; 3]> = ring(1).collect();
    assert_eq!((one.len(), one[0], one[1], one[13]), (26, [-1, -1, -1], [-1, -1, 0], [0, 0, 1]));
    assert_eq!(ring(2).count(), 125 - 27);
    for r in 0..7i64 {
        let cube: Vec<[i64; 3]> = (-r..=r)
            .flat_map(|x| (-r..=r).flat_map(move |y| (-r..=r).map(move |z| [x, y, z])))
            .filter(|o| o.iter().map(|c| c.abs()).max() == Some(r))
            .collect();
        assert_eq!(ring(r).collect::<Vec<_>>(), cube, "{r}");
    }
}

#[test]
fn within_finds_every_point_inside_the_radius_however_many_cells_it_spans() {
    let points: Vec<[f64; 3]> = (0..400).map(|i| [(i % 20) as f64 * 0.1, (i / 20) as f64 * 0.1, 0.0]).collect();
    let cells = Cells::points(points.iter().map(|&p| key(p, 0.25)));
    for r in [0.05, 0.3, 1.1] {
        let mut found = Vec::new();
        cells.within(0.25, &points, [0.95, 0.95, 0.0], r, |i, d| found.push((i, d)));
        found.sort_by_key(|f| f.0);
        let all: Vec<usize> = (0..points.len())
            .filter(|&i| ((points[i][0] - 0.95).powi(2) + (points[i][1] - 0.95).powi(2)).sqrt() <= r)
            .collect();
        assert_eq!(found.iter().map(|f| f.0).collect::<Vec<_>>(), all, "{r}");
    }
}
