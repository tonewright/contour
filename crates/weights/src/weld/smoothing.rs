// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use super::{Shape, CHUNK};
use crate::influence::{blended, W};
use contour_math::{add, Vec3};
use rayon::prelude::*;

// Run small patches on the calling thread.
const SMOOTH_BATCH: usize = 64;

fn evened<'a>(shape: &Shape, n: usize, at: impl Fn(usize) -> &'a W) -> W {
    blended(shape.next[n].iter().map(|&m| at(m)).chain([at(n), at(n)]).flat_map(|l| l.get().iter().copied()))
}

/// Smooth weights over all points for `passes` iterations. Each point contributes twice
/// its own weights and once the weights of each neighbour.
pub fn smooth(shape: &Shape, pre: &[W], passes: usize) -> Vec<W> {
    all_points(pre.to_vec(), passes, |n, seen| evened(shape, n, |m| &seen[m]))
}

/// Apply [`smooth`] only to points marked `true` in `free`. Other points retain their weights.
///
/// # Panics
/// Panics if the mask and input lengths differ.
pub fn smooth_only(shape: &Shape, pre: &[W], free: &[bool], passes: usize) -> Vec<W> {
    passed(pre, free, passes, |n, seen| evened(shape, n, |m| &seen[m]))
}

/// Smooth displacements using the same mask and neighbour weights as [`smooth_only`].
///
/// # Panics
/// Panics if the mask and input lengths differ.
pub fn moved_only(shape: &Shape, pre: &[Vec3], free: &[bool], passes: usize) -> Vec<Vec3> {
    passed(pre, free, passes, |n, seen| {
        let sum = shape.next[n].iter().fold([0.0; 3], |a, &m| add(a, seen[m]));
        [0, 1, 2].map(|k| (sum[k] + 2.0 * seen[n][k]) / (shape.next[n].len() + 2) as f64)
    })
}

fn passed<T: Copy + Default + Send + Sync>(
    pre: &[T],
    free: &[bool],
    passes: usize,
    even: impl Fn(usize, &[T]) -> T + Sync,
) -> Vec<T> {
    assert_eq!(pre.len(), free.len(), "expected one mask entry per point");
    let mut cur = pre.to_vec();
    if passes == 0 {
        return cur;
    }
    if free.iter().all(|&b| b) {
        return all_points(cur, passes, even);
    }
    let list: Vec<usize> = (0..pre.len()).filter(|&n| free[n]).collect();
    if list.is_empty() {
        return cur;
    }
    let mut next = vec![T::default(); list.len()];
    for _ in 0..passes {
        let seen = &*cur;
        let step = |(v, &n): (&mut T, &usize)| *v = even(n, seen);
        match list.len() < CHUNK {
            true => next.iter_mut().zip(&list).for_each(step),
            false => next.par_iter_mut().zip(&list).for_each(step),
        }
        list.iter().zip(&next).for_each(|(&n, &v)| cur[n] = v);
    }
    cur
}

fn update<T: Send>(output: &mut [T], value: impl Fn(usize) -> T + Sync) {
    let step = |(n, v): (usize, &mut T)| *v = value(n);
    if output.len() < 2 * SMOOTH_BATCH {
        output.iter_mut().enumerate().for_each(step);
    } else {
        output.par_iter_mut().with_min_len(SMOOTH_BATCH).enumerate().for_each(step);
    }
}

fn all_points<T: Copy + Default + Send + Sync>(
    mut cur: Vec<T>,
    passes: usize,
    even: impl Fn(usize, &[T]) -> T + Sync,
) -> Vec<T> {
    if passes == 0 || cur.is_empty() {
        return cur;
    }
    let mut next = vec![T::default(); cur.len()];
    for _ in 0..passes {
        update(&mut next, |n| even(n, &cur));
        std::mem::swap(&mut cur, &mut next);
    }
    cur
}

/// Update the previous [`smooth`] result `last` after edits to `changed` points in `pre`.
/// An edit propagates up to `passes` edges. Computing those outputs reads up to twice that distance.
/// Returns `None` if the required region exceeds half the mesh or the distance overflows.
pub fn smoothed_near(shape: &Shape, pre: &[W], last: &[W], changed: &[usize], passes: usize) -> Option<Vec<W>> {
    if changed.is_empty() {
        return Some(last.to_vec());
    }
    let reach = passes.checked_mul(2)?;
    let mut depth = vec![usize::MAX; pre.len()];
    let mut list: Vec<usize> = Vec::new();
    for &n in changed {
        if depth[n] == usize::MAX {
            depth[n] = 0;
            list.push(n);
        }
    }
    let mut i = 0;
    while i < list.len() {
        let n = list[i];
        i += 1;
        if depth[n] == reach {
            continue;
        }
        for &m in &shape.next[n] {
            if depth[m] == usize::MAX {
                depth[m] = depth[n] + 1;
                list.push(m);
            }
        }
    }
    if list.len() * 2 > pre.len() {
        return None;
    }
    let mut local = vec![u32::MAX; pre.len()];
    for (i, &n) in list.iter().enumerate() {
        local[n] = i as u32;
    }
    let (mut vals, mut next): (Vec<W>, Vec<W>) =
        (list.iter().map(|&n| pre[n]).collect(), vec![W::default(); list.len()]);
    for pass in 1..=passes {
        let upto = list.partition_point(|&n| depth[n] <= reach - pass);
        update(&mut next[..upto], |i| evened(shape, list[i], |m| &vals[local[m] as usize]));
        std::mem::swap(&mut vals, &mut next);
    }
    let mut out = last.to_vec();
    let upto = list.partition_point(|&n| depth[n] <= passes);
    for (&n, &w) in list[..upto].iter().zip(&vals) {
        out[n] = w;
    }
    Some(out)
}
