//! Clips whose first batch takes over from frames analysed one at a time.
//!
//! All six rule sets together are analysed in batches from the first colour on. The frames before it
//! are analysed one at a time, so the first batch starts from what they left behind. These clips
//! begin in grey, black or white, with a fade or with flashes, mostly with states above 160 cd/m², where
//! only some rule sets count a change. At the first colour a part of the picture or all of it often
//! rests, and later it changes again.

use std::ops::Range;

use seizurecheck_core::colour::{ColourDescription, Matrix, Primaries, Range as Levels, Transfer};
use seizurecheck_core::frame::{BitDepth, FieldOrder, FrameFormat, TimeBase, Timestamp};

use super::scenes::{Area, Clip, Colour, Picture, Random};

/// Lumas from 157 to 200 cd/m² by BT.1886. A change between two of them can have the darker state
/// below 160 cd/m² or not, and be 20 cd/m² large or not.
const BRIGHT: [u8; 9] = [213, 215, 216, 219, 221, 224, 228, 232, 235];

fn format((width, height): (usize, usize), bits: u8) -> FrameFormat {
    FrameFormat {
        width: u32::try_from(width).expect("32 bits"),
        height: u32::try_from(height).expect("32 bits"),
        bit_depth: BitDepth::new(bits).expect("a bit depth"),
        colour: ColourDescription {
            matrix: Matrix::Bt709,
            range: Levels::Narrow,
            primaries: Primaries::Bt709,
            transfer: Transfer::SdrVideo,
        },
        field_order: FieldOrder::Progressive,
    }
}

/// The clip of issue 1175. Bright changes in grey leave the two readings of the turning points apart,
/// with the limit of 160 cd/m² and without it. The picture rests in the frame after the first colour,
/// where the first batch starts.
pub fn bright_grey_that_rests() -> Clip {
    const LUMAS: [(u8, usize); 11] = [
        (16, 3),
        (235, 1),
        (221, 3),
        (216, 3),
        (232, 1),
        (215, 1),
        (213, 1),
        (235, 1),
        (16, 3),
        (221, 1),
        (232, 32),
    ];
    let format = format((128, 64), 8);
    let time_base = TimeBase::new(1, 25).expect("a rate");
    let lumas = LUMAS
        .iter()
        .flat_map(|&(luma, frames)| std::iter::repeat_n(luma, frames));
    let frames: Vec<_> = (0_i64..)
        .zip(lumas)
        .map(|(pts, luma)| {
            let mut blocks = vec![[luma, 128, 128]; 64 * 32];
            if pts >= 8 {
                blocks[0] = [100, 90, 180];
            }
            let picture = Picture {
                columns: 64,
                blocks,
            };
            picture.frame(format, Timestamp { pts, time_base })
        })
        .collect();
    let whole = 0..frames.len();
    Clip {
        frames,
        ranges: vec![whole],
        name: "bright changes in grey, then a colour in one corner".to_owned(),
    }
}

/// What the picture shows before its first colour.
#[derive(Clone, Copy, Debug)]
enum Start {
    Grey,
    Black,
    White,
    /// An even change between two greys, up or down.
    Fade,
    /// Another grey at almost every frame, from the first one on.
    Flash,
    /// Bright greys that each stay for some frames.
    BrightSteps,
    /// The first frame has the colour already.
    Colour,
}

/// The greys of the frames before the first colour.
fn before_the_colour(random: &mut Random, start: Start) -> Vec<u8> {
    let long = 2 + random.below(20);
    let any = |random: &mut Random| u8::try_from(16 + random.below(220)).expect("8 bits");
    let bright = |random: &mut Random| random.of(&BRIGHT);
    let steps = |random: &mut Random, longest: usize, luma: &dyn Fn(&mut Random) -> u8| {
        let mut lumas = Vec::new();
        while lumas.len() < long {
            let next = luma(random);
            lumas.extend(std::iter::repeat_n(next, 1 + random.below(longest)));
        }
        lumas
    };
    match start {
        Start::Grey => vec![any(random); long],
        Start::Black => vec![16; long],
        Start::White => vec![235; long],
        Start::Fade => {
            let ends = [any(random), bright(random)].map(usize::from);
            let [from, to] = if random.one_in(2) {
                ends
            } else {
                [ends[1], ends[0]]
            };
            let mixed = |at: usize| (from * (long - at) + to * at) / long;
            (0..=long)
                .map(|at| u8::try_from(mixed(at)).expect("between two samples"))
                .collect()
        }
        Start::Flash => steps(random, 2, &any),
        Start::BrightSteps => {
            // A dark frame before a bright one gives every reading the same first change.
            let mut lumas = vec![16; random.below(4)];
            lumas.extend(steps(random, 3, &bright));
            lumas
        }
        Start::Colour => Vec::new(),
    }
}

