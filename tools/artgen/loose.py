"""What stands about in act 1 and was made by somebody without a plane: crates, jars, barrels, sacks, stools, tables, fences, carts, coffins, beds, and the lift. Two or three of each, and what is
left of them when they break. They take the place of the straight ones (breakprops.py, props.py) in the eight maps of act 1 and nowhere else: `put` at the end, which area.py asks.
* As broad and as high as what stood there before (`OLD` says which that was; a test in view/breaks.rs compares them): what stops feet, what one can hide behind and what breaks is the game's affair.
* Which of them stands where follows from the place on the map, never from chance: everybody sees the same. Within a part of the map (`PART` metres) there are no more sorts than there were before,
  as every sort costs a draw call. What is lower than 0.62 m throws no shadow (`flat` in view/area.rs).
* Flat faces, every one with a shade of its own. They may be turned any way, so nothing of them is left out.
`python3 loose.py [name]` writes the meshes. `TURN`: whether the faces are turned over when they are written, as undercroft.py does it (docs/STYLE.md, "The Undercroft", lamplight on walls)."""
import json,sys
import numpy as np
from kit import *
from oldhouses import RNG,noise,raw,cells,brick,unit,bowl
A=np.array; PI=np.pi; TURN=False; PART=22.
# ---------------------------------------------------------------------------------------------------------------- what it is made of
def leans(seed,lean=.05,sag=.0,twist=3.,tilt=0.,wob=.03):      # how a thing has settled: it leans, it is a little twisted, no corner is where it was meant to be
    r=RNG(seed); g=noise(seed+1,1.9); h=noise(seed+2,1.5); a=r.uniform(0,2*PI); R_=ry(r.uniform(-twist,twist))@rz(tilt); d=lean*A((np.cos(a),0,.6*np.sin(a)))
    def f(v,_=None): v=A(v,float); y=np.clip(v[:,1:2],0,None); q=np.stack([g(v),-sag*np.abs(h(v)),h(v*[1,1,1]+3)],1); return (v+d*y+wob*q*A((1,1,1))*np.minimum(y*3,1))@R_.T
    return f
def solid(m,V,F,ramp,B,c=None,axis=False):      # faces that look away from `c` (or from the line x,z of `c`, upright)
    V=A(V,float); F=A(F,int); c=V.mean(0) if c is None else A(c,float); q=V[F]; n=np.cross(q[:,1]-q[:,0],q[:,2]-q[:,0]); d=q.mean(1)-c
    if axis: d[:,1]=0
    s=(n*d).sum(1)<0; F=F.copy(); F[s]=F[s][:,::-1]; raw(m,V,F,ramp,B)
def board(m,a,b,w=.09,t=.022,up=(0,1,0),bias=.6,ramp='wood',r=None,rag=0.,bend=.0):
    """from a to b, `w` broad, `t` thick, its face towards `up`. Never equally broad at both ends; rag: so much of its far end has splintered off"""
    a,b=A(a,float),A(b,float); r=r or RNG(int(abs(a@[91,37,53]+b@[17,71,29])*100)); d=b-a; L=np.linalg.norm(d); d/=L; u=unit(A(up,float)-d*(unit(up)@d)); s=np.cross(d,u); w0,w1=(w/2*r.uniform(.86,1.12) for _ in range(2)); j=lambda:r.normal(0,.05*w)
    P=[(j(),-w0),(j(),w0)]+([(L/2,(w0+w1)/2+bend)] if bend else [])+([(L-rag*r.uniform(.5,1),w1),(L-rag*r.uniform(0,.3),w1*.35),(L-rag*r.uniform(.6,1),-w1*.1),(L,-w1*.6),(L-rag*.5,-w1)] if rag else [(L+j(),w1),(L+j(),-w1)])+([(L/2,-(w0+w1)/2+bend)] if bend else []); n=len(P)
    V=[a+d*x+s*y+u*(t/2*k) for k in(1,-1) for x,y in P]+[a+d*L*.45+s*bend*.5+u*(t/2*k) for k in(1,-1)]; F=[];B=[];O=[]; turn=np.sign(sum(P[i][0]*P[(i+1)%n][1]-P[(i+1)%n][0]*P[i][1] for i in range(n)))
    for i in range(n): q=(i+1)%n; x,y=P[q][0]-P[i][0],P[q][1]-P[i][1]; o=(d*y-s*x)*turn; F+=[[2*n,i,q],[2*n+1,n+q,n+i],[i,n+i,n+q],[i,n+q,q]]; B+=[bias,bias-.5]+[bias+(.9 if abs(x)<abs(y) else .35)]*2; O+=[u,-u,o,o]
    V=A(V); F=A(F); f=(np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]])*A(O)).sum(1)<0; F[f]=F[f][:,::-1]; raw(m,V,F,ramp,B)
