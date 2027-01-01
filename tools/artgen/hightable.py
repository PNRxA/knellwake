"""The High Table: the last and highest hall of Saint Ebb's, where the supper for the dead was carried in every evening. Its roof has gone, its windows stand open, the ribs of its vault reach for what
they held. Long tables run through it, one laid for the dead, one laid with nothing, one that somebody has turned over to hide behind; stone servers still carry in what is not there.
Built out of the stone of the Cloister (cloisters.py) and laid round the ground by edges.py. Free walls of the map are tables where they lie across the picture and, here and there, where they run
up it: a table is as solid as a wall and as broad. `python3 hightable.py [name]` writes the meshes. Nothing in here is solid: what stops feet are the edges in the game's data."""
import numpy as np
from kit import *
from oldhouses import *
from halls import Stretch,crooked
from cloisters import ashlar,ring,rise,column,join,scratched,drum,house,PALE,DIM,WIDE as CL,MUCH as CM
from graves import robe,slabp,pebble,spoonlet
import cloisters,edges,props
from edges import dealt,turned
quad=lambda m,P,ramp,bias,out=(0,0,1):raw(m,P,[[0,1,2],[0,2,3]],ramp,bias,out)
def part(m,at=(0,0,0),turn=(0,0,0)):        # something built by itself, then set down somewhere: `join` takes it in
    q=Model('q'); q.skinned=False; M=rot(turn); q.fit=lambda v,_=None:A(v,float)@M.T+A(at,float); return q
def within(m,f,at=(0,0,0),turn=(0,0,0)): q=part(m,at,turn); g=q.fit; q.fit=lambda v,_=None:m.fit(g(v)) if m.fit else g(v); f(q); join(m,q)
# ---------------------------------------------------------------------------------------------------------------- what the hall is made of
def rib(m,p,d,R,upto,r,w=.10,tone=1.1):     # it springs from p towards d (x,z), a quarter of a circle of radius R, and has broken off at `upto` (0..1)
    d=unit((d[0],0,d[1])); n=max(3,int(round(R*upto*3.0))+1); T=np.linspace(0,upto*PI/2,n); P=[A(p,float)+d*R*(1-np.cos(t))+A((0,R*np.sin(t),0)) for t in T]; s=np.cross(d,(0,1,0))
    for k,(a,b) in enumerate(zip(P,P[1:])):  # its stones, each with a lit back, a lit face and a shaded one
        t=unit(b-a); o=np.cross(s,t); o=o if o[1]>0 else -o; q=w*r.uniform(.90,1.10); j=r.normal(0,.008,3); a,b=a+t*.008+j,b-t*.008+j; V=[a-s*q-o*q*.8,a+s*q-o*q*.8,a+s*q+o*q,a-s*q+o*q,b-s*q-o*q*.8,b+s*q-o*q*.8,b+s*q+o*q,b-s*q+o*q]; V=A(V); F=A([[0,1,5],[0,5,4],[1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,0,4],[3,4,7],[4,5,6],[4,6,7]]); c=V.mean(0); nn=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); x=((V[F].mean(1)-c)*nn).sum(1)<0; F[x]=F[x][:,::-1]; nn[x]*=-1; nn=nn/(np.linalg.norm(nn,axis=1,keepdims=True)+1e-9); bi=tone+r.choice((-.35,0,.3)); raw(m,V,F,str(r.choice(('statue','dust','statue'))),bi+.75*nn[:,1]-.55*(nn[:,0]>.5)+.1*(nn[:,2]>.5))
def shaft(m,x,y0,y1,r,z=.16,tone=.9,foot=True,w=.15,ribs=(),R=1.7):      # three rods in one, a cup of leaves, and what is left of the ribs that sprang from it
    l=r.normal(0,.05); X=lambda y:x+l*(y-y0)/max(1,y1-y0); q=(y0+y1)/2+r.uniform(-.3,.3)
    for a,b,k in ((-w*.95,-.02,.60),(w*.95,-.02,.60),(0,w*.55,1.)): m.add(tube([(X(y0)+a,y0,z+b),(X(q)+a,q,z+b),(X(y1)+a,y1-.16,z+b)],[w*k]*3,6),'statue',bias=tone-.25*(a>0)+.15*(a==0))
    if foot: brick(m,(x,y0+.10,z),(w*2.1,.10,w*1.9),(0,r.uniform(-5,5),0),'statue',tone-.3); brick(m,(x,y0+.25,z),(w*1.8,.05,w*1.6),(0,r.uniform(-5,5),0),'dust',tone+.2)
    else: m.add(tube([(x,y0-.30,z-.08),(x,y0-.10,z),(x,y0+.04,z)],[.03,w*1.1,w*1.9],7),'dust',bias=tone)
    m.add(tube([(X(y1),y1-.20,z),(X(y1),y1-.08,z),(X(y1),y1+.05,z)],[w*1.3,w*1.6,w*2.3],8),'dust',bias=tone+.2); brick(m,(X(y1),y1+.08,z),(w*2.3,.045,w*2.1),(0,r.uniform(-5,5),r.uniform(-4,4)),'statue',tone+.6)
    for d,u in ribs: rib(m,(X(y1)+.09*d[0],y1+.10,z+.05*d[1]),d,R,u,r)
def course(m,a,b,y,r,z=.10,gone=.12,ramp='statue',h=.055,d=.13,tone=1.3):       # a moulding along the wall: in lengths, some have dropped out
    u=a
    while u<b-.1:
        w=min(r.uniform(.5,1.05),b-u); w=b-u if b-u-w<.25 else w
        if r.random()>gone: brick(m,(u+w/2,y+r.normal(0,.010),z),(w/2-.010,h,d),(0,0,r.normal(0,.8)),ramp,tone+r.uniform(-.3,.3))
        u+=w
def lights(m,c,w,y0,sp,h,seed,keep=.6,glass=3,z=-.06):        # what is left in a window: posts, two small arches, a ring above them, and shards that nobody has dared to sweep up
    r=RNG(seed); t=.055; s=lambda P,k=t:m.add(tube(P,[k]*len(P),5),'statue',bias=1.15+r.uniform(-.2,.2)); arc=lambda cx,q,y,H,T:s([(cx+q*a,y+rise(a,H),z) for a in T],.045); two=w>1.0; X=(-w/3,w/3) if two else (0,)
    brick(m,(c,y0-.05,.06),(w+.16,.075,.24),(0,0,r.uniform(-1.5,1.5)),'statue',1.35)
    for i,x in enumerate(X):
        k=1. if r.random()<keep else r.uniform(.20,.62); l=r.normal(0,.03); s([(c+x,y0,z),(c+x+l*.5,y0+(sp-y0)*k*.5,z),(c+x+l,y0+(sp-y0)*k,z)],.065)
    E=[-w,*X,w]
    for i,(a,b) in enumerate(zip(E,E[1:])):
        q=(b-a)/2; u=r.random(); T=np.linspace(-1,1,7); T=T if u<keep else T[:int(r.integers(3,5))] if u<keep+.25 else T[-3:]; arc(c+(a+b)/2,q,sp-.05,q*1.15,T)
    if r.random()<keep+.15: a0=r.uniform(0,6); q=w*.34; s([(c+q*np.cos(a),sp+h*.50+q*np.sin(a),z) for a in np.linspace(a0,a0+r.uniform(3.4,6.2),10)],.045)
    for i in range(glass):
        x=c+r.uniform(-.80,.80)*w; y=r.uniform(y0+.15,sp+.1); q=r.uniform(.12,.20); raw(m,[(x-q,y-q*1.3,z-.02),(x+q*.9,y-q*1.5,z-.02),(x+q*.5,y+q*1.2,z-.02),(x-q*.7,y+q*1.6,z-.02)],[[0,1,2],[0,2,3]],('glassb','plumcloth','must','glassb')[int(r.integers(4))],1.0+r.uniform(-.3,.5),(0,0,1))
def dead(m,x,y,z,seed,v=0,ramp='leather',tone=-.3):     # one of those the table was laid for. v: 0 waits, 1 has put the head down, 2 holds the bowl up, 3 looks at who comes in
    r=RNG(seed); g=part(m,(x,y,z),(0,r.uniform(-9,9),r.uniform(-3,3))); f=g.fit; g.fit=lambda p,_=None:m.fit(f(p)) if m.fit else f(p); low=v==1
    g.add(tube([(0,-.10,0),(0,.22,.0),(0,.50,.04 if not low else .16),(0,.62,.07 if not low else .30)],[.30,.25,.22,.09],8,flat=.72),ramp,bias=tone+.2); h=A((0,.76,.10) if not low else (.03,.56,.44)); g.add(ell(h,(.145,.175,.155),(14 if not low else 70,(0,24,0,0)[v],0),nu=8,nv=5),ramp,bias=tone+.6)
    if not low: g.add(ell(h+(0,-.03,.095),(.085,.105,.07),(8,0,0),nu=7,nv=4),'ink',bias=.4); g.add(ell(h+(0,-.055,.115),(.055,.055,.045),nu=7,nv=4),'bone',bias=-1.1); [brick(g,h+(q*.024,-.035,.160),(.013,.014,.006),(0,0,0),'ink',2.) for q in(1,-1)]
    E={0:((.27,.16,.36),(-.27,.16,.36)),1:((.30,.17,.40),(-.20,.17,.52)),2:((.12,.62,.46),(-.12,.62,.46)),3:((.27,.16,.36),(-.34,.16,.30))}[v]
    for q,e in zip((1,-1),E): e=A(e); g.add(tube([(q*.20,.50,.06),(q*.28,.28,.16) if v!=2 else (q*.27,.42,.28),e],[.085,.080,.060],6),ramp,bias=tone+.35); g.add(ell(e+(-.02*q,.0,.05),(.042,.028,.065),nu=6,nv=3),'bone',bias=-.4)
    if v==2: bowl(g,(0,.66,.52),.13,r)
    join(m,g)
def cloth(m,a,b,z0,z1,y,seed,drop=.55,ramp='chalk',tone=-1.2,holes=.10):          # from u=a to u=b: over the table and down its front in folds, its hem in rags
    g=noise(seed,2.3); r=RNG(seed); n=max(4,int((b-a)/.24)); U=np.linspace(a,b,n+1); hem=[drop*(1+.16*g([u*1.7,3,0]))-r.uniform(0,.10) for u in U]
    rows=[lambda u,i:(u,y+.012*g([u*1.3,0,0]),z0),lambda u,i:(u,y+.018*g([u,2,0]),(z0+z1)/2),lambda u,i:(u,y+.010*g([u*1.2,4,0]),z1),lambda u,i:(u+.03*g([u*3,5,0]),y-hem[i]*.5,z1+.035+.035*np.sin(u*13+seed)),lambda u,i:(u+.05*g([u*3,7,0]),y-hem[i],z1+.045+.050*np.sin(u*13+seed+.4))]
    P=A([[f(u,i) for i,u in enumerate(U)] for f in rows]); V,F,C=cells(P,[[not(j>2 and r.random()<holes) for i in range(n)] for j in range(4)]); raw(m,V,F,ramp,[tone+(.25,.55,-.55,-1.0)[j]+.38*g([i*1.9,j*.7,0])+(.28*np.sin(U[i]*13+seed+1.2) if j>1 else 0) for j,i in C],(0,1,.6))
