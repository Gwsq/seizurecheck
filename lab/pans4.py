# pans4.py: wide pans over steady stripes shaded along a triangle, single ones or small groups, near one to three periods a frame.
import random
r=random.Random(4077); out=["none@25 pass tri 83 20 40 3 6 203 19","none@30 pass tri 83 20 40 3 6 203 19","none@25 pass tri 77 20 40 3 6 203 19","none@25 pass tri 123 28 40 1 60 228 24","none@25 pass tri 123 20 40 1 60 228 24"]
while len(out)<960:
    p=r.randrange(16,45); w=p//2 if r.random()<.4 else round(p*r.uniform(.35,.7))
    if w<7: continue
    v=round(p*r.choice((1,2,3))+r.choice((-1,1))*r.uniform(1.5,4.5),r.choice((0,1))); f=r.choice((24,25,30,50,60)); hi=r.choice((255,240,225,205))
    g,c=(1,r.choice((20,30,40,60,90))) if r.random()<.6 else (r.choice((2,3,4,5,6)),r.choice((4,6,8,12)))
    out.append(f"{'x264-18' if r.random()<.15 else 'none'}@{f} pass tri {v} {w} {p} {g} {c} {hi} {r.choice((19,24,30,40,60))}")
print("\n".join(out))
