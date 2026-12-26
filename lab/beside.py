# beside.py: pulses of stripes that slide two to three pixels a frame beside steady stripes, each lossless and at CRF 18 and 23.
import random
r=random.Random(5077); cs=[]
while len(cs)<320:
    f=r.choice((15,24,25,30,50,60)); p=r.randrange(16,31); w=p//2 if r.random()<.4 else round(p*r.uniform(.4,.7))
    if w<7 or p-w<5: continue
    s=r.choice((2,2.1,2.2,2.3,2.4,2.5,2.6,2.7,2.8,2.9,3)); low=r.choice((195,195,180,160,210)); half=max(3,f//2)
    cycle=r.randrange(max(4,half//2),half+1); shape=r.random()<.5; dip=r.randrange(1,max(2,cycle//2))+(1 if shape else 0)
    if shape and 2*dip>cycle: dip=cycle//2
    steady=r.choice((low,low,low,255,(low+255)//2)); every=r.choice((0,0,8,14)); width=r.choice((1,2,3))
    cs.append((f,f"beside {s} {w} {p} {low} {cycle} {dip} {int(shape)} {steady} {width} {every}"))
cs[0]=(15,"beside 2.2 14 20 195 12 2 0 195 2 0"); cs[1]=(15,"beside 2.2 10 20 195 12 2 0 195 2 0")
for f,c in cs:
    for e in ("none","x264-18","x264-23"): print(f"{e}@{f} fail {c}")