def setting(m,x,y,z,r,over=False,far=1,spoon=True,s=.125): bowl(m,(x,y,z),s*r.uniform(.92,1.08),r,over); spoon and spoonlet(m,(x+.17,y+.012,z+.05*far),r.uniform(60,120)*far)
def taper(m,x,y,z,h,r): m.add(tube([(x,y,z),(x+r.normal(0,.006),y+h,z)],[.036,.030],6),'wax',bias=.6); m.add(ell((x,y+.008,z),(.085,.012,.075),nu=7,nv=3),'wax',bias=-.2)
# ---------------------------------------------------------------------------------------------------------------- its walls
def hall(name,bays,seed,H=4.9,lean=.0,sag=.16,gap=None,ivy=(),ends=(1,1),marks=()):
    """a stretch of the great wall. bays: (breadth, what is in it: trace, open, feast, hearth, blank, server, rack); gap: where its top has come down (from, to, how low)"""
    W=sum(b for b,_ in bays); s=Stretch(name,W,H,seed,lean,sag,.02,.09); m=s.m; r=s.r; e=noise(seed+5,1.5); X=np.concatenate([[0],np.cumsum([b for b,_ in bays])]); f=breach(W,H+.3,gap[0],gap[1],seed+6,gap[2],2.3) if gap else (lambda u:H+.3); w_=lambda b:min(1.28,b/2-.52)
    def top(u):
        k=min(len(bays)-1,max(0,int(np.searchsorted(X,u,side='right'))-1)); c=(X[k]+X[k+1])/2; t=min(f(u),H+.30*e([u*.8,0,0])+.14*e([u*3,2,0]))
        return min(t,2.35+1.9*max(0,abs(u-c)-w_(bays[k][0])*.55)**.7+.15*e([u*4,1,0])) if bays[k][1]=='open' else t
    C=[((a+b)/2,w_(b-a),k) for a,b,(_,k) in zip(X,X[1:],bays)]; SP,HI=2.72,1.15; holes=[]
    for c,w,k in C:
        if k in('trace','open'): holes.append(lambda u,y,c=c,w=w:abs(u-c)<w and 1.42<y<SP+rise((u-c)/w,HI)+.05)
        if k=='hearth': holes.append(lambda u,y,c=c:abs(u-c)<1.05 and y<1.52)
        if k=='rack': holes.append(lambda u,y,a=c-W/2+.35,b=c+W/2-.35:a<u<b and .5<y<.5+.58*int((min(top(u),3.6)-.85)/.58))
        if k=='server': holes.append(lambda u,y,c=c:abs(u-c)<.62 and .85<y<2.55+rise((u-c)/.62,.6))
    ashlar(m,0,W,0,top,seed+1,skip=lambda u,y:any(h(u,y) for h in holes),tone=-.02,moss=.045,big=1.30,high=H+.35); ashlar(m,0,W,0,lambda u:.46+.05*e([u,7,0]),seed+2,z=.14,tone=.08,moss=.14,big=1.35,deep=.18,back=False,skip=lambda u,y:any(k=='hearth' and abs(u-c)<1.12 for c,w,k in C))
    for (a,b),(c,w,k) in zip(zip(X,X[1:]),C):
        if k!='hearth' and min(top(a+.4),top(b-.4))>1.5: course(m,a+.28,b-.28,1.32,r)
        if k in('trace','open'): ring(m,c,w,SP,HI,seed+21+int(c*3),keep=(lambda t:True) if k=='trace' else (lambda t:abs(t+.05)>.52),z=.10,tone=1.45); lights(m,c,w,1.42,SP,HI,seed+31+int(c*3),.72 if k=='trace' else .25,4 if k=='trace' else 2)
        if k=='feast': ring(m,c,w+.08,SP-.35,HI,seed+21+int(c*3),z=.10,tone=1.35); painted(m,c,w,1.48,SP-.35,HI,seed+41)
        if k=='hearth': hearth(m,c,min(top(c),H),seed+51,r)
        if k=='server': quad(m,[(c-.68,.8,-.34),(c+.68,.8,-.34),(c+.68,3.3,-.34),(c-.68,3.3,-.34)],'ink',1.3); ring(m,c,.64,2.5,.62,seed+22,z=.10); brick(m,(c,.84,.06),(.72,.07,.28),(0,0,1),'statue',1.3); within(m,lambda q:carrier(q,0),(c,.90,-.10))
        if k=='rack': shelves(m,a+.35,b-.35,min(top(a+.5),top(b-.5))-.3,seed+61,r)
    for i,x in enumerate(X):             # between two windows a shaft, from the floor to where the vault began
        if (i==0 and not ends[0]) or (i==len(X)-1 and not ends[1]): continue
        x_=min(max(x,.20),W-.20); t=min(top(x_),top(max(0,x_-.25)),top(min(W,x_+.25))); y1=min(3.15+r.uniform(-.1,.1),t-.12)
        if t<1.1: continue
        full=y1>2.9; R=[]
        if full: R=[((0,1),r.uniform(.35,.62)),((.85,.55),r.uniform(.30,.85)),((-.85,.55),r.uniform(.30,.85))]; R=[q for q in R if r.random()<.86]
        shaft(m,x_,.0,y1,r,z=.22,ribs=R,R=1.55)
    if gap: within(m,lambda q:fallen_(q,seed+7,((gap[1]-gap[0])*.45+.3,.34),.50,2),((gap[0]+gap[1])/2,0,.02))
    for i,x in enumerate(ivy): leaves(m,seed+80+i,(x,.1,.14),6,30,(r.normal(0,.12),1),(0,0,1),.10,.13,high=H-.6,wide=.60)
    [scratched(m,x,y,seed+70+i,z=.07) for i,(x,y) in enumerate(marks)]; kept(m); return s
def painted(m,c,w,y0,sp,h,seed):         # the supper as it was: somebody painted it on the wall, and somebody else has scratched out the faces
    r=RNG(seed); g=noise(seed,2.); z=.062; P=[(c-w,y0),(c+w,y0),(c+w,sp)]+[(c+w*x,sp+rise(x,h)) for x in(.8,.5,.0,-.5,-.8)]+[(c-w,sp)]; n=len(P); q=(c,(y0+sp)/2+.2); raw(m,[(*q,z)]+[(*p,z) for p in P],[[0,i+1,(i+1)%n+1] for i in range(n)],'sack',[-2.45+.16*(i%3) for i in range(n)],(0,0,1))
    f=lambda Q,ra,bi,k=1:raw(m,[(x,y,z+.006*k) for x,y in Q],[[0,i,i+1] for i in range(1,len(Q)-1)],ra,bi,(0,0,1)); t=y0+.56; disc=lambda x,y,a,b,n:[(x+a*np.cos(u),y+b*np.sin(u)) for u in np.linspace(0,2*PI,n+1)[:-1]]
    for i in range(5):                   # five of seven, each with a round of gold behind the head; the one in the middle is larger
        x=c+w*(-.76+.38*i); k=1.22 if i==2 else 1.; y=t+.46*k; ra=('plumcloth','must','glassb','plumcloth','rust')[i]; f(disc(x,y,.215*k,.235*k,10),'must',-.2,1); f([(x-.22*k,t),(x+.22*k,t),(x+.15*k,y-.10),(x-.15*k,y-.10)],ra,(.1,-1.3,.2,.5,.1)[i],2); f(disc(x,y,.110*k,.135*k,8),'bone',-.3,3)
        for _ in range(4): a=r.uniform(-.8,.8); brick(m,(x+r.normal(0,.03),y+r.normal(0,.04),z+.025),(.12,.011,.004),(0,0,np.degrees(a)),'ink',2.)
    f([(c-w*.98,t-.13),(c+w*.98,t-.11),(c+w*.98,t+.05),(c-w*.98,t+.04)],'chalk',-.7,4); f([(c-w*.98,y0+.03),(c+w*.98,y0+.03),(c+w*.98,t-.11),(c-w*.98,t-.13)],'chalk',-1.7,4); [f([(c+w*x-.06,t-.06),(c+w*x+.06,t-.06),(c+w*x+.09,t+.05),(c+w*x-.09,t+.05)],'rust',.2,5) for x in(-.74,-.37,0,.37,.74)]
    for X,Y,q in ((-.86,y0+.12,.20),(.80,sp+.02,.26),(.30,y0+.10,.15),(-.55,sp+.45,.20),(.95,y0+.45,.16)): x=c+X*w; Q=[(x+q*k*np.cos(a)*1.3,Y+q*k*np.sin(a)) for a,k in zip(np.linspace(0,2*PI,8)[:-1],r.uniform(.6,1.1,7))]; Q=[(min(max(x,c-w),c+w),max(y,y0)) for x,y in Q]; Q=[(x,min(y,sp+rise((x-c)/w,h))) for x,y in Q]; f(Q,'statue',.2+r.uniform(-.3,.3),7)        # where the plaster has come off
