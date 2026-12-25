// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A sparse symmetric positive definite matrix factored as `L·Lᵀ` once, its rows and columns reordered by approximate
//! minimum degree (Amestoy, Davis and Duff 1996) so `L` stays sparse, and solved for any number of right-hand sides
//! after. Multifrontal: columns of one pattern are factored together as a dense block, as a mesh's separators are.

mod degree;
mod symbolic;

/// A row of a right-hand side or a solution: three columns.
pub type Row = [f64; 3];

/// `P·A·Pᵀ = L·Lᵀ`, `L` held as dense blocks of columns sharing their rows.
#[derive(Clone, Debug)]
pub struct Cholesky {
    order: Vec<usize>,
    blocks: Vec<Block>,
}

#[derive(Clone, Debug)]
struct Block {
    width: usize,
    rows: Vec<usize>,
    values: Vec<f64>,
}

struct Update {
    parent: usize,
    rows: Vec<usize>,
    values: Vec<f64>,
}

impl Cholesky {
    /// The factor of the `n × n` matrix whose lower triangle `lower` lists as `(row, column, value)`, `row ≥ column`,
    /// repeats summed; none where an entry lies outside it or the matrix is not positive definite.
    pub fn factor(n: usize, lower: &[(usize, usize, f64)]) -> Option<Cholesky> {
        if lower.iter().any(|&(r, c, _)| r >= n || c > r) {
            return None;
        }
        let shape = symbolic::analysed(n, lower);
        let mut by_column: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
        for &(r, c, v) in lower {
            let (a, b) = (shape.at[r], shape.at[c]);
            by_column[a.min(b)].push((a.max(b), v));
        }
        let mut local = vec![0usize; n];
        let mut pending: Vec<Update> = Vec::new();
        let mut blocks = Vec::with_capacity(shape.blocks.len());
        for (s, (first, width, rows)) in shape.blocks.into_iter().enumerate() {
            let m = rows.len();
            rows.iter().enumerate().for_each(|(i, &r)| local[r] = i);
            let mut front = vec![0.0; m * m];
            for c in first..first + width {
                for &(r, v) in &by_column[c] {
                    front[local[r] + (c - first) * m] += v;
                }
            }
            while pending.last().is_some_and(|u| u.parent == s) {
                let child = pending.pop().unwrap();
                let k = child.rows.len();
                for (c, &column) in child.rows.iter().enumerate() {
                    let at = local[column] * m;
                    for (r, &row) in child.rows.iter().enumerate().skip(c) {
                        front[local[row] + at] += child.values[r + c * k];
                    }
                }
            }
            if !partial(&mut front, m, width) {
                return None;
            }
            if width < m {
                let k = m - width;
                let mut values = vec![0.0; k * k];
                for c in 0..k {
                    values[c * k + c..(c + 1) * k]
                        .copy_from_slice(&front[(width + c) * m + width + c..(width + c + 1) * m]);
                }
                pending.push(Update { parent: shape.parent[s], rows: rows[width..].to_vec(), values });
            }
            front.truncate(width * m);
            front.shrink_to_fit();
            blocks.push(Block { width, rows, values: front });
        }
        Some(Cholesky { order: shape.order, blocks })
    }

    /// `x` with `A·x = b` for each of the three columns of `b`, as a point's coordinates are, `b` a row for each of the
    /// matrix's `n`.
    ///
    /// # Panics
    /// Panics unless `b` has one row for each row in the factored matrix.
    pub fn solve(&self, b: &[Row]) -> Vec<Row> {
        assert_eq!(b.len(), self.order.len(), "a row of the right-hand side for each of the matrix's");
        self.solved(b)
    }

