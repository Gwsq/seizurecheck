//! Random clips for code that holds the pixels of a band in blocks of 64.
//!
//! The pixels of a band run on from one row into the next. So a row can begin and end inside a
//! block at a width that is no multiple of 64, and the last block of a band is partly empty where 16
//! rows are no whole number of blocks, which needs a width that is no multiple of 4. All widths in
//! `scenes.rs` are multiples of 4. Here most are 1 to 63 pixels past a multiple of 64.
//!
//! Most of what changes reaches the right edge. Small flashes let frames be counted in groups for
//! long, and large ones, which can begin late, end the groups. The seed decides everything.

use seizurecheck_core::colour::{ColourDescription, Matrix, Primaries, Range as Levels, Transfer};
use seizurecheck_core::frame::{
    BitDepth, ChromaSubsampling, FieldOrder, Frame, FrameFormat, Pixels, TimeBase, Timestamp,
};
use seizurecheck_core::rule_set::{RULE_SETS, RuleSet};

use super::scenes::{Clip, Colour, Random};

/// Pairs that flash: in grey by much and by little, and from grey or black to red.
const PAIRS: [[Colour; 2]; 9] = [
    [[16, 128, 128], [235, 128, 128]],
    [[60, 128, 128], [200, 128, 128]],
    [[82, 128, 128], [199, 128, 130]],
    [[60, 128, 128], [90, 128, 128]],
    [[160, 128, 128], [235, 128, 128]],
    [[60, 128, 128], [63, 102, 240]],
    [[16, 128, 128], [81, 90, 240]],
    [[126, 96, 140], [61, 103, 237]],
    [[24, 122, 140], [235, 128, 128]],
];

/// What one part of the picture shows while it is there.
#[derive(Clone, Copy)]
enum Content {
    /// The two colours in turn, each for this many frames.
    Flash(usize),
    /// Bars of this many pixels in the two colours, which swap after so many frames, or never.
    Stripes(usize, Option<usize>),
}

/// A part of the picture that changes. A later one covers those before it.
struct Part {
    left: usize,
    right: usize,
    top: usize,
    bottom: usize,
    /// How many pixels the left side moves to the right from each row to the next.
    slant: usize,
    /// One in this many pixels, 1 for each.
    sparse: usize,
    first: usize,
    last: usize,
    colours: [Colour; 2],
    content: Content,
}

impl Part {
    /// A part of a clip of `frames` frames whose large flashes begin at `calm` or later.
    fn random(
        random: &mut Random,
        (width, height): (usize, usize),
        frames: usize,
        calm: usize,
    ) -> Self {
        let large = random.one_in(3);
        let across = if large {
            width / 2 + random.below(width / 2 + 1)
        } else {
            1 + random.below((width / 6).max(1))
        };
        let across = across.min(width);
        let down = if large {
            height / 2 + random.below(height / 2 + 1)
        } else {
            1 + random.below(height)
        };
        // The pixels behind the last ones of a band are the first ones of the next band, so parts at
        // the left edge matter too.
        let left = match random.below(6) {
            0 => random.below(width - across + 1),
            1 | 2 => 0,
            _ => width - across,
        };
        let top = if random.one_in(2) {
            height - down
        } else {
            random.below(height - down + 1)
        };
        let first = if large {
            calm + random.below(frames - calm)
        } else if random.one_in(2) {
            random.below(4)
        } else {
            random.below(frames / 2)
        };
        let steps = random.of(&[1, 2, 2, 3, 3, 4, 5, 7]);
        Self {
            left,
            right: left + across,
            top,
            bottom: top + down,
            slant: random.of(&[0, 0, 0, 1, 3]),
            sparse: random.of(&[1, 1, 1, 1, 2, 3, 5]),
            first,
            last: first + random.below(frames),
            colours: random.of(&PAIRS),
            content: if random.one_in(5) {
                let swap = random.one_in(2).then_some(steps);
                Content::Stripes(random.of(&[2, 3, 4, 8]), swap)
            } else {
                Content::Flash(steps)
            },
        }
    }

