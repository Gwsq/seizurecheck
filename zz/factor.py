"""Processor time of the single pass and of both parallel passes in turn on one machine, five rounds."""
import json, os, re, subprocess, sys
clip = sys.argv[1]; os.makedirs("out", exist_ok=True)
WAYS = {"single": ("base", "3300MB"), "base": ("base", "17000MB"), "new": ("new", "17000MB")}
def strip(v):
    if isinstance(v, dict): return {k: strip(x) for k, x in v.items() if k not in ("version", "tool", "command", "tool_version") and not re.search("elapsed|created|started|seconds_taken|memory", k)}
    return [strip(x) for x in v] if isinstance(v, list) else v
T = {w: [] for w in WAYS}; R = set()
for turn in range(5):
    order = list(WAYS); order = order[turn % 3:] + order[:turn % 3]
    for w in order:
        program, memory = WAYS[w]
        p = subprocess.Popen(["bin/" + program, "--threads", "4", "--memory", memory, "--no-html", "--json", "out/r.json", "clip.mkv"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        _, s, u = os.wait4(p.pid, 0); code = os.waitstatus_to_exitcode(s); p.returncode = code
        assert code in (0, 1), (w, code); T[w].append(u.ru_utime + u.ru_stime); R.add((code, json.dumps(strip(json.load(open("out/r.json"))), sort_keys=True)))
for w, v in T.items():
    f = [a / b for a, b in zip(v, T["single"])]
    print(f"RES {clip} {w}: processor {min(v):.1f} to {max(v):.1f} s, {min(f):.2f} to {max(f):.2f} times the single pass")
print("RES", clip, "same report" if len(R) == 1 else "REPORT DIFFERS"); sys.exit(len(R) != 1)
