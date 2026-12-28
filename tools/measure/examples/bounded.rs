// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Synthetic seam, smoothing and competing-hit measurements. Run in an isolated release process.

use contour_math::triangles::Triangles;
use contour_weights::bounded::{contacts, Stencil};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

struct Heap;
#[global_allocator]
static HEAP: Heap = Heap;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);

fn added(size: usize) {
    CALLS.fetch_add(1, Relaxed);
    PEAK.fetch_max(LIVE.fetch_add(size, Relaxed) + size, Relaxed);
}

// SAFETY: All pointers and layouts pass unchanged to System. Counters do not allocate or access the blocks.
unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            added(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, size) };
        if !p.is_null() {
            LIVE.fetch_sub(layout.size(), Relaxed);
            added(size);
        }
        p
    }
}

fn measure<T>(label: &str, loops: usize, mut run: impl FnMut() -> T) {
    drop(black_box(run()));
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    let calls = CALLS.load(Relaxed);
    drop(black_box(run()));
    let count = CALLS.load(Relaxed) - calls;
    let peak = PEAK.load(Relaxed).saturating_sub(base);
    let mut samples = [0.; 11];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..loops {
            drop(black_box(run()));
        }
        *sample = start.elapsed().as_secs_f64() * 1e6 / loops as f64;
    }
    samples.sort_by(f64::total_cmp);
    println!("{label:23} {:10.2} us   {peak:10} B   {count:8} allocations", samples[samples.len() / 2]);
}

fn queries(side: usize, loops: usize) {
    let mut triangles = Vec::new();
    let mut targets = Vec::new();
    for y in 0..side {
        for x in 0..side {
            let (x, y) = (x as f64, y as f64);
            for z in [0., 0.125] {
                triangles.push([[x, y, z], [x + 1., y, z], [x, y + 1., z]]);
                triangles.push([[x + 1., y + 1., z], [x, y + 1., z], [x + 1., y, z]]);
            }
            targets.push([x + 0.25, y + 0.25, 0.03125]);
        }
    }
    let tree = Triangles::new(triangles);
    for two in [false, true] {
        measure(if two { "two regions" } else { "one region" }, loops, || {
            for &p in &targets {
                let first = tree.nearest(p, 0.25, |_, _| true).unwrap();
                if two {
                    let other = tree.nearest(p, 0.25, |t, _| (t / 2) % 2 != (first.triangle / 2) % 2).unwrap();
                    black_box(other);
                }
                black_box(first);
            }
        });
    }
}

fn grid(side: usize, loops: usize) {
    let n = side * side;
    let mut positions = Vec::new();
    let mut edges = Vec::new();
    for i in 0..n {
        positions.push([(i % side) as f64, (i / side) as f64, 0.]);
        if i % side != 0 {
            edges.push((i - 1, i));
        }
        if i >= side {
            edges.push((if i < 2 * side { n + i - side } else { i - side }, i));
        }
    }
    positions.extend_from_within(..side);
    let seams: Vec<_> = (0..side).map(|i| (i, n + i)).collect();
    let mut editable = vec![true; n + side];
    editable[n - side..n].fill(false);
    measure("contacts", loops, || contacts(&positions, &seams, 0., |_, _| true).unwrap());
    // A diagonal pair exactly at the radius exercises all three coordinates.
    const UNIT: f64 = 1. / 16_384.;
    for p in &mut positions[n..] {
        *p = contour_math::add(*p, [2. * UNIT, 2. * UNIT, UNIT]);
    }
    assert_eq!(contacts(&positions, &seams, 3. * UNIT, |_, _| true).unwrap().len(), seams.len());
    measure("diagonal contacts", loops, || contacts(&positions, &seams, 3. * UNIT, |_, _| true).unwrap());
    measure("build stencil", loops, || Stencil::new(&editable, &edges, &seams).unwrap());
    let stencil = Stencil::new(&editable, &edges, &seams).unwrap();
    for channels in [1, 8, 32] {
        let input: Vec<_> = (1..=positions.len() * channels).map(|i| 1. / i as f64).collect();
        let mut values = input.clone();
        measure(&format!("smooth {channels} channels"), loops, || {
            values.copy_from_slice(&input);
            stencil.smooth(&mut values, channels, 3, 0.5).unwrap();
            black_box(&values);
        });
    }
}

fn main() {
    for (side, loops) in [(8, 100), (128, 1)] {
        println!("{} cells", side * side);
        queries(side, loops);
        grid(side, loops);
    }
}
