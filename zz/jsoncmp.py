"""jsoncmp.py PROGRAM CLIPS SEED..SEED: makes each drawn clip a file (FFV1) and compares the JSON report of 4 and 24
threads, where frames are counted in groups, with that of 1 thread, where they are not, byte for byte."""
import os, random, subprocess, sys, concurrent.futures as cf
program, clips, seeds = sys.argv[1:]
first, last = map(int, seeds.split(".."))
listed = subprocess.run([program, "--help"], capture_output=True, text=True).stdout
ids = [w.split()[0] for w in listed.split("Rule sets, each checked")[1].splitlines()[1:7]]
print("rule sets:", ids, flush=True); assert len(ids) == 6
SETS = [s for s in range(1, 64) if 2 <= bin(s).count("1") <= 5]; assert len(SETS) == 56
def run(name, chosen, threads):
    out = f"{clips}/{name}-{'_'.join(map(str, chosen))}-{threads}.json"
    pick = [] if len(chosen) == 6 else ["--rule-set", ",".join(ids[i] for i in chosen)]
    p = subprocess.run([program, "--threads", str(threads), "--memory", "40GB", "--no-html", *pick, "--json", out, f"{clips}/{name}.mkv"], capture_output=True)
    text = open(out, "rb").read() if os.path.exists(out) else b""
    if text: os.remove(out)
    return p.returncode, text, p.stderr[-400:] if p.returncode not in (0, 1) else b""
def clip(line):
    seed, width, height, kind, rate, *pts = line.split(); pts = list(map(int, pts)); name = f"w{seed}"
    steps = [b - a for a, b in zip(pts, pts[1:])]; expr = f"N*{steps[0]}"; now = steps[0]
    for at, step in enumerate(steps):
        if step != now: expr += f"+gt(N,{at})*(N-{at})*({step - now})"; now = step
    p = subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", kind, "-s", f"{width}x{height}", "-r", "25", "-i", f"{clips}/{seed}.yuv",
        "-vf", f"settb=1/{12 * int(rate)},setpts='{expr}'", "-fps_mode", "passthrough", "-enc_time_base", f"1:{12 * int(rate)}", "-c:v", "ffv1", "-level", "3", "-color_range", "tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", f"{clips}/{name}.mkv"], capture_output=True, text=True)
    os.remove(f"{clips}/{seed}.yuv")
    if p.returncode: return f"NOFILE {seed} {p.stderr[-300:]}"
    draw = random.Random(int(seed)); sets = [tuple(range(6))] + [(i,) for i in range(6)] + [tuple(i for i in range(6) if SETS[(int(seed) + k) % 56] >> i & 1) for k in (0, 28)]
    bad = []; fails = 0; refused = 0
    for chosen in sets:
        one = run(name, chosen, 1); fails += one[0] == 1
        if one[0] not in (0, 1) or not one[1]: refused += 1; bad.append(f"no reference {chosen} {one[0]} {one[2]}"); continue
        for threads in (4, 24):
            other = run(name, chosen, threads)
            if other[:2] != one[:2]: bad.append(f"{chosen} {threads} threads: exit {other[0]} for {one[0]}, {len(other[1])} bytes for {len(one[1])} {other[2]}")
    os.remove(f"{clips}/{name}.mkv")
    return ("DIFFERS" if bad else "SAME") + f" {seed}: {width} by {height} {kind} {rate} fps, {fails} of 9 fail " + " | ".join(bad)
lines = open(f"{clips}/list").read().splitlines()
with cf.ThreadPoolExecutor(int(os.environ.get("WORKERS", "3"))) as pool: results = list(pool.map(clip, lines))
for r in results:
    if not r.startswith("SAME"): print(r)
kinds = [r.split()[0] for r in results]
print("RES", seeds, {k: kinds.count(k) for k in set(kinds)}, "clips", len(results), "failing selections", sum(int(r.split(" of 9")[0].split()[-1]) for r in results if " of 9" in r))
sys.exit(any(k != "SAME" for k in kinds) or len(results) != last - first)
