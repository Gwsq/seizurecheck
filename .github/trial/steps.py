"""Times the steps of the first pass, A B B A, on every clip of a list."""
import re, subprocess, sys, collections
N = ['prepare', 'refill, plan', 'shares', 'commit', 'batches', 'takes', 'new', 'empty', 'full', 'held', 'back']
total = {'BASEP': collections.Counter(), 'NEWP': collections.Counter()}; rounds = collections.defaultdict(list)
for clip in open('list').read().split():
    for turn, state in enumerate(['BASEP', 'NEWP', 'NEWP', 'BASEP'] * int(sys.argv[1])):
        r = subprocess.run([f'programs/{state}', clip, '--threads', '4', '--memory', '12GB'], capture_output=True, text=True, errors='replace')
        found = re.findall(r'PROBE \[(.*?)\]', r.stderr)
        if not found: print('RESULT', clip, state, 'no batch, exit', r.returncode); break
        v = [int(x) for x in found[-1].split(', ')]
        total[state].update(dict(enumerate(v))); rounds[clip, state].append(v)
    else:
        b, n = ([sum(v[i] for v in rounds[clip, s]) / len(rounds[clip, s]) for i in range(11)] for s in ('BASEP', 'NEWP'))
        print('RESULT', clip.split('/')[-1], 'batches', b[4], *(f'{N[i]} {b[i]/b[4]/1e3:.1f} -> {n[i]/n[4]/1e3:.1f} us a batch;' for i in range(4)), 'buffers', dict(zip(N[5:], map(int, n[5:]))), 'commit runs', [round(v[3] / 1e6, 1) for v in rounds[clip, 'BASEP']], [round(v[3] / 1e6, 1) for v in rounds[clip, 'NEWP']], flush=True)
for i in range(4): print('RESULT total', N[i], *(f'{s} {total[s][i]/1e6:.1f} ms' for s in total))
