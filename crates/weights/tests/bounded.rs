// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use contour_weights::bounded::{contacts, Contact, Error, Stencil};
use rayon::ThreadPoolBuilder;

#[test]
fn only_eligible_listed_pairs_match_even_at_zero_distance() {
    let positions = [[0.; 3], [-0.; 3], [0.; 3], [0.; 3], [0., 0., 0.125], [f64::from_bits(1), 0., 0.]];
    let component = [0, 0, 1, 0, 0, 0];
    let candidates = [(4, 0), (0, 2), (1, 0), (0, 0), (1, 0), (5, 0)];
    let at = |d| contacts(&positions, &candidates, d, |a, b| component[a] == component[b]).unwrap();
    let split = Contact { vertices: (1, 0), distance: 0. };
    let tiny = Contact { vertices: (5, 0), distance: f64::from_bits(1) };
    assert_eq!(at(0.), [split, split]);
    assert_eq!(at(0.125_f64.next_down()), [split, split, tiny]);
    assert_eq!(at(0.125), [Contact { vertices: (4, 0), distance: 0.125 }, split, split, tiny]);
    assert!(contacts(&positions, &candidates, 1., |_, _| false).unwrap().is_empty());
}

fn check_cutoff(offset: [f64; 3], radius: f64) {
    let at = |r| contacts(&[[0.; 3], offset], &[(0, 1)], r, |_, _| true).unwrap();
    let expected = [Contact { vertices: (0, 1), distance: radius }];
    assert_eq!(at(radius), expected, "{offset:?}");
    assert!(at(radius.next_down()).is_empty(), "{offset:?}");
    assert_eq!(at(radius.next_up()), expected, "{offset:?}");
}

#[test]
fn diagonal_cutoffs_are_inclusive_in_every_axis_order() {
    // With unequal decimal components, adding the largest square first changes the last bit.
    let radius = contour_math::norm([0.1, 0.1, 0.3]);
    for offset in [[0.1, 0.1, 0.3], [0.1, 0.3, 0.1], [0.3, 0.1, 0.1]] {
        check_cutoff(offset, radius);
    }

    // Integer lengths scaled by a power of two have exact binary cutoffs.
    const UNIT: f64 = 1. / 16_384.;
    for x in 1..=64 {
        for y in x..=64 {
            for z in 1..=64 {
                let squared = x * x + y * y + z * z;
                let r = f64::from(squared).sqrt();
                if r.fract() == 0. {
                    let [a, b, c] = [x, y, z].map(|v| f64::from(v) * UNIT);
                    for offset in [[a, b, c], [a, c, b], [b, a, c], [b, c, a], [c, a, b], [c, b, a]] {
                        check_cutoff(offset, r * UNIT);
                    }
                }
            }
        }
    }
}

#[test]
fn contact_distance_preserves_extreme_scales() {
    for unit in [f64::from_bits(1), f64::MIN_POSITIVE, 1., 2.0_f64.powi(1021)] {
        check_cutoff([2. * unit, -2. * unit, unit], 3. * unit);
    }
    let extremes = [[f64::MAX; 3], [-f64::MAX; 3]];
    assert!(contacts(&extremes, &[(0, 1)], f64::MAX, |_, _| true).unwrap().is_empty());
}

#[test]
fn diagnostics_identify_the_bad_vertex_or_parameter() {
    for (error, detail) in [
        (Error::Vertex(37), "37"),
        (Error::Position(18), "18"),
        (Error::FixedSeam(24), "24"),
        (Error::Strength, "strength"),
        (Error::Layout, "channel"),
        (Error::Distance, "distance"),
    ] {
        assert!(error.to_string().contains(detail));
    }
}

#[test]
fn invalid_inputs_fail_before_smoothing() {
    let points = [[0.; 3], [f64::NAN; 3]];
    let pairs = [(0, 1)];
    for d in [-1., f64::NAN, f64::INFINITY] {
        assert_eq!(contacts(&points, &pairs, d, |_, _| true), Err(Error::Distance));
    }
    assert!(contacts(&points, &pairs, 0., |_, _| false).unwrap().is_empty());
    assert_eq!(contacts(&points, &pairs, 0., |_, _| true), Err(Error::Position(1)));
    assert_eq!(contacts(&points, &[(2, 0)], 0., |_, _| unreachable!()), Err(Error::Vertex(2)));
    let flags = [true, false];
    assert_eq!(Stencil::new(&flags, &[(0, 2)], &[]).unwrap_err(), Error::Vertex(2));
    assert_eq!(Stencil::new(&flags, &[], &[(3, 0)]).unwrap_err(), Error::Vertex(3));
    assert_eq!(Stencil::new(&flags, &[], &pairs).unwrap_err(), Error::FixedSeam(1));
    let stencil = Stencil::new(&flags, &pairs, &[]).unwrap();
    let mut values = [1., 2.];
    for channels in [0, 2, usize::MAX] {
        assert_eq!(stencil.smooth(&mut values, channels, 1, 1.), Err(Error::Layout));
    }
    for strength in [f64::NAN, -0.5, 1.1] {
        assert_eq!(stencil.smooth(&mut values, 1, 1, strength), Err(Error::Strength));
    }
    assert_eq!(values, [1., 2.]);
    Stencil::new(&[], &[], &[]).unwrap().smooth(&mut [], 32, 1, 1.).unwrap();
}

