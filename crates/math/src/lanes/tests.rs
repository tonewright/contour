// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::Four;

#[test]
fn four_numbers_are_reckoned_each_with_the_one_in_its_place() {
    let (a, b) = (Four::of([1.0, 4.0, 9.0, f32::NAN]), Four::of([2.0, -4.0, 3.0, 5.0]));
    assert_eq!(
        [
            (a + b).each()[..3].to_vec(),
            (a - b).each()[..3].to_vec(),
            (a * b).each()[..3].to_vec(),
            (a / b).each()[..3].to_vec()
        ],
        [[3.0, 0.0, 12.0], [-1.0, 8.0, 6.0], [2.0, -16.0, 27.0], [0.5, -1.0, 3.0]].map(|v| v.to_vec())
    );
    assert_eq!((a.max(b).each(), a.sqrt().each()[..3].to_vec()), ([2.0, 4.0, 9.0, 5.0], vec![1.0, 2.0, 3.0]));
    assert_eq!(
        (b.over(b, 2.0).each(), b.sum(), (Four::all(1.0) + Four::ZERO).each()),
        ([0.0, 0.0, 3.0, 5.0], 6.0, [1.0; 4])
    );
    assert_eq!((a.below(Four::of([1.0, 3.0, 10.0, 0.0])), b.below(a)), (0b0101, 0b0110));
}