def hearth(m,c,top,seed,r):             # an ox went in there. The irons are still polished; the ash is two hundred years old
    quad(m,[(c-1.15,0,-.62),(c+1.15,0,-.62),(c+1.15,1.7,-.62),(c-1.15,1.7,-.62)],'ink',.9); quad(m,[(c-1.1,.03,-.62),(c+1.1,.03,-.62),(c+1.1,.03,.10),(c-1.1,.03,.10)],'char',.2,(0,1,0)); [m.add(ell((c+x,.04,-.18),(.42,.12,.20),(0,20*x,0),nu=8,nv=4),'dust',bias=-1.6+.3*x) for x in(-.35,.30)]
    for q in (1,-1): ashlar(m,c+q*1.28-.26,c+q*1.28+.26,0,lambda u:1.55,seed+int(q)+3,z=.34,tone=.15,deep=.34,big=1.05); quad(m,[(c+q*1.02,0,.34),(c+q*1.02,0,-.6),(c+q*1.02,1.5,-.6),(c+q*1.02,1.5,.34)],'wall',-.7,(-q,0,0))
    n=7; T=np.linspace(-1,1,n+1)
    for i in range(n): a,b=T[i]*1.50,T[i+1]*1.50; y=lambda x:1.50+.16*(1-(x/1.5)**2); i==4 or quad(m,[(c+a+.01,y(a),.42),(c+b-.01,y(b),.42),(c+b-.01,y(b)+.36,.42),(c+a+.01,y(a)+.36,.42)],('statue','dust')[i%2],1.1+r.uniform(-.3,.4)); quad(m,[(c+a,y(a)+.36,.42),(c+b,y(b)+.36,.42),(c+b,y(b)+.36,.0),(c+a,y(a)+.36,.0)],'statue',1.9,(0,1,0))
    h=min(top-.25,4.5); w0,w1=1.30,.62; e=noise(seed,1.5)      # the hood over it
    rows=5; Y=np.linspace(1.96,h,rows+1); hw=lambda y:w0+(w1-w0)*(y-1.96)/max(.1,4.5-1.96); hz=lambda y:.36-.30*(y-1.96)/max(.1,4.5-1.96)
    for j in range(rows):
        x=-hw(Y[j]); 
        while x<hw(Y[j])-.06:
            w=min(r.uniform(.34,.66),hw(Y[j])-x); k=hw(Y[j+1])/hw(Y[j]); quad(m,[(c+x+.01,Y[j]+.01,hz(Y[j])),(c+x+w-.01,Y[j]+.01,hz(Y[j])),(c+(x+w)*k-.01,Y[j+1]-.01,hz(Y[j+1])),(c+x*k+.01,Y[j+1]-.01,hz(Y[j+1]))],r.choice(PALE),.75+r.choice((-.5,0,.3))-.9*(j==0)); x+=w
    for q in (1,-1): raw(m,[(c+q*hw(Y[0]),Y[0],hz(Y[0])),(c+q*hw(Y[0]),Y[0],0),(c+q*hw(h),h,0),(c+q*hw(h),h,hz(h))],[[0,1,2],[0,2,3]],'wall',-.4,(q,.2,0))
    for q in (1,-1): m.add(tube([(c+q*.62,0,.30),(c+q*.62,.62,.28),(c+q*.60,.78,.34)],[.035,.03,.045],5),'iron',bias=2.0)
    m.add(tube([(c-.95,.66,.30),(c+1.02,.64,.30),(c+1.06,.50,.32),(c+1.20,.49,.32)],[.026]*4,5),'iron',bias=2.4); m.add(tube([(c+.15,1.5,.05),(c+.15,1.05,.05),(c+.20,.96,.05),(c+.26,1.03,.05)],[.018]*4,4),'iron',bias=1.8); bowl(m,(c-1.30,1.98,.20),.14,r); stack(m,(c+1.25,1.98,.16),4,.14,r)
def stack(m,c,n,s,r,ramp='wood'):       # so many bowls one in the other, never quite straight
    c=A(c,float); l=r.normal(0,.035,2); P=[];R=[]
    for k in range(n): q=s*r.uniform(.93,1.06); y=k*s*.42; o=A((l[0]*k*.5+r.normal(0,.008),0,l[1]*k*.3)); P+=[c+o+(0,y,0),c+o+(0,y+s*.40,0)]; R+=[q*.66,q]
    m.add(tube(P,R,7),ramp,bias=r.uniform(.5,1.3)); m.add(ell(P[-1]+A((0,.004,0)),(s*.84,.006,s*.80),nu=7,nv=3),'bark',bias=-1.2)
def plate_(m,c,s,r,ramp='steel'): m.add(ell(c,(s,s,.020),(-13+r.uniform(-4,4),0,r.uniform(-9,9)),nu=9,nv=3),ramp,bias=-1.3+r.uniform(-.4,.5)); m.add(ell(A(c)+(0,.004,.016),(s*.62,s*.62,.012),(-13,0,0),nu=8,nv=3),ramp,bias=-2.1)
def shelves(m,a,b,top,seed,r):           # everything was washed up once more, and put away
    n=max(2,int((min(top,3.6)-.55)/.58)); quad(m,[(a,.5,-.22),(b,.5,-.22),(b,.5+n*.58,-.22),(a,.5+n*.58,-.22)],'ink',1.2)
    for j in range(n+1):
        y=.50+.58*j; t=r.normal(0,.010); timber(m,(a-.06,y-t*2,.07),(b+.06,y+t*2,.07),.055,.36,(0,0,1),1.5,r=r,seg=4,bend=.006); x=a+.17
        if j==n: break
        while x<b-.1:
            u=r.random()
            if u<.50: stack(m,(x,y+.03,.08),int(r.integers(2,6)),.13,r)
            elif u<.74: plate_(m,(x,y+.20,-.02),.165,r)
            elif u<.84: bowl(m,(x,y+.03,.08),.13,r,True)
            x+=r.uniform(.30,.37)
    [timber(m,(a+(b-a)*u,.42,.17),(a+(b-a)*u+r.normal(0,.02),.5+n*.58+.1,.17),.09,.18,(0,0,1),1.,r=r,seg=2) for u in(0,.5,1)]; [stack(m,(a+x,.02,.30+.05*(i%2)),int(r.integers(3,8)),.14,r) for i,x in enumerate(np.arange(.3,b-a-.2,.62))]
def kept(m,z=.30,round_=None):           # nothing of it stands out further where somebody walks past it: between a doorstep and the eaves
    for v in m.V:
        k=(v[:,1]>.20)&(v[:,1]<1.35)
        if round_ is None: v[k,2]=np.minimum(v[k,2],z)
        else: d=np.hypot(v[k,0],v[k,2]); v[k]*=np.stack([q:=np.minimum(1,round_/np.maximum(d,1e-6)),0*q+1,q],1)
def fallen_(m,seed,R=(1.,.6),h=.42,ribs=2):      # of the vault: a boss with four stumps, lengths of rib, stones
    r=RNG(seed); rubble(m,0,0,R[0],R[1],h*.75,0,seed)
    for _ in range(int(9+R[0]*3)): a,q=r.uniform(0,2*PI),np.sqrt(r.random()); s=r.uniform(.11,.22)*(1.15-.4*q); brick(m,(R[0]*q*np.cos(a),h*.8*(1-q)**1.1+s*.30,R[1]*q*np.sin(a)),(s*r.uniform(.9,1.6),s*.55,s),(r.uniform(-16,16),r.uniform(-40,40),r.uniform(-16,16)),r.choice(PALE),.5+r.uniform(-.8,.5))
    for k in range(ribs): a=r.uniform(-.5,.5)+k*2.2; c=A((r.uniform(-.4,.4)*R[0],.12,r.uniform(.0,.4)*R[1])); within(m,lambda q:rib(q,(0,0,0),(1,0),1.5,r.uniform(.45,.65),r),tuple(c),(r.uniform(82,88),np.degrees(a),r.uniform(-12,12)))
def boss(m,v=0):                        # the keystone of the vault, as it fell: seven bowls are cut round its rim, and it has stumps where the ribs went
    r=RNG(3501+v); q=part(m,(0,(.34,.30,.26)[v],0),((38,8,10),(56,-20,0),(30,24,-14))[v]); q.add(tube([(0,-.26,0),(0,-.10,0),(0,.16,0),(0,.20,0)],[.30,.50,.50,.44],9),'statue',bias=.6); q.add(ell((0,.20,0),(.30,.05,.30),nu=9,nv=4),'dust',bias=1.0); [q.add(ell((.37*np.cos(a),.19,.37*np.sin(a)),(.088,.035,.088),nu=7,nv=3),'ink',bias=1.1) for a in np.arange(7)*2*PI/7]
    for i,a in enumerate((.3,1.9,3.5,5.1)): i==v or within(q,lambda k:rib(k,(0,0,0),(1,0),1.5,r.uniform(.18,.40),r,.13),(.40*np.cos(a),.02,.40*np.sin(a)),(0,-np.degrees(a),-78))
    join(m,q); kept(m,round_=.83); [pebble(m,(r.uniform(-.8,.8),.04,r.uniform(-.3,.7)),r.uniform(.07,.14),r,PALE) for _ in range(8)]
def low_(name,W,seed,gone=.30):         # to the south: a railing of stone, small arches of it, its rail in pieces, no higher than a hip
    s=Stretch(name,W,1.,seed,0,.0,.02,.08); m=s.m; r=s.r; e=noise(seed+5,1.2); ashlar(m,0,W,0,lambda u:.20+.03*e([u*2,0,0]),seed+1,tone=.0,deep=.36,moss=.14,high=.26); n=round(W/.45); was=True
    for i in range(n+1):
        x=W*i/n; there=e([x*.8,4,0])<.9-2*gone
        if there: h=.46 if was else r.uniform(.30,.46); m.add(tube([(x,.18,-.16),(x+r.normal(0,.01),h,-.16)],[.065,.055],5),'statue',bias=.9+r.uniform(-.3,.3))
        if there and was and i: brick(m,(x-W/n/2,.50,-.16),(W/n/2-.006,.048,.15),(0,r.uniform(-2,2),r.uniform(-2.5,2.5)),('statue','dust')[i%2],1.2+r.uniform(-.3,.3)); brick(m,(x-W/n/2,.41,-.13),(W/n/2-.05,.05,.04),(0,0,0),'wall',.1)
        elif r.random()<.4: brick(m,(x-.1,.06,.12),(.18,.05,.11),(r.uniform(-9,9),r.uniform(-40,40),8),'dust',.6)
        was=there
    return s
def side_(name,L,seed,H=.95,shafts=2):   # a wall one looks along: what is left of its shafts stands up from it, some still bent over to where the other wall was
    m=cloisters.along(name,L,seed,H); r=RNG(seed+9)
    for i in range(shafts):
        z=-L/2+L*(i+.5)/shafts+r.normal(0,.12); y=(r.uniform(2.3,2.9),r.uniform(1.2,1.6))[(i+seed)%2]; q=part(m,(r.normal(0,.03),0,z),(r.uniform(-3,3),r.uniform(-9,9),r.uniform(-3,3))); tall=y>2
        shaft(q,0,0,y,r,z=0,ribs=[((1,.15),r.uniform(.35,.55)),((-1,.1),r.uniform(.30,.50))][:2 if seed%3==2 else 1] if tall else (),R=1.15,w=.17); tall or [brick(q,(r.normal(0,.05),y+.16,0),(.17,.07,.14),(6,r.uniform(0,90),-9),'dust',1.)]; join(m,q)
    return m
