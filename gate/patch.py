import sys
p='crates/seizurecheck-core/examples/film_speed.rs'; s=open(p).read()
def r(a,b):
    global s
    assert s.count(a)==1,(a,s.count(a)); s=s.replace(a,b)
r("struct Rng(u64);","struct Rng(u64);\n"+open(sys.argv[1]).read())
r("    reset_peak_memory();\n","    let watch = heap::watch();\n    reset_peak_memory();\n")
r("    let replay_start = Instant::now();\n","    heap::PHASE.store(1, std::sync::atomic::Ordering::Relaxed);\n    let replay_start = Instant::now();\n")
r("    let analysis = analyzer\n","    heap::PHASE.store(2, std::sync::atomic::Ordering::Relaxed);\n    let analysis = analyzer\n")
r("    let peak_memory_kb = peak_memory_kb();\n","    let peak_memory_kb = peak_memory_kb();\n    heap::stop(); watch.join().unwrap();\n")
open(p,'w').write(s)
c='Cargo.toml'; t=open(c).read(); import re
t=re.sub(r'unsafe_code\s*=.*','unsafe_code = "allow"',t); open(c,'w').write(t)
