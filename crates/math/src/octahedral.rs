// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::Vec3;

/// `d` spelled as two numbers from −1 to 1 about its third axis: its first two over its length in L1, the half behind
/// folded over the edges; none where `d` is zero or not finite.
pub fn fold(d: Vec3) -> Option<[f64; 2]> {
    let l1 = d[0].abs() + d[1].abs() + d[2].abs();
    if l1 == 0.0 || !l1.is_finite() {
        return None;
    }
    let (x, y) = (d[0] / l1, d[1] / l1);
    let sign = |v: f64| if v >= 0.0 { 1.0 } else { -1.0 };
    Some(if d[2] < 0.0 { [(1.0 - y.abs()) * sign(x), (1.0 - x.abs()) * sign(y)] } else { [x, y] })
}

/// The direction `fold` spelled as `pair`, at length one in L1.
pub fn unfold(pair: [f64; 2]) -> Vec3 {
    let [a, c] = pair;
    let z = 1.0 - a.abs() - c.abs();
    let folded = (-z).clamp(0.0, 1.0);
    let back = |v: f64| if v >= 0.0 { v - folded } else { v + folded };
    [back(a), back(c), z]
}
