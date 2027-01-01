"""Puts something round the ground of an open map: it follows the edge, rounds its steps off towards the solid, lays stretches along that line, turned as it runs, and fills what is left over of a
step. What is laid is told by a `Pieces` (cloisters.py, stacks.py and graves.py have one each): what it has for north, south and the sides, how wide that is, and what lies in the steps."""
import numpy as np
from scipy import ndimage as nd
A=np.array; RNG=np.random.default_rng
class Pieces:
    """of: what there is to choose from (names); wide: how long each is; much: how much more or less often one is taken; the numbers are metres"""
    seed=77; wide={}; much={}; slack=1.16; apart=15; reach=.9; behind=.14; beside=.27; longer=1.03; heaps=(.42,1.9); again=(); shared=True      # (shared: what lies to the south and at the sides counts as used, too)
    def begin(s,r): pass
    def north(s,r,c,m,L,solid,here): return []
    def side(s,kind,m,c): return []
    def turned(s,r,t): return round(float(np.degrees(np.arctan2(t[0],t[1])))+180*int(r.integers(2)),1)      # (of a wall one looks along)
    def moved(s,k,p,m): return p
    def after(s,r,k,p,t,m,w,scale,here): pass          # lights and candles before what has just been put to the north
    def heap(s,r,v,x,z): return None                   # (mesh, yaw, sx, sy, sz)
def outline(free,q,R=1.9,off=.28):        # the edge of the free ground with its steps rounded off towards the solid: loops of points in cells, the solid on their right; and what is left before them
    f=np.pad(free,90); d=nd.distance_transform_edt(~f)*q; big=d<R; C=nd.distance_transform_edt(big)*q>R-off; C|=f; step={}
    for (dj,di),(a,b) in {(0,1):((0,1),(1,1)),(0,-1):((1,0),(0,0)),(1,0):((1,1),(1,0)),(-1,0):((0,0),(0,1))}.items():
        for j,i in zip(*np.nonzero(C&~np.roll(C,(-dj,-di),(0,1)))): step.setdefault((j+a[0],i+a[1]),[]).append((j+b[0],i+b[1]))
    loops=[]
    while step:
        s=next(iter(step)); P=[s]; c=s
        while c in step:
            o=step[c]; n=o.pop()
            if not o: del step[c]
            P.append(n); c=n
            if c==s: break
        P=A(P[:-1],float)[:,::-1]-90
        if len(P)>24: loops.append(nd.gaussian_filter1d(P,11.,axis=0,mode='wrap'))
    return loops,(C&~f)[90:-90,90:-90],d[90:-90,90:-90]
def within(p,x,z): return sum((az>z)!=(bz>z) and x<(bx-ax)*(z-az)/(bz-az)+ax for (ax,az),(bx,bz) in zip(p,p[1:]+p[:1]))%2==1
def straight(P,t):                       # fewer points, none further off than t
    def go(i,j):
        a,b=P[i],P[j]; e=b-a; L=np.hypot(*e)+1e-9; d=np.abs((P[i+1:j]-a)@A([-e[1],e[0]])/L) if j>i+1 else A([])
        if not len(d) or d.max()<t: return [i]
        k=i+1+int(d.argmax()); return go(i,k)+go(k,j)
    k=int(np.argmax(np.hypot(*(P-P[0]).T))); return go(0,k)+go(k,len(P)-1)+[len(P)-1]      # (it is closed)
def dealt(L,of,r,last,wide,much={},slack=1.16):      # pieces that together are as long as L, no kind twice within three
    out=[]; left=L
    while left>1.1 or not out:
        fit=[k for k in of if wide[k]<=left*slack and k not in last[-2:]] or [k for k in of if wide[k]<=left*slack] or [min(of,key=lambda k:wide[k])]
        p=A([wide[k]*much.get(k,1.) for k in fit],float); k=fit[int(r.choice(len(fit),p=p/p.sum()))]; out.append(k); last.append(k); left-=wide[k]
    return out,L/sum(wide[k] for k in out)