# ---------------------------------------------------------------------------------------------------------------- the long tables: 1.1 m broad, as high as a hip. They are what the map calls a wall
def legs(m,a,b,y,r,step=1.9,z=.34,ramp='statue'):      # slabs on edge with a foot, and the dark between them
    n=max(2,round((b-a)/step)+1)
    for i in range(n): x=a+.30+(b-a-.60)*i/(n-1); brick(m,(x,y/2,0),(.11,y/2,z),(0,r.uniform(-3,3),r.uniform(-2,2)),ramp,.45+r.uniform(-.3,.3)); brick(m,(x,.06,0),(.19,.06,z+.08),(0,r.uniform(-3,3),0),'dust',.3)
    quad(m,[(a+.1,.02,-.40),(b-.1,.02,-.40),(b-.1,.02,.42),(a+.1,.02,.42)],'ink',1.2,(0,1,0)); quad(m,[(a+.1,.0,-.38),(b-.1,.0,-.38),(b-.1,y,-.38),(a+.1,y,-.38)],'ink',.9); quad(m,[(a+.25,.0,.12),(b-.25,.0,.12),(b-.25,y-.05,.12),(a+.25,y-.05,.12)],'wall',-1.9)
def top_(m,a,b,y,r,tone=1.0,ramp='wood',n=4,half=.50,split=None):     # its boards, scrubbed for seven hundred years
    for k in range(n):
        z=-half+(k+.5)*2*half/n; x0,x1=a+r.uniform(-.02,.10)*(1 if k%2 else .3),b-r.uniform(-.02,.10)*(.3 if k%2 else 1); timber(m,(x0,y+r.normal(0,.008),z),(x1,y+r.normal(0,.008),z),2*half/n-.012,.075,(0,1,0),tone+r.choice((-.4,-.1,.2,.45)),ramp,r=r,seg=5,bend=.002)
    quad(m,[(a+.05,y-.03,half-.005),(b-.05,y-.03,half-.005),(b-.05,y-.15,half-.01),(a+.05,y-.15,half-.01)],'wood',-.3)
def longtable(name,W,seed,what,ends=(0,0)):
    """what: 'nothing' (bare, paler where the plates stood), 'dead' (a cloth, a bowl for each, lights burnt down)"""
    s=Stretch(name,W,1.,seed,.0,.0,.0,.0); m=s.m; r=s.r; g=noise(seed+3,.9); f=m.fit; m.fit=lambda v,b=None:(lambda v:v+np.stack([0*v[:,0],.055*g(v*[.9,0,0])*(v[:,1]>.3),.07*g(v*[.6,0,0]+[0,0,3])],1))(f(v)); y=.90
    legs(m,0,W,y-.08,r); top_(m,0,W,y-(what!='nothing')*.03,r,.9 if what=='nothing' else .3)
    if what=='nothing':
        for i,x in enumerate(np.arange(.42,W-.2,.74)):
            for q in (1,-1):
                if r.random()<.14: continue
                c=(x+r.normal(0,.05),y+.046,q*.27+r.normal(0,.02)); raw(m,[c]+[(c[0]+.135*np.cos(a),c[1],c[2]+.115*np.sin(a)) for a in np.linspace(0,2*PI,9)[:-1]],[[0,k+1,(k+1)%8+1] for k in range(8)],'sack',-1.75+r.uniform(-.2,.2),(0,1,0))
        [brick(m,(x,y+.05,z),(.012,.006,.10),(0,t,0),'ink',1.5) for x,z,t in((W*.31,.0,30),(W*.33,.03,26),(W*.35,.0,31),(W*.34,.02,-60))]
        m.add(tube([(W*.62,y+.05,.04),(W*.62,y+.16,.04)],[.05,.036],6),'wax',bias=-.4); within(m,lambda q:tipped(q,seed),(W*.18,0,.60),(0,12,0))
    else:
        a,b=(0. if not ends[0] else .7),(W if not ends[1] else W-.7); cloth(m,a-.02,b+.02,-.50,.50,y+.055,seed+4,.58,tone=-1.45)
        for i,x in enumerate(np.arange(.40,W-.2,.72)):
            for q in (1,-1):
                if r.random()<.07: continue
                setting(m,x+r.normal(0,.05),y+.065,q*.30+r.normal(0,.02),r,r.random()<.10,q,r.random()<.75)
        for x in np.arange(.8,W-.3,1.5): taper(m,x+r.normal(0,.1),y+.065,r.normal(0,.03),r.uniform(.05,.20),r)
        x=W*.57; m.add(ell((x,y+.19,-.02),(.11,.115,.125),(10,25,0),nu=8,nv=5),'bone',bias=-.2); [brick(m,(x+.035+q*.042,y+.19,.10),(.022,.024,.01),(0,20,0),'ink',2.) for q in(1,-1)]
    return s
def tipped(m,seed):                      # a stool on its side
    r=RNG(seed+40); m.add(tube([(0,.16,0),(.05,.17,.05)],[.17,.17],8),'wood',bias=1.3); [timber(m,(.02+.0*a,.16+.11*np.sin(a),.05+.0),(-.30,.16+.16*np.sin(a),-.10+.16*np.cos(a)),.04,.04,(0,1,0),.8,r=r,seg=1) for a in(.5,2.6,4.6)]
def overturned(name,W,seed):             # somebody has thrown it over to hide behind. It has helped for a while: there are bolts in it
    s=Stretch(name,W,1.,seed,.0,.05,.0,.05); m=s.m; r=s.r; H=1.12
    for k in range(4):
        y=.14+.285*k; u=-.02
        timber(m,(0+r.uniform(-.04,.10),y,.10-.05*k),(W-r.uniform(-.04,.10)-(1.1 if k==3 else 0),y+r.normal(0,.01),.10-.05*k),.275,.07,(0,0,1),(.3,.9,.5,1.1)[k],'wood',r=r,seg=5,bend=.003)
    quad(m,[(.05,.0,-.10),(W-.05,.0,-.10),(W-.05,H-.15,-.16),(.05,H-.15,-.16)],'ink',1.); [brick(m,(W*u,.55,.17-.03),(.05,.50,.03),(-8,0,r.uniform(-3,3)),'wood',1.4) for u in(.16,.84)]
    for u in (.14,.5,.86): timber(m,(W*u,.95,-.16),(W*u+r.normal(0,.06),1.02,-.62),.12,.10,(0,1,0),.8,r=r,seg=1); timber(m,(W*u,.30,-.16),(W*u+r.normal(0,.06),.32,-.62),.12,.10,(0,1,0),.5,r=r,seg=1); timber(m,(W*u,1.02,-.60),(W*u,.30,-.60),.11,.09,(0,1,0),1.1,r=r,seg=1)
    for _ in range(3): x,y=W*r.uniform(.2,.8),r.uniform(.35,.95); d=A((r.uniform(-.3,.3),r.uniform(.05,.30),1.)); m.add(tube([(x,y,.10),A((x,y,.10))+d*.30],[.014,.012],4),'wood',bias=2.2); raw(m,[A((x-.04,y,.10))+d*.30,A((x+.04,y+.02,.10))+d*.30,A((x,y+.02,.10))+d*.42],[[0,1,2]],'bone',.5)
    for i in range(6): x=r.uniform(.2,W-.2); bowl(m,(x,.02,.34+r.uniform(0,.24)),r.uniform(.11,.14),r,r.random()<.45)
    spoonlet(m,(W*.4,.03,.52),30); spoonlet(m,(W*.66,.03,.44),110); return s
def uptable(name,L,seed,what):           # the same, seen from its end: from z=-L/2 to L/2
    m=Model(name); m.skinned=False; r=RNG(seed); g=noise(seed+3,.9); m.fit=lambda v,_=None:(lambda v:v+np.stack([.07*g(v*[0,0,.6]),.05*g(v*[0,0,.9]+[2,0,0])*(v[:,1]>.3),0*v[:,0]],1))(A(v,float)); y=.90; q=part(m,turn=(0,90,0)); f=q.fit; q.fit=lambda v,_=None:m.fit(f(v)); legs(q,-L/2,L/2,y-.08,r); join(m,q)
    for k in range(4): x=-.50+(k+.5)*.25; timber(m,(x,y+r.normal(0,.008),-L/2+r.uniform(-.02,.08)),(x,y+r.normal(0,.008),L/2-r.uniform(-.02,.08)),.238,.075,(0,1,0),(.9 if what=='nothing' else .3)+r.choice((-.35,-.1,.2,.4)),r=r,seg=5,bend=.002)
    quad(m,[(-.48,y-.04,L/2-.02),(.48,y-.04,L/2-.02),(.48,y-.16,L/2-.03),(-.48,y-.16,L/2-.03)],'wood',.2); quad(m,[(-.40,0,L/2-.14),(.40,0,L/2-.14),(.40,y-.1,L/2-.14),(-.40,y-.1,L/2-.14)],'wall',-.9)
    Z=np.arange(-L/2+.40,L/2-.2,.72)
    if what=='nothing':
        for z in Z:
            for s in (1,-1):
                if r.random()<.14: continue
                c=(s*.27,y+.046,z+r.normal(0,.05)); raw(m,[c]+[(c[0]+.125*np.cos(a),c[1],c[2]+.125*np.sin(a)) for a in np.linspace(0,2*PI,9)[:-1]],[[0,k+1,(k+1)%8+1] for k in range(8)],'sack',-1.75+r.uniform(-.2,.2),(0,1,0))
    else:
        n=int(L/.3); U=np.linspace(-L/2-.02,L/2+.03,n+1); P=A([[(x+(.05*np.sin(u*11+seed) if abs(x)>.5 else 0),y+.055+.014*g([x*2,0,u*1.4]) if abs(x)<.52 else y-.42-.08*g([x,0,u*2]),u) for u in U] for x in(-.60,-.505,0,.505,.60)]); V,F,C=cells(P); raw(m,V,F,'chalk',[(-2.1,-1.25,-1.0,-2.4)[j]+.36*g([i*1.9,j*.7,0]) for j,i in C],(0,1,0)); X=np.linspace(-.52,.52,6); P=A([[(x,y+.055-d*(1+.14*np.sin(x*9+seed)),L/2+.03+.05*(d>0)+.03*np.sin(x*14)*(d>0)) for x in X] for d in(0,.28,.56)]); V,F,C=cells(P); raw(m,V,F,'chalk',[-2.0-.35*j+.3*(i%2) for j,i in C],(0,0,1))
        for z in Z:
            for s in (1,-1): r.random()<.07 or setting(m,s*.30,y+.065,z+r.normal(0,.05),r,r.random()<.1,s,r.random()<.6)
        for z in np.arange(-L/2+.75,L/2-.2,1.45): taper(m,r.normal(0,.03),y+.065,z,r.uniform(.06,.20),r)
    return m
