import collections, json, os, re, subprocess, sys, time
what, clip = sys.argv[1:]; os.makedirs("out", exist_ok=True)
def args(n): return ["bin/" + n, "--threads", "4", "--memory", "17000MB", "--no-html", "--json", f"out/{n}.json", "clip.mkv"]
def strip(v):
    if isinstance(v, dict): return {k: strip(x) for k, x in v.items() if k not in ("version", "tool", "command", "tool_version") and not re.search("elapsed|created|started|seconds_taken|memory", k)}
    return [strip(x) for x in v] if isinstance(v, list) else v
def report(n): return json.dumps(strip(json.load(open(f"out/{n}.json"))), sort_keys=True)
def go(n, cmd, env=None):
    t = time.time(); p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=open(f"out/{n}.log", "w"), env={**os.environ, **(env or {})})
    _, s, u = os.wait4(p.pid, 0); p.returncode = os.waitstatus_to_exitcode(s)
    return p.returncode, time.time() - t, u.ru_utime + u.ru_stime, u.ru_maxrss * 1024 / 1e9
R = {}
if what == "trace":
    for n in ("base-trace", "new-trace"):
        code, *_ = go(n, args(n)); R[n] = (code, report(n)); lines = [l.strip() for l in open(f"out/{n}.log") if l.startswith("ZZ")]
        kinds = collections.Counter(" ".join(l.split()[:3]) if l.startswith("ZZ refused") else l.split()[1] for l in lines)
        print("RES", clip, n, "exit", code, dict(kinds)); print("  groups of", [int(l.split()[2]) for l in lines if l.startswith("ZZ group")], "\n  alone", [int(l.split()[2]) for l in lines if l.startswith("ZZ alone")])
elif what == "time":
    T = collections.defaultdict(list)
    for turn in range(5):
        for n in ("base", "new") if turn % 2 == 0 else ("new", "base"):
            code, wall, cpu, peak = go(n, args(n)); T[n].append((wall, cpu, peak)); r = (code, report(n)); assert R.setdefault(n, r) == r, "one program, two reports"
    for n, v in T.items():
        w, c, m = zip(*v); print(f"RES {clip} {n} {min(w):.1f} to {max(w):.1f} s, processor {min(c):.1f} to {max(c):.1f} s, peak {max(m):.2f} GB")
else:
    P = {n: subprocess.Popen(["valgrind", "--tool=callgrind", f"--callgrind-out-file=out/{n}.cg", *args(n)], stdout=subprocess.DEVNULL, stderr=open(f"out/{n}.log", "w"), env={**os.environ, "LD_PRELOAD": "./nomallopt.so"}) for n in ("base", "new")}
    for n, p in P.items():
        code = p.wait(); R[n] = (code, report(n)); print("RES", clip, n, "exit", code, re.findall(r"refs:\s+([\d,]+)", open(f"out/{n}.log").read()))
same = len({v for v in R.values()}) == 1 and all(v[0] in (0, 1) for v in R.values())
print("RES", clip, "same report" if same else "REPORT DIFFERS"); sys.exit(not same)
