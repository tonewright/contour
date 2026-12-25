// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin weights and CPU skinning on caller-supplied values.
//! Supply the influence limit appropriate for the destination.
//!
//! ```
//! let mut out = Vec::new();
//! let loss = contour_skin::heaviest([(7u16, 1.0), (3, 2.0), (7, 1.0), (9, 1.0)], 2, &mut out);
//! assert_eq!(out, [(7, 0.5), (3, 0.5)]);
//! assert_eq!(loss, 0.2);
//! let mut packed = [0; 2];
//! contour_skin::bytes(&out, &mut packed);
//! assert_eq!(packed.iter().copied().map(u16::from).sum::<u16>(), 255);
//! ```

pub mod influence;
pub use influence::*;
mod pose;
pub use pose::{blended, posed, Place};