# ---------------------------------------------------------------------------------------------------------------- the place of the keeper: what the whole map is named after
def middle(name='ht_high_m',W=6.2,seed=3601):    # the door, and over it a window like a plate, set for seven. Who sat in the middle went through there to fetch more
    s=Stretch(name,W,8.0,seed,.0,.10,.0,.06); m=s.m; r=s.r; c=W/2; e=noise(seed+5,1.4); R=1.66; cy=4.55; w=2.15; sp=1.55; h=1.15; gab=lambda u:min(6.95-.50*abs(u-c-.3)**1.25+.25*e([u*2.5,0,0]),(4.3+1.3*u+.2*e([u*3,2,0])) if u<1.2 else 99)
    hole=lambda u,y:abs(u-c)<w and y<sp+rise((u-c)/w,h) or np.hypot(u-c,y-cy)<R; ashlar(m,0,W,0,gab,seed+1,skip=hole,tone=.05,moss=.03,big=1.25,high=7.1); ring(m,c,w,sp,h,seed+2,z=.18,tone=1.6); ring(m,c,w+.32,sp,h+.30,seed+3,keep=lambda t:t<.35 or t>.7,z=.06,tone=.8)
    for q in (1,-1): shaft(m,c+q*(w+.34),0,1.75,r,z=.28,w=.13); brick(m,(c+q*(w+.34),1.91,.24),(.34,.10,.26),(0,0,q*3),'statue',1.4)
    quad(m,[(c-w-.1,0,-1.3),(c+w+.1,0,-1.3),(c+w+.1,sp+h,-1.3),(c-w-.1,sp+h,-1.3)],'ink',.9); [brick(m,(c+r.normal(0,.03),.03+.03*k,-.30-.34*k),(w-.06,.05,.18),(0,r.uniform(-1,1),0),'statue',.9-.5*k) for k in range(3)]
    n=18; T=np.linspace(0,2*PI,n+1)          # its rim of wedges
    for i in range(n):
        a,b=T[i]+.012,T[i+1]-.012; k=(i*7)%n in(2,); o=.12+r.uniform(0,.04); d=r.uniform(.26,.34); P=[(c+q*np.cos(t),cy+q*np.sin(t),o) for q,t in((R,a),(R,b),(R+d,b),(R+d,a))]; k or quad(m,P,('statue','dust')[i%2],1.35+r.uniform(-.35,.35)+.5*np.sin((a+b)/2)); quad(m,[P[0],P[1],(P[1][0],P[1][1],-.3),(P[0][0],P[0][1],-.3)],'wall',-.5,(-np.cos(a),-np.sin(a),0))
    st=lambda P,q=.06,t=1.2:m.add(tube(P,[q]*len(P),5),'statue',bias=t); hub=.46; st([(c+hub*np.cos(t),cy+hub*np.sin(t),-.05) for t in np.linspace(.2,5.9,13)],.075)
    for i in range(7):                       # seven places, each a bowl of glass at the rim; two spokes have gone, and three of the bowls
        a=PI/2+2*PI*i/7; u=(np.cos(a),np.sin(a)); v=(-u[1],u[0]); q=.40; x,y=c+1.18*u[0],cy+1.18*u[1]; k=i in(1,4,5); g=np.linspace(0,2*PI,10) if not k else np.linspace(a+.4,a+3.6,7); st([(x+q*np.cos(t),y+q*np.sin(t),-.05) for t in g],.05)
        if not k: raw(m,[(x,y,-.08)]+[(x+q*np.cos(t),y+q*np.sin(t),-.08) for t in np.linspace(0,2*PI,9)[:-1]],[[0,j+1,(j+1)%8+1] for j in range(8)],('glassb','must','plumcloth','glassb','must','orange','plumcloth')[i],[.9+.5*(j%3==0)-.5*(j%4==1) for j in range(8)],(0,0,1))
        if i not in(2,5): b=a+PI/7; st([(c+hub*np.cos(b),cy+hub*np.sin(b),-.05),(c+R*np.cos(b),cy+R*np.sin(b),-.05)],.05)
    for q in (1,-1): rib(m,(c+q*(W/2-.35),3.7,.15),(-q*.5,1),1.5,.55,r,.12); rib(m,(c+q*(W/2-.35),3.7,.15),(q*.8,.6),1.5,(.75,.45)[q>0],r,.12); m.add(tube([(c+q*(W/2-.35),3.3,.10),(c+q*(W/2-.35),3.52,.14),(c+q*(W/2-.35),3.7,.15)],[.05,.22,.32],7),'dust',bias=1.2)
    leaves(m,seed+9,(W-.5,2.6,.10),5,26,(-.1,1),(0,0,1),.10,.13,high=7.,wide=.5); kept(m); return s
def seats(name,seed,right,W=5.3):        # to both sides of it the high table itself, on two steps: three places each. They have sat down in time
    s=Stretch(name,W,5.2,seed,.02*(-1 if right else 1),.16,.0,.06); m=s.m; r=s.r; e=noise(seed+5,1.5); k=-1 if right else 1; far=lambda u:(u if right else W-u); top=lambda u:4.9-.16*far(u)-(1.5 if right and 2.3<u<3.6 else 0)+.35*e([u*1.2,0,0]); Zb=-2.35; C=[W*(i+.5)/3+(.22 if i==(2 if right else 0) else 0)*(-1 if right else 1) for i in range(3)]; q=part(m,(0,0,Zb)); f=q.fit; q.fit=lambda v,_=None:m.fit(f(v))
    hole=lambda u,y:any(abs(u-c)<.55 and 2.3<y<3.35+rise((u-c)/.55,.62) for c in C); ashlar(q,0,W,0,top,seed+1,skip=hole,tone=-.25,moss=.05,big=1.3,high=5.4); [ring(q,c,.56,3.3,.64,seed+20+i,z=.09) for i,c in enumerate(C)]; [lights(q,c,.55,2.3,3.3,.62,seed+30+i,.6,1) for i,c in enumerate(C)]; join(m,q)
    ashlar(m,0,W,0,lambda u:.24,seed+2,z=.0,tone=.35,moss=.10,big=1.2,deep=.5,back=False); ashlar(m,0,W,.20,lambda u:.46,seed+3,z=-.42,tone=.2,moss=.03,big=1.2,deep=1.9,back=False,high=.48)
    for i,c in enumerate(C):             # seats with high backs; the nearer to the door, the higher
        h=2.2+.28*(2-i if right else i)+r.uniform(-.1,.1); within(m,lambda b:(slabp(b,[(-.46,.5),(.46,.5),(.46,h-.35),(.0,h+.25),(-.46,h-.35)],.10,('dust','statue','dust')[i],.35),[b.add(tube([(x,.5,.10),(x,h-.3,.10)],[.075,.065],5),'statue',bias=1.2) for x in(-.46,.46)],b.add(ell((0,h-.28,.10),(.13,.13,.03),nu=8,nv=3),'ink',bias=.9)),(c,0,-2.02),(0,0,r.uniform(-2.5,2.5)))
    y=1.30; Z0,Z1=-1.36,-.62; n=6              # the board, on trestles of stone
    for i in (0.35,W/2,W-.35): brick(m,(i,.86,(Z0+Z1)/2),(.13,.42,.30),(0,r.uniform(-4,4),0),'statue',.3)
    quad(m,[(0,.46,Z0+.1),(W,.46,Z0+.1),(W,y,Z0+.1),(0,y,Z0+.1)],'ink',.9); within(m,lambda b:top_(b,0,W,0,r,.5,half=(Z1-Z0)/2,n=3),(0,y-.035,(Z0+Z1)/2)); a,b=(0,W-.9) if right else (.5,W); cloth(m,a,b,Z0+.03,Z1,y+.055,seed+4,.52,tone=-1.15)
    D=((0,'shroud'),(1,'leather'),(3,'plumcloth')) if not right else ((2,'plumcloth'),(None,''),(0,'leather'))
    for i,(c,(v,ra)) in enumerate(zip(C,D)):
        if v is not None: dead(m,c,1.01,-1.66,seed+50+i,v,ra,(-.1,.0,-1.3)[('shroud','leather','plumcloth').index(ra)])
        if v!=2: setting(m,c+(.0 if v!=1 else -.38),y+.065,-.92,r,v is None,1)
        if v is None: m.add(ell((c-.3,y+.09,-.95),(.16,.03,.12),(0,30,0),nu=7,nv=3),'sack',bias=.2)
    for x in (C[0]+.55,C[1]+.50): taper(m,x,y+.065,-1.0,r.uniform(.14,.26),r)
    for i,x in enumerate((W*.30,W*.72)): m.add(ell((x,y+.085,-.86),(.15,.03,.11),nu=8,nv=3),'steel',bias=-1.2)       # dishes, polished, empty
    shaft(m,(W-.25) if right else .25,0,3.3,r,z=.16,ribs=[((0,1),.5),((.8*k,.6),.7),((-.8*k,.6),.35)],R=1.6); within(m,lambda b:fallen_(b,seed+7,(.9,.36),.46,1),(W*(.62 if right else .3),0,-.22)); kept(m); return s
# ---------------------------------------------------------------------------------------------------------------- things that stop feet
def pier(m,v=0):                         # four rods round a core: 0 still holds its ribs up, 1 broke off at a man's height, 2 is a stump with the rest beside it
    r=RNG(3301+v); H=(3.35,2.15,.95)[v]; q=part(m,turn=(0,(8,-14,20)[v],(1.5,-4.5,3)[v])); brick(q,(0,.09,0),(.42,.11,.42),(0,0,0),'statue',.4); brick(q,(0,.24,0),(.34,.06,.34),(0,45,0),'dust',.9); y=.28
    while y<H-.05:                       # drums, each turned a little
        h=min(r.uniform(.44,.66),H-y); t=r.uniform(-4,4); ox,oz=r.normal(0,.014,2); q.add(tube([(ox,y+.01,oz),(ox,y+h-.01,oz)],[.235,.232],8),'statue',bias=.55+r.uniform(-.25,.25)); [q.add(tube([(ox+.235*np.cos(a),y+.012,oz+.235*np.sin(a)),(ox+.235*np.cos(a),y+h-.012,oz+.235*np.sin(a))],[.090,.088],5),'statue',bias=(1.15 if np.sin(a)>.5 else .95 if np.cos(a)<-.5 else .3)+r.uniform(-.2,.2)) for a in np.radians((90+t,180+t,0+t))]; y+=h
    if v==0: q.add(tube([(0,H-.02,0),(0,H+.12,0),(0,H+.30,0)],[.30,.36,.52],8),'dust',bias=1.); brick(q,(0,H+.34,0),(.50,.055,.46),(0,3,2),'statue',1.5); [rib(q,(.16*a,H+.38,.14*b),(a,b),1.7,u,r,.115) for a,b,u in((1,.25,.72),(-1,.25,.52),(.3,1,.40),(-.25,-1,.55))]
    else: [brick(q,(r.uniform(-.12,.12),H+.06,r.uniform(-.1,.1)),(.16,.10,.14),(r.uniform(-12,12),r.uniform(0,90),r.uniform(-12,12)),('dust','statue')[k],1.1) for k in range(2)]
    join(m,q)
    if v==1: leaves(m,3391,(.0,.2,.26),5,20,(.05,1),(0,0,1),.06,.11,high=2.0,wide=.28)
    if v: drum(m,(.52*(-1)**v,0,.46),r,.22,.50,.5+v); within(m,lambda b:rib(b,(0,0,0),(1,0),1.5,.5,r,.11),(-.52*(-1)**v,.10,.34),(88,35,0)); kept(m,round_=.60)
    [pebble(m,(r.choice((-1,1))*r.uniform(.40,.72),.04,r.uniform(.0,.60)),r.uniform(.07,.14),r,PALE) for _ in range((5,7,9)[v])]
