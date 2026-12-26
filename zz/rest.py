"""One flash after 2 s against the same clip without it and with it at the very end, all on one machine."""
import json, os, re, subprocess
os.makedirs("out", exist_ok=True)
M = "https://raw.githubusercontent.com/martinfrancois/pse-reference-media/8f5c995de318c056ac6cce935b03034dd3fdb193/clips/big-buck-bunny-fast-cuts-1080p30.mp4"
subprocess.run(["curl", "-sSfL", "--retry", "8", "--retry-all-errors", "-o", "t.mp4", M], check=True)
def make(name, f): subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", "t.mp4", "-map", "0:v:0", "-vf", f, "-c:v", "libx264", "-preset", "ultrafast", "-qp", "4", "-pix_fmt", "yuv420p", name + ".mkv"], check=True)
def frames(name): return int(subprocess.check_output(["ffprobe", "-v", "error", "-count_packets", "-select_streams", "v:0", "-show_entries", "stream=nb_read_packets", "-of", "csv=p=0", name + ".mkv"]).split(b",")[0])
make("none", "null"); n = frames("none"); late = n - 34
white = "drawbox=c=white:t=fill:enable='between(n,{},{})*lt(mod(n,6),3)'"
make("early", white.format(60, 89)); make("late", white.format(late, late + 29)); print("RES frames", n, "late burst at", late)
last = []
def code_of(): return last[-1]
def go(program, clip):
    log = open("out/log", "w"); p = subprocess.Popen(["bin/" + program, "--threads", "4", "--memory", "17000MB", "--no-html", "--json", "out/r.json", clip + ".mkv"], stdout=subprocess.DEVNULL, stderr=log)
    _, s, u = os.wait4(p.pid, 0); code = p.returncode = os.waitstatus_to_exitcode(s); assert code in (0, 1), code
    last.append(code); return u.ru_utime + u.ru_stime
for clip in ("none", "early", "late"):
    go("new-trace", clip); L = [l.split() for l in open("out/log") if l.startswith("ZZ")]
    groups = [int(l[2]) for l in L if l[1] == "group"]; alone = [int(l[2]) for l in L if l[1] == "alone"]
    print("RES trace", clip, "exit", code_of(), "frames in groups", sum(groups), "alone", len(alone), alone[:12], "...", alone[-3:])
clips = ["none", "early", "late"]
for program in ("new", "base"):
    T = {c: [] for c in clips}
    for turn in range(5):
        for c in clips[turn % 3:] + clips[:turn % 3]: T[c].append(go(program, c))
    for c in clips: print(f"RES {program} {c}: processor {min(T[c]):.1f} to {max(T[c]):.1f} s")
    d = [a - b for a, b in zip(T["early"], T["late"])]; rest = [x * (late - 60) / n for x in T["none"]]
    print(f"RES {program} early minus late {min(d):.1f} to {max(d):.1f} s, {100*min(a/b for a,b in zip(d,rest)):.0f}% to {100*max(a/b for a,b in zip(d,rest)):.0f}% of the {late-60} frames that come after only the early burst")
