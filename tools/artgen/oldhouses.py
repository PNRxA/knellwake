"""Houses that somebody built by hand and nobody has kept straight (the look of act 1). A house is put together from parts (body, floor above, dormer, lean-to,
chimney, hood, doors, windows) and bent as a whole at the end, so no edge of it stays level. `HOMES` says which there are; `python3 oldhouses.py` writes the meshes.
House space: front at z=0, x along the front, the back at z=-D, metres. Three meshes each: `<name>_w` walls, `<name>_r` roof (each gives way on its own when it
hides somebody) and `<name>_s`, a few boxes nobody sees, which throw the shadow. What stops feet and shots is `plan(name)`; the map tool's pieces ask for it
(tools/maps/act1.py), so it cannot differ from what is seen. Meshes hold only what the camera sees of a house turned by up to 14 degrees, or mirrored.
What keeps them cheap: a wall is a net whose equal faces are joined, a stone has 40 faces, thatch is painted by its tips."""
import numpy as np
from kit import *
A=np.array; PI=np.pi; RNG=np.random.default_rng
def unit(v): v=A(v,float); return v/(np.linalg.norm(v)+1e-9)
def noise(seed,f=1.,n=5):              # soft, seeded, about -1..1
    g=RNG(seed); w=g.normal(size=(n,3))*f; p=g.uniform(0,6.28,n)
    return lambda q:np.sin(np.asarray(q,float)@w.T+p).sum(-1)/(n*.62)
def raw(m,V,F,ramp,bias,out=None):     # single faces, each with a ramp and a shade of its own; `out` is the side one looks at
    V=A(V,float); F=A(F,int)
    if not len(F): return
    if m.fit: V=m.fit(V,None)
    q=V[F]; n=np.cross(q[:,1]-q[:,0],q[:,2]-q[:,0]); n/=np.linalg.norm(n,axis=1,keepdims=True)+1e-12
    if out is not None: s=(n@unit(out))<0; n[s]*=-1; F=F.copy(); F[s]=F[s][:,::-1]; q=V[F]
    k=len(F)*3; ra=np.repeat([RAMP[x] for x in ramp] if not isinstance(ramp,str) else [RAMP[ramp]]*len(F),3); bi=np.repeat(np.broadcast_to(A(bias,float),len(F)),3)
    m.V.append(q.reshape(-1,3)); m.N.append(np.repeat(n,3,0)); m.U.append(np.stack([ra,bi],1)); b=np.zeros((k,4),int); w=np.zeros((k,4)); w[:,0]=1; m.B.append(b); m.W.append(w); m.F.append(np.arange(k).reshape(-1,3)+m.n); m.n+=k
def cells(P,keep=None):                # P[j][i]: a net of points; the faces of the kept meshes, and the middle of each
    nj,ni=P.shape[:2]; V=P.reshape(-1,3); F=[];C=[]
    for j in range(nj-1):
        for i in range(ni-1):
            if keep is not None and not keep[j][i]: continue
            a=j*ni+i; F+=[[a,a+1,a+ni+1],[a,a+ni+1,a+ni]]; C+=[(j,i)]*2
    return V,A(F,int).reshape(-1,3),C
def timber(m,a,b,w=.13,d=.11,out=(0,0,1),bias=.7,ramp='wood',bend=.03,r=None,seg=3,taper=1.):
    """a hewn beam: never straight, never equally broad; four sides, its ends only where it is short"""
    a,b=A(a,float),A(b,float); r=r or RNG(int(abs(a@[91,37,53]+b@[17,71,29])*100)); t=unit(b-a); o=unit(A(out,float)-t*(unit(out)@t)); s=np.cross(t,o); L=np.linalg.norm(b-a); V=[]; bow=r.uniform(-1,1)*bend*max(L,.6)
    for k in range(seg+1):
        u=k/seg; c=a+(b-a)*u+s*(bow*np.sin(PI*u)+r.normal(0,.008)); q=w/2*r.uniform(.84,1.16)*(1+(taper-1)*u)
        V+=[c-s*q-o*d/2,c-s*q*.9+o*d/2,c+s*q*.9+o*d/2,c+s*q-o*d/2]
    F=[];B=[]
    for k in range(seg):
        for e in range(3): p,q=k*4+e,k*4+e+1; F+=[[p,q,q+4],[p,q+4,p+4]]; B+=[bias+(.25,.35,-.6)[e]]*2      # (nobody sees its back)
    for p in (0,seg*4): F+=[[p,p+1,p+2],[p,p+2,p+3]]; B+=[bias+.8]*2
    V=A(V); F=A(F); n=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); mid=V[F].mean(1); ax=a+np.outer(((mid-a)@t),t); s_=((mid-ax)*n).sum(1); e_=np.arange(len(F))>=len(F)-4; s_[e_]=(n[e_]*(mid[e_]-V.mean(0))).sum(1); F[s_<0]=F[s_<0][:,::-1]
    raw(m,V,F,ramp,B)
def brick(m,c,r,e=(0,0,0),ramp='wood',bias=0.):      # a plain box, six sides
    V=A([[x,y,z] for x in(-1,1) for y in(-1,1) for z in(-1,1)],float)*A(r)@rot(e).T+A(c,float); F=[[0,1,3],[0,3,2],[4,6,7],[4,7,5],[0,4,5],[0,5,1],[2,3,7],[2,7,6],[0,2,6],[0,6,4],[1,5,7],[1,7,3]]; F=A(F); c_=V.mean(0); n=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); s=(n*(V[F].mean(1)-c_)).sum(1)<0; F[s]=F[s][:,::-1]; raw(m,V,F,ramp,bias)
def stone(m,c,r,rnd,ramp=None,bias=None,turn=25,nu=7,nv=5): m.add(ell(c,r,(rnd.uniform(-1,1)*turn*.4,rnd.uniform(-1,1)*turn,rnd.uniform(-1,1)*turn*.5),pw=rnd.uniform(2.4,3.2),nu=nu,nv=nv),ramp or rnd.choice(['stone','stone','wall','wall','stone']),bias=rnd.choice((-1.1,-.6,-.1,.4)) if bias is None else bias)
def patches(m,P,S,look,out,most=5):    # the net P where S is not None; equal faces beside each other become one. look(key)->(ramp,bias)
    nj,ni=len(S),len(S[0]); done=np.zeros((nj,ni),bool); V=[];F=[];R=[];B=[]
    for j in range(nj):
        for i in range(ni):
            if done[j,i] or S[j][i] is None: continue
            k=S[j][i]; w=1
            while w<most and i+w<ni and not done[j,i+w] and S[j][i+w]==k: w+=1
            h=1
            while h<most and j+h<nj and all(S[j+h][i+a]==k and not done[j+h,i+a] for a in range(w)): h+=1
            done[j:j+h,i:i+w]=True; b=len(V); V+=[P[j,i],P[j,i+w],P[j+h,i+w],P[j+h,i]]; F+=[[b,b+1,b+2],[b,b+2,b+3]]; q=look(k); R+=[q[0]]*2; B+=[q[1]]*2
    if F: raw(m,V,F,R,B,out)
def leaves(m,seed,start,n,steps,go=(0,1),out=(0,0,1),z=.09,spread=.16,ramp='moss',size=.085,high=9.,wide=.45):
    """ivy: runners that branch up a wall; start and way in x,y (or along any two axes by `out`)"""
    r=RNG(seed); V=[];F=[];B=[]; o=unit(out); ax=unit(np.cross((0,1,0),o)); up=np.cross(o,ax)
    for _ in range(n):
        p=A(start,float)+ax*r.normal(0,spread*2); d=A(go,float)
        for k in range(int(steps*r.uniform(.4,1.))):
            d=.8*d+.2*A(go)+r.normal(0,.42,2); p=p+(ax*d[0]+up*d[1])*.10; p[1]=min(max(p[1],.05),high); w=(p-A(start))@ax; p=p-ax*(w-np.clip(w,-wide,wide))
            for _ in range(2):
                q=p+ax*r.normal(0,spread*.5)+up*r.normal(0,spread*.5)+o*(z+r.uniform(0,.05)); s=size*r.uniform(.7,1.3); b=len(V); t=o*.4+r.normal(0,.35,3); e1=unit(np.cross(t,up)+1e-3)*s; e2=unit(np.cross(e1,t))*s*1.1; V+=[q-e1,q-e2,q+e1,q+e2]; F+=[[b,b+1,b+2],[b,b+2,b+3]]; B+=[r.choice((-1.3,-.6,.1,.9))]*2
    raw(m,V,F,ramp,B,o+A([0,.5,0]))
# ---------------------------------------------------------------------------------------------------------------- walls
def wall(m,o,ax,W,H,seed,top=None,open_=(),bare=(),cell=.10,tone=-.75,ramp='sack',damp=1.):
    """plaster on wattle from point o along ax. top(u): where it ends; open_: rects u0,y0,u1,y1; bare: (u,y,ru,ry) where the plaster is off"""
    o=A(o,float); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); side=abs(n[2])<.7; cell=.30 if side else cell      # (one sees next to nothing of a side)
    ni,nj=max(2,round(W/cell)),max(2,round(H/cell)); g=noise(seed,1.5); f=noise(seed+1,5.); h=noise(seed+2,2.6); top=top or (lambda u:H); u_=np.linspace(0,W,ni+1); y_=np.linspace(0,H,nj+1); P=np.zeros((nj+1,ni+1,3))
    for j,y in enumerate(y_):
        for i,u in enumerate(u_):
            t=top(u); yy=min(y,t); P[j,i]=o+ax*u+A([0,yy,0])+n*(.055*g([u,yy,0])+.03*np.sin(PI*min(1,yy/H)))
    cu,cy=(u_[1:]+u_[:-1])/2,(y_[1:]+y_[:-1])/2
    def state(u,y):
        if y>top(u)+cell*.3 or any(a<u<c and b<y<d for a,b,c,d in open_): return 0
        return 2 if any(((u-a)/c)**2+((y-b)/d)**2+.55*f([u,y,0])<1 for a,b,c,d in bare) else 1
    S=[[state(u,y) for u in cu] for y in cy]; K=[[None]*ni for _ in range(nj)]
    for j in range(nj):
        for i in range(ni):
            if S[j][i]!=1: continue
            u,y=cu[i],cy[j]; q=h([u,y,0]); b=(.45 if q>.55 else -.55 if q<-.6 else 0)-(damp*.7 if y+o[1]<.75+.2*f([u,0,0]) else 0)-(.6 if top(u)-y<.22 else 0)
            if any(0<=j+a<nj and 0<=i+c<ni and S[j+a][i+c]==2 for a,c in((1,0),(0,1),(0,-1))): b+=.7
            K[j][i]=('moss' if damp and y+o[1]<.42+.35*h([u*.8,0,5]) and f([u,y,1])>.15 else ramp,round(tone+b,2))
    patches(m,P,K,lambda k:k,n); near=[[2 if S[j][i]==2 or any(0<=j+a<nj and 0<=i+c<ni and S[j+a][i+c]==2 for a in(-1,0,1) for c in(-1,0,1)) and S[j][i] else None for i in range(ni)] for j in range(nj)]
    if bare: patches(m,P-n*.10,near,lambda k:('wood',-1.2),n,9)
    r=RNG(seed+9)
    for a,b,c,d in bare:               # stakes, and withies woven round them
        for x in np.arange(a-c*1.25,a+c*1.25,.19):
            q=[y for y in np.arange(b-d*1.3,b+d*1.3,.08) if 0<x<W and 0<y<top(x) and state(x,y)==2]
            if len(q)>1: timber(m,o+ax*x+A([0,min(q)-.05,0])-n*.05,o+ax*x+A([0,max(q)+.05,0])-n*.05,.055,.04,n,1.1,r=r,seg=1)
        V=[];F=[];B=[]
        for k,y in enumerate(np.arange(b-d*1.3,b+d*1.3,.085)):
            q=[x for x in np.arange(a-c*1.3,a+c*1.3,.06) if 0<x<W and 0<y<top(x) and state(x,y)==2]
            if len(q)<3: continue
            xs=np.linspace(min(q)-.04,max(q)+.04,5); b_=r.uniform(-1.9,-.9); v0=len(V)
            for i,x in enumerate(xs): p=o+ax*x+A([0,y+r.normal(0,.008),0])+n*(.028*(-1)**(i+k)-.02); V+=[p+A([0,-.03,0]),p+A([0,.03,0])]
            for i in range(4): t=v0+2*i; F+=[[t,t+1,t+3],[t,t+3,t+2]]; B+=[b_]*2
        if F: raw(m,V,F,'wicker',B,n)
def boards(m,o,ax,W,H,seed,top=None,open_=(),tone=.1,gaps=.10,ramps=('wood','wood','bark')):
    """upright planks, no two alike, some short, some slipped, the dark behind them"""
    r=RNG(seed); o=A(o,float); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); e=float(np.degrees(np.arctan2(-ax[2],ax[0]))); top=top or (lambda u:H); us=np.linspace(0,W,max(2,int(W/.5))+1); side=abs(n[2])<.7
    P=A([[o+ax*u+A([0,min(H,top(u))*k,0])-n*.05 for u in us] for k in(0,1)]); patches(m,P,[[1]*(len(us)-1)],lambda k:('ink',.6),n); u=0.
    while u<W-.03:
        w=min(r.uniform(.17,.36)*(2.2 if side else 1),W-u); c=u+w/2; u+=w; t=min(H,top(c)-abs(top(c+w/2)-top(c-w/2))/2)
        if t<.12: continue
        rows=[(0,t)]
        for a,b,c_,d in open_:
            if a<c<c_: rows=[(d,t)] if b<=0 else [(0,b),(d,t)]
        for y0,y1 in rows:
            if y1-y0<.05: continue
            y0+=r.uniform(0,.06) if y0==0 else 0; y1-=r.uniform(0,.05)+(r.uniform(.1,.3) if r.random()<gaps else 0); a=r.normal(0,1.1); q=w/2-r.uniform(.004,.016); b=tone+r.choice((-.7,-.3,.1,.5,.9)); z=r.uniform(0,.035); ra=r.choice(ramps); s=[(-q,y0),(q,y0),(q,y1),(-q,y1)]; T=np.tan(np.radians(a)); V=[o+ax*(c+x+T*(y-y0))+A([0,y,0])+n*k for k in(z,z-.05) for x,y in s]
            raw(m,V[:4],[[0,1,2],[0,2,3]],ra,b,n); raw(m,V,[[2,3,7],[2,7,6]],ra,b+.7,(0,1,0)); side or raw(m,V,[[0,3,7],[0,7,4]],ra,b+.6,-ax); side or raw(m,V,[[1,2,6],[1,6,5]],ra,b-1.,ax)