/// The parts in which the frames arrive. A batch starts after the first colour in frame `coloured`, or
/// where a part starts.
fn parts(random: &mut Random, frames: usize, coloured: usize) -> Vec<Range<usize>> {
    let mut starts = match random.below(4) {
        0 | 1 => Vec::new(),
        2 => vec![(coloured + random.below(4)).min(frames)],
        _ => (0..random.below(8)).map(|_| random.below(frames)).collect(),
    };
    starts.extend([0, frames]);
    starts.sort_unstable();
    starts.dedup();
    starts.windows(2).map(|ends| ends[0]..ends[1]).collect()
}

/// The clip of `seed`: one of the starts, a first colour, a rest in part of the picture or in all of
/// it, and then changes that are mostly bright.
pub fn clip(seed: u64) -> Clip {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..4 {
        random.below(2);
    }
    let size = random.of(&[
        (64, 48),
        (128, 64),
        (128, 72),
        (192, 32),
        (200, 48),
        (256, 96),
    ]);
    let bits = random.of(&[8, 8, 8, 8, 8, 8, 10]);
    let rate = random.of(&[24, 25, 25, 30, 50]);
    let start = random.of(&[
        Start::Grey,
        Start::Black,
        Start::White,
        Start::Fade,
        Start::Flash,
        Start::BrightSteps,
        Start::BrightSteps,
        Start::BrightSteps,
        Start::BrightSteps,
        Start::Colour,
    ]);
    let format = format(size, bits);
    let (columns, rows) = (size.0 / 2, size.1 / 2);
    let whole = Area {
        left: 0,
        top: 0,
        width: columns,
        height: rows,
        sparse: 1,
    };
    let greys = before_the_colour(&mut random, start);
    let coloured = greys.len();
    let mut picture = Picture {
        columns,
        blocks: vec![[greys.first().copied().unwrap_or(16), 128, 128]; columns * rows],
    };
    // The greys change in all of the picture or in a part, so that the parts differ later.
    let grey_area = if random.one_in(3) {
        Area::random(&mut random, columns, rows)
    } else {
        whole
    };
    let mut pictures: Vec<Vec<Colour>> = Vec::new();
    for luma in greys {
        picture.change(grey_area, |block| block[0] = luma);
        pictures.push(picture.blocks.clone());
    }
    let tint: Colour = random.of(&[[100, 90, 180], [81, 90, 240], [200, 128, 134], [50, 160, 110]]);
    let spot = if random.one_in(4) {
        Area::random(&mut random, columns, rows)
    } else {
        Area {
            left: random.below(columns),
            top: random.below(rows),
            width: 1,
            height: 1,
            sparse: 1,
        }
    };
    let last = coloured + 40 + random.below(40);
    // Nothing but the colour changes for some frames. Then one or two areas change, each at its times.
    let mut areas = Vec::new();
    for _ in 0..1 + random.below(2) {
        let area = match random.below(3) {
            0 => Area::random(&mut random, columns, rows),
            _ => whole,
        };
        areas.push((area, coloured + random.below(6), 1 + random.below(5)));
    }
    for frame in coloured..last {
        for (area, next, longest) in &mut areas {
            if frame == *next {
                let luma = match random.below(6) {
                    0 => 16,
                    1 => u8::try_from(16 + random.below(220)).expect("8 bits"),
                    _ => random.of(&BRIGHT),
                };
                picture.change(*area, |block| block[0] = luma);
                *next += 1 + random.below(*longest);
            }
        }
        picture.change(spot, |block| *block = tint);
        pictures.push(picture.blocks.clone());
    }
    let time_base = TimeBase::new(1, rate).expect("a rate");
    let frames: Vec<_> = (0_i64..)
        .zip(pictures)
        .map(|(pts, blocks)| {
            Picture { columns, blocks }.frame(format, Timestamp { pts, time_base })
        })
        .collect();
    let ranges = parts(&mut random, frames.len(), coloured);
    let name = format!(
        "seed {seed}: {} by {}, {bits} bit, {rate} fps, {start:?}, colour from frame {coloured}, {} frames",
        size.0,
        size.1,
        frames.len()
    );
    Clip {
        frames,
        ranges,
        name,
    }
}

/// Throwaway: the pictures of a clip.
#[derive(Clone)]
pub struct Raw {
    pub size: (usize, usize),
    pub rate: u32,
    pub pictures: Vec<Vec<Colour>>,
}

impl Raw {
    pub fn frames(&self) -> Vec<seizurecheck_core::frame::Frame> {
        let time_base = TimeBase::new(1, self.rate).expect("a rate");
        (0_i64..)
            .zip(&self.pictures)
            .map(|(pts, blocks)| Picture { columns: self.size.0 / 2, blocks: blocks.clone() }.frame(format(self.size, 8), Timestamp { pts, time_base }))
            .collect()
    }

