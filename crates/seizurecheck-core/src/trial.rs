//! Throwaway: switches from `SC_MEM` ("ahead=8,queue=24") and waiting times. Never merged.
#![allow(warnings, missing_docs, clippy::all, clippy::pedantic)]
use std::sync::OnceLock;
use std::sync::atomic::{AtomicIsize, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

pub fn knob(name: &str, default: usize) -> usize {
    static ALL: OnceLock<Vec<(String, usize)>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        let text = std::env::var("SC_MEM").unwrap_or_default();
        text.split(',').filter_map(|p| p.split_once('=')).map(|(n, v)| (n.to_owned(), v.parse().expect("a number"))).collect()
    });
    all.iter().find(|(n, _)| n == name).map_or(default, |p| p.1)
}

/// Microseconds: decoder waits for room, decoder's receiver waits for a picture, feeder waits for room in the
/// analysis queue, analysis waits for pictures, analysis waits for the stripe search.
pub static WAITED: [AtomicU64; 6] = [const { AtomicU64::new(0) }; 6];
/// Pictures in: the decoder's queue, the analysis queue, the stripe search, the replay window.
pub static FILLED: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];

pub fn waited<T>(place: usize, f: impl FnOnce() -> T) -> T {
    let from = Instant::now();
    let out = f();
    WAITED[place].fetch_add(from.elapsed().as_micros() as u64, Relaxed);
    out
}
pub fn put(place: usize) { FILLED[place].fetch_add(1, Relaxed); }
pub fn took(place: usize) { FILLED[place].fetch_sub(1, Relaxed); }
pub fn set(place: usize, n: usize) { FILLED[place].store(n, Relaxed); }

/// Pictures alive (decoded and not given back), working planes of the stripe search alive, and how often a
/// tier's strengths went back to one word a pixel.
pub static PICTURES: AtomicIsize = AtomicIsize::new(0);
pub static COMPACT: AtomicIsize = AtomicIsize::new(0);
pub static DENSE: AtomicUsize = AtomicUsize::new(0);

/// The decoder waits while more than `pictures` pictures are alive, unless fewer than `ready` wait for the
/// analysis. Off with `pictures=0`.
pub fn gate(ended: impl Fn() -> bool) {
    static KNOBS: OnceLock<(isize, isize)> = OnceLock::new();
    let &(most, ready) = KNOBS.get_or_init(|| (knob("pictures", 0) as isize, knob("ready", 24) as isize));
    if most == 0 { return; }
    let full = || {
        let waiting = FILLED[0].load(Relaxed) as isize + FILLED[1].load(Relaxed) as isize;
        waiting >= ready && PICTURES.load(Relaxed) >= most
    };
    if !full() { return; }
    waited(5, || while full() && !ended() { std::thread::sleep(std::time::Duration::from_micros(500)); });
}
