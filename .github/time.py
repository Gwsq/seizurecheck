"""Reports of three programs byte for byte, then their processor seconds in turn, forwards and back."""
import hashlib, os, statistics as st, subprocess, sys
CLIP, P, bad = sys.argv[1], ["base", "rc1", "rc1b", "near"], False
RULES = [] if os.environ["RULES"] == "all" else ["--rule-set", os.environ["RULES"]]
def run(p, threads):
    q = subprocess.Popen([f"p/{p}", "--threads", str(threads), "--memory", "8GB", "--html", "r.html", "--json", "r.json", *RULES, CLIP], stdout=open("out", "wb"), stderr=subprocess.DEVNULL)
    _, status, ru = os.wait4(q.pid, 0)
    code = os.waitstatus_to_exitcode(status)
    assert code in (0, 1), (p, threads, code)
    digest = (code, *(hashlib.sha256(open(f, "rb").read()).hexdigest() for f in ("r.json", "r.html", "out")))
    os.remove("r.json"); os.remove("r.html")
    return ru.ru_utime + ru.ru_stime, digest
for threads in (1, 4, 24):
    want = run("base", threads)[1]
    for p in P[1:]:
        same = run(p, threads)[1] == want
        bad |= not same
        print("same" if same else "DIFFERENT", p, CLIP, "threads", threads, "exit", want[0], flush=True)
got = {p: [] for p in P}
for _ in range(5):
    for p in P + P[::-1]:
        got[p].append(run(p, 24)[0])
for p in P:
    d = [100 * a / b for a, b in zip(got[p], got["base"])]
    print(f"TIME {CLIP} {p} cpu {st.median(got[p]):.2f} s ({min(got[p]):.2f} to {max(got[p]):.2f}), paired {st.median(d):.1f}% ({min(d):.1f} to {max(d):.1f}), rounds {len(d)}")
sys.exit(bad)