// A fixed left endpoint, two copies of x, y, a fixed right endpoint and a separate panel.
fn reference([left, a, b, mut y, right, panel]: [f64; 6], passes: usize, s: f64) -> [f64; 6] {
    if passes == 0 || s == 0. {
        return [left, a, b, y, right, panel];
    }
    let mut x = (a + b) / 2.;
    for _ in 0..passes {
        (x, y) = ((1. - s) * x + s * ((left + y) / 2.), (1. - s) * y + s * ((x + right) / 2.));
    }
    [left, x, x, y, right, panel]
}

#[test]
fn split_and_fixed_rows_match_independent_scalar_steps_bit_for_bit() {
    let points = [[-1., 0., 0.], [0.; 3], [0.; 3], [1., 0., 0.], [2., 0., 0.], [0.; 3]];
    let hits = contacts(&points, &[(1, 2), (2, 5)], 0., |_, b| b != 5).unwrap();
    let edges = [(0, 1), (2, 3), (3, 4), (3, 1), (2, 2), (1, 2)];
    let stencil = Stencil::new(
        &[false, true, true, true, false, true],
        &edges,
        &hits.iter().map(|h| h.vertices).collect::<Vec<_>>(),
    )
    .unwrap();
    for channels in [1, 8, 32] {
        let mut input: Vec<_> = (1..=6 * channels).map(|i| i as f64 / 256.).collect();
        input[0] = -0.;
        input[5 * channels] = -0.;
        for passes in [0, 1, 4] {
            for s in [0., 0.25, 1.] {
                let mut values = input.clone();
                stencil.smooth(&mut values, channels, passes, s).unwrap();
                for k in 0..channels {
                    let mut plane = std::array::from_fn(|v| input[v * channels + k]);
                    let expected = reference(plane, passes, s);
                    stencil.smooth(&mut plane, 1, passes, s).unwrap();
                    for v in 0..6 {
                        assert_eq!(values[v * channels + k].to_bits(), expected[v].to_bits());
                        assert_eq!(plane[v].to_bits(), expected[v].to_bits());
                    }
                    assert!(values[channels + k] > 0.);
                }
            }
        }
    }
}

#[test]
fn transitive_seam_with_no_edges_averages_each_split_once() {
    let links = [(3, 2), (2, 1), (0, 1), (3, 2), (1, 3), (4, 4)];
    let stencil = Stencil::new(&[true, true, true, true, false], &[], &links).unwrap();
    let mut values = [0., 1., 2., 5., 99.];
    stencil.smooth(&mut values, 1, 1, 0.1).unwrap();
    assert_eq!(values, [2., 2., 2., 2., 99.]);
}

#[test]
fn worker_count_and_connection_order_do_not_change_any_bits() {
    const N: usize = 4096;
    let mut edges: Vec<_> = (0..N).flat_map(|i| [(i, (i + 1) % N), (i, (i + 19) % N)]).collect();
    let mut seams: Vec<_> = (1..N - 2).step_by(37).flat_map(|i| [(i, i + 1), (i + 2, i + 1)]).collect();
    let run = |workers, edges: &[_], seams: &[_]| {
        let stencil = Stencil::new(&[true; N], edges, seams).unwrap();
        let mut values: Vec<_> = (1..=N * 32).map(|i| 1. / i as f64).collect();
        ThreadPoolBuilder::new().num_threads(workers).build().unwrap().install(|| {
            stencil.smooth(&mut values, 32, 5, 0.3).unwrap();
        });
        values.into_iter().map(f64::to_bits).collect::<Vec<_>>()
    };
    let expected = run(1, &edges, &seams);
    assert_eq!(expected, run(4, &edges, &seams));
    edges.reverse();
    seams.reverse();
    assert_eq!(expected, run(8, &edges, &seams));
}
