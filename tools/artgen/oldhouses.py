"""Look proposals for act 1: houses that somebody built by hand and nobody has kept straight. One builder for the crooked village (whole) and for the ruins
(roof and walls take a function that says where nothing is left). Every house is bent as a whole after it is built, so no edge of it stays level.
House space: front at z=0, x along the front, the back at z=-D. `python3 oldhouses.py` writes the meshes; looks_act1.py puts them on a stage."""
import numpy as np
from kit import *
from laneprops import lay
from graveprops import courses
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
def timber(m,a,b,w=.13,d=.11,out=(0,0,1),bias=.7,ramp='wood',bend=.03,r=None,seg=4,taper=1.):
    """a hewn beam: never straight, never equally broad"""
    a,b=A(a,float),A(b,float); r=r or RNG(int(abs(a@[91,37,53]+b@[17,71,29])*100)); t=unit(b-a); o=unit(A(out,float)-t*(unit(out)@t)); s=np.cross(t,o); L=np.linalg.norm(b-a); V=[]; bow=r.uniform(-1,1)*bend*max(L,.6)
    for k in range(seg+1):
        u=k/seg; c=a+(b-a)*u+s*(bow*np.sin(PI*u)+r.normal(0,.008)); q=w/2*r.uniform(.84,1.16)*(1+(taper-1)*u)
        V+=[c-s*q-o*d/2,c-s*q*.9+o*d/2,c+s*q*.9+o*d/2,c+s*q-o*d/2]
    F=[];B=[]
    for k in range(seg):
        for e in range(4): p,q=k*4+e,k*4+(e+1)%4; F+=[[p,q,q+4],[p,q+4,p+4]]; B+=[bias+(.0,.25,.0,-.6)[(e+1)%4]*1.+(.35 if e==1 else 0)]*2
    for p in (0,seg*4): F+=[[p,p+1,p+2],[p,p+2,p+3]]; B+=[bias+.8]*2
    V=A(V); c=V.mean(0); F=A(F); n=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); mid=V[F].mean(1); ax=a+np.outer(((mid-a)@t),t); s_=((mid-ax)*n).sum(1); e_=np.arange(len(F))>=len(F)-4; s_[e_]=(n[e_]*(mid[e_]-c)).sum(1); F[s_<0]=F[s_<0][:,::-1]
    raw(m,V,F,ramp,B)
def stone(m,c,r,rnd,ramp=None,bias=None,turn=25):
    m.add(ell(c,r,(rnd.uniform(-1,1)*turn*.4,rnd.uniform(-1,1)*turn,rnd.uniform(-1,1)*turn*.5),pw=rnd.uniform(2.6,3.8),nu=9,nv=6),ramp or rnd.choice(['stone','stone','wall','wall','stone']),bias=rnd.choice((-1.1,-.6,-.1,.4)) if bias is None else bias)
def rubble(m,c,rx_,rz_,h,n,seed,ramps=('stone','stone','wall','sack','wood')):   # a slope of what has come down, highest at the back
    r=RNG(seed); g=noise(seed,2.); nu=14; T=np.linspace(0,2*PI,nu+1); Q=np.linspace(0,1,6); P=A([[[c[0]+rx_*q*np.cos(t)*(1+.14*np.sin(3*t+seed)),c[1]+h*(1-q)**1.2*(1+.25*g([q*2,t,0])),c[2]+rz_*q*np.sin(t)] for t in T] for q in Q]); V,F,C=cells(P); raw(m,V,F,'earth',[-.2+.5*((j*7+i*3)%3) for j,i in C],(0,1,.3))
    for _ in range(n):
        t,q=r.uniform(0,2*PI),np.sqrt(r.random()); s=r.uniform(.06,.21)*(1.25-.6*q); x=(c[0]+rx_*q*np.cos(t),c[1]+h*(1-q)**1.2+s*.25,c[2]+rz_*q*np.sin(t)); k=r.choice(ramps)
        if k=='wood': a=r.uniform(0,PI); L=r.uniform(.25,.7); e=A([np.cos(a)*L,r.uniform(-.05,.25),np.sin(a)*L]); timber(m,A(x)-e,A(x)+e,.10,.09,(0,1,.4),bias=r.uniform(.2,1.4),r=r,seg=2)
        else: stone(m,x,(s*r.uniform(.9,1.6),s*r.uniform(.55,.9),s),r,k,None if k!='sack' else r.uniform(-1.4,-.2),turn=60)
def leaves(m,seed,start,n,steps,go=(0,1),out=(0,0,1),z=.09,spread=.16,ramp='moss',size=.085):
    """ivy: runners that branch up a wall; start and way in x,y (or along any two axes by `out`)"""
    r=RNG(seed); V=[];F=[];B=[]; o=unit(out); ax=unit(np.cross((0,1,0),o)); up=np.cross(o,ax)
    for _ in range(n):
        p=A(start,float)+ax*r.normal(0,spread*2); d=A(go,float)
        for k in range(int(steps*r.uniform(.4,1.))):
            d=.8*d+.2*A(go)+r.normal(0,.42,2); p=p+(ax*d[0]+up*d[1])*.075
            if p[1]<.05: p[1]=.05
            for _ in range(2):
                q=p+ax*r.normal(0,spread*.5)+up*r.normal(0,spread*.5)+o*(z+r.uniform(0,.05)); s=size*r.uniform(.7,1.3); b=len(V); t=o*.4+r.normal(0,.35,3); e1=unit(np.cross(t,up)+1e-3)*s; e2=unit(np.cross(e1,t))*s*1.1; V+=[q-e1,q-e2,q+e1,q+e2]; F+=[[b,b+1,b+2],[b,b+2,b+3]]; B+=[r.choice((-1.3,-.6,.1,.9))]*2
    raw(m,V,F,ramp,B,o+A([0,.5,0]))
def root(m,pts,w,seed,ramp='bark',bias=.4):
    r=RNG(seed); p=A(pts,float); u=np.linspace(0,1,len(p)); U=np.linspace(0,1,len(p)*4); q=np.stack([np.interp(U,u,p[:,i]) for i in range(3)],1); k=np.ones(5)/5; q[2:-2]=np.stack([np.convolve(q[:,i],k,'valid') for i in range(3)],1); q[1:-1]+=r.normal(0,.03,(len(q)-2,3))
    m.add(tube(q,[w*(1-.75*x)*r.uniform(.85,1.15) for x in U],7),ramp,bias=bias); m.add(tube(q+A([0,w*.7,w*.2]),[w*.45*(1-.8*x) for x in U],5),'moss',bias=-.3)