def stones(m,o,ax,W,H,seed,top=None,open_=(),big=1.,moss=.12,deep=.13,ramps=('stone','wall','wall','stone')):
    """a wall of field stones, each course finds its own height"""
    r=RNG(seed); o=A(o,float); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); e=float(np.degrees(np.arctan2(-ax[2],ax[0]))); top=top or (lambda u:H); us=np.linspace(0,W,max(2,int(W/.5))+1); side=abs(n[2])<.7; big*=1.6 if side else 1
    P=A([[o+ax*u+A([0,min(H,top(u))*k,0])+n*.02 for u in us] for k in(0,1)]); patches(m,P,[[1]*(len(us)-1)],lambda k:('wall',-1.9),n); y=0.; g=noise(seed+3,1.4)
    while y<H-.03:
        h=min(r.uniform(.21,.32)*big,H-y+.05); u=-r.uniform(0,.25)
        while u<W:
            w=r.uniform(.26,.58)*big; c=u+w/2; u+=w; Y=y+h/2+.05*g([c,y,0])
            if Y>top(c) or not -.05<c<W+.05 or any(a<c<c_ and b<Y<d for a,b,c_,d in open_): continue
            w_=min(w/2,c+.06,W-c+.06); m.add(ell(o+ax*c+A([0,Y,0])+n*r.uniform(.0,.05),(w_+.015,h/2+.02,deep*r.uniform(.8,1.15)),(r.uniform(-8,8),e+r.uniform(-9,9),r.uniform(-9,9)),pw=r.uniform(2.4,3.4),nu=7,nv=5),'moss' if r.random()<moss*(1.8 if y<.3 else 1) else r.choice(ramps),bias=r.choice((-.9,-.4,.1,.5)))
        y+=h
def footing(m,o,ax,W,h,seed,skip=(),deep=.17):   # field stones, no two alike, the earth has taken the lowest
    r=RNG(seed); o=A(o,float); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); e=float(np.degrees(np.arctan2(-ax[2],ax[0]))); g=noise(seed+3,1.4); k_=1.7 if abs(n[2])<.7 else 1.15
    for k,(y,big) in enumerate(((.02,1.25*k_),(h*.42,.95*k_),(h*.78,.70*k_))):
        u=-r.uniform(.0,.12)
        while u<W-.06:
            w=min(r.uniform(.22,.50)*big,W-u+.10); q=r.uniform(.24,.36)*min(big,1.3); c=u+w/2; u+=w
            if any(a<c<b for a,b in skip) or (k==2 and g([c,0,0])<-.35): continue
            m.add(ell(o+ax*c+A([0,y+.09+r.uniform(-.03,.03),0])+n*(r.uniform(.0,.07)+.05*(k==0)),(w/2+.02,q/2+.02,deep*r.uniform(.8,1.1)),(r.uniform(-8,8),e+r.uniform(-12,12),r.uniform(-13,13)),pw=r.uniform(2.3,3.2),nu=8,nv=5),r.choice(['stone','wall','wall','stone','moss' if k==0 else 'wall']),bias=r.choice((-.9,-.3,.2,.7)))
# ---------------------------------------------------------------------------------------------------------------- roofs: S(s,t), s along the eaves, t from eaves to ridge
def deck(m,S,hole=None,ramp='wood',bias=-1.6,h=0.):
    k=.6 if hole is None else .16; ni,nj=max(2,round(S.L/k)),max(2,round(S.T/k)); a=np.linspace(0,1,ni+1); t=np.linspace(0,1,nj+1); P=A([[S(x,y,h) for x in a] for y in t]); patches(m,P,[[None if hole and hole((a[i]+a[i+1])/2,(t[j]+t[j+1])/2) else 1 for i in range(ni)] for j in range(nj)],lambda k:(ramp,bias),S.n,1 if hole is None else 3)
def thatch(m,S,seed,hole=None,moss=.25,tone=-.35,course=.42,ramp='mould',old='bark',gold='wicker',step=.115):
    """courses of straw: each has ragged tips in tufts, a dark line under them, and a flat of its own above"""
    r=RNG(seed); g=noise(seed,1.6); deck(m,S,hole); nc=max(2,round(S.T/course)); ni=max(4,int(S.L/step)); c=course/S.T
    for k in range(nc):
        cl=[]; tip=r.random(ni+1)
        while len(cl)<ni+1: n=int(r.integers(2,6)); cl+=[(r.uniform(0,1),r.choice((-.5,-.15,.1,.4)),i/(n-1)-.5) for i in range(n)]
        t0=k/nc; T=lambda i,row:(t0+c*1.10,t0+c*.70,t0-c*(.08+.46*cl[i][0]-.42*abs(cl[i][2])+.10*tip[i]),t0-c*.02)[row]; H=lambda i,row:(.05,.16+.05*cl[i][0],.17+.06*cl[i][0]-.05*abs(cl[i][2]),.0)[row]
        P=A([[S(i/ni,min(T(i,q),1.02),H(i,q)) for i in range(ni+1)] for q in range(4)]); comb=r.choice((-.35,-.1,.1,.3),ni); rag=r.normal(0,.10,ni)+.38*np.repeat(r.normal(0,1,ni//3+2),3)[:ni]; K=[[None]*ni for _ in range(3)]
        for q in range(3):
            for i in range(ni):
                if hole and hole((i+.5)/ni,max(0,T(i,q)-.01)): continue
                l=i-i%3 if q==0 else i; w=g([l/ni*S.L,(t0+q*.4*c)*S.T*1.3,0])+rag[l]+.12*cl[l][1]; mo=w>1.05-2*moss; gd=not mo and w<-.5 and comb[l]>0; ra='moss' if mo else gold if gd else old if -.15<w<-.02 else ramp
                K[q][i]=(ra if q<2 else ramp,round((tone if not mo else -.75)-(1.0 if gd else 0)+(.5 if ra==old else 0)+.45*cl[l][1]+comb[l]*.8-1.7,2) if q==0 else round((tone if not mo else -.75)-(1.0 if gd else 0)+(.5 if ra==old else 0)+.45*cl[i][1]+comb[i]*.8+.15,2) if q==1 else tone-2.6)
        patches(m,P,K,lambda k:k,S.n+A([0,0,.2]),3)
class Slope:
    def __init__(s,e0,e1,r0,r1): s.e0,s.e1,s.r0,s.r1=[A(x,float) for x in(e0,e1,r0,r1)]; s.L=np.linalg.norm(s.e1-s.e0); s.T=np.linalg.norm((s.r0+s.r1-s.e0-s.e1)/2); s.n=unit(np.cross(s.e1-s.e0,s.r0-s.e0)); s.n=s.n if s.n[1]>0 else -s.n
    def __call__(s,a,t,h=0.): return (s.e0*(1-a)+s.e1*a)*(1-t)+(s.r0*(1-a)+s.r1*a)*t+s.n*h
def rafters(m,S,seed,where,broken=0.,laths=None,step=.42):
    r=RNG(seed)
    for a in np.arange(.02,1.,step/S.L):
        if where(a,.5) or where(a,.8) or where(a,.25): e=1. if r.random()>broken else r.uniform(.35,.8); timber(m,S(a,-.05,-.06),S(a+r.normal(0,.012),e,-.05),.105,.10,S.n,r.uniform(.5,1.3),r=r)
    if laths:
        for t in np.arange(.08,.98,.2/S.T):
            a=0.
            while a<1:
                b=a+r.uniform(.12,.4)
                if where((a+b)/2,t) and r.random()<laths: timber(m,S(a,t,.03),S(min(b,1.),t+r.normal(0,.012),.03),.045,.03,S.n,r.uniform(.9,1.8),r=r,seg=2)
                a=b
def verge(m,S,side,seed,ramp='mould',tone=.1,w=.15,hole=None):     # the thick edge of a thatch over a gable
    r=RNG(seed); n=9; t=np.linspace(-.05,1.0,n); p=A([S(side,x,.06) for x in t]); rad=[w*r.uniform(.85,1.2) for _ in t]
    if hole: k=[i for i,x in enumerate(t) if not hole(side*.98+.01,x)]; p=p[k]; rad=[rad[i] for i in k]
    if len(p)>2: m.add(tube(p,rad,6),ramp,bias=tone)
def ridge(m,a,b,seed,ramp='mould',tone=.3,w=.19,n=9):
    r=RNG(seed); a,b=A(a,float),A(b,float); q=[a+(b-a)*u+A([0,.05+r.uniform(0,.05),0]) for u in np.linspace(0,1,n)]; m.add(tube(q,[w*r.uniform(.85,1.2) for _ in q],6),ramp,bias=tone); t=unit(b-a); s=unit(np.cross(t,(0,1,0)))
    for u in np.arange(.08,.95,.32/np.linalg.norm(b-a)):
        c=a+(b-a)*u+A([0,.06,0])
        for e in (1,-1): m.add(tube([c+s*e*.21+A([0,-.03,0]),c+t*.12+A([0,.20,0])+s*e*.06],[.022,.018],4),'wood',bias=1.6)
def shingles(m,S,seed,hole=None,gone=.05,slip=.10,moss=.18,ramps=('slate','slate','rust','wood'),tone=-.1,w=.27,ex=.25):
    r=RNG(seed); g=noise(seed,1.4); deck(m,S,hole,bias=-2.); V=[];F=[];R=[];B=[]; nr=int(S.T/ex); du=unit(S.e1-S.e0); dv=unit(S.r0-S.e0)
    for k in range(nr+1):
        a=-r.uniform(0,.2)
        while a<S.L:
            q=w*r.uniform(.7,1.35); s=(a+q/2)/S.L; t=k/nr; a+=q
            if r.random()<gone*(1+2*(g([s*3,t*3,9])>.4)) or (hole and hole(s,t+.02)) or not -.02<s<1.02: continue
            sl=r.random()<slip; th=np.radians(r.normal(0,3)+(r.uniform(-28,28) if sl else 0)); t-=(r.uniform(.04,.12)/S.T if sl else r.normal(0,.012)); c=S(s,t,.05); x=du*np.cos(th)+dv*np.sin(th); y=dv*np.cos(th)-du*np.sin(th); L=ex*1.45; h=S.n*(.045+r.uniform(0,.035)); e=q*.47; b=len(V); cut=r.uniform(-.035,.035)
            V+=[c-x*e+h-y*cut,c+x*e+h+y*cut,c+x*e+y*L,c-x*e+y*L,c-x*e-y*cut-S.n*.02,c+x*e+y*cut-S.n*.02]; F+=[[b,b+1,b+2],[b,b+2,b+3],[b+4,b+5,b+1],[b+4,b+1,b]]
            mo=g([s*S.L,t*S.T,0])>1-2*moss; ra='moss' if mo else r.choice(ramps); bi=tone+r.choice((-.7,-.2,.1,.6))+(.4 if ra=='rust' else 0); R+=[ra]*4; B+=[bi,bi,-1.9,-1.9]
    raw(m,V,F,R,B,S.n+A([0,0,.2]))
def shoes(m,x,z,seed,s=1.):
    r=RNG(seed)
    for q in (-.09,.09): e=r.uniform(-18,18); R=ry(e); c=A([x+q*s,.0,z+r.uniform(-.05,.05)]); m.add(ell(c+R@A([0,.05*s,.05*s]),(.05*s,.045*s,.11*s),(0,e,0),nu=9,nv=6),'leather',bias=1.3); m.add(tube([c+R@A([0,.04,-.04*s]),c+R@A([0,.17*s,-.05*s])],[.05*s,.055*s],7),'leather',bias=.8); m.add(ell(c+R@A([0,.17*s,-.05*s]),(.04*s,.008,.04*s),nu=7,nv=4),'ink')
def bent(W,Hr,lean=.03,sag=.22,seed=0,axis='x',D=4.,he=2.):     # how the whole house has settled
    g=noise(seed+77,.55); k=noise(seed+78,.55); q=noise(seed+79,.8)
    def f(v,_=None):
        v=A(v,float).copy(); y=np.clip(v[:,1],0,None); u=np.clip(y-he*.9,0,None)/(Hr-he*.9); a=np.clip((v[:,0]/(W/2)) if axis=='x' else (v[:,2]/(D/2)+1),-1.1,1.1)
        dy=-sag*u*(1-a**2)+.075*q(v*[1,0,1])*np.clip(y,0,1.5); v[:,0]+=lean*y+.045*g(v)*np.clip(y,0,2); v[:,2]+=.05*k(v)*np.clip(y,0,2); v[:,1]+=dy; return v
    return f
def steps(m):
    r=RNG(8); [flag(m,r.uniform(-.1,.1)+.36*np.sin(i*1.9),i*.46,r.uniform(.20,.34),r) for i in range(6)]; [flag(m,r.uniform(-.8,.8),r.uniform(0,2.5),r.uniform(.07,.14),r) for i in range(9)]
def flag(m,x,z,s,r):                   # a broken flagstone, sunk in at one side
    k=int(r.integers(5,8)); a=np.sort(r.uniform(-.35,.35,k)+np.arange(k)*2*PI/k); q=s*r.uniform(.72,1.1,k); t=r.uniform(-.03,.03,2); P=[(x+c*np.cos(b),.035+t@A([np.cos(b),np.sin(b)]),z+c*.72*np.sin(b)) for b,c in zip(a,q)]; V=[(x,.04,z)]+P+[(p[0],-.05,p[2]) for p in P]; b=r.choice((-.7,-.2,.3)); ra=r.choice(['stone','stone','wall'])
    raw(m,V,[[0,i+1,(i+1)%k+1] for i in range(k)],ra,b,(0,1,0)); raw(m,V,[f for i in range(k) for f in ([i+1,(i+1)%k+1,(i+1)%k+1+k],[i+1,(i+1)%k+1+k,i+1+k])],ra,b-1.1,(0,.2,1))
# ---------------------------------------------------------------------------------------------------------------- parts
def window(m,o,ax,u,y,w,h,seed,lit=True,shut=(1,1),flowers=False,boarded=False):
    r=RNG(seed); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); at=lambda a,b,z:A(o,float)+ax*(u+a)+A([0,y+b,0])+n*z; e=float(np.degrees(np.arctan2(-ax[2],ax[0])))
    brick(m,at(0,0,.045),(w/2,h/2,.03),(0,e,0),'fire' if lit else 'blueblack',.1 if lit else .2)
    if lit: brick(m,at(-w*.14,-h*.10,.075),(w*.20,h*.24,.006),(0,e,0),'fire',1.3); brick(m,at(w*.22,-h*.32,.08),(w*.10,h*.14,.006),(0,e,0),'char',1.)
    for x in (-w/6,w/6): timber(m,at(x,-h/2,.095),at(x+r.normal(0,.01),h/2,.095),.035,.03,n,.3,r=r,seg=1)
    for b in ((-h*.02,) if h<.8 else (-h*.18,h*.18)): timber(m,at(-w/2,b,.10),at(w/2,b+r.normal(0,.01),.10),.035,.03,n,.3,r=r,seg=1)
    for q in (1,-1): timber(m,at(q*(w/2+.04),-h/2-.05,.03),at(q*(w/2+.04),h/2+.06,.07),.10,.13,n,1.,r=r,seg=1)
    timber(m,at(-w/2-.12,h/2+.06,.05),at(w/2+.12,h/2+.05,.09),.12,.16,n,1.3,r=r,seg=2); timber(m,at(-w/2-.15,-h/2-.06,.12),at(w/2+.15,-h/2-.07,.12),.09,.24,n,1.5,r=r,seg=2)
    for q,s in zip((-1,1),shut):
        if not s: continue
        tilt=r.uniform(-4,4)+(q*14 if s==2 else 0); W=w*.27
        for i in range(3): brick(m,at(q*(w/2+.13+W*(2*i+1)/3),(-.10 if s==2 else 0)+r.normal(0,.012),.09+.02*i),(W/3-.012,h/2*r.uniform(.94,1.04),.018),(0,e+q*14,tilt),'wood',r.choice((1.2,1.6,2.0)))
        for b in (-h*.28,h*.28): brick(m,at(q*(w/2+.13+W),b+(-.10 if s==2 else 0),.13),(W*.95,.030,.012),(0,e+q*14,tilt),'iron',.8)
    if flowers: [m.add(ell(at(x,-h/2+.05+r.uniform(0,.05),.16),(.085,.07,.06),nu=6,nv=4),'moss',bias=r.uniform(-.4,.9)) for x in np.arange(-w/2,w/2+.05,.13)]
    if boarded: timber(m,at(-w/2-.1,-h*.30,.13),at(w/2+.1,h*.34,.13),.14,.03,n,1.7,r=r,seg=2); timber(m,at(-w/2-.08,h*.24,.15),at(w/2+.12,-h*.05,.15),.13,.03,n,1.3,r=r,seg=2)
def door(m,o,ax,u,w,h,seed,bar=False,step=True):
    """shut, whoever comes: a latch, or a beam laid across it in two irons (`bar`)"""
    r=RNG(seed); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); at=lambda a,b,z:A(o,float)+ax*(u+a)+A([0,b,0])+n*z; e=float(np.degrees(np.arctan2(-ax[2],ax[0]))); k=5; top=lambda x:h-.32*(abs(x)/(w/2))**2.4
    brick(m,at(0,h/2,-.09),(w/2+.05,h/2,.01),(0,e,0),'ink',1)
    for i in range(k): x=-w/2+w/k*(i+.5); t=top(x); brick(m,at(x,t/2+.03,-.03+r.uniform(0,.015)),(w/k/2-.008,t/2-.02,.025),(0,e,r.normal(0,.6)),'wood',r.choice((.2,.6,1.0,1.3)))
    for y in (.42,1.38): brick(m,at(-w*.10,y,.012),(w*.36,.030,.012),(0,e,r.uniform(-1,2)),'iron',1.3)
    m.add(ell(at(w*.32,.95,.03),(.04,.06,.03),nu=7,nv=4),'iron',bias=2.2)
    for q in (1,-1): timber(m,at(q*(w/2+.07),0,.03),at(q*(w/2+.05),h-.22,.03),.16,.18,n,1.1,r=r,bend=.02,seg=2)
    m.add(tube([at(x,top(x)+.07,.04) for x in np.linspace(-w/2-.06,w/2+.06,7)],[.085,.10,.10,.10,.10,.10,.085],5),'wood',bias=1.3)
    if step: m.add(ell(at(.02,.03,.26),(w*.60,.11,.24),(0,e+3,1),pw=4.,nu=12,nv=6),'stone',bias=-.2)
    if bar:
        timber(m,at(-w/2-.22,.98,.10),at(w/2+.24,1.02,.10),.15,.10,n,1.9,r=r,bend=.02)
        for q in (1,-1): brick(m,at(q*(w/2-.06),1.0,.17),(.035,.14,.02),(0,e,0),'iron',1.)
