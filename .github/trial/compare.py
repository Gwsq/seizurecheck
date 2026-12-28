import base64, difflib, hashlib, json, os, re, subprocess, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
def run(state, path, threads, out):
    r = subprocess.run([f'programs/{state}', path, '--threads', str(threads), '--memory', '12GB', '--json', out + '.json', '--html', out + '.html'], capture_output=True, text=True, errors='replace')
    read = lambda e: open(out + e, encoding='utf-8', errors='replace').read() if os.path.exists(out + e) else ''
    clean = lambda t: t.replace(out, 'REPORT')
    html = re.sub(r'data:([a-z/+-]+);base64,([A-Za-z0-9+/=]+)', lambda m: f'data:{m[1]}:{hashlib.sha256(m[2].encode()).hexdigest()[:12]}', clean(read('.html')))
    return r.returncode, clean(r.stdout + r.stderr), clean(read('.json')), html
def pieces(t): return re.sub(r'(<(?!/))', r'\n\1', t).split('\n')
def compare(path):
    lines = []; name = os.path.basename(path)
    with tempfile.TemporaryDirectory() as d:
        old, new = (run(s, path, 4, f'{d}/{s}') for s in ('OLD', 'NEW'))
        others = {'1 thread': run('NEW', path, 1, f'{d}/N1'), '24 threads': run('NEW', path, 24, f'{d}/N24'), '20 threads': run('NEW', path, 20, f'{d}/N20'), '8 threads': run('NEW', path, 8, f'{d}/N8')}
    for what, a, b in zip(('exit', 'text', 'json', 'html'), old, new):
        if a == b: continue
        a, b = (str(a), str(b)) if what == 'exit' else (a, b)
        split = pieces if what == 'html' else str.splitlines
        diff = [x for x in difflib.unified_diff(split(a), split(b), lineterm='', n=0) if not x.startswith(('---', '+++', '@@'))]
        lines.append(f'DIFFERS {what} {name} ({len(diff)} pieces)'); lines += [f'    {x[:420]}' for x in diff[:40]]
    for how, other in others.items():
        for what, a, b in zip(('exit', 'text', 'json', 'html'), old, other):
            if a != b: lines.append(f'DIFFERS {what} {name} with {how}')
    return lines or [f'same exit {new[0]} html {"yes" if new[3] else "no"}']
from collections import Counter
count = Counter()
with ThreadPoolExecutor(int(sys.argv[1])) as pool:
    for lines in pool.map(compare, open('list').read().split('\n')[:-1]):
        if lines[0].startswith('same'): count[lines[0]] += 1
        else:
            count['with a difference'] += 1; print('\n'.join('RESULT ' + l for l in lines), flush=True)
for k, v in sorted(count.items()): print('RESULT total', v, k)
