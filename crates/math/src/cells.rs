// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Uniform 3D grid for point and bounding-box queries.

/// A grid of item indices in insertion order within each cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cells {
    low: [i64; 3],
    across: [usize; 3],
    keys: Option<Vec<[i64; 3]>>,
    starts: Vec<u32>,
    items: Vec<u32>,
}

const DENSE_PER_FILING: usize = 4;
const DENSE_CELL_ALLOWANCE: usize = 64;

impl Cells {
    /// Index each input box in every cell between its low and high keys, inclusive.
    pub fn new(boxes: impl IntoIterator<Item = ([i64; 3], [i64; 3])>) -> Self {
        let mut filed: Vec<([i64; 3], u32)> = Vec::new();
        for (item, (low, high)) in boxes.into_iter().enumerate() {
            if (0..3).any(|axis| low[axis] > high[axis]) {
                continue;
            }
            for x in low[0]..=high[0] {
                for y in low[1]..=high[1] {
                    for z in low[2]..=high[2] {
                        filed.push(([x, y, z], item as u32));
                    }
                }
            }
        }
        let (low, high) = filed.iter().fold(([i64::MAX; 3], [i64::MIN; 3]), |(lo, hi), (k, _)| {
            ([lo[0].min(k[0]), lo[1].min(k[1]), lo[2].min(k[2])], [hi[0].max(k[0]), hi[1].max(k[1]), hi[2].max(k[2])])
        });
        let along = |a: usize| usize::try_from(high[a] as i128 - low[a] as i128 + 1).ok();
        let across: [usize; 3] =
            std::array::from_fn(|a| if filed.is_empty() { 0 } else { along(a).unwrap_or(usize::MAX) });
        let cells = across.iter().try_fold(1usize, |n, &a| n.checked_mul(a));
        match cells.filter(|&n| n <= DENSE_PER_FILING * filed.len() + DENSE_CELL_ALLOWANCE) {
            Some(cells) => {
                let mut starts = vec![0u32; cells + 1];
                let at = |k: [i64; 3]| {
                    (((k[2] - low[2]) as usize * across[1] + (k[1] - low[1]) as usize) * across[0])
                        + (k[0] - low[0]) as usize
                };
                for (k, _) in &filed {
                    starts[at(*k) + 1] += 1;
                }
                for i in 0..cells {
                    starts[i + 1] += starts[i];
                }
                let mut next = starts.clone();
                let mut items = vec![0u32; filed.len()];
                for (k, item) in &filed {
                    let slot = &mut next[at(*k)];
                    items[*slot as usize] = *item;
                    *slot += 1;
                }
                Self { low, across, keys: None, starts, items }
            }
            None => {
                filed.sort_unstable();
                let (mut keys, mut starts) = (Vec::new(), Vec::new());
                for (at, (k, _)) in filed.iter().enumerate() {
                    if keys.last() != Some(k) {
                        keys.push(*k);
                        starts.push(at as u32);
                    }
                }
                starts.push(filed.len() as u32);
                Self { low, across, keys: Some(keys), starts, items: filed.into_iter().map(|(_, item)| item).collect() }
            }
        }
    }

    /// Index one point per input key. A cell can contain multiple points.
    pub fn points(keys: impl IntoIterator<Item = [i64; 3]>) -> Self {
        Self::new(keys.into_iter().map(|k| (k, k)))
    }

    /// Return the item indices in cell `key` in insertion order.
    #[inline]
    pub fn at(&self, key: [i64; 3]) -> &[u32] {
        let span = match &self.keys {
            Some(keys) => keys.binary_search(&key).ok().map(|i| self.starts[i] as usize..self.starts[i + 1] as usize),
            None => self.slot(key).map(|i| self.starts[i] as usize..self.starts[i + 1] as usize),
        };
        span.map_or(&[], |span| &self.items[span])
    }

