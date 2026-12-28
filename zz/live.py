#!/usr/bin/env python3
"""live.py PROGRAM OUT [N]: live MiB of each place, minute by minute, largest growth and largest mean first."""
import collections, re, subprocess, sys
prog, out = sys.argv[1:3]; N = int(sys.argv[3]) if len(sys.argv) > 3 else 45
base = None; sites = {}; minutes = []
for l in open(out):
    f = l.split()
    if f[0] == 'map':
        if base is None and f[-1].endswith('/' + prog.split('/')[-1]): base = int(f[1].split('-')[0], 16)
    elif f[0] == 'MINUTE': minutes.append((l.strip(), {}))
    elif f[0] == 'site': sites[int(f[1])] = [int(x, 16) for x in f[2:]]
    elif f[0] == 's': minutes[-1][1][int(f[1])] = tuple(map(int, f[2:]))
ips = sorted({i - base - 1 for s in sites.values() for i in s if i > base})
text = subprocess.run(['addr2line', '-aCfipe', prog], input='\n'.join(map(hex, ips)), capture_output=True, text=True).stdout
names = {}; cur = None
for l in text.splitlines():
    m = re.match(r'0x([0-9a-f]+): (.*)', l)
    if m: cur = int(m[1], 16); names[cur] = [m[2]]
    elif cur is not None: names[cur].append(l.replace('(inlined by)', '').strip())
def label(s):
    r = []; c = []
    for ip in sites[s]:
        for n in names.get(ip - base - 1, []):
            m = re.match(r'(.*) at (.*)', n)
            if not m: continue
            fn = re.sub(r'::h[0-9a-f]{16}', '', m[1]); where = m[2].split(' ')[0]
            if '/crates/' in where or 'crates/seizure' in where:
                w = re.sub(r'<[^<>]*>', '', re.sub(r'<[^<>]*>', '', fn)).replace('seizurecheck_', '')
                r.append('::'.join(w.split('::')[-2:])[-48:] + '@' + where.split('/src/')[-1])
            elif 'alloc' not in fn and 'core::' not in fn and 'std::' not in fn: c.append(fn[:40])
    return ' < '.join(r[:5]) or 'other: ' + ' < '.join(c[:5])
group = collections.defaultdict(list)
for s in sites: group[label(s)].append(s)
print('min   rss mean/max | live large mean | small mean | highest live | rss then | free in heap   (MiB)')
M = 2 ** 20
for n, (l, _) in enumerate(minutes):
    v = dict(zip(l.split()[2::2], l.split()[3::2])); g = lambda k: int(re.search(k + r' (\d+)', l)[1]) // M
    print(f"{n:3} {g('rss_mean'):6}/{g('rss_max'):<6} {g('big_mean'):8} {g('small_mean'):8} {g('most_live'):10} {g('with rss'):8} {g('heap_free'):8}   lost {re.search(r'lost (.*)', l)[1]}")
def row(w, k): return [sum(m[1].get(s, (0, 0, 0, 0))[k] for s in group[w]) / M for m in minutes]
def show(title, order, k):
    print('\n== ' + title)
    for w in order[:N]: print(' '.join(f'{x:5.0f}' for x in row(w, k)), ' ', w)
mean = {w: row(w, 0) for w in group}; n = max(1, len(minutes) // 4)
grow = lambda w: sum(mean[w][-n - 1:-1] or mean[w][-n:]) / n - sum(mean[w][:n]) / n
show('mean live MiB, by growth from the first to the last quarter', sorted(group, key=grow, reverse=True), 0)
show('mean live MiB, largest', sorted(group, key=lambda w: -sum(mean[w])), 0)
show('live MiB at the highest moment of each minute, largest', sorted(group, key=lambda w: -max(row(w, 2))), 2)