def carrier(m,v):                        # those who carried in, cut in stone so that there were always enough. They still do
    r=RNG(3401+v); st=lambda *p,w=.06,t=.9:m.add(tube(p,[w*1.2,w,w*.8],6),'statue',bias=t); k=lambda y:.88*y
    robe(m,[(0,.34,.29,0,0),(.50,.26,.22,.01,.01),(.96,.21,.17,0,0),(1.26,.24,.155,0,-.01),(1.40,.10,.095,0,.0)][:3 if v==4 else 5],3410+v,tone=.5); hd=A((0,1.54,.05)); m.add(tube([(-.10,.98,.16),(0,.55,.25),(.06,.10,.31)],[.13,.16,.17],6,flat=.3),'dust',bias=1.1) if v!=4 else None
    if v==0: st((.23,1.27,.02),(.36,1.05,.16),(.34,1.38,.24)); st((-.23,1.27,.02),(-.30,1.02,.16),(-.12,.94,.30)); m.add(ell((.34,1.44,.20),(.36,.030,.28),(6,0,-5),nu=11,nv=3),'statue',bias=1.5); m.add(ell((.34,1.47,.20),(.27,.012,.20),(6,0,-5),nu=10,nv=3),'wall',bias=-.1)       # a tray at his shoulder
    if v==1: st((.23,1.27,.02),(.30,1.08,.22),(.10,1.12,.38)); st((-.23,1.27,.02),(-.26,1.0,.20),(.02,.88,.36)); m.add(tube([(.06,.86,.40),(.08,1.00,.40),(.10,1.16,.40),(.11,1.28,.40)],[.09,.15,.10,.07],8),'dust',bias=1.1); m.add(tube([(.02,1.18,.44),(-.06,1.20,.52),(-.09,1.14,.56)],[.04,.03,.02],5),'dust',bias=1.3)      # a jug. It has never run out, as nothing has ever run
    if v==2: st((.23,1.27,.02),(.34,1.12,.18),(.05,1.44,.24)); st((-.23,1.27,.02),(-.34,.98,.10),(-.30,.86,.28)); bowl(m,(-.28,.86,.34),.14,r)      # a finger to the lips
    if v==3: [st((q*.23,1.27,.02),(q*.30,1.02,.18),(q*.16,.96,.36)) for q in(1,-1)]; m.add(ell((0,.99,.40),(.34,.030,.22),nu=11,nv=3),'statue',bias=1.5); m.add(ell((0,1.0,.40),(.24,.20,.17),cut=(0,1),nu=9,nv=4),'dust',bias=1.); m.add(ell((0,1.21,.40),(.035,.04,.035),nu=6,nv=3),'statue',bias=1.5); hd=None     # a dish under its cover. His head has gone, and he has not noticed
    if v==4: m.add(ell((0,.97,0),(.20,.05,.16),(8,0,6),nu=8,nv=3),'dust',bias=1.4); q=part(m,(.50,.12,.40),(0,-38,86)); robe(q,[(0,.21,.17,0,0),(.30,.24,.155,0,0),(.44,.10,.095,0,0)],3490,tone=.5); q.add(ell((0,.58,.03),(.135,.17,.14),nu=8,nv=5),'statue',bias=.8); join(m,q); m.add(ell((-.38,.05,.52),(.34,.026,.28),(4,20,0),nu=10,nv=3),'statue',bias=1.2); hd=None      # he has fallen, the tray first
    if hd is not None: m.add(ell(hd,(.130,.165,.135),(10,0,0),nu=9,nv=6),'statue',bias=.85); m.add(ell(hd+(0,-.03,.098),(.072,.096,.05),nu=7,nv=4),'ink',bias=1.0); m.add(tube([hd+(-.11,.0,.05),hd+(0,.165,.07),hd+(.11,.0,.05)],[.04,.05,.04],5),'dust',bias=1.3)
    elif v==3: m.add(ell((0,1.41,0),(.10,.05,.09),nu=7,nv=3),'dust',bias=1.4)
def server(m,v):
    r=RNG(3451+v); q=part(m,(0,.44,0),(0,(5,-7,4,-4,0)[v],(-3,4,-2,5,2)[v])); brick(m,(0,.09,0),(.56,.13,.48),(1,8-3*v,-2),'stone',.35); brick(m,(.01,.31,0),(.43,.13,.37),(0,-5+2*v,2),'statue',.5); carrier(q,v); join(m,q); [pebble(m,(r.choice((-1,1))*r.uniform(.5,.75),.04,r.uniform(.1,.6)),r.uniform(.07,.13),r,PALE) for _ in range(5)]
    kept(m,round_=.86)
    if v in(1,3): leaves(m,3461+v,(.10,.10,.46),4,13,(-.05,1),(0,0,1),.05,.10,high=1.2,wide=.30)
def scaffold(m,v=0):                     # the masons had got as far as that. On the second floor their breakfast still stands
    r=RNG(3701+v); X=(-2.35,-.15,2.2); Zs=(-.62,.50); H=((4.3,3.9,3.3),(3.2,4.4,4.0))[v]; lean=(.07,-.08)[v]; P=lambda x,y,z:(x+lean*y+.02*np.sin(y*3+x),y,z-.03*y); pole=lambda a,b,w=.085,t=1.0:timber(m,a,b,w,w,(0,0,1),t,'wood',r=r,seg=3,bend=.03)
    for x,h in zip(X,H):
        for z in Zs: pole(P(x,-.05,z),P(x+r.normal(0,.05),h-(.5 if z>0 else 0)+r.uniform(-.2,.2),z),.10,.9+r.uniform(-.3,.4))
        pole(P(x-.05,1.52,-.85),P(x+.05,1.56,.75),.08,.7); h>3.2 and pole(P(x,2.95,-.85),P(x,2.98,.70),.08,.7)
    for y in (1.46,2.88):
        for z in Zs: pole(P(X[0]-.35,y+r.normal(0,.05),z+.05),P(X[2]+.35,y+r.normal(0,.07),z+.05),.075,1.1)
    for k in range(4): z=-.58+.34*k; timber(m,P(X[0]-.25+r.uniform(-.2,.2),1.62,z),P(X[2]+.20-(2.0 if k==3 else r.uniform(0,.3)),1.60+r.normal(0,.02),z),.30,.05,(0,1,0),1.0+r.choice((-.4,0,.4)),r=r,seg=3,bend=.003)
    a,b=((X[0]-.3,X[1]+.4),(X[1]-.3,X[2]+.35))[v]
    for k in range(3): z=-.52+.34*k; timber(m,P(a+r.uniform(-.1,.1),3.03,z),P(b+r.uniform(-.1,.1),3.01,z),.30,.05,(0,1,0),1.2+r.choice((-.4,0,.3)),r=r,seg=2,bend=.003)
    pole(P(X[0],.1,.54),P(X[1],1.45,.54),.07,1.5); pole(P(X[2],.1,.54),P(X[1],1.45,.54),.07,1.3); timber(m,P(X[1]+.4,3.0,.5),P(X[2]+.2,1.0,.72),.17,.04,(0,0,1),1.5,r=r,seg=2)      # one board hangs
    for q in (-.17,.17): timber(m,(X[0]+.55+q,-.02,.98),P(X[0]+.72+q,2.05,.60),.055,.05,(0,0,1),1.7,r=r,seg=2)       # a ladder; the third rung is missing
    for k in range(7): u=(k+.6)/7.4; k!=2 and timber(m,(X[0]+.38+.18*u,2.05*u,.98-.38*u),(X[0]+.74+.18*u,2.05*u+r.normal(0,.01),.98-.38*u),.04,.04,(0,0,1),2.0,r=r,seg=1)
    for x,y,z in ((a+.5,3.07,-.3),(a+.95,3.07,-.1),(a+1.3,3.07,-.35)): bowl(m,P(x,y,z),.13,r,x>a+1.2)
    stack(m,P(X[1]+.5,1.65,-.2),5,.15,r); [brick(m,P(X[2]-.5+.28*i,1.72+.0*i,-.25),(.13,.09,.16),(0,r.uniform(-14,14),0),'statue',1.1) for i in range(2)]
    c=A(P(X[2]+.25,0,.35)) if not v else A(P(X[0]-.15,0,.35)); y=H[2 if not v else 0]-.5; m.add(tube([c*(1,0,1)+(0,y,0),c*(1,0,1)+(.02,1.05,0)],[.016]*2,3),'sack',bias=.5); brick(m,c*(1,0,1)+(.02,.84,0),(.22,.15,.17),(0,20,8),'statue',1.0); [m.add(tube([c*(1,0,1)+(.02,1.06,0),c*(1,0,1)+(.02+q*.2,.95,.0),c*(1,0,1)+(.02+q*.18,.70,.0)],[.014]*3,3),'sack',bias=.5) for q in(1,-1)]      # a stone in its sling, half-way
    [brick(m,(r.uniform(-2.2,2.2),.09,r.uniform(-.5,.9)),(r.uniform(.14,.24),.10,.14),(0,r.uniform(-60,60),0),r.choice(PALE),.6+r.uniform(-.4,.3)) for _ in range(7)]
