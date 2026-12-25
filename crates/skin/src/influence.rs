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
/// bone first came. Empty where nothing counts. Returns the share of the whole that was dropped.
pub fn heaviest<B: Copy + Ord>(pairs: impl IntoIterator<Item = (B, f64)>, keep: usize, out: &mut Vec<(B, f64)>) -> f64 {
    out.clear();
    for (b, w) in pairs.into_iter().filter(|&(_, w)| counts(w)) {
        match out.iter_mut().find(|(at, _)| *at == b) {
            Some((_, sum)) => *sum += w,
            None => out.push((b, w)),
        }
    }
    let mut dropped = 0.0;
    while out.len() > keep {
        let lightest = (0..out.len())
            .min_by(|&i, &j| out[i].1.total_cmp(&out[j].1).then(out[j].0.cmp(&out[i].0)))
            .expect("more than kept");
        dropped += out.remove(lightest).1;
    }
    let sum: f64 = out.iter().map(|x| x.1).sum();
    if !counts(sum) {
        out.clear();
        return 0.0;
    }
    out.iter_mut().for_each(|x| x.1 /= sum);
    dropped / (sum + dropped)
}

/// Whether a share [`heaviest`] dropped moves a vertex: half a byte of weight, below which it rounds to nothing.
pub fn felt(share: f64) -> bool {
    share * 255.0 >= 0.5
}

/// `kept`'s weights as bytes into `out`, each its share of 255 by [`shares`], taken at 2^-40 of their sum. All zero
/// where nothing counts.
pub fn bytes<B>(kept: &[(B, f64)], out: &mut [u8]) {
    let sum: f64 = kept.iter().map(|x| x.1).filter(|&w| counts(w)).sum();
    if !counts(sum) {
        out[..kept.len()].fill(0);
        return;
    }
    shares_of(kept.len(), |k| if counts(kept[k].1) { (kept[k].1 / sum * FIXED).round() as u64 } else { 0 }, out);
}

/// `parts` as bytes into `out`, each its exact share of 255: rounded to the nearest, a half up, then the sum brought
/// to 255 a unit at a time on the share rounding moved furthest the other way, of two alike the earlier. All zero
/// where the parts are.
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
