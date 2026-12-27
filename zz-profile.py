"""Which thread of a run is the busiest, and in which functions it differs between two programs."""
import collections, subprocess, sys, statistics as st
clip = sys.argv[1]
SIDES = ("base", "round19", "mimalloc")
ARGS = {"base": ["--memory-mb", "20000"], "round19": ["--memory", "20GB"], "mimalloc": ["--memory", "20GB"]}
runs = {s: [] for s in SIDES}
def one(side):
    subprocess.run(["sudo", "rm", "-f", "p.data"])
    r = subprocess.run(["sudo", "env", "MIMALLOC_ARENA_PURGE_IMMEDIATE_SIZE=4G", "perf", "record", "-q", "-e", "cpu-clock", "-F", "1999", "-o", "p.data", "--",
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
for s in SIDES: one(s)
runs = {s: [] for s in SIDES}
for n in range(12):
    for k in range(3): one(SIDES[(n + k) % 3])
def mean(side, pick):
    total = collections.Counter()
    for pid, ranked in runs[side]:
        for c in pick(pid, ranked): total.update(c)
    return {k: v / 2 / len(runs[side]) for k, v in total.items()}
for name, pick in (("BUSIEST THREAD", lambda p, r: [r[0][1]]), ("THREAD 7", lambda p, r: [dict(r).get(p + 7, {})]),
        ("THREE BUSIEST", lambda p, r: [c for _, c in r[:3]]), ("ALL THREADS", lambda p, r: [c for _, c in r])):
    m = [mean(s, pick) for s in SIDES]
    print(f"== {name}: " + ", ".join(f"{s} {sum(x.values()):.0f} ms" for s, x in zip(SIDES, m)))
    keys = {k for x in m for k in x}
    for k in sorted(keys, key=lambda k: -max(x.get(k, 0) for x in m))[:60]:
        if name in ("THREAD 7", "ALL THREADS"): print("PROF " + " ".join(f"{x.get(k, 0):8.1f}" for x in m) + f"  {k[:140]}")
for s in SIDES:
    print("SEVENTH", s, sum(ranked[0][0] == pid + 7 for pid, ranked in runs[s]), "of", len(runs[s]), "times the busiest")
