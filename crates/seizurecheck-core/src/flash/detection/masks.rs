//! Which of 16 pixels may turn or go on, with named vector instructions, on x86-64 only.
//! See docs/adr/0681-explicit-vector-instructions-come-from-the-crate-wide.md

use super::{BRIGHTEST_DARKER_Q, CHANGE_Q};
use bytemuck::cast;
use wide::{i8x16, i16x8, u16x8};

/// One bit for each of 16 masks of 16 bits.
#[inline(always)]
#[expect(
    clippy::inline_always,
    clippy::cast_possible_truncation,
    reason = "one step of the innermost loop; 16 lanes give 16 bits"
)]
fn bits(masks: [i16x8; 2]) -> u16 {
    i8x16::from_i16x16_saturate(cast(masks)).to_bitmask() as u16
}

/// Eight pixels: the extreme each is compared with, the light of now and how far it went back.
struct Eight {
    active: i16x8,
    now: i16x8,
    /// All ones where the pixel rises.
    rising: i16x8,
    /// Below 0 where the pixel went beyond its extreme.
    back: i16x8,
}

impl Eight {
    #[inline(always)]
    #[expect(clippy::inline_always, reason = "one step of the innermost loop")]
    fn new(active: [i16; 8], now: [i16; 8]) -> Self {
        let active = i16x8::from(active);
        let now: u16x8 = cast(now);
        let now: i16x8 = cast((now + u16x8::splat(32767)) >> 1_u32);
        let rising = active >> 15_u32;
        let back = ((now - (active & i16x8::splat(i16::MAX))) ^ rising) - rising;
        Self {
            active,
            now,
            rising,
            back,
        }
    }

    /// The pixels that rise and go on.
    #[inline(always)]
    #[expect(clippy::inline_always, reason = "one step of the innermost loop")]
    fn rise(&self) -> i16x8 {
        (self.now | i16x8::splat(i16::MIN)).simd_gt(self.active)
    }

    /// The pixels that fall and go on, if they have a direction.
    #[inline(always)]
    #[expect(clippy::inline_always, reason = "one step of the innermost loop")]
    fn fall(&self) -> i16x8 {
        self.active.simd_gt(self.now)
    }

    /// The pixels that may turn, if they have a direction.
    #[inline(always)]
    #[expect(clippy::inline_always, reason = "one step of the innermost loop")]
    fn turn<const LIMITED: bool>(&self) -> i16x8 {
        let mut far = self.back.simd_gt(i16x8::splat(CHANGE_Q - 1));
        if LIMITED {
            far &= !(self.rising & self.now.simd_gt(i16x8::splat(BRIGHTEST_DARKER_Q)));
        }
        far | self.back.simd_eq(i16x8::ZERO)
    }
}

/// Does the work of `turn_mask_directed_q16_split_plain`.
#[inline(always)]
#[expect(clippy::inline_always, reason = "the innermost loop")]
pub(super) fn turn_mask_directed_q16_split<const LIMITED: bool>(
    act: &[i16; 16],
    now: &[i16; 16],
) -> (u16, u16, u16) {
    let (act, now) = (act.as_chunks::<8>().0, now.as_chunks::<8>().0);
    let halves = [Eight::new(act[0], now[0]), Eight::new(act[1], now[1])];
    (
        bits([halves[0].rise(), halves[1].rise()]),
        bits([halves[0].fall(), halves[1].fall()]),
        bits([halves[0].turn::<LIMITED>(), halves[1].turn::<LIMITED>()]),
    )
}

/// Does the work of `turn_mask_ext_q16_split_plain`.
#[inline(always)]
#[expect(clippy::inline_always, reason = "the innermost loop")]
pub(super) fn turn_mask_ext_q16_split<const LIMITED: bool>(
    act: &[i16; 16],
    oth: &[i16; 16],
    now: &[i16; 16],
) -> (u16, u16, u16) {
    let (act, now) = (act.as_chunks::<8>().0, now.as_chunks::<8>().0);
    let oth = oth.as_chunks::<8>().0;
    let mut rise = [i16x8::ZERO; 2];
    let mut fall = rise;
    let mut turn = rise;
    for half in 0..2 {
        let eight = Eight::new(act[half], now[half]);
        let other = i16x8::from(oth[half]);
        rise[half] = eight.rise();
        fall[half] = eight.fall() & (other >> 15_u32);
        let directed = (eight.active | other) >> 15_u32;
        // Without a direction the pixel stays quiet from the lower end up to below the upper one.
        let left_the_range = eight.active.simd_gt(eight.now) | !other.simd_gt(eight.now);
        turn[half] = (directed & eight.turn::<LIMITED>()) | (!directed & left_the_range);
    }
    (bits(rise), bits(fall), bits(turn))
}
