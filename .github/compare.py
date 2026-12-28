import glob, json, os, re
from collections import Counter, defaultdict
from jsonschema import Draft202012Validator as V
old_s=json.load(open('/tmp/old.schema.json')); new_s=json.load(open('crates/seizurecheck-report/schema/report.schema.json'))
def load(w,n):
    p=f'/tmp/r/{w}/{n}.json'
    try: return json.load(open(p))
    except Exception: return None
def flat(x,p=''):
    if isinstance(x,dict):
        yield p,'object'
        for k,v in x.items(): yield from flat(v,f'{p}.{k}')
    elif isinstance(x,list):
        yield p,'array'
        for v in x: yield from flat(v,p+'[]')
    else: yield p,x
kind=lambda v: 'null' if v is None else 'bool' if isinstance(v,bool) else 'number' if isinstance(v,(int,float)) else v if v in('object','array') else 'string'
names=sorted(os.path.basename(f)[:-5] for f in glob.glob('/tmp/r/old/*.code'))
codes=Counter(); keys={'old':defaultdict(set),'new':defaultdict(set)}; diff=Counter(); eg={}; bad_old=Counter(); bad_new=Counter(); both=0; vals={'old':defaultdict(set),'new':defaultdict(set)}
vo,vn=V(old_s),V(new_s)
def problems(v,r):
    r=dict(r); r['schema_version']=v.schema['properties']['schema_version']['const']
    for e in v.iter_errors(r):
        yield re.sub(r'\d+','N','/'.join(map(str,e.absolute_path)))+' = '+str(e.instance)[:60]
for n in names:
    c=tuple(open(f'/tmp/r/{w}/{n}.code').read().strip() for w in('old','new')); codes[c]+=1
    r={w:load(w,n) for w in('old','new')}
    for w in r:
        if r[w]:
            for p,v in flat(r[w]):
                keys[w][p].add(kind(v))
                if isinstance(v,str) and re.fullmatch(r'[a-z0-9_]+',v) : vals[w][p].add(v)
    if r['old']:
        for m in problems(vn,r['old']): bad_old[m]+=1
        for m in problems(vo,r['old']): bad_old['CONTROL '+m]+=1
    if r['new']:
        for m in problems(vo,r['new']): bad_new[m]+=1
        for m in problems(vn,r['new']): bad_new['CONTROL '+m]+=1
    if r['old'] and r['new']:
        both+=1
        f={w:defaultdict(list) for w in r}
        for w in r:
            for p,v in flat(r[w]): f[w][p].append(v)
        for p in f['old'].keys()|f['new'].keys():
            if f['old'].get(p)!=f['new'].get(p): diff[p]+=1; eg.setdefault(p,(n,str(f['old'].get(p))[:110],str(f['new'].get(p))[:110]))
print('files',len(names),'both reports',both); print('exit codes old,new',dict(codes))
print('\nreports of 0.7.1 refused by the new schema:',dict(bad_old)); print('\nreports of this commit refused by the schema of 0.7.1:',dict(bad_new))
print('\npaths only in old:',sorted(keys['old'].keys()-keys['new'].keys())); print('paths only in new:',sorted(keys['new'].keys()-keys['old'].keys()))
print('types that differ:',[(p,sorted(keys['old'][p]),sorted(keys['new'][p])) for p in sorted(keys['old'].keys()&keys['new'].keys()) if keys['old'][p]!=keys['new'][p]])
print('paths of the schema seen: ',len(keys['new']))
print('\nfixed values gone or new:'); 
for p in sorted(keys['old'].keys()|keys['new'].keys()):
    a,b=vals['old'][p],vals['new'][p]
    if a!=b: print(' ',p,'gone',sorted(a-b)[:8],'new',sorted(b-a)[:8])
print('\nvalues that differ in the same file:')
for p,k in diff.most_common(): print(f'  {k:4} {p}: {eg[p]}')
