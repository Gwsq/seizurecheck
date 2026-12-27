//! Rules out the windows of a line by the brackets of their edges, many at once, before the search
//! reads the picture for an exact place.
//!
//! The search of a line probes a window of steps from its last step to its first, and looks for the
//! exact places of the edges of each step until one breaks. In many of these windows a step near the
//! start breaks whatever the exact places are, because the places its edges can still have, their
//! brackets, are already too close, too far apart or too uneven. [`OpenWindows`] compares the brackets
//! first, so the search goes only to windows where no step breaks that way.
//!
//! # Why the search finds the same runs
//!
//! [`fast_edge_bracket_q`](super::fast_edge_bracket_q) holds the exact place of an edge. A step whose
//! brackets leave no fitting pair of periods breaks at the exact places too, and
//! [`probe_step_q_bracket`](super::probe_step_q_bracket) says so for the same reason, with the same
//! comparisons. Two rules on the ends of a line are left out here. That can only leave a window open
//! which the search then rules out itself. So [`OpenWindows::next`] never passes over a window that
//! holds, and the first window that holds is the same with and without it. The runs come from there,
//! with exact places.
//!
//! x86-64 names its instructions, see
//! `docs/adr/0681-explicit-vector-instructions-come-from-the-crate-wide.md`. Other processors run the
//! plain loop, and a test compares both.

use super::{AT_MASK_Q, EdgeQ, SHORTEST_PERIOD_STEPS};

#[cfg(not(target_arch = "x86_64"))]
use open_steps_plain as open_steps;
#[cfg(target_arch = "x86_64")]
use open_steps_wide as open_steps;

/// The longest period up to which eight periods fit 16 bits.
const LONGEST: i16 = 4095;
const SHORTEST: i16 = {
    assert!(SHORTEST_PERIOD_STEPS == 2);
    2
};

/// How many steps a look at `BRACKETS` brackets compares: a step takes four brackets.
const fn steps_in(brackets: usize) -> usize {
    brackets - 3
}

/// The windows of a line that can hold by the brackets of their edges, found for many windows at once.
pub(super) struct OpenWindows {
    /// The first window of `bits`.
    from: usize,
    /// Behind the last window of `bits`.
    to: usize,
    /// Bit `i` says that the window from edge `from + i` on is open.
    bits: u64,
}

impl OpenWindows {
    pub(super) const fn new() -> Self {
        Self {
            from: 0,
            to: 0,
            bits: 0,
        }
    }

    /// The first open window from `w` on, of those that start at `last` or before. A window has
    /// `w_len` steps, the first at edge `w`, which is 3 or more.
    #[inline]
    pub(super) fn next(
        &mut self,
        edges: &[EdgeQ],
        mut w: usize,
        last: usize,
        w_len: usize,
        longest: usize,
    ) -> Option<usize> {
        let Some(longest) = i16::try_from(longest)
            .ok()
            .filter(|&longest| longest <= LONGEST && w_len <= 32)
        else {
            return (w <= last).then_some(w);
        };
        while w <= last {
            if !(self.from..self.to).contains(&w) {
                // A look costs by its size, and most lines without a run have few edges.
                let steps = last - w + w_len;
                if steps <= steps_in(16) {
                    self.look::<24, 16>(edges, w, w_len, longest);
                } else if steps <= steps_in(32) {
                    self.look::<40, 32>(edges, w, w_len, longest);
                } else if steps <= steps_in(48) {
                    self.look::<56, 48>(edges, w, w_len, longest);
                } else {
                    self.look::<72, 64>(edges, w, w_len, longest);
                }
            }
            let left = self.bits >> (w - self.from);
            if left != 0 {
                let open = w + left.trailing_zeros() as usize;
                return (open <= last).then_some(open);
            }
            w = self.to;
        }
        None
    }

