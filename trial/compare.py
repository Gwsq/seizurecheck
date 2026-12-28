"""Compares exit code, report bytes and messages of both programs."""
import json, sys
runs, bad, verdicts, total, time = open("trial/runs.txt").read().splitlines(), 0, 0, 0, 0.0
for n, run in enumerate(runs, 1):
    read = lambda p, e: open(f"trial/out/{p}/{n}.{e}", "rb").read()
    errors = read("head", "err").decode().splitlines()
    parted = [int(l.split()[1]) for l in errors if l.startswith("PARTED ")]
    rest = [l for l in errors if not l.startswith("PARTED ")]
    same = [read("base", e) == read("head", e) for e in ("code", "json")] + [read("base", "err").decode().splitlines() == rest]
    size = len(read("head", "json")); code = read("head", "code").decode().strip()
    total += len(parted); time += sum(parted) / 1e6
    print(f"{'SAME' if all(same) else 'DIFFERS ' + str(same)}: exit {code}, {size} bytes, {len(parted)} partings, {sum(parted)/1e6:.3f} ms: {run}")
    if code not in "01" or not size: print("  NOTE no verdicts:", rest[:2])
    if not all(same):
        bad += 1
        for p in ("base", "head"): print(p, read(p, "code"), read(p, "err")[-300:])
        a, b = (read(p, "json").decode().splitlines() for p in ("base", "head"))
        for i, (x, y) in enumerate(zip(a, b)):
            if x != y: print("first line that differs", i, x[:400], "|", y[:400]); break
print(f"TOTAL {len(runs)} runs, {bad} differ, {total} partings, {time:.3f} ms")
sys.exit(bad > 0 or not runs)
