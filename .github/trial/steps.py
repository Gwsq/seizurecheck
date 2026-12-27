"""Times the steps of the first pass, A B B A, on every clip of a list."""
import re, subprocess, sys, collections
N = ['prepare', 'refill, plan', 'shares', 'commit', 'batches', 'takes', 'new', 'take buffers', '-', '-', '-']
total = {'BASEP': collections.Counter(), 'NEWP': collections.Counter()}; rounds = collections.defaultdict(list); peak = collections.defaultdict(list)
for clip in open('list').read().split():
    for turn, state in enumerate(['BASEP', 'NEWP', 'NEWP', 'BASEP'] * int(sys.argv[1])):
        r = subprocess.run(['/usr/bin/time', '-f', 'PEAK %M', f'programs/{state}', clip, '--threads', '4', '--memory', '12GB'], capture_output=True, text=True, errors='replace')
        found = re.findall(r'PROBE \[(.*?)\]', r.stderr)
        if not found: print('RESULT', clip, state, 'no batch, exit', r.returncode); break
        peak[clip, state].append(int(re.search(r'PEAK (\d+)', r.stderr)[1]) // 1024)
        v = [int(x) for x in found[-1].split(', ')]
        total[state].update(dict(enumerate(v))); rounds[clip, state].append(v)
    else:
        b, n = ([sum(v[i] for v in rounds[clip, s]) / len(rounds[clip, s]) for i in range(11)] for s in ('BASEP', 'NEWP'))
        print('RESULT', clip.split('/')[-1], 'batches', b[4], *(f'{N[i]} {b[i]/b[4]/1e3:.1f} -> {n[i]/n[4]/1e3:.1f} us a batch;' for i in (0, 1, 2, 3, 7)), f'taken {b[5]:.0f} -> {n[5]:.0f}, new {b[6]:.0f} -> {n[6]:.0f}, peak MiB {peak[clip, "BASEP"]} -> {peak[clip, "NEWP"]}', 'commit runs', [round(v[3] / 1e6, 1) for v in rounds[clip, 'BASEP']], [round(v[3] / 1e6, 1) for v in rounds[clip, 'NEWP']], flush=True)
for i in (0, 1, 2, 3, 7): print('RESULT total', N[i], *(f'{s} {total[s][i]/1e6:.1f} ms' for s in total))