def fork(m):                             # a toasting fork for an ox, rammed into the joints; a lantern on one of its prongs
    r=RNG(3751); m.add(tube([(0,-.05,0),(.03,.60,0),(-.02,1.28,0)],[.040,.034,.032],6),'iron',bias=1.9); m.add(tube([(.20,1.95,.0),(.19,1.50,0),(.10,1.32,0),(-.02,1.26,0),(-.14,1.34,0),(-.22,1.54,0),(-.25,1.82,0)],[.006,.026,.030,.034,.030,.026,.006],5),'iron',bias=2.1); m.add(tube([(.19,1.70,0),(.34,1.80,.02),(.42,1.70,.03)],[.018,.016,.014],4),'iron',bias=2.)
    c=A((.42,1.46,.03)); brick(m,c+(0,.18,0),(.12,.03,.12),(4,12,3),'iron',2.); brick(m,c+(0,.24,0),(.07,.04,.07),(4,12,3),'iron',1.7); brick(m,c+(0,-.17,0),(.11,.025,.11),(4,12,3),'iron',2.); brick(m,c,(.075,.14,.075),(0,12,3),'fire',2.2); [brick(m,c+(a*.10,0,b*.10),(.014,.16,.014),(0,0,0),'iron',1.6) for a in(1,-1) for b in(1,-1)]; [pebble(m,(.17*np.cos(a),.03,.15*np.sin(a)),.09,r,PALE) for a in(.2,1.7,3.0,4.6)]
def gatepost(m):                         # one of two that stand before the court: taller than the rest, a bowl on top that the rain fills
    r=RNG(3761); q=part(m,turn=(0,0,2.)); ashlar(q,-.44,.44,0,lambda u:3.3,3762,z=.38,tone=.1,big=1.1,deep=.74,high=3.3); [quad(q,[(s*.44,0,.38),(s*.44,0,-.36),(s*.44,3.3,-.36),(s*.44,3.3,.38)],'wall',-.5 if s>0 else .1,(s,0,0)) for s in(1,-1)]; brick(q,(0,.16,0),(.56,.16,.50),(0,2,0),'statue',.5); brick(q,(0,3.36,0),(.56,.09,.50),(0,-3,1),'statue',1.5); bowl(q,(0,3.44,0),.36,r); scratched(q,-.25,1.7,3763,z=.46); join(m,q)
def napkin(m):                           # where somebody sat on the floor beside the table, as there was no chair left: a cloth, a bowl, a spoon, flat on the stones
    r=RNG(3771); g=noise(3772,1.3); P=A([[(x+.08*g([z*3,x,0]),.014+.010*abs(g([x*2,z*2,0])),z+.08*g([x*1.2,z,4])) for x in np.linspace(-1.0,1.0,7)] for z in(-.6,-.2,.2,.6)]); V,F,C=cells(P); raw(m,V,F,'chalk',[-1.8+.4*g([i*1.7,j*.6,0]) for j,i in C],(0,1,0)); bowl(m,(-.35,.03,.1),.14,r); bowl(m,(.30,.03,-.18),.14,r,True); spoonlet(m,(-.12,.04,.15),70)
MESHES=dict(
 ht_hall_a=lambda:hall('ht_hall_a',[(3.3,'trace'),(3.3,'trace')],3001,5.0,.012,.20,gap=(5.9,8.,3.5)),
 ht_hall_b=lambda:hall('ht_hall_b',[(3.1,'open'),(3.3,'feast')],3011,4.8,-.02,.14),
 ht_hall_c=lambda:hall('ht_hall_c',[(3.5,'hearth'),(2.3,'blank')],3021,4.9,.02,.16,ivy=(4.9,),marks=((4.3,1.9),)),
 ht_hall_d=lambda:hall('ht_hall_d',[(3.3,'trace'),(2.9,'open')],3031,4.7,-.015,.18,gap=(5.0,7.,1.5),ivy=(.5,)),
 ht_hall_e=lambda:hall('ht_hall_e',[(3.1,'trace')],3041,5.1,.03,.06),
 ht_hall_f=lambda:hall('ht_hall_f',[(2.3,'blank')],3051,4.5,-.03,.05,gap=(1.5,3.,2.2)),
 ht_hall_g=lambda:hall('ht_hall_g',[(2.2,'server'),(3.1,'open')],3061,4.6,.0,.12),
 ht_rack=lambda:hall('ht_rack',[(5.9,'rack')],3071,3.9,.01,.20,ends=(0,0)),
 ht_low=lambda:low_('ht_low',4.5,3101),ht_low_b=lambda:low_('ht_low_b',4.5,3109,.50),ht_low_c=lambda:low_('ht_low_c',2.25,3121,.15),
 ht_side=lambda:side_('ht_side',4.5,3131),ht_side_b=lambda:side_('ht_side_b',4.5,3142,.8,1),ht_side_c=lambda:side_('ht_side_c',2.25,3150,.9,1),
 ht_bare=lambda:longtable('ht_bare',5.8,3201,'nothing'),ht_bare_b=lambda:longtable('ht_bare_b',5.8,3209,'nothing'),ht_laid=lambda:longtable('ht_laid',5.8,3221,'dead'),ht_laid_b=lambda:longtable('ht_laid_b',5.8,3229,'dead'),
 ht_over=lambda:overturned('ht_over',4.6,3241),ht_up_bare=lambda:uptable('ht_up_bare',4.2,3251,'nothing'),ht_up_laid=lambda:uptable('ht_up_laid',4.2,3259,'dead'),
 ht_high_m=middle,ht_high_l=lambda:seats('ht_high_l',3631,False),ht_high_r=lambda:seats('ht_high_r',3641,True))
THINGS=dict(ht_scree=cloisters.scree,**{f'ht_pier_{"abc"[v]}':(lambda m,v=v:pier(m,v)) for v in range(3)},**{f'ht_server_{"abcde"[v]}':(lambda m,v=v:server(m,v)) for v in range(5)},**{f'ht_boss_{"abc"[v]}':(lambda m,v=v:boss(m,v)) for v in range(3)},
 ht_heap=lambda m:fallen_(m,3511),ht_scaffold=scaffold,ht_scaffold_b=lambda m:scaffold(m,1),ht_fork=fork,ht_post=gatepost,ht_napkin=napkin)
TURNED=('ht_heap','ht_scree','ht_boss','ht_fork','ht_napkin','ht_server','ht_pier')      # those that may stand any way round: nothing of them is left out
def kitchen(name='ht_kitchen'):          # three fires under one roof, and a chimney for each: two are cold
    h=house(name,8.8,6.6,2.55,2.3,3801,.02,.44,.50,(1.5,3.0,6.4,7.6),(.3,8.5),chim=.02,lit=(6.4,)); r=RNG(3802); [chimney(h.r,(x,3.0,z),t,3803+i,w=.62,d=.46,lean=l,pots=1) for i,(x,z,t,l) in enumerate(((-2.9,-2.3,1.7,(.12,0)),(2.7,-2.6,1.9,(-.10,0))))]; h.bend(True); stack(h.w,(-3.9,.02,.24),8,.16,r); stack(h.w,(-3.5,.02,.28),5,.15,r); stack(h.w,(3.6,.02,.24),9,.16,r); return h
