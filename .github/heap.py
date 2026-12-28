"""heap.py PROGRAM DUMP [WINDOW]: names the sites of a heap dump and adds up those with the same seizurecheck frames."""
import re, subprocess, sys
from collections import defaultdict
prog, dump = sys.argv[1:3]
sites, windows, cur, base, secs = {}, [], None, 0, []
for l in open(dump):
    f = l.split()
    if f[0] == "BASE": base = int(f[1], 16)
    elif f[0] == "S": secs.append(tuple(map(int, f[1:])))
    elif f[0] == "I": sites[int(f[1])] = [int(x, 16) - base - 1 for x in f[2:]]
    elif f[0] == "P": cur = (int(f[1]), int(f[2]), {}); windows.append(cur)
    elif f[0] == "A": cur[2][int(f[1])] = tuple(map(int, f[2:]))
ips = sorted({i for s in sites.values() for i in s if i > 0})
out = subprocess.run(["addr2line", "-e", prog, "-f", "-i", "-C", "-a"], input="\n".join(map(hex, ips)), capture_output=True, text=True).stdout.splitlines()
names, key = defaultdict(list), None
i = 0
while i < len(out):
    if out[i].startswith("0x"): key = int(out[i], 16); i += 1; continue
    fn, loc = out[i], out[i + 1]; i += 2
    m = re.search(r"(crates/seizurecheck-\w+/src/.*?:\d+)", loc)
    if m and "heap.rs" not in loc: names[key].append(m[1].replace("crates/seizurecheck-", "").replace("/src/", "/"))
label = {}
for s, ii in sites.items():
    seen = [n for x in ii for n in names.get(x, [])]
    label[s] = " < ".join(seen[:5]) or "(no frame of ours)"
print("seconds total small rss | pictures in decoder queue, analysis queue, stripe search, window | waited ms: decoder for room, feeder for pictures, feeder for room, analysis for pictures, analysis for stripes, decoder at the gate | pictures alive, working planes alive, times back to dense"); print("\n".join(" ".join(map(str, s)) for s in secs[:: max(1, len(secs) // 40)]))
pick = windows if len(sys.argv) < 4 else [windows[int(sys.argv[3])]]
for t, peak, a in pick:
    g = defaultdict(lambda: [0, 0, 0])
    for s, (b, c, m) in a.items():
        e = g[label[s]]; e[0] += b; e[1] += c; e[2] += m
    print(f"\n== until {t} s, highest total {peak / 2**20:.0f} MiB, mean {sum(e[2] for e in g.values()) / 2**20:.0f} MiB")
    for k, (b, c, m) in sorted(g.items(), key=lambda x: -max(x[1][0], x[1][2]))[:90]:
        print(f"{b / 2**20:8.1f} MiB {c:5d} blocks, mean {m / 2**20:7.1f} | {k}")
