// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Four parallel f32 lanes using SSE on x86-64 and scalar operations elsewhere.

#[cfg(target_arch = "x86_64")]
// SAFETY: SSE is part of the x86-64 baseline. The intrinsics below operate only on register values.
use std::arch::x86_64::*;

#[cfg(target_arch = "x86_64")]
type Held = __m128;
#[cfg(not(target_arch = "x86_64"))]
type Held = [f32; 4];

/// Four single-precision lanes with element-wise arithmetic.
#[derive(Clone, Copy, Debug)]
#[repr(transparent)]
pub struct Four(Held);

macro_rules! each {
    ($($trait:ident $call:ident $intrinsic:ident $op:tt;)*) => {$(
        impl std::ops::$trait for Four {
            type Output = Four;
            #[inline(always)]
            fn $call(self, by: Four) -> Four {
                #[cfg(target_arch = "x86_64")]
                return Four(unsafe { $intrinsic(self.0, by.0) });
                #[cfg(not(target_arch = "x86_64"))]
                Four(std::array::from_fn(|k| self.0[k] $op by.0[k]))
            }
        }
    )*};
}

each! {
    Add add _mm_add_ps +;
    Sub sub _mm_sub_ps -;
    Mul mul _mm_mul_ps *;
    Div div _mm_div_ps /;
}

impl Four {
    /// Four positive zeroes.
    pub const ZERO: Four = Four::of([0.0; 4]);

    /// Pack scalars in lane order.
    #[inline(always)]
    pub const fn of(each: [f32; 4]) -> Four {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: both types hold four contiguous f32 lanes and accept every bit pattern.
        return Four(unsafe { std::mem::transmute::<[f32; 4], Held>(each) });
        #[cfg(not(target_arch = "x86_64"))]
        Four(each)
    }

    /// Broadcast `one` to all four lanes.
    #[inline(always)]
    pub const fn all(one: f32) -> Four {
        Four::of([one; 4])
    }

    /// Return the four lanes in their original order.
    #[inline(always)]
    pub const fn each(self) -> [f32; 4] {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: inverse of the conversion in Four::of.
        return unsafe { std::mem::transmute::<Held, [f32; 4]>(self.0) };
        #[cfg(not(target_arch = "x86_64"))]
        self.0
    }

    /// Square root in each lane. Negative inputs yield NaN.
    #[inline(always)]
    pub fn sqrt(self) -> Four {
        #[cfg(target_arch = "x86_64")]
        return Four(unsafe { _mm_sqrt_ps(self.0) });
        #[cfg(not(target_arch = "x86_64"))]
        Four(self.0.map(f32::sqrt))
    }

    /// Lane-wise maximum. Ties and unordered comparisons select the lane from `by`.
    #[inline(always)]
    pub fn max(self, by: Four) -> Four {
        #[cfg(target_arch = "x86_64")]
        return Four(unsafe { _mm_max_ps(self.0, by.0) });
        #[cfg(not(target_arch = "x86_64"))]
        Four(std::array::from_fn(|k| if self.0[k] > by.0[k] { self.0[k] } else { by.0[k] }))
    }

    /// Keep lanes where `of` exceeds `least`. Zero the others.
    #[inline(always)]
    pub fn over(self, of: Four, least: f32) -> Four {
        #[cfg(target_arch = "x86_64")]
        return Four(unsafe { _mm_and_ps(self.0, _mm_cmpgt_ps(of.0, Four::all(least).0)) });
        #[cfg(not(target_arch = "x86_64"))]
        Four(std::array::from_fn(|k| if of.0[k] > least { self.0[k] } else { 0.0 }))
    }

    /// Set bit `i` when lane `i` is at most `most[i]`. Lane zero is the low bit.
    #[inline(always)]
    pub fn below(self, most: Four) -> u32 {
        #[cfg(target_arch = "x86_64")]
        return unsafe { _mm_movemask_ps(_mm_cmple_ps(self.0, most.0)) } as u32;
        #[cfg(not(target_arch = "x86_64"))]
        (0..4).filter(|&k| self.0[k] <= most.0[k]).fold(0, |bits, k| bits | 1 << k)
    }

    /// Sum all four lanes.
    #[inline(always)]
    pub fn sum(self) -> f32 {
        let [a, b, c, d] = self.each();
        a + b + c + d
    }
}

#[cfg(test)]
mod tests;
