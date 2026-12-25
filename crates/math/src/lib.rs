// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Three-space in `f64`: vectors, three-by-three matrices (rows), affine transforms, the symmetric eigensolver, turns
//! as quaternions, the nearest point of a triangle, the nearest of many points by a k-d tree, items filed by the
//! cells of a grid, and a direction spelled octahedral in two numbers; its vectors in `f32` too, as sheets and meshes
//! hold them. Nothing here knows about bones, meshes or files.
//!
//! ```
//! use contour_math::Affine;
//!
//! let transform = Affine::scaled(2.0, [1.0, 0.0, 0.0]);
//! let point = [2.0, 0.0, 0.0];
//! let moved = transform.apply(point);
//! assert_eq!(moved, [3.0, 0.0, 0.0]);
//! assert_eq!(transform.inverse().unwrap().apply(moved), point);
//! ```

/// A three-component point, direction or offset in double precision.
pub type Vec3 = [f64; 3];
/// Rows.
pub type Mat3 = [[f64; 3]; 3];

/// Identity matrix for three-dimensional vectors.
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

macro_rules! vectors {
    ($real:ty, $bits:ty) => {
        /// Componentwise sum.
        #[inline]
        pub fn add(a: [$real; 3], b: [$real; 3]) -> [$real; 3] {
            [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
        }

        /// Componentwise difference `a - b`.
        #[inline]
        pub fn sub(a: [$real; 3], b: [$real; 3]) -> [$real; 3] {
            [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
        }

        /// Multiply each component by a scalar.
        #[inline]
        pub fn scale(a: [$real; 3], s: $real) -> [$real; 3] {
            [a[0] * s, a[1] * s, a[2] * s]
        }

        /// Euclidean inner product.
        #[inline]
        pub fn dot(a: [$real; 3], b: [$real; 3]) -> $real {
            a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
        }

        /// Right-handed cross product `a × b`.
        #[inline]
        pub fn cross(a: [$real; 3], b: [$real; 3]) -> [$real; 3] {
            [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
        }

        /// The key two points weld by: equal exactly, `-0.0` and `0.0` one point.
        pub fn point_key(a: [$real; 3]) -> [$bits; 3] {
            a.map(|c| (c + 0.0).to_bits())
        }

        /// Euclidean length.
        #[inline]
        pub fn norm(a: [$real; 3]) -> $real {
            dot(a, a).sqrt()
        }

        /// `a` at unit length, or `None` where it has none to scale.
        #[inline]
        pub fn unit(a: [$real; 3]) -> Option<[$real; 3]> {
            let n = norm(a);
            (n > 1e-12 && n.is_finite()).then(|| scale(a, 1.0 / n))
        }
    };
}

vectors!(f64, u64);

/// The vectors in `f32`, by the same rules.
pub mod single {
    vectors!(f32, u32);
}

/// The point a share `t` of the way from `a` to `b`.
#[inline]
pub fn lerp(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    add(a, scale(sub(b, a), t))
}

/// `v` reflected across the plane through the origin square to the unit `normal`.
pub fn reflect(v: Vec3, normal: Vec3) -> Vec3 {
    sub(v, scale(normal, 2.0 * dot(v, normal)))
}

/// The reflection across the plane through the origin square to the unit `normal`, as a matrix.
pub fn reflection(normal: Vec3) -> Mat3 {
    std::array::from_fn(|r| std::array::from_fn(|c| IDENTITY3[r][c] - 2.0 * normal[r] * normal[c]))
}

/// Multiply a column vector by a row-major matrix.
#[inline]
pub fn mat_vec(m: &Mat3, v: Vec3) -> Vec3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

/// Compose two linear transforms, applying `b` first and `a` second.
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

/// Exchange rows and columns.
pub fn transpose(m: &Mat3) -> Mat3 {
    [[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]]
}

/// Invert a matrix. Return `None` for a nonfinite determinant or one with magnitude below 1e-18.
pub fn inverse(m: &Mat3) -> Option<Mat3> {
    let c0 = cross(m[1], m[2]);
    let det = dot(m[0], c0);
    if det.abs() < 1e-18 || !det.is_finite() {
        return None;
    }
    let c1 = cross(m[2], m[0]);
    let c2 = cross(m[0], m[1]);
    let d = 1.0 / det;
    Some([[c0[0] * d, c1[0] * d, c2[0] * d], [c0[1] * d, c1[1] * d, c2[1] * d], [c0[2] * d, c1[2] * d, c2[2] * d]])
}

/// `m`'s rows made orthonormal by Gram–Schmidt from the first, the third their cross; none where the first two rows are
/// parallel or one is zero.
pub fn orthonormal(m: &Mat3) -> Option<Mat3> {
    let x = unit(m[0])?;
    let y = unit(sub(m[1], scale(x, dot(m[1], x))))?;
    Some([x, y, unit(cross(x, y))?])
}

/// The column `c` of `m`.
pub fn column(m: &Mat3, c: usize) -> Vec3 {
    [m[0][c], m[1][c], m[2][c]]
}

/// The matrix whose columns are `x`, `y` and `z`.
pub fn from_columns(x: Vec3, y: Vec3, z: Vec3) -> Mat3 {
    [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]]
}

/// The rotation part's axis scaled by twice the sine of its angle: the skew part of `m`, which needs no division and
/// keeps its sign from frame to frame.
pub fn spin(m: &Mat3) -> Vec3 {
    [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]]
}

mod affine;
pub mod cells;
mod eigen;
pub mod kdtree;
pub mod lanes;
pub mod mesh;
mod near;
/// Encode and decode unit directions in two coordinates.
pub mod octahedral;
pub mod triangles;
mod turn;
pub mod weld;

pub use affine::Affine;
pub use eigen::{largest_eigenvalue, symmetric_eigen};
pub use near::{closest, on_segment};
pub use turn::*;

#[cfg(test)]
mod tests;
