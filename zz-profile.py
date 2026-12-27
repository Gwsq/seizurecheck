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
    out = subprocess.run("sudo perf script -i p.data -F pid,tid,sym 2>/dev/null | c++filt", shell=True, capture_output=True, text=True).stdout
    by = collections.defaultdict(collections.Counter)
    pid = None
    for line in out.splitlines():
        f = line.split(None, 1)
        if not f or "/" not in f[0]: continue
        pid, tid = map(int, f[0].split("/"))
        by[tid][f[1].strip() if len(f) > 1 else "?"] += 1
    ranked = sorted(by.items(), key=lambda kv: -sum(kv[1].values()))
    runs[side].append((pid, ranked))
    print("RUN", side, "samples", sum(sum(c.values()) for _, c in ranked), "busiest (thread number after the main one: ms)",
        [(t - pid, sum(c.values()) // 2) for t, c in ranked[:8]], flush=True)
one("base"); one("head"); runs = {"base": [], "head": []}
for _ in range(6):
    for side in ("base", "head", "head", "base"): one(side)
def mean(side, pick):
    total = collections.Counter()
    for pid, ranked in runs[side]:
        for c in pick(ranked): total.update(c)
    return {k: v / 2 / len(runs[side]) for k, v in total.items()}
for name, pick in (("BUSIEST THREAD", lambda r: [r[0][1]]), ("THREADS 2 AND 3, mean of the two", lambda r: [r[1][1], r[2][1]]), ("ALL THREADS", lambda r: [c for _, c in r])):
    b, h = mean("base", pick), mean("head", pick)
    if "2 AND 3" in name: b, h = {k: v / 2 for k, v in b.items()}, {k: v / 2 for k, v in h.items()}
    print(f"== {name}: base {sum(b.values()):.0f} ms, head {sum(h.values()):.0f} ms")
    for k in sorted(set(b) | set(h), key=lambda k: -max(b.get(k, 0), h.get(k, 0)))[:45]:
        print(f"PROF {b.get(k, 0):8.1f} {h.get(k, 0):8.1f} {h.get(k, 0) - b.get(k, 0):+8.1f}  {k[:150]}")
