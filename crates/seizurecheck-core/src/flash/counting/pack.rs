//! Bit slices go back to packed runs, so that the frame after a group is recorded in the layout from
//! which the next group starts. See
//! `docs/adr/0653-a-frame-alone-packs-the-runs-again.md`.

use super::{
    CONTINUED, Counter, Direction, FallenStarts, FrameNumber, HeadSlot, PAUSE, RING_BLOCK, Run,
    SPILL_BASE, SPILL_LIMIT, SPILL_PAUSE, SPILL_STARTS, STARTS, compact_spill,
};
use crate::bands::Bands;
use crate::flash::counting_bs::{BS_RING_W, BitSlicedBand, extract_u6};

/// The longest continuation of a run that fits beside its starts.
const LONGEST_CONTINUED: u32 = CONTINUED >> CONTINUED.trailing_zeros();

/// Swaps the rows and the bits of 64 words: bit `b` of word `a` becomes bit `a` of word `b`.
fn transpose(words: &mut [u64; 64]) {
    let mut half = 32;
    let mut low = u64::from(u32::MAX);
    while half != 0 {
        let mut row = 0;
        while row < 64 {
            let swapped = ((words[row] >> half) ^ words[row + half]) & low;
            words[row] ^= swapped << half;
            words[row + half] ^= swapped;
            row = (row + half + 1) & !half;
        }
        half /= 2;
        low ^= low << half;
    }
}

/// The packed runs of one pixel. Bit `a` of `starts` says that a run started `a` frames before
/// `now`. `last` is the frame of the last transition where it is known to be in the counting window,
/// and `paused` the frame of the run that started after a pause.
fn pack_pixel(
    starts: u64,
    now: FrameNumber,
    direction: Direction,
    last: Option<FrameNumber>,
    paused: Option<FrameNumber>,
) -> (HeadSlot, u16) {
    if starts == 0 {
        // The run started before the oldest frame of the bit slices. Only its direction matters,
        // and whether it went on inside the window.
        let window = FrameNumber::try_from(BS_RING_W).expect("64 frames");
        let head = now.saturating_sub(window).max(1);
        let slot = HeadSlot {
            head: Run::packed(head, direction, false),
            last: Run(last.unwrap_or(head) << 1),
        };
        return (slot, 0);
    }
    let newest = now - starts.trailing_zeros();
    let starts = starts >> starts.trailing_zeros();
    let pause_age = paused
        .filter(|&frame| frame <= newest)
        .map(|frame| newest - frame);
    let low = u32::try_from(starts & u64::from(STARTS)).expect("26 bits");
    let raw = match pause_age {
        // The mark belongs to the oldest start kept here. An older one can stay in the spill, and
        // once this one is spilled too, the mark there names the older one. No window that reaches
        // either is read from the spill. Whoever adds such a read has to cut the spill here as well.
        Some(age) if age < STARTS.count_ones() => (low & (u32::MAX >> (31 - age))) | PAUSE,
        _ => low,
    };
    // A start 24 or 25 frames before the newest one has a place here and in the spill. The next frame
    // shifts it on from the spill alone but takes the age of the pause from here, so it must be in both.
    let spilled = u16::try_from((starts >> SPILL_BASE) & u64::from(SPILL_STARTS)).expect("15 bits");
    let mark = match pause_age {
        Some(age) if spilled != 0 && (SPILL_BASE..SPILL_LIMIT).contains(&age) => SPILL_PAUSE,
        _ => 0,
    };
    let head = Run::packed(newest, direction, pause_age == Some(0));
    let continued = last.map_or(0, |last| last.saturating_sub(newest));
    if continued > LONGEST_CONTINUED {
        let last = Run((newest + continued) << 1);
        return (HeadSlot { head, last }, compact_spill(raw));
    }
    let last = Run(raw | (continued << CONTINUED.trailing_zeros()));
    (HeadSlot { head, last }, spilled | mark)
}

/// The packed planes of one band.
struct PackedBand<'a> {
    heads: &'a mut [HeadSlot],
    spill: &'a mut [u16],
    spill_active: &'a mut [u8],
    uniform: &'a mut [bool],
    /// For each ring place and block, as `Counter::block_newest` has them.
    newest: &'a mut [FrameNumber],
}