    /// Stripes of bright greys that change their levels.
    pub fn stripes(random: &mut Random) -> Self {
        let size = random.of(&[(128, 64), (128, 64), (192, 48)]);
        let (columns, rows) = (size.0 / 2, size.1 / 2);
        let levels: [u8; 15] = [190, 200, 208, 212, 213, 215, 216, 219, 221, 224, 228, 232, 235, 180, 160];
        let period = random.of(&[2, 2, 3, 4]);
        let across = random.one_in(4);
        let count = 20 + random.below(40);
        let parts = 1 + random.below(3);
        let mut now: Vec<[u8; 2]> = (0..parts).map(|_| [random.of(&levels), random.of(&levels)]).collect();
        let longest = 1 + random.below(20);
        let mut next: Vec<usize> = (0..parts).map(|_| random.below(longest)).collect();
        let split = 1 + random.below(columns);
        let mut pictures = Vec::new();
        for at in 0..count {
            for part in 0..parts {
                if at == next[part] {
                    match random.below(4) {
                        0 => now[part].swap(0, 1),
                        1 => now[part][0] = random.of(&levels),
                        2 => now[part][1] = random.of(&levels),
                        _ => now[part] = [random.of(&levels), random.of(&levels)],
                    }
                    next[part] += 1 + random.below(longest);
                }
            }
            pictures.push((0..columns * rows).map(|index| {
                let (column, row) = (index % columns, index / columns);
                let along = if across { row } else { column };
                let part = if column < split { 0 } else { parts - 1 - usize::from(parts == 3 && row > rows / 2) };
                [now[part][usize::from(along % period >= period / 2)], 128, 128]
            }).collect());
        }
        Self { size, rate: random.of(&[24, 25, 30]), pictures }
    }
}

pub fn raw(seed: u64) -> Raw {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..4 {
        random.below(2);
    }
    let size = random.of(&[
        (64, 48),
        (128, 64),
        (128, 72),
        (192, 32),
        (200, 48),
        (256, 96),
    ]);
    let bits = random.of(&[8, 8, 8, 8, 8, 8, 10]);
    let rate = random.of(&[24, 25, 25, 30, 50]);
    let start = random.of(&[
        Start::Grey,
        Start::Black,
        Start::White,
        Start::Fade,
        Start::Flash,
        Start::BrightSteps,
        Start::BrightSteps,
        Start::BrightSteps,
        Start::BrightSteps,
        Start::Colour,
    ]);
    let format = format(size, bits);
    let (columns, rows) = (size.0 / 2, size.1 / 2);
    let whole = Area {
        left: 0,
        top: 0,
        width: columns,
        height: rows,
        sparse: 1,
    };
    let greys = before_the_colour(&mut random, start);
    let coloured = greys.len();
    let mut picture = Picture {
        columns,
        blocks: vec![[greys.first().copied().unwrap_or(16), 128, 128]; columns * rows],
    };
    // The greys change in all of the picture or in a part, so that the parts differ later.
    let grey_area = if random.one_in(3) {
        Area::random(&mut random, columns, rows)
    } else {
        whole
    };
    let mut pictures: Vec<Vec<Colour>> = Vec::new();
    for luma in greys {
        picture.change(grey_area, |block| block[0] = luma);
        pictures.push(picture.blocks.clone());
    }
    let tint: Colour = random.of(&[[100, 90, 180], [81, 90, 240], [200, 128, 134], [50, 160, 110]]);
    let spot = if random.one_in(4) {
        Area::random(&mut random, columns, rows)
    } else {
        Area {
            left: random.below(columns),
            top: random.below(rows),
            width: 1,
            height: 1,
            sparse: 1,
        }
    };
    let last = coloured + 40 + random.below(40);
    // Nothing but the colour changes for some frames. Then one or two areas change, each at its times.
    let mut areas = Vec::new();
    for _ in 0..1 + random.below(2) {
        let area = match random.below(3) {
            0 => Area::random(&mut random, columns, rows),
            _ => whole,
        };
        areas.push((area, coloured + random.below(6), 1 + random.below(5)));
    }
    for frame in coloured..last {
        for (area, next, longest) in &mut areas {
            if frame == *next {
                let luma = match random.below(6) {
                    0 => 16,
                    1 => u8::try_from(16 + random.below(220)).expect("8 bits"),
                    _ => random.of(&BRIGHT),
                };
                picture.change(*area, |block| block[0] = luma);
                *next += 1 + random.below(*longest);
            }
        }
        picture.change(spot, |block| *block = tint);
        pictures.push(picture.blocks.clone());
    }
    Raw { size, rate, pictures }
}
