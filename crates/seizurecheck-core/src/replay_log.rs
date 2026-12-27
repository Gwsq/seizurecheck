//! Throwaway: what the threads of the parallel replay do, written to the file named in
//! `SEIZURECHECK_REPLAY_LOG` when the replay ends. Without the variable nothing is recorded.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::restriction,
    clippy::nursery,
    missing_docs,
    dead_code
)]

use std::cell::Cell;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Parts of a phase: 0 its serial steps, 1 to 8 a detector (phase 2) or a step (phase 1), 9 the areas.
const PARTS: usize = 16;
const METERS: usize = 1 << 14;

static ON: AtomicBool = AtomicBool::new(false);
static LOG: OnceLock<Log> = OnceLock::new();

struct Log {
    start: Instant,
    path: std::ffi::OsString,
    /// For each run of a phase and each part: nanoseconds at work, nanoseconds waiting for others.
    meters: Vec<[AtomicU64; PARTS * 2]>,
    next: AtomicU32,
    events: Mutex<Vec<(u8, [u64; 10])>>,
    text: Mutex<String>,
}

/// What a thread does now: `ctx` is meter << 5 | part << 1 | waiting, 0 for nothing of the replay.
#[derive(Clone, Copy)]
struct State {
    last: u64,
    ctx: u32,
    job: u32,
    foreign: u64,
    worker: u32,
}

/// The worker thread between two frames.
#[derive(Clone, Copy)]
struct Gap {
    since: u64,
    first: bool,
    first_ns: u64,
    ns: u64,
    longest: u64,
    frames: u64,
    flushed: bool,
}

thread_local! {
    static STATE: Cell<State> = const { Cell::new(State { last: 0, ctx: 0, job: 0, foreign: 0, worker: 99 }) };
    static GAP: Cell<Gap> = const { Cell::new(Gap { since: 0, first: true, first_ns: 0, ns: 0, longest: 0, frames: 0, flushed: false }) };
}

fn log() -> Option<&'static Log> {
    if ON.load(Relaxed) { LOG.get() } else { None }
}

impl Log {
    fn now(&self) -> u64 {
        self.start.elapsed().as_nanos() as u64
    }
    fn event(&self, kind: u8, values: &[u64]) {
        let mut all = [0; 10];
        all[..values.len()].copy_from_slice(values);
        self.events
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((kind, all));
    }
    fn charge(&self, s: &mut State, now: u64) {
        let ns = now.saturating_sub(s.last);
        if s.ctx != 0 {
            self.meters[(s.ctx >> 5) as usize][(s.ctx & 31) as usize].fetch_add(ns, Relaxed);
            if s.job != 0 && s.ctx >> 1 != s.job {
                s.foreign += ns;
            }
        }
        s.last = now;
    }
    fn switch(&self, ctx: u32) -> u32 {
        STATE.with(|state| {
            let mut s = state.get();
            self.charge(&mut s, self.now());
            let old = s.ctx;
            s.ctx = ctx;
            state.set(s);
            old
        })
    }
}

/// Processor time of the whole program in hundredths of a second.
fn ticks() -> u64 {
    std::fs::read_to_string("/proc/self/stat")
        .ok()
        .and_then(|s| {
            let rest = s.rsplit_once(')')?.1.to_owned();
            let f: Vec<&str> = rest.split_whitespace().collect();
            Some(f.get(11)?.parse::<u64>().ok()? + f.get(12)?.parse::<u64>().ok()?)
        })
        .unwrap_or(0)
}

pub(crate) fn start(workers: usize, threads: usize) {
    let Some(path) = std::env::var_os("SEIZURECHECK_REPLAY_LOG") else {
        return;
    };
    let log = LOG.get_or_init(|| Log {
        start: Instant::now(),
        path,
        meters: (0..METERS)
            .map(|_| std::array::from_fn(|_| AtomicU64::new(0)))
            .collect(),
        next: AtomicU32::new(1),
        events: Mutex::new(Vec::with_capacity(1 << 16)),
        text: Mutex::new(String::new()),
    });
    log.event(b'R', &[0, log.now(), ticks(), workers as u64, threads as u64]);
    ON.store(true, Relaxed);
}

pub(crate) fn finish() {
    let Some(log) = log() else { return };
    ON.store(false, Relaxed);
    log.event(b'R', &[1, log.now(), ticks()]);
    let mut out = log
        .text
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone();
    for (kind, v) in log
        .events
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
    {
        let _ = write!(out, "{}", char::from(*kind));
        for x in v {
            let _ = write!(out, "\t{x}");
        }
        out.push('\n');
    }
    let used = (log.next.load(Relaxed) as usize).min(METERS);
    for (i, m) in log.meters.iter().enumerate().take(used).skip(1) {
        let _ = write!(out, "M\t{i}");
        for x in m {
            let _ = write!(out, "\t{}", x.load(Relaxed));
        }
        out.push('\n');
    }
    if let Err(error) = std::fs::write(&log.path, out) {
        eprintln!("the replay log was not written: {error}");
    }
}

pub(crate) fn text(line: impl FnOnce() -> String) {
    if let Some(log) = log() {
        let mut text = log
            .text
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        text.push_str(&line());
        text.push('\n');
    }
}

pub(crate) fn set_worker(worker: u32) {
    if log().is_some() {
        STATE.with(|state| {
            let mut s = state.get();
            s.worker = worker;
            state.set(s);
        });
    }
}

pub(crate) fn worker() -> u32 {
    STATE.with(|state| state.get().worker)
}

/// An event of the worker thread: its number, the time, then `values`.
pub(crate) fn mark(kind: u8, values: &[u64]) {
    if let Some(log) = log() {
        let mut all = vec![u64::from(worker()), log.now()];
        all.extend_from_slice(values);
        log.event(kind, &all);
    }
}

