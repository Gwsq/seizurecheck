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

// The refinements of the stripe search.
thread_local! {
    pub static CTX: Cell<usize> = const { Cell::new(4) };
    pub static CALLS: Cell<u64> = const { Cell::new(0) };
    pub static HIT: Cell<bool> = const { Cell::new(false) };
    pub static TICK: Cell<u64> = const { Cell::new(0) };
    static SEEN: std::cell::RefCell<[u64; 256]> = const { std::cell::RefCell::new([0; 256]) };
    static TAGS: std::cell::RefCell<Vec<usize>> = std::cell::RefCell::new(vec![0; 512 + 4096 + 32768]);
}
/// One line that a caller probes. Counts when it ends.
pub struct Line { before: usize, calls: u64, m: usize, hit: bool }
impl Line {
    pub fn new(ctx: usize, m: usize) -> Self {
        SEEN.with_borrow_mut(|s| s.fill(0));
        Self { before: CTX.replace(ctx), calls: CALLS.get(), m, hit: HIT.replace(false) }
    }
}
impl Drop for Line {
    fn drop(&mut self) {
        let c = CTX.replace(self.before); let n = CALLS.get() - self.calls; let hit = HIT.replace(self.hit);
        let b = 100 + 10 * c;
        add(b, 1); add(b + 1, u64::from(hit)); add(b + 2, n); add(b + 3, if hit { 0 } else { n }); add(b + 4, self.m as u64);
        add(b + 5, u64::from(n == 0));
        let g = match n { 0 => 0, 1..=2 => 1, 3..=8 => 2, 9..=32 => 3, 33..=128 => 4, _ => 5 };
        add(160 + g, 1); add(170 + g, n);
    }
}
pub fn tick(every: u64) -> bool { let t = TICK.get(); TICK.set(t + 1); t % every == 0 }
/// One refinement of edge `k`, whose first read is at `address` if it reads at all.
pub fn call(k: usize, stride: usize, address: Option<usize>, done: bool, start_and_end: (usize, usize)) {
    CALLS.set(CALLS.get() + 1);
    add(230, 1);
    let dir = if stride == 1 { 0 } else if stride % 2 == 0 { 1 } else if stride % 4 == 1 { 3 } else { 2 };
    add(231 + dir, 1);
    add(236, u64::from(done));
    add(237, u64::from(done && start_and_end.0 == start_and_end.1));
    SEEN.with_borrow_mut(|s| { let (w, b) = ((k >> 6) & 255, 1_u64 << (k & 63)); add(235, u64::from(s[w] & b != 0)); s[w] |= b; });
    let Some(a) = address else { add(238, 1); return };
    let line = a >> 6;
    TAGS.with_borrow_mut(|t| for (i, (at, n)) in [(0, 512), (512, 4096), (4608, 32768)].into_iter().enumerate() {
        let s = &mut t[at + line % n];
        add(240 + 5 * i + dir, u64::from(*s == line)); add(244 + 5 * i, u64::from(*s == line)); *s = line;
    });
}