def hatch(m,o,ax,u,seed,w=1.7):        # where bread was given out: a flap held up by two sticks, a board to lean on, a tray with nothing in it, and the dark behind
    r=RNG(seed); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); at=lambda a,b,z:A(o,float)+ax*(u+a)+A([0,b,0])+n*z
    brick(m,at(0,1.36,.03),(w/2,.38,.04),(0,0,0),'ink',.8); timber(m,at(-w/2-.14,1.80,.06),at(w/2+.14,1.78,.08),.15,.16,n,1.2,r=r,seg=2)
    for q in (1,-1): timber(m,at(q*(w/2+.05),.94,.04),at(q*(w/2+.05),1.76,.07),.12,.13,n,1.,r=r,seg=1); timber(m,at(q*w*.36,.48,.06),at(q*w*.36,.92,.42),.08,.08,(1,0,0),.7,r=r,seg=1); timber(m,at(q*w*.40,1.02,.42),at(q*w*.43,1.86,.70),.05,.05,n,1.5,r=r,seg=1)
    for z in (.17,.37): timber(m,at(-w/2-.12,.96,z),at(w/2+.12,.95+r.normal(0,.01),z),.20,.07,(0,1,0),1.4,r=r,bend=.01,seg=2)
    for k in range(4): a=-w/2+w/4*(k+.5); q=w/8-.012; P=[at(a-q,1.82,.10),at(a+q,1.82,.10),at(a+q,1.93,.74+r.uniform(-.03,.03)),at(a-q,1.93,.74+r.uniform(-.03,.03))]; raw(m,P,[[0,1,2],[0,2,3]],'wood',r.choice((.5,.9,1.3)),(0,1,0)); raw(m,P[2:]+[P[3]-A([0,.05,0]),P[2]-A([0,.05,0])],[[0,1,2],[0,2,3]],'wood',1.9,(0,0,1))
    c=at(-w*.18,1.02,.27); brick(m,c,(.30,.02,.13),(0,4,0),'bark',-1.0); [brick(m,c+A([0,.03,q*.13]),(.32,.045,.015),(0,4,0),'wood',1.9) for q in(1,-1)]; [brick(m,c+A([q*.31,.03,0]),(.015,.045,.13),(0,4,0),'wood',1.4) for q in(1,-1)]; bowl(m,at(w*.24,1.0,.28),.11,r)
def bowl(m,c,s,r,over=False):          # turned from wood, scraped clean
    a=r.uniform(-7,7); c=A(c,float)
    if over: m.add(ell(c,(s,s*.72,s*.92),(0,0,a),cut=(0,1),nu=9,nv=4),'wood',bias=r.uniform(.6,1.5)); return
    m.add(tube([c,c+A([0,s*.25,0]),c+A([a*.002,s*.72,0])],[s*.52,s*.86,s],9),'wood',bias=r.uniform(.9,1.9)); m.add(ell(c+A([a*.002,s*.72,0]),(s*.84,.008,s*.78),(0,0,a),nu=9,nv=3),'bark',bias=-1.2)
def gates(m,o,ax,u,w,h,seed):          # the two wings of a barn's door, and the beam across them
    r=RNG(seed); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); at=lambda a,b,z:A(o,float)+ax*(u+a)+A([0,b,0])+n*z; brick(m,at(0,h/2,-.08),(w/2+.05,h/2,.01),(0,0,0),'ink',1)
    for q in (-1,1):
        s=r.uniform(-.9,.9)-q*.5; k=4; W=w/2-.03
        for i in range(k): x=q*(.02+W*(i+.5)/k); brick(m,at(x,h/2+.04+r.uniform(-.03,.03)+x*np.tan(np.radians(s)),-.01+r.uniform(0,.015)),(W/k/2-.010,h/2-.05,.025),(0,0,s),'wood',r.choice((-.3,.1,.5,.9)))
        for y in (.38,h-.35): timber(m,at(q*.05,y,.035),at(q*(W+.02),y+q*W*np.tan(np.radians(s)),.035),.13,.04,n,1.2,r=r,seg=1); brick(m,at(q*(W-.18),y,.06),(.20,.03,.012),(0,0,s),'iron',1.2)
        timber(m,at(q*.10,.45,.030),at(q*(W-.05),h-.42,.030),.11,.03,n,.9,r=r,seg=1); timber(m,at(q*(w/2+.09),0,.04),at(q*(w/2+.07),h+.02,.04),.20,.20,n,1.,r=r,bend=.02)
        brick(m,at(q*w*.27,1.05,.16),(.04,.16,.02),(0,0,0),'iron',1.)
    timber(m,at(-w*.42,1.02,.10),at(w*.44,1.10,.10),.17,.10,n,2.1,r=r,bend=.02); timber(m,at(-w/2-.22,h+.10,.05),at(w/2+.22,h+.07,.05),.20,.20,n,1.2,r=r)
def chimney(m,c,h,seed,w=.40,d=.34,lean=(.10,.0),pots=2):
    """field stones round a flue, leaning; c = where it leaves the ground or the roof. Gives back its mouth."""
    r=RNG(seed); c=A(c,float); X=lambda y:c+A([lean[0]*y**1.4/h**.4+.03*np.sin(y*3+seed),y,lean[1]*y]); y=0.
    while y<h:
        q=r.uniform(.22,.36); k=1-.16*y/h; p=X(y+q/2); brick(m,p,(w*k-.03,q/2+.03,d*k-.03),(0,0,0),'wall',-1.7)
        for side in ('f','l','r'):
            a=-w*k if side=='f' else -d*k; e=-a
            while a<e-.04:
                s=min(r.uniform(.24,.48),e-a) if side=='f' else e-a; s=e-a if e-a-s<.16 else s; m_=a+s/2; a+=s
                o=p+(A([m_,0,d*k]) if side=='f' else A([(1 if side=='r' else -1)*w*k,0,m_])); rr=(s/2+.01,q/2+.012,.10) if side=='f' else (.10,q/2+.012,s/2+.01); m.add(ell(o,rr,(0,r.uniform(-6,6),r.uniform(-5,5)),pw=r.uniform(2.6,3.6),nu=7,nv=5),r.choice(['wall','stone','wall','rust','stone']),bias=r.choice((-.8,-.3,.1,.5)))
        y+=q
    p=X(h)
    for i in range(6): a=i/6*2*PI; stone(m,p+A([np.cos(a)*w*.88,.02,np.sin(a)*d*.95]),(.19,.07,.16),r,'stone',r.uniform(.1,.9),turn=14)
    for i in range(pots): x=(-.17,.17)[i] if pots>1 else 0; H=r.uniform(.24,.38); m.add(tube([p+A([x,.0,0]),p+A([x,H*.8,0]),p+A([x+.02,H,0])],[.115,.085,.10],7),'rust',bias=r.uniform(.4,1.4)); m.add(ell(p+A([x+.02,H,0]),(.07,.01,.07),nu=6,nv=3),'ink')
    p=p+A([0,.3,0]); return m.fit([p])[0] if m.fit else p
