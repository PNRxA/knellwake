"""The bench for portraits.py: a head is modelled out of round solids that melt into each other, lit from one side, and brought down to a few tones
of the ramps of palette.py, one flat colour a pixel. Whatever a face lives by (eyes, brows, mouth, folds) is then set by hand, pixel by pixel.
Units are pixels of the finished picture; x to the right of whoever looks at them, y up, z towards us; (0,0,0) is the middle of the head."""
import numpy as np, json
from PIL import Image
from kit import D,rot
from scipy import ndimage as nd
N=96; SS=3; A=lambda *v: np.array(v,float)
RAMP=json.load(open(D+'ramps.json')); RGB=np.array(Image.open(D+'tex/ramps.kpng').convert('RGB'))
LIGHT=A(-.62,.60,.62); LIGHT/=np.linalg.norm(LIGHT)
BACK=A(.80,.25,-.55); BACK/=np.linalg.norm(BACK)
def hexc(c): return tuple(int(c[i:i+2],16) for i in (0,2,4))
def ln(v): return np.sqrt((v*v).sum(-1))
# --- solids: functions of points (n,3) to distances
def ball(c,r,e=(0,0,0)):
    c=A(*c); r=A(*(r if hasattr(r,'__len__') else (r,)*3)); M=rot(e)
    def f(p): q=(p-c)@M; a=ln(q/r); return np.where(a<1e-4,-r.min(),a*(a-1)/(ln(q/r**2)+1e-9))
    return f
def rod(a,b,ra,rb=None):
    a,b=A(*a),A(*b); rb=ra if rb is None else rb; d=b-a; L=(d@d)+1e-9
    def f(p): t=np.clip((p-a)@d/L,0,1); return ln(p-a-t[:,None]*d)-(ra+(rb-ra)*t)
    return f
def rope(P,r,close=False):
    P=[A(*p) for p in P]; r=list(r) if hasattr(r,'__len__') else [r]*len(P)
    if close: P=P+[P[0]]; r=r+[r[0]]
    s=[rod(P[i],P[i+1],r[i],r[i+1]) for i in range(len(P)-1)]
    return lambda p: np.min([f(p) for f in s],0)
def slab(c,r,e=(0,0,0),k=1.):
    c=A(*c); r=A(*r)-k; M=rot(e)
    def f(p): q=np.abs((p-c)@M)-r; return ln(np.maximum(q,0))+np.minimum(q.max(-1),0)-k
    return f
