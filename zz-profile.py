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
one("base"); one("head"); runs = {"base": [], "head": []}
for _ in range(6):
    for side in ("base", "head", "head", "base"): one(side)
def mean(side, pick):
    total = collections.Counter()
    for pid, ranked in runs[side]:
        for c in pick(ranked): total.update(c)
    return {k: v / 2 / len(runs[side]) for k, v in total.items()}
for name, pick in (("BUSIEST THREAD", lambda r: [r[0][1]]), ("THREAD 7", None), ("THREADS 2 AND 3, mean of the two", lambda r: [r[1][1], r[2][1]]), ("ALL THREADS", lambda r: [c for _, c in r])):
    if pick is None:
        def seventh(side):
            total = collections.Counter()
            for pid, ranked in runs[side]: total.update(dict(ranked).get(pid + 7, {}))
            return {k: v / 2 / len(runs[side]) for k, v in total.items()}
        b, h = seventh("base"), seventh("head")
    else:
        b, h = mean("base", pick), mean("head", pick)
    if "2 AND 3" in name: b, h = {k: v / 2 for k, v in b.items()}, {k: v / 2 for k, v in h.items()}
    print(f"== {name}: base {sum(b.values()):.0f} ms, head {sum(h.values()):.0f} ms")
    for k in sorted(set(b) | set(h), key=lambda k: -max(b.get(k, 0), h.get(k, 0)))[:45]:
        print(f"PROF {b.get(k, 0):8.1f} {h.get(k, 0):8.1f} {h.get(k, 0) - b.get(k, 0):+8.1f}  {k[:150]}")

# Who starts the work of a thread: the outermost named functions of its samples.
for side in ("base", "head"):
    subprocess.run(["sudo", "rm", "-f", "p.data"])
    subprocess.run(["sudo", "perf", "record", "-q", "-e", "cpu-clock", "-F", "297", "--call-graph", "dwarf,32768", "-o", "p.data", "--",
        f"dist/prof-{side}", "--threads", "24", *ARGS[side], "--json", "/tmp/r.json", "--html", "/tmp/r.html", clip], stdout=subprocess.DEVNULL)
    out = subprocess.run("sudo timeout 600 perf script --no-inline -i p.data -F pid,tid,ip,sym 2>/dev/null | c++filt", shell=True, capture_output=True, text=True).stdout
    outer = collections.defaultdict(collections.Counter)
    for block in out.split("\n\n"):
        lines = block.strip().splitlines()
        if len(lines) < 2 or "/" not in lines[0]: continue
        pid, tid = map(int, lines[0].split()[0].split("/"))
        names = [l.split(None, 1)[1] if len(l.split(None, 1)) > 1 else "?" for l in lines[1:]]
        ours = [n for n in names if "seizurecheck" in n]
        outer[tid - pid][" < ".join(n[:110] for n in ours[-3:][::-1]) or "none of ours: " + names[-1][:80]] += 1
    for t in sorted(outer, key=lambda t: -sum(outer[t].values()))[:12]:
        print("OUTER", side, "thread", t, "samples", sum(outer[t].values()), outer[t].most_common(4))