    /// Finds the open windows from `w` on whose steps all lie in the next `BRACKETS` brackets.
    #[inline(never)]
    fn look<const EDGES: usize, const BRACKETS: usize>(
        &mut self,
        edges: &[EdgeQ],
        w: usize,
        w_len: usize,
        longest: i16,
    ) {
        // The step at `w` reads the brackets from edge `w - 3` on, and that one the edge before it,
        // which edge 0 doesn't have. It is refined and doesn't look there.
        let (skipped, first) = (usize::from(w == 3), w.saturating_sub(4));
        let near = &edges[first..edges.len().min(w + EDGES - 4)];
        let mut bits = if let Ok(block) = near.try_into() {
            open_steps::<EDGES, BRACKETS>(block, longest)
        } else {
            let mut block = [EdgeQ::sentinel_start(); EDGES];
            block[skipped..skipped + near.len()].copy_from_slice(near);
            open_steps::<EDGES, BRACKETS>(&block, longest)
        };
        // From the steps that are open to the windows of `w_len` open steps.
        let mut held = 1;
        while held < w_len {
            let more = held.min(w_len - held);
            bits &= bits >> more;
            held += more;
        }
        *self = Self {
            from: w,
            to: w + steps_in(BRACKETS) + 1 - w_len,
            bits,
        };
    }
}

/// The steps that [`probe_step_q_bracket`](super::probe_step_q_bracket) doesn't break before it looks
/// for the exact place of an edge, but for its two rules on the ends of a line. Bit `i` is the step at
/// edge `i + 4` of the block.
///
/// `EDGES` is `BRACKETS + 8`, because each bracket needs the edges beside its own.
#[cfg(any(test, not(target_arch = "x86_64")))]
#[expect(
    clippy::needless_bitwise_bool,
    reason = "a lazy `&&` would keep the loop from running in vectors"
)]
fn open_steps_plain<const EDGES: usize, const BRACKETS: usize>(
    block: &[EdgeQ; EDGES],
    longest: i16,
) -> u64 {
    // The brackets of `fast_edge_bracket_q`. A falling edge is read as a rising one of the inverted
    // samples: `!v` is `-v - 1`, which turns the order around and never overflows.
    let (mut low, mut high) = ([0_i16; BRACKETS], [0_i16; BRACKETS]);
    for i in 0..BRACKETS {
        let [last, edge, next] = [block[i], block[i + 1], block[i + 2]];
        let [last_at, own, next_at] =
            [last, edge, next].map(|edge| (edge.at_and_flags & AT_MASK_Q).cast_signed());
        let flags = edge.at_and_flags.cast_signed();
        let falling = !(flags >> 15);
        let (before, after) = (last.extreme ^ falling, edge.extreme ^ falling);
        let (cur, prev) = (edge.cur ^ falling, edge.prev ^ falling);
        // Half of the sum of both extremes, rounded down and up, without the sum.
        let half = (before ^ after) >> 1;
        let (down, up) = ((before & after) + half, (before | after) - half);
        let refined = (flags << 1) >> 15;
        let cur_after = -i16::from(cur > up);
        let cur_before = -i16::from(cur < down) & !refined;
        let prev_before = -i16::from(prev < down);
        let prev_after = -i16::from(prev > up) & !refined;
        let near = cur_before | prev_before | refined;
        low[i] = ((own - cur_before) & near) | ((last_at + 1) & !near);
        let near = cur_after | refined;
        high[i] = ((own + prev_after) & near) | ((next_at - 1) & !near);
    }
    // The least and the most that the period between a bracket and the one two before can be.
    let (mut least, mut most) = ([0_i16; BRACKETS], [0_i16; BRACKETS]);
    for i in 0..BRACKETS - 2 {
        least[i] = low[i + 2] - high[i];
        most[i] = (high[i + 2] - low[i]).clamp(0, LONGEST);
    }
    let mut bits = 0;
    for i in 0..steps_in(BRACKETS) {
        let (p_min, p_max, k_min, k_max) = (least[i], most[i], least[i + 1], most[i + 1]);
        let in_band =
            (k_min <= longest) & (p_min <= longest) & (k_max >= SHORTEST) & (p_max >= SHORTEST);
        // `within_3_8_interval`. A period above `longest` may wrap here and is out already.
        let fits = ((k_min <= p_max + 1) | (k_min.wrapping_mul(5) <= 8 * p_max))
            & ((p_min <= k_max + 1) | (p_min.wrapping_mul(5) <= 8 * k_max));
        bits |= u64::from(in_band & fits) << i;
    }
    bits
}