def less(f,*g): return lambda p: np.maximum(f(p),-np.min([h(p) for h in g],0))
def smin(a,b,k): h=np.clip(.5+.5*(b-a)/k,0,1); return b*(1-h)+a*h-k*h*(1-h)
class Bust:
    def __init__(s,turn,at=(48,44),ground=('1a2038','273049')):
        """turn: (nod, turn, lean) of the head in degrees"""
        s.H=rot(turn); s.at=at; s.G=[]; s.ground=ground; s.fade=N; s.face=0
    def add(s,ramp,solids,k=3.,bias=0.,cut=(),kc=2.,own=None,gain=1.):
        """solids that melt together (k: how far), minus `cut`; bias and gain: brighter, more contrast; own: a turn of its own, else the head's"""
        s.G.append(dict(ramp=ramp,f=solids,k=k,bias=bias,cut=cut,kc=kc,M=s.H if own is None else rot(own),gain=gain)); return len(s.G)-1
    def dist(s,g,p):
        q=p@g['M']; d=g['f'][0](q)
        for f in g['f'][1:]: d=smin(d,f(q),g['k']) if g['k']>0 else np.minimum(d,f(q))
        for c in g['cut']: d=-smin(-d,c(q),g['kc'])
        return d
    def all(s,p): return np.stack([s.dist(g,p) for g in s.G])
    def scene(s,p): return s.all(p).min(0)
    def cast(s,o,d,far,steps=90):
        t=np.zeros(len(o)); live=np.ones(len(o),bool); hit=np.zeros(len(o),bool)
        for _ in range(steps):
            i=np.nonzero(live)[0]
            if not len(i): break
            v=s.scene(o[i]+d*t[i,None]); h=v<.04; hit[i[h]]=True; t[i]+=np.maximum(v,.03)*.8; live[i[h|(t[i]>far)]]=False
        return t,hit
    def render(s):
        n=N*SS; j,i=np.mgrid[0:n,0:n]; o=np.stack([(i+.5)/SS-s.at[0],s.at[1]-(j+.5)/SS,np.full(i.shape,70.)],-1).reshape(-1,3)
        t,h=s.cast(o,A(0,0,-1),150); p=o+A(0,0,-1)*t[:,None]; q=p[h]; e=.12
        d=s.all(q); m=d.argmin(0)
        nn=np.stack([s.scene(q+e*u)-s.scene(q-e*u) for u in np.eye(3)],-1); nn/=ln(nn)[:,None]+1e-9
        lit=np.clip(nn@LIGHT,0,1); _,sh=s.cast(q+nn*.7,LIGHT,46,38); lit=np.where(sh,lit*.12,lit)
        ao=np.zeros(len(q))
        for r,w in ((1.5,.30),(3.5,.28),(7,.25),(12,.17)): ao+=w*np.clip(s.scene(q+nn*r)/r,0,1)
        back=np.clip(nn@BACK,0,1)**2*np.clip(1-nn[:,2]*1.3,0,1)
        lev=.55+1.9*ao+3.0*lit*(.45+.55*ao)+.75*nn[:,1]+.25*nn[:,2]
        g=np.array([x['gain'] for x in s.G]); b=np.array([x['bias'] for x in s.G]); lev=(lev-3.3)*g[m]+3.3+b[m]
        def lay(v,z=0.): a=np.full(n*n,z); a[h]=v; return a.reshape(N,SS,N,SS).transpose(0,2,1,3).reshape(N,N,SS*SS)
        M=lay(m,-1).astype(int); L=lay(lev); Z=lay(q[:,2],-99.); B=lay(back)
        cnt=np.stack([(M==k).sum(-1) for k in range(-1,len(s.G))],-1); s.m=cnt.argmax(-1)-1; w=(M==s.m[...,None]); c=w.sum(-1)
        s.l=(L*w).sum(-1)/c; s.z=(Z*w).sum(-1)/c; s.b=(B*w).sum(-1)/c; s.paint=np.full((N,N,3),-1); return s
    # --- by hand
    def on(s,x,y):
        """where a point of the face, x and y of the head as it looks at us, lies in the picture"""
        o=(A(x,y,60)[None])@s.H.T; t,_=s.cast_head(o,-s.H[:,2]); p=o[0]-s.H[:,2]*t[0]; return s.at[0]+p[0],s.at[1]-p[1]
    def cast_head(s,o,d):
        t=np.zeros(1); g=[s.G[i] for i in (s.face if isinstance(s.face,list) else [s.face])]
        for _ in range(120): t+=min(s.dist(x,o+d*t[:,None]) for x in g)*.8
        if t[0]>120: t[:]=48.                          # (beside the face: as if it were there, a little in front of the middle)
        return t,None
    def stroke(s,P,dl,w=0,free=False,only=None):
        """a line over the face, points in its own x and y (free: in pixels of the picture), so many tones darker or lighter"""
        Q=[p if free else s.on(*p) for p in P]; done=set()
        for (x0,y0),(x1,y1) in zip(Q,Q[1:]):
            k=int(max(abs(x1-x0),abs(y1-y0))*2)+2
            for t in np.linspace(0,1,k): done.add((int(np.floor(x0+(x1-x0)*t)),int(np.floor(y0+(y1-y0)*t))))
        for x,y in done:
            for yy in range(y,y+w+1):
                if 0<=x<N and 0<=yy<N and s.m[yy,x]>=0 and (only is None or s.m[yy,x] in only): s.l[yy,x]+=dl
    def dab(s,P,c,w=0,free=False,only=None):
        """the same in one colour"""
        Q=[p if free else s.on(*p) for p in P]
        for (x0,y0),(x1,y1) in zip(Q,Q[1:]):
            for t in np.linspace(0,1,int(max(abs(x1-x0),abs(y1-y0))*2)+2):
                x,y=int(np.floor(x0+(x1-x0)*t)),int(np.floor(y0+(y1-y0)*t))
                for yy in range(y,y+w+1):
                    if 0<=x<N and 0<=yy<N and (only is None or s.m[yy,x] in only): s.paint[yy,x]=hexc(c)
    def stamp(s,at,rows,key,free=False,dx=0,dy=0):
        """rows of letters with the middle at a point of the face; key: letter -> colour, or a number: that tone of what is there"""
        x,y=at if free else s.on(*at); h=len(rows); w=max(map(len,rows)); X,Y=int(np.floor(x))-w//2+dx,int(np.floor(y))-h//2+dy
        for j,r in enumerate(rows):
            for i,c in enumerate(r):
                if c in ' .' or not(0<=X+i<N and 0<=Y+j<N): continue
                v=key[c]
                if isinstance(v,str): s.paint[Y+j,X+i]=hexc(v)
                else: s.l[Y+j,X+i]=v; s.paint[Y+j,X+i]=-1
    def tidy(s,L):
        """no single pixels: whoever has no neighbour of their own tone takes the tone most of them have"""
        for _ in range(3):
            P=np.pad(L,1,mode='edge'); MM=np.pad(s.m,1,constant_values=-9); nb=[(P[1+a:N+1+a,1+b:N+1+b],MM[1+a:N+1+a,1+b:N+1+b]) for a,b in ((0,1),(1,0),(0,-1),(-1,0))]
            same=sum(((v==L)&(k==s.m)).astype(int) for v,k in nb); O=L.copy()
            for y,x in zip(*np.nonzero((same==0)&(s.m>=0))):
                c=[v[y,x] for v,k in nb if k[y,x]==s.m[y,x]]
                if c: O[y,x]=max(set(c),key=c.count)
            L=O
        return L
    def picture(s,edge=2.6):
        L=s.tidy(np.clip(np.round(s.l),1,7).astype(int)); out=np.zeros((N,N,3),np.uint8)
        # the ground: two quiet tones, lighter behind the shaded side
        y,x=np.mgrid[0:N,0:N]; g=np.hypot((x-70)*.9,(y-40))<44; out[:]=hexc(s.ground[0]); out[g]=hexc(s.ground[1])
        for k,G in enumerate(s.G): w=s.m==k; out[w]=RGB[RAMP[G['ramp']]][L[w]]
        r=(s.b>.30)&(s.m>=0); r&=nd.binary_dilation(s.m<0,iterations=2)
        for k in np.unique(s.m[r]): w=r&(s.m==k); out[w]=RGB[RAMP[s.G[k]['ramp']]][np.clip(L[w]+2,1,6)]      # a little light from behind on the shaded side
        # lines: where something lies clearly in front of something else, what is behind gets the line; round the whole, one outside
        Z=np.where(s.m<0,-99,s.z); P=np.pad(Z,1,mode='edge'); front=np.max([P[1+a:N+1+a,1+b:N+1+b] for a,b in ((0,1),(1,0),(0,-1),(-1,0))],0)
        for k,G in enumerate(s.G): w=(s.m==k)&(front-Z>edge); out[w]=RGB[RAMP[G['ramp']]][np.clip(L[w]-3,0,2)]
        out[(s.m<0)&nd.binary_dilation(s.m>=0)]=hexc('06060e')
        w=s.paint[...,0]>=0; out[w]=s.paint[w]
        # (somebody who is hardly there: from this row on more and more of the ground)
        if s.fade<N: B=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])/16; w=(y-s.fade)/(N+6-s.fade)>B[(y//1)%4,(x//1)%4]; out[w]=np.where(g[...,None],hexc(s.ground[1]),hexc(s.ground[0]))[w]
        return out
