// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A vertex's influences, one rule for every reader and writer: a bone named twice is one influence, the heaviest
//! are kept with ties to the lower bone, the kept weigh one together, and as bytes they sum to exactly 255.

/// Whether a weight moves its vertex at all: finite and above zero. Any other is no influence.
pub fn counts(w: f64) -> bool {
    w.is_finite() && w > 0.0
}

/// `pairs` as at most `keep` influences into `out`: each bone's counted weights summed, the lightest dropped while
/// more than `keep` remain (of two alike, the higher bone), and the rest divided by their sum, in the order each
/// bone first came. Returns the fraction discarded. Empty input and a zero limit return zero
/// and clear `out`. Keep the sum of input weights finite. The small path reuses `out`, while
/// lists with at least 32 distinct bones use O(n) scratch and O(n log n) time.
pub fn heaviest<B: Copy + Ord>(pairs: impl IntoIterator<Item = (B, f64)>, keep: usize, out: &mut Vec<(B, f64)>) -> f64 {
    out.clear();
    let mut valid = pairs.into_iter().filter(|&(_, w)| counts(w));
    for (b, w) in valid.by_ref() {
        match out.iter_mut().find(|(at, _)| *at == b) {
            Some((_, sum)) => *sum += w,
            None => {
                out.push((b, w));
                if out.len() == 32 {
                    break;
                }
            }
        }
    }
    let dropped = if out.len() == 32 { many(out, valid, keep) } else { trim(out, keep) };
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

/// Whether a share [`heaviest`] dropped moves a vertex: half a byte of weight, below which it rounds to nothing.
pub fn felt(share: f64) -> bool {
    share * 255.0 >= 0.5
}

/// `kept`'s weights as bytes into `out`, each its share of 255 by [`shares`], taken at 2^-40 of their sum. All zero
/// where nothing counts. Bytes beyond the input length remain untouched.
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
    if kept.len() <= 8 {
        let mut parts = [0; 8];
        for (k, v) in parts[..kept.len()].iter_mut().enumerate() {
            *v = part(k);
        }
        shares(&parts[..kept.len()], out);
    } else {
        shares_of(kept.len(), part, out);
    }
}

/// `parts` as bytes into `out`, each its exact share of 255: rounded to the nearest, a half up, then the sum brought
/// to 255 a unit at a time on the share rounding moved furthest the other way, of two alike the earlier. All zero
/// where the parts are.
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
