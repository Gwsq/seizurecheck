# shapes.py list | shapes.py <shape> <index>: three shapes of pulse that the look for an earlier level may lose, found in the last review of issue 1077.
#   middle: stripes slide at a middle level, then stop or go on, and pulse around that level
#   soft:   stripes slide beside steady ones, dip, and come back over one to three frames or sink slowly between two dips
#   twice:  a dip beside steady stripes that slide, with each picture shown two or three times
# Writes RGB of 1920x1080, stripes on columns 100 to 759 (34.4% of the frame), dark stripes at code 20. Levels in cd/m2 at a white of 200.
import math,random,sys
N=60
def code(cd): v=(cd/200)**(1/2.4)*1.055-.055; return max(0,min(255,round(255*v)))
def make(shape,i):
    r=random.Random(f'{shape} {i}')
    while True:
        p=r.randrange(16,29); w=round(p*r.uniform(.35,.7))
        if w>=7 and p-w>=5: break
    s=r.choice((2.1,2.2,2.3,2.4,2.5,2.7,3,3,3.5,4))
    if shape=='middle':
        fps=r.choice((24,25,30,50,60)); mid=r.uniform(90,170); depth=r.uniform(22,70); hold=r.randrange(3,max(5,fps//2)); half=r.randrange(1,max(2,fps//5)+1); go=r.random()<.5; wave=r.random()<.5
        if i==0: fps,p,w,s,mid,depth,hold,half,go,wave=30,20,7,3,127,33,4,2,False,False
        if i==1: fps,p,w,s,mid,depth,hold,half,go,wave=30,20,14,2.2,127,33,6,1,True,False
        def lv(t,k):
            if t<hold: return mid
            a=math.sin(math.pi*(t-hold+.5)/half) if wave else 1-2*((t-hold)//half%2); return min(200,mid+depth/2*a)
        off=lambda t:math.floor(s*(t if go else min(t,hold))+1e-9)
        return fps,p,w,off,lv,1,f'{s} px, {w} of {p}, {mid:.0f} for {hold} frames, then +-{depth/2:.0f} cd/m2, {half} frames each way, {"slides on" if go else "stops"}, {"sine" if wave else "square"}'
    fps=r.choice((15,24,25,30)) if shape=='twice' else r.choice((15,24,25,30,50,60)); hi=r.choice((200,200,180,150)); low=hi-r.uniform(25,90); cycle=r.randrange(max(4,fps//3),fps//2+3); dip=r.randrange(1,max(2,cycle//3)+1); every=r.choice((0,8,14)); wide=r.choice((1,2,3))
    steady=r.choice((low,low,(low+hi)/2)); back=r.choice(('ramp1','ramp2','ramp3','sinks')) if shape=='soft' else 'square'; dup=r.choice((2,2,3)) if shape=='twice' else 1; part=r.uniform(.6,.97); phase=r.randrange(cycle)
    if i==0: fps,p,w,s,hi,low,steady,cycle,dip,every,wide,back,part=15,20,14,2.2,200,109,109,12,2,8,1,'ramp1' if shape=='soft' else 'square',.96; phase=0
    if i==0 and shape=='twice': cycle,dip,dup,phase=20,1,2,19
    def lv(t,k):
        first=-(-(100-off(t))//p); last=(760-off(t))//p-1
        if (k%every<wide) if every else (k<first+wide or k>last-wide): return steady
        c=(t+phase)%cycle
        if c<dip: return low
        if back[:4]=='ramp':
            n=int(back[4]); return hi-(hi-low)*(1-part)*(n-(c-dip))/n if c-dip<n else hi
        return hi-(c-dip)*2 if back=='sinks' else hi
    off=lambda t:math.floor(s*t+1e-9)
    return fps*dup,p,w,off,lv,dup,f'{s} px, {w} of {p}, {hi:.0f} to {low:.0f} cd/m2 for {dip} of {cycle} pictures, {back}, steady {steady:.0f} {wide} of {every or "each side"}, shown {dup}x'
if sys.argv[1]=='list':
    for shape in('middle','soft','twice'):
        for i in range(N):
            for e in('none','x264-18','x264-23'): print(e,shape,i,make(shape,i)[0])
    sys.exit()
fps,p,w,off,lv,dup,text=make(sys.argv[1],int(sys.argv[2]))
if len(sys.argv)>3: print(text); sys.exit()
for t in range(max(40,round(1.6*fps/dup))):
    row=bytearray()
    for x in range(1920):
        u=x-off(t); v=128 if not 100<=x<760 else code(lv(t,u//p)) if u%p<w else 20; row+=bytes((v,v,v))
    for _ in range(dup): sys.stdout.buffer.write(row*1080)
