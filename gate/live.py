"""Makes gate/live.rs out of gate/allocator.rs: the large blocks alive at the highest point of each phase, by call stack."""
s=open('gate/allocator.rs').read()
def swap(a,b):
    global s
    assert s.count(a)==1,(s.count(a),a); s=s.replace(a,b)
swap("counting the allocations by call stack","with the large blocks that are alive at each peak, by call stack")
swap("#[inline(never)]\nfn note(size: usize, kind: u64) {\n    if size < LARGE {\n        let n = SMALL.try_with(|s| { s.set(s.get() + 1); s.get() }).unwrap_or(1);\n        if n % EVERY != 0 { return; }\n    }\n",
"""const BLOCKS: usize = 1 << 16;
const PHASES: usize = 12;
struct Live {
    // Address, slot and size of each large block that is alive. Address 0: free place, 1: given back.
    blocks: [(usize, u32, usize); BLOCKS],
    count: [u32; SLOTS], bytes: [u64; SLOTS],
    total: u64, phase: usize, peak: [u64; PHASES], small: [u64; PHASES],
    at_peak: [([u32; SLOTS], [u64; SLOTS]); PHASES],
    full: u64,
}
struct Shared(std::cell::UnsafeCell<Live>);
unsafe impl Sync for Shared {}
static LIVE: Shared = Shared(std::cell::UnsafeCell::new(Live {
    blocks: [(0, 0, 0); BLOCKS], count: [0; SLOTS], bytes: [0; SLOTS], total: 0, phase: 0, peak: [0; PHASES], small: [0; PHASES],
    at_peak: [([0; SLOTS], [0; SLOTS]); PHASES], full: 0,
}));
static LOCK: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SMALL_BYTES: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

fn locked<R>(f: impl FnOnce(&mut Live) -> R) -> R {
    use std::sync::atomic::Ordering::{Acquire, Release};
    while LOCK.compare_exchange_weak(false, true, Acquire, Relaxed).is_err() { std::thread::yield_now(); }
    let r = f(unsafe { &mut *LIVE.0.get() });
    LOCK.store(false, Release);
    r
}
fn place(p: usize) -> usize { (p >> 12).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 48 }

fn born(p: *mut u8, size: usize, kind: u64) {
    if p.is_null() { return; }
    if size < LARGE { SMALL_BYTES.fetch_add(size as i64, Relaxed); return; }
    let Some(slot) = note(size, kind) else { return };
    locked(|l| {
        let mut at = place(p as usize);
        let mut left = BLOCKS;
        while l.blocks[at].0 > 1 { at = (at + 1) % BLOCKS; left -= 1; if left == 0 { l.full += 1; return; } }
        l.blocks[at] = (p as usize, slot as u32, size);
        l.count[slot] += 1; l.bytes[slot] += size as u64; l.total += size as u64;
        let n = l.phase;
        // From 300 MB on, a snapshot each time the peak grows by 0.5%.
        if l.total > 300_000_000 && l.total > l.peak[n] + l.peak[n] / 200 {
            l.peak[n] = l.total; l.small[n] = SMALL_BYTES.load(Relaxed).max(0) as u64;
            l.at_peak[n].0.copy_from_slice(&l.count); l.at_peak[n].1.copy_from_slice(&l.bytes);
        }
    });
}
fn gone(p: *mut u8, size: usize) {
    if size < LARGE { SMALL_BYTES.fetch_sub(size as i64, Relaxed); return; }
    locked(|l| {
        let mut at = place(p as usize);
        let mut left = BLOCKS;
        while l.blocks[at].0 != p as usize { if l.blocks[at].0 == 0 { return; } at = (at + 1) % BLOCKS; left -= 1; if left == 0 { return; } }
        let (_, slot, size) = l.blocks[at];
        l.blocks[at].0 = 1;
        l.count[slot as usize] -= 1; l.bytes[slot as usize] -= size as u64; l.total -= size as u64;
        // Below half of its peak a phase has ended.
        if l.peak[l.phase] > 0 && l.total < l.peak[l.phase] / 2 && l.phase + 1 < PHASES { l.phase += 1; }
    });
}

#[inline(never)]
fn note(size: usize, kind: u64) -> Option<usize> {
""")
swap("static SMALL: Cell<u64>","static UNUSED: Cell<u64>")
swap("            return;\n        }\n        slot =","            return Some(slot);\n        }\n        slot =")
swap("    LOST.fetch_add(1, Relaxed);\n}","    LOST.fetch_add(1, Relaxed);\n    None\n}")
i=s.index("unsafe impl GlobalAlloc"); j=s.index('extern "C" fn write()'); k=s.index("pub fn configure()")
s=s[:i]+"""unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { let p = unsafe { System.alloc(l) }; born(p, l.size(), 0); p }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { let p = unsafe { System.alloc_zeroed(l) }; born(p, l.size(), 1); p }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { gone(p, l.size()); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        // Before the block moves, as another thread may get its address at once.
        gone(p, l.size());
        let q = unsafe { System.realloc(p, l, n) };
        if q.is_null() { born(p, l.size(), 2); } else { born(q, n, 2); }
        q
    }
}

extern "C" fn write() {
    use std::io::Write;
    let Some(path) = std::env::var_os("SC_ALLOC_OUT") else { return };
    let path = path.into_string().unwrap();
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap();
    let live = unsafe { &*LIVE.0.get() };
    for n in 0..=live.phase {
        if live.peak[n] == 0 { continue; }
        let mut out = std::io::BufWriter::new(std::fs::File::create(format!("{path}.{n}")).unwrap());
        for l in maps.lines().filter(|l| l.contains("r-xp") && l.contains("seizurecheck")) { writeln!(out, "MAP {l}").unwrap(); }
        writeln!(out, "LOST {}", LOST.load(Relaxed) + live.full).unwrap();
        writeln!(out, "PEAK phase {n} large {} small {}", live.peak[n], live.small[n]).unwrap();
        for (i, s) in TABLE.iter().enumerate() {
            let (count, bytes) = (live.at_peak[n].0[i], live.at_peak[n].1[i]);
            if count > 0 {
                write!(out, "A {count} {bytes}").unwrap();
                for a in &s.stack { write!(out, " {:x}", a.load(Relaxed)).unwrap(); }
                writeln!(out).unwrap();
            }
        }
    }
}

"""+s[k:]
open('gate/live.rs','w').write(s)