class House:
    """w: walls, r: roof, s: what throws the shadow; plan: polygons on the ground; smoke, lamps: points"""
    def __init__(h,name,seed,fit): h.name,h.seed=name,seed; h.fit=fit; h.w,h.r,h.s=[Model(f'{name}_{k}') for k in 'wrs']; h.plan=[]; h.smoke=[]; h.lamps=[]; [setattr(m,'skinned',False) for m in(h.w,h.r,h.s)]; h.bend(True)
    def bend(h,on): h.w.fit=h.r.fit=h.s.fit=h.fit if on else None
    def solid(h,x0,z0,x1,z1): h.plan.append([(x0,z0),(x1,z0),(x1,z1),(x0,z1)])
    def lamp(h,x,y,z,r=2.4): h.lamps.append((round(x,2),round(y,2),round(z,2),r))
    def prism(h,p):                    # a closed body of eight corners (or six): below 0-3, above 4-7. A hand's breadth inside of what one sees.
        p=A(p,float); F=A([[0,1,2],[0,2,3],[4,6,5],[4,7,6],[0,5,1],[0,4,5],[1,6,2],[1,5,6],[2,7,3],[2,6,7],[3,4,0],[3,7,4]]); c=p.mean(0); n=np.cross(p[F[:,1]]-p[F[:,0]],p[F[:,2]]-p[F[:,0]]); s=(n*(p[F].mean(1)-c)).sum(1)<0; F[s]=F[s][:,::-1]; raw(h.s,p,F,'wood',0)
    def body(h,x0,z0,x1,z1,y0,y1): h.prism([(x0,y0,z0),(x1,y0,z0),(x1,y0,z1),(x0,y0,z1),(x0,y1,z0),(x1,y1,z0),(x1,y1,z1),(x0,y1,z1)])
    def attic(h,a,b,axis='x'):         # a = eaves (x0,z0,x1,z1,y), b = ridge (from, to, across, y)
        x0,z0,x1,z1,y=a; f,t,c,Y=b; h.prism([(x0,y,z0),(x1,y,z0),(x1,y,z1),(x0,y,z1)]+([(f,Y,c),(t,Y,c),(t,Y,c-.01),(f,Y,c-.01)] if axis=='x' else [(c,Y,f),(c+.01,Y,f),(c+.01,Y,t),(c,Y,t)]))
    def leanto(h,q,W,z0,z1,w,hi,lo,seed,what='boards',roof='shingle'):
        """a shed against the side q (1 right, -1 left): from z0 back to z1, w broad"""
        r=RNG(seed); x=q*W/2; X=q*(W/2+w); a,b=(x,X) if q>0 else (X,x); top=lambda u:(hi+(lo-hi)*u/w if q>0 else lo+(hi-lo)*u/w)-.08; f=dict(boards=boards,stones=stones,wall=wall)[what]
        f(h.w,(a,0,z0),(1,0,0),w,hi,seed,top=top); f(h.w,(X,0,z0) if q>0 else (X,0,z1),(0,0,-q),z0-z1,lo,seed+1); footing(h.w,(a,0,z0),(1,0,0),w,.22,seed+2)
        [timber(h.w,(c,0,z0+.04),(c+r.normal(0,.03),t,z0+.04),.15,.12,(0,0,1),.8,r=r) for c,t in((X-q*.05,lo-.05),)]
        S=Slope((X+q*.24,lo-.10,z0+.26),(X+q*.24,lo-.10,z1-.1),(x-q*.05,hi+.10,z0+.22),(x-q*.05,hi+.10,z1-.1))
        shingles(h.r,S,seed+3,moss=.3,w=.25,ex=.24) if roof=='shingle' else thatch(h.r,S,seed+3,moss=.4); timber(h.r,S(0,-.03,-.03),S(0,1.,-.03),.13,.07,(0,0,1),1.2,r=r)
        h.solid(a-.20*(q<0),z1-.25,b+.20*(q>0),z0+.24); h.body(a+.1,z1+.1,b-.1,z0-.1,0,lo-.1)
        h.prism([(x,lo-.1,z0-.1),(X,lo-.15,z0-.1),(X,lo-.15,z1+.1),(x,lo-.1,z1+.1),(x,hi-.02,z0-.1),(X,lo-.12,z0-.1),(X,lo-.12,z1+.1),(x,hi-.02,z1+.1)])
    def gablet(h,dx,b,z,w,hh,rs,back,seed,what='wall',roof='thatch',win=True,lit=0,**straw):
        """a small gable that grows out of the roof, its foot at height b"""
        r=RNG(seed); top=lambda u:hh+rs*(1-abs(u-w)/w)-.06; (wall(h.w,(dx-w,b,z),(1,0,0),2*w,hh+rs,seed+1,top=top,damp=0) if what=='wall' else boards(h.w,(dx-w,b,z),(1,0,0),2*w,hh+rs,seed+1,top=top))
        if win: window(h.w,(dx-w,b,z),(1,0,0),w,hh*.55,.62,.56,seed+2,lit,(0,0))
        [timber(h.w,(dx+q*(w-.04),b-.1,z+.05),(dx+q*(w-.04),b+hh,z+.05),.12,.11,(0,0,1),.8,r=r,seg=2) for q in(1,-1)]
        for q in(1,-1):
            s=Slope((dx+q*(w+.26),b+hh-.24,z+.28),(dx+q*(w+.26),b+hh-.24,back+.3),(dx,b+hh+rs+.05,z+.32),(dx,b+hh+rs+.05,back)); thatch(h.r,s,seed+60+q,course=.36,moss=.2,**straw) if roof=='thatch' else shingles(h.r,s,seed+60+q,w=.2,ex=.2)
            if roof=='thatch': verge(h.r,s,0.,seed+62+q,w=.11,tone=straw.get('tone',-.3)+.4)
            timber(h.r,s(0,.0,-.07),s(0,.98,-.07),.13,.05,(0,0,1),1.4,r=r)
        ridge(h.r,(dx,b+hh+rs+.12,z+.34),(dx,b+hh+rs+.12,back),seed+63,w=.12,n=5,tone=straw.get('tone',-.35)+.6) if roof=='thatch' else h.r.add(tube([(dx,b+hh+rs+.06,q) for q in np.linspace(z+.34,back,5)],[.08]*5,5),'moss',bias=.2)
    def hood(h,x,seed,w=.80,y=2.12,z=.62):        # a small roof over a door, on two brackets; nobody has to walk round a post
        r=RNG(seed); P=Slope((x-w,y,z),(x+w*.96,y-.05,z),(x-w*.9,y+.36,.02),(x+w*.9,y+.36,.02)); shingles(h.r,P,seed,w=.22,ex=.2,moss=.22,gone=.03,ramps=('slate','slate','wood'),tone=-.5); timber(h.r,(x-w,y-.05,z-.04),(x+w,y-.09,z-.04),.11,.11,(0,0,1),1.4,r=r)
        [timber(h.w,(x+q*w*.78,y-.75,.05),(x+q*w*.80,y-.08,z-.08),.09,.09,(1,0,0),1.1,r=r,seg=2,bend=.1) for q in(1,-1)]
    def save(h):
        for m,cull in((h.w,'eye'),(h.r,'eye'),(h.s,False)): m.save(cull)
# ---------------------------------------------------------------------------------------------------------------- bodies
def gable(name,W=4.3,D=4.4,he=2.02,up=1.18,rise=2.35,seed=1,j=.34,lit=(1,1),roof='thatch',door_at=None,lean=.035,ivyside=1,flue=3.0,boarded=0,shed=None,bar=False):
    """gable to the lane, the upper floor hangs over"""
    r=RNG(seed); H2=he+up; Hr=H2+rise; w2=W/2+j*.6; h=House(name,seed,bent(W,Hr,lean,.12,seed,'z',D,he)); m=h.w; du=door_at if door_at is not None else W*.70
    footing(m,(-W/2,0,0),(1,0,0),W,.52,seed,skip=[(du-.5,du+.5)]); footing(m,(W/2,0,0),(0,0,-1),D,.52,seed+1); footing(m,(-W/2,0,-D),(0,0,1),D,.52,seed+4)
    wu=W*.27; wall(m,(-W/2,.38,-.02),(1,0,0),W,he-.38,seed+2,open_=[(du-.50,-1,du+.50,1.62)],bare=[(W*.45,.42,.30,.26)])
    wall(m,(W/2,.38,0),(0,0,-1),D,he-.38,seed+3); wall(m,(-W/2,.38,-D),(0,0,1),D,he-.38,seed+3); wall(m,(w2,he,j),(0,0,-1),D,up,seed+4); wall(m,(-w2,he,j-D),(0,0,1),D,up,seed+4)
    window(m,(-W/2,0,0),(1,0,0),wu,1.18,.74,.66,seed+5,lit[0],(1,2),boarded=boarded); door(m,(-W/2,0,0),(1,0,0),du,.92,1.92,seed+6,bar=bar)
    T=lambda a,b,w=.14,z=.05,bi=.6,**k:timber(m,(a[0],a[1],z),(b[0],b[1],z),w,.12,(0,0,1),bi,r=r,**k)
    for x in (-W/2+.04,-W/2+du-.72,W/2-.05): T((x,.40),(x+r.normal(0,.04),he),.18,taper=1.25)
    T((-W/2,.46),(-W/2+du-.7,.50),.15); T((-W/2+.1,he-.75),(-W/2+.55,he-.02),.11,bend=.10)
    # the overhang: joist ends, the great beam, the floor above with its gable
    for x in np.arange(-w2+.15,w2,.46): timber(m,(x,he-.02,-.1),(x+r.normal(0,.02),he-.03,j+.10),.13,.14,(0,1,0),.9,r=r,seg=1)
    timber(m,(-w2-.08,he+.10,j+.05),(w2+.08,he+.06,j+.05),.22,.18,(0,0,1),1.2,r=r,seg=5,bend=.02)
    g=lambda u:up+(rise-.12)*max(0,1-abs(u-w2)/w2); wall(m,(-w2,he+.1,j),(1,0,0),2*w2,up+rise-.1,seed+7,top=lambda u:g(u)-.1,bare=[(w2*1.52,up*.55,.34,.30)] if seed%2 else [(w2*.42,up*.45,.30,.26)],damp=0)
    if up>.7: window(m,(-w2,he,j),(1,0,0),w2+.05,up*.62,.80,.70,seed+8,lit[1],(1,1),flowers=lit[1]); window(m,(-w2,he,j),(1,0,0),w2-.06,up+rise*.42,.36,.40,seed+9,False,(0,0))
    else: window(m,(-w2,he,j),(1,0,0),w2-.04,up+rise*.22,.62,.60,seed+8,lit[1],(1,2),boarded=boarded)
    z=j+.05; U=lambda a,b,w=.14,**k:T(a,b,w,z,**k); k_=H2 if up>.7 else he+up
    U((-w2+.05,he+.15),(-w2+.05,H2),.17); U((w2-.05,he+.15),(w2-.05,H2),.17); U((-w2,H2+.02),(w2,H2-.03),.17,seg=5); U((-w2*.55,H2+rise*.45),(w2*.56,H2+rise*.42),.13)
    for q in (1,-1):
        if up>.7: U((q*(w2-.12),he+.22),(q*(w2*.45),H2-.08),.12,bend=.12)
        U((q*w2*.42,H2+.05),(q*w2*.30,H2+rise*.44),.11,bend=.08)
    U((.02,H2+rise*.62),(0,Hr-.2),.11)
    ov=.34; k=rise/w2; m=h.r
    for q in (-1,1):
        s=Slope((q*(w2+ov),H2-ov*k*.8,j+.30),(q*(w2+ov),H2-ov*k*.8,-D),(0,Hr,j+.36),(0,Hr,-D)); thatch(m,s,seed+20+q,moss=.30 if q<0 else .16) if roof=='thatch' else shingles(m,s,seed+20+q)
        if roof=='thatch': verge(m,s,0.,seed+30+q)
        timber(m,s(0,-.02,-.10),s(0,.99,-.10),.13,.07,(0,0,1),1.2,r=r,seg=4,bend=.05)
    ridge(m,(0,Hr+.12,j+.42),(0,Hr+.12,-D),seed+40) if roof=='thatch' else m.add(tube([(0,Hr+.05,z_) for z_ in np.linspace(j+.35,-D,8)],[.10]*8,5),'moss',bias=.2)
    h.solid(-W/2-.20,-D-.28,W/2+.20,.27); h.body(-W/2+.1,-D+.1,W/2-.1,-.1,0,he); h.body(-w2+.1,-D+.1,w2-.1,j-.1,he,H2); h.attic((-w2+.05,-D+.1,w2-.05,j-.05,H2),(-D+.1,j-.05,0,Hr-.12),'z')
    if flue: h.smoke.append(chimney(m,(W/2+.36,0,-.55),flue,seed+80,w=.44,d=.36,lean=(.05,0))); h.solid(W/2,-1.02,W/2+.92,-.05); h.body(W/2-.05,-.85,W/2+.72,-.25,0,flue)
    if shed: h.leanto(*shed)
    if ivyside: leaves(h.w,seed+50,(ivyside*(W/2-.5),.1,.05),5,20,(-.12*ivyside,1),(0,0,1),.10,.10); leaves(h.w,seed+51,(ivyside*w2-.2*ivyside,he+.2,j),4,16,(-.1*ivyside,1),(0,0,1),.10,.12)
    if lit[0]: h.lamp(-W/2+wu,1.2,.85)
    if lit[1]: h.lamp(0,he+.7,j+.8,1.9)
    return h