    fn at(&self, frame: usize, row: usize, column: usize) -> Option<Colour> {
        let within = (self.first..=self.last).contains(&frame)
            && (self.top..self.bottom).contains(&row)
            && (self.left + self.slant * (row - self.top)..self.right).contains(&column)
            && (row * 7 + column * 3 + row * column).is_multiple_of(self.sparse);
        if !within {
            return None;
        }
        let shown = frame - self.first;
        let turn = match self.content {
            Content::Flash(steps) => shown / steps,
            Content::Stripes(bar, swap) => column / bar + swap.map_or(0, |steps| shown / steps),
        };
        Some(self.colours[turn % 2])
    }
}

/// A width from 8 to 2,100, mostly just past a multiple of 64.
fn width(random: &mut Random) -> usize {
    let blocks = random.of(&[0, 0, 1, 1, 1, 2, 2, 3, 5, 6, 11, 16, 22, 32]);
    let width = match random.below(10) {
        0 => 8 + random.below(2_093),
        1 => blocks * 64,
        2 => blocks * 64 + 1 + random.below(63),
        // No multiple of 4.
        _ => blocks * 64 + 1 + random.below(16) * 4 + random.below(3),
    };
    width.clamp(8, 2_100)
}

/// The clip of `seed`. It has 24 to 44 frames per second, so a counting window can be too long for
/// the packed runs.
pub fn clip(seed: u64) -> Clip {
    clip_of(seed, false)
}

/// The clip of `seed` for groups that end and start again: 8 to 30 frames per second, a width that
/// bit slices can hold, and one to three bursts of flashes at random places with calm between them.
pub fn bursts(seed: u64) -> Clip {
    clip_of(seed, true)
}

/// A burst of flashes over much of the picture, for half a second to two seconds.
fn burst(random: &mut Random, size: (usize, usize), length: usize, rate: u32) -> Part {
    let second = usize::try_from(rate).expect("a small rate");
    let mut part = Part::random(random, size, length, 0);
    let (width, height) = size;
    if !random.one_in(4) {
        part.left = random.of(&[0, 0, width / 8, width / 3]);
        part.right = width - random.of(&[0, 0, width / 8]);
        part.top = random.of(&[0, 0, height / 4]);
        part.bottom = height - random.of(&[0, 0, height / 4]);
        part.slant = 0;
        part.sparse = random.of(&[1, 1, 1, 2]);
    }
    part.first = random.below(length * 9 / 10);
    part.last = part.first + second / 2 + random.below(second * 3 / 2);
    // About three to eight flashes in a second, two turns each.
    let steps = random.of(&[second / 6, second / 7, second / 8, second / 10, second / 16, 1]);
    part.content = Content::Flash(steps.max(1));
    part
}