    /// Iterate over the item lists of nonempty cells.
    pub fn all(&self) -> impl Iterator<Item = &[u32]> + '_ {
        let spans = self.starts.len().saturating_sub(1);
        (0..spans)
            .map(|i| &self.items[self.starts[i] as usize..self.starts[i + 1] as usize])
            .filter(|items| !items.is_empty())
    }

    /// Call `each` with the index and distance of each point within radius `r` of `p`.
    /// Build the grid from the same `points` and cell size `side` using [`key`].
    pub fn within(&self, side: f64, points: &[[f64; 3]], p: [f64; 3], r: f64, mut each: impl FnMut(usize, f64)) {
        self.around(side, points, p, r, |i, off| {
            let d = off.iter().map(|x| x * x).sum::<f64>().sqrt();
            if d <= r {
                each(i, d);
            }
        });
    }

    /// Visit candidates in the cells intersecting the query cube, passing the index and
    /// `p - points[i]`. Use [`Self::within`] to exclude points outside the sphere.
    pub fn around(&self, side: f64, points: &[[f64; 3]], p: [f64; 3], r: f64, mut each: impl FnMut(usize, [f64; 3])) {
        if self.items.is_empty() || r < 0.0 || r.is_nan() || side <= 0.0 || !side.is_finite() {
            return;
        }
        let mut low = key(p.map(|c| c - r), side);
        let mut high = key(p.map(|c| c + r), side);
        let mut visit = |i: u32| {
            let at = points[i as usize];
            each(i as usize, crate::sub(p, at));
        };
        if let Some(keys) = &self.keys {
            // Sparse keys are sorted in query order. Scan occupied cells for very wide boxes.
            let cells = (0..3).fold(1u128, |n, a| n.saturating_mul(u128::from(low[a].abs_diff(high[a])) + 1));
            if cells > keys.len() as u128 {
                let first = keys.partition_point(|k| k < &low);
                for (j, k) in keys.iter().enumerate().skip(first).take_while(|(_, k)| **k <= high) {
                    if (1..3).all(|a| (low[a]..=high[a]).contains(&k[a])) {
                        for &i in &self.items[self.starts[j] as usize..self.starts[j + 1] as usize] {
                            visit(i);
                        }
                    }
                }
                return;
            }
        } else {
            for a in 0..3 {
                low[a] = low[a].max(self.low[a]);
                high[a] = high[a].min(self.low[a] + (self.across[a] - 1) as i64);
                if low[a] > high[a] {
                    return;
                }
            }
        }
        for x in low[0]..=high[0] {
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    for &i in self.at([x, y, z]) {
                        visit(i);
                    }
                }
            }
        }
    }

    #[inline]
    fn slot(&self, key: [i64; 3]) -> Option<usize> {
        let mut at = 0;
        for a in (0..3).rev() {
            let along = usize::try_from(key[a].checked_sub(self.low[a])?).ok()?;
            if along >= self.across[a] {
                return None;
            }
            at = at * self.across[a] + along;
        }
        Some(at)
    }
}

/// The cell of side `side` that `p` lies in.
#[inline]
pub fn key(p: [f64; 3], side: f64) -> [i64; 3] {
    p.map(|c| (c / side).floor() as i64)
}

/// Single-precision version of [`key`].
pub fn key_single(p: [f32; 3], side: f32) -> [i64; 3] {
    p.map(|c| (c / side).floor() as i64)
}

/// Iterate over offsets on a cubic shell in x, y, z order. Ring zero contains just the origin.
pub fn ring(ring: i64) -> impl Iterator<Item = [i64; 3]> {
    let all = move || -ring..ring + 1;
    let ends = move |inside: bool| -> Vec<i64> {
        if inside {
            vec![-ring, ring]
        } else {
            all().collect()
        }
    };
    all().flat_map(move |x| {
        let face = x.abs() == ring;
        all().flat_map(move |y| {
            let edge = face || y.abs() == ring;
            ends(!edge).into_iter().map(move |z| [x, y, z])
        })
    })
}

#[cfg(test)]
mod tests;
