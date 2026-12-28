// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Compare batched smoothing with a scalar reference on small generated graphs.

use contour_weights::bounded::Stencil;
use std::collections::BTreeSet;

struct Reference {
    group: Vec<usize>,
    neighbours: Vec<BTreeSet<usize>>,
}

impl Reference {
    fn new(editable: &[bool], edges: &[(usize, usize)], seams: &[(usize, usize)]) -> Self {
        // Relabel every member directly instead of walking parent chains.
        let mut group: Vec<_> = (0..editable.len()).collect();
        for &(a, b) in seams {
            let (x, y) = (group[a], group[b]);
            for id in &mut group {
                if *id == x || *id == y {
                    *id = x.min(y);
                }
            }
        }
        let mut neighbours = vec![BTreeSet::new(); editable.len()];
        for &(a, b) in edges {
            for (from, to) in [(a, b), (b, a)] {
                if editable[from] && group[from] != group[to] {
                    neighbours[group[from]].insert(group[to]);
                }
            }
        }
        Self { group, neighbours }
    }

    fn smooth(&self, input: &[f64], passes: usize, strength: f64) -> Vec<f64> {
        if passes == 0 || strength == 0. {
            return input.to_vec();
        }
        let mut values = input.to_vec();
        for (root, value) in values.iter_mut().enumerate() {
            if self.group[root] == root {
                let mut sum = 0.;
                let mut count = 0;
                for (&id, &v) in self.group.iter().zip(input) {
                    if id == root {
                        sum += v;
                        count += 1;
                    }
                }
                *value = sum / f64::from(count);
            }
        }
        for _ in 0..passes {
            let previous = values.clone();
            for (i, adjacent) in self.neighbours.iter().enumerate() {
                if !adjacent.is_empty() {
                    let mean = adjacent.iter().map(|&j| previous[j]).sum::<f64>() / adjacent.len() as f64;
                    values[i] = (1. - strength) * previous[i] + strength * mean;
                }
            }
        }
        self.group.iter().map(|&id| values[id]).collect()
    }
}

#[test]
fn generated_graphs_match_per_channel_bit_for_bit() {
    // Reproducible across 32- and 64-bit targets.
    const MULTIPLIER: u64 = 123_456_791;
    const INCREMENT: u64 = 17;
    for seed in 1..=1_000 {
        let n = seed % 31 + 1;
        let mut state = seed as u64;
        let mut sample = || {
            state = state.wrapping_mul(MULTIPLIER).wrapping_add(INCREMENT);
            ((state >> 9) % n as u64) as usize
        };
        let editable: Vec<_> = (0..n).map(|_| !sample().is_multiple_of(4)).collect();
        let mut pairs = |count| (0..count).map(|_| (sample(), sample())).collect::<Vec<_>>();
        let edges = pairs(3 * n);
        let mut seams = pairs(n / 2);
        seams.retain(|&(a, b)| editable[a] && editable[b]);
        let reference = Reference::new(&editable, &edges, &seams);
        let stencil = Stencil::new(&editable, &edges, &seams).unwrap();

        let channels = [1, 8, 32][seed % 3];
        let strength = [0., 0.27, 0.5, 1.][seed % 4];
        let passes = seed % 5;
        let input: Vec<_> = (0..n * channels).map(|_| sample() as f64 / n as f64).collect();
        let mut actual = input.clone();
        stencil.smooth(&mut actual, channels, passes, strength).unwrap();
        for channel in 0..channels {
            let plane: Vec<_> = input.chunks_exact(channels).map(|row| row[channel]).collect();
            for (i, expected) in reference.smooth(&plane, passes, strength).into_iter().enumerate() {
                let got = actual[i * channels + channel];
                assert_eq!(got.to_bits(), expected.to_bits(), "seed {seed}, vertex {i}, channel {channel}");
            }
        }
    }
}
