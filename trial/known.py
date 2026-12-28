"""Writes the two clips of #1176 as lossless files and compares what both programs say."""
import json, os, subprocess, sys
folder = os.environ["SEIZURECHECK_FOOTAGE"]
def write(name, w, h, frames, luma):
    y4m = f"{folder}/{name}.y4m"
    with open(y4m, "wb") as out:
        out.write(f"YUV4MPEG2 W{w} H{h} F25:1 Ip A1:1 C420mpeg2\n".encode())
        for n in range(frames):
            out.write(b"FRAME\n" + b"".join(luma(n, r) for r in range(h)) + b"\x80" * (w * h // 2))
    subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-i", y4m, "-c:v", "ffv1", "-pix_fmt", "yuv420p", "-color_range", "tv",
        "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", f"{folder}/{name}.mkv"], check=True)
    os.remove(y4m)
if sys.argv[1] == "write":
    def columns(n, r):
        light = 180 if 12 <= n < 23 else 235 if n == 23 else 218 if n == 24 else 16
        return (bytes([16] * 32 + [light] * 32) * 6 + bytes([16]) * 576) if r < 400 else bytes([16]) * 960
    def rows(n, r):
        light = [16, 16] if n < 12 else [235, 235] if n < 23 else [202, 202] if n == 23 else [218, 235]
        return bytes([light[r % 4 - 2] if r % 4 >= 2 and r < 160 else 16]) * 480
    write("steps-down", 960, 540, 50, columns)
    write("rows-that-part", 480, 270, 25, lambda n, r: rows(n, r) if r < 80 else bytes([16]) * 480)
    ways = ["", "--rule-set itu-r-bt1702 --rule-set nhk-jba"] + [f"--threads {t}" for t in (1, 2, 3, 8, 16)]
    open("trial/runs.txt", "w").write("".join(f"rows-that-part.mkv {o}\n" for o in ways))
else:
    for n, run in enumerate(open("trial/runs.txt").read().splitlines(), 1):
        for p in ("base", "head"):
            errors = open(f"trial/out/{p}/{n}.err").read().splitlines()
            parted = [int(l.split()[1]) for l in errors if l.startswith("PARTED ")]
            try:
                report = json.load(open(f"trial/out/{p}/{n}.json"))
                verdicts = {r["id"]: r["verdict"] for r in report["rule_sets"]}
            except Exception as error:
                verdicts = f"{error}: {errors[:3]}"
            print("KNOWN", run, p, "exit", open(f"trial/out/{p}/{n}.code").read().strip(), len(parted), "repairs", sum(parted) / 1e6, "ms", verdicts)
