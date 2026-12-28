//! Throwaway: switches from `SC_MEM` ("ahead=8,queue=24") and waiting times. Never merged.
#![allow(missing_docs, clippy::all, clippy::pedantic)]
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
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
pub static WAITED: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];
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