def long(name,W=5.6,D=3.9,he=1.84,rise=2.05,seed=2,lit=(1,1,1),roof='thatch',door_u=.42,dormer=.70,lean=-.03,hood=True,ivyside=-1,chim=-.30,shed=None,give=None):
    """low eaves to the lane, the ridge sags like an old horse; a dormer looks out of the thatch"""
    r=RNG(seed); Hr=he+rise; h=House(name,seed,bent(W,Hr,lean,.34,seed,'x',D,he)); m=h.w; du=door_u*W
    footing(m,(-W/2,0,0),(1,0,0),W,.55,seed,skip=[(du-.5,du+.5)]); footing(m,(W/2,0,0),(0,0,-1),D,.55,seed+1); footing(m,(-W/2,0,-D),(0,0,1),D,.55,seed+4)
    wall(m,(-W/2,.38,-.02),(1,0,0),W,he-.30,seed+2,open_=[(du-.5,-1,du+.5,1.55)],bare=[(W*.93,.75,.24,.34),(W*.60,.30,.34,.20)])
    top=lambda u:he-.38+rise*max(0,1-abs(u-D/2)/(D/2)); wall(m,(W/2,.38,0),(0,0,-1),D,he+rise-.4,seed+3,top=top); wall(m,(-W/2,.38,-D),(0,0,1),D,he+rise-.4,seed+3,top=top)
    w0,w1=W*.18,W*(.75 if door_u<.6 else .42); window(m,(-W/2,0,0),(1,0,0),w0,1.12,.70,.62,seed+5,lit[0],(2,1),flowers=lit[0]); (window(m,(-W/2,0,0),(1,0,0),w1,1.14,.80,.60,seed+6,lit[1],(1,1)) if not give else hatch(m,(-W/2,0,0),(1,0,0),give*W,seed+6)); door(m,(-W/2,0,0),(1,0,0),du,.92,1.84,seed+7)
    for u in ((.02,.31,.56,.985) if door_u<.6 and not give else (.02,.30,.58,.985) if not give else (.02,.44,.985)): x=-W/2+W*u; timber(m,(x,.42,.05),(x+r.normal(0,.05),he+.02,.05),.18,.12,(0,0,1),.6,r=r,taper=1.3)
    timber(m,(-W/2-.05,he-.02,.08),(W/2+.05,he-.04,.08),.20,.16,(0,0,1),1.1,r=r,seg=6,bend=.012); timber(m,(-W/2+W*(.57 if door_u<.6 else .02),.48,.05),(W/2-W*(0 if door_u<.6 else .44),.44,.05),.14,.12,(0,0,1),.8,r=r); timber(m,(-W/2+W*.88,.55,.05),(-W/2+W*.97,he-.1,.05),.11,.10,(0,0,1),.5,r=r,bend=.10)
    S=h.saddle(W,D,he,rise,seed,roof,.26,**(dict(tone=-.95,gold='bark') if roof=='thatch' else {})); dx=-W/2+W*dormer      # (old straw, long rained on: brighter, it was the brightest thing in the picture)
    if dormer: h.gablet(dx,he+.42,-.42,.62,.74,.62,-2.0,seed+8,roof=roof,lit=lit[2],**(dict(tone=-.95,gold='bark') if roof=='thatch' else {}))
    if hood: h.hood(-W/2+du,seed+70); shoes(h.w,-W/2+du-.46,.44,seed); shoes(h.w,-W/2+du-.24,.50,seed+1,.7)
    h.solid(-W/2-.20,-D-.28,W/2+.20,.27)
    if ivyside: leaves(h.w,seed+50,(ivyside*(W/2-.62),.1,.05),6,19,(-.12*ivyside,1),(0,0,1),.10,.09,high=he-.35)
    if chim is not None: c=(W*chim,he+rise*.45,-D*.38); h.smoke.append(chimney(h.r,c,rise*.55+1.05,seed+80,lean=(-.12,0))); h.body(c[0]-.3,c[2]-.25,c[0]+.3,c[2]+.25,c[1],c[1]+rise*.55+1.05)
    if shed: h.leanto(*shed)
    [h.lamp(-W/2+w,1.2,.8) for w,l in zip((w0,w1),lit) if l]
    return h
def saddle(h,W,D,he,rise,seed,roof='thatch',moss=.25,ov=.42,hole=None,**look):      # the roof of a long house: ridge along the front, the back only in the shadow
    k=rise/(D/2); Hr=he+rise; m=h.r; S=Slope((-W/2-.38,he-ov*k*.62,ov),(W/2+.38,he-ov*k*.62,ov),(-W/2-.30,Hr,-D/2),(W/2+.30,Hr,-D/2))
    if roof=='thatch': thatch(m,S,seed+20,moss=moss,hole=hole,**look); [verge(m,S,q,seed+30,ramp=look.get('ramp','mould'),tone=look.get('tone',-.35)+.4) for q in(0,1)]; ridge(m,(-W/2-.32,Hr+.12,-D/2),(W/2+.32,Hr+.12,-D/2),seed+40,n=12,ramp=look.get('ramp','mould'),tone=look.get('tone',-.35)+.6)
    else: shingles(m,S,seed+20,hole=hole,moss=moss,**look); m.add(tube([(x,Hr+.05,-D/2) for x in np.linspace(-W/2-.3,W/2+.3,11)],[.10]*11,5),'wood',bias=.8)
    if hole: deck(m,S,h=-.45,ramp='ink',bias=.7)
    n=max(1,round(W/2.8)); X=np.linspace(-W/2+.08,W/2-.08,n+1)
    h.body(-W/2+.1,-D+.1,W/2-.1,-.1,0,he-.1); [h.attic((a,-D+.05,b,-.05,he-.1),(a,b,-D/2,Hr-.14)) for a,b in zip(X,X[1:])]
    return S
House.saddle=saddle
def barn(name,W=8.4,D=4.6,he=2.05,rise=2.7,seed=5,lean=.02,door_u=.40):
    """boards on a low foot of stone, a wagon's door under a gable of its own, a roof that was mended once and then no more"""
    r=RNG(seed); Hr=he+rise; h=House(name,seed,bent(W,Hr,lean,.62,seed,'x',D,he)); m=h.w; du=door_u*W; dw=2.1; x0=-W/2; dx=x0+du; top=lambda u:he+rise*max(0,1-abs(u-D/2)/(D/2))-.1
    skip=[(du-dw/2-.1,du+dw/2+.1)]; footing(m,(x0,0,0),(1,0,0),W,.42,seed,skip=skip); footing(m,(W/2,0,0),(0,0,-1),D,.42,seed+1); footing(m,(x0,0,-D),(0,0,1),D,.42,seed+2)
    boards(m,(x0,.22,0),(1,0,0),W,he-.1,seed+3,open_=[(du-dw/2,-1,du+dw/2,9)]); [boards(m,(x,.22,z),(0,0,q),D,he+rise,seed+4,top=top) for x,z,q in((W/2,0,-1),(x0,-D,1))]
    for u in (.012,.24,.56,.78,.988):
        if abs(u*W-du)>dw/2+.2: x=x0+W*u; timber(m,(x,.25,.06),(x+r.normal(0,.05),he+.1,.06),.20,.14,(0,0,1),1.,r=r,taper=1.2)
    for a,b in ((.0,du-dw/2-.1),(du+dw/2+.1,W)): timber(m,(x0+a,1.12,.06),(x0+b,1.16,.06),.13,.10,(0,0,1),.8,r=r); timber(m,(x0+a-.03,he+.02,.08),(x0+b+.03,he,.08),.18,.16,(0,0,1),1.2,r=r,seg=4)
    timber(m,(x0+W*.80,1.2,.06),(x0+W*.97,he-.05,.06),.12,.10,(0,0,1),.7,r=r,bend=.1); brick(m,(x0+W*.67,1.55,.04),(.30,.26,.03),(0,0,0),'ink',1); [timber(m,(x0+W*.67+a,1.24,.10),(x0+W*.67+b,1.86,.10),.13,.03,(0,0,1),1.6,r=r,seg=1) for a,b in((-.2,-.14),(.05,.0),(.22,.24))]
    # the wagon's door
    gates(m,(x0,0,.16),(1,0,0),du,dw,2.28,seed+7); [boards(m,(dx+q*(dw/2+.18),0,.16-(q<0)*.5),(0,0,-q),.5,2.4,seed+8) for q in(1,-1)]
    mould=dict(ramp='mould',tone=-.75,old='bark',gold='wood'); hole=lambda a,t:((a-.80)/.10)**2+((t-.52)/.17)**2<1
    h.gablet(dx,2.38,.16,dw/2+.16,.10,.92,-2.6,seed+9,what='boards',win=False); S=h.saddle(W,D,he,rise,seed,moss=.55,hole=hole,**mould)
    rafters(h.r,S,seed+22,hole,.0,.7); [timber(h.r,S(a,t,.16),S(b,t+.02,.18),.24,.04,S.n,.9+k*.3,r=r,seg=1) for k,(a,b,t) in enumerate(((.66,.83,.40),(.72,.94,.54),(.70,.86,.67)))]
    h.solid(x0-.20,-D-.28,W/2+.20,.27); h.solid(dx-dw/2-.28,-.2,dx+dw/2+.30,.40); h.body(dx-dw/2,-1.5,dx+dw/2,.06,0,2.4); h.attic((dx-dw/2-.1,-2.2,dx+dw/2+.1,.1,2.4),(-2.2,.1,dx,3.28),'z')
    leaves(h.w,seed+50,(W/2-.6,.1,.08),5,17,(-.1,1),(0,0,1),.10,.10,high=he-.35); leaves(h.r,seed+51,(W/2-.7,he-.1,.45),4,17,(-.25,1),S.n,.19,.15); return h
def byre(name,W=4.6,D=3.2,he=1.52,rise=1.55,seed=7,lean=.03):
    """field stones under a roof of split slabs, so low that one bends to go in; nothing is left in it to be milked"""
    r=RNG(seed); Hr=he+rise; h=House(name,seed,bent(W,Hr,lean,.30,seed,'x',D,he)); m=h.w; du=W*.66; x0=-W/2; top=lambda u:he+rise*max(0,1-abs(u-D/2)/(D/2))-.1
    stones(m,(x0,0,0),(1,0,0),W,he,seed,open_=[(du-.55,-1,du+.55,1.5),(W*.24-.22,.72,W*.24+.22,1.10)]); [stones(m,(x,0,z),(0,0,q),D,he+rise-.1,seed+1,top=top) for x,z,q in((W/2,0,-1),(x0,-D,1))]
    brick(m,(x0+W*.24,.91,.0),(.24,.20,.03),(0,0,0),'ink',1); timber(m,(x0+W*.24-.4,1.16,.08),(x0+W*.24+.4,1.18,.08),.13,.2,(0,0,1),1.2,r=r,seg=1); [timber(m,(x0+W*.24+a,.70,.07),(x0+W*.24+a,1.12,.07),.05,.05,(0,0,1),.8,r=r,seg=1) for a in(-.08,.09)]
    door(m,(x0,0,.02),(1,0,0),du,.98,1.52,seed+6,bar=True); timber(m,(x0-.05,he+.02,.06),(-x0+.05,he-.02,.06),.18,.18,(0,0,1),1.1,r=r,seg=5)
    h.saddle(W,D,he,rise,seed,roof='slabs',moss=.24,ramps=('stone','stone','wall','slate'),tone=-.35,w=.44,ex=.33,slip=.16,gone=.04); [stone(h.r,(x,he+rise+.12,-D/2),(.24,.09,.17),r,'stone',r.uniform(-.8,.5)) for x in np.arange(-W/2-.2,W/2+.3,.40)]; h.solid(x0-.20,-D-.28,W/2+.20,.27); return h
# ---------------------------------------------------------------------------------------------------------------- what the silence has left: parts of ruins
# A ruin is the same house with something gone, so any of these goes with any body: `breach` is where a wall ends, `holed` where a roof does, `void` what one sees behind
# a gap (dark: whoever fights before it stands out), `rubble` what came down. All stays within the plan, or below the knee.
def breach(W,he,a,b,seed,low=.62,slope=2.2):       # the top of a wall that has come down between a and b (metres along it)
    e=noise(seed,2.4)
    def top(u):
        out=max(a-u,u-b,0.); return min(he,low+.16*e([u*2,1,0])+slope*out*(1+.35*e([u*3,4,0]))) if out<(he-low)/slope*1.6 else he
    return top
def holed(a,b,seed,t0=-.1,t1=.86,ease=.10):        # a roof that has fallen in between a and b (shares of its length), from t0 to t1 of its height, wider below
    e=noise(seed,2.1); return lambda x,t:t0<t<t1+.10*e([x*6,2,0]) and a-ease*(1-t)+.07*e([1,t*6,0])<x<b+ease*(1-t)+.07*e([5,t*6,3])
def void(m,x0,x1,z,h,back=1.5):                    # the dark behind a gap, and a little floor before it
    raw(m,[(x0,.0,z-back),(x1,.0,z-back),(x1,h,z-back),(x0,h,z-back)],[[0,1,2],[0,2,3]],'ink',.7,(0,0,1)); raw(m,[(x0,.07,z),(x1,.07,z),(x1,.07,z-back),(x0,.07,z-back)],[[0,1,2],[0,2,3]],'earth',-1.7,(0,1,0))
def rubble(m,x,z,rx_,rz_,h,n,seed,ramps=('stone','wall','wall')):      # a slope of what has come down, stones and two or three beams in it
    r=RNG(seed); g=noise(seed,2.); T=np.linspace(0,2*PI,10); Q=(0,.4,.75,1); P=A([[[x+rx_*q*np.cos(t),h*(1-q)**1.15*(1+.2*g([q*2,t,0]))-.02*(q==1),z+rz_*q*np.sin(t)] for t in T] for q in Q]); V,F,C=cells(P); raw(m,V,F,'earth',[-1.1+.4*((j*7+i*3)%3) for j,i in C],(0,1,.3))
    for _ in range(n):
        t,q=r.uniform(0,2*PI),np.sqrt(r.random()); s=r.uniform(.09,.20)*(1.2-.5*q); stone(m,(x+rx_*q*np.cos(t),h*(1-q)**1.15+s*.2,z+rz_*q*np.sin(t)),(s*r.uniform(.9,1.5),s*.7,s),r,r.choice(ramps),r.choice((-1.2,-.7,-.3,.1)),50,6,4)
