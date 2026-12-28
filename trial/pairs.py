# pairs.py CLIP THREADS ROUNDS PROGRAM...: whole checks, the programs in every order in turn
import sys,os,subprocess,time,hashlib,itertools,statistics as st
c,t,n=sys.argv[1],sys.argv[2],int(sys.argv[3]); ps=sys.argv[4:]; rows=[]
def run(v):
    a=time.perf_counter(); p=subprocess.Popen(['./bin/'+v,'--threads',t,'--memory','12GB','--json','r.json',c],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    _,s,u=os.wait4(p.pid,0); return time.perf_counter()-a,u.ru_utime+u.ru_stime,u.ru_utime,os.waitstatus_to_exitcode(s),hashlib.sha256(open('r.json','rb').read()).hexdigest()[:12]
for v in ps: run(v)
orders=list(itertools.permutations(ps)); orders=[orders[i] for i in (0,5,2,3,4,1)] if len(orders)==6 else orders
for r in range(n):
    d={v:run(v) for v in orders[r%len(orders)]}; rows.append(d)
for i,k in((0,'elapsed'),(1,'processor'),(2,'user')):
    for a,b in(*zip(ps,ps[1:]),(ps[0],ps[-1])):
        d=[100*(x[b][i]/x[a][i]-1) for x in rows]
        print('RESULT',c,t,'thr',k,a,'->',b,f"{st.mean(x[a][i] for x in rows):.2f} s {st.mean(d):+.2f}% +- {st.stdev(d)/len(d)**.5:.2f}",[round(x,1) for x in d],flush=True)
print('RESULT',c,t,'thr reports',{v:sorted({(x[v][3],x[v][4]) for x in rows}) for v in ps})
