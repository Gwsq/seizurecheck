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
thread_local! { pub static SITE: Cell<usize> = const { Cell::new(7) }; pub static BPOS: Cell<(usize, usize)> = const { Cell::new((15, 15)) }; }
pub fn site(s: usize) { SITE.with(|c| c.set(s)); }
pub fn bpos(p: usize, c: usize) { BPOS.with(|b| b.set((p, c))); }
static WORDS: [[AtomicU64; 1024]; 16] = [const { [const { AtomicU64::new(0) }; 1024] }; 16];
pub static FRAME_PX: AtomicU64 = AtomicU64::new(0);
static WAIT: std::sync::Mutex<[Vec<(u32, u64)>; 16]> = std::sync::Mutex::new([const { Vec::new() }; 16]);
#[inline]
pub fn word(now: u32, tr: u64, same: bool, still: bool, exp: u64, ns: u64, cnt: &[u64; 6]) {
    if tr == 0 { return; }
    let s = SITE.with(Cell::get);
    let b = 300 + 16 * s;
    let px = u64::from(tr.count_ones());
    add(b, 1); add(b + 1, px); add(b + 2, u64::from(px <= 3)); add(b + 3, u64::from(same)); add(b + 4, u64::from(still && !same));
    add(b + 5, u64::from((cnt[2] | cnt[3] | cnt[4] | cnt[5]) == 0)); add(b + 6, u64::from(exp != 0)); add(b + 7, u64::from(ns != 0));
    add(b + 8, u64::from((cnt[1] | cnt[2] | cnt[3] | cnt[4] | cnt[5]) == 0));
    let (p, c) = BPOS.with(Cell::get);
    let of = if s == 3 || s == 6 { c } else { p };
    add(448 + of, 1);
    if of < 15 { WORDS[of][now as usize & 1023].fetch_add(1, Relaxed); }
}
/// The totals of a counter at a frame: `hist` has the pixels with 1 run or more, 2 or more, ...
pub fn frame(of: usize, now: u32, window: u32, hist: &[u64; 12]) {
    let words = WORDS[of][now as usize & 1023].swap(0, Relaxed);
    let px = FRAME_PX.load(Relaxed);
    let reached = hist.iter().take(7).take_while(|&&h| h * 4 > px).count();
    add(480 + reached, words); add(488 + reached, 1);
    add(497, words);
    let mut wait = WAIT.lock().unwrap();
    let wait = &mut wait[of];
    if reached == 0 { wait.push((now, words)); } else { wait.clear(); }
    wait.retain(|&(at, words)| { let over = at + window <= now; if over { add(496, words); } !over });
}