impl PackedBand<'_> {
    /// Takes over the runs of `bits`. Returns for each of `ring` places and each age before the
    /// newest frame how many pixels have a run there that started at `from` or later.
    fn take(self, bits: &BitSlicedBand, ring: usize, from: FrameNumber) -> Vec<[u32; BS_RING_W]> {
        let mut places = vec![[0_u32; BS_RING_W]; ring];
        let now = bits.last_now;
        for block in 0..bits.num_blocks {
            let core = &bits.core[block];
            if core.has_dir == 0 {
                continue;
            }
            let mut rows = [0_u64; BS_RING_W];
            let mut more_than = [0_u64; 16];
            for (age, row) in rows.iter_mut().enumerate() {
                let Some(frame) = FrameNumber::try_from(age)
                    .ok()
                    .and_then(|age| now.checked_sub(age))
                    .filter(|&frame| frame > 0)
                else {
                    break;
                };
                let starts = bits.starts_at(frame, block);
                *row = starts;
                if starts == 0 {
                    continue;
                }
                for place in (0..ring).rev() {
                    let before = if place == 0 {
                        u64::MAX
                    } else {
                        more_than[place - 1]
                    };
                    let here = starts & before & !more_than[place];
                    if here == 0 {
                        continue;
                    }
                    more_than[place] |= here;
                    if frame >= from {
                        places[place][age] += here.count_ones();
                    }
                    let newest = &mut self.newest[place * bits.num_blocks + block];
                    *newest = (*newest).max(frame);
                }
            }
            let first = block * RING_BLOCK;
            let pixels = RING_BLOCK.min(bits.pixels - first);
            let every = u64::MAX >> (RING_BLOCK - pixels);
            let paused = bits.paused_in_win_mask(block, now, 1);
            let alike = |word: u64| word & every == 0 || word & every == every;
            let uniform = core.has_dir & every == every
                && alike(core.last_dir)
                && alike(paused)
                && rows.iter().all(|&row| alike(row))
                && core.last_tr_off.iter().all(|&plane| alike(plane))
                && (paused == 0 || bits.pause_blocks[block].iter().all(|&plane| alike(plane)));
            transpose(&mut rows);
            let dated = |offset: u32| {
                (offset != 0 && bits.band_epoch != 0).then(|| bits.band_epoch + offset - 1)
            };
            let mut spills = false;
            for pixel in 0..if uniform { 1 } else { pixels } {
                if core.has_dir >> pixel & 1 == 0 {
                    continue;
                }
                let direction = if core.last_dir >> pixel & 1 == 0 {
                    Direction::Rising
                } else {
                    Direction::Falling
                };
                let after_a_pause = if paused >> pixel & 1 == 0 {
                    None
                } else {
                    dated(extract_u6(&bits.pause_blocks[block], pixel))
                };
                let last = dated(extract_u6(&core.last_tr_off, pixel));
                let (slot, spill) = pack_pixel(rows[pixel], now, direction, last, after_a_pause);
                self.heads[first + pixel] = slot;
                self.spill[first + pixel] = spill;
                spills |= spill != 0;
            }
            // Every pixel gets the runs, so whoever looks at one without this mark finds them too.
            if uniform {
                let slot = self.heads[first];
                self.heads[first..first + pixels].fill(slot);
                let spill = self.spill[first];
                self.spill[first..first + pixels].fill(spill);
            }
            self.uniform[block] = uniform;
            self.spill_active[block] = u8::from(spills);
        }
        places
    }
}

impl Counter {
    /// Whether [`Self::pack_from_bs_in`] can take over the bit slices: the packed runs name the
    /// starts of 26 frames.
    pub(crate) fn can_pack_from_bs(&self) -> bool {
        self.direct == 1
            && self.hist_valid
            && (self.ring == 7 || self.ring == 11)
            && self.bs.iter().all(|band| {
                band.last_now.saturating_sub(self.hist_window_from) < STARTS.count_ones()
            })
    }

