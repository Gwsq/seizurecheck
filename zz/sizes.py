"""Drawn clips of ordinary size whose pictures repeat, with one thread and with four."""
import json, random, subprocess, sys, time
import numpy as np
B, seed, minutes = sys.argv[1], int(sys.argv[2]), float(sys.argv[3])
R = random.Random(seed)
COLOURS = [[(60, 128, 128), (63, 102, 240)], [(60, 128, 128), (190, 128, 128)], [(16, 128, 128), (81, 90, 240)], [(100, 128, 128), (90, 128, 128)]]

def warnings(threads):
    ran = subprocess.run([B, "--threads", str(threads), "--json", "o.json", "t.mp4"], capture_output=True, text=True)
    if ran.returncode not in (0, 1):
        print("ERROR", ran.returncode, ran.stderr[-300:], flush=True)
        return None
    report = json.load(open("o.json"))
    return ran.returncode, [(r["id"], r["verdict"], [(w["kind"], w["start"]["frame"], w["end"]["frame"]) for w in r["warnings"]],
                             [(f["start"]["frame"], f["end"]["frame"]) for f in r["failures"]]) for r in report["rule_sets"]]

end = time.time() + minutes * 60
tried = warned = differ = 0
while time.time() < end:
    w, h = R.choice([(1280, 720), (1280, 720), (1920, 1080)])
    row, column = np.mgrid[:h, :w]
    # From one pixel to enlarged spots, over an area that is mostly near the limit of a quarter.
    size = R.choice([1, 1, 2, 3, 4, 6])
    a, b, d = R.choice([(7, 3, 1), (1, 2, 0), (2, 1, 1), (3, 5, 1), (1, 1, 1)])
    every = R.choice([3, 5, 5, 7])
    r, c = row // size, column // size
    left, part = R.randrange(0, w // 3), R.choice([R.uniform(.25, .5), R.uniform(.4, 1)])
    mask = ((r * a + c * b + r * c * d) % every == 0) & (column >= left) & (row < h * part)
    spots, rate, hold = R.choice(COLOURS), R.choice([24, 25]), R.choice([2, 3, 3, 4])
    ffmpeg = subprocess.Popen(["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "yuv420p", "-s", f"{w}x{h}", "-r", str(rate),
        "-i", "-", "-c:v", "libx264", "-preset", "ultrafast", "-qp", "0", "-colorspace", "bt709", "-color_primaries", "bt709",
        "-color_trc", "bt709", "-color_range", "tv", "t.mp4"], stdin=subprocess.PIPE)
    for frame in range(12 + 30 + 4):
        planes = [np.full((h, w), value, np.uint8) for value in (115, 128, 128)]
        planes[2][:2] = 140
        if 12 <= frame < 42:
            for plane, value in zip(planes, spots[(frame - 12) // hold % 2]):
                plane[mask] = value
        ffmpeg.stdin.write(planes[0].tobytes() + planes[1][::2, ::2].tobytes() + planes[2][::2, ::2].tobytes())
    ffmpeg.stdin.close()
    ffmpeg.wait()
    one, four = warnings(1), warnings(4)
    if one is None or four is None:
        continue
    tried += 1
    warned += any(kind == "uncounted_pattern" for rule in one[1] for kind, _, _ in rule[2])
    if one != four:
        differ += 1
        print("DIFFERS", w, h, rate, hold, size, (a, b, d), every, left, round(part, 3), spots, one, four, flush=True)
    print("SO FAR", tried, "with the warning", warned, "differ", differ, flush=True)
print("CLIPS", tried, "with the warning", warned, "differ", differ)
