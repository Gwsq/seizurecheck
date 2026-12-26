mod heap {
    //! Counts what the program holds, by size of the block, beside what the system counts as resident.
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering::Relaxed};
    pub struct Counting;
    pub static LIVE: AtomicI64 = AtomicI64::new(0);
    pub static PHASE: AtomicUsize = AtomicUsize::new(0);
    static STOP: AtomicBool = AtomicBool::new(false);
    // Blocks from 32 KiB on by their exact size, in a small open table.
    const SLOTS: usize = 4096;
    static SIZE: [AtomicUsize; SLOTS] = [const { AtomicUsize::new(0) }; SLOTS];
    static COUNT: [AtomicI64; SLOTS] = [const { AtomicI64::new(0) }; SLOTS];
    static SMALL: AtomicI64 = AtomicI64::new(0);
    fn note(size: usize, by: i64) {
        LIVE.fetch_add(by * size as i64, Relaxed);
        if size < 32768 { SMALL.fetch_add(by * size as i64, Relaxed); return; }
        let mut at = size.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 52;
        for _ in 0..SLOTS {
            let was = SIZE[at].load(Relaxed);
            if was == size || (was == 0 && SIZE[at].compare_exchange(0, size, Relaxed, Relaxed).map_or_else(|now| now == size, |_| true)) {
                COUNT[at].fetch_add(by, Relaxed); return;
            }
            at = (at + 1) % SLOTS;
        }
    }
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 { note(l.size(), 1); unsafe { System.alloc(l) } }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { note(l.size(), 1); unsafe { System.alloc_zeroed(l) } }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) { note(l.size(), -1); unsafe { System.dealloc(p, l) } }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { note(l.size(), -1); note(n, 1); unsafe { System.realloc(p, l, n) } }
    }
    fn resident() -> i64 {
        let s = std::fs::read_to_string("/proc/self/statm").unwrap();
        s.split(' ').nth(1).unwrap().parse::<i64>().unwrap() * 4096
    }
    fn table() -> Vec<(usize, i64)> {
        let mut t: Vec<_> = (0..SLOTS).map(|i| (SIZE[i].load(Relaxed), COUNT[i].load(Relaxed))).filter(|e| e.1 != 0).collect();
        t.sort_by_key(|e| -(e.0 as i64 * e.1)); t
    }
    pub fn watch() -> std::thread::JoinHandle<()> {
        std::thread::spawn(|| {
            const M: f64 = 1_048_576.0;
            let names = ["feed", "replay", "finish"];
            let mut most = [(0_i64, 0_i64, 0_i64); 3]; // highest resident, live then, highest live
            let mut best = 0; let mut then = Vec::new(); let mut small = 0;
            let start = std::time::Instant::now(); let mut line = String::new(); let mut last = 0;
            while !STOP.load(Relaxed) {
                let (r, l, p) = (resident(), LIVE.load(Relaxed), PHASE.load(Relaxed));
                if r > most[p].0 { most[p].0 = r; most[p].1 = l; }
                most[p].2 = most[p].2.max(l);
                if r > best { best = r; then = table(); small = SMALL.load(Relaxed); }
                let t = start.elapsed().as_millis() / 250;
                if t != last { last = t; line += &format!("{:.0}/{:.0} ", r as f64 / M, l as f64 / M); }
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            for (n, m) in names.iter().zip(most) { println!("HEAP {n}: resident {:.0} MiB, held then {:.0}, most held {:.0}", m.0 as f64 / M, m.1 as f64 / M, m.2 as f64 / M); }
            println!("HEAP at the peak: small blocks {:.0} MiB", small as f64 / M);
            for (s, c) in then.iter().take(24) { println!("HEAP   {c:5} x {s:9} = {:7.1} MiB", (*s as i64 * c) as f64 / M); }
            println!("HEAP each 250 ms, resident/held: {line}");
        })
    }
    pub fn stop() { STOP.store(true, Relaxed); }
}
#[global_allocator]
static COUNTING: heap::Counting = heap::Counting;
