//! The turning points of 16 pixels at once with named vector instructions, on x86-64 only.
//! See docs/adr/0681-explicit-vector-instructions-come-from-the-crate-wide.md

use super::{CHANGE_20, CUTOFF_160};
use bytemuck::cast;
use wide::{i8x16, i16x8, i32x4, u8x16, u32x4};

/// What 16 pixels did in one frame, one bit a pixel.
pub(super) struct ShortTurns {
    /// The pixels that rose to a new high or turned upwards.
    pub(super) rise: u16,
    /// The pixels that fell to a new low or turned downwards.
    pub(super) fall: u16,
    /// The part of `rise` that differs by 20 cd/m2 from one of the last two frames.
    pub(super) short_rise: u16,
    /// The part of `fall` that differs by 20 cd/m2 from one of the last two frames.
    pub(super) short_fall: u16,
    /// Whether one of them did not start from the luminance of the frame before.
    pub(super) gradual: bool,
}

/// `yes` where `mask` is all ones, `no` where it is 0.
#[inline(always)]
#[expect(clippy::inline_always, reason = "one step of the innermost loop")]
fn choose(mask: i32x4, yes: i32x4, no: i32x4) -> i32x4 {
    (mask & yes) | (!mask & no)
}

/// One bit for each of 16 masks of 32 bits.
#[inline(always)]
#[expect(
    clippy::inline_always,
    clippy::cast_possible_truncation,
    reason = "one step of the innermost loop; 16 lanes give 16 bits"
)]
fn bits([a, b, c, d]: [i32x4; 4]) -> u16 {
    let halves: [i16x8; 2] = [
        i16x8::from_i32x8_saturate(cast([a, b])),
        i16x8::from_i32x8_saturate(cast([c, d])),
    ];
    let bytes: u8x16 = cast(i8x16::from_i16x16_saturate(cast(halves)));
    bytes.to_bitmask() as u16
}

/// Moves 16 pixels, each of which has a direction, on by one frame, like
/// `masked_turn_directed_soa` does for one pixel. A pixel with the luminance of the frame before
/// stays as it is. With `LIMITED` the darker of two states has to be below 160 cd/m2.
///
/// Every luminance has to be below 255 cd/m2, so that `active_q` can hold it.
#[inline]
#[expect(
    clippy::similar_names,
    reason = "the names of the extremes and their 16-bit form match those of the caller"
)]
pub(super) fn short_turns<const LIMITED: bool>(
    active: &mut [i32; 16],
    other: &mut [i32; 16],
    active_q: &mut [i16; 16],
    [older, before, now]: [&[u32; 16]; 3],
) -> ShortTurns {
    let sign = i32x4::splat(i32::MIN);
    let light = i32x4::splat(i32::MAX);
    let below_change = i32x4::splat(CHANGE_20.cast_signed() - 1);
    let cutoff = i32x4::splat(CUTOFF_160.cast_signed());

    let active = active.as_chunks_mut::<4>().0;
    let other = other.as_chunks_mut::<4>().0;
    let load = |from: &[u32; 16], four: usize| -> i32x4 {
        cast(u32x4::from(from.as_chunks::<4>().0[four]))
    };
    let mut rise = [i32x4::ZERO; 4];
    let mut fall = rise;
    let mut short_rise = rise;
    let mut short_fall = rise;
    let mut extremes = rise;
    let mut gradual = i32x4::ZERO;
    for four in 0..4 {
        let (old_active, old_other) = (i32x4::from(active[four]), i32x4::from(other[four]));
        let (older, before, now) = (load(older, four), load(before, four), load(now, four));

        // How far the pixel went back from its extreme, below 0 where it went beyond it.
        let rising = old_active >> 31_u32;
        let back = ((now - (old_active & light)) ^ rising) - rising;
        let same = now.simd_eq(before);
        let mut turned = !same & back.simd_gt(below_change);
        if LIMITED {
            // A pixel that falls has its low below the limit already.
            turned &= !rising | cutoff.simd_gt(now);
        }
        let went_on = !(same | back.simd_gt(i32x4::ZERO));
        let hit = went_on | turned;
        let rising = rising ^ turned;

        let new_active = choose(hit, now | (rising & sign), old_active);
        let new_other = choose(turned, old_active, old_other);
        active[four] = new_active.to_array();
        other[four] = new_other.to_array();
        extremes[four] = new_active;
        gradual |= hit & !(new_other & light).simd_eq(before);
        rise[four] = hit & rising;
        fall[four] = hit & !rising;

        // The lower one of the last two frames for a rise, the higher one for a fall. With the sign
        // turned for a rise, that is the higher one both times.
        let turn = |v: i32x4| (v ^ rising) - rising;
        let (turned_older, turned_before) = (turn(older), turn(before));
        let start = choose(
            turned_before.simd_gt(turned_older),
            turned_before,
            turned_older,
        );
        let mut short = hit & (start - turn(now)).simd_gt(below_change);
        if LIMITED {
            short &= cutoff.simd_gt(turn(start)) | cutoff.simd_gt(now);
        }
        short_rise[four] = short & rising;
        short_fall[four] = short & !rising;
    }

    // The luminance without its last 9 bits, and the sign: `pack_active_q`.
    let short_form = |v: i32x4| -> i32x4 {
        let value: u32x4 = cast(v & light);
        let value: i32x4 = cast(value >> 9_u32);
        value | ((v >> 31_u32) & i32x4::splat(!0x7FFF))
    };
    let [a, b, c, d] = extremes.map(short_form);
    let packed = active_q.as_chunks_mut::<8>().0;
    packed[0] = i16x8::from_i32x8_saturate(cast([a, b])).to_array();
    packed[1] = i16x8::from_i32x8_saturate(cast([c, d])).to_array();

    let gradual: u8x16 = cast(gradual);
    ShortTurns {
        rise: bits(rise),
        fall: bits(fall),
        short_rise: bits(short_rise),
        short_fall: bits(short_fall),
        gradual: gradual.to_bitmask() != 0,
    }
}