fn clip_of(seed: u64, bursts: bool) -> Clip {
    let mut random = Random(seed.wrapping_mul(0xA24B_AED4_963E_E407) | 1);
    for _ in 0..4 {
        random.below(2);
    }
    let width = if bursts && !random.one_in(12) {
        64 * random.of(&[1, 1, 2, 2, 3, 5, 7, 11])
    } else {
        width(&mut random)
    };
    let height = 8 + random.below(if width > 700 { 42 } else { 73 });
    // Half as much colour needs even sides, and most video has it.
    let even = width.is_multiple_of(2) && !random.one_in(4);
    let height = if even { height & !1 } else { height };
    let format = FrameFormat {
        width: u32::try_from(width).expect("32 bits"),
        height: u32::try_from(height).expect("32 bits"),
        bit_depth: BitDepth::new(8).expect("a bit depth"),
        colour: ColourDescription {
            matrix: Matrix::Bt709,
            range: Levels::Narrow,
            primaries: Primaries::Bt709,
            transfer: Transfer::SdrVideo,
        },
        field_order: FieldOrder::Progressive,
    };
    let rate = if bursts {
        random.of(&[
            8, 9, 10, 11, 12, 12, 13, 15, 15, 16, 18, 20, 20, 22, 23, 24, 25, 26, 26, 27, 30,
        ])
    } else {
        random.of(&[24, 25, 27, 28, 29, 30, 30, 30, 30, 30, 30, 31, 33, 38, 44])
    };
    let rate = std::env::var("ZZ_RATE").map_or(rate, |rate| rate.parse().expect("a rate"));
    let times = random.of(&["even", "even", "even", "even", "another rate", "uneven"]);
    let length = 80 + random.below(if bursts { 121 } else { 61 });
    // Large flashes end the groups. After a second and a half there are some to end.
    let calm = random.of(&[0, 45, 45, 45]);
    let small = if bursts { random.below(3) } else { 2 + random.below(6) };
    let mut parts: Vec<Part> = (0..small)
        .map(|_| Part::random(&mut random, (width, height), length, calm))
        .collect();
    if bursts {
        for _ in 0..1 + random.below(3) {
            parts.push(burst(&mut random, (width, height), length, rate));
        }
    }
    let ground = 40 + u8::try_from(random.below(80)).expect("8 bits");
    let time_base = TimeBase::new(1, rate * 12).expect("a rate");
    let (mut pts, mut pace) = (0, 12);
    let mut frames = Vec::with_capacity(length);
    for frame in 0..length {
        let colour = |row: usize, column: usize| {
            let part = parts.iter().rev();
            part.filter_map(|part| part.at(frame, row, column))
                .next()
                // Groups begin once the video has colour.
                .unwrap_or([ground, 128, if row < 2 { 140 } else { 128 }])
        };
        let plane = |component: usize, step: usize| {
            (0..height)
                .step_by(step)
                .flat_map(|row| (0..width).step_by(step).map(move |column| (row, column)))
                .map(|(row, column)| colour(row, column)[component])
                .collect()
        };
        let (subsampling, step) = if even {
            (ChromaSubsampling::Cs420, 2)
        } else {
            (ChromaSubsampling::Cs444, 1)
        };
        let pixels = Pixels::PlanarYCbCr8 {
            subsampling,
            y: plane(0, 1),
            cb: plane(1, step),
            cr: plane(2, step),
        };
        let timestamp = Timestamp { pts, time_base };
        frames.push(Frame::new(format, timestamp, pixels).expect("a frame of the format"));
        if times == "another rate" && random.one_in(30) {
            pace = random.of(&[10, 12, 15]);
        }
        pts += match times {
            "uneven" => 9 + i64::try_from(random.below(7)).expect("a small number"),
            _ => pace,
        };
    }
    let mut ranges = Vec::new();
    let mut from = 0;
    while from < length {
        let long = random.of(&[10, 100]);
        let to = length.min(from + 1 + random.below(long));
        ranges.push(from..to);
        from = to;
    }
    let name = format!("seed {seed}: {width} by {height}, {rate} fps, {times} times");
    Clip {
        frames,
        ranges,
        name,
    }
}

/// Two of the 56 selections of two to five rule sets. The seeds go through all of them in turn.
pub fn some_rule_sets(seed: u64) -> [Vec<RuleSet>; 2] {
    let selections: Vec<u32> = (0_u32..1 << RULE_SETS.len())
        .filter(|chosen| (2..=5).contains(&chosen.count_ones()))
        .collect();
    [2 * seed, 2 * seed + 1].map(|turn| {
        let turn = usize::try_from(turn).expect("a small seed") % selections.len();
        let chosen = RULE_SETS.iter().enumerate();
        chosen
            .filter(|(index, _)| selections[turn] >> index & 1 != 0)
            .map(|(_, rule_set)| *rule_set)
            .collect()
    })
}
