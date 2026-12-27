"""Which thread of a run is the busiest, and in which functions it differs between two programs."""
import collections, subprocess, sys, statistics as st
clip = sys.argv[1]
ARGS = {"base": ["--memory-mb", "20000"], "head": ["--memory", "20GB"]}
runs = {"base": [], "head": []}
def one(side):
    subprocess.run(["sudo", "rm", "-f", "p.data"])
    r = subprocess.run(["sudo", "perf", "record", "-q", "-e", "cpu-clock", "-F", "1999", "-o", "p.data", "--",
        f"dist/prof-{side}", "--threads", "24", *ARGS[side], "--json", "/tmp/r.json", "--html", "/tmp/r.html", clip],
        stdout=subprocess.DEVNULL)
    assert r.returncode == 0, r
    out = subprocess.run("sudo perf script -i p.data -F pid,tid,ip,sym 2>/dev/null | c++filt", shell=True, capture_output=True, text=True).stdout
    by = collections.defaultdict(collections.Counter)
    pid = None
    for line in out.splitlines():
        f = line.split(None, 2)
        if not f or "/" not in f[0]: continue
        pid, tid = map(int, f[0].split("/"))
        by[tid][f[2].strip() if len(f) > 2 else "?"] += 1
    ranked = sorted(by.items(), key=lambda kv: -sum(kv[1].values()))
    runs[side].append((pid, ranked))
    print("RUN", side, "samples", sum(sum(c.values()) for _, c in ranked), "busiest (thread number after the main one: ms)",
        [(t - pid, sum(c.values()) // 2) for t, c in ranked[:8]], flush=True)

# Who gives memory back in the seventh thread: the callers of free and of the kernel's unmapping.
import re
KEY = re.compile(r"zap_present_ptes|_raw_spin_unlock_irqrestore|__libc_free|munmap|madvise|tlb")
for side in ("base", "head"):
    total, chains = collections.Counter(), collections.Counter()
    for _ in range(3):
        subprocess.run(["sudo", "rm", "-f", "p.data"])
        subprocess.run(["sudo", "perf", "record", "-q", "-e", "cpu-clock", "-F", "499", "--call-graph", "dwarf,40000", "-o", "p.data", "--",
            f"dist/prof-{side}", "--threads", "24", *ARGS[side], "--json", "/tmp/r.json", "--html", "/tmp/r.html", clip], stdout=subprocess.DEVNULL)
        out = subprocess.run("sudo timeout 900 perf script --no-inline -i p.data -F pid,tid,ip,sym 2>/dev/null | c++filt", shell=True, capture_output=True, text=True).stdout
        for block in out.split("\n\n"):
            lines = block.strip().splitlines()
            if len(lines) < 2 or "/" not in lines[0]: continue
            pid, tid = map(int, lines[0].split()[0].split("/"))
            if tid - pid != 7: continue
            names = [l.split(None, 1)[1] if len(l.split(None, 1)) > 1 else "?" for l in lines[1:]]
            total["samples"] += 1
            if not any(KEY.search(n) for n in names[:12]): continue
            total["giving memory back or unlocking"] += 1
            kind = next((n for n in names if re.search(r"__do_sys_munmap|__x64_sys_munmap|__x64_sys_madvise|__x64_sys_futex|asm_exc_page_fault|__x64_sys_", n)), "no system call")
            ours = [re.sub(r"\s+", " ", n)[:150] for n in names if "seizurecheck" in n or "drop_in_place" in n][:4]
            chains[(kind, " < ".join(ours))] += 1
    print("CALLER", side, dict(total))
    for (kind, c), n in chains.most_common(25): print("CALLER", side, n, kind, "|", c)