#[cfg(target_arch = "x86_64")]
use bytemuck::cast;
#[cfg(target_arch = "x86_64")]
use wide::{i16x8, u64x2};

/// [`open_steps_plain`], eight brackets at a time.
#[cfg(target_arch = "x86_64")]
fn open_steps_wide<const EDGES: usize, const BRACKETS: usize>(
    block: &[EdgeQ; EDGES],
    longest: i16,
) -> u64 {
    const {
        assert!(EDGES == BRACKETS + 8 && BRACKETS.is_multiple_of(8) && BRACKETS <= 64);
    }
    // What lies behind the last bracket only reaches the three steps that the mask takes away.
    let nothing = [i16x8::splat(0); 2];
    let (eights, _) = block.as_chunks::<8>();
    let mut now = load_8(&eights[0]);
    let mut before = nothing;
    let mut periods = nothing;
    let mut bits = 0;
    for (at, eight) in eights[1..].iter().enumerate() {
        let next = load_8(eight);
        let brackets = brackets_8(&now, &next);
        now = next;
        if at > 0 {
            let more = periods_8(before, brackets);
            if at > 1 {
                bits |= open_8(periods, more, longest) << (8 * (at - 2));
            }
            periods = more;
        }
        before = brackets;
    }
    let more = periods_8(before, nothing);
    bits |= open_8(periods, more, longest) << (BRACKETS - 16);
    bits |= open_8(more, nothing, longest) << (BRACKETS - 8);
    bits & ((1 << steps_in(BRACKETS)) - 1)
}

/// The places with their flags, the extremes and both samples of eight edges, a vector of each.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[expect(clippy::inline_always, reason = "vectors stay in registers")]
fn load_8(edges: &[EdgeQ; 8]) -> [i16x8; 4] {
    // Each edge becomes one 64-bit number, so that the compiler reads two with one instruction.
    let two = |at: usize| -> i16x8 {
        cast(u64x2::from_array([edges[at], edges[at + 1]].map(|edge| {
            u64::from(edge.at_and_flags)
                | u64::from(edge.extreme.cast_unsigned()) << 16
                | u64::from(edge.cur.cast_unsigned()) << 32
                | u64::from(edge.prev.cast_unsigned()) << 48
        })))
    };
    let four = |at: usize| -> [u64x2; 2] {
        let (a, b) = (two(at), two(at + 2));
        let (low, high) = (a.interleave_low(b), a.interleave_high(b));
        [
            cast(low.interleave_low(high)),
            cast(low.interleave_high(high)),
        ]
    };
    let ([places, samples], [more_places, more_samples]) = (four(0), four(4));
    [
        cast(places.interleave_low(more_places)),
        cast(places.interleave_high(more_places)),
        cast(samples.interleave_low(more_samples)),
        cast(samples.interleave_high(more_samples)),
    ]
}

/// The eight lanes from lane `LANES`, 1 to 3, of `a` on, which go on in `b`.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[expect(clippy::inline_always, reason = "vectors stay in registers")]
fn from_lane<const LANES: u32>(a: i16x8, b: i16x8) -> i16x8 {
    let (a, b): (u64x2, u64x2) = (cast(a), cast(b));
    let middle = a.interleave_high(a).interleave_low(b);
    cast((a >> (16 * LANES)) | (middle << (64 - 16 * LANES)))
}

/// The lanes of `yes` where `mask` is set and those of `no` elsewhere.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[expect(clippy::inline_always, reason = "vectors stay in registers")]
fn pick(mask: i16x8, yes: i16x8, no: i16x8) -> i16x8 {
    (mask & yes) | (!mask & no)
}

