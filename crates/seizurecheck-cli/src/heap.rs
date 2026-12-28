//! Throwaway: which code holds which bytes. Never merged.
#![allow(unsafe_code, clippy::all, clippy::pedantic, missing_docs)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed};
use std::sync::Mutex;

pub struct Counted;
static BIG: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(16 * 1024);
const DEPTH: usize = 40;
static ON: AtomicBool = AtomicBool::new(false);
static SMALL: AtomicIsize = AtomicIsize::new(0);
thread_local!(static INSIDE: Cell<bool> = const { Cell::new(false) });

#[derive(Default)]
struct Site { ips: Vec<usize>, bytes: usize, count: usize }
#[derive(Default)]
struct State {
    blocks: HashMap<usize, (usize, u32)>,
    ids: HashMap<u64, u32>,
    sites: Vec<Site>,
    total: usize,
    peak: usize,
    at_peak: Vec<(usize, usize)>,
}
static STATE: Mutex<Option<State>> = Mutex::new(None);

unsafe extern "C" {
    fn _Unwind_Backtrace(f: extern "C" fn(*mut u8, *mut u8) -> i32, data: *mut u8) -> i32;
    fn _Unwind_GetIP(ctx: *mut u8) -> usize;
}
struct Walk { ips: [usize; DEPTH], n: usize }
extern "C" fn step(ctx: *mut u8, data: *mut u8) -> i32 {
    let walk = unsafe { &mut *data.cast::<Walk>() };
    if walk.n == DEPTH { return 5; }
    walk.ips[walk.n] = unsafe { _Unwind_GetIP(ctx) };
    walk.n += 1;
    0
}
fn guarded(f: impl FnOnce()) {
    let entered = INSIDE.try_with(|i| !i.replace(true)).unwrap_or(false);
    if entered { f(); let _ = INSIDE.try_with(|i| i.set(false)); }
}
fn added(p: *mut u8, size: usize) {
    guarded(|| {
        let mut w = Walk { ips: [0; DEPTH], n: 0 };
        unsafe { _Unwind_Backtrace(step, (&raw mut w).cast()); }
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for ip in &w.ips[..w.n] { h = (h ^ *ip as u64).wrapping_mul(0x0100_0000_01b3).rotate_left(17); }
        let mut g = STATE.lock().unwrap();
        let s = g.get_or_insert_with(State::default);
        let id = *s.ids.entry(h).or_insert_with(|| {
            s.sites.push(Site { ips: w.ips[..w.n].to_vec(), ..Site::default() });
            s.sites.len() as u32 - 1
        });
        s.sites[id as usize].bytes += size;
        s.sites[id as usize].count += 1;
        s.blocks.insert(p as usize, (size, id));
        s.total += size;
        if s.total > s.peak + (4 << 20) {
            s.peak = s.total;
            s.at_peak.clear();
            s.at_peak.extend(s.sites.iter().map(|x| (x.bytes, x.count)));
        }
    });
}
fn removed(p: *mut u8) {
    guarded(|| {
        let mut g = STATE.lock().unwrap();
        if let Some(s) = g.as_mut() && let Some((size, id)) = s.blocks.remove(&(p as usize)) {
            s.sites[id as usize].bytes -= size;
            s.sites[id as usize].count -= 1;
            s.total -= size;
        }
    });
}
fn gained(p: *mut u8, size: usize) {
    if !ON.load(Relaxed) || p.is_null() { return; }
    if size < BIG.load(Relaxed) { SMALL.fetch_add(size as isize, Relaxed); } else { added(p, size); }
}
fn lost(p: *mut u8, size: usize) {
    if !ON.load(Relaxed) { return; }
    if size < BIG.load(Relaxed) { SMALL.fetch_sub(size as isize, Relaxed); } else { removed(p); }
}
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { let p = unsafe { System.alloc(l) }; gained(p, l.size()); p }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { let p = unsafe { System.alloc_zeroed(l) }; gained(p, l.size()); p }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { lost(p, l.size()); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        lost(p, l.size());
        let q = unsafe { System.realloc(p, l, n) };
        gained(q, n);
        q
    }
}

/// Writes every second `S second total small rss` and every `SC_HEAP_EVERY` seconds the sites at the highest total since.
pub fn start() {
    let heap = std::env::var("SC_HEAP");
    let Ok(path) = heap.clone().or_else(|_| std::env::var("SC_STATS")) else { return };
    let every: u64 = std::env::var("SC_HEAP_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
    if let Some(big) = std::env::var("SC_HEAP_BIG").ok().and_then(|v| v.parse().ok()) { BIG.store(big, Relaxed); }
    ON.store(heap.is_ok(), Relaxed);
    std::thread::spawn(move || {
        INSIDE.with(|i| i.set(true));
        use std::io::Write as _;
        let mut file = std::fs::File::create(path).unwrap();
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
        writeln!(file, "BASE {}", maps.split('-').next().unwrap()).unwrap();
        let mut sums: Vec<usize> = Vec::new();
        let mut known = 0;
        let start = std::time::Instant::now();
        for n in 1_u64.. {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let mut text = String::new();
            let rss = std::fs::read_to_string("/proc/self/statm").unwrap();
            let rss: usize = rss.split(' ').nth(1).unwrap().parse().unwrap();
            let mut g = STATE.lock().unwrap();
            let s = g.get_or_insert_with(State::default);
            sums.resize(s.sites.len(), 0);
            for (sum, x) in sums.iter_mut().zip(&s.sites) { *sum += x.bytes; }
            use seizurecheck_core::trial::{COMPACT, DENSE, FILLED, PICTURES, WAITED};
            let w: Vec<String> = FILLED.iter().map(|x| x.load(Relaxed).to_string()).chain(WAITED.iter().map(|x| (x.load(Relaxed) / 1000).to_string())).collect();
            writeln!(text, "S {} {} {} {} {} {} {} {}", start.elapsed().as_secs(), s.total >> 20, SMALL.load(Relaxed) >> 20, rss >> 8, w.join(" "), PICTURES.load(Relaxed), COMPACT.load(Relaxed), DENSE.load(Relaxed)).unwrap();
            if n % every == 0 {
                for (i, x) in s.sites.iter().enumerate().skip(known) {
                    write!(text, "I {i}").unwrap();
                    for ip in &x.ips { write!(text, " {ip:x}").unwrap(); }
                    text.push('\n');
                }
                known = s.sites.len();
                writeln!(text, "P {} {}", start.elapsed().as_secs(), s.peak).unwrap();
                for i in 0..s.sites.len() {
                    let (b, c) = s.at_peak.get(i).copied().unwrap_or((0, 0));
                    let mean = sums[i] / every as usize;
                    if b > 0 || mean > 0 { writeln!(text, "A {i} {b} {c} {mean}").unwrap(); }
                }
                sums.fill(0);
                s.peak = s.total;
                s.at_peak = s.sites.iter().map(|x| (x.bytes, x.count)).collect();
            }
            drop(g);
            file.write_all(text.as_bytes()).unwrap();
        }
    });
}