# ---------------------------------------------------------------------------------------------------------------- walls
def wall(m,o,ax,W,H,seed,top=None,open_=(),bare=(),burst=None,cell=.085,tone=-.75,ramp='sack',damp=1.):
    """plaster on wattle from point o along ax. top(u): where it ends; open_: rects u0,y0,u1,y1; bare: (u,y,ru,ry) where the plaster is off; burst(u,y): no wall left"""
    o=A(o,float); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); ni,nj=max(2,round(W/cell)),max(2,round(H/cell)); g=noise(seed,1.5); f=noise(seed+1,5.); h=noise(seed+2,2.6); top=top or (lambda u:H)
    u_=np.linspace(0,W,ni+1); y_=np.linspace(0,H,nj+1); P=np.zeros((nj+1,ni+1,3))
    for j,y in enumerate(y_):
        for i,u in enumerate(u_): t=top(u); yy=min(y,t); P[j,i]=o+ax*u+A([0,yy,0])+n*(.055*g([u,yy,0])+.03*np.sin(PI*min(1,yy/H)))
    cu,cy=(u_[1:]+u_[:-1])/2,(y_[1:]+y_[:-1])/2
    def state(u,y):
        if y>top(u)+.02: return 0
        if any(a<u<c and b<y<d for a,b,c,d in open_): return 0
        if burst and burst(u,y+.05*f([u,y,3.])): return 0
        if any(((u-a)/c)**2+((y-b)/d)**2+.55*f([u,y,0])<1 for a,b,c,d in bare): return 2
        return 1
    S=[[state(u,y) for u in cu] for y in cy]; V,F,C=cells(P,[[s==1 for s in q] for q in S]); B=[]; R=[]
    for j,i in C[::2]:
        u,y=cu[i],cy[j]; q=h([u,y,0]); b=tone+(.45 if q>.55 else -.55 if q<-.6 else 0)-(damp*.7 if y+o[1]<.75+.2*f([u,0,0]) else 0)-(.6 if top(u)-y<.22 else 0)
        near=any(0<=j+a<nj and 0<=i+c<ni and S[j+a][i+c]==2 for a,c in((1,0),(0,1),(0,-1))); b+=.7 if near else 0; B+=[b]*2; R+=['moss' if damp and y+o[1]<.42+.35*h([u*.8,0,5]) and f([u,y,1])>.15 else ramp]*2
    raw(m,V,F,R,B,n)
    V,F,C=cells(P-n*.10,[[s in(1,2) for s in q] for q in S]); raw(m,V,F,'wood',-1.2,n)
    if burst: V,F,C=cells(P-n*.14,[[s in(1,2) for s in q] for q in S]); raw(m,V,F,'sack',-2.3,n)
    r=RNG(seed+9)
    for a,b,c,d in bare:               # stakes, and withies woven round them
        for x in np.arange(a-c*1.25,a+c*1.25,.19):
            q=[y for y in np.arange(b-d*1.3,b+d*1.3,.08) if 0<x<W and 0<y<top(x) and state(x,y)==2]
            if len(q)>1: timber(m,o+ax*x+A([0,min(q)-.05,0])-n*.05,o+ax*x+A([0,max(q)+.05,0])-n*.05,.055,.04,n,1.1,r=r,seg=2)
        for k,y in enumerate(np.arange(b-d*1.3,b+d*1.3,.085)):
            q=[x for x in np.arange(a-c*1.3,a+c*1.3,.06) if 0<x<W and 0<y<top(x) and state(x,y)==2]
            if len(q)>2: xs=np.linspace(min(q)-.04,max(q)+.04,7); m.add(tube([o+ax*x+A([0,y+r.normal(0,.008),0])+n*(.028*(-1)**(i+k)-.02) for i,x in enumerate(xs)],[.026]*7,4),'wicker',bias=r.uniform(-1.9,-.9))
def footing(m,o,ax,W,h,seed,skip=(),deep=.17):   # field stones, no two alike, the earth has taken the lowest
    r=RNG(seed); o=A(o,float); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); e=float(np.degrees(np.arctan2(-ax[2],ax[0]))); g=noise(seed+3,1.4)
    for k,(y,big) in enumerate(((.02,1.25),(h*.42,.95),(h*.78,.70))):
        u=-r.uniform(.0,.25)
        while u<W+.02:
            w=r.uniform(.20,.52)*big; q=r.uniform(.24,.36)*big; c=u+w/2; u+=w
            if any(a<c<b for a,b in skip) or (k==2 and g([c,0,0])<-.35): continue
            m.add(ell(o+ax*c+A([0,y+.09+r.uniform(-.03,.03),0])+n*(r.uniform(.0,.07)+.05*(k==0)),(w/2+.02,q/2+.02,deep*r.uniform(.8,1.1)),(r.uniform(-8,8),e+r.uniform(-12,12),r.uniform(-13,13)),pw=r.uniform(2.3,3.2),nu=10,nv=7),r.choice(['stone','wall','wall','stone','moss' if k==0 else 'wall']),bias=r.choice((-.9,-.3,.2,.7)))
# ---------------------------------------------------------------------------------------------------------------- roofs: P(s,t), s along the eaves, t from eaves to ridge
class Slope:
    def __init__(s,e0,e1,r0,r1): s.e0,s.e1,s.r0,s.r1=[A(x,float) for x in(e0,e1,r0,r1)]; s.L=np.linalg.norm(s.e1-s.e0); s.T=np.linalg.norm((s.r0+s.r1-s.e0-s.e1)/2); s.n=unit(np.cross(s.e1-s.e0,s.r0-s.e0)); s.n=s.n if s.n[1]>0 else -s.n
    def __call__(s,a,t,h=0.): return (s.e0*(1-a)+s.e1*a)*(1-t)+(s.r0*(1-a)+s.r1*a)*t+s.n*h