/// The lower and upper ends of the brackets of the edges from the second of `now` to the first of
/// `next`, as in [`open_steps_plain`].
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[expect(clippy::inline_always, reason = "vectors stay in registers")]
fn brackets_8(now: &[i16x8; 4], next: &[i16x8; 4]) -> [i16x8; 2] {
    let places = i16x8::splat(AT_MASK_Q.cast_signed());
    let one = i16x8::splat(1);
    let [flags, after, cur, prev] = std::array::from_fn(|i| from_lane::<1>(now[i], next[i]));
    let falling = !(flags >> 15_u32);
    let (before, after) = (now[1] ^ falling, after ^ falling);
    let (cur, prev) = (cur ^ falling, prev ^ falling);
    let half = (before ^ after) >> 1_u32;
    let (down, up) = ((before & after) + half, (before | after) - half);
    let refined = (flags << 1_u32) >> 15_u32;
    let cur_after = cur.simd_gt(up);
    let cur_before = down.simd_gt(cur) & !refined;
    let prev_before = down.simd_gt(prev);
    let prev_after = prev.simd_gt(up) & !refined;
    let own = flags & places;
    let last = now[0] & places;
    let following = from_lane::<2>(now[0], next[0]) & places;
    [
        pick(
            cur_before | prev_before | refined,
            own - cur_before,
            last + one,
        ),
        pick(cur_after | refined, own + prev_after, following - one),
    ]
}

/// The least and the most that the period between each bracket of `now` and the one two behind it
/// can be.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[expect(clippy::inline_always, reason = "vectors stay in registers")]
fn periods_8([low, high]: [i16x8; 2], [next_low, next_high]: [i16x8; 2]) -> [i16x8; 2] {
    let most = from_lane::<2>(high, next_high) - low;
    [
        from_lane::<2>(low, next_low) - high,
        most.max(i16x8::splat(0)).min(i16x8::splat(LONGEST)),
    ]
}

/// The open steps of eight, a bit each: a step compares a period with the next one.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
#[expect(clippy::inline_always, reason = "vectors stay in registers")]
fn open_8([p_min, p_max]: [i16x8; 2], next: [i16x8; 2], longest: i16) -> u64 {
    let k_min = from_lane::<1>(p_min, next[0]);
    let k_max = from_lane::<1>(p_max, next[1]);
    let too_long = p_min.max(k_min).simd_gt(i16x8::splat(longest));
    let too_short = i16x8::splat(SHORTEST).simd_gt(p_max.min(k_max));
    // Five and eight times by shifts, which wrap as in the plain loop.
    let apart = |least: i16x8, most: i16x8| {
        least.simd_gt(most + i16x8::splat(1)) & ((least << 2_u32) + least).simd_gt(most << 3_u32)
    };
    let closed = too_long | too_short | apart(k_min, p_max) | apart(p_min, k_max);
    u64::from(!closed.to_bitmask() & 0xFF)
}

#[cfg(test)]
mod tests {
    use super::super::{fast_edge_bracket_q, within_3_8_interval};
    use super::*;