STONE=dict(ht_kitchen=kitchen,ht_larder=lambda n:house(n,6.4,3.6,2.35,1.8,3821,-.03,.34,0,(1.1,),(.3,),gap=(2.8,5.1),hole=(.40,.90),ivy=(-2.9,)),ht_pantry=lambda n:house(n,4.9,3.3,2.3,1.7,3841,.04,.24,.34,(3.6,),(4.6,),chim=.3,ivy=(2.0,)))
HOMES.update(STONE); HOUSES=[('ht_kitchen',52.9,97.75,0,1),('ht_pantry',53.0,85.75,0,1),('ht_larder',47.9,75.75,0,1)]
# ---------------------------------------------------------------------------------------------------------------- round the ground
WIDE=dict(ht_hall_a=6.6,ht_hall_b=6.4,ht_hall_c=5.8,ht_hall_d=6.2,ht_hall_e=3.1,ht_hall_f=2.3,ht_hall_g=5.3,ht_rack=5.9,ht_low=4.5,ht_low_b=4.5,ht_low_c=2.25,ht_side=4.5,ht_side_b=4.5,ht_side_c=2.25,ht_bare=5.8,ht_bare_b=5.8,ht_laid=5.8,ht_laid_b=5.8,ht_over=4.6,ht_up_bare=4.2,ht_up_laid=4.2,**CL)
class Round(edges.Pieces):
    """great windows to the north, railings to the south, broken shafts at the sides, and what has fallen out of the vault in every step that is left over"""
    seed=61; wide=WIDE; much=dict(CM,ht_hall_a=1.3,ht_hall_d=1.3,ht_hall_f=.6,ht_rack=.55,ht_hall_c=.8); apart=12; beside=.28; reach=1.8; heaps=(.60,2.5); slack=1.18
    def __init__(s,what): s.what=what
    def north(s,r,c,m,L,solid,here):
        k=(int(c[0]//38)+int(c[1]//34))%2      # (the part of the map decides what there is: no two parts are alike, and no picture has more sorts in it than it can pay for)
        if solid(c,m,6.4): return (['ht_hall_a','ht_hall_d','ht_hall_g','ht_hall_f'],['ht_hall_b','ht_hall_a','ht_hall_e','ht_hall_f'])[k]+((['ht_hall_c'],['ht_rack'])[k] if abs(m[0])<.24 else [])
        return ['cl_wall_b','cl_wall_d','cl_wall_e','cl_free_e'] if solid(c,m,3.) else ['ht_low','ht_low_c']
    def moved(s,k,p,m): return p+m*next((d for x,z,d in BACK if np.hypot(p[0]-x,p[1]-z)<.9),0.)
    def after(s,r,k,p,t,m,w,scale,here):       # the moon through the great windows
        if k in('ht_hall_a','ht_hall_d','ht_hall_e') and abs(t[1])<.3: BEAMS.append(dict(x=round(float(p[0])-.2,2),z=round(float(p[1])+1.9,2),n=2 if w>5 else 1,w=1.9,h=4.9))
    def side(s,kind,m,c): return ['ht_low' if int(c[0]//38)%2 else 'ht_low_b','ht_low_c'] if kind=='south' else ['ht_side' if int(c[1]//34)%2 else 'ht_side_b','ht_side_c']
    def heap(s,r,v,x,z): q=round(float(np.clip(v/.62,.7,1.2)),2); return 'ht_heap',int(r.integers(360)),q,round(q*r.uniform(.85,1.2),2),q
BACK=((108.4,55.7,.2),(112.1,53.8,.2),(108.8,100.6,.70),(110.8,133.,.80))        # where a long piece would cut off a corner one can stand in
CORNERS=[('ht_heap',88.2,137.9,40),('ht_heap',35,58.3,20),('ht_heap',94,168.4,200),('ht_heap',55.,144.3,75),('ht_heap',82,91.8,10),('ht_heap',86.2,138.2,250),('ht_side_c',151.55,119,0)]       # steps too small for a piece of wall
def lay(at,rect,put,what,doors=()):
    boxes=[]; BEAMS.clear()
    for n,hx,hz,yaw,side in HOUSES: p=A([q for pl in plan(n,hx,hz,yaw,side) for q in pl]); boxes.append((*p.min(0),*p.max(0)))
    edges.lay(Round(what),at,rect,lambda k,x,z,*a:put(k,x,z+.14*(np.hypot(x-36.6,z-22.7)<.5),*a),boxes+[(94.,13.,110.,16.4)],doors); put('ht_high_m',102,15.86,0); put('ht_high_l',96.3,15.86,0); put('ht_high_r',107.7,15.86,0); [put(*q) for q in CORNERS]
# which of the free walls is what: where it begins (x, z) in metres of the map. Nobody lays two alike side by side
DEAD=((108,113),(37,62),(120,92),(13,103),(137,141)); NOTHING=((57,109),(88,112),(143,69),(131,104)); UPRIGHT={(64,75):'laid',(75,95):'bare',(167,77):'bare',(143,17):'laid',(80,73):'bare'}
def standing(x0,z0,x1,z1,t,seed=0):      # a wall that stands free: (mesh, x, z, yaw, sx, sy, sz, height) ...
    here=lambda of:next((k for k in of if min(np.hypot(k[0]-x0,k[1]-z0),np.hypot(k[0]-x1,k[1]-z1))<1.6),None); L=np.hypot(x1-x0,z1-z0); a,b=A((x0,z0),float),A((x1,z1),float); d=(b-a)/L; r=RNG(int(abs(x0*7+z0*13+x1))+seed); out=[]; up=abs(d[0])<.80; u=0.
    if d[0]<0 and not up: a,b,d=b,a,-d
    k=here(UPRIGHT)
    if up and k: n=max(1,round(L/4.2)); of=[f'ht_up_{UPRIGHT[k]}']*n; s=L/n/4.2
    elif up: of,s=dealt(L,['ht_side','ht_side_b','ht_side_c'],r,[],WIDE,CM)
    elif z0==z1==143: of,s=['ht_rack','ht_rack'],L/11.8
    elif here(DEAD) or here(NOTHING) or L>9: n=max(1,round(L/5.8)); two=('ht_laid','ht_laid_b') if here(DEAD) else ('ht_bare','ht_bare_b'); of=[two[(i+int(x0))%2] for i in range(n)]; s=L/n/5.8
    else: n=max(1,round(L/4.6)); of=['ht_over']*n; s=L/n/4.6
    for k in of:
        w=WIDE[k]*s; p=a+d*(u+w/2); u+=w
        if k[:5]=='ht_up': out.append((k,p[0],p[1],round(float(np.degrees(np.arctan2(d[0],d[1])))*(1 if d[1]>0 else 1)+(180 if d[1]<0 else 0),1),1,1,round(s*1.0,3),0))
        elif up: out.append((k,p[0],p[1],round(float(np.degrees(np.arctan2(d[0],d[1])))+180*int(r.integers(2)),1),round(min(1.4,t/.74),2),r.uniform(.9,1.1),round(s*1.02,3),0))
        else: g=p+(A((0,t/2-.34)) if k=='ht_rack' else A((0,0))); out.append((k,g[0],g[1],round(turned(d),1),round(s,3),1,1,0))
    return out
# ---------------------------------------------------------------------------------------------------------------- what the old things are made of here
SWAP=dict(column=['ht_pier_a','ht_pier_b','ht_pier_c'],rubble=['ht_boss_a','ht_boss_b','ht_boss_c'],lantern=['ht_fork'],brazier=['sc_brazier'],tree_b=['gr_yew_bowls'],grave0=['gr_tall_b'],grave1=['gr_tall_c'],grave2=['gr_tall_d'],cart=['gr_cart'],scaffold=['ht_scaffold','ht_scaffold_b'],trestle_table=['gh_table'],well=['gh_well'],pallet=['gh_bed_b'],
 drum=['ht_scree'],stones=['ht_scree','ht_scree',''],bones=['gr_bones'],bowls_tied=['oh_bowls'],wall_stub=['cl_footing'],angel_down=['cl_arch_down'],fallen_cross=['cl_arch_down_b'],pylon=['ht_post'],chalk_ring=['ht_napkin'],habit_heap=['oh_bowls_b'],crock_broken=['ht_napkin'],camp=['camp'],offering=[''],post=[''])
TOMBS=['gr_tomb_b','gr_tomb_d','gr_tomb_a']; MID=((63,65),(77,65),(63,72),(77,72),(92,162),(104,162),(70,106),(86,106))       # (the four round the middle table, and those one comes in between, still hold their ribs up)
def swap(place):
    n=c=k=0
    for p in place:
        was,x,z=p[0],p[1],p[2]
        if was in('statue_a','statue_b'): p[0]='ht_server_'+'acbedacdb'[n%9]; n+=1; p[3]=round(((p[3]+180)%360-180)*.15)      # (they look at whoever comes, not at the wall)
        elif was=='tomb': p[0]=TOMBS[int(x//40+z//40)%3]; p[3]=(p[3]+90)%180-90
        elif was=='column': p[0]='ht_pier_a' if any(np.hypot(x-a,z-b)<1 for a,b in MID) else ('ht_pier_b','ht_pier_c','ht_pier_b')[int(x//31+z//29)%3]; p[3]=0
        elif was in SWAP: of=SWAP[was]; p[0]=of[int(x//37+z//33)%len(of)] if was!='scaffold' else of[int(x>155)]; p[3]=int(x*7+z*3)%41-20 if was=='rubble' else p[3]
    place[:]=[p for p in place if p[0]]
breaking=lambda was,now:now
LEFT=[]
HALLS=((63,52,90,80),(90,96,132,116),(14,82,33,104),(34,54,58,68),(138,82,166,104),(84,144,112,164),(92,18,112,46),(122,8,172,30),(118,62,140,84),(54,98,80,106))      # (where there were rooms the floor is of slabs; what lies between them is yard)
def patched(A_,seed=83):                 # and wherever nobody walks, grass and earth have come in
    r=RNG(seed); lines=[(A(p['points'],float),p['width']/2) for p in A_.get('paths',[])]; way=lambda x,z:min(np.hypot(*(P-(x,z)).T).min()-w for P,w in lines); out=[]
    spot=lambda kind,x,z,a,b:out.append(dict(kind=kind,shape=dict(poly=[list(p) for p in blob(x,z,a,b,int(r.integers(1e6)))])))
    for x0,z0,x1,z1 in HALLS:            # laid in long uneven fields, so that no edge of a room is straight
        for x in np.arange(x0+2.5,x1,4.6):
            for z in np.arange(z0+2,z1,3.6): r.random()<.90 and spot('flagstone',x+r.normal(0,.6),z+r.normal(0,.5),r.uniform(2.9,4.2),r.uniform(2.2,3.2))
    spot('cobble',33,82.4,6.4,4.6); spot('grass',30.4,83.2,3.4,2.5)      # (here one fights beside the pale floor of the first table: it ends before that)
    for _ in range(230):
        x,z=r.uniform(3,177),r.uniform(5,172); far=min(way(x,z),9.)
        if far<1. or np.hypot(x-102,z-32)<10.5: continue
        k=('grass','grass','earth','grass','flagstone')[int(r.integers(5))]; q=r.uniform(1.,2.3)*min(1.7,.6+.14*far); spot(k,x,z,q*1.5,q)
        if k=='grass' and far>3: spot('grass',x+r.uniform(-3,3),z+r.uniform(-1.6,1.6),q*1.2,q*.8); spot('earth',x+r.uniform(-1,1)*q,z+r.uniform(-1,1)*q*.6,q*.7,q*.4)
    return A_['ground']+out
PLATES=(('trestle_west',1.2,5.2),('trestle_mid',1.2,6.4),('trestle_east',1.2,5.2),('spit_foot',-1.5,7.5),('scaffold',1.,4.2),('court',.4,8.6))
KEEP=json.load(open(D+'../../data/high_table.json')); KEEP=[q['at'] for k in('finds','props','waypoints','people') for q in KEEP.get(k,[])]      # where something is found, stands or breaks
LIT=((95.2,14.75,1.38,2,2.1),(106.9,14.72,1.38,2,2.1))      # candles on the keeper's table: somebody has lit them again today
FLOOR,MOON=.5,.45; BEAMS=[]
def benches(A_,at,place,put):            # what one sat on, beside the long tables: some of it still stands there, some has been pushed away
    r=RNG(89); ways=[(A(p['points'],float),p['width']/2) for p in A_.get('paths',[])]
    for w in A_['hedges']:
        x0,z0,x1,z1,t=w['shape']['wall']; a,b=sorted((A((x0,z0),float),A((x1,z1),float)),key=lambda p:p[0]); L=np.hypot(*(b-a)); d=(b-a)/L
        if not any(min(np.hypot(*(a-k)),np.hypot(*(b-k)))<1.6 for k in DEAD+NOTHING): continue
        n=A((-d[1],d[0]))
        for u in np.arange(1.6,L-1.,2.9):
            for q in (1,-1):
                p=a+d*(u+r.normal(0,.25))+n*q*(1.02+r.uniform(0,.22))
                if r.random()<.42 or at(*p)<.8 or any(np.hypot(p[0]-o[1],p[1]-o[2])<1.5 for o in place if not o[0].startswith(('ht_laid','ht_bare','tuft'))) or any(np.hypot(p[0]-x,p[1]-z)<1.7 for x,z in KEEP): continue
                put('cl_bench',p[0],p[1],round(turned(d)+r.normal(0,4),1))
def strew(A_,at,place,put):              # before the keeper nothing lies about that one could take for a warning, or lose one in
    place[:]=[p for p in place if not(np.hypot(p[1]-102,p[2]-32)<11.5 and p[0] in('ht_napkin','ht_scree','oh_bowls','oh_bowls_b','cl_arch_down','cl_footing','tuft'))]; benches(A_,at,place,put)
def worn(A_,geo):                        # the ways are narrower than elsewhere: what is pale lights up when somebody strikes, and here one fights on them
    return dict(lines=[[[[round(float(x),2),round(float(z),2)] for x,z in p['points']],round(p['width']*WAY,2)] for p in A_.get('paths',[])],spots=[])
WAY=.30
CLOUDS=2                                 # which clouds there are (the seed of the painted ground): with these the moon stands over the keeper's court and not where the packs wait, where every stroke would light up the pale floor
if __name__=='__main__':
    import sys
    pick=lambda n:len(sys.argv)<2 or any(a in n for a in sys.argv[1:])
    for n,b in MESHES.items():
        if pick(n): x=b(); x.m.save(50) if isinstance(x,Stretch) else x.save(False)
    for n,b in THINGS.items():
        if pick(n): m=Model(n); m.skinned=False; b(m); m.save(False if n.startswith(TURNED) else 60)
    for n,b in STONE.items():
        if pick(n): b(n).save()
