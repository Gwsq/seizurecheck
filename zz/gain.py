"""Clips at 24 to 26 fps whose groups may end: the frames alone and the processor time, before and after, on one machine."""
import json, os, re, subprocess, sys
kind = sys.argv[1]; os.makedirs("out", exist_ok=True)
M = "https://raw.githubusercontent.com/martinfrancois/pse-reference-media/8f5c995de318c056ac6cce935b03034dd3fdb193/clips/"
E = ["-c:v", "libx264", "-preset", "ultrafast", "-qp", "4", "-pix_fmt", "yuv420p"]
def ff(*a): subprocess.run(["ffmpeg", "-v", "error", "-y", *map(str, a)], check=True)
subprocess.run(["curl", "-sSfL", "--retry", "8", "--retry-all-errors", "-o", "t.mp4", M + "big-buck-bunny-fast-cuts-1080p30.mp4"], check=True)
RATE, ON, OF = {"r10": ("10", 1, 2), "r12": ("12", 1, 2), "r15": ("15", 2, 4), "r20": ("20", 2, 4), "r23976": ("24000/1001", 3, 6), "r26": ("26", 3, 6), "uneven24": ("24", 3, 6)}[kind]
# One second of flashes after 2 s. The uneven clip shows its frames for 33 and 50 ms in turn.
first = round(2 * eval(RATE)); last = first + round(eval(RATE)); box = f"drawbox=c=white:t=fill:enable='between(n,{first},{last})*lt(mod(n,{OF}),{ON})'"
if kind == "uneven24": box += ",settb=1/1000,setpts='floor(N/2)*83+mod(N,2)*33'"
ff("-r", RATE, "-i", "t.mp4", "-map", "0:v:0", "-vf", box, "-fps_mode", "passthrough", "-enc_time_base", "1/1000" if kind == "uneven24" else "-1", *E, "clip.mkv")
def strip(v):
    if isinstance(v, dict): return {k: strip(x) for k, x in v.items() if k not in ("version", "tool", "command", "tool_version") and not re.search("elapsed|created|started|seconds_taken|memory", k)}
    return [strip(x) for x in v] if isinstance(v, list) else v
R = set()
def go(program):
    p = subprocess.Popen(["bin/" + program, "--threads", "4", "--memory", "17000MB", "--no-html", "--json", "out/r.json", "clip.mkv"], stdout=subprocess.DEVNULL, stderr=open("out/log", "w"))
    _, s, u = os.wait4(p.pid, 0); code = p.returncode = os.waitstatus_to_exitcode(s); assert code in (0, 1), code
    R.add((code, json.dumps(strip(json.load(open("out/r.json"))), sort_keys=True))); return u.ru_utime + u.ru_stime
for n in ("base-trace", "new-trace"):
    go(n); L = [l.split() for l in open("out/log") if l.startswith("ZZ")]
    g = [int(l[2]) for l in L if l[1] == "group"]; a = [int(l[2]) for l in L if l[1] == "alone"]
    print("RES", kind, n, "frames in groups", sum(g), "alone", len(a), a[:10], "...", a[-3:])
T = {"base": [], "new": []}
for turn in range(5):
    for n in ("base", "new") if turn % 2 == 0 else ("new", "base"): T[n].append(go(n))
for n, v in T.items(): print(f"RES {kind} {n}: processor {min(v):.1f} to {max(v):.1f} s")
print("RES", kind, "exit", {c for c, _ in R}, "same report" if len(R) == 1 else "REPORT DIFFERS"); sys.exit(len(R) != 1)