def turned(t): return float(np.degrees(np.arctan2(-t[1],t[0])))      # of something whose front looks down the screen
def lay(S,at,rect,put,houses=(),doors=(),courts=(),water=()):
    """at: metres to the edge of the free ground (negative in the solid); houses, doors: boxes nothing is laid in; courts: (a word for its north side, its box)"""
    import sys; sys.setrecursionlimit(9000); r=RNG(S.seed); X0,Z0,X1,Z1=rect; q=.1; nx,nz=int((X1-X0)/q),int((Z1-Z0)/q); z,x=np.mgrid[0:nz,0:nx]; free=at(X0+(x+.5)*q,Z0+(z+.5)*q)>0
    wet=lambda x,z:any(np.hypot(*(A(w,float)-(x,z)).T).min()<2.4 or within(w,x,z) for w in water)
    solid=lambda c,m,to:all(float(at(*(c+m*k)))<-.05 for k in np.arange(.6,to,.5)); loops,over,deep=outline(free,q); last=[]; put_=[]
    for P in loops:
        P=P*q+(X0,Z0); k0=int(np.argmax(np.hypot(*(P-P.mean(0)).T))); P=np.roll(P,-k0,0); P=np.concatenate([P,P[:1]]); V=[P[i] for i in straight(P,.60)]
        for a,b in zip(V,V[1:]):
            L=np.hypot(*(b-a)); t=(b-a)/max(L,1e-6); m=A([-t[1],t[0]])
            if L<.7 or wet(*((a+b)/2)): continue
            if float(at(*((a+b)/2+m*.8)))>float(at(*((a+b)/2-m*.8))): m=-m
            into=max(float(at(*(a+(b-a)*k))) for k in np.linspace(.08,.92,max(3,int(L/.3)))); a,b=[p+m*float(np.clip(into+.12,-.3,S.reach)) for p in(a,b)]      # (behind every corner of the ground)
            c=(a+b)/2; kind='north' if m[1]<-.52 else 'south' if m[1]>.60 else 'side'; here=next((k for k,(x0,z0,x1,z1) in courts if x0-1.5<c[0]<x1+1.5 and abs(c[1]-z0)<1.8),None)
            of=S.north(r,c,m,L,solid,here) if kind=='north' else S.side(kind,m,c)
            if not of: continue
            if t[0]<0 and kind!='side': a,b,t=b,a,-t
            seen={k for k,x,z in put_ if np.hypot(x-c[0],z-c[1])<S.apart}; few=[k for k in of if k not in seen or k in S.again]; of=few if any(S.wide[k]<=L*S.slack for k in few) else of
            names,s=dealt(L,of,r,last if S.shared or kind=='north' else [],S.wide,S.much,S.slack); u=0.
            for k in names:
                w=S.wide[k]*s; p=a+t*(u+w/2)+m*(S.behind if kind=='north' else 0); u+=w
                if any(x0-.9<p[0]<x1+.9 and z0-.5<p[1]<z1+1.3 for x0,z0,x1,z1 in houses) or any(min(d[0],d[2])-.8<p[0]<max(d[0],d[2])+.8 and min(d[1],d[3])-.8<p[1]<max(d[1],d[3])+.8 for d in doors): continue
                sy=r.uniform(.94,1.07)
                if kind=='side': g=p+m*S.beside; put(k,g[0],g[1],S.turned(r,t),1,sy,round(s*S.longer,3))
                elif kind=='south': g=p+m*.30; put(k,g[0],g[1],round(turned(t),1),round(s*1.02,3),sy,1)
                else: p=S.moved(k,p,m); put(k,p[0],p[1],round(turned(t),1),round(s*1.01,3),sy,1); put_.append((k,*p)); S.after(r,k,p,t,m,w,s,here)
    # what is left over of the steps
    left=over&(deep>.20); D=np.where(left,deep,0); n=0
    while True:
        j,i=np.unravel_index(int(D.argmax()),D.shape); v=D[j,i]
        if v<S.heaps[0]: break
        gx,gz=X0+(i+.5)*q,Z0+(j+.5)*q; y,x_=np.ogrid[0:D.shape[0],0:D.shape[1]]; D[np.hypot(x_-i,(y-j)*1.25)*q<S.heaps[1]]=0
        if wet(gx,gz) or any(x0-.4<gx<x1+.4 and z0-.2<gz<z1+.1 for x0,z0,x1,z1 in houses): continue
        h=S.heap(r,v,gx,gz)
        if h: put(h[0],gx,gz,*h[1:]); n+=1
    print(len(put_),'stretches to the north,',n,'heaps')
