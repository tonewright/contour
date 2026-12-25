// SPDX-License-Identifier: GPL-3.0-or-later

//! Structural checks for callers that receive positions and flat triangle indices.

use crate::Vec3;
use std::fmt;

/// First structural problem found by [`validate`]. All offsets are zero-based.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum MeshError {
    /// Vertex count exceeds the range of a 32-bit count.
    TooManyVertices,
    /// The index count exceeds the range of a 32-bit count.
    TooManyIndices,
    /// One or two indices remain after the last complete triangle.
    IncompleteTriangle {
        /// Total number of indices supplied.
        indices: usize,
    },
    /// A position contains NaN or infinity.
    NonFinite {
        /// Position index.
        vertex: usize,
        /// Coordinate index, from x to z.
        axis: usize,
    },
    /// An index refers outside the position slice.
    OutOfBounds {
        /// Offset into the flat index slice.
        offset: usize,
        /// Value read at that offset.
        index: u32,
        /// Length of the position slice.
        vertices: usize,
    },
}

impl fmt::Display for MeshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyVertices => f.write_str("vertex count exceeds u32"),
            Self::TooManyIndices => f.write_str("index count exceeds u32"),
            Self::IncompleteTriangle { indices } => write!(f, "{indices} indices leave an incomplete triangle"),
            Self::NonFinite { vertex, axis } => {
                write!(f, "position {vertex} has a nonfinite coordinate on axis {axis}")
            }
            Self::OutOfBounds { offset, index, vertices } => {
                write!(f, "index {offset} refers to vertex {index} in a mesh with {vertices} vertices")
            }
        }
    }
}

impl std::error::Error for MeshError {}

/// Check finite positions, 32-bit counts, complete triangles and index bounds without allocation.
/// Return the original indices grouped by triangle. Repeated corners and empty meshes are valid.
/// The caller still sets memory budgets, checks attribute lengths and chooses geometric tolerances.
///
/// ```
/// use contour_math::mesh::{validate, MeshError};
/// let points = [[0.0; 3]; 3];
/// assert_eq!(validate(&points, &[0, 2, 1])?, &[[0, 2, 1]]);
/// assert!(matches!(validate(&points, &[0, 1, 3]), Err(MeshError::OutOfBounds { offset: 2, .. })));
/// # Ok::<(), MeshError>(())
/// ```
pub fn validate<'a>(positions: &[Vec3], indices: &'a [u32]) -> Result<&'a [[u32; 3]], MeshError> {
    u32::try_from(positions.len()).map_err(|_| MeshError::TooManyVertices)?;
    u32::try_from(indices.len()).map_err(|_| MeshError::TooManyIndices)?;
    let (triangles, rest) = indices.as_chunks::<3>();
    if !rest.is_empty() {
        return Err(MeshError::IncompleteTriangle { indices: indices.len() });
    }
    for (vertex, p) in positions.iter().enumerate() {
        if let Some(axis) = p.iter().position(|v| !v.is_finite()) {
            return Err(MeshError::NonFinite { vertex, axis });
        }
    }
    for (offset, &index) in indices.iter().enumerate() {
        if index as usize >= positions.len() {
            return Err(MeshError::OutOfBounds { offset, index, vertices: positions.len() });
        }
    }
    Ok(triangles)
}
