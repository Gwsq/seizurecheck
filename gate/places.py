"""places.py PROGRAM OUT...: bytes and number of the allocations by place in our own code. OUT comes from SC_ALLOC_OUT.
Large blocks (131,052 bytes and more) are mapped anew each time by musl, so their bytes / 4096 are the page faults they can cause."""
import collections,re,subprocess,sys
prog=sys.argv[1]
seg=[f for f in (l.split() for l in subprocess.run(['readelf','-lW',prog],capture_output=True,text=True).stdout.splitlines()) if f and f[0]=='LOAD' and 'E' in ''.join(f[6:-1])][0]
off,va=int(seg[1],16),int(seg[2],16); rows=[]
for path in sys.argv[2:]:
    base=None
    for l in open(path):
        f=l.split()
        if f[0]=='MAP' and base is None: base=int(f[1].split('-')[0],16)-int(f[3],16)
        if f[0]=='LOST' and f[1]!='0': print('lost',f[1],path)
        if f[0]=='A': rows.append((int(f[1]),int(f[2]),[int(x,16)-base-off+va-1 for x in f[3:] if x!='0']))
todo=sorted({a for r in rows for a in r[2] if 0<a<1<<32}); info={}; k=None
out=subprocess.run(['addr2line','-a','-C','-f','-i','-e',prog],input='\n'.join(map(hex,todo)),capture_output=True,text=True).stdout.splitlines(); i=0
while i<len(out):
    if re.match(r'^0x[0-9a-f]+$',out[i]): k=int(out[i],16); info[k]=[]; i+=1
    else: info[k].append((out[i],out[i+1])); i+=2
name=lambda f: re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',f)))[-46:]
for what,pick in (('LARGE',lambda c,b:b/c>=131052),('SMALL',lambda c,b:b/c<131052)):
    t=collections.defaultdict(lambda:[0,0,collections.Counter()]); C=B=0
    for c,b,st in rows:
        if not pick(c,b): continue
        fr=[x for a in st for x in info.get(a,[]) if 'crates/seizurecheck-' in x[1]]
        w=[re.sub(r'.*crates/seizurecheck-','',p).split(' ')[0].replace('/src/',':') for _,p in fr if 'allocator.rs' not in p]
        n=[name(f) for f,p in fr if 'allocator.rs' not in p]
        key=(' < '.join(w[:3]),n[0]) if w else ('not our code','')
        t[key][0]+=c; t[key][1]+=b; t[key][2][b//c]+=b; C+=c; B+=b
    print(f'{what}: {C:,} allocations, {B/1e9:.1f} GB' + (f', {B/4096/1e6:.2f} million pages' if what=='LARGE' else ''))
    for key,(c,b,s) in sorted(t.items(),key=lambda e:-(e[1][1] if what=='LARGE' else e[1][0]))[:int(45 if what=='LARGE' else 25)]:
        print(f'  {100*(b/B if what=="LARGE" else c/C):5.1f}% {b/1e9:7.2f} GB {c:9,} x {b/c/1e3:8.1f} kB  {key[1]}  {key[0]}  [{", ".join(f"{x:,}" for x,_ in s.most_common(3))}]')