    /// Turns the bit slices back into packed runs, with every start that both can hold. The
    /// counter must have all its runs itself: a twin copies the shared blocks first.
    pub(crate) fn pack_from_bs_in(&mut self, bands: &Bands) {
        assert!(self.can_pack_from_bs(), "the window fits the packed runs");
        self.bs_mode = false;
        self.bs_track_tile_hist = false;
        if self.bs.is_empty() {
            return;
        }
        let bits = core::mem::take(&mut self.bs);
        let band_newest = core::mem::take(&mut self.band_newest);
        self.ensure_allocated(bands);
        self.band_newest = band_newest;
        self.fallen = FallenStarts::default();
        self.forget_decoded();
        self.band_area_caches.clear();
        self.band_coarse_dirty.fill(true);
        let ring = self.ring;
        let from = self.hist_window_from;
        let jobs: Vec<_> = bits
            .iter()
            .zip(bands.of_mut(&mut self.heads))
            .zip(bands.of_mut(&mut self.spill))
            .zip(&mut self.spill_active)
            .zip(&mut self.uniform)
            .zip(&mut self.block_newest)
            .map(
                |(((((bits, heads), spill), spill_active), uniform), newest)| {
                    let band = PackedBand {
                        heads,
                        spill,
                        spill_active,
                        uniform,
                        newest,
                    };
                    (bits, band)
                },
            )
            .collect();
        let counted = bands.run(jobs, |(bits, band)| band.take(bits, ring, from));

        // The bit slices keep no count for each frame, only the totals.
        let cap = self.hist_cap;
        self.hist_counts.fill(0);
        if self.band_hist_enabled {
            self.band_hist_counts.clear();
            self.band_hist_counts.resize(bits.len() * ring * cap, 0);
        } else {
            self.band_hist_total.clear();
        }
        for (band, (bits, places)) in bits.iter().zip(&counted).enumerate() {
            for (place, ages) in places.iter().enumerate() {
                for (frame, &pixels) in (0..=bits.last_now).rev().zip(ages) {
                    if pixels == 0 {
                        continue;
                    }
                    let slot = frame as usize & (cap - 1);
                    self.hist_counts[place * cap + slot] += u64::from(pixels);
                    if self.band_hist_enabled {
                        self.band_hist_counts[(band * ring + place) * cap + slot] += pixels;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flash::counting::{BandRecordPlan, EdgeAllowance};

    /// The transitions of frame `now`. Some pixels rest for longer than the counting window, each until
    /// another frame, so that a run after a pause has every age when the bit slices are packed. Some
    /// only ever rise, so that a run outlasts the ring of the bit slices. Whole blocks change alike in
    /// the first part.
    fn transitions(
        now: FrameNumber,
        pixels: usize,
        random: &mut impl FnMut() -> u32,
    ) -> Vec<Option<Direction>> {
        (0..pixels)
            .map(|pixel| {
                let block = pixel / RING_BLOCK;
                if now < 60 && block.is_multiple_of(3) {
                    let beat = now + u32::try_from(block).expect("a block");
                    return match beat % 6 {
                        0 => Some(Direction::Rising),
                        3 => Some(Direction::Falling),
                        _ => None,
                    };
                }
                if pixel % 11 == 3 {
                    return (now % 5 == 2).then_some(Direction::Rising);
                }
                let number = random();
                let shift = u32::try_from(pixel / 7 % 70).expect("under 70");
                let rests = (now + shift) % 70 > 34 && pixel % 7 == 0;
                if rests || number % 8 < u32::try_from(block % 8).expect("under 8") {
                    None
                } else if number >> 8 & 1 == 0 {
                    Some(Direction::Rising)
                } else {
                    Some(Direction::Falling)
                }
            })
            .collect()
    }

    /// Records frame `now` into the bit slices of `counter`, as a group does.
    fn record_in_bit_slices(
        counter: &mut Counter,
        found: &[Option<Direction>],
        now: FrameNumber,
        from: FrameNumber,
        bands: &Bands,
    ) {
        let plan = BandRecordPlan::for_packed(now, from, (now - from) as usize + 1);
        let words = |of: Direction| -> Vec<u64> {
            let word = |block: &[Option<Direction>]| {
                (0..).zip(block).fold(0_u64, |word, (pixel, &found)| {
                    word | u64::from(found == Some(of)) << pixel
                })
            };
            found.chunks(RING_BLOCK).map(word).collect()
        };
        let (rises, falls) = (words(Direction::Rising), words(Direction::Falling));
        let blocks = bands.width() * crate::bands::BAND_ROWS / RING_BLOCK;
        let mut recorded = Vec::new();
        for (index, mut band) in counter.band_rings_raw(bands).into_iter().enumerate() {
            let first = index * blocks;
            let end = (first + blocks).min(rises.len());
            band.begin_batch_frames(now, now, from);
            let of_band = band.record_packed_bits(&rises[first..end], &falls[first..end], plan);
            recorded.extend(of_band.map(|of_band| (index, of_band)));
            band.finish_batch_frames(now, from);
        }
        counter.apply_batch_frame_record(plan, recorded);
    }

    #[test]
    fn runs_come_back_from_bit_slices_as_the_packed_runs_they_were() {
        let mut seed = 20_261_226_u32;
        let mut random = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed >> 8
        };
        let width = 128;
        let pixels = width * 35;
        let bands = Bands::new(width);
        let narrow = u32::try_from(width).expect("a width");
        let edges = Some(EdgeAllowance::TimeAndFrames);
        // The last three numbers are the frames of the window, for 13 frames each in turn. Under 24, a
        // frame alone no longer keeps the starts of the 39 frames before.
        for (limits, edges, by_band, windows) in [
            (&[6][..], edges, false, [26, 26, 26]),
            (&[6, 10][..], None, false, [26, 26, 26]),
            (&[6][..], None, true, [26, 26, 26]),
            (&[6][..], edges, false, [12, 12, 12]),
            (&[6, 10][..], edges, false, [26, 9, 17]),
        ] {
            let new = || {
                let mut counter =
                    Counter::new(narrow, pixels, limits, edges).compact(limits, false);
                if by_band {
                    counter.enable_band_hist();
                }
                counter
            };
            let (mut packed, mut returned) = (new(), new());
            let mut after_a_pause = 0;
            let mut from = 1;
            for now in 1_u32..=170 {
                let turn = usize::try_from(now / 13).expect("a frame");
                let window = windows[turn % windows.len()];
                from = from.max(now.saturating_sub(window - 1));
                let found = transitions(now, pixels, &mut random);
                packed.record(&found, None, now, from, None, &bands);
                // Groups of one to five frames, with one to six frames alone between them.
                if now % 11 < now / 11 % 5 + 1 {
                    returned.enable_or_convert_bitsliced(&bands, from);
                    assert!(returned.is_bitsliced());
                    record_in_bit_slices(&mut returned, &found, now, from, &bands);
                } else {
                    if returned.is_bitsliced() {
                        returned.pack_from_bs_in(&bands);
                    }
                    assert!(!returned.is_bitsliced() && returned.can_enable_bitsliced());
                    returned.record(&found, None, now, from, None, &bands);
                }
                let mut back = returned.clone();
                back.enable_or_convert_bitsliced(&bands, from);
                back.pack_from_bs_in(&bands);
                for counter in [&returned, &back] {
                    assert_eq!(counter.histogram_error(None), None, "frame {now}");
                }
                for pixel in 0..pixels {
                    let (expected, _) = packed.runs_since(pixel, from, None);
                    let (got, _) = back.runs_since(pixel, from, None);
                    assert_eq!(got, expected, "pixel {pixel} at frame {now}");
                    after_a_pause +=
                        usize::from(expected.last().is_some_and(|run| run.1 == Some(true)));
                }
            }
            assert!(after_a_pause > 0);
        }
    }

    #[test]
    fn a_window_of_more_frames_than_the_packed_runs_name_stays_out_of_them() {
        let bands = Bands::new(64);
        let mut counter = Counter::new(64, 64, &[6], None).compact(&[6], false);
        counter.enable_or_convert_bitsliced(&bands, 1);
        for now in 1..=27 {
            let found = vec![(now == 1).then_some(Direction::Rising); 64];
            record_in_bit_slices(&mut counter, &found, now, 1, &bands);
            assert_eq!(counter.can_pack_from_bs(), now <= 26, "frame {now}");
        }
    }
}
