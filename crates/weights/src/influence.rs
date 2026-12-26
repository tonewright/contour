// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Inline storage for surface weight operations.

/// Maximum influences kept by the inline surface passes. Use contour_skin::heaviest for other limits.
pub const INFLUENCES: usize = 8;

/// Merge duplicate bones, retain up to [`INFLUENCES`] and normalize the result.
pub fn kept(pairs: impl IntoIterator<Item = (usize, f64)>) -> Vec<(usize, f64)> {
    let mut out = Vec::with_capacity(INFLUENCES);
    contour_skin::heaviest(pairs, INFLUENCES, &mut out);
    out
}

/// Up to [`INFLUENCES`] bone and weight pairs stored inline.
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

/// Apply [`kept`] and store the result inline, reusing per-thread scratch space.
pub fn blended(pairs: impl Iterator<Item = (usize, f64)>) -> W {
    SUMS.with(|sums| {
        let mut out = sums.borrow_mut();
        contour_skin::heaviest(pairs, INFLUENCES, &mut out);
        let mut w = W { len: out.len() as u8, ..W::default() };
        w.at.iter_mut().zip(out.iter()).for_each(|(slot, &kept)| *slot = kept);
        w
    })
}