    /// Whole numbers below a limit, the same in every run.
    fn random(mut state: u64) -> impl FnMut(usize) -> usize {
        move |below| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            usize::try_from(state >> 33).unwrap() % below
        }
    }

    /// Edges in order along a line. Most change direction, some are refined, and with `anywhere` the
    /// samples lie anywhere in the range of 16 bits.
    fn random_edges(
        next: &mut impl FnMut(usize) -> usize,
        count: usize,
        wide: usize,
        anywhere: bool,
    ) -> Vec<EdgeQ> {
        let (mut at, mut rising) = (next(3), next(2) == 0);
        (0..count)
            .map(|_| {
                at += 1 + next(wide);
                rising ^= next(40) != 0;
                let mut sample = |from: usize, below: usize| {
                    let light = if anywhere {
                        next(65_280)
                    } else {
                        from + next(below)
                    };
                    i16::try_from(i32::try_from(light).unwrap() - 32_767).unwrap()
                };
                let extreme = sample(if rising { 20_000 } else { 2_000 }, 8_000);
                let mut edge = EdgeQ::new(at, rising, sample(1_000, 28_000), sample(1_000, 28_000));
                edge.extreme = extreme;
                if next(6) == 0 {
                    edge.mark_refined();
                }
                edge
            })
            .collect()
    }

    /// Whether the brackets around edge `k` leave the step there open, one comparison after the other.
    fn step_is_open(edges: &mut [EdgeQ], k: usize, longest: usize) -> bool {
        let [now, before, two_before, three_before] =
            [0, 1, 2, 3].map(|back| fast_edge_bracket_q(edges, k - back));
        let own = (now.0.saturating_sub(two_before.1), now.1 - two_before.0);
        let earlier = (
            before.0.saturating_sub(three_before.1),
            before.1 - three_before.0,
        );
        [own, earlier]
            .iter()
            .all(|&(least, most)| least <= longest && most >= SHORTEST_PERIOD_STEPS)
            && within_3_8_interval(own.0, own.1, earlier.0, earlier.1)
    }

    fn open_steps_are_those_that_no_bracket_breaks<const EDGES: usize, const BRACKETS: usize>() {
        let mut next = random(0x0FE7_57E9_B1A5_ED01);
        let mut open = 0;
        let cases = 20_000;
        for case in 0..cases {
            let wide = [4, 30, 200][case % 3];
            let mut edges = random_edges(&mut next, EDGES, wide, case.is_multiple_of(7));
            let block: &[EdgeQ; EDGES] = edges.as_slice().try_into().unwrap();
            let longest = [2, 40, 200, 4_095][next(4)];
            let short = i16::try_from(longest).unwrap();
            let bits = open_steps_plain::<EDGES, BRACKETS>(block, short);
            assert_eq!(
                open_steps::<EDGES, BRACKETS>(block, short),
                bits,
                "case {case}"
            );
            assert_eq!(bits >> steps_in(BRACKETS), 0);
            for step in 0..steps_in(BRACKETS) {
                let expected = step_is_open(&mut edges, step + 4, longest);
                assert_eq!(
                    (bits >> step) & 1 == 1,
                    expected,
                    "case {case}, step {step}"
                );
                open += usize::from(expected);
            }
        }
        let steps = cases * steps_in(BRACKETS);
        assert!(
            (steps / 6..steps * 5 / 6).contains(&open),
            "{open} of {steps} steps are open"
        );
    }

    #[test]
    fn open_steps_of_16_brackets_are_those_that_no_bracket_breaks() {
        open_steps_are_those_that_no_bracket_breaks::<24, 16>();
    }

    #[test]
    fn open_steps_of_32_brackets_are_those_that_no_bracket_breaks() {
        open_steps_are_those_that_no_bracket_breaks::<40, 32>();
    }

    #[test]
    fn open_steps_of_48_brackets_are_those_that_no_bracket_breaks() {
        open_steps_are_those_that_no_bracket_breaks::<56, 48>();
    }

    #[test]
    fn open_steps_of_64_brackets_are_those_that_no_bracket_breaks() {
        open_steps_are_those_that_no_bracket_breaks::<72, 64>();
    }

    /// Asks for the windows of whole lines of every length up to three looks, from edge 3 on and with
    /// jumps as the search makes them.
    #[test]
    fn the_next_window_is_the_first_whose_steps_are_all_open() {
        let mut next = random(0x51DE_0F7A_11E5_0001);
        let (mut found, mut passed_over, mut none) = (0, 0, 0);
        for case in 0..12_000_usize {
            let count = 6 + next(180);
            let mut edges = random_edges(&mut next, count, 3, false);
            let end = count - 1;
            // The search has the exact places of the ends of a line.
            edges[0].mark_refined();
            edges[end].mark_refined();
            let longest = 3 + next(12);
            let least = 3 + next(4);
            let w_len = 2 * least - 3;
            if end + 1 < 3 + w_len {
                continue;
            }
            // Now and then the caller asks for fewer windows than the line has.
            let all = end + 1 - w_len;
            let final_window = if next(4) == 0 { 3 + next(all - 2) } else { all };
            let open: Vec<bool> = (0..=end)
                .map(|k| k >= 3 && step_is_open(&mut edges, k, longest))
                .collect();
            let mut windows = OpenWindows::new();
            let mut w = 3;
            loop {
                let expected =
                    (w..=final_window).find(|&w| open[w..w + w_len].iter().all(|&open| open));
                assert_eq!(
                    windows.next(&edges, w, final_window, w_len, longest),
                    expected,
                    "case {case}, {count} edges, windows of {w_len} steps from {w} on"
                );
                let Some(at) = expected else {
                    none += 1;
                    break;
                };
                found += 1;
                passed_over += at - w;
                w = at + 1 + next(w_len + 2);
            }
        }
        assert!(
            found > 10_000 && passed_over > 10_000 && none > 5_000,
            "{found} found, {passed_over} passed over, {none} lines done"
        );
    }
}
