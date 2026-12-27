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
