//! Which frame of a run can hold the largest uncounted area.
//!
//! A report names one frame of an unbroken run of frames whose uncounted area is over a limit: the
//! one with the most pixels, and the earliest of several. The strong chains of a frame alone bound
//! its uncounted area from above and from below. Where the bound from above is no more than an
//! earlier frame of the run has, and the bound from below keeps the frame in the run, the exact
//! area changes nothing in the report.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use super::frame_map::Dropped;

/// The frames whose areas are kept, more than can wait for their search at once.
const KEPT: usize = 128;

/// The uncounted areas of the newest frames per pattern stage. The searches only guess from them:
/// the analysis checks each claim in frame order.
#[derive(Debug)]
pub(crate) struct UncountedAreas {
    /// Per stage and frame, the number of the frame and an area that it has at least, or 0 for a
    /// frame that is not over every limit.
    found: Vec<[AtomicU64; KEPT]>,
    /// Per stage, the newest frame applied and the largest area of its run, or 0 without a run.
    applied: Vec<AtomicU64>,
}

fn pack(number: u32, area: u64) -> u64 {
    u64::from(number) << 32 | area.min(u64::from(u32::MAX))
}

fn unpack(entry: u64) -> (u32, u64) {
    ((entry >> 32) as u32, entry & u64::from(u32::MAX))
}

impl UncountedAreas {
    pub(crate) fn new() -> Self {
        Self {
            found: (0..8)
                .map(|_| std::array::from_fn(|_| AtomicU64::new(0)))
                .collect(),
            applied: (0..8).map(|_| AtomicU64::new(0)).collect(),
        }
    }

    /// Notes that frame `number` has an uncounted area of `area` pixels or more.
    pub(crate) fn found(&self, stage: usize, number: u32, area: u64) {
        if let Some(found) = self.found.get(stage) {
            found[number as usize % KEPT].store(pack(number, area), Ordering::Relaxed);
        }
    }

    /// Notes the largest area of the run that frame `number` belongs to.
    pub(crate) fn applied(&self, stage: usize, number: u32, largest: u64) {
        if let Some(applied) = self.applied.get(stage) {
            applied.store(pack(number, largest), Ordering::Relaxed);
        }
    }

    /// The largest area that the frames before `number` in its run have, as far as is known.
    fn largest_before(&self, stage: usize, number: u32) -> u64 {
        let (Some(found), Some(applied)) = (self.found.get(stage), self.applied.get(stage)) else {
            return 0;
        };
        let (newest, of_run) = unpack(applied.load(Ordering::Relaxed));
        if newest == 0 {
            // Nothing is applied yet, or nobody will check a claim.
            return 0;
        }
        let mut largest = 0;
        for back in 1..KEPT {
            let Some(earlier) = u32::try_from(back).ok().and_then(|back| number.checked_sub(back))
            else {
                break;
            };
            if earlier <= newest {
                return largest.max(of_run);
            }
            let (of, area) = unpack(found[earlier as usize % KEPT].load(Ordering::Relaxed));
            if of == earlier {
                if area == 0 {
                    break;
                }
                largest = largest.max(area);
            }
        }
        largest
    }
}

/// The frame and the stage that a search looks at.
#[derive(Clone, Debug)]
pub(crate) struct RunPlace {
    pub(crate) areas: Arc<UncountedAreas>,
    pub(crate) stage: usize,
    pub(crate) number: u32,
    /// The fewest pixels that are over every limit for changing patterns.
    pub(crate) over_every: u64,
}

impl RunPlace {
    pub(crate) fn largest_before(&self) -> u64 {
        self.areas.largest_before(self.stage, self.number)
    }

    pub(crate) fn found(&self, at_least: u64) {
        let area = if at_least >= self.over_every { at_least } else { 0 };
        self.areas.found(self.stage, self.number, area);
    }
}

/// What the strong chains of a frame say when it can't hold the largest uncounted area of its run.
#[derive(Clone, Debug)]
pub(crate) struct NotLargest {
    /// The uncounted area is this large at least, and over every limit.
    pub(crate) at_least: u64,
    /// And this large at most.
    pub(crate) at_most: u64,
    /// Whether no pixel can count as a pattern.
    pub(crate) empty: bool,
    /// The rows and columns of the tiles that can hold a pattern that counts.
    pub(crate) rows: Vec<u64>,
    pub(crate) columns: Vec<u64>,
}

impl NotLargest {
    /// The area that stands for the exact one in a run whose largest area another frame has.
    pub(crate) fn dropped(&self) -> Dropped {
        Dropped {
            either: self.at_least,
            incoherent: self.at_least,
            two_directional: 0,
        }
    }
}