def stump(m,x,z,y,h,seed): timber(m,(x,y,z),(x+RNG(seed).normal(0,.10),h,z),.17,.14,(0,0,1),.9,r=RNG(seed),seg=2,taper=.8)      # a post that has lost what it carried
def fallen(name,W=5.4,D=3.9,he=1.84,rise=2.0,seed=51,gap=(.40,.78),lean=-.05,roof='thatch',door_u=.20,sag=.80,wallof='wall',ivyside=-1,chim=None,win=None):
    """a long house whose roof has come down over `gap` (shares of its front) and taken the wall with it: rafters over the dark"""
    r=RNG(seed); Hr=he+rise; h=House(name,seed,bent(W,Hr,lean,sag,seed,'x',D,he)); m=h.w; x0=-W/2; a,b=gap[0]*W,gap[1]*W; top=breach(W,he-.30,a,b,seed+5); du=door_u*W; op=[(du-.48,-1,du+.48,1.5)] if door_u else []
    footing(m,(x0,0,0),(1,0,0),W,.55,seed,skip=[(u0,u1) for u0,_,u1,_ in op]); footing(m,(W/2,0,0),(0,0,-1),D,.55,seed+1); footing(m,(x0,0,-D),(0,0,1),D,.55,seed+4)
    if wallof=='wall': wall(m,(x0,.38,-.02),(1,0,0),W,he-.3,seed+2,top=lambda u:max(.05,top(u)-.38+.30),open_=op,bare=[(max(.3,a-.34),.95,.26,.42),(min(W-.3,b+.42),.7,.24,.36)],tone=-.95)
    else: stones(m,(x0,.0,-.02),(1,0,0),W,he,seed+2,top=lambda u:top(u)+.25,open_=op)
    side=lambda u:he-.38+rise*max(0,1-abs(u-D/2)/(D/2)); [wall(m,(x,.38,z),(0,0,q),D,he+rise-.4,seed+3,top=side,tone=-.95) for x,z,q in((W/2,0,-1),(x0,-D,1))]
    void(m,x0+a-.9,x0+min(b+.9,W-.1),-.10,he+.1)
    if op: door(m,(x0,0,0),(1,0,0),du,.90,1.78,seed+7,bar=True)
    if win: window(m,(x0,0,0),(1,0,0),win*W,1.12,.62,.60,seed+6,False,(0,2),boarded=True)
    for u in (.04,W-.05): timber(m,(x0+u,.42,.05),(x0+u+r.normal(0,.05),he+.02,.05),.18,.12,(0,0,1),.5,r=r,taper=1.2)
    stump(m,x0+(a+b)/2+.1,.02,.3,1.28,seed+8)
    for p,q,d in ((-.05,a-.15,0),(b+.15,W+.05,0)):       # the plate under the eaves: what is left of it; one end hangs
        if q-p>.5: timber(m,(x0+p,he-.02,.08),(x0+q,he-.06,.08),.20,.16,(0,0,1),1.,r=r,seg=3)
    timber(m,(x0+a-.25,he-.10,.10),(x0+a+(b-a)*.62,.44,.16),.18,.15,(0,0,1),1.3,r=r)
    A0,A1=(gap[0]+.02)*.94+.03,(gap[1]-.02)*.94+.03; ho=holed(A0,A1,seed+9); look=dict(tone=-1.05,gold='bark') if roof=='thatch' else dict(tone=-.45,gone=.16,slip=.26)
    S=h.saddle(W,D,he,rise,seed,roof,.55,hole=ho,**look); rafters(h.r,S,seed+21,ho,.40,.34,.50)
    h.solid(x0-.20,-D-.28,W/2+.20,.27); rubble(m,x0+(a+b)/2,-.62,(b-a)*.52,.72,.62,20,seed+60); [stone(m,(x0+r.uniform(a-.3,b+.3),.04,r.uniform(.25,.75)),(r.uniform(.10,.17),.075,.11),r) for _ in range(7)]
    if chim is not None: c=(W*chim,he+rise*.45,-D*.38); chimney(h.r,c,rise*.45+.55,seed+80,lean=(-.10,0),pots=0); h.body(c[0]-.3,c[2]-.25,c[0]+.3,c[2]+.25,c[1],c[1]+rise*.45+.5)
    if ivyside: leaves(m,seed+50,(ivyside*(W/2-.5),.1,.05),8,26,(-.10*ivyside,1),(0,0,1),.10,.13,high=he-.2); leaves(h.r,seed+51,(ivyside*(W/2-.5),he-.1,.45),5,20,(-.10*ivyside,1),S.n,.19,.15)
    return h
def torn(name,W=4.2,D=4.2,he=1.98,up=1.05,rise=2.25,seed=61,j=.30,lean=.06,roof='thatch',ivyside=-1):
    """a gable whose right half is gone: one wall, half a floor above, and on that side only rafters"""
    r=RNG(seed); H2=he+up; Hr=H2+rise; w2=W/2+j*.6; x0=-W/2; h=House(name,seed,bent(W,Hr,lean,.34,seed,'z',D,he)); m=h.w; e=noise(seed+5,2.2); top=breach(W,he-.3,W*.56,W*1.1,seed+5,.72,2.6)
    footing(m,(x0,0,0),(1,0,0),W,.52,seed); footing(m,(W/2,0,0),(0,0,-1),D,.52,seed+1); footing(m,(x0,0,-D),(0,0,1),D,.52,seed+4)
    wall(m,(x0,.38,-.02),(1,0,0),W,he-.38,seed+2,top=lambda u:max(.05,top(u)-.10),bare=[(W*.50,.72,.26,.44)],tone=-.95); wall(m,(W/2,.38,0),(0,0,-1),D,1.3,seed+3,top=lambda u:.25+.9*u/D+.16*e([u*2,0,0]),tone=-1.1); wall(m,(x0,.38,-D),(0,0,1),D,he-.38,seed+3); wall(m,(-w2,he,j-D),(0,0,1),D,up,seed+4)
    window(m,(x0,0,0),(1,0,0),W*.24,1.14,.66,.62,seed+5,False,(1,2),boarded=True); void(m,x0+W*.40,W/2-.06,-.10,he+.2,2.2);
    T=lambda a,b,w=.14,z=.05,bi=.6,**k:timber(m,(a[0],a[1],z),(b[0],b[1],z),w,.12,(0,0,1),bi,r=r,**k); T((x0+.04,.4),(x0+.02,he),.18); T((x0+W*.47,.4),(x0+W*.49,he),.17); T((W/2-.06,.35),(W/2+.07,1.5),.17,bi=.9)
    # the floor above: whole on the left, its beam broken off and hanging on the right
    for x in np.arange(-w2+.15,w2*.15,.46): timber(m,(x,he-.02,-.1),(x+r.normal(0,.02),he-.03,j+.10),.13,.14,(0,1,0),.8,r=r,seg=1)
    timber(m,(-w2-.08,he+.10,j+.05),(w2*.16,he-.02,j+.05),.22,.18,(0,0,1),1.1,r=r,seg=4); timber(m,(w2*.12,he-.04,j),(w2*.80,.66,-.10),.19,.16,(0,0,1),1.4,r=r)
    cut=lambda y:w2*1.10-.20*y+.20*e([y*2.2,0,4]); g=lambda u:up+(rise-.12)*max(0,1-abs(u-w2)/w2)-.1
    def left(u): y=0.; return g(u) if u<w2*.86+.12*e([u*3,1,1]) else max(.06,min(g(u),(w2*1.28-u)*3.2+.3*e([u*3,5,2])))
    wall(m,(-w2,he+.1,j),(1,0,0),w2*1.3,up+rise-.1,seed+7,top=left,bare=[(w2*.60,up*.55,.28,.34)],damp=0,tone=-.95); raw(m,[(-w2*.3,he-.5,-.7),(w2+.02,he-.9,-.7),(w2+.02,H2-.02,-.7),(0,Hr-.35,-.7),(-w2*.3,H2+.6,-.7),(w2+.02,.3,-D+.1),(w2+.02,H2-.02,-D+.1),(0,Hr-.2,-D+.1),(0,.3,-D+.1)],[[0,1,2],[0,2,3],[0,3,4],[8,5,6],[8,6,7]],'ink',.7,(0,0,1))
    z=j+.05; T((-w2+.05,he+.15),(-w2+.05,H2),.17,z); T((-w2,H2+.02),(w2*.10,H2-.06),.16,z); T((w2*.02,he+.2),(w2*.0,Hr-.3),.15,z)
    ov=.34; k=rise/w2; m=h.r; L,R=[Slope((q*(w2+ov),H2-ov*k*.8,j+.30),(q*(w2+ov),H2-ov*k*.8,-D),(0,Hr,j+.36),(0,Hr,-D)) for q in(-1,1)]; look=dict(tone=-1.0,gold='bark'); gone=lambda a,t:a<.84+.10*e([0,t*5,3])
    (thatch if roof=='thatch' else shingles)(m,L,seed+21,moss=.5,**(look if roof=='thatch' else dict(gone=.12,slip=.2))); verge(m,L,0.,seed+30,tone=-.7); rafters(m,R,seed+24,gone,.45,.30,.58); timber(m,L(0,-.02,-.10),L(0,1.02,-.10),.17,.07,(0,0,1),1.2,r=r,seg=4); timber(m,(0,Hr-.04,j+.30),(0,Hr-.12,-D*.9),.16,.15,(1,0,0),1.1,r=r,seg=4)
    if roof=='thatch': ridge(m,(-.08,Hr+.08,j+.34),(-.08,Hr+.05,-D*.55),seed+40,tone=-.6,w=.16,n=6)
    h.solid(x0-.20,-D-.28,W/2+.20,.27); h.body(x0+.1,-D+.1,W*.05,-.1,0,he); h.body(-w2+.1,-D+.1,0,j-.1,he,H2); h.body(W*.05,-D+.1,W/2-.1,-.1,0,.9); h.prism([(-w2+.05,H2,j-.05),(0,H2,j-.05),(0,H2,-D+.1),(-w2+.05,H2,-D+.1),(-.05,Hr-.12,j-.05),(0,Hr-.12,j-.05),(0,Hr-.12,-D+.1),(-.05,Hr-.12,-D+.1)])
    rubble(h.w,W*.24,-.78,1.0,.72,.72,18,seed+60); [stone(h.w,(r.uniform(.1,W/2+.1),.04,r.uniform(.28,.8)),(r.uniform(.10,.17),.075,.11),r) for _ in range(6)]; leaves(h.w,seed+50,(ivyside*(W/2-.4),.1,.05),8,28,(-.08*ivyside,1),(0,0,1),.10,.13); leaves(h.w,seed+51,(ivyside*w2-.3*ivyside,he+.2,j),5,20,(-.1*ivyside,1),(0,0,1),.10,.13); return h
def shell(name,W=4.8,D=3.5,he=1.55,rise=1.6,seed=71,lean=.03,door_u=.64):
    """four walls of field stones, open to the sky, and the rafters that have not come down yet: the cheapest ruin"""
    r=RNG(seed); Hr=he+rise; h=House(name,seed,bent(W,Hr,lean,.10,seed,'x',D,he)); m=h.w; x0=-W/2; e=noise(seed+5,1.7); du=door_u*W; f=lambda u:he-.20+.28*e([u*1.3,0,0])-.55*max(0,1-abs(u-W*.30)/.9); g=lambda u:he-.1+rise*.72*max(0,1-abs(u-D/2)/(D/2))+.12*e([u*2,3,1])
    stones(m,(x0,0,0),(1,0,0),W,he+.2,seed,top=f,open_=[(du-.52,.34,du+.52,9)],moss=.22); [stones(m,(x,0,z),(0,0,q),D,he+rise,seed+1,top=g,moss=.2) for x,z,q in((W/2,0,-1),(x0,-D,1))]; stones(m,(x0+.1,.3,-D+.30),(1,0,0),W-.2,he+.1,seed+2,top=lambda u:he-.25+.25*e([u*1.5,7,0]),moss=.1,big=1.3,ramps=('wall','wall','stone'))
    raw(m,[(x0+.1,.10,-.1),(-x0-.1,.10,-.1),(-x0-.1,.10,-D+.3),(x0+.1,.10,-D+.3)],[[0,1,2],[0,2,3]],'earth',-1.3,(0,1,0)); rubble(m,x0+W*.30,-.95,.95,.65,.55,12,seed+60)
    for q in (-1,1): timber(m,(x0+du+q*.56,0,.05),(x0+du+q*.55,he-.1,.05),.17,.16,(0,0,1),.9,r=r,seg=2)
    timber(m,(x0+du-.85,he-.05,.05),(x0+du+.80,he-.02,.05),.19,.18,(0,0,1),1.2,r=r,seg=3); [timber(m,(x0+du-.62,y,.13),(x0+du+.62,y+d,.13),.15,.04,(0,0,1),1.5,r=r,seg=1) for y,d in((.62,.12),(1.02,-.16))]
    for i,x in enumerate((.14,.40,.62,.90)):             # pairs that still lean on each other; one has lost its mate
        X=x0+W*x; top_=(X+r.normal(0,.05),Hr-.05,-D/2); timber(h.r,(X,he-.06,.12),top_,.13,.12,(0,.6,.6),1.0,r=r,bend=.02); i!=1 and timber(h.r,(X,he-.06,-D+.1),top_,.13,.12,(1,0,0),.5,r=r,bend=.02)
    timber(h.r,(x0+W*.08,Hr-.03,-D/2),(x0+W*.66,Hr-.10,-D/2),.14,.14,(0,.5,.8),1.3,r=r,seg=4); [timber(h.r,(x0+W*a,he+rise*t,-D/2*t+.10),(x0+W*b,he+rise*t-.04,-D/2*t+.10),.05,.04,(0,.6,.6),1.4,r=r,seg=2) for a,b,t in((.10,.44,.32),(.36,.68,.56))]
    h.solid(x0-.20,-D-.28,W/2+.20,.27); h.body(x0+.1,-D+.1,W/2-.1,-.1,0,he-.35); leaves(m,seed+50,(W/2-.5,.1,.08),7,22,(-.1,1),(0,0,1),.10,.13,high=he-.1); leaves(m,seed+51,(x0+.3,.1,.08),5,16,(.1,1),(0,0,1),.10,.10,high=he-.1); return h
