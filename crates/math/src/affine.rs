// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{add, inverse, mat_mul, mat_vec, scale, sub, to_matrix, Mat3, Quat, Vec3, IDENTITY3};

/// Affine transform `x ↦ m·x + t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    /// Linear part, stored by row.
    pub m: Mat3,
    /// Translation added after the linear part.
    pub t: Vec3,
}

impl Affine {
    /// The transform that leaves every point unchanged.
    pub const IDENTITY: Affine = Affine { m: IDENTITY3, t: [0.0; 3] };

    /// From three rows of four floats, with translation in the last column. `p' = row · (p, 1)`.
    pub fn from_rows(rows: &[[f32; 4]; 3]) -> Affine {
        let r = |i: usize| rows[i].map(f64::from);
        let (a, b, c) = (r(0), r(1), r(2));
        Affine { m: [[a[0], a[1], a[2]], [b[0], b[1], b[2]], [c[0], c[1], c[2]]], t: [a[3], b[3], c[3]] }
    }

    /// Return three single-precision rows with translation in the last column.
    pub fn rows(&self) -> [[f32; 4]; 3] {
        let row = |i: usize| [self.m[i][0] as f32, self.m[i][1] as f32, self.m[i][2] as f32, self.t[i] as f32];
        [row(0), row(1), row(2)]
    }

    /// Transform a point, including translation.
    pub fn apply(&self, p: Vec3) -> Vec3 {
        add(mat_vec(&self.m, p), self.t)
    }

    /// `self ∘ other`: `other` first.
    pub fn then_after(&self, other: &Affine) -> Affine {
        Affine { m: mat_mul(&self.m, &other.m), t: self.apply(other.t) }
    }

    /// Apply local scale, rotate, then translate by `to`.
    pub fn posed(turn: Quat, to: Vec3, scale: Vec3) -> Affine {
        let m = to_matrix(turn);
        Affine { m: [0, 1, 2].map(|i| [m[i][0] * scale[0], m[i][1] * scale[1], m[i][2] * scale[2]]), t: to }
    }

    /// Turn `m` about `pivot`, then move `pivot` to `to`.
    pub fn about(m: Mat3, pivot: Vec3, to: Vec3) -> Affine {
        Affine { m, t: sub(to, mat_vec(&m, pivot)) }
    }

    /// Scale uniformly by `factor` while keeping `about` fixed.
    pub fn scaled(factor: f64, about: Vec3) -> Affine {
        let m = [[factor, 0.0, 0.0], [0.0, factor, 0.0], [0.0, 0.0, factor]];
        Affine::about(m, about, about)
    }

    /// Invert this transform. Return `None` if the linear part fails [`crate::inverse`].
    pub fn inverse(&self) -> Option<Affine> {
        let m = inverse(&self.m)?;
        Some(Affine { m, t: scale(mat_vec(&m, self.t), -1.0) })
    }
}
