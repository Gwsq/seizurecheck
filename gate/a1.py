"""a1.py PROGRAM OUT...: how many small allocations have their first own line in batch_all6.rs or moving_count.rs, and by place."""
import collections,re,subprocess,sys
prog=sys.argv[1]
seg=[f for f in (l.split() for l in subprocess.run(['readelf','-lW',prog],capture_output=True,text=True).stdout.splitlines()) if f and f[0]=='LOAD' and 'E' in ''.join(f[6:-1])][0]
off,va=int(seg[1],16),int(seg[2],16); rows=[]
for path in sys.argv[2:]:
    base=None
    for l in open(path):
        f=l.split()
        if f[0]=='MAP' and base is None: base=int(f[1].split('-')[0],16)-int(f[3],16)
        if f[0]=='A': rows.append((int(f[1]),int(f[2]),[int(x,16)-base-off+va-1 for x in f[3:] if x!='0']))
todo=sorted({a for r in rows for a in r[2] if 0<a<1<<32}); info={}; k=None
out=subprocess.run(['addr2line','-a','-C','-f','-i','-e',prog],input='\n'.join(map(hex,todo)),capture_output=True,text=True).stdout.splitlines(); i=0
while i<len(out):
    if re.match(r'^0x[0-9a-f]+$',out[i]): k=int(out[i],16); info[k]=[]; i+=1
    else: info[k].append(out[i+1]); i+=2
T=[0,0]; by=collections.defaultdict(lambda:[0,0]); fil=collections.Counter()
for c,b,st in rows:
    if b/c>=131052: continue
    w=[re.sub(r'.*crates/seizurecheck-','',p).split(' ')[0].replace('/src/',':') for a in st for p in info.get(a,[]) if 'crates/seizurecheck-' in p and 'allocator.rs' not in p]
    T[0]+=c; T[1]+=b
    if not w: continue
    f=w[0].split(':')[1]; fil[f]+=c
    if any(n in f for n in ('batch_all6','moving_count')): by[' < '.join(w[:3])][0]+=c; by[' < '.join(w[:3])][1]+=b
print('small',f'{T[0]:,}',f'{T[1]/1e9:.1f} GB; A1 places',f'{sum(v[0] for v in by.values()):,}',f'{sum(v[1] for v in by.values())/1e9:.1f} GB')
print('by file',[(f,f'{100*c/T[0]:.1f}%') for f,c in fil.most_common(12)])
for k,(c,b) in sorted(by.items(),key=lambda e:-e[1][0])[:25]: print(f'{100*c/T[0]:5.1f}% {c:11,} {b/c:8.0f} B  {k}')
