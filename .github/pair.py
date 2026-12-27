"""pair.py CLIP NEW: reports of p/base and p/NEW byte for byte with 1, 4 and 24 threads, then processor seconds in 24 pairs, each program in front in every other one."""
import hashlib, os, statistics as st, subprocess, sys, time
CLIP, NEW, bad = sys.argv[1], sys.argv[2], False
def run(p, threads):
    t = time.monotonic()
    q = subprocess.Popen([f"p/{p}", "--threads", str(threads), "--memory", "8GB", "--html", "r.html", "--json", "r.json", CLIP], stdout=open("out", "wb"), stderr=subprocess.DEVNULL)
    _, status, ru = os.wait4(q.pid, 0); wall = time.monotonic() - t
    code = os.waitstatus_to_exitcode(status)
    assert code in (0, 1), (p, threads, code)
    digest = (code, *(hashlib.sha256(open(f, "rb").read()).hexdigest() for f in ("r.json", "r.html", "out")))
    os.remove("r.json"); os.remove("r.html")
    return ru.ru_utime + ru.ru_stime, wall, ru.ru_maxrss / 1024, digest
want = None
for threads in (1, 4, 24):
    for p in ("base", NEW):
        d = run(p, threads)[3]; want = want or d
        bad |= d != want
        print("SAME" if d == want else "DIFFERENT", p, CLIP, "threads", threads, "exit", d[0], flush=True)
got = {"base": [], NEW: []}
for n in range(24):
    for p in (("base", NEW), (NEW, "base"))[n % 2]:
        r = run(p, 4); got[p].append(r)
        if r[3] != want: bad = True; print("DIFFERENT", p, "pair", n)
for k, what in enumerate(("cpu", "wall", "peak")):
    d = [100 * (b[k] / a[k] - 1) for a, b in zip(got["base"], got[NEW])]
    print(f"RESULT {NEW} {CLIP} {what} base {st.median(x[k] for x in got['base']):.2f}, new {st.median(x[k] for x in got[NEW]):.2f}, change {st.mean(d):+.2f} +- {st.stdev(d) / len(d) ** .5:.2f} %, median {st.median(d):+.2f} %, pairs {len(d)}")
print("PEAK", CLIP, *(round(max(x[2] for x in got[p])) for p in got), "MiB")
sys.exit(bad)