def lathe(m,P,n,ramp,tone,r,c=(0,0,0),wob=.03,flat=1.,turn=None,shade=(-.3,0,.25),lean=(0,0),top=True,gone=()):
    """round things, thrown or stuffed by hand: P = (height, radius[, ramp, tone]); every face has a shade of its own; gone: pairs (ring, side) that are not there"""
    c=A(c,float); t=r.uniform(0,2*PI) if turn is None else turn; V=[]; T=np.linspace(0,2*PI,n,endpoint=False)+t; q=1+r.normal(0,wob,n)
    for y,w,*_ in P: V+=[c+((w*q[i]*(1+r.normal(0,wob*.4)))*np.cos(a)+lean[0]*y,y,w*q[i]*flat*np.sin(a)+lean[1]*y) for i,a in enumerate(T)]
    V=A(V); ra,B,F=[],[],[]; own=r.choice(shade,n)
    for j in range(len(P)-1):
        p=P[j+1]; k=p[2] if len(p)>2 and p[2] else ramp; b=tone+(p[3] if len(p)>3 else 0)
        for i in range(n):
            if (j,i) in gone: continue
            e=b+own[i]+r.choice((-.12,0,.12)); F+=[[j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n],[j*n+i,(j+1)*n+(i+1)%n,(j+1)*n+i]]; ra+=[k]*2; B+=[e]*2
    F=A(F); mid=V[F].mean(1); nn=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); j=A([int(f[0])//n for f in F]); ys=A([p[0] for p in P]); rs=A([p[1] for p in P]); ax=c+np.stack([lean[0]*mid[:,1],mid[:,1]*0,lean[1]*mid[:,1]],1); o=mid-ax; o[:,1]=0; o/=np.linalg.norm(o,axis=1,keepdims=True)+1e-9
    dy,dr=(ys[1:]-ys[:-1])[j],(rs[1:]-rs[:-1])[j]; o=o*dy[:,None]+A((0,1,0))*(-dr[:,None]); s=(nn*o).sum(1)<0; F[s]=F[s][:,::-1]; raw(m,V,F,ra,B)
    return V[-n:]
def lid_(m,ring,ramp,bias,dy=0.,up=(0,1,0)): V=A(ring); c=V.mean(0); raw(m,np.concatenate([V,[c]])+A((0,dy,0)),[[len(V),i,(i+1)%len(V)] for i in range(len(V))],ramp,bias,up)      # what shuts a round thing, or the dark in it
def quad(m,P,ramp,b,out=(0,0,1)): raw(m,P,[[0,1,2],[0,2,3]],ramp,b,out)
def string(m,P,w=.013,ramp='sack',bias=.8): m.add(tube(P,[w]*len(P),3),ramp,bias=bias)
def knotted(m,c,R,r,ramp='sack',bias=.6,w=.013,n=8,flat=1.,tilt=0.): string(m,[A(c)+(R*np.cos(a),tilt*np.cos(a)+r.normal(0,.006),R*flat*np.sin(a)) for a in np.linspace(0,2*PI,n+1)],w,ramp,bias)
def straws(m,P,r,L=.12,ramp='straw',tone=-2.6,w=.010):      # each a sliver of one face
    V=[]
    for p in P: a=r.uniform(0,2*PI); d=A((np.cos(a),r.uniform(-.15,.35),np.sin(a)))*L*r.uniform(.6,1.2); s=unit(np.cross(d,(0,1,0)))*w; V+=[A(p)-s,A(p)+s,A(p)+d]
    raw(m,V,np.arange(len(V)).reshape(-1,3),ramp,tone+r.uniform(-.8,1.,len(P)),(0,1,.4))
def put_in(m,f,at=(0,0,0),turn=(0,0,0),s=1.):      # something built by itself, set down in something else
    M=rot(turn)*s; o=m.fit; was=lambda v:o(v,None) if o else v; m.fit=lambda v,_=None:was(A(v,float)@M.T+A(at,float)); f(m); m.fit=o
def nails(m,P,z=(0,0,1),s=.011): [quad(m,[A(p)+(-s,-s,0),A(p)+(s,-s,0),A(p)+(s,s,0),A(p)+(-s,s,0)],'ink',1.6,z) for p in P]
def leaf(m,p,d,w,ramp,b): p,d=A(p,float),A(d,float); s=unit(np.cross(d,(0,1,.2)))*w; raw(m,[p,p+d*.5+s+(0,.012,0),p+d,p+d*.5-s+(0,.012,0)],[[0,1,2],[0,2,3]],ramp,[b,b+.5],(0,1,.3))
TONES=(.1,.5,.9,1.3)
# ---------------------------------------------------------------------------------------------------------------- crates
def crate(m,v=0,seed=None):              # 0: boards on four posts, its lid does not fit. 1: open, one board stove in, three bowls in straw. 2: a box with rope handles, nailed shut for somebody who never sent for it
    r=RNG(seed or 1900+v); w,h,d=.272,.265,.250; old=m.fit; f=leans(1910+v,.13,.0,4.,(-2.,2.5,4.)[v],.034); m.fit=(lambda x,_=None:old(f(x))) if old else f; H=2*h; ramp=('wood','wood','bark')[v]
    for s,e in(((0,0,1),(1,0,0)),((1,0,0),(0,0,1)),((-1,0,0),(0,0,1)),((0,0,-1),(1,0,0))):
        s,e=A(s,float),A(e,float); W,D=(w,d) if s[2] else (d,w); face=.35 if s[2]>0 else 0; quad(m,[s*(D-.03)-e*(W-.02)+(0,.02,0),s*(D-.03)+e*(W-.02)+(0,.02,0),s*(D-.03)+e*(W-.02)+(0,H-.03,0),s*(D-.03)-e*(W-.02)+(0,H-.03,0)],'ink',.7,s)
        if v<2:
            n=3; Y=np.cumsum([0]+list(r.uniform(.8,1.2,n))); Y=Y/Y[-1]*(H-.02)+.01
            for k in range(n):
                y=(Y[k]+Y[k+1])/2; q=Y[k+1]-Y[k]-.022; t=r.normal(0,.018); burst=v==1 and s[2]>0 and k==1; a,b=s*D-e*(W+r.uniform(-.005,.024))+(0,y+t,0),s*D+e*(W+r.uniform(-.005,.024) if not burst else -.02)+(0,y-t,0); board(m,a,b,q,.022,s,r.choice(TONES)+face,ramp,r,.10 if burst else 0.)
                if burst: board(m,s*D+e*(W+.01)+(0,y+.02,0),s*D+e*.13+(0,y+.05,0),q*.9,.022,s,.6+face,ramp,r,.07)
        else:
            n=int(r.integers(3,5)); X=np.cumsum([0]+list(r.uniform(.7,1.3,n))); X=X/X[-1]*2*W-W
            for k in range(n): x=(X[k]+X[k+1])/2; board(m,s*D+e*x+(0,r.uniform(0,.015),0),s*D+e*(x+r.normal(0,.008))+(0,H-r.uniform(.0,.02),0),X[k+1]-X[k]-.010,.022,s,r.choice(TONES)+face-.1,ramp,r)
            for y in(.10,H-.10): board(m,s*(D+.018)-e*(W+.015)+(0,y+r.normal(0,.012),0),s*(D+.018)+e*(W+.015)+(0,y+r.normal(0,.012),0),.060,.016,s,1.5+face,'wood',r)
    if v<2:
        for x in(-1,1):
            for z in(-1,1): board(m,(x*(w+.006),0,z*(d+.006)),(x*(w+.006)+r.normal(0,.008),H+r.uniform(-.02,.055),z*(d+.006)),.062,.045,(0,0,z),1.5 if z>0 else .7,ramp,r)
    if v==0:
        z=-d
        for k in range(4): q=(2*d)*(.22,.30,.20,.28)[k]; board(m,(-w-.018+r.normal(0,.018),H+.018,z+q/2),(w+.018+r.normal(0,.018),H+.018+r.normal(0,.012)+(.045 if k==3 else 0),z+q/2+(.055 if k==3 else r.normal(0,.010))),q-.014,.024,(0,1,0),(1.2,1.9,1.5,2.2)[k],ramp,r); z+=q
        nails(m,[(x*w*.99,y,d+.032) for x in(-1,1) for y in(.10,.42)])
    if v==1:
        quad(m,[(-w+.02,H*.72,-d+.02),(w-.02,H*.72,-d+.02),(w-.02,H*.68,d-.02),(-w+.02,H*.68,d-.02)],'straw',-3.4,(0,1,0)); straws(m,[(r.uniform(-w,w)*.85,H*.72+.01,r.uniform(-d,d)*.8) for _ in range(22)],r,.11,tone=-2.8,w=.012)
        for x,z,s in((-.13,.05,.100),(.11,-.07,.105),(.08,.13,.082)): bowl(m,(x,H*.70,z),s,r)
        board(m,(-w-.04,H+.022,-d+.03),(w*.70,H+.030,-d+.13),.13,.022,(0,1,0),1.9,ramp,r); board(m,(-w*.9,H+.036,-d+.18),(w+.03,H+.026,-d+.15),.10,.022,(0,1,0),1.3,ramp,r,.06); board(m,(-w*.86,.05,d+.030),(w*.84,H-.04,d+.030),.060,.018,(0,0,1),2.1,ramp,r)
    if v==2:
        z=-d
        for k in range(3): q=2*d*(.36,.30,.34)[k]; board(m,(-w-.035,H+.016,z+q/2),(w+.035,H+.016+r.normal(0,.01),z+q/2+r.normal(0,.008)),q-.010,.026,(0,1,0),(1.5,1.0,1.9)[k],ramp,r); z+=q
        for x in(-.19,.17): board(m,(x,H+.038,-d-.02),(x+.02,H+.036,d+.02),.060,.018,(0,1,0),2.3,'wood',r)
        string(m,[(-.10,H*.66,d+.045),(-.09,H*.52,d+.075),(.0,H*.46,d+.080),(.09,H*.52,d+.075),(.10,H*.66,d+.045)],.016,'sack',.9); nails(m,[(-.10,H*.68,d+.05),(.10,H*.68,d+.05)],s=.018)
        for k in range(4): quad(m,[(-.20+.035*k,H*.24,d+.030),(-.188+.035*k,H*.24,d+.030),(-.186+.035*k,H*.37,d+.030),(-.198+.035*k,H*.37,d+.030)],'bone',.4)      # (so many days)
    m.fit=old
# ---------------------------------------------------------------------------------------------------------------- clay
def jar(m,v=0):                          # 0: a big belly, cracked and sewn with wire. 1: two jugs, the small one leans on the large one. 2: tall, tied up with a cloth; whoever did it meant to come back
    r=RNG(1930+v)
    if v==0:
        P=[(0,.13),(.05,.175),(.16,.232),(.27,.236,None,.15),(.34,.205,'rust',1.2),(.42,.125,'rust',1.4),(.47,.108),(.53,.145,None,.7)]; t=lathe(m,P,9,'must',-1.5,r,wob=.035,lean=(.07,.0),gone=[(6,2)]); lid_(m,t,'ink',1.,-.035); c=[(-.05,.40,.155),(-.02,.33,.228),(-.07,.26,.245),(-.03,.18,.243),(-.06,.11,.215)]; string(m,[A(p)+(.03,0,.004) for p in c],.008,'ink',1.)
        for p in c[1:4]: string(m,[A(p)+(-.005,.010,.008),A(p)+(.065,-.006,.006)],.007,'iron',2.2)
        for q in(-1,1): string(m,[(q*.125+.03,.44,0),(q*.215+.03,.43,.01),(q*.225+.02,.33,.01)],.020,'must',-.7)
    if v==1:
        t=lathe(m,[(0,.09),(.06,.130),(.20,.150),(.34,.115),(.42,.062),(.54,.055),(.59,.078)],8,'sack',-1.7,r,(-.075,0,-.045),.04,lean=(-.05,0)); lid_(m,t,'ink',1.,-.02); string(m,[(-.15,.53,-.03),(-.235,.47,-.02),(-.225,.32,-.01)],.018,'sack',-1.)
        put_in(m,lambda m:lid_(m,lathe(m,[(0,.07),(.04,.105),(.14,.112,'glassb',-.4),(.22,.075,'glassb',-.2),(.28,.048),(.32,.066)],7,'must',-1.,r,wob=.04),'ink',1.,-.02),(.125,.0,.075),(0,0,9)); bowl(m,(-.03,.0,.165),.055,r)
    if v==2:
        t=lathe(m,[(0,.11),(.04,.150),(.20,.205),(.35,.190),(.46,.118),(.49,.105)],8,'rust',-.1,r,wob=.035,lean=(-.06,.03)); t=lathe(m,[(.43,.165),(.47,.135),(.50,.118),(.545,.105,None,.5),(.575,.050,None,.8)],8,'chalk',-1.9,r,wob=.10,lean=(-.06,.03)); lid_(m,t,'chalk',-1.)
        knotted(m,(-.028,.485,.014),.128,r,'wicker',.4,.013,7); string(m,[(-.05,.485,.14),(-.08,.40,.20),(-.06,.33,.215)],.010,'wicker',.4); m.add(ell((.02,.20,.198),(.06,.075,.014),nu=7,nv=4),'rust',bias=1.)
def hive(m):                             # a skep that has sunk to one side on three legs; the bees have gone, too
    r=RNG(1936); m.fit=leans(1937,.10,0,0,0,.015)
    for a in(.5,2.6,4.5): board(m,(.20*np.cos(a),.22,.17*np.sin(a)),(.30*np.cos(a),0,.25*np.sin(a)),.06,.05,(np.cos(a),0,np.sin(a)),.6,'wood',r)
    for z in(-.15,.0,.15): board(m,(-.32,.235,z),(.32+r.normal(0,.02),.235,z+r.normal(0,.01)),.145,.030,(0,1,0),r.choice(TONES)+.3,'wood',r)
    Y=np.linspace(.25,.80,9); P=[(y,.245*np.sqrt(max(.03,1-((y-.27)/.57)**2.3))) for y in Y]; Q=[]
    for (y,a),(z,b) in zip(P,P[1:]): Q+=[(y,a),((y+z)/2,(a+b)/2+.020,None,.2),(z-.002,b,None,-.7)]
    t=lathe(m,Q,9,'straw',-3.0,r,wob=.02,lean=(.10,0)); lid_(m,t,'straw',-2.4); quad(m,[(-.035,.27,.262),(.055,.27,.262),(.050,.335,.262),(-.025,.335,.262)],'ink',1.); straws(m,[(.05+.2*np.cos(a),.3+.05*a,.2*np.sin(a)) for a in np.linspace(0,6,9)],r,.09,tone=-2.)
def oil(m,v=0):                          # iron bands, a wick that burns at its mouth. It has to be known at a glance: always dark, always with a flame and a glowing heart
    r=RNG(1940+v); old=m.fit; m.fit=None
    P=[(0,.14),(.05,.195),(.20,.232),(.33,.205),(.42,.112),(.50,.098),(.55,.128,None,.8)] if not v else [(0,.17),(.07,.222),(.22,.226),(.34,.150),(.40,.092),(.53,.086),(.56,.118,None,.8)]; t=lathe(m,P,9,'rust',(.1,-.2)[v],r,wob=.03,lean=((.05,0),(-.06,.02))[v]); lid_(m,t,'ink',1.,-.01); o=A((((.05,0),(-.06,.02))[v][0]*.56,0,0))
    for y,w in((.11,.222),(.31,.222)) if not v else ((.15,.236),(.29,.198)): knotted(m,(y*((.05,-.06)[v]),y,0),w,r,'iron',1.7,.017,9,1.,.012)
    m.add(tube([o+(0,.53,0),o+(.01,.60,0),o+(.0,.65,.01)],[.030,.024,.014],5),'char',bias=1.); m.add(tube([o+(0,.62,0),o+(.012,.69,0),o+(-.010,.77,0),o+(.004,.86,0)],[.024,.052,.030,.003],6),'fire',bias=1.8); m.add(tube([o+(.01,.64,.02),o+(.014,.70,.02),o+(.01,.76,.02)],[.014,.024,.002],5),'fire',bias=3.2)
    for x,y,s in((.015,.215,1.),(-.075,.17,.55)): raw(m,[A((x,y,.243)),*[A((x+s*.055*np.cos(a),y+s*.070*np.sin(a),.240)) for a in np.linspace(0,2*PI,6)[:-1]]],[[0,i+1,(i+1)%5+1] for i in range(5)],'fire',[-.5,-.8,-.4,-1.,-.6],(0,0,1))
    m.add(ell((.0,.006,.03),(.25,.006,.21),nu=9,nv=3),'char',bias=-.2); m.fit=old
# ---------------------------------------------------------------------------------------------------------------- cloth
def folds(m,P,n,tone,r,c=(0,0,0),lean=(0,0),flat=.85,wob=.07,ramp='sack',deep=.10):      # a sack: a round thing whose sides have sunk in between its seams
    c=A(c,float); T=np.linspace(0,2*PI,n,endpoint=False)+r.uniform(0,1); V=[]; k=r.normal(0,wob,(len(P),n)); g=noise(int(r.integers(9999)),2.4)
    for j,(y,w,*_) in enumerate(P): V+=[c+(w*(1+k[j][i]+(deep if i%2 else -deep)*(j/len(P)))*np.cos(a)+lean[0]*y*y,y,w*flat*(1+k[j][i]+(deep if i%2 else -deep)*(j/len(P)))*np.sin(a)+lean[1]*y) for i,a in enumerate(T)]
    V=A(V); F=[];B=[]
    for j in range(len(P)-1):
        for i in range(n): a,b,e,f=j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i; F+=[[a,b,e],[a,e,f]]; x=tone+(P[j+1][2] if len(P[j+1])>2 else 0)+.35*g(V[a]*3); B+=[x+(.22 if i%2 else -.22),x+(.10 if i%2 else -.30)]
    F=A(F); mid=V[F].mean(1); nn=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); o=mid-(c+np.stack([lean[0]*mid[:,1]**2,mid[:,1]*0,lean[1]*mid[:,1]],1)); o[:,1]=0; up=A([((P[f[0]//n+1][1]-P[f[0]//n][1])) for f in F]); s=((nn*o).sum(1)/(np.linalg.norm(o,axis=1)+1e-9)-nn[:,1]*np.sign(up)*.3)<0; F[s]=F[s][:,::-1]; raw(m,V,F,ramp,B); return V[-n:]
def sack(m,v=0):                         # 0: full, tied, an ear to carry it by. 1: half empty, it has fallen in on itself. 2: two that hold each other up
    r=RNG(1950+v)
    if v==0:
        t=folds(m,[(0,.20),(.05,.245),(.20,.250),(.36,.190),(.47,.085,.3),(.50,.050,-.6),(.60,.100,.9)],10,-1.0,r,lean=(.20,0)); lid_(m,t,'sack',-2.,-.02); knotted(m,(.05,.495,0),.062,r,'wicker',.4,.014,6); quad(m,[(-.10,.14,.226),(.03,.12,.232),(.045,.25,.215),(-.08,.27,.205)],'wicker',-1.0,(0,.3,1)); string(m,[(-.11,.20,.232),(-.02,.19,.238),(.05,.20,.232)],.006,'ink',.8)
    if v==1:
        t=folds(m,[(0,.205),(.05,.235),(.18,.230),(.28,.180,.3),(.34,.13,-.5)],11,-1.5,r,lean=(-.2,0),wob=.10); t=folds(m,[(.25,.15),(.38,.12,.4),(.47,.145,.9),(.52,.155,1.1)],9,-1.2,r,(.04,0,.02),(-.1,.15),.7,.13,deep=.2); lid_(m,t,'ink',1.,-.05); straws(m,[(.06+.04*k,.03,.20+.02*(k%3)) for k in range(5)],r,.07,'wheat',0.,.014); m.add(ell((.13,.014,.20),(.10,.014,.05),nu=7,nv=3),'wheat',bias=.3)
    if v==2:
        for x,z,s,l in((-.105,-.03,.80,.35),(.125,.055,.66,-.30)): t=folds(m,[(0,.17*s*1.2),(.05,.20*s*1.2),(.22*s*1.2,.19*s*1.2),(.40*s*1.2,.13*s*1.2),(.50*s*1.2,.05,.3),(.60*s*1.2,.085,.9)],8,(-.8,-1.5)[x>0],r,(x,0,z),(l,0)); lid_(m,t,'sack',-2.,-.02); knotted(m,(x+l*(.6*s)**2,.50*s*1.2,z),.055,r,'wicker',.4,.012,6)
# ---------------------------------------------------------------------------------------------------------------- staves
def barrel(m,v=0,R=.27,H=.86):           # 0: it has settled. 1: open, a stave gone and a rope for a hoop. 2: fat and green at the foot, a tap and a bowl under it that has nothing in it
    r=RNG(1960+v); old=m.fit; f=leans(1966+v,(.05,.09,.04)[v],0,2,0,.010); m.fit=(lambda x,_=None:old(f(x))) if old else f; n=(12,11,11)[v]; B_=(.06,.052,.075)[v]; rad=lambda y:R+B_*np.sin(PI*np.clip(y/H,0,1)); T=np.linspace(0,2*PI,n,endpoint=False)+r.uniform(-.02,.02,n)*3; gone={1:[int(np.argmin(np.abs(np.sin(T)-.93)+np.abs(np.cos(T)-.35)))]}.get(v,[]); lathe(m,[(.01,R-.03),(H*.5,R+B_-.03),(H-.03,R-.03)],8,'ink',.7,r,wob=0)
    for i in range(n):
        if i in gone: continue
        a=T[i]; h=PI/n*.93; top=H+r.uniform(-.035,.03)*(1+.8*(v==1)); k=1+r.normal(0,.012); Y=(0,.30*H,.68*H,top); V=[((rad(y)*k)*np.cos(a+q)*1.02,y,(rad(y)*k)*np.sin(a+q)*1.02) for y in Y for q in(-h,h)]; V+=[((rad(top)-.035)*np.cos(a+q),top,(rad(top)-.035)*np.sin(a+q)) for q in(-h,h)]; b=r.choice((-.2,.2,.55,.9)); mossy=v==2 and r.random()<.7
        for j in range(3): solid(m,V,[[2*j,2*j+1,2*j+3],[2*j,2*j+3,2*j+2]],'moss' if mossy and j==0 else 'wood',b+(-.25,.05,.15)[j],(0,0,0),True)
        raw(m,V,[[6,7,9],[6,9,8]],'wood',b+1.1,(0,1,0)); v==1 and raw(m,[V[8],V[9],(V[9][0],H*.55,V[9][2]),(V[8][0],H*.55,V[8][2])],[[0,1,2],[0,2,3]],'wood',-1.,(-np.cos(a),0,-np.sin(a)))
    for y in ((.09,.29,.60,.77),(.10,.60,.76),(.11,.33,.66,.78))[v]:
        q=rad(y)+.014; t=r.normal(0,.016); U=np.linspace(0,2*PI,n,endpoint=False)+.1; V=[(q*np.cos(a),y*H/.86+t*np.cos(a+1)+s,q*np.sin(a)) for s in(-.022,.022) for a in U]; solid(m,V,[[i,(i+1)%n,n+(i+1)%n] for i in range(n)]+[[i,n+(i+1)%n,n+i] for i in range(n)],'rust' if r.random()<.3 else 'iron',list(r.choice((1.1,1.6,2.1),n))*2,(0,0,0),True)
    ring=[((R-.035)*np.cos(a),H-.07,(R-.035)*np.sin(a)) for a in T]; lid_(m,ring,'ink',.6 if v!=1 else 1.4,-.02 if v!=1 else -.12)
    if v!=1:
        E=np.linspace(-R+.04,R-.04,5)
        for k,(p,q) in enumerate(zip(E,E[1:])): hw=lambda z:np.sqrt(max(0,(R-.04)**2-z*z)); a,b=min(hw(p),hw(q))+.01,0; quad(m,[(-hw(p*.96),H-.065,p+.006),(hw(p*.96),H-.060,p+.006),(hw(q*.96),H-.060,q-.006),(-hw(q*.96),H-.065,q-.006)],'wood',(1.5,2.1,1.2,1.8)[k],(0,1,0))
    if v==0: bowl(m,(.06,H-.055,.05),.085,r,True)
    if v==1: knotted(m,(0,.30,0),rad(.30)+.020,r,'sack',.9,.018,10,1.,.03); string(m,[(.05,.30,rad(.3)+.03),(.09,.20,rad(.2)+.05),(.07,.12,rad(.1)+.06)],.014,'sack',.9)
    if v==2: m.add(tube([(0,.24,rad(.24)-.02),(0,.235,rad(.24)+.055),(0,.19,rad(.24)+.065)],[.026,.022,.016],5),'bronze',bias=.9); board(m,(-.035,.262,rad(.24)+.040),(.035,.262,rad(.24)+.040),.022,.018,(0,1,0),1.8,'wood',r)
    m.fit=old
# ---------------------------------------------------------------------------------------------------------------- what one sits on, what one eats at, what one sleeps in
def stool(m,v=0):                        # 0: three legs, a slab of a trunk, split. 1: four, of boards, one of them shorter. 2: a length of a trunk that somebody has sat smooth
    r=RNG(1970+v)
    if v==0: t=lathe(m,[(.395,.17),(.41,.195),(.455,.20)],8,'wood',.9,r,wob=.05,lean=(.05,0)); lid_(m,t,'wood',2.0); string(m,[(.02,.461,.01),(.10,.461,.07),(.19,.460,.10)],.008,'ink',1.); [board(m,(.10*np.cos(a),.40,.10*np.sin(a)),(.185*np.cos(a)+r.normal(0,.01),0,.185*np.sin(a)),.050,.045,(np.cos(a),0,np.sin(a)),.7,'wood',r) for a in(.5,2.5,4.7)]
    if v==1:
        m.fit=leans(1972,.05,0,0,5,.012); [board(m,(-.19,.44,z),(.19+r.normal(0,.01),.44+r.normal(0,.008),z+r.normal(0,.006)),.115,.030,(0,1,0),b,'wood',r) for z,b in((-.125,1.3),(0,1.9),(.125,1.5))]; [board(m,(x*.14,.43,z*.13),(x*.175,0,z*.165),.050,.042,(x,0,z),.8,'wood',r) for x in(-1,1) for z in(-1,1)]; board(m,(-.15,.17,.145),(.15,.19,.145),.045,.022,(0,0,1),1.,'wood',r)
    if v==2: t=lathe(m,[(0,.195),(.05,.175),(.20,.160),(.38,.168),(.44,.172)],9,'bark',.5,r,wob=.07,lean=(.04,.0),shade=(-.5,0,.4)); lid_(m,t,'wood',1.9); lid_(m,(A(t)-A(t).mean(0))*[.55,1,.55]+A(t).mean(0),'wood',1.2,.003); lid_(m,(A(t)-A(t).mean(0))*[.25,1,.25]+A(t).mean(0),'wood',2.3,.006); board(m,(.15,.30,.03),(.26,.37,.06),.045,.040,(0,0,1),.8,'bark',r)
def spoon(m,p,a,L=.17,b=1.3): p=A(p,float); d=A((np.cos(a),0,np.sin(a))); s=A((-d[2],0,d[0])); raw(m,[p-s*.007,p+s*.007,p+d*L*.66+s*.007,p+d*L*.66-s*.007,p+d*L*.66+s*.016,p+d*L*.84+s*.026,p+d*L,p+d*L*.84-s*.026,p+d*L*.66-s*.016],[[0,1,2],[0,2,3],[4,5,6],[4,6,7],[4,7,8]],'wood',b,(0,1,0))
def table(m,v=0):                        # 0: laid for two, and nobody came. 1: it has broken its back once; a splint holds it. 2: what was washed for the dead, folded
    r=RNG(1980+v); m.fit=leans(1984+v,.08,0,1.5,(1.,-.8,.7)[v],.030); W=(.93,.95,.95)[v]; H=(.72,.73,.74)[v]; E=((-.33,-.11,.10,.33),(-.34,-.05,.34),(-.45,-.22,.02,.24,.45))[v]; sag=(0,-.055,0)[v]
    for k,(p,q) in enumerate(zip(E,E[1:])):
        z=(p+q)/2; w=q-p-.022; b=(.4,1.6,.9,2.1)[(k+v)%4]; a,e=-W+r.uniform(-.03,.07),W+r.uniform(-.07,.03)
        if sag: board(m,(a,H,z),(.03,H+sag,z),w,.045,(0,1,0),b,'wood',r,.05); board(m,(e,H,z),(.0,H+sag-.004,z),w,.045,(0,1,0),b+.3,'wood',r,.04)
        else: board(m,(a,H+r.normal(0,.006),z),(e,H+r.normal(0,.006),z+r.normal(0,.008)),w,.045,(0,1,0),b,'wood',r)
    D=E[-1]-.05
    for x in(-W*.78,W*.78):
        if v==1: [board(m,(x,H-.03,s*D*.9),(x+r.normal(0,.03),0,-s*D*1.02),.075,.05,(1,0,0),.5+.4*(s>0),'wood',r) for s in(1,-1)]
        else: [board(m,(x,H-.03,s*D*.86),(x*1.05,0,s*D),.085,.075,(0,0,s),.9 if s>0 else .2,'wood',r) for s in(1,-1)]; board(m,(x,H-.055,-D),(x,H-.055,D),.07,.05,(1,0,0),.3,'wood',r)
    board(m,(-W*.74,.22,.0),(W*.74,.25,.02),.075,.035,(0,0,1),.7,'wood',r); y=H+.026
    if v==0: bowl(m,(-.42,y,.04),.100,r); spoon(m,(-.27,y+.003,.12),-1.2); bowl(m,(.34,y+.02,-.06),.100,r,True); spoon(m,(.18,y+.003,.05),-1.7); m.add(tube([(.70,y,.10),(.69,y+.10,.10)],[.040,.028],6),'wax',bias=.2); m.add(ell((.69,y+.004,.11),(.085,.007,.065),nu=7,nv=3),'wax',bias=-.2); string(m,[(-.10,y+.003,.20),(.02,y+.003,.05),(-.03,y+.003,-.12)],.005,'ink',.9)
    if v==1: board(m,(-.24,H+sag+.035,.02),(.25,H+sag+.045,-.02),.10,.030,(0,1,0),2.1,'wood',r); [board(m,(x,H+sag+.060,-.36),(x+.02,H+sag+.060,.37),.022,.014,(0,1,0),1.2,'sack',r) for x in(-.16,.17)]; bowl(m,(-.62,y-.02,.13),.098,r); [raw(m,[(.55+.05*i,y+.004,.1),(.60+.05*i,y+.004,.15),(.57+.05*i,y+.004,.19)],[[0,1,2]],'must',-.6+.4*i,(0,1,0)) for i in range(3)]
    if v==2:
        for x,z,w,d,n,c,b in((-.56,-.04,.27,.25,5,'chalk',-1.4),(-.02,-.10,.24,.22,7,'sack',-.7),(.52,.02,.28,.26,3,'chalk',-1.9)):
            h=y
            for k in range(n): t=r.uniform(.030,.044); o=r.normal(0,.012,2); brick(m,(x+o[0],h+t/2,z+o[1]),(w*r.uniform(.93,1.04),t/2,d*r.uniform(.94,1.03)),(0,r.uniform(-5,5),0),c,b+r.choice((-.6,0,.5))); h+=t+.002
        P=A([[(.30+.42*u+.02*np.sin(5*u+j),(y+.012,y+.012,y-.20,y-.42+.05*np.sin(7*u))[j],(-.05,.45,.485,.50)[j]+(.02*np.sin(11*u) if j>1 else 0)) for u in np.linspace(0,1,6)] for j in range(4)]); V,F,C=cells(P); raw(m,V,F,'chalk',[-2.1+(.3,-.5,-.9)[j]+(.35 if i%2 else 0) for j,i in C],(0,.6,1))
def bed(m,v=0):                          # where the novices slept: 0 made, 1 left in a hurry, 2 somebody has taken the blanket and the boards out of the middle
    r=RNG(1990+v); m.fit=leans(1994+v,.05,0,1.2,0,.022); L,D=.97,.42
    for x,h in((-L,1.02),(L,.66)):
        [board(m,(x,0,z),(x+r.normal(0,.02),h+r.uniform(-.06,.08),z+r.normal(0,.015)),.085,.080,(0,0,1),.9 if z>0 else .3,'wood',r) for z in(-D,D)]; Y=(.34,.56,.78,.95) if x<0 else (.30,.52,.60)
        for a,b in zip(Y,Y[1:]): r.random()<(.94 if v<2 else .7) and board(m,(x+.01,(a+b)/2+r.normal(0,.012),-D),(x+.01,(a+b)/2+r.normal(0,.012),D),b-a-.02,.030,(np.sign(x)*-1,0,0),r.choice(TONES)+.2,'wood',r)
    for z in(D,-D): board(m,(-L,.31,z),(L,.29,z),.16,.040,(0,0,np.sign(z)),1.1 if z>0 else .2,'wood',r)
    if v==2: [board(m,(x,.30,-D),(x+r.normal(0,.03),.29-(.18 if k==3 else 0),D),.12,.022,(0,1,0),r.choice(TONES)+.3,'wood',r,.08 if k==3 else 0) for k,x in enumerate((-.78,-.55,-.33,-.05,.50,.74))]; quad(m,[(-L,.05,-D),(L,.05,-D),(L,.05,D),(-L,.05,D)],'ink',.6,(0,1,0))
    g=noise(1997+v,2.3); ed=(L-.05,L-.05,-.18)[v]; U=np.linspace(-L+.05,ed,9 if v<2 else 5); Z=(-D+.02,-D*.5,0,D*.5,D-.01,D+.035); P=A([[(x,(.36,.43,.45,.43,.37,.28)[j]+.022*g([x*2,j,0]),z) for x in U] for j,z in enumerate(Z)]); V,F,C=cells(P); raw(m,V,F,'sack',[-1.3+(.0,.4,.5,.3,-.5)[j]+.35*g([i,j*1.3,4]) for j,i in C],(0,1,.2)); straws(m,[(x,.33,D+.03) for x in np.linspace(-L+.1,ed,11)]+[(ed,.38,z) for z in(-.2,0,.2)],r,.10,tone=-2.4,w=.011)
    put_in(m,lambda m:lathe(m,[(0,.10),(.03,.175),(.09,.17),(.13,.08),(.135,.01)],8,'chalk',-1.5,r,wob=.07,flat=1.35),(-.70,.43,-.02),(0,0,-6))
    if v<2:
        C_=(('heather','plumcloth','heather','leather','heather'),('moss','grass','bark','moss','grass'))[v]; a=(-.38,.18)[v]; U=np.linspace(a,L-.02,8 if v==0 else 7); Z=(-D-.02,-D*.5,.02,D*.55,D+.03,D+.07,D+.08); Y=(.40,.475,.50,.475,.40,.25,.12); P=A([[(x+.03*g([j,x*3,2]),Y[j]+.028*g([x*3,j,1])+(.06*np.exp(-((x-a)/.10)**2) if v else 0)-(.06*g([x*4,2,5]) if j==6 else 0),z+.02*np.sin(x*13)*(j>3)) for x in U] for j,z in enumerate(Z)]); V,F,C=cells(P,[[not(j==5 and (i*7+v)%5==0) for i in range(len(U)-1)] for j in range(6)]); raw(m,V,F,[C_[(i//2+(j//2)*2)%5] for j,i in C],[(-.1,.3,.5,.2,-.5,-.9)[j]-.2+.35*g([i*1.3,j,7])+(.2 if (i//2+j//2)%2 else 0) for j,i in C],(0,1,.3))
    if v==0: bowl(m,(.80,.50,.05),.085,r,True)
    if v==1: P=A([[(.05+.20*u,.47+.05*np.sin(3*u+j)+(.04 if j==1 else 0),-.38+.38*j*.55) for u in np.linspace(0,1,5)] for j in range(4)]); V,F,C=cells(P); raw(m,V,F,'moss',[.9+.5*((i+j)%2) for j,i in C],(0,1,.3))
# ---------------------------------------------------------------------------------------------------------------- what keeps somebody out
def fence(m,v=0):                        # 0: split pales on two rails, no two alike. 1: the same, and it has given way in the middle. 2: wattle, woven by somebody who had time
    r=RNG(2000+v); L=.74; old=m.fit; m.fit=leans(2004+v,.05,0,0,0,.012)
    if v<2:
        for x in(-L+.02,L-.03): board(m,(x,0,-.02),(x+r.normal(0,.03),.88+r.uniform(-.05,.09),-.02),.085,.075,(0,0,1),.9,'wood',r)
        for y in(.27,.63): s=(0,-.10)[v]; board(m,(-L,y+r.normal(0,.02),-.045),(.06,y+s,-.045),.065,.035,(0,0,1),.4,'wood',r,.05 if v else 0); board(m,(L,y+r.normal(0,.03),-.045),(.02,y+s*.6,-.045),.060,.035,(0,0,1),.1,'wood',r,.07 if v else 0)
        for k,x in enumerate(np.linspace(-L+.15,L-.16,7)):
            if (k==4 and v): continue
            h=r.uniform(.66,.92)*(1-(.16*v*np.exp(-(x/.35)**2))); t=r.normal(0,.045)+(.16*np.sign(-x)*np.exp(-(x/.35)**2) if v else 0); w=r.uniform(.075,.12)/2; c=r.normal(0,.3); P=[(-w,0),(w*.9,0),(w,h*.96),(w*c,h+.05),(-w*.9,h*.9)]; z=.008+r.uniform(0,.012); rot_=rz(-t*57); V=[rot_@A((a,b,0))+A((x,0,z+k_)) for k_ in(.016,-.014) for a,b in P]; n=5; F=[[0,1,2],[0,2,3],[0,3,4],[5,7,6],[5,8,7],[5,9,8]]; B=[0,0,0,-.5,-.5,-.5]
            for i in range(n): q=(i+1)%n; F+=[[i,n+i,n+q],[i,n+q,q]]; B+=[.9 if i in(2,3) else .3]*2
            solid(m,V,F,'wood' if r.random()<.75 else 'bark',A(B)+r.choice((.5,.9,1.3,1.7)))
        if v: string(m,[(-.10,.66,.05),(-.02,.50,.06),(.05,.60,.055),(.10,.42,.05)],.012,'sack',.9); board(m,(.12,.035,.10),(.62,.03,.02),.085,.022,(0,1,0),1.2,'wood',r,.06)
    else:
        X=np.linspace(-L,L,7); [board(m,(x,0,0),(x+r.normal(0,.02),.80+r.uniform(-.05,.15),0),.045,.042,(0,0,1),1.1,'bark',r) for x in X]; y=.05; k=0
        while y<.76:
            h=r.uniform(.055,.080); e=6-(int(r.integers(1,4)) if y>.62 else 0); p=0 if y<.62 else int(r.integers(0,2))
            for i in range(p,e):
                z=.034*(1 if (i+k)%2 else -1); a,b=X[i]-.02,X[i+1]+.02; t=r.normal(0,.008); Y=[y+.02*np.sin(a*3+k),y+.02*np.sin(b*3+k)]; b_=r.choice((-.3,.1,.5,.9)); c=('wicker','bark','wood')[int(r.integers(3))]; b_-=(1.,0,0)[('wicker','bark','wood').index(c)]
                V=[(a,Y[0],0),((a+b)/2,(Y[0]+Y[1])/2,z),(b,Y[1],0),(b,Y[1]+h,0),((a+b)/2,(Y[0]+Y[1])/2+h+t,z),(a,Y[0]+h,0)]; f=[[0,1,4],[0,4,5],[1,2,3],[1,3,4]]; raw(m,V,f,c,[b_,b_,b_-.25,b_-.25],(0,0,1))
            y+=h*.92; k+=1
        [string(m,[(x,.74,0),(x+.10*s,.82,.02),(x+.16*s,.79,.05)],.011,'bark',1.2) for x,s in((-.5,1),(.2,-1),(.62,1))]
    m.fit=old
def shrub(m,v=0):                        # 0: brambles that arch over themselves. 1: dry already, its seed heads rattle. 2: low, thick, with a few late berries nobody has dared to eat
    r=RNG(2010+v); n=(11,13,9)[v]; lf=[]
    for k in range(n):
        a=2*PI*k/n+r.normal(0,.22); q=r.uniform(.24,.38)*(.86,.95,.9)[v]; h=r.uniform((.42,.48,.36)[v],(.72,.77,.84)[v]); d=A((np.cos(a),0,np.sin(a)))
        P=[d*.02,d*q*.35+(0,h*.72,0),d*q*.78+(0,h,0),d*q*1.08+(0,h*.62,0)] if v!=1 else [d*.03,d*q*.4+(0,h*.55,0),d*q*.8+(0,h,0)]; m.add(tube(P,[.018,.014,.011,.004][:len(P)],3),('bark','wicker','bark')[v],bias=r.uniform(.4,1.5)-(1.6 if v==1 else 0))
        for u in np.linspace(.35,1,(5,3,6)[v]): i=min(len(P)-2,int(u*(len(P)-1))); w=u*(len(P)-1)-i; p=A(P[i])*(1-w)+A(P[i+1])*w; lf.append((p,d))
    for k,(p,d) in enumerate(lf):
        e=unit(d*r.uniform(-.2,1)+A(r.normal(0,.7,3))*[1,.35,1])
        if v==1: leaf(m,p,e*.09,.018,('wicker','must','bark')[k%3],r.uniform(-1.6,-.2)) if k%3<2 else m.add(tube([p,p+(0,.03,0),p+(0,.06,0)],[.008,.030,.010],5),'wicker',bias=-.9)
        else: leaf(m,p,e*r.uniform(.10,.17),r.uniform(.035,.055),('moss','grass','mould','moss')[k%4],r.uniform(-.6,1.2))
    if v==2:
        for a in range(16): b=2*PI*a/16; leaf(m,(.22*np.cos(b),.12+.1*(a%3),.22*np.sin(b)),(.15*np.cos(b),.05,.15*np.sin(b)),.07,('moss','grass')[a%2],r.uniform(-.9,.5))
        [m.add(ell(A(p)+(0,-.015,.01),(.020,.020,.020),nu=5,nv=4),'plumcloth',bias=1.2) for p,_ in lf[3::7]]
def lights(m,v=0):                       # 0: an iron stand that somebody has bent back. 1: a post, and the wax of a year on it
    r=RNG(2020+v); S=[]
    if v==0:
        m.add(tube([(0,.05,0),(.03,.30,0),(-.01,.55,.01),(.02,.76,0)],[.026,.021,.020,.024],5),'iron',bias=1.6); [board(m,(0,.06,0),(.17*np.cos(a),.012,.17*np.sin(a)),.045,.024,(0,1,0),1.5,'iron',r) for a in(.6,2.6,4.6)]
        string(m,[(-.13,.80,.03),(-.07,.70,.02),(.02,.72,0),(.10,.69,.01),(.15,.77,.02)],.014,'iron',1.9)
        for x,y,z,h in((-.13,.80,.03,.15),(.02,.76,-.01,.24),(.15,.77,.02,.10)): t=lathe(m,[(y-.02,.030),(y,.052)],6,'iron',1.8,r,(x,0,z),0); lid_(m,t,'wax',-.4); S.append((x,y,z,h))
    else:
        t=lathe(m,[(0,.15),(.05,.115),(.35,.095),(.68,.105),(.72,.100)],7,'bark',.8,r,wob=.08,lean=(.05,0)); lid_(m,t,'wood',1.6)
        for a,L in((1.3,.38),(1.9,.24),(.6,.30),(2.7,.16),(5.,.2)): x,z=.105*np.cos(a)+.03,.105*np.sin(a); board(m,(x*.9,.745,z*.9),(x*1.12,.73-L,z*1.12),.055,.022,(np.cos(a),0,np.sin(a)),.0,'wax',r,.05)
        m.add(ell((.035,.735,0),(.115,.022,.105),nu=7,nv=4),'wax',bias=-.1); S=[(-.03,.74,.03,.16),(.085,.74,.035,.10),(.05,.74,-.045,.25)]
    for x,y,z,h in S: m.add(tube([(x,y,z),(x+.004,y+h*.5,z),(x,y+h,z)],[.036,.027,.029],6),'wax',bias=.6); m.add(tube([(x,y+h+.005,z),(x+.004,y+h+.055,z),(x,y+h+.13,z)],[.012,.027,.002],5),'fire',bias=2.4)
# ---------------------------------------------------------------------------------------------------------------- heaps
def stack(m,v=0):                        # 0: crates, a keg and a rope that no longer holds. 1: crates, a basket and sacks, and a plank pushed under so that it stays
    r=RNG(2030+v)
    if v==0: put_in(m,lambda m:crate(m,0,2031),(-.31,0,.03),(0,5,0)); put_in(m,lambda m:crate(m,2,2032),(.33,0,-.03),(0,-7,0)); put_in(m,lambda m:crate(m,1,2033),(-.06,.565,-.02),(0,12,2),.94); put_in(m,lambda m:barrel(m,0,.13,.30),(.47,.57,-.02),(0,0,-3)); string(m,[(-.50,.36,.33),(-.30,.58,.34),(.05,.66,.33),(.30,.52,.33),(.55,.30,.34)],.017,'sack',.9); put_in(m,lambda m:bowl(m,(0,0,0),.10,r,True),(-.10,1.10,.0)); put_in(m,lambda m:sack(m,1),(.02,1.10,-.03),(0,30,0),.62)
    else:
        put_in(m,lambda m:crate(m,2,2036),(-.33,0,.0),(0,-5,0)); put_in(m,lambda m:crate(m,0,2037),(.32,0,.03),(0,8,0)); put_in(m,lambda m:crate(m,2,2038),(.12,.575,-.02),(0,-14,-3),.90); put_in(m,lambda m:sack(m,0),(-.36,.55,.02),(0,20,0),.88)
        c=A((.13,1.06,-.02)); t=lathe(m,[(1.06,.13),(1.14,.175),(1.28,.20),(1.30,.19)],9,'wicker',-1.1,r,(.13,0,-.02),wob=.04,lean=(.03,0)); lid_(m,t,'ink',1.,-.05); board(m,(-.64,.03,.33),(.10,.05,.34),.10,.030,(0,1,0),1.4,'wood',r)
def casks(m):                            # six of them on a bed of beams, and the uppermost would like to come down
    from undercroft import cask
    r=RNG(2040); [board(m,(-1.03,.06,z),(1.03,.07+r.normal(0,.01),z),.11,.11,(0,1,0),.9,'wood',r) for z in(-.27,.27)]; [board(m,(x,.05,.36),(x-.10*np.sign(x),.27,.33),.10,.09,(0,0,1),1.3,'wood',r) for x in(-.96,.96)]
    for k,(x,y,z,t) in enumerate(((-.66,.41,.0,0),(.0,.39,.03,.1),(.66,.40,-.02,.2),(-.33,.92,-.02,0),(.34,.91,.03,.3),(.05,1.38,.02,0))): cask(m,(x,y,z),.31*r.uniform(.95,1.02),.72*r.uniform(.94,1.03),r,(k%3-1)*.25,8,k==1,k==3,True)
    bowl(m,(.33,.0,.40),.09,r); string(m,[(-.98,.50,.30),(-.45,1.16,.34),(-.05,1.66,.34),(.10,1.68,.34),(.50,1.18,.34),(.98,.48,.30)],.018,'sack',.9)
def hay(m,v=0,R=.72,H=.86):              # 0, 1: a heap that was forked up in the rain. 2: a cock round a pole, a cloth over it and stones in its corners
    r=RNG(2050+v); g=noise(2055+v,2.2); n=12; P=([(0,.96),(.18,1.),(.42,.86),(.66,.56),(.88,.26),(1.,.07)],[(0,1.),(.16,1.02),(.36,.80),(.58,.62),(.80,.36),(.96,.10)],[(0,.92),(.14,1.),(.34,.97),(.55,.80),(.75,.52),(.93,.16)],[(0,1.),(.12,1.04),(.30,.90),(.52,.78),(.74,.44),(.96,.13)])[v]; P=[(y*H,w*R) for y,w in P]; T=np.linspace(0,2*PI,n,endpoint=False); V=A([(w*(1+.10*g([np.cos(a)*2,y*3,np.sin(a)*2]))*np.cos(a)+.06*y*(1,-1,.5,-1.6)[v],y*(1+.05*g([a,y,9])),w*.94*(1+.10*g([np.cos(a)*2,y*3,np.sin(a)*2]))*np.sin(a)) for y,w in P for a in T]); F=[];B=[]; tone=(-.3,-.5,-.7,-.9)[v]
    for j in range(len(P)-1):
        for i in range(n): a,b,c,d=j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i; F+=[[a,b,c],[a,c,d]]; x=tone+.45*g([i*2.1,j*1.7,3]); B+=[x,x+r.choice((-.3,.3))]
    solid(m,V,F,'mould',B,(0,H*.3,0)); f=lambda y,a:A(((np.interp(y,[q[0]/H for q in P],[q[1]/R for q in P])*R*(1+.10*g([np.cos(a)*2,y*3,np.sin(a)*2])))*np.cos(a)+.06*y*(1,-1,.5,-1.6)[v],y*H*(1+.05*g([a,y,9])),np.interp(y,[q[0]/H for q in P],[q[1]/R for q in P])*R*.94*(1+.10*g([np.cos(a)*2,y*3,np.sin(a)*2]))*np.sin(a)))
    for j,y in enumerate(np.linspace(.12,.97,8)):      # it hangs in locks, as the fork has let go of it: each ends in a tip, and lies over the one below
        k=max(6,int((30 if v<2 else 36)*np.interp(y,[0,1],[1,.28])))
        for i in range(k):
            a=2*PI*(i+.5*(j%2))/k+r.normal(0,.10); h=r.uniform(.17,.34); w=PI/k*r.uniform(.7,1.15); top,mid,tip=min(1,y+.10),y,max(.0,y-h); o=A((np.cos(a),.25,np.sin(a))); z=r.normal(0,.13); c=tone+r.choice((-.8,-.4,.1,.6,1.1)); q=[f(top,a-w*.5)+o*.012,f(top,a+w*.5)+o*.012,f(mid,a+w*.8+z*.5)+o*.045,f(mid,a-w*.8+z*.5)+o*.045,f(tip,a+z)+o*r.uniform(.03,.12)]
            raw(m,q,[[0,1,2],[0,2,3],[3,2,4]],'wicker' if (i*3+j)%5==2 else 'mould',[c-.9*((i*3+j)%5==2),c+.2-.9*((i*3+j)%5==2),c-.2-.9*((i*3+j)%5==2)],o)
    straws(m,[f(y,a) for y,a in zip(r.uniform(.0,.9,40),r.uniform(0,6.28,40))],r,.17,'wicker',-.4,.014)
    if v==1: board(m,(.10,.55,.10),(.38,.90*H/.86,.28),.030,.028,(0,0,1),1.6,'wood',r)
    if v==3: board(m,(-.05,H*.8,0),(-.13,H*1.11,.02),.05,.05,(0,0,1),1.,'wood',r); board(m,(.50,.0,.84),(.30,H*.80,.40),.035,.030,(0,0,1),1.7,'wood',r); [board(m,(.30+.02*k,H*.79,.40),(.27+.07*k,H*.96,.33),.018,.018,(0,0,1),1.7,'wood',r) for k in(-1,1)]; [string(m,[(.99*R*np.cos(a)*.62-.07,H*.66,.97*R*np.sin(a)*.62),(.99*R*np.cos(a+.35)*.70-.07,H*.60,.97*R*np.sin(a+.35)*.70)],.016,'sack',.3) for a in np.arange(0,6.2,.35)]
    if v==2:
        board(m,(.03,H*.8,0),(.09,H*1.09,-.02),.05,.05,(0,0,1),1.2,'wood',r); U=np.linspace(0,2*PI,11); M=A([[(.05+(R*.98*x*(1+.10*np.sin(3*a+1)))*np.cos(a),H*(1.0,.90,.76)[j]+.03*g([a*3,j,1]),(R*.95*x*(1+.10*np.sin(3*a+1)))*np.sin(a)) for a in U] for j,x in enumerate((.06,.40,.70))]); X,Y,C=cells(M); solid(m,X,Y,['sack' if (i//3)%2 else 'mould' for j,i in C],[(-2.6 if (i//3)%2 else -.1)+.5*((i+j)%2)+.4*(j==0) for j,i in C],(0,H*.2,0))
        [m.add(ell((.05+R*.92*np.cos(a),H*.58,R*.90*np.sin(a)),(.06,.075,.05),nu=6,nv=4),'stone',bias=.5) for a in(.5,1.9,3.3,4.8)]; [string(m,[(.05+R*.70*np.cos(a),H*.78,R*.68*np.sin(a)),(.05+R*.94*np.cos(a),H*.60,R*.92*np.sin(a))],.010,'sack',.5) for a in(.5,1.9,3.3,4.8)]
# ---------------------------------------------------------------------------------------------------------------- what rolls, or did
def wheel(m,c,R,r,n=9,spokes=7,gone=(),tilt=0.,ramp='wood'):       # in a plane across z: felloes of their own length, spokes, a nave
    c=A(c,float); M=rx(tilt); T=np.cumsum([0]+list(r.uniform(.85,1.15,n))); T=T/T[-1]*2*PI+r.uniform(0,1); at=lambda a,q,z=0:c+M@A((q*np.cos(a),q*np.sin(a),z))
    for i in range(n):
        if i in gone: continue
        a,b=T[i]+.02,T[i+1]-.02; w=.030; V=[at(t,q,z) for z in(w,-w) for t,q in((a,R-.085),(b,R-.085),(b,R),(a,R))]; solid(m,V,[[0,1,2],[0,2,3],[4,6,5],[4,7,6],[3,2,6],[3,6,7],[0,5,1],[0,4,5]],ramp,A((0,0,-.3,-.3,.6,.6,-.4,-.4))+r.choice((.4,.8,1.2)))
    for k in range(spokes): a=2*PI*k/spokes+.3; (k not in gone) and board(m,at(a,.05),at(a+r.normal(0,.03),R-.07),.040,.030,M@A((0,0,1)),1.2,ramp,r)
    V=[at(t,q,z) for z,q in((.075,.045),(.045,.085),(-.055,.085)) for t in np.linspace(0,2*PI,7)[:-1]]; solid(m,V,[f for j in(0,1) for i in range(6) for f in([6*j+i,6*j+(i+1)%6,6*j+6+(i+1)%6],[6*j+i,6*j+6+(i+1)%6,6*j+6+i])]+[[0,i,i+1] for i in range(1,5)],ramp,[1.6]*12+[.7]*12+[2.1]*4)
def handcart(m,v=0):                     # 0: three sacks under a rope, pushed as far as somebody could. 1: empty; a wheel has given way, and somebody has sat down on the shafts to think about it
    r=RNG(2060+v); old=m.fit; sl=(0,-6.)[v]; M=rot((2,0,sl)); f=leans(2064+v,.02,0,0,0,.018); base=lambda x,_=None:f(x); tip=lambda x:base((A(x,float)-(0,.43,0))@M.T+(0,.43-(.0,.045)[v],0)); m.fit=lambda x,_=None:tip(x)
    for k,z in enumerate((-.28,-.10,.09,.28)): board(m,(-.78+r.normal(0,.02),.43,z),(.76+r.normal(0,.03),.43,z),.175,.035,(0,1,0),(.6,1.1,.8,1.3)[k],'wood',r)
    for z in(-.36,.36):
        for j,y in enumerate((.52,.64)): (v and z>0 and j) or board(m,(-.78,y+r.normal(0,.012),z),(.74+r.normal(0,.03),y+r.normal(0,.02),z),.095,.026,(0,0,np.sign(z)),(1.2,1.6)[j] if z>0 else .3+.4*j,'wood',r)
        [board(m,(x,.38,z*1.04),(x+r.normal(0,.02),.74,z*1.06),.055,.045,(0,0,np.sign(z)),1.4 if z>0 else .5,'wood',r) for x in(-.66,.02,.64)]
    board(m,(-.79,.56,-.36),(-.79,.57,.36),.17,.028,(-1,0,0),.9,'wood',r); m.fit=lambda x,_=None:base(x)
    for z in(.455,-.455):
        if v and z>0: wheel(m,(.06,.30,z),.36,r,9,7,(2,3),14)
        else: wheel(m,(.05,.37,z),.37,r,9,7,(5,) if z<0 else ())
    board(m,(.05,.37-.03*v,-.46),(.05,.37-.05*v,.46),.07,.06,(1,0,0),.3,'wood',r)
    for z in(.27,-.27): board(m,(.66,.43,z),(1.16,(.36,.06)[v]+r.normal(0,.02),z*.86),.065,.050,(0,1,0),1.1 if z>0 else .6,'wood',r)
    if v==0: board(m,(.95,.40,-.25),(.95,.40,.25),.05,.045,(0,1,0),1.5,'wood',r); board(m,(1.0,.38,.20),(1.02,0,.22),.05,.045,(0,0,1),.8,'wood',r)
    if v==0:
        for x,z,t,a in((-.48,.04,0,0),(.02,-.04,0,50),(.46,.06,1,100)): put_in(m,lambda m:folds(m,[(0,.20),(.05,.245),(.16,.240),(.28,.16),(.36,.06,.3),(.43,.09,.8)],8,(-.9,-1.2,-.7)[int(x*2+1)],r,lean=(.5*(x+.1),0)),(x,.45,z),(0,a,0))
        string(m,[(-.74,.68,.38),(-.35,.80,.16),(.05,.84,-.04),(.45,.76,-.20),(.72,.66,-.37)],.016,'sack',1.1); string(m,[(-.70,.68,-.37),(-.25,.82,-.10),(.20,.80,.14),(.70,.68,.38)],.016,'sack',1.1)
    else: put_in(m,lambda m:folds(m,[(0,.26),(.03,.28),(.07,.20,.3),(.08,.08,.5)],9,-1.3,r),(-.40,.43,.02)); bowl(m,(.22,.415,.10),.095,r); spoon(m,(.30,.425,-.05),.5); board(m,(.12,.05,.56),(.60,.04,.47),.07,.03,(0,1,0),1.2,'wood',r,.06)
    m.fit=old
def wain(m,v=0):                         # 0: what went out for the harvest and was loaded with cloaks. 1: nothing in it but seven bowls that roll about. The shafts lie on the ground: nobody pulls it
    r=RNG(2070+v); f=leans(2074+v,.03,0,0,0,.022); M=rz((-4.5,-6.)[v]); m.fit=lambda x,_=None:f((A(x,float)-(0,.52,0))@M.T+(0,.52,0))
    for k,z in enumerate((-.38,-.14,.12,.37)): board(m,(-.93+r.normal(0,.03),.55,z),(.90+r.normal(0,.04),.55,z),.235,.040,(0,1,0),(.5,1.,.7,1.2)[k],'wood',r)
    for z in(-.50,.50):
        s=np.sign(z); o=(0,0,s*.09); [board(m,A((-.95,y,z))+A(o)*(y-.55)*1.6,A((.93+r.normal(0,.03),y+r.normal(0,.02),z))+A(o)*(y-.55)*1.6,w,.035,(0,0,s),b if s>0 else b-.9,'wood',r,g) for y,w,b,g in((.62,.11,1.1,0),(.98,.065,1.7,.06 if v else 0))]
        for k,x in enumerate((-.84,-.52,-.18,.16,.50,.82)):
            if v and s>0 and k in(3,): continue
            board(m,(x,.58,z*1.02),(x+r.normal(0,.03),1.0+r.uniform(-.03,.03),z*1.02+s*.065),.045 if k in(1,2,3,4) else .065,.035,(0,0,s),1.5 if s>0 else .5,'wood',r)
    [board(m,(x,.70,-.50),(x-.03*(x<0),.72,.50),.26,.030,(np.sign(x),0,0),.8 if x<0 else .4,'wood',r) for x in((-.95,.93) if not v else (-.95,))]
    m.fit=lambda x,_=None:f(x); [wheel(m,(.12,.43,z),.43,r,10,8,(6,) if (z<0)==bool(v) else (),0) for z in(.60,-.60)]; board(m,(.12,.44,-.62),(.12,.44,.62),.08,.07,(1,0,0),.3,'wood',r)
    for z in(.34,-.34): board(m,(.80,.45,z),(1.72,.045,z*.80),.075,.060,(0,1,0),1.2 if z>0 else .7,'wood',r,0,.03)
    board(m,(-.80,.50,.30),(-.86,.02,.34),.07,.06,(0,0,1),.9,'wood',r)
    m.fit=lambda x,_=None:f((A(x,float)-(0,.52,0))@M.T+(0,.52,0))
    if v==0:
        for x,z,a,c,b,s in((-.50,.05,10,'plumcloth',-1.4,1.3),(.08,-.10,60,'heather',-.5,1.15),(.50,.10,120,'leather',.2,1.1)): put_in(m,lambda m:folds(m,[(0,.30),(.07,.33,.1),(.19,.25,.4),(.28,.14,.6),(.31,.02,.8)],10,b,r,flat=.95,wob=.11,ramp=c,deep=.14),(x,.565,z),(0,a,0),s)
        P=A([[(-.10+.34*u,(.84,.80,.60,.44)[j]+.03*np.sin(6*u+j),(.18,.50,.60,.61)[j]) for u in np.linspace(0,1,5)] for j in range(4)]); V,F,C=cells(P); raw(m,V,F,'plumcloth',[(-.6,-1.,-1.5)[j]+.3*(i%2) for j,i in C],(0,.5,1))
    else:
        for x,z,o in((-.70,.20,0),(-.52,-.22,1),(-.30,.10,0),(.05,-.28,1),(.55,.28,0),(.62,-.05,0),(.70,-.30,1)): bowl(m,(x,.575,z),.10*r.uniform(.9,1.05),r,o)
        straws(m,[(r.uniform(-.8,.8),.58,r.uniform(-.4,.4)) for _ in range(18)],r,.15,tone=-2.6,w=.012)
def rack(m):                             # where the brothers dried their fish: two forked posts, three poles, a row of hooks and one that nobody has taken
    r=RNG(2080); m.fit=leans(2081,.05,0,0,0,.03)
    for x in(-1.28,1.30): board(m,(x,0,-.04),(x+r.normal(0,.04),1.42,-.04),.10,.09,(0,0,1),.9,'wood',r); [board(m,(x,1.36,-.04),(x+s*.10,1.56+.03*s,-.04),.06,.06,(0,0,1),1.2,'wood',r) for s in(1,-1)]; board(m,(x,.95,-.02),(x+.02,0,.42),.07,.06,(0,0,1),.6,'wood',r)
    for y,a,b in((1.44,.02,-.05),(.98,-.03,.05),(.52,.0,-.06)): board(m,(-1.38,y+a,.03),(1.38,y+b,.03),.055,.050,(0,0,1),1.3,'wood',r,0,.03)
    for k,x in enumerate(np.linspace(-1.1,1.1,11)):
        y=1.43 if k%3!=2 else .96; string(m,[(x,y,.06),(x+.01,y-.10,.07),(x+.03,y-.13,.075),(x+.045,y-.10,.07)],.008,'iron',2.)
        if k in(3,8): m.add(tube([(x+.02,y-.10,.08),(x+.03,y-.18,.085),(x+.01,y-.34,.08),(x+.02,y-.40,.08)],[.012,.035,.022,.004],5,flat=.5),'steel',bias=-.9); raw(m,[(x+.02,y-.39,.08),(x-.03,y-.46,.08),(x+.07,y-.45,.08)],[[0,1,2]],'steel',-.4,(0,0,1))
    c=A((.55,0,.30)); t=lathe(m,[(0,.16),(.10,.20),(.24,.23),(.26,.22)],9,'wicker',-1.2,r,c,.04); lid_(m,t,'ink',1.,-.04)
# ---------------------------------------------------------------------------------------------------------------- what one lies in
OUT=A([(-.20,-.93),(.20,-.93),(.375,-.42),(.23,.93),(-.23,.93),(-.375,-.42)])      # a coffin from above: the head to the north
def strip(x0,x1,z0=-2,z1=2):             # of a coffin's lid what lies between two lines
    P=[tuple(p) for p in OUT]
    for ax,lim,s in((0,x0,1),(0,x1,-1),(1,z0,1),(1,z1,-1)):
        Q=[]
        for a,b in zip(P,P[1:]+P[:1]):
            i,o=s*(a[ax]-lim)>=0,s*(b[ax]-lim)>=0
            if i: Q.append(a)
            if i!=o: t=(lim-a[ax])/(b[ax]-a[ax]); Q.append(tuple(a[k]+(b[k]-a[k])*t for k in(0,1)))
        P=Q
    return A(P)
def plate(m,P,y,t,bias,ramp='wood'): n=len(P); c=P.mean(0); V=[(x,y+k,z) for k in(t,0) for x,z in P]+[(c[0],y+t,c[1])]; solid(m,V,[[2*n,i,(i+1)%n] for i in range(n)]+[f for i in range(n) for f in([i,n+i,n+(i+1)%n],[i,n+(i+1)%n,(i+1)%n])],ramp,[bias]*n+[bias+.7]*(2*n))
def coffin(m,v=0):                       # 0: of old doors, a spoon and a bowl on it. 1: its lid has been pushed aside from within. 2: a rope round it, to be sure
    r=RNG(2090+v); m.fit=leans(2094+v,.05,0,1.5,(0,1.5,-1.5)[v],.014); S=(.88,.90,.92)[v]; H=(.36,.35,.37)[v]; n=6
    for i in range(n):
        a,b=OUT[i]*S,OUT[(i+1)%n]*S; q=unit(A((b[1]-a[1],0,-(b[0]-a[0])))); q=q if q@A((a[0]+b[0],0,a[1]+b[1]))>0 else -q; Y=(.02,H*r.uniform(.45,.58),H)
        for j in(0,1): board(m,(a[0],(Y[j]+Y[j+1])/2,a[1]),(b[0],(Y[j]+Y[j+1])/2+r.normal(0,.006),b[1]),Y[j+1]-Y[j]-.012,.028,q,(.2,.6)[j]+r.choice((-.2,.1,.4))+.3*(q[2]>.5),'wood',r)
    raw(m,[(x*S*.95,H-.03,z*S*.95) for x,z in OUT]+[(0,H-.03,0)],[[6,i,(i+1)%6] for i in range(6)],'ink',.6,(0,1,0))
    E=((-.40,-.13,.10,.40),(-.40,-.16,.15,.40),(-.40,-.05,.40))[v]; turn=(0,10,0)[v]; o=((.0,0),(.065,.02),(0,0))[v]
    for k,(p,q) in enumerate(zip(E,E[1:])):
        if v==1 and k==0: P=strip(p+.006,q-.006,-.25)
        else: P=strip(p+.006,q-.006)
        R_=ry(turn+r.normal(0,.5)); P=A([(R_@A((x,0,z)))[[0,2]] for x,z in P*1.02])+o; plate(m,P,H+.008+r.uniform(0,.012),.032,(.5,1.9,1.2)[(k+v)%3],'wood')
    y=H+.055; R_=ry(turn); at=lambda x,z,h=0:tuple(R_@A((x,0,z))+A((o[0],y+h,o[1])))
    for z in(-.62,.52): board(m,at(-.27,z),at(.27,z),.10,.022,(0,1,0),2.1,'wood',r)
    [raw(m,[at(x-.012,z-.012,.014),at(x+.012,z-.012,.014),at(x+.012,z+.012,.014),at(x-.012,z+.012,.014)],[[0,1,2],[0,2,3]],'ink',1.6,(0,1,0)) for x in(-.2,.2) for z in(-.62,.52)]
    if v==0: put_in(m,lambda m:lid_(m,lathe(m,[(0,.06),(.03,.10),(.075,.115)],8,'bone',-.3,r),'bark',-1.,-.02),(-.02,y-.01,-.22)); spoon(m,(.12,y-.002,-.16),1.3,.30,2.4)
    if v==1: [string(m,[(-.20,H-.01,-.55),(-.23+.03*k,H+.035,-.50+.035*k),(-.29+.02*k,H+.02,-.47+.045*k),(-.33+.02*k,H-.06,-.46+.045*k)],.012,'bone',.6) for k in range(4)]; string(m,[(-.10,H-.03,-.45),(-.20,H-.01,-.52)],.024,'bone',-.2)
    if v==2:
        for z,w in((-.45,.40),(.30,.31)): string(m,[(-w,.02,z),(-w-.005,H*.6,z+.01),(-w+.02,y-.012,z),(0,y+.016,z+.02),(w-.02,y-.012,z),(w+.005,H*.6,z-.01),(w,.02,z)],.018,'sack',.9)
        string(m,[(.0,y+.02,-.45),(.03,y+.012,-.05),(.0,y+.02,.30)],.018,'sack',.9); m.add(ell((.0,y+.03,-.44),(.040,.030,.040),nu=6,nv=4),'sack',bias=1.1); raw(m,[(-.05,y-.005,.02),(.0,y-.005,-.06),(.06,y-.005,.03),(.02,y-.005,.12)],[[0,1,2],[0,2,3]],'wax',-.2,(0,1,0))
# ---------------------------------------------------------------------------------------------------------------- the lift from the cellar to the gatehouse
def lift(m):                             # two posts that lean towards each other, a beam with a wheel for the rope, a floor of five boards on four ropes, and a stone in a net against it
    r=RNG(2100); m.fit=leans(2101,.012,0,0,0,.045)
    for s in(-1,1):
        board(m,(s*.78,0,0),(s*.70+.02,3.34,.0),.17,.16,(0,0,1),.9,'wood',r,0,.03*s); board(m,(s*.77,1.75,.02),(s*.20,3.28,.02),.11,.09,(0,0,1),1.3,'wood',r); brick(m,(s*.78,.09,.01),(.15,.10,.16),(0,r.uniform(-12,12),0),'stone',.3); board(m,(s*.80,.06,.30),(s*.77,1.0,.05),.10,.08,(0,0,1),.6,'wood',r)
    board(m,(-.86,3.40,0),(.86,3.47,0),.22,.20,(0,0,1),1.3,'wood',r,0,.04); board(m,(-.80,2.52,-.02),(.80,2.44,-.02),.10,.08,(0,0,1),.3,'wood',r)
    wheel(m,(.0,3.12,.15),.22,r,8,5,()); board(m,(0,3.40,.13),(0,3.10,.13),.07,.03,(1,0,0),1.2,'iron',r)
    string(m,[(-.20,3.12,.15),(-.14,2.3,.17),(.0,1.62,.16)],.018,'sack',1.1); string(m,[(.20,3.10,.15),(.34,2.5,.18),(.46,1.72,.22)],.018,'sack',1.1)
    for x,z in((-.52,.42),(.54,.44),(-.52,-.24),(.54,-.24)): string(m,[(.0,1.62,.16),(x*.55+.02,.95,z*.6+.06),(x,.13,z)],.014,'sack',.9 if z>0 else .2)
    for p in((-.075,1.98,.165),(.0,1.62,.16),(.40,2.05,.20)): m.add(ell(p,(.040,.050,.040),nu=6,nv=4),'sack',bias=1.3)      # (four lengths, tied to each other)
    c=A((.47,1.50,.22)); m.add(ell(c,(.115,.155,.11),(0,0,8),nu=7,nv=5),'stone',bias=.4); [string(m,[c+(0,.22,0),c+(.12*np.cos(a),.05,.115*np.sin(a)),c+(.11*np.cos(a+.5),-.08,.105*np.sin(a+.5)),c+(0,-.17,0)],.009,'sack',.8) for a in np.linspace(0,2*PI,6)[:-1]]
    for k,z in enumerate((-.24,-.07,.10,.27,.44)): board(m,(-.60+r.normal(0,.025),.10+r.normal(0,.008),z),(.60+r.normal(0,.03),.10+r.normal(0,.008),z),.155,.040,(0,1,0),(.9,1.5,1.1,1.8,1.3)[k],'wood',r)
    [board(m,(x,.055,-.30),(x+.01,.055,.50),.09,.06,(0,1,0),.6,'wood',r) for x in(-.46,.46)]
    string(m,[(-.70,2.50,.06),(-.70,2.25,.08)],.009,'iron',1.8); m.add(tube([(-.70,2.25,.08),(-.70,2.20,.08),(-.70,2.02,.08),(-.70,1.98,.08)],[.02,.085,.075,.07],6),'iron',bias=1.4); m.add(tube([(-.70,2.18,.08),(-.70,2.04,.08)],[.080,.072],6),'ink',bias=1.); bowl(m,(-.34,.125,.25),.10,r)
# ---------------------------------------------------------------------------------------------------------------- what is left: it lies flat, and the broader something was the broader it lies
def chips_(m,n,r,q=.34,ramp='wood',tone=.9): [raw(m,[(x,.012,z),(x+.05*np.cos(a),.016,z+.05*np.sin(a)),(x+.09*np.cos(a+.5),.014,z+.09*np.sin(a+.5))],[[0,1,2]],ramp,tone+r.uniform(-.6,.8),(0,1,0)) for x,z,a in zip(r.normal(0,q,n),r.normal(0,q*.8,n),r.uniform(0,6.28,n))]
def strewn(m,n,r,q=.24,L=(.24,.46),w=(.07,.12),ramp='wood',rag=.07,lift=.10,c=(0,0)):
    for k in range(n): x,z,a=c[0]+r.normal(0,q),c[1]+r.normal(0,q*.8),r.uniform(0,PI); l=r.uniform(*L)/2; d=A((np.cos(a)*l,0,np.sin(a)*l)); p=A((x,.022+.016*k,z)); board(m,p-d,p+d+(0,r.uniform(-.01,lift) if k>1 else 0,0),r.uniform(*w),.022,(0,1,0),r.choice((.3,.8,1.3,1.8)),ramp,r,rag*r.uniform(.5,1.3))
def w_crate(m,v):                        # 0: in pieces. 1: one corner still holds. 2: its lid lies on what it kept: bowls
    r=RNG(2200+v)
    if v==0: strewn(m,8,r)
    if v==1: [board(m,(-.10,.05+.12*k,-.12),(.30,.05+.11*k,-.16),.095,.022,(0,0,1),(.9,1.5)[k],'wood',r,.10) for k in(0,1)]; [board(m,(-.13,.05+.12*k,-.10),(-.17,.05+.10*k,.22),.09,.022,(-1,0,0),(.5,1.1)[k],'wood',r,.08) for k in(0,1)]; board(m,(-.13,0,-.13),(-.11,.31,-.14),.05,.045,(0,0,1),1.7,'wood',r,.05); strewn(m,5,r,c=(.06,.10))
    if v==2: strewn(m,4,r,.26); board(m,(-.28,.07,-.05),(.28,.09,-.10),.15,.022,(0,1,0),1.9,'wood',r,.06); board(m,(-.25,.075,.10),(.30,.065,.07),.13,.022,(0,1,0),1.3,'wood',r); bowl(m,(.14,.0,.27),.09,r,True); bowl(m,(-.34,.0,.16),.085,r); straws(m,[(r.normal(0,.22),.02,r.normal(0,.2)) for _ in range(12)],r,.13,tone=-2.7,w=.012)
    chips_(m,6,r)
def w_barrel(m,v):                       # its staves have opened like a flower; a hoop that is still round, one that is not
    r=RNG(2210+v)
    for k in range(9-v): a=2*PI*k/(9-v)+r.normal(0,.16); q=r.uniform(.10,.18); L=r.uniform(.36,.50)*(1 if k%4 else .6); d=A((np.cos(a),0,np.sin(a))); s=A((-d[2],0,d[0])); w=.060; c=r.choice((.2,.7,1.2)); P=[d*(q+L*u)+(0,(.020,.075,.030)[j]+.008*(k%3),0) for j,u in enumerate((0,.5,1))]; raw(m,[p+s*e*w*(1,1.15,.9)[j] for j,p in enumerate(P) for e in(-1,1)]+[p+s*e*w*(1,1.15,.9)[j]-(0,.025,0) for j,p in enumerate(P) for e in(-1,1)],[[0,1,3],[0,3,2],[2,3,5],[2,5,4],[4,5,11],[4,11,10]],'wood',[c,c,c+.4,c+.4,c+1.2,c+1.2],(d[0]*.2,1,d[2]*.2))
    for c,q,y in(((.03,.0,.02),.275,.085),((-.16,.0,.15),.24,.05)):
        T=np.linspace(0,2*PI if q>.25 else 4.6,10); V=[(c[0]+q*np.cos(a),y+h+.03*np.cos(a+1),c[2]+q*.95*np.sin(a)) for a in T for h in(0,.038)]; F=[f for i in range(9) for f in([2*i,2*i+2,2*i+3],[2*i,2*i+3,2*i+1])]; solid(m,V,F,'iron',1.8,(c[0],y,c[2]),True)
    lid_(m,[(.22*np.cos(a)-.05,.05+.03*np.cos(a),.20*np.sin(a)-.04) for a in np.linspace(0,2*PI,10)[:5]],'wood',1.7); lid_(m,[(.22*np.cos(a)+.08,.045,.20*np.sin(a)+.10) for a in np.linspace(0,2*PI,10)[5:]],'wood',1.2); v and raw(m,[(0,.006,0)]+[((.44+.07*np.sin(3*a))*np.cos(a),.005,(.36+.06*np.sin(3*a))*np.sin(a)) for a in np.linspace(0,2*PI,11)[:-1]],[[0,i+1,(i+1)%10+1] for i in range(10)],'plumcloth',-1.4,(0,1,0)); chips_(m,4,r)
def shard(m,p,s,a,ramp,b,r): c,d=np.cos(a),np.sin(a); Q=[(-.5,-.35),(.3,-.5),(.55,.1),(0,.5)]; h=[.012,.016,.030*r.random()+.01,.014]; raw(m,[(p[0]+s*(x*c-z*d),h[i],p[2]+s*(x*d+z*c)) for i,(x,z) in enumerate(Q)]+[(p[0],.030+.25*s*r.random(),p[2])],[[4,i,(i+1)%4] for i in range(4)],ramp,[b,b+.5,b-.4,b+.1],(0,1,0))
def w_clay(m,v):                         # its foot still stands. 1: nothing stands, and there was barley in it
    r=RNG(2220+v)
    if v==0: n=8; t=lathe(m,[(0,.13),(.05,.175),(.13,.205)],n,'must',-.9,r,wob=.05,gone=[(1,1),(1,2),(1,6)]); lid_(m,[(.15*np.cos(a),.035,.15*np.sin(a)) for a in np.linspace(0,2*PI,9)[:-1]],'ink',1.2)
    else: raw(m,[(0,.05,0)]+[((.30+.06*np.sin(2*a+1))*np.cos(a),.008,(.22+.05*np.sin(3*a))*np.sin(a)) for a in np.linspace(0,2*PI,10)[:-1]],[[0,i+1,(i+1)%9+1] for i in range(9)],'wheat',[.2,.6,.9,.7,.2,-.2,-.3,-.2,.0],(0,1,0)); lathe(m,[(0,.05),(.05,.075),(.09,.10)],7,'sack',-1.2,r,(-.17,0,.10),.05,gone=[(1,0),(1,3)])
    for k in range(11): a=r.uniform(0,6.28); q=r.uniform(.16,.42); shard(m,(q*np.cos(a),0,q*.85*np.sin(a)),r.uniform(.09,.17),r.uniform(0,6.28),('must','must','bone')[k%3] if not v else ('sack','sack','glassb')[k%3],r.uniform(-1.3,.2)-(1. if k%3==2 and not v else 0),r)
def w_oil(m):
    r=RNG(2230)
    for q,z,b in((1.,0,-.6),(.62,.006,.5)): raw(m,[(0,.006+z,0)]+[((.58+.07*np.sin(3*a+q))*q*np.cos(a),.004+z,(.46+.06*np.sin(4*a))*q*np.sin(a)) for a in np.linspace(0,2*PI,13)[:-1]],[[0,i+1,(i+1)%12+1] for i in range(12)],'char',b,(0,1,0))
    for k in range(9): a=r.uniform(0,6.28); q=r.uniform(.12,.44); shard(m,(q*np.cos(a),0,q*.8*np.sin(a)),r.uniform(.10,.17),r.uniform(0,6.28),'rust',r.uniform(-.6,.9),r)
    T=np.linspace(0,4.4,8); solid(m,[(.10+.20*np.cos(a),.03+h+.02*np.sin(a),.05+.18*np.sin(a)) for a in T for h in(0,.03)],[f for i in range(7) for f in([2*i,2*i+2,2*i+3],[2*i,2*i+3,2*i+1])],'iron',1.6,(.10,.03,.05),True)
def rag_(m,c,w,d,y,ramp,tone,seed,a=0.,n=6,k=5,hump=.05): g=noise(seed,3.1); R_=ry(a); P=A([[A(c)+R_@A((w*(u-.5)*(1+.15*g([v_*3,5,u])),y+hump*max(0,1-4*((u-.5)**2+(v_-.5)**2)*.9)*(1.2+.8*g([u*3,v_*3,1]))+.012*(1+g([u*6,v_*6,2])),d*(v_-.5)*(1+.15*g([u*3,1,v_])))) for u in np.linspace(0,1,n)] for v_ in np.linspace(0,1,k)]); V,F,C=cells(P); raw(m,V,F,ramp,[tone+.55*g([i*1.4,j*1.4,6])+(.3 if (i+j)%2 else 0) for j,i in C],(0,1,0))
def w_sack(m,v):                         # a skin that has emptied. 0: it was barley. 1: it was only other sacks
    r=RNG(2240+v)
    if v==0: raw(m,[(.24,.055,.10)]+[(.24+(.30+.05*np.sin(3*a))*np.cos(a),.006,.10+(.21+.05*np.sin(2*a))*np.sin(a)) for a in np.linspace(0,2*PI,11)[:-1]],[[0,i+1,(i+1)%10+1] for i in range(10)],'wheat',[.1,.5,.9,.8,.5,.1,-.3,-.4,-.3,-.1],(0,1,0)); rag_(m,(-.06,0,-.02),.54,.42,.012,'sack',-1.2,2241,25,6,5,.10)
    else: rag_(m,(-.05,0,.0),.58,.46,.012,'sack',-1.4,2243,-20,6,5,.06); rag_(m,(.14,.03,.10),.36,.30,.012,'chalk',-1.8,2244,35,5,4,.05); rag_(m,(-.18,.03,-.10),.32,.28,.012,'sack',-.4,2245,60,5,4,.05)
    knotted(m,(-.28,.03,.14),.05,r,'wicker',.5,.011,6); chips_(m,5,r,.34,'sack',-.6)
def w_stone(m):                          # fallen over its own foot, in three pieces
    r=RNG(2250)
    for x,z,w,h,d,a,t,b in((-.09,-.06,.15,.075,.085,6,0,-.2),(.13,.12,.16,.045,.12,-24,5,.7),(-.20,.15,.11,.04,.10,40,-6,.4),(.33,-.02,.07,.035,.06,15,9,.9),(-.36,-.04,.05,.03,.05,70,0,.2),(.05,.31,.045,.025,.04,30,0,1.)): g=r.uniform(.8,1.1,6); V=[A((x,0,z))+ry(a)@rz(t)@A((w*g[i]*np.cos(e),y*h*2,d*g[i]*np.sin(e))) for y in(0,1) for i,e in enumerate(np.linspace(0,2*PI,7)[:-1]+.5)]; solid(m,V,[f for i in range(6) for f in([i,(i+1)%6,6+(i+1)%6],[i,6+(i+1)%6,6+i])]+[[6,6+i,7+i] for i in range(1,5)],'stone',[b-.5+.25*(i//2%3) for i in range(12)]+[b+.5]*4)
def w_straw(m):
    r=RNG(2260); g=noise(2261,2.); raw(m,[(0,.09,0)]+[(.30*np.cos(a),.07+.02*g([a,1,0]),.24*np.sin(a)) for a in np.linspace(0,2*PI,11)[:-1]]+[((.66+.14*g([np.cos(a),np.sin(a),3]))*np.cos(a),.006,(.52+.12*g([np.cos(a),np.sin(a),5]))*np.sin(a)) for a in np.linspace(0,2*PI,11)[:-1]],[[0,i+1,(i+1)%10+1] for i in range(10)]+[f for i in range(10) for f in([1+i,11+i,11+(i+1)%10],[1+i,11+(i+1)%10,1+(i+1)%10])],'straw',list(-2.9+r.choice((-.3,0,.3),30)),(0,1,0)); straws(m,[(q*.66*np.cos(a),.03+.06*(1-q),q*.54*np.sin(a)) for a,q in zip(r.uniform(0,6.28,70),r.uniform(.2,1.15,70))],r,.17,tone=-2.3,w=.013)
def w_leaf(m,v=0):
    r=RNG(2270); [m.add(tube([(0,0,0),(.06*np.cos(a),.09,.06*np.sin(a)),(.15*np.cos(a),.15,.15*np.sin(a))],[.022,.015,.008],3),'bark',bias=1.) for a in(.3,1.9,3.1,4.9)]; [leaf(m,(q*np.cos(a),.012,q*.8*np.sin(a)),(.13*np.cos(b),.01,.13*np.sin(b)),.042,('moss','must','bark','grass')[k%4],r.uniform(-.8,.8)) for k,(a,q,b) in enumerate(zip(r.uniform(0,6.28,26),r.uniform(.08,.46,26),r.uniform(0,6.28,26)))]
def w_wax(m):
    r=RNG(2280); m.add(tube([(-.32,.03,.0),(-.08,.05,.05),(.10,.03,.04),(.33,.05,.09)],[.024,.020,.020,.026],5),'iron',bias=1.6); [board(m,(.33,.05,.09),(.33+.13*np.cos(a),.03+.05*(k==1),.09+.13*np.sin(a)),.045,.022,(0,1,0),1.5,'iron',r) for k,a in enumerate((-.9,.6,2.2))]; raw(m,[(-.30,.022,.10)]+[(-.30+(.17+.03*np.sin(3*a))*np.cos(a),.005,.10+.13*np.sin(a)) for a in np.linspace(0,2*PI,10)[:-1]],[[0,i+1,(i+1)%9+1] for i in range(9)],'wax',-.4,(0,1,0)); [m.add(tube([(x,.028,z),(x+.16*np.cos(a),.028,z+.16*np.sin(a))],[.030,.027],6),'wax',bias=.4) for x,z,a in((-.40,.22,.3),(-.10,-.20,-.4),(.06,.22,.7))]
def book(m,c,w,d,t,a,ramp,b,r,open_=False):
    R_=ry(a); at=lambda x,y,z:A(c)+R_@A((x,y,z))
    if open_: raw(m,[at(0,.018,-d),at(-w,.045,-d),at(-w*1.05,.015,d),at(0,.010,d)],[[0,1,2],[0,2,3]],'wax',[.3,.0],(0,1,0)); raw(m,[at(0,.018,-d),at(w,.050,-d),at(w*1.05,.020,d),at(0,.010,d)],[[0,1,2],[0,2,3]],'wax',[-.5,-.8],(0,1,0)); raw(m,[at(-w*1.1,.006,-d*1.08),at(w*1.1,.006,-d*1.08),at(w*1.1,.006,d*1.08),at(-w*1.1,.006,d*1.08)],[[0,1,2],[0,2,3]],ramp,b,(0,1,0)); return
    V=[at(x,y,z) for y in(0,t) for x,z in((-w,-d),(w,-d),(w,d),(-w,d))]; solid(m,V,[[4,5,6],[4,6,7],[3,2,6],[3,6,7],[1,2,6],[1,6,5],[0,3,7],[0,7,4]],[ramp]*2+['wax']*4+[ramp]*2,[b+.3]*2+[-.9]*4+[b-.3]*2)
def w_books(m):
    r=RNG(2290); C=('plumcloth','leather','capeb','blueblack','wicker')
    for k in range(10): book(m,(r.normal(0,.28),.004+.03*(k%3),r.normal(0,.22)),r.uniform(.09,.13),r.uniform(.12,.16),r.uniform(.035,.06),r.uniform(0,360),C[k%5],r.uniform(.2,1.2)-(1.3 if k%5==4 else 0),r,k%3==0)
    [raw(m,[(x,.010,z),(x+.13*np.cos(a),.014,z+.13*np.sin(a)),(x+.13*np.cos(a)-.17*np.sin(a),.010,z+.13*np.sin(a)+.17*np.cos(a)),(x-.17*np.sin(a),.022,z+.17*np.cos(a))],[[0,1,2],[0,2,3]],'wax',[-.2,-.6],(0,1,0)) for x,z,a in zip(r.normal(0,.42,6),r.normal(0,.32,6),r.uniform(0,6.28,6))]
def w_coffin(m):                         # both sides have gone down, and it was empty: a spoon, a bowl, and the shape of somebody in the dust
    r=RNG(2300); S=OUT*.88; raw(m,[(x,.012,z) for x,z in S]+[(0,.014,0)],[[6,i,(i+1)%6] for i in range(6)],'ink',1.6,(0,1,0)); raw(m,[(0,.02,-.1)]+[(w*.9,.018,z) for w,z in((-.10,-.72),(.10,-.72),(.20,-.38),(.11,.70),(-.11,.70),(-.20,-.38))],[[0,i+1,(i+1)%6+1] for i in range(6)],'dust',-1.3,(0,1,0))
    for s in(-1,1): board(m,(s*.52,.03,-.60),(s*(.44+.05*s),.04,.74),.19,.028,(0,1,0),.9+.4*s,'wood',r,.10); board(m,(s*.36,.025,-.86),(s*.50,.05,-.44),.17,.028,(0,1,0),.6,'wood',r)
    P=strip(-.40,.0,-2,.12); plate(m,P*.9+(-.14,-.05),.05,.030,1.5); P=strip(.02,.40,-.2,2); R_=ry(24); plate(m,A([(R_@A((x,0,z)))[[0,2]] for x,z in P*.9])+(.22,.10),.05,.030,1.1); board(m,(-.20,.03,.90),(.24,.05,.98),.18,.028,(0,1,0),1.7,'wood',r,.06); bowl(m,(.04,.02,-.52),.10,r,True); spoon(m,(-.02,.03,.22),1.2,.26,1.9); chips_(m,6,r,.5)
def w_bed(m):                            # the feather bed on the floor, its posts beside it
    r=RNG(2310); [board(m,(x0,.045,z0),(x1,.05,z1),.085,.075,(0,1,0),b,'wood',r,.05) for x0,z0,x1,z1,b in((-1.0,.34,-.15,.50,.9),(.10,.56,.98,.40,1.2),(-.95,-.46,.0,-.36,.6),(.88,-.50,1.02,.20,1.5))]; strewn(m,5,r,.42,(.5,.85),(.10,.15)); rag_(m,(-.18,.05,-.02),1.05,.62,.03,'sack',-.8,2311,8,8,6,.13); rag_(m,(.45,.06,.10),.66,.62,.03,'heather',.1,2312,-18,6,6,.13); put_in(m,lambda m:lathe(m,[(0,.10),(.03,.17),(.09,.16),(.125,.02)],8,'chalk',-1.6,r,wob=.08,flat=1.3),(-.66,.05,.20)); straws(m,[(r.normal(-.1,.5),.03,r.normal(0,.34)) for _ in range(26)],r,.15,tone=-2.5,w=.012)
def w_cart(m,v=0):                       # one wheel lies, the other leans on what was the bed
    r=RNG(2320+v); [board(m,(-.66+r.normal(0,.05),.04+.03*k,z),(.60+r.normal(0,.08),.05+.05*k,z+r.normal(0,.10)),.17,.033,(0,1,0),(.7,1.2,.9,1.5)[k],'wood',r,.12) for k,z in enumerate((-.26,.16,-.04,.32))]; put_in(m,lambda m:wheel(m,(0,0,0),.35,r,9,7,(3,)),(.62,.07,.22),(80,20,0)); put_in(m,lambda m:wheel(m,(0,0,0),.35,r,9,7,(0,1,6)),(-.60,.20,-.16),(52,-30,0)); board(m,(.10,.06,-.46),(1.0,.05,-.34),.065,.05,(0,1,0),1.1,'wood',r,.10); strewn(m,4,r,.36,(.3,.5)); rag_(m,(-.20,.12,.20),.50,.38,.02,'sack',-1.1,2325,15,5,5,.10)
def w_fence(m): r=RNG(2330); board(m,(-.70,.03,.05),(.30,.04,-.02),.07,.035,(0,1,0),.6,'wood',r,.12); board(m,(-.20,.03,.18),(.68,.05,.12),.065,.035,(0,1,0),.9,'wood',r,.12); [board(m,(x,.05,z),(x+q,.07+r.uniform(0,.04),z+.55),.085,.022,(0,1,0),r.choice((.6,1.1,1.6)),'wood',r,.08) for x,z,q in((-.50,-.22,.10),(-.22,-.30,-.12),(.08,-.18,.16),(.36,-.26,-.05))]; chips_(m,5,r,.4)
def w_stool(m): r=RNG(2340); t=lathe(m,[(.02,.18),(.06,.185)],8,'wood',.9,r,(-.06,0,-.02),.06); lid_(m,t[:6],'wood',2.); lid_(m,[t[5],t[6],t[7],t[0]],'wood',1.1,-.02); [board(m,(x,.025,z),(x+.34*np.cos(a),.03,z+.34*np.sin(a)),.048,.042,(0,1,0),1.1,'wood',r,.05) for x,z,a in((.10,.14,.3),(-.30,.10,1.3),(.06,-.26,-.5))]; chips_(m,4,r,.24)
def w_table(m): r=RNG(2350); [board(m,(-.80+.05*k,.05+.02*k,z),(.02+r.normal(0,.05),.16-.04*k,z+.05),.19,.040,(0,1,0),(.9,1.4,1.1)[k],'wood',r,.10) for k,z in enumerate((-.22,.0,.22))]; [board(m,(.84,.04+.02*k,z+.06),(.05+r.normal(0,.05),.13-.03*k,z),.19,.040,(0,1,0),(1.2,.8,1.6)[k],'wood',r,.10) for k,z in enumerate((-.24,.0,.24))]; [board(m,(x,.04,z),(x+q,.045,z+.5),.08,.07,(0,1,0),.9,'wood',r) for x,z,q in((-.60,.20,.20),(.46,.22,-.1))]; bowl(m,(-.20,.0,.50),.10,r,True); bowl(m,(.34,.0,.52),.095,r); spoon(m,(.10,.02,.55),.4); chips_(m,5,r,.5)
def w_cross(m): r=RNG(2360); board(m,(-.34,.02,.06),(.16,.03,-.04),.060,.035,(0,1,0),1.1,'wood',r,.09); board(m,(.02,.03,-.24),(.13,.05,.20),.055,.030,(0,1,0),1.6,'wood',r,.07); knotted(m,(.10,.05,.02),.05,r,'sack',.8,.010,6); board(m,(.24,.0,.10),(.25,.15,.11),.06,.035,(0,0,1),.8,'wood',r,.06); chips_(m,4,r,.24)
def w_stack(m):                          # whatever had been piled up there, in the order in which it came down
    r=RNG(2370); put_in(m,lambda m:w_barrel(m,0),(-.30,.0,-.06),(0,40,0),.85); put_in(m,lambda m:w_crate(m,1),(.26,.0,.0),(0,-25,0),1.1); strewn(m,3,r,.40,(.4,.7),(.10,.14)); bowl(m,(.02,.0,.36),.10,r,True); bowl(m,(-.10,.0,-.38),.09,r)
# --- bits that fly
def bit_plank(m): r=RNG(2400); board(m,(-.18,0,0),(.19,0,0),.070,.020,(0,0,1),1.1,'wood',r,.08)
def bit_shard(m): raw(m,[(-.08,-.04,0),(.04,-.06,.01),(.08,.03,0),(-.02,.07,.012),(0,0,.035)],[[4,i,(i+1)%4] for i in range(4)],'must',[-.4,.1,.5,0],(0,0,1))
def bit_rag(m): raw(m,[(-.10,-.06,0),(-.01,-.07,.03),(.09,-.05,-.01),(.10,.05,.02),(0,.07,-.02),(-.09,.05,.02)],[[0,1,4],[0,4,5],[1,2,3],[1,3,4]],'sack',[-1.,-.6,-.2,-.5],(0,0,1))
# ---------------------------------------------------------------------------------------------------------------- which of them stands where
ABC=lambda f,n:{f'lo_{f.__name__}_{"abc"[v]}':(lambda m,v=v:f(m,v)) for v in range(n)}
THINGS={**ABC(crate,3),**ABC(jar,3),**ABC(oil,2),**ABC(sack,3),**ABC(barrel,3),**ABC(stool,3),**ABC(table,3),**ABC(bed,3),**ABC(fence,3),**ABC(shrub,3),**ABC(lights,2),**ABC(stack,2),**ABC(handcart,2),**ABC(wain,2),**ABC(coffin,3),
    'lo_hay_a':hay,'lo_hay_b':lambda m:hay(m,1),'lo_haycock_a':lambda m:hay(m,2,.97,1.50),'lo_haycock_b':lambda m:hay(m,3,.89,1.46),'lo_hive':hive,'lo_casks':casks,'lo_rack':rack,'lo_lift':lift}
WRECKS=dict(lo_w_crate_a=lambda m:w_crate(m,0),lo_w_crate_b=lambda m:w_crate(m,1),lo_w_crate_c=lambda m:w_crate(m,2),lo_w_barrel_a=lambda m:w_barrel(m,0),lo_w_barrel_b=lambda m:w_barrel(m,1),lo_w_clay_a=lambda m:w_clay(m,0),lo_w_clay_b=lambda m:w_clay(m,1),lo_w_oil=w_oil,lo_w_sack_a=lambda m:w_sack(m,0),lo_w_sack_b=lambda m:w_sack(m,1),lo_w_stone=w_stone,lo_w_straw=w_straw,lo_w_leaf=w_leaf,lo_w_wax=w_wax,
    lo_w_books=w_books,lo_w_coffin=w_coffin,lo_w_bed=w_bed,lo_w_cart=w_cart,lo_w_fence=w_fence,lo_w_stool=w_stool,lo_w_table=w_table,lo_w_cross=w_cross,lo_w_stack=w_stack,lo_bit_plank=bit_plank,lo_bit_shard=bit_shard,lo_bit_rag=bit_rag)
ACT1=('gatehouse','lych_lane','almonry','graveyard','cloister','scriptorium','undercroft','high_table')
CR,JA,SA,BA,ST=[[f'lo_{k}_{q}' for q in 'abc'] for k in('crate','jar','sack','barrel','stool')]
OLD=dict(br_crate=CR,br_crate_b=CR[1:]+CR[:1],br_jar=JA,br_jar_b=JA[1:]+JA[:1],br_sack=SA,br_sack_b=SA[1:]+SA[:1],br_barrel=BA,barrel=BA,sc_barrel=BA,br_stool=ST,stool=ST,br_oil=['lo_oil_a','lo_oil_b'],br_table=['lo_table_a','lo_table_b'],table_linen=['lo_table_c'],br_fence=['lo_fence_a','lo_fence_c'],br_fence_b=['lo_fence_b','lo_fence_c'],
    br_shrub=['lo_shrub_a','lo_shrub_b'],br_shrub_b=['lo_shrub_c','lo_shrub_a'],br_candles=['lo_lights_a','lo_lights_b'],br_stack=['lo_stack_a','lo_stack_b'],br_cart=['lo_handcart_a','lo_handcart_b'],cart=['lo_wain_a','lo_wain_b'],gr_cart=['lo_wain_b','lo_wain_a'],coffin=['lo_coffin_a','lo_coffin_b','lo_coffin_c'],sc_coffin=['lo_coffin_c','lo_coffin_a','lo_coffin_b'],coffin_open=['gr_coffin'],
    pallet=['lo_bed_a','lo_bed_b','lo_bed_c'],br_hay=['lo_hay_a','lo_hay_b'],haycock_wet=['lo_haycock_a','lo_haycock_b'],brazier=['lo_brazier_a','lo_brazier_b'],sc_brazier=['lo_brazier_b','lo_brazier_a'],lantern=['lo_lantern_a','lo_lantern_b','lo_lantern_c'],cl_lantern=['lo_lantern_b','lo_lantern_c','lo_lantern_a'],anvil=['lo_anvil'],coach_wreck=['lo_coach'],broken_cart=['lo_cart_down'],lectern_down=['lo_lectern_down'],      # (ironwork.py; `sc_brazier` and `cl_lantern` are only what stacks.py, graves.py, hightable.py and cloisters.py call them on the way here)
    beehive=['lo_hive'],cask_stack=['lo_casks'],eel_rack=['lo_rack'],rope_lift=['lo_lift'])
MIXED=('haycock_wet','barrel','sc_barrel')      # (so many of them stand together that one sort would be seen as one: neighbours differ)
def chosen(mesh,x,z,part=PART): of=OLD[mesh]; return of[(int(x//part)*3+int(z//part)*5+(int(x*3)+int(z*3)*3)%2*(mesh in MIXED))%len(of)]
def put(name,things):                    # area.py, last of all: the old thing's name goes, the place stays
    if name in ACT1:
        for p in things:
            if p[0] in OLD: p[0]=chosen(p[0],p[1],p[2],44. if name=='undercroft' else PART)      # (down there it is too dark to tell many apart)
def over(name):                          # (see `TURN`)
    f=D+f'mesh/{name}.kmsh'; b=open(f,'rb').read(); n=int.from_bytes(b[4:8],'little'); h=json.loads(b[8:8+n]); k='<u2' if h['nv']<65536 else '<u4'; z=h['ni']*int(k[2]); F=np.frombuffer(b[-z:],k).reshape(-1,3); open(f,'wb').write(b[:-z]+F[:,::-1].astype(k).tobytes())
if __name__=='__main__':
    for n,b in {**THINGS,**WRECKS}.items():
        if len(sys.argv)>1 and sys.argv[1] not in n: continue
        m=Model(n); m.skinned=False; b(m); m.save(False); TURN and over(n)
