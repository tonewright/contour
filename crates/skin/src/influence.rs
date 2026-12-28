// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Select and quantize bone weights. Each bone appears once in the result.

/// Return true for finite, positive weights.
pub fn counts(w: f64) -> bool {
    w.is_finite() && w > 0.0
}

const SORT_THRESHOLD: usize = 32;
const INLINE_PARTS: usize = 8;

/// Merge duplicate bones, retain the `keep` largest weights and normalize them into `out`.
/// Lower bone IDs win ties at the cutoff. Survivors retain first encounter order.
///
/// Returns the fraction of total weight discarded. With no valid weights or a zero limit,
/// clears `out` and returns zero. The sum of valid weights must be finite.
/// Below 32 distinct bones this reuses `out`. Larger inputs need O(n) scratch and O(n log n) time.
pub fn heaviest<B: Copy + Ord>(pairs: impl IntoIterator<Item = (B, f64)>, keep: usize, out: &mut Vec<(B, f64)>) -> f64 {
    out.clear();
    let mut valid = pairs.into_iter().filter(|&(_, w)| counts(w));
    for (b, w) in valid.by_ref() {
        match out.iter_mut().find(|(at, _)| *at == b) {
            Some((_, sum)) => *sum += w,
            None => {
                out.push((b, w));
                if out.len() == SORT_THRESHOLD {
                    break;
                }
            }
        }
    }
    let dropped = if out.len() == SORT_THRESHOLD { many(out, valid, keep) } else { trim(out, keep) };
    let sum: f64 = out.iter().map(|x| x.1).sum();
    if !counts(sum) {
        out.clear();
        return 0.0;
    }
    out.iter_mut().for_each(|x| x.1 /= sum);
    dropped / (sum + dropped)
}

#[inline]
fn trim<B: Ord>(out: &mut Vec<(B, f64)>, keep: usize) -> f64 {
    let mut dropped = 0.0;
    while out.len() > keep {
        let lightest = (0..out.len())
            .min_by(|&i, &j| out[i].1.total_cmp(&out[j].1).then(out[j].0.cmp(&out[i].0)))
            .expect("more than kept");
        dropped += out.remove(lightest).1;
    }
    dropped
}

// Preserve the order of every floating-point addition, including the weights discarded at the cutoff.
#[cold]
fn many<B: Copy + Ord>(out: &mut Vec<(B, f64)>, rest: impl Iterator<Item = (B, f64)>, keep: usize) -> f64 {
    let mut rows: Vec<_> = out.drain(..).chain(rest).enumerate().map(|(i, (b, w))| (b, i, w)).collect();
    rows.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    rows.dedup_by(|later, first| {
        if later.0 != first.0 {
            return false;
        }
        first.2 += later.2;
        true
    });
    let count = rows.len().saturating_sub(keep);
    if count > 0 {
        rows.sort_unstable_by(|a, b| a.2.total_cmp(&b.2).then(b.0.cmp(&a.0)));
    }
    let (discard, survivors) = rows.split_at_mut(count);
    let loss = discard.iter().map(|row| row.2).sum();
    survivors.sort_unstable_by_key(|row| row.1);
    out.extend(survivors.iter().map(|&(b, _, w)| (b, w)));
    loss
}

/// Return true if the discarded fraction rounds to at least one byte unit out of 255.
pub fn felt(share: f64) -> bool {
    share * 255.0 >= 0.5
}

/// Quantize the positive finite weights to a total of 255 using [`shares`] with 40 fractional bits.
/// If the sum is zero or nonfinite, write zeros. Leave bytes beyond `kept.len()` untouched.
///
/// # Panics
/// Panics if `out` is shorter than `kept`.
pub fn bytes<B>(kept: &[(B, f64)], out: &mut [u8]) {
    let sum: f64 = kept.iter().map(|x| x.1).filter(|&w| counts(w)).sum();
    if !counts(sum) {
        out[..kept.len()].fill(0);
        return;
    }
    let part = |k: usize| if counts(kept[k].1) { (kept[k].1 / sum * FIXED).round() as u64 } else { 0 };
    if kept.len() <= INLINE_PARTS {
        let mut parts = [0; INLINE_PARTS];
        for (k, v) in parts[..kept.len()].iter_mut().enumerate() {
            *v = part(k);
        }
        shares(&parts[..kept.len()], out);
    } else {
        shares_of(kept.len(), part, out);
    }
}

/// Distribute 255 byte units in proportion to integer weights. Round halves up, then
/// correct the largest rounding errors first. Earlier entries win ties.
/// Write zeros if all weights are zero.
///
/// # Panics
/// Panics if `out` is shorter than `parts`.
pub fn shares(parts: &[u64], out: &mut [u8]) {
    shares_of(parts.len(), |k| parts[k], out);
}

const FIXED: f64 = (1u64 << 40) as f64;

fn shares_of(n: usize, part: impl Fn(usize) -> u64, out: &mut [u8]) {
    let total: u128 = (0..n).map(|k| u128::from(part(k))).sum();
    if total == 0 {
        out[..n].fill(0);
        return;
    }
    let mut given = 0i64;
    for (k, o) in out[..n].iter_mut().enumerate() {
        // Doubling 255 and the denominator lets us round halves up with integers.
        *o = ((510 * u128::from(part(k)) + total) / (2 * total)) as u8;
        given += i64::from(*o);
    }
    let error = |k: usize, o: u8| 255 * i128::from(part(k)) - i128::from(o) * total as i128;
    for _ in 0..(255 - given).unsigned_abs() {
        let step: i128 = if given < 255 { 1 } else { -1 };
        let pick = (0..n)
            .filter(|&k| if step > 0 { out[k] < 255 } else { out[k] > 0 })
            .max_by(|&a, &b| (error(a, out[a]) * step).cmp(&(error(b, out[b]) * step)).then(b.cmp(&a)));
        let Some(k) = pick else { break };
        out[k] = (i128::from(out[k]) + step) as u8;
        given += step as i64;
    }
}

#[cfg(test)]
mod tests;
