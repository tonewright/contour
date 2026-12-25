// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn weld_uses_cells_and_rounds_halfway_away_from_zero() {
    assert_eq!(near_key([0.0, -0.0, 0.00000499]), [0, 0, 0]);
    assert_eq!(near_key([0.000005, -0.000005, 1.0]), [1, -1, 100000]);
}
