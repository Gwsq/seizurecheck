//! Experiment: musl's allocator, counting the allocations by call stack. Never merged.
#![allow(unsafe_code, missing_docs, clippy::all, clippy::pedantic)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

struct Counting;
#[global_allocator]
static ALLOCATOR: Counting = Counting;

const DEPTH: usize = 12;
const SLOTS: usize = 1 << 15;
const LARGE: usize = 131_052; // from here on musl maps each block on its own
const EVERY: u64 = 256; // of the small ones only one in so many is recorded
struct Slot { key: AtomicU64, count: AtomicU64, bytes: AtomicU64, stack: [AtomicU64; DEPTH] }
static TABLE: [Slot; SLOTS] = [const { Slot { key: AtomicU64::new(0), count: AtomicU64::new(0), bytes: AtomicU64::new(0), stack: [const { AtomicU64::new(0) }; DEPTH] } }; SLOTS];
static LOST: AtomicU64 = AtomicU64::new(0);
thread_local! { static SMALL: Cell<u64> = const { Cell::new(0) }; }

#[inline(never)]
fn note(size: usize, kind: u64) {
    if size < LARGE {
        let n = SMALL.try_with(|s| { s.set(s.get() + 1); s.get() }).unwrap_or(1);
        if n % EVERY != 0 { return; }
    }
    let mut fp: usize;
    unsafe { std::arch::asm!("mov {}, rbp", out(reg) fp, options(nomem, nostack, preserves_flags)) };
    let mut stack = [0_u64; DEPTH];
    let mut at = 0;
    let here = &stack as *const _ as usize;
    let mut last = here;
    while at < DEPTH && fp > last && fp - last < 1 << 18 && fp % 8 == 0 {
        unsafe {
            stack[at] = *((fp + 8) as *const u64);
            last = fp;
            fp = *(fp as *const usize);
        }
        at += 1;
    }
    let large = size >= LARGE;
    // The size class belongs to the key, so that a place with two buffers shows both.
    let class = if large { size as u64 } else { (size as u64).next_power_of_two() };
    let mut key = 0xcbf2_9ce4_8422_2325_u64 ^ kind ^ (class << 3) ^ (u64::from(large) << 2);
    for a in stack { key = (key ^ a).wrapping_mul(0x100_0000_01b3); key ^= key >> 29; }
    key |= 1;
    let mut slot = key as usize % SLOTS;
    for _ in 0..SLOTS {
        let s = &TABLE[slot];
        let was = s.key.load(Relaxed);
        let mine = was == key || (was == 0 && match s.key.compare_exchange(0, key, Relaxed, Relaxed) {
            Ok(_) => { for (to, from) in s.stack.iter().zip(stack) { to.store(from, Relaxed); } true }
            Err(now) => now == key,
        });
        if mine {
            let times = if large { 1 } else { EVERY };
            s.count.fetch_add(times, Relaxed);
            s.bytes.fetch_add(size as u64 * times, Relaxed);
            return;
        }
        slot = (slot + 1) % SLOTS;
    }
    LOST.fetch_add(1, Relaxed);
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { note(l.size(), 0); unsafe { System.alloc(l) } }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { note(l.size(), 1); unsafe { System.alloc_zeroed(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { note(n, 2); unsafe { System.realloc(p, l, n) } }
}

extern "C" fn write() {
    use std::io::Write;
    let Some(path) = std::env::var_os("SC_ALLOC_OUT") else { return };
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
    for l in maps.lines().filter(|l| l.contains("r-xp") && l.contains("seizurecheck")) { writeln!(out, "MAP {l}").unwrap(); }
    writeln!(out, "LOST {}", LOST.load(Relaxed)).unwrap();
    for s in &TABLE {
        let count = s.count.load(Relaxed);
        if count > 0 {
            write!(out, "A {count} {}", s.bytes.load(Relaxed)).unwrap();
            for a in &s.stack { write!(out, " {:x}", a.load(Relaxed)).unwrap(); }
            writeln!(out).unwrap();
        }
    }
}

pub fn configure() {
    unsafe extern "C" { fn atexit(f: extern "C" fn()) -> std::ffi::c_int; }
    unsafe { atexit(write); }
}