# ================================================================================================================ the houses
HOMES=dict(
 oh_dwelling=lambda n:long(n,lit=(1,1,0),shed=(1,5.6,-.35,-3.0,1.5,2.05,1.35,201)),
 oh_barn=barn,
 oh_byre=byre,
 oh_far=lambda n:gable(n,W=3.7,D=3.6,he=1.95,up=1.0,rise=2.2,seed=14,lit=(1,0),roof='shingle',lean=-.05,ivyside=-1,flue=3.6),
 oh_cot=lambda n:gable(n,W=3.9,D=3.8,he=1.95,up=.42,rise=2.15,seed=36,j=.22,lit=(0,0),roof='shingle',lean=-.05,ivyside=-1,flue=0,door_at=2.9,boarded=1,bar=True,shed=(-1,3.9,-.5,-2.9,1.2,1.85,1.25,301,'boards','thatch')),
 # the rest of the Lych Lane: two that are lived in, or were till lately, and three that the silence has been in
 oh_tall=lambda n:gable(n,W=3.5,D=3.9,he=2.1,up=1.25,rise=2.0,seed=23,j=.30,lit=(1,1),lean=.045,ivyside=1,flue=0,door_at=2.55,shed=(-1,3.5,-.3,-2.8,1.35,1.95,1.3,401,'stones','shingle')),
 oh_low=lambda n:long(n,W=6.0,D=3.7,he=1.66,rise=1.75,seed=44,lit=(0,1,0),roof='shingle',door_u=.68,dormer=0,lean=.035,hood=True,ivyside=1,chim=.24,shed=(-1,6.0,-.4,-2.7,1.3,1.6,1.1,411,'boards','thatch')),
 oh_fallen=lambda n:fallen(n,chim=.38),
 oh_torn=torn,
 oh_shell=shell,
 # the Almonry: the house where bread was given out, the bakers' house, and others of each sort, so that no picture shows one twice
 oh_alms=lambda n:long(n,W=8.2,D=3.9,he=1.95,rise=2.25,seed=302,lit=(1,0,1),door_u=.34,dormer=.30,lean=.02,hood=True,ivyside=1,chim=.36,give=.68),
 oh_bake=lambda n:long(n,W=8.8,D=4.0,he=1.9,rise=1.9,seed=318,lit=(1,1,0),roof='shingle',door_u=.16,dormer=0,lean=-.02,hood=False,ivyside=-1,chim=.05,shed=(1,8.8,-.03,-3.0,1.6,1.9,1.3,431,'stones','shingle')),
 oh_wide=lambda n:long(n,W=6.6,D=3.8,he=1.72,rise=2.2,seed=333,lit=(0,1,0),door_u=.44,dormer=.24,lean=.04,hood=True,ivyside=1,chim=-.36),
 oh_slim=lambda n:gable(n,W=3.3,D=3.7,he=2.0,up=1.1,rise=2.3,seed=347,j=.28,lit=(0,1),roof='shingle',lean=-.04,ivyside=1,flue=0,door_at=2.35,shed=(1,3.3,-.5,-2.8,1.5,1.9,1.2,441,'boards','thatch')),
 oh_fallen_b=lambda n:fallen(n,W=6.2,D=3.8,he=1.7,rise=1.8,seed=358,gap=(.14,.50),lean=.04,roof='shingle',door_u=.78,sag=.6,wallof='stones',ivyside=1),
 oh_torn_b=lambda n:torn(n,W=3.8,D=3.9,he=1.9,up=.9,rise=2.1,seed=371,lean=.05,roof='shingle',ivyside=-1),
 oh_shell_b=lambda n:shell(n,W=5.8,D=3.9,he=1.7,rise=1.5,seed=383,lean=-.03,door_u=.72))
_made={}
def home(name):
    if name not in _made: _made[name]=HOMES[name](name)
    return _made[name]
def put(p,x,z,yaw,side=1):             # a point of the house, where it stands: mirrored first (side -1), then turned
    a=np.radians(yaw); c,s=np.cos(a),np.sin(a); X,Z=p[0]*side,p[1]; return round(float(x+c*X+s*Z),2),round(float(z-s*X+c*Z),2)
def plan(name,x,z,yaw,side=1): return [[list(put(p,x,z,yaw,side)) for p in q] for q in home(name).plan]
# ---------------------------------------------------------------------------------------------------------------- small things that tell of somebody, and of hunger
def oven(m):                           # a hump of clay on field stones; cold, swept, the peel leans beside it, nothing on its shelf
    r=RNG(41); [stone(m,(np.cos(a)*.74,.14+.25*k,np.sin(a)*.62),(.21,.15,.17),r,turn=16) for k in range(3) for a in np.arange(k*.2-.4,PI+.4,.46)]; brick(m,(0,.40,0),(.62,.36,.5),(0,0,0),'wall',-1.5); m.add(ell((0,.80,-.05),(.78,.74,.68),cut=(0,1),nu=16,nv=7),'linen',bias=-.2)
    [m.add(ell((.73*np.cos(b)*np.sin(a),.80+.70*np.sin(b),-.05+.63*np.cos(b)*np.cos(a)),(r.uniform(.10,.20),r.uniform(.06,.11),.05),(-np.degrees(b),np.degrees(a),0),nu=6,nv=4),r.choice(['linen','sack','moss']),bias=r.choice((-1.3,-.7,.6))) for k in range(10) for a,b in((r.uniform(-1.4,1.4),r.uniform(.15,1.2)),)]
    m.add(tube([(.10,.95,.60),(.16,1.15,.50),(.12,1.33,.33),(.20,1.46,.10)],[.02,.028,.022,.010],4),'char',bias=-.4); m.add(ell((0,.97,.55),(.29,.25,.10),nu=10,nv=5),'ink',bias=.4); m.add(ell((0,.80,.60),(.24,.03,.06),nu=8,nv=4),'dust',bias=-1.4)
    [stone(m,(np.cos(a)*.34,.88+np.sin(a)*.32,.58),(.10,.09,.12),r,'stone',.4) for a in np.linspace(0,PI,7)]; m.add(ell((0,.75,.74),(.48,.06,.20),pw=3.4,nu=10,nv=5),'stone',bias=.6); m.add(tube([(.22,1.42,-.22),(.24,1.75,-.25),(.29,1.92,-.25)],[.14,.11,.12],7),'wall',bias=.2); m.add(ell((.29,1.92,-.25),(.08,.012,.08),nu=6,nv=3),'ink')
    m.add(tube([(-.86,.02,.42),(-.62,1.30,.05)],[.024,.020],5),'wood',bias=1.8); brick(m,(-.60,1.42,.02),(.13,.17,.015),(14,0,-10),'wood',1.4)
def supper(m,v=0):                     # a long table under the open sky: laid for more than live here, a stool for each, and nothing on the plates
    r=RNG(60+v); L=(1.12,1.36)[v]; n=(4,5)[v]
    for z in (-.29,-.10,.10,.29): timber(m,(-L,.70,z),(L,.70+r.normal(0,.012),z),.20,.05,(0,1,0),r.choice((.5,.9,1.3)),r=r,bend=.004)
    timber(m,(-L,.655,.385),(L,.655,.385),.10,.03,(0,0,1),.2,r=r,bend=.004)
    for x in (-L*.78,L*.78): [timber(m,(x,0,z*1.15),(x,.68,z*.8),.10,.09,(0,0,1),.3,r=r,seg=1) for z in(.33,-.33)]
    for k in range(n):
        x=-L+.30+(2*L-.6)*k/(n-1)
        for q in (1,-1):
            c=A([x+r.normal(0,.03),.735,q*.235+r.normal(0,.015)]); m.add(ell(c,(.115,.012,.10),nu=9,nv=4),'bone',bias=.2); m.add(ell(c+(0,.010,0),(.075,.006,.065),nu=8,nv=3),'bone',bias=-1.7)      # bare: one sees the bottom
            brick(m,c+(.165,.0,0),(.010,.006,.075),(0,r.uniform(-9,9),0),'iron',2.)
        if r.random()<.7: c=A([x+.13,.73,0.]); m.add(tube([c,c+(0,.09,0)],[.045,.052],6),'wood',bias=1.6); m.add(ell(c+(0,.09,0),(.040,.006,.040),nu=6,nv=3),'ink')
    for k in range(n):                 # stools: one has fallen over
        x=-L+.36+(2*L-.72)*k/(n-1)+r.normal(0,.04); z=.66+r.uniform(0,.08); down=k==(1,3)[v]
        if down: m.add(tube([(x-.06,.18,z+.12),(x+.06,.20,z+.16)],[.18,.18],8),'wood',bias=.9); [m.add(tube([(x+.05,.2+a,z+.14+b),(x+.38,.16+a*1.3,z+.12+b)],[.026,.020],4),'wood',bias=1.4) for a,b in((.1,0),(-.09,.08),(-.09,-.08))]; continue
        m.add(ell((x,.42,z),(.18,.035,.15),pw=3,nu=8,nv=4),'wood',bias=r.choice((.6,1.,1.4))); [m.add(tube([(x+a*.10,.40,z+b*.09),(x+a*.15,0,z+b*.13)],[.028,.022],4),'wood',bias=.5) for a,b in((1,.8),(-1,.8),(0,-1))]
def trough(m):                         # a hollowed trunk on two stones: licked dry
    r=RNG(66); n=9; U=np.linspace(-.92,.92,n); g=noise(67,1.5); O=[(-.30,.46),(-.34,.28),(-.20,.12),(.20,.12),(.34,.28),(.30,.46),(.21,.45),(.15,.27),(-.15,.27),(-.21,.45)]; P=A([[(x,y*(1+.05*g([x,k,0])),z*(1+.10*g([x*2,k,1]))) for z,y in O] for k,x in enumerate(U)])
    for a in range(10): b=(a+1)%10; raw(m,A([P[i,k] for i in range(n) for k in(a,b)]),[f for i in range(n-1) for f in([2*i,2*i+1,2*i+3],[2*i,2*i+3,2*i+2])],'ink' if a in(6,7,8) and a!=6 else 'bark',[(.4 if a==7 else 1.4)+r.choice((-.2,.2)) if a in(7,8) else (1.9 if a in(5,9) else .5+r.choice((-.4,0,.4))) for i in range(n-1) for _ in(0,1)],(0,1,.4) if a in(5,6,7,8,9) else (0,.1,O[a][0]+O[b][0]))
    for i,q in((0,-1),(n-1,1)): raw(m,P[i],[[0,k,k+1] for k in range(1,5)],'wood',1.3,(q,0,0)); raw(m,P[i]+A([-q*.05,0,0]),[[9,0,5],[9,5,6],[9,6,7],[9,7,8]],'wood',.9,(-q,.3,0))
    [stone(m,(x,.06,z),(.13,.11,.12),r) for x in(-.6,.58) for z in(-.12,.15)]
def sacks(m,v=0):                      # emptied to the last grain: two still gape, one lies as it fell
    r=RNG(70+v)
    for k,(x,z,a,q,l) in enumerate(((-.40,-.02,20,1.,9),(.06,-.12,-28,1.15,-7)) if not v else ((-.16,0,-24,1.05,-10),)):
        c=A((x,0,z)); R=ry(a)@rz(l); T=[(0,.17),(.07,.23),(.17,.22),(.25,.16),(.31,.19)]; n=11; g=noise(500+17*k+v,1.); V=[c+R@A([q*w*(1+.20*g([np.cos(t)*2,np.sin(t)*2,j]))*np.cos(t),q*y*(1+.10*np.sin(2*t+k)),q*w*.85*np.sin(t)]) for j,(y,w) in enumerate(T) for t in np.linspace(0,2*PI,n,endpoint=False)]; F=grid(n,5)
        m.add((V,F),'sack',bias=-1.0,flat=True); m.add(ell(c+R@A([0,.285*q,0]),(.165*q,.02,.14*q),(0,a,l),nu=9,nv=3),'ink',bias=.6)
    g=noise(540+v,3.); x,z,a=(.50,.12,48) if not v else (.36,.12,40); U=np.linspace(-1,1,8); Q=A([[(.30*u,.03+.05*(1-w*w)*(1+.6*g([u*2,w*2,0])),.20*w*(1-.25*max(0,u))) for u in U] for w in(-1,-.4,.3,1)]); V,F,C=cells(Q); raw(m,V@ry(a).T+A((x,0,z)),F,'sack',[-1.1+r.choice((-.5,0,.5)) for _ in C],(0,1,.3))
def beds(m):                           # a kitchen garden: four long beds with woven edges, heaped with earth, and what nobody could eat still stands in them
    r=RNG(80)
    for k in range(4):
        z=-1.25+.82*k; L=1.32+r.uniform(-.06,.08); d=.23; x0=r.normal(0,.05); g=noise(81+k,2.2); U=np.linspace(-L,L,9); Q=(-1,-.45,.45,1)
        P=A([[(x0+u,(.13 if abs(q)==1 else .21)*(1+.14*g([u*2,q,0]))*(1-.35*(abs(u)>L-.05)),z+d*q) for u in U] for q in Q]); V,F,C=cells(P); raw(m,V,F,'earth',[(.9,1.5,.5)[a]+r.choice((-.25,0,.25)) for a,b in C],(0,1,.2))
        for q in (1,-1):                # the edge: stakes, and withies round them
            for u in np.linspace(-L,L,6): m.add(tube([(x0+u,-.02,z+q*(d+.04)),(x0+u+r.normal(0,.015),.21+r.uniform(0,.07),z+q*(d+.05))],[.026,.020],4),'wood',bias=1.3)
            for y,b in ((.06,-2.6),(.15,-1.9)): m.add(tube([(x0+u,y+r.normal(0,.008),z+q*(d+.045+.022*(-1)**i)) for i,u in enumerate(np.linspace(-L-.03,L+.03,5))],[.042]*5,4),'wicker',bias=b)
        for q in (1,-1): m.add(tube([(x0+q*(L+.03),.10,z-d-.03),(x0+q*(L+.06),.11,z+d+.03)],[.055,.055],4),'wicker',bias=-2.1)
        dug=(1,4,2,0)[k]; X=np.linspace(-L+.2,L-.2,6)
        for i,u in enumerate(X):       # in one place of each bed somebody has dug; what came up lies beside it
            if i in(dug,(dug+3)%6 if k%2 else dug): m.add(ell((x0+u,.215,z),(.15,.012,.13),nu=8,nv=3),'ink',bias=.5); m.add(ell((x0+u+.19,.22,z+.05),(.10,.07,.10),nu=6,nv=4),'earth',bias=1.9); continue
            if k in(0,2):              # cabbages, cut: the stump and its lowest leaves
                m.add(tube([(x0+u,.18,z),(x0+u+r.normal(0,.01),.30,z)],[.030,.034],5),'bone',bias=-1.2)
                for a in np.arange(0,2*PI,2*PI/5): a+=r.uniform(-.3,.3); c,q=np.cos(a),np.sin(a); raw(m,[(x0+u+.03*c,.21,z+.03*q),(x0+u+.14*c-.06*q,.26,z+.14*q+.06*c),(x0+u+.20*c,.22,z+.19*q),(x0+u+.14*c+.06*q,.26,z+.14*q-.06*c)],[[0,1,2],[0,2,3]],'moss',r.choice((.5,1.1,1.6)),(0,1,0))
            elif k==1: [m.add(tube([(x0+u+q*.10,.16,z-.05),(x0+u+q*.02,.52+r.uniform(0,.08),z)],[.014,.010],3),'wood',bias=1.8) for q in(1,-1)]      # the poles for the beans
            else: [m.add(tube([(x0+u+a,.18,z+b),(x0+u+a*1.8,.30+r.uniform(0,.06),z+b*1.6)],[.012,.006],3),'wicker',bias=.9) for a,b in((.03,.02),(-.04,.03),(.0,-.05))]
    m.add(tube([(x0+1.02,.02,1.62),(x0+.62,.60,1.38)],[.020,.018],5),'wood',bias=1.9); m.add(ell((x0+1.06,.06,1.64),(.11,.14,.03),(20,30,25),nu=7,nv=4),'iron',bias=1.2)
