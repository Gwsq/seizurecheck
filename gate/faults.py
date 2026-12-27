"""faults.py PROGRAM PERF_SCRIPT PERIOD EVENT: sums samples by the place in our own code (innermost inline frame of a crate of the
workspace) and by the function that touched the memory. Input: `perf script -F ip,event --show-mmap-events --no-inline`."""
import collections,re,subprocess,sys
prog,script,period,what=sys.argv[1],sys.argv[2],int(sys.argv[3]),sys.argv[4]
segs=[]
for l in subprocess.run(['readelf','-lW',prog],capture_output=True,text=True).stdout.splitlines():
    f=l.split()
    if f and f[0]=='LOAD' and 'E' in ''.join(f[6:-1]): segs.append((int(f[1],16),int(f[2],16),int(f[4],16)))
off,vaddr,size=segs[0]; base=None; stacks=collections.Counter(); cur=[]; other=collections.Counter()
def end():
    global cur
    if cur: stacks[tuple(cur[:14])]+=1
    cur=[]
for l in open(script,errors='replace'):
    if 'PERF_RECORD_MMAP' in l:
        m=re.search(r'\[(0x[0-9a-f]+)\((0x[0-9a-f]+)\) @ (0x[0-9a-f]+|0) .*r-xp (\S+)',l)
        if m and m[4].endswith(prog.split('/')[-1]) and base is None: base=int(m[1],16)-int(m[3],16)
        continue
    s=l.strip()
    if not s: end(); continue
    m=re.match(r'^([0-9a-f]{4,16})(\s|$)',s)
    if m: cur.append(int(m[1],16))
end()
def rel(a): return a-base-off+vaddr
inside=lambda a: base is not None and vaddr<=rel(a)<vaddr+size
addr={}
for st in stacks:
    for i,a in enumerate(st):
        if inside(a): addr[a]=rel(a)-(1 if i else 0)
todo=sorted(set(addr.values()))
out=subprocess.run(['llvm-addr2line' if subprocess.run(['which','llvm-addr2line'],capture_output=True).returncode==0 else 'addr2line','-a','-C','-f','-i','-e',prog],input='\n'.join(hex(a) for a in todo),capture_output=True,text=True).stdout.splitlines()
info={}; k=None; i=0
while i<len(out):
    if re.match(r'^0x[0-9a-f]+$',out[i]): k=int(out[i],16); info[k]=[]; i+=1; continue
    info[k].append((out[i],out[i+1] if i+1<len(out) else '?')); i+=2
short=lambda f: re.sub(r'<[^<>]*>','',re.sub(r'<[^<>]*>','',f))[-70:]
site=collections.Counter(); pair=collections.Counter(); touch=collections.Counter(); chain=collections.Counter(); total=0
for st,n in stacks.items():
    total+=n; fr=[x for a in st if a in addr for x in info.get(addr[a],[])]
    ours=[(f,p) for f,p in fr if re.search(r'crates/seizurecheck-',p)]
    t=short(fr[0][0]) if fr else 'outside the program'; touch[t]+=n
    where=lambda x: re.sub(r'.*crates/seizurecheck-','',x[1]).split(' ')[0]
    if ours: site[where(ours[0])+'  '+short(ours[0][0])]+=n; chain[' < '.join(where(x) for x in ours[:4])]+=n
    else: site['not our code: '+t]+=n
print(f'{what} total {total*period} ({total} samples, base {base})')
for name,c,m in (('SITE',site,60),('TOUCH',touch,20),('CHAIN',chain,60)):
    for k,n in c.most_common(m): print(f'{what} {name} {100*n/total:5.1f}% {n*period:9d} {k}')
