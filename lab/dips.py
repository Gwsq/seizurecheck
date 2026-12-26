# dips.py: short dips that start and end between two larger moves of 2 to 3 pixels a frame, beside steady stripes, lossless and at CRF 18 and 23.
import math,random
r=random.Random(6077); seen=set()
while len(seen)<204:
    s=r.choice((2.1,2.2,2.2,2.3,2.4,2.5)); f=r.choice((15,24,25,30,60)); p=r.randrange(16,31); w=p//2 if r.random()<.35 else round(p*r.uniform(.4,.7))
    if w<7 or p-w<5: continue
    moves=[t for t in range(1,41) if math.floor(s*t+1e-9)-math.floor(s*(t-1)+1e-9)==3]; every=round(1/(s-2)); d=r.randrange(1,4)
    if d+2>max(b-a for a,b in zip(moves,moves[1:])): continue
    gap=next((a for a,b in zip(moves,moves[1:]) if b-a>=d+2)); phase=gap+r.randrange(1,max(2,every-d))
    half=max(4,f//2-1); cycle=r.choice([c for c in range(d+2,half+1)] if s in (2.3,2.4) else [c for c in range(every,half+1,every) if c>d+1] or [every])
    low=r.choice((195,195,180,160,210)); steady=r.choice((low,low,low,(low+255)//2)); width=r.choice((1,2,3)); group=r.choice((0,0,8,14))
    seen.add((f,f"beside {s} {w} {p} {low} {cycle} {d} 0 {steady} {width} {group} {phase}"))
for f,c in sorted(seen):
    for e in ("none","x264-18","x264-23"): print(f"{e}@{f} fail {c}")
