// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Join approved split corners, smooth 32 sparse IDs, then measure an explicit output limit.

use contour_weights::bounded::{contacts, Error, Stencil};

fn main() -> Result<(), Error> {
    let positions = [[-1., 0., 0.], [0.; 3], [0.; 3], [1., 0., 0.], [0.; 3]];
    let component = [0, 0, 0, 0, 1];
    let hits = contacts(&positions, &[(1, 2), (1, 4)], 0.001, |a, b| component[a] == component[b])?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].vertices, (1, 2));
    assert_eq!(hits[0].distance, 0.);

    let seams: Vec<_> = hits.iter().map(|hit| hit.vertices).collect();
    let stencil = Stencil::new(&[false, true, true, false, true], &[(0, 1), (2, 3)], &seams)?;

    // A channel is a shared ID across all rows. Missing entries contribute zero.
    let ids = (0..32).map(|i| 100 + 7 * i);
    let half = |offset| ids.clone().skip(offset).take(16).map(|id| (id, 1. / 16.)).collect::<Vec<_>>();
    let rows = [half(0), half(0), half(16), half(16), vec![(100, 1.)]];
    let mut split = Vec::new();
    for id in ids {
        let mut plane = rows.each_ref().map(|row| row.iter().filter(|e| e.0 == id).map(|e| e.1).sum());
        let before = plane;
        stencil.smooth(&mut plane, 1, 3, 0.5)?;
        for v in [0, 3, 4] {
            assert_eq!(plane[v], before[v]);
        }
        assert_eq!(plane[1], plane[2]);
        split.push((id, plane[1]));
    }
    assert_eq!(split.len(), 32);
    assert!(split.iter().all(|&(_, w)| w == 1. / 32.));

    let mut limited = Vec::new();
    let loss = contour_skin::heaviest(split, 8, &mut limited);
    assert_eq!(loss, 0.75);
    Ok(())
}
