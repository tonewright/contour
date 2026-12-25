// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A vertex's bones and weights: lists merged and cut to the influences a vertex keeps.

/// Maximum influences kept by the inline surface passes. Use contour_skin::heaviest for other limits.
pub const INFLUENCES: usize = 8;

/// `pairs` cut to the [`INFLUENCES`] heaviest, weighing one.
pub fn kept(pairs: impl IntoIterator<Item = (usize, f64)>) -> Vec<(usize, f64)> {
    let mut out = Vec::with_capacity(INFLUENCES);
    contour_skin::heaviest(pairs, INFLUENCES, &mut out);
    out
}

/// A vertex's bones and weights, at most [`INFLUENCES`], held inline as the passes copy them.
#[derive(Clone, Copy, Default)]
pub struct W {
    len: u8,
    at: [(usize, f64); INFLUENCES],
}

impl W {
    /// Its bones and weights.
    pub fn get(&self) -> &[(usize, f64)] {
        &self.at[..usize::from(self.len)]
    }

    /// Whether it has no bones.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Whether `other` holds the same bones and the same weights to the bit.
    pub fn same(&self, other: &W) -> bool {
        self.len == other.len
            && self.get().iter().zip(other.get()).all(|(a, b)| a.0 == b.0 && a.1.to_bits() == b.1.to_bits())
    }
}

thread_local! {
    static SUMS: std::cell::RefCell<Vec<(usize, f64)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// [`kept`] of `pairs`, as a [`W`].
pub fn blended(pairs: impl Iterator<Item = (usize, f64)>) -> W {
    SUMS.with(|sums| {
        let mut out = sums.borrow_mut();
        contour_skin::heaviest(pairs, INFLUENCES, &mut out);
        let mut w = W { len: out.len() as u8, ..W::default() };
        w.at.iter_mut().zip(out.iter()).for_each(|(slot, &kept)| *slot = kept);
        w
    })
}