def deck(m,S,hole=None,ramp='wood',bias=-1.6,h=0.):
    ni,nj=max(2,round(S.L/.16)),max(2,round(S.T/.16)); a=np.linspace(0,1,ni+1); t=np.linspace(0,1,nj+1); keep=None if hole is None else [[not hole((a[i]+a[i+1])/2,(t[j]+t[j+1])/2) for i in range(ni)] for j in range(nj)]
    V,F,_=cells(A([[S(x,y,h) for x in a] for y in t]),keep); raw(m,V,F,ramp,bias,S.n)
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
def thatch(m,S,seed,hole=None,moss=.25,tone=-.35,course=.40,ramp='mould',old='bark',green=None):
    r=RNG(seed); g=noise(seed,1.6); deck(m,S,hole); nc=max(2,round(S.T/course)); ni=max(4,int(S.L/.07)); c=course/S.T
    for k in range(nc):
        cl=[]; tip=r.random(ni+1)
        while len(cl)<ni+1: n=int(r.integers(2,7)); cl+=[(r.uniform(0,1),r.choice((-.5,-.15,.1,.4)),i/(n-1)-.5) for i in range(n)]
        t0=k/nc; T=lambda i,row:(t0+c*1.10,t0+c*.70,t0-c*(.08+.46*cl[i][0]-.42*abs(cl[i][2])+.10*tip[i]),t0-c*.02)[row]; H=lambda i,row:(.05,.16+.05*cl[i][0],.17+.06*cl[i][0]-.05*abs(cl[i][2]),.0)[row]
        P=A([[S(i/ni,min(T(i,q),1.02),H(i,q)) for i in range(ni+1)] for q in range(4)]); keep=None if hole is None else [[not hole((i+.5)/ni,max(0,T(i,q)-.01)) for i in range(ni)] for q in range(3)]
        V,F,C=cells(P,keep); R=[];B=[]; comb=r.choice((-.35,-.1,.1,.3),ni); rag=r.normal(0,.10,ni)+.38*np.repeat(r.normal(0,1,ni//3+2),3)[:ni]
        for q,i in C[::2]:
            w=g([i/ni*S.L,(t0+q*.4*c)*S.T*1.3,0])+rag[i]+.12*cl[i][1]; mo=w>1.05-2*moss; gold=not mo and w<-.5 and comb[i]>0; R+=['moss' if mo else 'wicker' if gold else old if -.15<w<-.02 else ramp]*2; B+=[(tone if not mo else -.75)-(1.0 if gold else 0)+(.5 if R[-1]==old else 0)+.45*cl[i][1]+comb[i]*.8+(-1.7,.15,-2.6)[q]]*2
        raw(m,V,F,R,B,S.n+A([0,0,.2]))
def verge(m,S,side,seed,ramp='mould',tone=.1,w=.15,hole=None):     # the thick edge of a thatch over a gable
    r=RNG(seed); n=9; t=np.linspace(-.05,1.0,n); p=A([S(side,x,.06) for x in t]); rad=[w*r.uniform(.85,1.2) for _ in t]
    if hole: k=[i for i,x in enumerate(t) if not hole(side*.98+.01,x)]; p=p[k]; rad=[rad[i] for i in k]
    if len(p)>2: m.add(tube(p,rad,7),ramp,bias=tone)
def ridge(m,a,b,seed,ramp='mould',tone=.3,w=.19,n=9):
    r=RNG(seed); a,b=A(a,float),A(b,float); q=[a+(b-a)*u+A([0,.05+r.uniform(0,.05),0]) for u in np.linspace(0,1,n)]; m.add(tube(q,[w*r.uniform(.85,1.2) for _ in q],8),ramp,bias=tone); t=unit(b-a); s=unit(np.cross(t,(0,1,0)))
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
def tarp(m,S,s0,s1,t0,t1,seed,ramp='plumcloth',tone=.0):     # sailcloth over a hole, tied down with stones
    g=noise(seed,3.); a=np.linspace(s0,s1,31); t=np.linspace(t0,t1,25); P=A([[S(x+.02*g([0,y*3,0]),y+.03*g([x*4,0,0]),.16-.20*np.sin(PI*i/30)*np.sin(PI*j/24)+.03*g([x*4,y*4,0])) for i,x in enumerate(a)] for j,y in enumerate(t)]); V,F,C=cells(P); raw(m,V,F,ramp,[tone+(.8 if g([i*.17,j*.17,0])>.35 else -.7 if g([i*.17,j*.17,0])<-.4 else 0)+(.9 if j in(0,23) else 0) for j,i in C],S.n)
    r=RNG(seed); m.add(box(S(s0+(s1-s0)*.32,t0+(t1-t0)*.62,.16),(.20,.012,.17),(50,0,8)),'sack',bias=-.4)
    for u in (.04,.35,.68,.97): p=S(s0+(s1-s0)*u,t0,.1); m.add(tube([p,p+A([0,-.34,.10])],[.016]*2,4),'wax',bias=-1.); stone(m,p+A([0,-.42,.12]),(.10,.09,.09),r)
# ---------------------------------------------------------------------------------------------------------------- windows, doors, chimneys
def window(m,o,ax,u,y,w,h,seed,lit=True,shut=(1,1),flowers=False,cross=False):
    r=RNG(seed); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); at=lambda a,b,z:A(o,float)+ax*(u+a)+A([0,y+b,0])+n*z; e=float(np.degrees(np.arctan2(-ax[2],ax[0])))
    m.add(box(at(0,0,.045),(w/2,h/2,.03),(0,e,0)),'fire' if lit else 'blueblack',bias=.1 if lit else .2)
    if lit: m.add(box(at(-w*.14,-h*.10,.075),(w*.20,h*.24,.006),(0,e,0)),'fire',bias=1.3); m.add(ell(at(w*.22,-h*.32,.08),(w*.12,h*.16,.006),(0,e,0),nu=8,nv=6),'char',bias=1.)
    for x in (-w/6,w/6): timber(m,at(x,-h/2,.095),at(x+r.normal(0,.01),h/2,.095),.035,.03,n,.3,r=r,seg=2)
    for b in ((-h*.02,) if h<.8 else (-h*.18,h*.18)): timber(m,at(-w/2,b,.10),at(w/2,b+r.normal(0,.01),.10),.035,.03,n,.3,r=r,seg=2)
    for q in (1,-1): timber(m,at(q*(w/2+.04),-h/2-.05,.03),at(q*(w/2+.04),h/2+.06,.07),.10,.13,n,1.,r=r,seg=2)
    timber(m,at(-w/2-.12,h/2+.06,.05),at(w/2+.12,h/2+.05,.09),.12,.16,n,1.3,r=r,seg=2); timber(m,at(-w/2-.15,-h/2-.06,.12),at(w/2+.15,-h/2-.07,.12),.09,.24,n,1.5,r=r,seg=2)
    for q,s in zip((-1,1),shut):
        if not s: continue
        tilt=r.uniform(-4,4)+(q*14 if s==2 else 0); W=w*.27
        for i in range(3): c=at(q*(w/2+.13+W*(2*i+1)/3),(-.10 if s==2 else 0)+r.normal(0,.012),.09+.02*i); m.add(cube(c,(W/3-.012,h/2*r.uniform(.94,1.04),.018),(0,e+q*14,tilt),bev=.12),'capeb' if False else 'wood',bias=r.choice((1.2,1.6,2.0)))
        for b in (-h*.28,h*.28): m.add(cube(at(q*(w/2+.13+W),b+(-.10 if s==2 else 0),.13),(W*.95,.030,.012),(0,e+q*14,tilt)),'iron',bias=.8)
    if flowers: [m.add(ell(at(x,-h/2+.05+r.uniform(0,.05),.16),(.075,.07,.06),nu=7,nv=5),'moss',bias=r.uniform(-.4,.9)) for x in np.arange(-w/2,w/2+.05,.11)]; [m.add(ell(at(x,-h/2+.12,.19),(.030,.03,.03),nu=6,nv=4),k,bias=.6) for x,k in ((-.2,'plumcloth'),(.02,'wax'),(.2,'plumcloth'))]
    if cross: timber(m,at(-w/2-.1,-h*.30,.10),at(w/2+.1,h*.34,.10),.12,.03,n,1.7,r=r,seg=2); timber(m,at(-w/2-.08,h*.24,.12),at(w/2+.12,-h*.05,.12),.11,.03,n,1.3,r=r,seg=2)
def door(m,o,ax,u,w,h,seed,ajar=False,y0=0.):
    r=RNG(seed); ax=unit(ax); n=unit(np.cross(ax,(0,1,0))); at=lambda a,b,z:A(o,float)+ax*(u+a)+A([0,b,0])+n*z; e=float(np.degrees(np.arctan2(-ax[2],ax[0]))); k=5; top=lambda x:h-.32*(abs(x)/(w/2))**2.4
    m.add(box(at(0,h/2,-.09),(w/2,h/2,.01),(0,e,0)),'ink',bias=1)
    for i in range(k): x=-w/2+w/k*(i+.5); t=top(x); m.add(cube(at(x,t/2+.03,-.03+r.uniform(0,.015)),(w/k/2-.008,t/2-.02,.025),(0,e,r.normal(0,.6)),bev=.12),'wood',bias=r.choice((.2,.6,1.0,1.3)))
    for y in (.42,1.38): m.add(tube([at(-w*.47,y,.01),at(w*.18,y+.02,.015),at(w*.34,y+.09,.015)],[.030,.026,.012],5),'iron',bias=1.3)
    m.add(ell(at(w*.32,.95,.03),(.04,.06,.03),nu=8,nv=5),'iron',bias=2.2)
    for q in (1,-1): timber(m,at(q*(w/2+.07),0,.03),at(q*(w/2+.05),h-.22,.03),.16,.18,n,1.1,r=r,bend=.02)
    P=[at(x,top(x)+.07,.04) for x in np.linspace(-w/2-.06,w/2+.06,8)]; m.add(tube(P,[.085,.09,.10,.10,.10,.10,.09,.085],6),'wood',bias=1.3); m.add(ell(at(.02,.03,.26),(w*.60,.11,.24),(0,e+3,1),pw=4.5,nu=16,nv=7),'stone',bias=-.2)
def chimney(m,c,h,seed,w=.40,d=.34,lean=(.10,.0),broken=False,pots=2):
    """field stones round a flue, leaning; c = where it leaves the ground or the roof"""
    r=RNG(seed); c=A(c,float); X=lambda y:c+A([lean[0]*y**1.4/h**.4+.03*np.sin(y*3+seed),y,lean[1]*y]); y=0.; core=[]
    while y<h:
        q=r.uniform(.17,.30); k=1-.16*y/h; p=X(y+q/2); core.append((p,k)); m.add(cube(p,(w*k-.05,q/2+.02,d*k-.05)),'wall',bias=-1.7)
        for side in ('f','l','r'):
            a=-w*k if side=='f' else -d*k; e=-a
            while a<e-.04:
                s=min(r.uniform(.18,.42),e-a); 
                if e-a-s<.12: s=e-a
                m_=a+s/2; a+=s
                if broken and y>h-.7 and r.random()<(y-h+.7)*1.2: continue
                o=p+(A([m_,0,d*k]) if side=='f' else A([(1 if side=='r' else -1)*w*k,0,m_])); rr=(s/2+.01,q/2+.012,.10) if side=='f' else (.10,q/2+.012,s/2+.01); m.add(ell(o,rr,(0,r.uniform(-6,6),r.uniform(-5,5)),pw=r.uniform(2.8,4.),nu=9,nv=6),r.choice(['wall','stone','wall','rust','stone']),bias=r.choice((-.8,-.3,.1,.5)))
        y+=q
    p=X(h)
    if not broken:
        for i in range(7): a=i/7*2*PI; stone(m,p+A([np.cos(a)*w*.92,.02,np.sin(a)*d*.95]),(.17,.07,.15),r,'stone',r.uniform(.1,.9),turn=14)
        for i in range(pots): x=(-.17,.17)[i] if pots>1 else 0; H=r.uniform(.24,.38); m.add(tube([p+A([x,.0,0]),p+A([x,H*.8,0]),p+A([x+.02,H,0])],[.115,.085,.10],8),'rust',bias=r.uniform(.4,1.4)); m.add(ell(p+A([x+.02,H,0]),(.07,.01,.07),nu=8,nv=4),'ink')
    return p
def shoes(m,x,z,seed,s=1.):
    r=RNG(seed)
    for q in (-.09,.09): e=r.uniform(-18,18); R=ry(e); c=A([x+q*s,.0,z+r.uniform(-.05,.05)]); m.add(ell(c+R@A([0,.05*s,.05*s]),(.05*s,.045*s,.11*s),(0,e,0),nu=9,nv=6),'leather',bias=1.3); m.add(tube([c+R@A([0,.04,-.04*s]),c+R@A([0,.17*s,-.05*s])],[.05*s,.055*s],7),'leather',bias=.8); m.add(ell(c+R@A([0,.17*s,-.05*s]),(.04*s,.008,.04*s),nu=7,nv=4),'ink')
def bent(W,Hr,lean=.03,sag=.22,seed=0,axis='x',D=4.,he=2.):     # how the whole house has settled
    g=noise(seed+77,.55); k=noise(seed+78,.55); q=noise(seed+79,.8)
    def f(v,_=None):
        v=A(v,float).copy(); y=np.clip(v[:,1],0,None); u=np.clip(y-he*.9,0,None)/(Hr-he*.9); a=np.clip((v[:,0]/(W/2)) if axis=='x' else (v[:,2]/(D/2)+1),-1.1,1.1)
        dy=-sag*u*(1-a**2)+.075*q(v*[1,0,1])*np.clip(y,0,1.5); v[:,0]+=lean*y+.045*g(v)*np.clip(y,0,2); v[:,2]+=.05*k(v)*np.clip(y,0,2); v[:,1]+=dy; return v
    return f
def finish(m,yaw):                     # turned for good: the mesh is cut to what this one camera can see of it
    R=ry(yaw); m.V=[v@R.T for v in m.V]; m.N=[n@R.T for n in m.N]
def write(name,build,yaw=0,cull=True): m=Model(name); m.skinned=False; build(m); finish(m,yaw); m.save(cull)
# ================================================================================================================ A: the crooked village
def crooked_gable(m,W=4.3,D=4.4,he=2.02,up=1.18,rise=2.35,seed=1,j=.34,lit=(1,1),roof='thatch',yard=True,door_at=None,lean=.035,ivyside=1,flue=3.0):
    """gable to the street, the upper floor hangs over"""
    r=RNG(seed); H2=he+up; Hr=H2+rise; w2=W/2+j*.6; m.fit=bent(W,Hr,lean,.12,seed,'z',D,he); du=door_at if door_at is not None else W*.70
    footing(m,(-W/2,0,0),(1,0,0),W,.52,seed,skip=[(du-.5,du+.5)]); footing(m,(W/2,0,0),(0,0,-1),D,.52,seed+1)
    wu=W*.27; wall(m,(-W/2,.38,-.02),(1,0,0),W,he-.38,seed+2,open_=[(du-.50,-1,du+.50,1.62)],bare=[(W*.45,.42,.30,.26)])
    wall(m,(W/2,.38,0),(0,0,-1),D,he-.38,seed+3); wall(m,(w2,he,j),(0,0,-1),D,up,seed+4)
    window(m,(-W/2,0,0),(1,0,0),wu,1.18,.74,.66,seed+5,lit[0],(1,2)); door(m,(-W/2,0,0),(1,0,0),du,.92,1.92,seed+6)
    T=lambda a,b,w=.14,z=.05,bi=.6,**k:timber(m,(a[0],a[1],z),(b[0],b[1],z),w,.12,(0,0,1),bi,r=r,**k)
    for x in (-W/2+.04,-W/2+du-.72,W/2-.05): T((x,.40),(x+r.normal(0,.04),he),.18,taper=1.25)
    T((-W/2,.46),(-W/2+du-.7,.50),.15); T((-W/2+.1,he-.75),(-W/2+.55,he-.02),.11,bend=.10)
    # the overhang: joist ends, the great beam, the floor above with its gable
    for x in np.arange(-w2+.15,w2,.46): timber(m,(x,he-.02,-.1),(x+r.normal(0,.02),he-.03,j+.10),.13,.14,(0,1,0),.9,r=r,seg=1)
    timber(m,(-w2-.08,he+.10,j+.05),(w2+.08,he+.06,j+.05),.22,.18,(0,0,1),1.2,r=r,seg=6,bend=.02)
    g=lambda u:up+(rise-.12)*max(0,1-abs(u-w2)/w2); wall(m,(-w2,he+.1,j),(1,0,0),2*w2,up+rise-.1,seed+7,top=lambda u:g(u)-.1,bare=[(w2*1.52,up*.55,.34,.30)] if seed%2 else [(w2*.42,up*.45,.30,.26)],damp=0)
    window(m,(-w2,he,j),(1,0,0),w2+.05,up*.62,.80,.70,seed+8,lit[1],(1,1),flowers=True); window(m,(-w2,he,j),(1,0,0),w2-.06,up+rise*.42,.36,.40,seed+9,False,(0,0))
    z=j+.05; U=lambda a,b,w=.14,**k:T(a,b,w,z,**k)
    U((-w2+.05,he+.15),(-w2+.05,H2),.17); U((w2-.05,he+.15),(w2-.05,H2),.17); U((-w2,H2+.02),(w2,H2-.03),.17,seg=6); U((-w2*.55,H2+rise*.45),(w2*.56,H2+rise*.42),.13)
    for q in (1,-1): U((q*(w2-.12),he+.22),(q*(w2*.45),H2-.08),.12,bend=.12); U((q*w2*.42,H2+.05),(q*w2*.30,H2+rise*.44),.11,bend=.08)
    U((.02,H2+rise*.62),(0,Hr-.2),.11)
    ov=.34; k=rise/w2; S=[Slope((q*(w2+ov),H2-ov*k*.8,j+.30),(q*(w2+ov),H2-ov*k*.8,-D),(0,Hr,j+.36),(0,Hr,-D)) for q in(-1,1)]
    for q,s in zip((-1,1),S):
        thatch(m,s,seed+20+q,moss=.30 if q<0 else .16) if roof=='thatch' else shingles(m,s,seed+20+q)
        if roof=='thatch': verge(m,s,0.,seed+30+q)
        timber(m,s(0,-.02,-.10),s(0,.99,-.10),.13,.07,(0,0,1),1.2,r=r,seg=5,bend=.05)
    ridge(m,(0,Hr+.12,j+.42),(0,Hr+.12,-D),seed+40) if roof=='thatch' else m.add(tube([(0,Hr+.05,z_) for z_ in np.linspace(j+.35,-D,8)],[.10]*8,6),'moss',bias=.2)
    if flue: f=m.fit; m.fit=None; chimney(m,(W/2+.42,0,-.45),flue,seed+80,w=.44,d=.36,lean=(.13,0)); m.fit=f
    if ivyside: leaves(m,seed+50,(ivyside*(W/2-.1),.1,.05),7,30,(-.12*ivyside,1),(0,0,1),.10,.13); leaves(m,seed+51,(ivyside*w2-.2*ivyside,he+.2,j),5,22,(-.1*ivyside,1),(0,0,1),.10,.12)
def crooked_long(m,W=5.6,D=3.9,he=1.84,rise=2.05,seed=2,lit=(1,1,1),roof='thatch',door_u=.42,dormer=.70,lean=-.03,porch=True,ivyside=-1,chim=-.30):
    """low eaves to the street, the ridge sags like an old horse; a dormer looks out of the thatch"""
    r=RNG(seed); Hr=he+rise; m.fit=bent(W,Hr,lean,.34,seed,'x',D,he); du=door_u*W
    footing(m,(-W/2,0,0),(1,0,0),W,.55,seed,skip=[(du-.5,du+.5)]); footing(m,(W/2,0,0),(0,0,-1),D,.55,seed+1)
    wall(m,(-W/2,.38,-.02),(1,0,0),W,he-.30,seed+2,open_=[(du-.5,-1,du+.5,1.55)],bare=[(W*.93,.75,.24,.34),(W*.60,.30,.34,.20)])
    top=lambda u:he-.38+rise*max(0,1-abs(u-D/2)/(D/2)); wall(m,(W/2,.38,0),(0,0,-1),D,he+rise-.4,seed+3,top=top); wall(m,(-W/2,.38,-D),(0,0,1),D,he+rise-.4,seed+3,top=top)
    window(m,(-W/2,0,0),(1,0,0),W*.18,1.12,.70,.62,seed+5,lit[0],(2,1),flowers=True); window(m,(-W/2,0,0),(1,0,0),W*(.75 if door_u<.6 else .42),1.14,.80,.60,seed+6,lit[1],(1,1)); door(m,(-W/2,0,0),(1,0,0),du,.92,1.84,seed+7)
    for u in ((.02,.31,.56,.985) if door_u<.6 else (.02,.30,.58,.985)): x=-W/2+W*u; timber(m,(x,.42,.05),(x+r.normal(0,.05),he+.02,.05),.18,.12,(0,0,1),.6,r=r,taper=1.3)
    timber(m,(-W/2-.05,he-.02,.08),(W/2+.05,he-.04,.08),.20,.16,(0,0,1),1.1,r=r,seg=7,bend=.012); timber(m,(-W/2+W*(.57 if door_u<.6 else .02),.48,.05),(W/2-W*(0 if door_u<.6 else .44),.44,.05),.14,.12,(0,0,1),.8,r=r); timber(m,(-W/2+W*.88,.55,.05),(-W/2+W*.97,he-.1,.05),.11,.10,(0,0,1),.5,r=r,bend=.10)
    ov=.42; k=rise/(D/2); S=Slope((-W/2-.38,he-ov*k*.62,ov),(W/2+.38,he-ov*k*.62,ov),(-W/2-.30,Hr,-D/2),(W/2+.30,Hr,-D/2)); B=Slope((-W/2-.38,he-ov*k,-D-ov),(W/2+.38,he-ov*k,-D-ov),(-W/2-.30,Hr,-D/2),(W/2+.30,Hr,-D/2)); deck(m,B,h=.1)
    dx=-W/2+W*dormer
    if roof=='thatch': thatch(m,S,seed+20,moss=.26); [verge(m,S,q,seed+30) for q in(0,1)]; ridge(m,(-W/2-.32,Hr+.12,-D/2),(W/2+.32,Hr+.12,-D/2),seed+40,n=13)
    else: shingles(m,S,seed+20); m.add(tube([(x,Hr+.05,-D/2) for x in np.linspace(-W/2-.3,W/2+.3,11)],[.10]*11,6),'wood',bias=.8)
    if dormer:                         # a small gable that grows out of the roof
        z=-.42; b=he+.42; w=.62; h=.74; rs=.62; wall(m,(dx-w,b,z),(1,0,0),2*w,h+rs,seed+8,top=lambda u:h+rs*(1-abs(u-w)/w)-.06,damp=0); window(m,(dx-w,b,z),(1,0,0),w,h*.55,.62,.56,seed+9,lit[2],(0,0))
        [timber(m,(dx+q*(w-.04),b-.1,z+.05),(dx+q*(w-.04),b+h,z+.05),.12,.11,(0,0,1),.8,r=r,seg=2) for q in(1,-1)]
        for q in(1,-1):
            s=Slope((dx+q*(w+.26),b+h-.24,z+.28),(dx+q*(w+.26),b+h-.24,-1.7),(dx,b+h+rs+.05,z+.32),(dx,b+h+rs+.05,-2.0)); thatch(m,s,seed+60+q,course=.34,moss=.2) if roof=='thatch' else shingles(m,s,seed+60+q,w=.2,ex=.2); 
            if roof=='thatch': verge(m,s,0.,seed+62+q,w=.11)
            timber(m,s(0,.0,-.07),s(0,.98,-.07),.13,.05,(0,0,1),1.4,r=r,seg=3)
        ridge(m,(dx,b+h+rs+.12,z+.34),(dx,b+h+rs+.12,-2.0),seed+63,w=.12,n=5) if roof=='thatch' else None
    if porch:                          # two bent posts, a roof of its own, a bench
        x=-W/2+du; P=Slope((x-.92,1.92,1.12),(x+.86,1.86,1.12),(x-.80,2.38,.02),(x+.78,2.38,.02)); [timber(m,(x+q*.74,0,.95),(x+q*.70+.05,1.92,.98),.13,.13,(0,0,1),1.,r=r,bend=.07) for q in(1,-1)]; [timber(m,(x+q*.72,1.35,.97),(x+q*.36,1.86,.97),.08,.08,(0,0,1),1.,r=r,seg=2,bend=.1) for q in(1,-1)]
        timber(m,(x-.95,1.90,.99),(x+.92,1.85,.99),.13,.13,(0,0,1),1.4,r=r); shingles(m,P,seed+70,w=.22,ex=.22,moss=.3,gone=.03)
        shoes(m,x-.46,.50,seed); shoes(m,x-.22,.62,seed+1,.7)
    if ivyside: leaves(m,seed+50,(ivyside*(W/2-.15),.1,.05),7,28,(-.16*ivyside,1),(0,0,1),.10,.14); leaves(m,seed+52,(ivyside*(W/2-.1),he-.1,.45),6,24,(-.15*ivyside,1),S.n,.20,.18)
    if chim is not None: f=m.fit; m.fit=None; p=chimney(m,(W*chim,he+rise*.45,-D*.38),rise*.55+1.05,seed+80,lean=(-.16,0)); m.fit=f
# ================================================================================================================ B: what the silence has left
def inside(m,W,D,seed,fire=True,bed=1,he=2.):     # the room one sees through the hole: floor, back wall, hearth, bed, table
    r=RNG(seed)
    for i in range(int(D/.24)): z=-.14-.24*i; timber(m,(-W/2+.1,.06,z),(W/2-.1,.06+r.normal(0,.012),z),.21,.04,(0,1,0),r.choice((-.5,-.1,.3)),r=r,seg=5,bend=0)
    wall(m,(-W/2+.05,.05,-D+.12),(1,0,0),W-.1,he,seed+1,tone=-1.4,bare=[(W*.75,1.2,.4,.3)]); x=-W*.16; k=Model('k'); c=RNG(seed+2)
    m.add(cube((x,.95,-D+.30),(.72,.95,.16)),'wall',bias=-1.); [stone(m,(x+q*.64,.16+.27*i,-D+.52),(.16,.15,.16),c,'stone',c.choice((-.4,.1,.6)),10) for q in(1,-1) for i in range(5)]; m.add(cube((x,.50,-D+.47),(.50,.46,.02)),'ink',bias=2.); timber(m,(x-.92,1.42,-D+.56),(x+.92,1.38,-D+.56),.17,.24,(0,0,1),1.6,r=r)
    [m.add(tube([(x+a,.12,-D+.60),(x+b,.17,-D+.66)],[.06,.05],7),'char',bias=.6) for a,b in((-.34,.28),(-.24,.36))]
    if fire: [m.add(tube([(x+q,.14,-D+.62),(x+q+.03,.14+h*.5,-D+.62),(x+q-.02,.14+h,-D+.62)],[.085,.065,.004],7),'fire',bias=1.4) for q,h in((-.18,.34),(.0,.50),(.17,.36))]; m.add(ell((x,.16,-D+.66),(.32,.07,.10)),'ember',bias=.6)
    m.add(tube([(x,.70,-D+.62),(x,.80,-D+.62),(x,.92,-D+.62)],[.12,.17,.11],10),'iron',bias=1.2)
    [m.add(tube([(x+a,1.52,-D+.58),(x+a,1.52+h,-D+.58)],[.05,.04],7),k_,bias=.5) for a,h,k_ in((-.6,.18,'bronze'),(-.35,.12,'wax'),(.4,.2,'red'),(.65,.12,'sack'))]
    if bed:                            # still made
        q=1 if bed>0 else -1; bx=q*(W/2-.72); z=-D*.52; m.add(cube((bx,.30,z),(.50,.13,.92),bev=.1),'wood',bias=.8); m.add(cube((bx,.47,z+.16),(.48,.075,.74),(2,0,1)),'linen',bias=.4); [m.add(cube((bx+a,.555,z+.2),(.05,.012,.66),(2,4*a,0)),'linen',bias=b) for a,b in((-.26,1.2),(.04,-.7),(.27,1.1))]; m.add(ell((bx,.53,z-.62),(.32,.10,.19),pw=2.6),'wax',bias=-.8); m.add(ell((bx,.50,z-.30),(.48,.11,.16),pw=3),'sack',bias=.3); [timber(m,(bx+a*.48,.0,z+b),(bx+a*.48,.95 if b<0 else .62,z+b),.09,.09,(0,0,1),1.3,r=r,seg=2) for a in(1,-1) for b in(-.92,.92)]; timber(m,(bx-.48,.85,z-.92),(bx+.48,.88,z-.92),.20,.05,(0,0,1),1.6,r=r,seg=3)
def table_(m,x,z,seed,over=False):
    r=RNG(seed); k=Model('k'); [timber(k,(-.55,.68,b),(.55,.68,b),.19,.05,(0,1,0),r.uniform(.9,1.6),r=r,seg=2) for b in(-.2,0,.2)]; [timber(k,(a,0,b),(a*.9,.66,b*.8),.08,.08,(0,0,1),.7,r=r,seg=2) for a in(-.46,.46) for b in(-.22,.22)]
    if not over: k.add(tube([(.2,.71,0),(.2,.83,0),(.2,.92,0)],[.075,.09,.05],8),'rust',bias=1.); k.add(ell((-.2,.73,.05),(.13,.03,.13)),'wax',bias=-.4); k.add(ell((-.2,.76,.05),(.08,.04,.07)),'must',bias=.8)
    R=ry(12) if not over else ry(-24)@rx(74); at=A((x,.0 if not over else .28,z)); V=[v@R.T+at for v in k.V]; V=[m.fit(v) for v in V] if m.fit else V; m.V+=V; m.N+=[n@R.T for n in k.N]; m.U+=k.U; m.B+=k.B; m.W+=k.W; m.F+=[f+m.n for f in k.F]; m.n+=k.n
def ruined_gable(m,W=4.3,D=4.4,he=2.02,up=1.18,rise=2.35,seed=1,j=.34,holdout=True,lean=.055):
    """the left half is lived in; the right one has come down, and one looks past the hearth to the bed"""
    r=RNG(seed); H2=he+up; Hr=H2+rise; w2=W/2+j*.6; m.fit=bent(W,Hr,lean,.30,seed,'z',D,he); e=noise(seed+5,1.7); cut=lambda y:W*.50-.10*y+.22*e([0,y*1.6,0])
    footing(m,(-W/2,0,0),(1,0,0),W,.50,seed); footing(m,(W/2,0,0),(0,0,-1),D,.46,seed+1); inside(m,W,D,seed+3,bed=1,he=2.4)
    wall(m,(-W/2,.38,-.02),(1,0,0),W,he-.3,seed+2,burst=lambda u,y:u>cut(y) and (y>.10+.25*e([u*2,0,1]) or u<W*.8) and not u>W*.94,bare=[(W*.42,.85,.30,.5)]); wall(m,(W/2,.38,0),(0,0,-1),D,1.6,seed+3,top=lambda u:.3+1.1*(u/D)+.25*e([u*2,3,0]))
    wall(m,(-W/2+.05,.3,-.1),(0,0,-1),D,he,seed+4)
    window(m,(-W/2,0,0),(1,0,0),W*.24,1.16,.70,.64,seed+5,holdout,(1,2)); T=lambda a,b,w=.14,z=.05,bi=.6,**k:timber(m,(a[0],a[1],z),(b[0],b[1],z),w,.12,(0,0,1),bi,r=r,**k)
    T((-W/2+.04,.4),(-W/2+.02,he),.18); T((-W/2+W*.46,.4),(-W/2+W*.47,he),.17); T((W/2-.06,.35),(W/2+.10,1.55),.18,bi=1.); T((-W/2,.48),(-W/2+W*.47,.50),.15)
    timber(m,(-w2-.08,he+.10,j+.05),(w2*.28,he-.06,j+.05),.22,.18,(0,0,1),1.2,r=r,seg=5); timber(m,(w2*.22,he-.02,j+.02),(w2*.92,.62,j+.35),.20,.17,(0,0,1),1.5,r=r)   # it broke here, and hangs
    for x in np.arange(-w2+.15,w2*.4,.46): timber(m,(x,he-.02,-.1),(x,he-.03,j+.10),.13,.14,(0,1,0),.9,r=r,seg=1)
    [timber(m,(x,he+.0,-D+.2),(x,he-.08-.2*(x>0),-.4-r.uniform(0,1.6)),.13,.13,(0,1,0),.8,r=r) for x in (.35,.9,1.5)]
    gb=lambda u,y:u>w2*1.02-.28*y+.25*e([u*2.2,y*2,4]) ; wall(m,(-w2,he+.1,j),(1,0,0),2*w2,up+rise-.1,seed+7,top=lambda u:up+(rise-.12)*max(0,1-abs(u-w2)/w2)-.1,burst=gb,bare=[(w2*.72,up*.9,.34,.4)],damp=0)
    window(m,(-w2,he,j),(1,0,0),w2*.46,up*.60,.56,.58,seed+8,False,(0,2),cross=True); z=j+.05
    T((-w2+.05,he+.15),(-w2+.05,H2),.17,z); T((-w2,H2+.02),(w2*.30,H2-.10),.17,z); T((-w2*.05,he+.2),(-w2*.02,H2+rise*.55),.15,z); T((-w2+.12,he+.2),(-w2*.5,H2-.1),.11,z,bend=.12)
    ov=.34; k=rise/w2; L,R=[Slope((q*(w2+ov),H2-ov*k*.8,j+.30),(q*(w2+ov),H2-ov*k*.8,-D),(0,Hr,j+.36),(0,Hr,-D)) for q in(-1,1)]
    hl=lambda a,t:t>.80+.10*e([a*5,0,2]) and a>.18 or ((a-.55)/.17)**2+((t-.50)/.20)**2<1+.4*e([a*9,t*7,1]); hr=lambda a,t:a<.80+.12*e([0,t*5,3]) or t<.35
    thatch(m,L,seed+21,hole=hl,moss=.62); rafters(m,L,seed+22,hl,.0,.5); thatch(m,R,seed+23,hole=hr,moss=.7); rafters(m,R,seed+24,hr,.55,.35,step=.55); verge(m,L,0.,seed+30,hole=None); timber(m,(0,Hr-.05,j+.30),(0,Hr-.3,-D*.62),.17,.16,(1,0,0),1.2,r=r,seg=5)
    timber(m,L(0,-.02,-.10),L(0,1.04,-.10),.20,.07,(0,0,1),1.2,r=r,seg=5); f=m.fit; m.fit=None
    table_(m,.55,-1.5,seed+4,True); rubble(m,(W*.36,0,.25),1.45,1.05,.62,46,seed+60); rubble(m,(W*.55,0,-1.6),.9,1.5,.7,26,seed+61); chimney(m,(-W*.13,0,-D-.05),4.7,seed+80,w=.46,lean=(.13,0),broken=True)
    [timber(m,(x,0,1.55),(x+.25,he+.05+d,j+.12),.14,.13,(1,0,0),1.7,r=r,bend=.02) for x,d in((-W*.40,.05),(-W*.02,-.05))]; timber(m,(-W*.52,.95,.98),(W*.12,.90,.98),.10,.10,(0,0,1),1.5,r=r); [stone(m,(x,.06,1.62),(.18,.12,.14),r) for x in(-W*.40,-W*.02)]     # what keeps the rest up
    leaves(m,seed+50,(-W/2+.15,.1,.05),10,40,(.10,1),(0,0,1),.10,.16); leaves(m,seed+51,(-w2+.3,he+.3,j),9,34,(.15,1),(0,0,1),.10,.16); [root(m,q,w,seed+i) for i,(q,w) in enumerate(((((W*.62,-.05,.9),(W*.50,.42,.55),(W*.36,.95,.05),(W*.22,.55,-.8),(W*.1,.12,-1.4)),.15),(((W*.72,-.05,.2),(W*.55,.8,-.3),(W*.46,1.5,-1.2),(W*.46,1.2,-2.4)),.13)))]
def ruined_long(m,W=5.6,D=3.9,he=1.84,rise=2.15,seed=2,lean=-.04):
    """the ridge has broken in the middle; behind the hole in the wall a fire still burns, and sailcloth keeps the rain off"""
    r=RNG(seed); Hr=he+rise; m.fit=bent(W,Hr,lean,1.05,seed,'x',D,he); e=noise(seed+5,1.6)
    bu=lambda u,y:abs(u-W*.46+.10*e([0,y*2,0]))<W*.235-.12*y*(y<1.2)+.16*e([u*2,y*2,1]) and y>-.05+.22*e([u*2.5,0,7]); footing(m,(-W/2,0,0),(1,0,0),W,.55,seed,skip=[(W*.40,W*.58)]); footing(m,(W/2,0,0),(0,0,-1),D,.55,seed+1); inside(m,W,D,seed+3,bed=1,he=2.1)
    wall(m,(-W/2,.38,-.02),(1,0,0),W,he-.3,seed+2,burst=bu,bare=[(W*.92,.55,.25,.36)]); top=lambda u:he-.38+rise*max(0,1-abs(u-D/2)/(D/2)); wall(m,(W/2,.38,0),(0,0,-1),D,he+rise-.4,seed+3,top=top); wall(m,(-W/2,.38,-D),(0,0,1),D,he+rise-.4,seed+3,top=top)
    window(m,(-W/2,0,0),(1,0,0),W*.10,1.10,.52,.60,seed+5,False,(0,0),cross=True); window(m,(-W/2,0,0),(1,0,0),W*.845,1.14,.62,.62,seed+6,True,(2,1))
    for u in (.02,.20,.72,.985): x=-W/2+W*u; timber(m,(x,.42,.05),(x+r.normal(0,.08),he+.02,.05),.18,.12,(0,0,1),.6,r=r)
    timber(m,(-W/2-.05,he-.02,.08),(-W*.14,he-.12,.08),.20,.16,(0,0,1),1.1,r=r); timber(m,(W*.02,he-.10,.08),(W/2+.05,he-.04,.08),.20,.16,(0,0,1),1.1,r=r); timber(m,(-W*.16,he-.10,.1),(W*.05,.35,.55),.19,.16,(0,0,1),1.5,r=r)
    ov=.42; k=rise/(D/2); S=Slope((-W/2-.38,he-ov*k*.62,ov),(W/2+.38,he-ov*k*.62,ov),(-W/2-.30,Hr,-D/2),(W/2+.30,Hr,-D/2)); B=Slope((-W/2-.38,he-ov*k,-D-ov),(W/2+.38,he-ov*k,-D-ov),(-W/2-.30,Hr,-D/2),(W/2+.30,Hr,-D/2))
    ho=lambda a,t:abs(a-.46+.05*np.sin(t*7))<.20+.10*t+.07*e([a*8,t*6,2]); deck(m,B,hole=lambda a,t:.2<a<.75,h=.1); thatch(m,S,seed+20,hole=ho,moss=.55); rafters(m,S,seed+21,ho,.35,.45); [verge(m,S,q,seed+30) for q in(0,1)]
    for a,b in ((-W/2-.32,-W*.20),(W*.16,W/2+.32)): ridge(m,(a,Hr+.10,-D/2),(b,Hr+.05,-D/2),seed+40,n=6)
    tarp(m,S,.50,.80,.02,.62,seed+41); f=m.fit; m.fit=None; table_(m,-.15,-1.35,seed+4); rubble(m,(-W*.10,0,.42),1.35,.85,.42,44,seed+60); rubble(m,(-W*.48,0,.1),.8,.7,.55,20,seed+61)
    chimney(m,(-W*.16,0,-D-.0),4.2,seed+80,w=.44,lean=(-.22,0)); timber(m,(W*.30,0,1.5),(W*.24,he-.02,.2),.14,.13,(1,0,0),1.7,r=r); timber(m,(W*.07,0,1.35),(W*.05,he-.1,.2),.13,.13,(1,0,0),1.5,r=r)
    shoes(m,W*.36,.42,seed); leaves(m,seed+50,(-W/2+.2,.1,.05),9,30,(.03,1),(0,0,1),.10,.15); leaves(m,seed+52,(-W/2+.2,he-.1,.45),6,24,(.05,1),S.n,.20,.16)
    [root(m,q,w,seed+i) for i,(q,w) in enumerate((((( -W*.62,-.05,1.0),(-W*.52,.5,.45),(-W*.46,1.5,.35),(-W*.36,2.35,.1),(-W*.26,3.1,-.7)),.17),((-W*.66,-.05,.4),(-W*.5,.3,.5),(-W*.30,.32,.35),(-W*.12,.42,.5),(W*.05,.10,1.2)),.13) if False else ((((-W*.62,-.05,1.0),(-W*.52,.5,.45),(-W*.46,1.5,.35),(-W*.36,2.35,.1),(-W*.26,3.1,-.7)),.17),(((-W*.66,-.05,.4),(-W*.5,.3,.5),(-W*.30,.32,.45),(-W*.12,.42,.6),(W*.05,.10,1.2)),.13)))]
# ---------------------------------------------------------------------------------------------------------------- small things that tell of somebody
def laundry(m,L=4.4,seed=5):           # a rope over the lane that has given: a shirt, a sheet, two stockings, a child's frock
    r=RNG(seed); Y=lambda x:2.75-.42*(1-(2*x/L)**2); m.add(tube([(x,Y(x),0) for x in np.linspace(-L/2,L/2,13)],[.014]*13,4),'wax',bias=-.6); g=noise(seed,3.)
    def cloth(x0,w,h,ra,b,shape=None):
        ni,nj=max(3,int(w/.07)),max(3,int(h/.08)); P=A([[(x0+w*i/ni*(1 if shape is None else 1)+.02*g([i*.2,j*.2,x0]),Y(x0+w*i/ni)-h*j/nj+.03*g([i*.5,0,x0])*(j/nj),.05*np.sin(i*1.3+j*.3+x0)+.10*(j/nj)**2) for i in range(ni+1)] for j in range(nj+1)]); keep=None if shape is None else [[shape((i+.5)/ni,(j+.5)/nj) for i in range(ni)] for j in range(nj)]; V,F,C=cells(P,keep); raw(m,V,F,ra,[b+(.7 if np.sin(i*1.3+x0)>.3 else -.7 if np.sin(i*1.3+x0)<-.5 else 0)-(.5 if j==nj-1 else 0) for j,i in C],(0,.3,1))
    cloth(-L*.40,.86,.82,'wax',-1.6,lambda u,v:v<.32 or .22<u<.78); cloth(-L*.16,1.05,.98,'sack',.3); [cloth(L*.115+q,.14,.52,'red',-.6) for q in(0,.20)]; cloth(L*.23,.60,.66,'plumcloth',.6,lambda u,v:abs(u-.5)<.20+.32*v)
def bell_yoke(m):                      # the village bell, wrapped in cloth so that it cannot ring; three cut ropes
    r=RNG(31); [timber(m,(q*.62,0,0),(q*.50,2.35,0),.17,.17,(0,0,1),.9,r=r,bend=.03) for q in(1,-1)]; timber(m,(-.95,2.38,0),(.92,2.30,0),.20,.18,(0,0,1),1.4,r=r); [timber(m,(q*.55,1.75,0),(q*.20,2.28,0),.09,.09,(0,0,1),1.,r=r,seg=2) for q in(1,-1)]
    m.add(tube([(0,2.24,0),(0,2.16,0),(0,1.98,0),(0,1.72,0),(0,1.56,0),(0,1.50,0)],[.06,.17,.23,.28,.37,.39],14),'bronze',bias=1.1); m.add(tube([(-.05+.39*np.cos(t)*.0,1.60,0) for t in (0,1)],[.01,.01],4),'bronze'); m.add(ell((.02,1.36,.02),(.17,.17,.16)),'sack',bias=.2); m.add(tube([(-.14,1.46,.10),(.02,1.42,.18),(.17,1.47,.10)],[.026]*3,5),'red',bias=-.3)
    [m.add(tube([(x,2.3,.1),(x+.02,2.3-h*.5,.12),(x-.02,2.3-h,.13)],[.020,.020,.026],5),'wax',bias=-.9) for x,h in((-.75,.9),(.74,1.25))]; [stone(m,(q*.62+a,.05,b),(.17,.12,.15),r) for q in(1,-1) for a,b in((-.14,.12),(.16,.08),(0,-.16))]
def bread_oven_old(m):                 # a hump of clay on field stones, a stack of wood, the peel still in it
    r=RNG(41); [stone(m,(np.cos(a)*.82,.14+.25*k,np.sin(a)*.70),(.21,.15,.17),r,turn=16) for k in range(3) for a in np.arange(k*.2,2*PI,.42)]; m.add(cube((0,.40,0),(.62,.36,.5)),'wall',bias=-1.5); m.add(ell((0,.80,-.05),(.86,.74,.76),cut=(0,1),nu=20,nv=9),'linen',bias=.2); [m.add(ell((.80*np.cos(b)*np.sin(a),.80+.70*np.sin(b),-.05+.71*np.cos(b)*np.cos(a)),(r.uniform(.10,.22),r.uniform(.06,.12),.05),(-np.degrees(b),np.degrees(a),0)),r.choice(['linen','linen','sack','moss']),bias=r.choice((-1.1,-.5,.9)) if k else -.9) for k in range(16) for a,b in((r.uniform(-1.4,1.4),r.uniform(.15,1.2)),)]; m.add(ell((0,1.32,.52),(.24,.16,.10),(-35,0,0)),'char',bias=.4)
    m.add(ell((0,.98,.60),(.32,.27,.10)),'ink',bias=1); m.add(ell((0,.98,.69),(.25,.18,.04)),'fire',bias=-1.2); m.add(ell((.03,.92,.72),(.17,.09,.03)),'fire',bias=1.6); P=[(np.cos(a)*.37,.90+np.sin(a)*.34,.64) for a in np.linspace(0,PI,8)]; [stone(m,p,(.10,.09,.13),r,'stone',.4) for p in P]; stone(m,(0,.78,.82),(.52,.06,.22),r,'stone',.8,4); m.add(tube([(.25,1.50,-.25),(.27,1.95,-.28),(.33,2.15,-.28)],[.15,.12,.13],8),'wall',bias=.4)
    m.add(tube([(.1,.86,.8),(.75,.62,1.65)],[.022,.024],5),'wood',bias=2.); [m.add(tube([(x,.10+.17*k,.55+r.uniform(-.05,.05)),(x,.10+.17*k,1.15)],[.08,.075],7),'bark',bias=r.uniform(.4,1.6)) for k in range(3) for x in np.arange(-1.55+.09*k,-.95,.18)]
def old_fence(m,L=3.,seed=6):
    r=RNG(seed)
    for x in np.arange(-L/2,L/2,.24):
        if r.random()<.14: continue
        h=r.uniform(.62,.98); t=r.normal(0,.05); timber(m,(x,-.03,0),(x+t,h,.02),r.uniform(.08,.14),.05,(0,0,1),r.choice((.6,1.,1.5)),r=r,seg=2)
    for y in(.30,.66): timber(m,(-L/2-.1,y,-.05),(L/2+.05,y+r.normal(0,.05),-.05),.08,.05,(0,0,1),.8,r=r,seg=5)
def flag(m,x,z,s,r):                   # a broken flagstone, sunk in at one side
    k=int(r.integers(5,8)); a=np.sort(r.uniform(-.35,.35,k)+np.arange(k)*2*PI/k); q=s*r.uniform(.72,1.1,k); t=r.uniform(-.03,.03,2); P=[(x+c*np.cos(b),.035+t@A([np.cos(b),np.sin(b)]),z+c*.72*np.sin(b)) for b,c in zip(a,q)]; V=[(x,.04,z)]+P+[(p[0],-.05,p[2]) for p in P]; b=r.choice((-.7,-.2,.3)); ra=r.choice(['stone','stone','wall'])
    raw(m,V,[[0,i+1,(i+1)%k+1] for i in range(k)],ra,b,(0,1,0)); raw(m,V,[f for i in range(k) for f in ([i+1,(i+1)%k+1,(i+1)%k+1+k],[i+1,(i+1)%k+1+k,i+1+k])],ra,b-1.1,(0,.2,1))
def steps(m):
    r=RNG(8); [flag(m,r.uniform(-.1,.1)+.36*np.sin(i*1.9),i*.46,r.uniform(.20,.34),r) for i in range(6)]; [flag(m,r.uniform(-.8,.8),r.uniform(0,2.5),r.uniform(.07,.14),r) for i in range(9)]
def rubble_heap(m): rubble(m,(0,0,0),1.3,.8,.55,40,77)
def chimney_smoke(m): m.add(cube((0,-.02,0),(.05,.015,.05)),'earth')
def roots_floor(m): [root(m,q,w,90+i) for i,(q,w) in enumerate(((((-1.8,-.06,-.4),(-.9,.12,.1),(0,.05,-.1),(.9,.14,.3),(1.9,-.08,.2)),.15),(((-.8,.05,.05),(-.2,.10,.6),(.5,.03,.9),(.9,-.08,1.4)),.10),(((.2,.05,0),(.6,.12,-.5),(1.4,-.06,-.8)),.09)))]
HOUSES=dict(
 xa_gable=(crooked_gable,9,{}),xa_long=(crooked_long,-7,{}),xa_far=(lambda m:crooked_gable(m,W=3.7,D=3.6,he=1.95,up=1.0,rise=2.2,seed=14,lit=(1,0),roof='shingle',lean=-.05,ivyside=-1,flue=0),-13,{}),
 xa_long2=(lambda m:crooked_long(m,W=5.2,D=3.7,he=1.8,rise=2.15,seed=23,lit=(1,1,0),door_u=.72,dormer=.27,lean=.03,ivyside=1,chim=.24),8,{}),xa_hut=(lambda m:crooked_gable(m,W=3.9,D=3.8,he=1.95,up=.42,rise=2.15,seed=36,j=.22,lit=(1,1),roof='shingle',lean=-.05,ivyside=-1,flue=0,door_at=2.9),-12,{}),
 xb_gable=(ruined_gable,9,{}),xb_long=(ruined_long,-7,{}),xb_far=(lambda m:ruined_gable(m,W=3.7,D=3.6,he=1.95,up=1.0,rise=2.2,seed=14,holdout=False,lean=-.07),-13,{}))
SMALL=dict(x_laundry=laundry,x_bell=bell_yoke,x_oven=bread_oven_old,x_fence=old_fence,x_fence_b=lambda m:old_fence(m,2.2,9),x_steps=steps,x_rubble=rubble_heap,chimney_smoke=chimney_smoke,x_roots=roots_floor)
if __name__=='__main__':
    import sys
    for n,(b,yaw,_) in HOUSES.items():
        if len(sys.argv)<2 or sys.argv[1] in n: write(n,b,yaw)
    for n,b in SMALL.items():
        if len(sys.argv)<2 or sys.argv[1] in n: write(n,b,0,cull=False)
