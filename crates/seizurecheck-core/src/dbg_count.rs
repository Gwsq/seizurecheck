//! Throwaway counters for bounds. Never merged.
#![allow(missing_docs, clippy::all, clippy::pedantic)]
use std::cell::Cell;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
#[repr(align(128))]
pub struct Shard([AtomicU64; 512]);
static C: [Shard; 128] = [const { Shard([const { AtomicU64::new(0) }; 512]) }; 128];
static NEXT: AtomicUsize = AtomicUsize::new(0);
thread_local! { static ID: Cell<usize> = Cell::new(NEXT.fetch_add(1, Relaxed)); }
#[inline]
pub fn add(i: usize, n: u64) {
    if n != 0 {
        let id = ID.with(Cell::get);
        let c = &C[id & 127].0[i];
        if id < 128 { c.store(c.load(Relaxed) + n, Relaxed); } else { c.fetch_add(n, Relaxed); }
    }
}
/// Frame in which a block of the share detector last had a red pixel, by the address of its state.
pub static LAST_RED: [AtomicU64; 65536] = [const { AtomicU64::new(0) }; 65536];
/// The ratio of a step in the code domain, `(q / 4096)^(1 / 2.4)` rounded up.
pub fn code_ratio(q: u16) -> f64 {
    static T: OnceLock<Vec<f64>> = OnceLock::new();
    T.get_or_init(|| (0..65536).map(|q| ((f64::from(q) / 4096.0).powf(1.0 / 2.4) * 512.0).ceil() / 512.0).collect())[usize::from(q)]
}
pub fn dump() {
    for i in 0..512 {
        let v: u64 = C.iter().map(|s| s.0[i].load(Relaxed)).sum();
        if v != 0 { eprintln!("DBG {i} {v}"); }
    }
}

// Variants of the search along a line, drawn anew for each block of 64 lines, with their time.
thread_local! {
    pub static VARIANT: Cell<u8> = const { Cell::new(0) };
    pub static HIT: Cell<bool> = const { Cell::new(false) };
    pub static CALLS: Cell<u64> = const { Cell::new(0) };
    static LINES: Cell<u64> = const { Cell::new(0) };
    static DRAW: Cell<u64> = const { Cell::new(0x9E37_79B9_7F4A_7C15) };
}
/// Whether this line is one of the counted ones, which are not timed.
pub fn draw() -> bool {
    let n = LINES.get(); LINES.set(n + 1);
    if n & 63 == 0 {
        let mut x = DRAW.get(); x ^= x << 13; x ^= x >> 7; x ^= x << 17; DRAW.set(x);
        VARIANT.set(((x >> 20) % 5) as u8);
    }
    n & 63 == 37
}
pub struct Timed { start: std::time::Instant, compact: bool, counted: bool, edges: u64, calls: u64 }
impl Timed {
    pub fn new(compact: bool, counted: bool, edges: usize) -> Self {
        HIT.set(false);
        Self { compact, counted, edges: edges as u64, calls: CALLS.get(), start: std::time::Instant::now() }
    }
}
impl Drop for Timed {
    fn drop(&mut self) {
        let ns = self.start.elapsed().as_nanos() as u64;
        if self.counted { return; }
        if ns > 1_000_000 { add(399, 1); return; }
        let group = if self.compact { 2 } else { usize::from(HIT.get()) };
        let b = 400 + 20 * usize::from(VARIANT.get()) + 4 * group;
        add(b, 1); add(b + 1, ns); add(b + 2, self.edges); add(b + 3, CALLS.get() - self.calls);
    }
}