// The threads of a pool.

/// The calling thread hands work to others and waits: returns what they work for.
pub(crate) fn fork() -> u32 {
    let Some(log) = log() else { return 0 };
    let ctx = STATE.with(|state| state.get().ctx) & !1;
    if ctx != 0 {
        log.switch(ctx | 1);
    }
    ctx
}

pub(crate) fn unfork(ctx: u32) {
    if ctx != 0
        && let Some(log) = log()
    {
        log.switch(ctx);
    }
}

#[inline]
pub(crate) fn leaf<R>(ctx: u32, work: impl FnOnce() -> R) -> R {
    if ctx == 0 {
        return work();
    }
    let Some(log) = log() else { return work() };
    let old = log.switch(ctx);
    let result = work();
    log.switch(old);
    result
}

// The phases of a batch.

#[derive(Clone, Copy)]
pub(crate) struct Begun {
    old: u32,
    meter: u32,
    at: u64,
}

pub(crate) fn phase_begin() -> Begun {
    let Some(log) = log() else {
        return Begun { old: 0, meter: 0, at: 0 };
    };
    let meter = log.next.fetch_add(1, Relaxed).min(METERS as u32 - 1);
    Begun { old: log.switch(meter << 5), meter, at: log.now() }
}

pub(crate) fn phase_end(begun: Begun, phase: u64, frames: usize) {
    if let Some(log) = log()
        && begun.meter != 0
    {
        log.switch(begun.old);
        let inside = rayon::current_thread_index().is_some();
        log.event(
            b'P',
            &[u64::from(worker()), phase, u64::from(begun.meter), begun.at, log.now(), frames as u64, u64::from(inside)],
        );
    }
}

/// The run of a phase the calling thread works for, 0 for none.
pub(crate) fn meter() -> u32 {
    if log().is_some() { STATE.with(|state| state.get().ctx) >> 5 } else { 0 }
}

pub(crate) fn part_begin(meter: u32, part: u32) -> Begun {
    match log() {
        Some(log) if meter != 0 => Begun { old: log.switch(meter << 5 | part << 1), meter, at: log.now() },
        _ => Begun { old: 0, meter: 0, at: 0 },
    }
}

/// Ends a part. `frame` 0 leaves no event.
pub(crate) fn part_end(begun: Begun, part: u64, frame: u32) {
    if let Some(log) = log()
        && begun.meter != 0
    {
        log.switch(begun.old);
        if frame != 0 {
            log.event(b'Q', &[u64::from(begun.meter), u64::from(frame), part, begun.at, log.now()]);
        }
    }
}

/// One detector's work on one frame, with the time its thread spent on other work meanwhile.
pub(crate) fn job<R>(meter: u32, stage: usize, stages: usize, frame: u32, work: impl FnOnce() -> R) -> R {
    let Some(log) = log() else { return work() };
    if meter == 0 {
        return work();
    }
    let ctx = meter << 5 | (stage as u32 + 1).min(8) << 1;
    let (before, at) = STATE.with(|state| {
        let before = state.get();
        let mut s = before;
        let at = log.now();
        log.charge(&mut s, at);
        let before = s;
        s.ctx = ctx;
        s.job = ctx >> 1;
        s.foreign = 0;
        state.set(s);
        (before, at)
    });
    let result = work();
    let (end, foreign) = STATE.with(|state| {
        let mut s = state.get();
        let end = log.now();
        log.charge(&mut s, end);
        let foreign = s.foreign;
        s.ctx = before.ctx;
        s.job = before.job;
        s.foreign = before.foreign + if before.job == 0 { 0 } else { end - at };
        state.set(s);
        (end, foreign)
    });
    log.event(b'J', &[u64::from(meter), u64::from(frame), stage as u64, stages as u64, at, end, foreign]);
    result
}

pub(crate) fn now() -> u64 {
    log().map_or(0, Log::now)
}

pub(crate) fn event(kind: u8, values: &[u64]) {
    if let Some(log) = log() {
        log.event(kind, values);
    }
}

// The worker thread and its frames.

pub(crate) fn read_begin() {
    if let Some(log) = log() {
        GAP.with(|gap| {
            gap.set(Gap { since: log.now(), first: true, first_ns: 0, ns: 0, longest: 0, frames: 0, flushed: false });
        });
    }
}

pub(crate) fn frame_in() {
    if let Some(log) = log() {
        GAP.with(|gap| {
            let mut g = gap.get();
            let ns = log.now().saturating_sub(g.since);
            if g.first {
                g.first_ns = ns;
            } else {
                g.ns += ns;
                g.longest = g.longest.max(ns);
            }
            g.first = false;
            g.frames += 1;
            gap.set(g);
        });
    }
}

pub(crate) fn frame_out() {
    if let Some(log) = log() {
        GAP.with(|gap| {
            let mut g = gap.get();
            g.since = log.now();
            if g.flushed {
                g.flushed = false;
                log.event(b'E', &[u64::from(worker()), g.since]);
            }
            gap.set(g);
        });
    }
}

/// A batch starts: `F`, or frames before a late start: `L`. Says how long the worker waited for frames.
pub(crate) fn flush(kind: u8, active: usize, pool: usize, new: usize, before: usize) {
    if let Some(log) = log() {
        GAP.with(|gap| {
            let mut g = gap.get();
            log.event(
                kind,
                &[u64::from(worker()), log.now(), active as u64, pool as u64, new as u64, before as u64, g.ns, g.first_ns, g.frames, ticks()],
            );
            g.ns = 0;
            g.first_ns = 0;
            g.frames = 0;
            g.longest = 0;
            g.flushed = true;
            gap.set(g);
        });
    }
}
