// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Position keys shared by skin weight transfer and delta mush.

use crate::Vec3;

/// A grid cell with 1e-5 input units per axis.
pub type Key = [i64; 3];

/// Round each coordinate to the nearest grid point. Equal keys weld together.
/// Points on opposite sides of a cell boundary remain distinct even at short distances.
pub fn near_key(p: Vec3) -> Key {
    p.map(|x| (x * 1e5).round() as i64)
}

#[test]
fn weld_uses_cells_and_rounds_halfway_away_from_zero() {
    assert_eq!(near_key([0.0, -0.0, 0.00000499]), [0, 0, 0]);
    assert_eq!(near_key([0.000005, -0.000005, 1.0]), [1, -1, 100000]);
}
