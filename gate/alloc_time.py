"""alloc_time.py PROGRAM PERF_SCRIPT: share of the processor time spent in the allocator, and of that by the first line of our own that asked.
Input: `perf script -F ip,sym --show-mmap-events --no-inline` of a cpu-clock recording."""
import collections,re,subprocess,sys
prog,script=sys.argv[1:3]
segs=[f for f in (l.split() for l in subprocess.run(['readelf','-lW',prog],capture_output=True,text=True).stdout.splitlines()) if f and f[0]=='LOAD' and 'E' in ''.join(f[6:-1])]
off,va,size=int(segs[0][1],16),int(segs[0][2],16),int(segs[0][4],16); base=None; st=[]; cur=[]
for l in open(script,errors='replace'):
    if 'PERF_RECORD_MMAP' in l:
        m=re.search(r'\[(0x[0-9a-f]+)\((0x[0-9a-f]+)\) @ (0x[0-9a-f]+|0) .*r-xp (\S+)',l)
        if m and m[4].endswith(prog.split('/')[-1]) and base is None: base=int(m[1],16)-int(m[3],16)
        continue
    m=re.match(r'^\s*([0-9a-f]{4,16})\s*(.*)$',l)
    if m: cur.append((int(m[1],16),m[2]))
    elif not l.strip() and cur: st.append(cur); cur=[]
if cur: st.append(cur)
rel=lambda a:a-base-off+va
inside=lambda a: base is not None and va<=rel(a)<va+size
want={rel(a)-(1 if i else 0) for s in st for i,(a,_) in enumerate(s) if inside(a)}
info={}; k=None; todo=sorted(want)
out=subprocess.run(['llvm-addr2line','-a','-C','-f','-i','-e',prog],input='\n'.join(map(hex,todo)),capture_output=True,text=True).stdout.splitlines(); i=0
while i<len(out):
    if re.match(r'^0x[0-9a-f]+$',out[i]): k=int(out[i],16); info[k]=[]; i+=1
    else: info[k].append((out[i],out[i+1])); i+=2
N=len(st); own=collections.Counter(); leaf=collections.Counter(); place=collections.Counter(); A=collections.Counter(); init=collections.Counter()
MI=re.compile(r'\b_?mi_|mimalloc|__rust_(alloc|dealloc|realloc)|__rustc|__rdl_|__rg_')
for s in st:
    names=[n for _,n in s]; user=[(a,n) for a,n in s if inside(a)]
    lf=names[0].split('+')[0][:60]; leaf[lf]+=1
    kernel=not inside(s[0][0])
    fr=[x for i,(a,_) in enumerate(s) if inside(a) for x in info.get(rel(a)-(1 if i else 0),[])]
    ours=[re.sub(r'.*crates/seizurecheck-','',p).split(' ')[0].replace('/src/',':') for f,p in fr if 'crates/seizurecheck-' in p and 'allocator.rs' not in p]
    first=user[0][1] if user else ''; mifr=any(MI.search(f) or 'mimalloc' in p for f,p in fr[:2])
    a1=bool(ours) and any(n in ours[0] for n in ('batch_all6','moving_count'))
    kind=None
    if MI.search(first) or mifr: kind='kernel in the allocator' if kernel else 'allocator'
    elif re.search(r'mem(set|cpy|move)',names[0]) and any(MI.search(n) for n in names[1:3]): kind='zeros in the allocator'
    if kind:
        A[kind]+=1; own['A1' if a1 else 'other']+=1; place[ours[0] if ours else 'none of ours']+=1
    elif kernel: A['kernel elsewhere']+=1
    if a1 and re.search(r'mem(set|cpy|move)',names[0]) and not kind: init[ours[0]]+=1
print(f'ALL {N} samples; '+', '.join(f'{k} {100*v/N:.2f}%' for k,v in A.most_common()))
al=sum(own.values()); print(f'ALLOCATOR {100*al/N:.2f}% of the time, of that asked for by A1 places {100*own["A1"]/max(al,1):.1f}%')
print(f'FILL memset/memcpy at A1 places outside the allocator {100*sum(init.values())/N:.2f}%:',[(p,round(100*v/N,2)) for p,v in init.most_common(8)])
for p,v in place.most_common(25): print(f'AT {100*v/N:5.2f}%  {p}')
for p,v in leaf.most_common(40): print(f'LEAF {100*v/N:5.2f}%  {p}')
