"""The clip with a second of flashes after 2 s, and the same without flashes: version 0.7.0 against the change."""
import json, os, subprocess
os.makedirs("out", exist_ok=True)
M = "https://raw.githubusercontent.com/martinfrancois/pse-reference-media/8f5c995de318c056ac6cce935b03034dd3fdb193/clips/big-buck-bunny-fast-cuts-1080p30.mp4"
subprocess.run(["curl", "-sSfL", "--retry", "8", "--retry-all-errors", "-o", "t.mp4", M], check=True)
def make(name, f): subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", "t.mp4", "-map", "0:v:0", "-vf", f, "-c:v", "libx264", "-preset", "ultrafast", "-qp", "4", "-pix_fmt", "yuv420p", name + ".mkv"], check=True)
make("none", "null"); make("early", "drawbox=c=white:t=fill:enable='between(n,60,89)*lt(mod(n,6),3)'")
for n in ("v070", "new"): print("RES", n, subprocess.check_output(["bin/" + n, "--version"], text=True).strip())
def verdicts(v):
    if isinstance(v, dict): return [x for k, y in v.items() for x in ([y] if k == "verdict" else verdicts(y))]
    return [x for y in v for x in verdicts(y)] if isinstance(v, list) else []
def go(program, clip):
    p = subprocess.Popen(["bin/" + program, "--threads", "4", "--memory", "17000MB", "--no-html", "--json", "out/r.json", clip + ".mkv"], stdout=subprocess.DEVNULL, stderr=open("out/log", "w"))
    _, s, u = os.wait4(p.pid, 0); code = p.returncode = os.waitstatus_to_exitcode(s); assert code in (0, 1), (code, open("out/log").read())
    return u.ru_utime + u.ru_stime, code, str(verdicts(json.load(open("out/r.json"))))
for clip in ("early", "none"):
    T = {"v070": [], "new": []}; V = set()
    for turn in range(5):
        for n in ("v070", "new") if turn % 2 == 0 else ("new", "v070"):
            t, *v = go(n, clip); T[n].append(t); V.add(tuple(v))
    for n, v in T.items(): print(f"RES {clip} {n}: processor {min(v):.1f} to {max(v):.1f} s")
    f = [b / a for a, b in zip(T["v070"], T["new"])]
    print(f"RES {clip} new / v070 {min(f):.2f} to {max(f):.2f}, exit and verdicts", "the same" if len(V) == 1 else "DIFFER")