def rack(m):                           # a rack for hay, two hurdles leaning on each other: not a blade between the bars
    r=RNG(90)
    for q in (1,-1):
        for u in np.linspace(-.95,.95,9): m.add(tube([(u,.38,q*.07),(u+r.normal(0,.02),1.16+r.uniform(-.04,.05),q*.42)],[.022,.018],4),'wood',bias=r.choice((.8,1.3,1.8)))
        timber(m,(-1.05,.40,q*.08),(1.05,.37,q*.08),.09,.07,(0,0,q),1.,r=r); timber(m,(-1.08,1.06,q*.38),(1.06,1.10,q*.38),.09,.07,(0,0,q),1.5,r=r)
    for u in (-.98,.98): [timber(m,(u,0,q*.34),(u,1.0,-q*.14),.10,.09,(0,0,1),.6,r=r,seg=1) for q in(1,-1)]
    for _ in range(7): a=r.uniform(0,PI); x,z=r.uniform(-.9,.9),r.uniform(.2,.6); m.add(tube([(x,.03,z),(x+.16*np.cos(a),.035,z+.16*np.sin(a))],[.010,.008],3),'wicker',bias=1.2)
def threshing(m):                      # a floor of beaten clay, swept to the last grain: a flail, a shallow basket with nothing in it, a broom
    r=RNG(91); m.add(tube([(-1.05,.035,.35),(-.10,.045,-.05)],[.026,.022],5),'wood',bias=1.9); m.add(tube([(-.10,.05,-.05),(-.02,.05,.02)],[.012,.012],4),'leather',bias=.8); m.add(tube([(-.02,.05,.02),(.18,.05,.48)],[.042,.036],6),'wood',bias=1.3)
    c=A((.95,.05,-.25)); m.add(ell(c,(.44,.05,.36),nu=14,nv=4),'wicker',bias=-.2); m.add(ell(c+(0,.045,0),(.36,.012,.29),nu=12,nv=3),'wicker',bias=-1.5); m.add(tube([c+(.43*np.cos(a),.06,.35*np.sin(a)) for a in np.linspace(0,2*PI,13)],[.036]*13,4),'wicker',bias=.9)
    m.add(tube([(.30,.04,-.95),(1.25,.05,-1.10)],[.020,.018],5),'wood',bias=1.5); [m.add(tube([(.32,.05,-.95+.02*i),(-.02+r.uniform(-.05,.05),.03,-.90+.07*i)],[.016,.008],3),'wicker',bias=r.choice((.1,.8))) for i in range(-3,4)]
    for _ in range(16): a=r.uniform(0,PI); t,q=r.uniform(0,2*PI),r.uniform(.5,1.7); x,z=q*np.cos(t),q*.7*np.sin(t); m.add(tube([(x,.02,z),(x+.14*np.cos(a),.022,z+.14*np.sin(a))],[.008,.006],3),'wicker',bias=r.choice((.7,1.3)))
def drywall(m,v=0):                    # field stones without mortar, 2.25 m of it: no course is level, its crown has slipped, and it may be seen from both sides
    r=RNG(95+v); g=noise(96+v,1.3); L=1.125; top=(lambda u:.84+.16*g([u*1.6,0,0]),lambda u:.88-.44*np.exp(-((u-.25)/.34)**2)+.10*g([u*2,0,0]))[v]; y=0.; brick(m,(0,.22,0),(L-.02,.22,.15),(0,0,0),'wall',-1.9)
    while y<1.05:
        h=r.uniform(.19,.27); u=-L-r.uniform(0,.06)
        while u<L-.05:
            w=min(r.uniform(.28,.56)*(1.1-.25*y),L+.05-u); c=u+w/2; u+=w; Y=y+h/2+.05*g([c,y,1])
            if Y<top(c): m.add(ell((c,Y,r.normal(0,.025)),(w/2+.02,h/2+.02,(.33-.10*Y)*r.uniform(.9,1.1)),(r.uniform(-7,7),r.uniform(-9,9),r.uniform(-8,8)),pw=r.uniform(2.4,3.3),nu=8,nv=5),'moss' if Y+h>top(c) and r.random()<.45 else r.choice(['stone','wall','wall','stone']),bias=r.choice((-.9,-.4,.1,.4)))
        y+=h
    for _ in range((3,7)[v]): a=r.choice((-1,1)); stone(m,(r.uniform(-.4,.9) if v else r.uniform(-1,1),.05,a*r.uniform(.36,.58)),(r.uniform(.09,.17),.08,.11),r,turn=60,nu=6,nv=4)
def fence(m,L=2.4,seed=6,gone=.13):    # pales that somebody has split, two rails; some have gone into the stove
    r=RNG(seed)
    for y in(.30,.68): timber(m,(-L/2-.06,y+r.normal(0,.03),-.05),(L/2+.06,y+r.normal(0,.05),-.05),.08,.05,(0,0,1),.5,r=r,seg=3)
    for x in np.arange(-L/2+.06,L/2,.21):
        if r.random()<gone: continue
        h=r.uniform(.66,.98); t=r.normal(0,.05); timber(m,(x,-.03,0),(x+t,h,.02),r.uniform(.09,.15),.05,(0,0,1),r.choice((.6,1.,1.5)),r=r,seg=1)
    timber(m,(-L/2,-.05,-.08),(-L/2+r.normal(0,.05),1.08,-.08),.13,.12,(0,0,1),1.2,r=r,seg=2)
def board(m):                          # the long table of the poor, five metres of it under the open sky; benches for twenty, two bowls, and nothing in them
    r=RNG(110); L=2.55
    for z in (-.30,-.10,.10,.30):
        c=r.uniform(-.5,.5)
        for a,b in((-L,c-.02),(c+.02,L)): timber(m,(a+r.uniform(-.06,.04),.72,z),(b,.72+r.normal(0,.012),z),.20,.05,(0,1,0),r.choice((.4,.8,1.2)),r=r,bend=.003,seg=2)
    timber(m,(-L,.67,.40),(L,.67,.40),.09,.03,(0,0,1),.1,r=r,bend=.003)
    for x in (-L*.84,0,L*.84): [timber(m,(x,0,z*1.15),(x,.69,z*.8),.11,.09,(0,0,1),.3,r=r,seg=1) for z in(.34,-.34)]
    for a,b in((-L+.1,-.15),(.35,L-.2)):
        timber(m,(a,.40,.74),(b,.39,.74),.22,.06,(0,1,0),r.choice((.8,1.2)),r=r,bend=.004,seg=2); [timber(m,(x,0,.74),(x,.38,.74),.16,.07,(0,0,1),.3,r=r,seg=1) for x in(a+.25,b-.25)]
    bowl(m,(-1.7,.75,.16),.13,r); bowl(m,(.9,.75,.22),.13,r); bowl(m,(1.75,.75,-.05),.13,r,True)
def bare(m):                           # a table from which bread was given out: two empty baskets, a knife and a bowl
    r=RNG(115); L=1.15
    for z in (-.30,-.10,.10,.30): timber(m,(-L+r.uniform(-.04,.04),.76,z),(L,.76+r.normal(0,.012),z),.20,.05,(0,1,0),r.choice((.4,.8,1.2)),r=r,bend=.004,seg=2)
    timber(m,(-L,.71,.40),(L,.71,.40),.10,.03,(0,0,1),.2,r=r,bend=.004)
    for x in (-L*.8,L*.8): [timber(m,(x,0,z*1.15),(x,.73,z*.8),.10,.09,(0,0,1),.3,r=r,seg=1) for z in(.34,-.34)]
    for x,z,a in((-.62,-.02,12),(.18,-.10,-20)): c=A((x,.79,z)); m.add(tube([c,c+A([0,.07,0]),c+A([0,.13,0])],[.17,.22,.25],10),'wicker',bias=r.uniform(-1.3,-.7)); m.add(ell(c+A([0,.135,0]),(.215,.012,.20),(0,a,0),nu=10,nv=3),'ink',bias=.9); m.add(tube([c+A([.24*np.cos(t),.14+.13*np.sin(t),.05]) for t in np.linspace(0,PI,6)],[.016]*6,4),'wicker',bias=.9)
    brick(m,(.66,.795,.12),(.14,.006,.018),(0,24,0),'iron',2.2); brick(m,(.80,.80,.06),(.05,.014,.016),(0,24,0),'wood',1.6); bowl(m,(.92,.78,-.16),.11,r)
def bowls(m,v=0):                      # everybody put down a bowl to keep their place; they stand in line still
    r=RNG(120+v); n=(11,7)[v]
    for i in range(n):
        x=-2.2+.42*i+r.normal(0,.05); z=.28*np.sin(i*.55+v)+r.normal(0,.05); i==(6,2)[v] or bowl(m,(x,.0,z),r.uniform(.105,.145),r,i in((3,9),(4,))[v])
def stand(m,v=0):                      # a bay of a hall whose roof is gone: 2.25 m; its post stands at the left, so that bays go side by side
    r=RNG(130+v); W=2.25; x0=-W/2; H=(2.2,1.25,2.05,2.1)[v]; e=noise(140+v,2.3); top=(lambda u:H-.06+.05*e([u*2,0,0]),lambda u:max(.30,.62+.25*e([u*2,0,0])+1.1*max(0,1-u/.7)),lambda u:H-.06-max(0,u-1.3)*.75+.06*e([u*3,0,0]),lambda u:H-.06+.05*e([u*2,0,0]))[v]
    footing(m,(x0,0,0),(1,0,0),W,.55,130+v); wall(m,(x0,.38,-.02),(1,0,0),W,H-.3,150+v,top=lambda u:max(.05,top(u)-.38),bare=[((1.55,.95,.30,.34),(.9,.40,.34,.22),(.62,.95,.28,.36),(1.9,.5,.22,.26))[v]],tone=-.95)
    timber(m,(x0+.04,.30,.05),(x0+.04+r.normal(0,.03),H+(.10,.55,.16,.08)[v],.05),.19,.15,(0,0,1),.7,r=r)
    if v in(0,3): timber(m,(x0-.05,H+.02,.05),(-x0+.05,H-.02,.05),.19,.18,(0,0,1),1.1,r=r)
    if v==2: timber(m,(x0-.05,H+.02,.05),(x0+1.35,H-.03,.05),.19,.18,(0,0,1),1.1,r=r); timber(m,(x0+1.25,H-.05,.10),(x0+2.0,.42,.20),.15,.13,(0,0,1),1.3,r=r)
    if v==1: rubble(m,x0+1.45,.02,.75,.42,.40,8,160)
    if v==3: window(m,(x0,0,0),(1,0,0),W*.55,1.18,.74,.66,170,False,(2,1),boarded=True)
THINGS=dict(oh_bare=bare,oh_board=board,oh_bowls=bowls,oh_bowls_b=lambda m:bowls(m,1),oh_bay=stand,oh_bay_b=lambda m:stand(m,1),oh_bay_c=lambda m:stand(m,2),oh_bay_d=lambda m:stand(m,3),oh_oven=oven,oh_supper=supper,oh_supper_b=lambda m:supper(m,1),oh_sacks=sacks,oh_sacks_b=lambda m:sacks(m,1),oh_beds=beds,oh_trough=trough,oh_rack=rack,oh_threshing=threshing,oh_wall=drywall,oh_wall_b=lambda m:drywall(m,1),oh_steps=steps,oh_fence=fence,oh_fence_b=lambda m:fence(m,2.4,9,.2),oh_fence_c=lambda m:fence(m,2.4,23,.34))
# ---------------------------------------------------------------------------------------------------------------- the ground round them, for the pieces of the maps
def blob(x,z,rx_,rz_,seed,n=14,rag=.28):       # a patch with an edge nobody has built
    g=RNG(seed); a=np.linspace(0,2*PI,n,endpoint=False); k=1+g.uniform(-rag,rag,n); return [(round(float(x+rx_*q*np.cos(t)),2),round(float(z+rz_*q*np.sin(t)),2)) for t,q in zip(a,k)]
def trodden(pts,w,seed):                     # a way, broad here, narrow there: circles
    g=RNG(seed); out=[]
    for (ax,az),(bx,bz) in zip(pts,pts[1:]): n=max(1,round(np.hypot(bx-ax,bz-az)/.8)); out+=[(round(float(ax+(bx-ax)*i/n+g.normal(0,.10)),2),round(float(az+(bz-az)*i/n+g.normal(0,.10)),2),round(float(w/2*g.uniform(.78,1.2)),2)) for i in range(n)]
    return out
if __name__=='__main__':
    import sys
    for n in HOMES:
        if len(sys.argv)<2 or sys.argv[1] in n: home(n).save()
    for n,b in THINGS.items():
        if len(sys.argv)<2 or sys.argv[1] in n: m=Model(n); m.skinned=False; b(m); m.save(False)