    fn solved<const K: usize>(&self, b: &[[f64; K]]) -> Vec<[f64; K]> {
        let mut y: Vec<[f64; K]> = self.order.iter().map(|&old| b[old]).collect();
        let mut gathered: Vec<[f64; K]> = Vec::new();
        for block in &self.blocks {
            let (m, w) = (block.rows.len(), block.width);
            gathered.clear();
            gathered.extend(block.rows.iter().map(|&r| y[r]));
            for j in 0..w {
                let column = &block.values[j * m..j * m + w];
                let yj = gathered[j].map(|v| v / column[j]);
                gathered[j] = yj;
                for (h, &l) in gathered[j + 1..w].iter_mut().zip(&column[j + 1..]) {
                    (0..K).for_each(|c| h[c] -= l * yj[c]);
                }
            }
            let (top, below) = gathered.split_at_mut(w);
            for (j, columns) in block.values.chunks(GROUP * m).enumerate() {
                let ys = &top[j * GROUP..];
                for (r, h) in below.iter_mut().enumerate() {
                    for (g, yg) in ys.iter().enumerate().take(columns.len() / m) {
                        let l = columns[g * m + w + r];
                        (0..K).for_each(|c| h[c] -= l * yg[c]);
                    }
                }
            }
            block.rows.iter().zip(&gathered).for_each(|(&r, h)| y[r] = *h);
        }
        for block in self.blocks.iter().rev() {
            let (m, w) = (block.rows.len(), block.width);
            gathered.clear();
            gathered.extend(block.rows.iter().map(|&r| y[r]));
            let (top, below) = gathered.split_at_mut(w);
            for (j, columns) in block.values.chunks(GROUP * m).enumerate() {
                let mut sums = [[0.0; K]; GROUP];
                for (r, h) in below.iter().enumerate() {
                    for (g, sum) in sums.iter_mut().enumerate().take(columns.len() / m) {
                        let l = columns[g * m + w + r];
                        (0..K).for_each(|c| sum[c] += l * h[c]);
                    }
                }
                for (g, sum) in sums.iter().enumerate().take(columns.len() / m) {
                    (0..K).for_each(|c| top[j * GROUP + g][c] -= sum[c]);
                }
            }
            for j in (0..w).rev() {
                let column = &block.values[j * m..j * m + w];
                let mut yj = top[j];
                for (h, &l) in top[j + 1..].iter().zip(&column[j + 1..]) {
                    (0..K).for_each(|c| yj[c] -= l * h[c]);
                }
                top[j] = yj.map(|v| v / column[j]);
            }
            block.rows[..w].iter().zip(top.iter()).for_each(|(&r, h)| y[r] = *h);
        }
        let mut x = vec![[0.0; K]; y.len()];
        for (new, &old) in self.order.iter().enumerate() {
            x[old] = y[new];
        }
        x
    }
}

const PANEL: usize = 16;

fn partial(front: &mut [f64], m: usize, width: usize) -> bool {
    for start in (0..width).step_by(PANEL) {
        let end = (start + PANEL).min(width);
        let (done, rest) = front.split_at_mut(end * m);
        let panel = &mut done[start * m..];
        for j in 0..end - start {
            let (left, right) = panel.split_at_mut((j + 1) * m);
            let pivot = &mut left[j * m..];
            let at = start + j;
            if !pivot[at].is_finite() || pivot[at] <= 0.0 {
                return false;
            }
            let d = pivot[at].sqrt();
            pivot[at] = d;
            pivot[at + 1..].iter_mut().for_each(|v| *v /= d);
            for (c, column) in right.chunks_exact_mut(m).enumerate() {
                let c = at + 1 + c;
                let a = pivot[c];
                column[c..].iter_mut().zip(&pivot[c..]).for_each(|(v, l)| *v -= l * a);
            }
        }
        let panel = &done[start * m..];
        let rows = (m - end).div_ceil(TILE) * TILE;
        let mut packed = vec![[0.0; PANEL]; rows];
        for (t, pivot) in panel.chunks_exact(m).enumerate() {
            pivot[end..].iter().zip(&mut packed).for_each(|(&v, row)| row[t] = v);
        }
        trailing(rest, m, end, &packed);
    }
    true
}

const TILE: usize = 4;
const GROUP: usize = 4;

fn trailing(rest: &mut [f64], m: usize, end: usize, packed: &[[f64; PANEL]]) {
    let k = m - end;
    for c0 in (0..k).step_by(TILE) {
        let cols: &[[f64; PANEL]; TILE] = packed[c0..c0 + TILE].try_into().unwrap();
        for r0 in (c0..k).step_by(TILE) {
            let rows: &[[f64; PANEL]; TILE] = packed[r0..r0 + TILE].try_into().unwrap();
            let mut sum = [[0.0; TILE]; TILE];
            for t in 0..PANEL {
                for i in 0..TILE {
                    for j in 0..TILE {
                        sum[j][i] += rows[i][t] * cols[j][t];
                    }
                }
            }
            for (j, sum) in sum.iter().enumerate().take(k - c0) {
                let column = &mut rest[(c0 + j) * m..(c0 + j + 1) * m];
                for (i, v) in sum.iter().enumerate().take(k - r0) {
                    if r0 + i >= c0 + j {
                        column[end + r0 + i] -= v;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
