import sys,math
# case arguments: kind H N params... ; writes rgb24 1920xH
kind,H,N=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); a=[float(v) for v in sys.argv[4:]]
def tri(t): t=int(t)%10; return min(t,10-t)
def box(u,period,light,blur):
    # share of [u-blur/2,u+blur/2] covered by light stripes [0,light) of the period
    def F(v): q=math.floor(v/period); r=v-q*period; return q*light+min(r,light)
    return (F(u+blur/2)-F(u-blur/2))/blur
import random
rnd=random.Random(7); levels=[rnd.uniform(-1,1) for _ in range(4096)]
for t in range(N):
    row=bytearray()
    for x in range(1920):
        if not 100<=x<(760 if kind=='beside' else 1820 if kind=='tri' else 1000 if kind=='group' else 688): v=128
        elif kind=='pulse':    # shift light second depth pair
            shift,light,second,depth,pair=a; at=(x-shift*t)%(2*pair)
            v=255-depth*tri(t)/5 if at%pair<(light if at<pair else second) else 20
        elif kind=='dark':     # dark stripes pulse: shift dark pair
            shift,dark,pair=a; v=20+100*tri(t)/5 if (x-shift*t)%pair<dark else 255
        elif kind=='alias':    # steady stripes of levels along a triangle of `cycle` stripes: speed light pair depth cycle
            speed,light,pair,depth,cycle=a; u=x-speed*t; k=(u//pair)%cycle
            v=255-depth*min(k,cycle-k)/(cycle/2) if u%pair<light else 20
        elif kind=='group':    # steady stripes in groups of equal ones: speed light pair group low
            speed,light,pair,group,low=a; u=x-math.floor(speed*t+1e-9); k=(u//pair)//group%2
            v=(low if k else 255) if u%pair<light else 20
        elif kind=='tri':      # steady groups of equal stripes along a triangle: speed light pair group cycle high depth
            speed,light,pair,group,cycle,high,depth=a; u=x-math.floor(speed*t+1e-9); j=(u//pair)//group%cycle
            v=high-depth*min(j,cycle-j)/(cycle/2) if u%pair<light else 20
        elif kind=='beside':   # a pulse beside steady stripes: speed light pair low cycle dip shape steady width every
            # low: code at the bottom of the pulse; cycle and dip in frames; shape 0 square, 1 triangle; steady: code of the steady stripes
            # width: steady stripes on each side (every 0) or in each group of `every` stripes
            speed,light,pair,low,cycle,dip,shape,steady,width,every,phase=(a+[0])[:11]; u=x-math.floor(speed*t+1e-9); k=u//pair
            i=(t-phase)%cycle; d=(1 if i<dip else 0) if shape==0 else (min(i,2*dip-i)/dip if i<2*dip else 0)
            first,last=-(-(100-math.floor(speed*t+1e-9))//pair),(760-math.floor(speed*t+1e-9))//pair-1
            still=(k%every<width) if every else (k<first+width or k>last-width)
            v=(steady if still else 255-(255-low)*d) if u%pair<light else 20
        elif kind=='random':   # steady stripes of random levels: speed light pair depth
            speed,light,pair,depth=a; u=x-speed*t; k=int(u//pair)
            v=255-depth*(levels[k%4096]+1)/2 if u%pair<light else 20
        elif kind=='soft':     # soft edges: speed light pair blur high low
            speed,light,pair,blur,hi,lo=a; v=lo+(hi-lo)*box(x+.5-speed*t,pair,light,blur)
        elif kind=='sine':     # speed pair high low
            speed,pair,hi,lo=a; v=lo+(hi-lo)*(1-math.cos(2*math.pi*(x+.5-speed*t)/pair))/2
        elif kind=='half':     # only half the patch pulses
            shift,=a; at=(x-shift*t)%20; v=(255-60*tri(t)/5 if x<394 else 255) if at<10 else 20
        elif kind=='opposite': # neighbours pulse half a cycle apart
            shift,=a; at=(x-shift*t)%40; d=60*tri(t)/5; v=(255-d if at<20 else 195+d) if at%20<10 else 20
        elif kind=='step':     # one step
            shift,=a; v=(255 if t<20 else 195) if (x-shift*t)%20<10 else 20
        v=int(v+.5); row+=bytes((v,v,v))
    sys.stdout.buffer.write(bytes(row)*H)
