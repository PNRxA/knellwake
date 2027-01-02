"""The Sisters' Graveyard: field-stone walls without a level course, stones that have sunk and lean, angels of which no two do the same, yews, a crypt that has broken in two, a chapel without a roof.
Whoever could not pay for a stone lies under their own spoon, and before every grave that somebody still tends there is a bowl. Built like the Cloister (cloisters.py), whose arcades and walls it
takes where it gets near to it, and laid round the ground by edges.py. `python3 graves.py [name]` writes the meshes. Nothing in here is solid: what stops feet are the edges in the game's data."""
import numpy as np
from kit import *
from oldhouses import *
from halls import Stretch,crooked
from cloisters import ashlar,ring,rise,column,join,low,heap,scratched,sandals,PALE,DIM,WIDE as CL,MUCH as CM
import cloisters,edges,props
from edges import dealt,turned
FIELD=('stone','wall','stone','wall','dust'); WORN=('statue','dust','stone','statue')
# ---------------------------------------------------------------------------------------------------------------- field stones
def rocks(m,a,b,top,seed,z=0.,y0=0.,tone=0.,ramps=FIELD,big=1.,skip=None,moss=.10,out=.07,high=None,back=True):
    """stones as they came out of the field: each a few faces round a hump of its own, the light on its shoulder, the dark between them"""
    r=RNG(seed); g=noise(seed+1,1.1); H=high or max(top(a+(b-a)*k/24) for k in range(25)); V=[];F=[];R=[];B=[]; y=y0
    while y<H-.05:
        h=r.uniform(.20,.34)*big; u=a-r.uniform(0,.3)*big
        while u<b-.05:
            w=r.uniform(.26,.60)*big; l,q=max(u,a-.05),min(u+w,b+.05); u+=w; c=(l+q)/2; Y=y+h/2+.07*g([c*.9,y*.5,0]); t=top(c)
            if q-l<.10 or Y>t or skip and skip(c,Y): continue
            n=7; T=np.linspace(0,2*PI,n,endpoint=False)+r.uniform(-.25,.25,n)+r.uniform(0,.9); ro=r.uniform(.90,1.10,n); e=np.stack([(abs(np.cos(T))**.62)*np.sign(np.cos(T))*(q-l)/2*.98,(abs(np.sin(T))**.62)*np.sign(np.sin(T))*h/2*1.0],1)*ro[:,None]; zz=z+r.uniform(0,out); k=len(V)
            V.append((c+r.uniform(-.2,.2)*(q-l)*.5,Y+h*.10,zz+.075)); V.extend([(c+x,Y+v,zz) for x,v in e]); mo=r.random()<moss*(2.2 if y<.3 or Y+h*.9>t else .7); ra='moss' if mo else r.choice(ramps); bi=.55+tone+r.choice((-.7,-.25,.1,.45))-(.45 if y<.25 else 0)-(1.1 if mo else 0)-(.5 if ra=='dust' else 0)
            for i in range(n): j=(i+1)%n; up=(e[i][1]+e[j][1])/h; F.append([k,k+1+i,k+1+j]); R.append(ra); B.append(bi+.50*up)
            if Y+h*.95>t or Y+h>H: V.extend([(c+x*.9,Y+v,zz-.34) for x,v in e]); [(F.extend([[k+1+i,k+1+(i+1)%n,k+1+n+(i+1)%n],[k+1+i,k+1+n+(i+1)%n,k+1+n+i]]),R.extend([ra]*2),B.extend([bi+.85]*2)) for i in range(n) if e[i][1]+e[(i+1)%n][1]>h*.35]
        y+=h*.93
    if F: raw(m,V,F,R,B,(0,.5,1))
    if back: us=np.linspace(a,b,max(1,round((b-a)/.3))+1); raw(m,[p for u in us for p in((u,y0,z-.02),(u,max(y0+.05,top(u)-.10),z-.02))],[f for i in range(len(us)-1) for f in([2*i,2*i+2,2*i+3],[2*i,2*i+3,2*i+1])],'wall',-1.9,(0,0,1))
def pebble(m,c,s,r,ramps=FIELD,bias=None): m.add(ell(c,(s*r.uniform(.9,1.4),s*.72,s),(r.uniform(-14,14),r.uniform(0,90),r.uniform(-14,14)),pw=2.6,nu=7,nv=4),r.choice(ramps),bias=r.uniform(-.6,.6) if bias is None else bias)
def field(name,W,seed,H=1.15,gap=None,lean=.02,sag=.10,stones_=(),niches=(),foot=3,cap=False):      # the wall round it: old gravestones lean against it, in some places it has come down
    s=Stretch(name,W,H,seed,lean,sag,.03,.10); m=s.m; r=s.r; e=noise(seed+5,1.5); f=breach(W,H,*gap,seed+6,.30,1.3) if gap else (lambda u:H); top=lambda u:min(f(u),H+.14*e([u*1.3,0,0]))
    nook=lambda u,y:any(abs(u-c)<.27 and .36<y<.86 for c in niches); rocks(m,0,W,top,seed+1,skip=nook,moss=.13,high=H+.1)
    for c in niches: raw(m,[(c-.30,.30,-.10),(c+.30,.30,-.10),(c+.30,.90,-.10),(c-.30,.90,-.10)],[[0,1,2],[0,2,3]],'ink',1.4,(0,0,1)); brick(m,(c,.34,.05),(.34,.05,.15),(0,0,r.uniform(-4,4)),'dust',.8); brick(m,(c,.93,.05),(.38,.06,.12),(0,0,r.uniform(-4,4)),'stone',.9); bowl(m,(c,.39,.04),.14,r)
    for u,h,w,t,v in stones_: slab_(m,(u,-.02,.18),w,h,seed+int(u*10),v,(-13+r.uniform(-4,4),r.uniform(-6,6),t))
    for _ in range(foot): pebble(m,(r.uniform(.1,W-.1),.04,r.uniform(.28,.50)),r.uniform(.08,.15),r)
    if gap: c=(gap[0]+gap[1])/2; q=Model('q'); q.skinned=False; q.fit=lambda v,_=None:m.fit(A(v,float)+(c,0,.0)); rubble(q,0,0,(gap[1]-gap[0])*.6,.42,.40,11,seed+7,FIELD); join(m,q)
    return s
def knee(name,W,seed,H=.55,gone=.25):   # to the south: no higher than a knee
    s=Stretch(name,W,1.,seed,0,.0,.02,.08); e=noise(seed+5,1.1); rocks(s.m,0,W,lambda u:H*(1+.14*e([u*2.3,1,0])-(.5 if e([u*.9,7,0])>1-2*gone else 0)),seed+1,tone=.15,moss=.20,high=H*1.15); return s
def row(name,L,seed,H=.95,ramps=FIELD,low_=.30,rise=None):       # a wall one looks along, from z=-L/2 to L/2
    m=Model(name); m.skinned=False; r=RNG(seed); g=noise(seed+1,1.2); b=noise(seed+2,.5); h=lambda z:max(low_,(rise(z) if rise else H)*(1+.20*g([0,0,z]))-.55*max(0,g([0,5,z*.7])-.35)); z=-L/2
    while z<L/2-.1:
        k=min(r.uniform(.30,.58),L/2-z); k=L/2-z if L/2-z-k<.18 else k; c=z+k/2; z+=k; H_=h(c); X=.10*b([0,0,c])+r.normal(0,.02); y=0.; brick(m,(X,H_/2-.06,c),(.16,H_/2-.05,k/2+.02),(0,0,0),'wall',-1.7)
        while y<H_-.06:
            q=min(r.uniform(.24,.36),H_-y+.04); w=.27-.05*y; last=y+q>=H_-.06
            for s in ((0,) if last and r.random()<.6 else (-1,1)): m.add(ell((X+s*w*.52+r.normal(0,.012),y+q/2,c+r.uniform(-.03,.03)),(w*(1.05 if s==0 else .62),q/2+.03,k/2+.025),(r.uniform(-7,7),r.uniform(-9,9),r.uniform(-7,7)),pw=2.7,nu=7,nv=4),'moss' if r.random()<(.24 if last else .06) else r.choice(ramps),bias=r.choice((-.6,-.2,.2,.5))+(.15 if last else -.15))
            y+=q*.92
    [pebble(m,(r.choice((-1,1))*r.uniform(.33,.50),.04,r.uniform(-L/2,L/2)),r.uniform(.07,.14),r) for _ in range(int(L*1.3))]; return m
# ---------------------------------------------------------------------------------------------------------------- stones for the dead
def shape(v,w,h,r):                     # what was cut once, and what the weather has left of it
    if v=='round': P=[(-w,0),(w,0),(w*.98,h*.66)]+[(w*np.cos(t),h*.66+h*.34*np.sin(t)) for t in(.55,1.1,1.65,2.2,2.7)]+[(-w*.98,h*.62)]
    elif v=='gable': P=[(-w,0),(w,0),(w*.95,h*.74),(w*1.14,h*.76),(.03,h),(-w*1.12,h*.72),(-w*.95,h*.70)]
    elif v=='square': P=[(-w,0),(w,0),(w*1.04,h*.90),(w*.55,h*.94),(w*.3,h),(-w*.5,h*.86),(-w*.98,h*.84)]
    elif v=='neck': P=[(-w*.78,0),(w*.78,0),(w*.95,h*.50),(w*.62,h*.72),(w*.50,h*.92),(w*.1,h),(-w*.44,h*.94),(-w*.60,h*.72),(-w*.98,h*.54)]
    elif v=='broken': P=[(-w,0),(w,0),(w,h*.40),(w*.42,h*.62),(-w*.1,h*.46),(-w*.5,h*.72),(-w,h*.60)]
    return [(x+r.normal(0,w*.045),y+(r.normal(0,h*.022) if y>0 else -.06)) for x,y in P]
def slab_(m,c,w,h,seed,v='round',e=(-6,0,4),th=.07,ramp=None,tone=.55,sign=None,moss=True,back=True):
    """one upright stone: its face in two tones, damp below and worn above, its edges with the light on them"""
    r=RNG(seed); P=shape(v,w,h,r); M=rot(e); at=lambda x,y,z:A(c,float)+M@A([x,y,z]); n=len(P); ramp=ramp or str(r.choice(('statue','dust','stone','statue'))); mid=(0,h*.5); hi=max(y for _,y in P); tone=tone-(.45 if ramp=='dust' else 0)+r.uniform(-.25,.25)
    V=[at(*mid,th+.012)]+[at(x,y,th) for x,y in P]; F=[];B=[]
    for i in range(n): j=(i+1)%n; F.append([0,i+1,j+1]); y=(P[i][1]+P[j][1])/2; B.append(tone-.75 if y<h*.12 else tone-.15+.35*(y/h)-(.25 if (P[i][0]+P[j][0])>0 and y<h*.7 else 0))
    raw(m,V,F,ramp,B,M@A([0,0,1])); E=[];F=[];B=[];R=[]
    for i in range(1,n):
        j=(i+1)%n; a,b=P[i],P[j]; d=(-(b[1]-a[1]),b[0]-a[0]); k=len(E); o=M@A([-d[0],-d[1],0]); E+=[at(*a,th),at(*b,th),at(*b,-th),at(*a,-th)]; F+=[[k,k+1,k+2],[k,k+2,k+3]]; up=(a[1]+b[1])/2>h*.60; mo=up and moss and r.random()<.35; R+=['moss' if mo else ramp]*2; B+=[(-.1 if mo else tone+.9) if up else tone-.9 if a[0]>0 else tone+.1]*2
    E=A(E); F=A(F); q=E[F]; nn=np.cross(q[:,1]-q[:,0],q[:,2]-q[:,0]); s=((q.mean(1)-at(0,h*.45,0))*nn).sum(1)<0; F[s]=F[s][:,::-1]; raw(m,E,F,R,B)
    if sign=='bowl':                    # the sisters' sign: a bowl, and three strokes of steam over it that went long ago
        raw(m,[at(-.11,h*.62,th+.02),at(.11,h*.61,th+.02),at(.065,h*.49,th+.02),at(-.06,h*.49,th+.02)],[[0,1,2],[0,2,3]],'ink',2.,M@A([0,0,1])); [brick(m,at(x,h*.73,th+.01),(.010,.035,.006),(e[0],e[1],e[2]+r.uniform(-16,16)),'ink',2.) for x in(-.05,.01,.06)]
    if sign=='names': [brick(m,at(r.uniform(-.03,.03),h*(.74-.12*k),th+.01),(w*r.uniform(.35,.62),.011,.006),(e[0],e[1],e[2]+r.uniform(-3,3)),'ink',2.) for k in range(3)]
    if sign=='cup': m.add(ell(at(0,h*.58,th),(.085,.10,.03),e,nu=8,nv=4),'ink',bias=1.2)
    if sign=='crack': [m.add(tube([at(x,y,th+.008) for x,y in q],[.016]*len(q),3),'ink',bias=.6) for q in([(-.55*w,h*.84),(-.15*w,h*.70),(-.25*w,h*.54),(.20*w,h*.38),(.10*w,h*.22),(.4*w,h*.08)],[(-.20*w,h*.60),(.30*w,h*.70),(.70*w,h*.62)])]; [brick(m,A(c)+(x,.04,z),(.06,.04,.05),(0,40*x*9,r.uniform(-9,9)),ramp,.7) for x,z in((-.14,.17),(.10,.22),(.21,.14))]
def tended(m,r,x=.0,z=.42,s=.13,more=True):       # somebody still comes: a bowl, a stub of wax, a little earth swept together
    bowl(m,(x,.02,z),s,r)
    if more: m.add(tube([(x+.20,0,z-.06),(x+.21,.08,z-.06)],[.034,.028],5),'wax',bias=.5); m.add(ell((x+.05,.0,z),(.27,.035,.17),nu=8,nv=4),'earth',bias=.6)
def small(v,seed,w=.26,h=.66,e=(-6,0,4),sign=None,bowl_=False,**k):
    def b(m):
        r=RNG(seed); slab_(m,(0,0,0),w,h,seed,v,e,sign=sign,**k); [pebble(m,(q*w*r.uniform(.8,1.3),.02,r.uniform(.06,.16)),r.uniform(.06,.10),r,('moss','stone','moss'),-.4) for q in(1,-1)]
        if bowl_: tended(m,r,r.uniform(-.08,.08))
    return b
def spoon(m,v=0):                       # whoever had nothing lies under the spoon they ate with, cut as large as a sexton's patience
    r=RNG(2101+v); t=(.12,-.16,.05)[v]; H=(.86,.74,.62)[v]; P=[(0,-.05,0),(t*.4,H*.38,.02),(t,H*.72,-.02)]; m.add(tube(P,[.032,.028,.034],5),'wood',bias=1.3); c=A((t*1.25,H*.90,-.01)); m.add(ell(c,(.115,.155,.040),(-8,0,-t*60),nu=9,nv=5),'wood',bias=1.7); m.add(ell(c+(0,.0,.035),(.080,.115,.016),(-8,0,-t*60),nu=8,nv=4),'bark',bias=-.6)
    if v!=1: m.add(tube([(t*.5-.07,H*.46,.03),(t*.5+.07,H*.50,.03)],[.040,.040],5),'sack',bias=-1.+.6*(v>0)); m.add(tube([(t*.5+.05,H*.48,.04),(t*.5+.13,H*.30,.07)],[.026,.012],4),'sack',bias=-.8+.6*(v>0))
    m.add(ell((0,0,.03),(.17,.07,.13),nu=7,nv=4),'earth',bias=.7)
def sticks(m,v=0):                      # two sticks and a cord
    r=RNG(2111+v); t=(.10,-.12)[v]; timber(m,(0,-.05,0),(t,.80,-.03),.06,.05,(0,0,1),1.5,r=r,seg=2,bend=.05); timber(m,(t*.7-.22,.52-.06*v,.03),(t*.7+.20,.60,.03),.05,.045,(0,0,1),1.9,r=r,seg=2,bend=.06); m.add(ell((t*.72,.56,.05),(.05,.05,.04),nu=6,nv=4),'sack',bias=.1); m.add(ell((0,0,.03),(.16,.06,.12),nu=7,nv=4),'earth',bias=.7)
    if v: bowl(m,(.05,.02,.36),.12,r)
def wire(m):                            # iron, and a ring of it: for those who worked at the forge
    r=RNG(2121); m.add(tube([(0,-.05,0),(-.05,.40,.0),(-.15,.84,-.04)],[.026,.024,.016],4),'iron',bias=1.6); m.add(tube([(-.33,.50,0),(-.08,.58,.02),(.16,.60,0)],[.018,.022,.018],4),'iron',bias=1.9); m.add(tube([(-.09+.13*np.cos(t),.57+.12*np.sin(t),.01) for t in np.linspace(.3,5.6,8)],[.014]*8,3),'rust',bias=1.1); m.add(ell((0,0,.03),(.15,.06,.12),nu=7,nv=4),'earth',bias=.7)
def kerbed(m):                          # a bed of stones round it, as one lays them round a garden; something still grows there
    r=RNG(2131); slab_(m,(0,0,0),.27,.60,2132,'square',(-4,0,-5),sign='names'); 
    for t in np.linspace(.35,2*PI-.35,13): pebble(m,(.50*np.sin(t),.03,.86-.86*np.cos(t)),r.uniform(.09,.13),r,('stone','dust','wall','moss'),r.uniform(-.1,.7))
    for _ in range(9): x,z=r.uniform(-.30,.30),r.uniform(.25,1.5); raw(m,[(x-.10,.03,z),(x+.10,.05,z+.02),(x+.02,.22,z-.03)],[[0,1,2]],'moss',r.uniform(-.5,1.),(0,.6,1))
    [m.add(ell((r.uniform(-.25,.25),.17,r.uniform(.4,1.4)),(.035,.03,.035),nu=5,nv=3),'bone',bias=.3) for _ in range(5)]; bowl(m,(.10,.02,.34),.12,r)
def railed(m):                          # somebody was afraid that he would get up: an iron cage, and it has been bent from within
    r=RNG(2141); slab_(m,(0,0,0),.24,.70,2142,'neck',(-9,0,6),sign='cup'); c=[(-.52,-.2),(-.52,1.9),(.52,1.9),(.52,-.2)]
    for (x0,z0),(x1,z1) in zip(c,c[1:]):
        L=np.hypot(x1-x0,z1-z0); n=max(3,int(L/.24)); out=A((z1-z0,-(x1-x0)))/L
        for i in range(n+1): u=i/n; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u; k=(z0==z1)*max(0,1-abs(u-.5)*2.6)*.32+r.uniform(-.02,.04); raw(m,[(x-.016,0,z),(x+.016,0,z),(x-out[0]*k+.016,.50-k*.5+r.uniform(-.03,.03),z+k),(x-out[0]*k-.016,.50-k*.5,z+k)],[[0,1,2],[0,2,3]],'iron',r.choice((1.2,1.9)),(.3,.3,1))
        for y in (.14,.38): z0==z1 and y>.2 or brick(m,((x0+x1)/2,y,(z0+z1)/2),(abs(x1-x0)/2+.012,.014,abs(z1-z0)/2+.012),(0,0,0),'iron',1.3)
def fresh(m):                           # dug today, and nobody has come yet who stays in it
    r=RNG(2151); spoon(m,1); m.add(ell((0,-.02,.95),(.46,.20,.90),(0,3,0),nu=11,nv=5),'earth',bias=.9); [pebble(m,(r.uniform(-.4,.4),.12,.95+r.uniform(-.8,.8)),r.uniform(.05,.11),r,('earth','earth','stone'),r.uniform(-.3,1.3)) for _ in range(9)]
    timber(m,(.24,.14,1.2),(.47,1.08,1.0),.045,.045,(0,0,1),1.9,r=r,seg=1); brick(m,(.48,1.10,1.0),(.10,.022,.025),(0,0,-10),'wood',2.1); brick(m,(.21,.12,1.22),(.095,.13,.02),(14,0,-13),'iron',1.8); bowl(m,(-.30,.10,.30),.13,r,True); spoonlet(m,(-.05,.13,.25),40)
def spoonlet(m,c,a): R=ry(a); c=A(c,float); m.add(tube([c,c+R@A((.20,.01,0))],[.014,.012],3),'wood',bias=1.9); m.add(ell(c+R@A((.25,.01,0)),(.05,.016,.035),(0,a,0),nu=6,nv=3),'wood',bias=1.7)
def broke(m): r=RNG(2171); slab_(m,(0,0,0),.27,.66,2172,'broken',(-3,0,-6)); slab_(m,(.12,.05,.62),.23,.34,2173,'gable',(-82,24,0),th=.05); tended(m,r,-.2,.5,.11,False)
# those that stop feet (0.4 m round them): as high as a hip and more
def tall(m,v):
    r=RNG(2201+v)
    if v==0:                            # a cross with a ring, sunk to one side; lichen has eaten its arms to different lengths
        q=Model('q'); q.skinned=False; M=rot((-3,4,-9)); q.fit=lambda p,_=None:A(p,float)@M.T; brick(q,(0,.10,0),(.34,.16,.26),(0,6,2),'stone',.3); T=[(-.13,.2),(.12,.2),(.085,.95),(.34,.98),(.36,1.17),(.10,1.17),(.09,1.48),(-.08,1.52),(-.10,1.16),(-.27,1.19),(-.29,.96),(-.09,.94)]
        slabp(q,T,.085,'statue',.75); [slabp(q,[(.23*np.cos(a),1.07+.23*np.sin(a)),(.31*np.cos(a),1.07+.31*np.sin(a)),(.31*np.cos(a+.9),1.07+.31*np.sin(a+.9)),(.23*np.cos(a+.9),1.07+.23*np.sin(a+.9))],.05,'dust',.4) for a in(.35,1.92,5.05)]; join(m,q); tended(m,r,.05,.40,.13,False)
    if v==1:                            # a stone with a hooded woman in it who holds out her bowl; the rain has taken her face
        slab_(m,(0,0,-.02),.40,1.34,2211,'round',(-5,0,4),.11,'stone',.5); M=rot((-5,0,4)); P=lambda x,y,z:tuple(M@A((x,y,z))); m.add(tube([P(0,.10,.10),P(0,.55,.15),P(0,.86,.13)],[.25,.17,.13],7,flat=.5),'statue',bias=.7); m.add(ell(P(0,.98,.13),(.125,.15,.09),nu=8,nv=5),'statue',bias=1.0); m.add(ell(P(0,.96,.20),(.07,.095,.03),nu=7,nv=4),'ink',bias=.8); [m.add(tube([P(q*.15,.78,.14),P(q*.17,.60,.24),P(q*.05,.56,.31)],[.06,.055,.045],5),'statue',bias=1.) for q in(1,-1)]; bowl(m,P(0,.53,.33),.12,r)
    if v==2:                            # two that were married lean on each other; if one goes the other falls
        slab_(m,(-.20,-.02,0),.28,1.10,2221,'gable',(-4,8,-13),.09,'statue',.6,sign='names'); slab_(m,(.22,-.02,.04),.26,.96,2222,'neck',(-5,-6,14),.08,'dust',.9,sign='bowl')
    if v==3:                            # a pillar that was broken on purpose, as one did for the young; on it somebody has put a bowl, out of reach of the dogs
        brick(m,(0,.08,0),(.37,.10,.33),(0,9,2),'stone',.4); brick(m,(.01,.25,0),(.27,.09,.25),(0,-4,-2),'statue',.7); m.add(tube([(.01,.32,0),(.04,.70,0),(.09,1.10,-.01)],[.185,.175,.165],8),'statue',bias=.75); m.add(ell((.09,1.11,0),(.17,.05,.16),(0,0,-14),nu=8,nv=4),'dust',bias=1.1); bowl(m,(.07,1.13,0),.14,r); leaves(m,2231,(.0,.3,.18),3,9,(.1,1),(0,0,1),.05,.08,high=.95,wide=.16)
    [pebble(m,(r.uniform(-.38,.38),.02,r.uniform(.16,.36)),r.uniform(.06,.11),r,('stone','moss','dust')) for _ in range(4)]
def slabp(m,P,th,ramp,tone):            # any outline, its face and the edges one sees
    P=[A(p,float) for p in P]; n=len(P); c=sum(P)/n; ar=sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(P,P[1:]+P[:1])); P=P if ar>0 else P[::-1]; I=list(range(n)); F=[]
    def conv(a,b,c_): return (b[0]-a[0])*(c_[1]-a[1])-(b[1]-a[1])*(c_[0]-a[0])
    while len(I)>3:                      # (ears)
        for k in range(len(I)):
            a,b,d=I[k-1],I[k],I[(k+1)%len(I)]
            if conv(P[a],P[b],P[d])>1e-9 and not any(conv(P[a],P[b],P[j])>0 and conv(P[b],P[d],P[j])>0 and conv(P[d],P[a],P[j])>0 for j in I if j not in(a,b,d)): F.append([a,b,d]); I.pop(k); break
        else: break
    F.append(I[:3]); raw(m,[(x,y,th) for x,y in P],F,ramp,tone,(0,0,1))
    for a,b in zip(P,P[1:]+P[:1]): d=b-a; o=(d[1],-d[0],0); raw(m,[(*a,th),(*b,th),(*b,-th),(*a,-th)],[[0,1,2],[0,2,3]],ramp,tone+(.8 if o[1]>abs(o[0]) else -.9 if o[1]<0 else -.3),o)
# ---------------------------------------------------------------------------------------------------------------- tombs: 3 m by 1.2 m are solid
def block(m,W,H,D,seed,tone=0.,ramps=PALE,y=0.,gone=None):      # a box of hewn stones whose sides show, too
    ashlar(m,-W,W,y,lambda u:H-(gone(u) if gone else 0),seed,z=D,tone=tone,ramps=ramps,big=.95,deep=.20,high=H); raw(m,[(q*W,y,z) for q in(1,) for z in(D,-D)]+[(W,H,-D),(W,H,D)],[[0,1,2],[0,2,3]],'wall',-.5,(1,0,0)); raw(m,[(-W,y,D),(-W,y,-D),(-W,H,-D),(-W,H,D)],[[0,1,2],[0,2,3]],'wall',-.2,(-1,0,0))
def tomb_(m,v):
    r=RNG(2301+v); q=Model('q'); q.skinned=False
    if v==0:                            # its lid has been pushed off from below. What was in it has washed its bowl and gone
        M=rot((0,2,-3)); q.fit=lambda p,_=None:A(p,float)@M.T; block(q,.98,.62,.46,2311,-.1); raw(q,[(-.86,.60,-.36),(.86,.60,-.36),(.86,.60,.36),(-.86,.60,.36)],[[0,1,2],[0,2,3]],'ink',.8,(0,1,0)); [brick(q,(x,.66,z),(a,.055,b),(0,t,0),'statue',1.) for x,z,a,b,t in((-.93,0,.06,.46,1),(.0,-.42,.94,.06,0))]
        brick(q,(.34,.40,.66),(.84,.06,.42),(52,10,-5),'statue',.9); brick(q,(-.62,.72,.02),(.34,.06,.50),(0,-8,3),'statue',1.1); join(m,q); bowl(m,(-.62,.80,.10),.13,r); spoonlet(m,(-.50,.80,-.12),30)
    if v==1:                            # laid as a table: the cloth has grown grey, for each of them a bowl, and one is missing
        block(m,.92,.66,.42,2321,-.2); U=np.linspace(-1.08,1.08,10); g=noise(2322,2.5); P=A([[(x,y+.02*g([x,z,0]),z+(.03*np.sin(x*9+k) if k in(0,4) else 0)) for x in U] for k,(z,y) in enumerate(((.60,.36+.0),(.56,.72),(.0,.74),(-.52,.72),(-.55,.5)))]); P[0][:,1]+=.10*np.abs(np.sin(U*3.1)); V,F,C=cells(P); raw(m,V,F,'sack',[(-2.2,-1.1,-1.3,-2.)[j]+.35*g([i*1.9,j*.5,0]) for j,i in C],(0,1,.4)); [bowl(m,(x,.76,z),.125,r,k==4) for k,(x,z) in enumerate(((-.80,.22),(-.42,-.20),(-.02,.24),(.38,-.16),(.78,.20)))]; m.add(tube([(.0,.74,-.12),(.0,.92,-.12)],[.05,.04],6),'wax',bias=.5); [spoonlet(m,(x,.78,z),t) for x,z,t in((-.60,.20,80),(.20,.24,100))]
    if v==2:                            # she lies on it as she lay down, a sister with a bowl on her breast that hands have worn bright; one end has sunk in
        M=rot((1,-3,5)); q.fit=lambda p,_=None:A(p,float)@M.T; block(q,1.0,.56,.48,2331,.0); brick(q,(0,.62,0),(1.08,.07,.56),(0,1,0),'dust',.8); q.add(tube([(-.42,.74,0),(.10,.78,0),(.88,.73,0)],[.20,.17,.16],8,flat=.6,up=(0,1,0)),'statue',bias=.7); q.add(ell((-.64,.80,0),(.17,.13,.15),nu=9,nv=6),'statue',bias=1.0); brick(q,(-.70,.71,0),(.20,.05,.24),(0,5,0),'dust',.5); [q.add(tube([(-.36,.80,k*.20),(-.12,.90,k*.15),(-.02,.92,k*.05)],[.055,.05,.04],5),'statue',bias=1.) for k in(1,-1)]; bowl(q,(.03,.90,0),.13,r); join(m,q)
    if v==3:                            # a slab on six feet, two of them gone; under it somebody has slept
        q.fit=lambda p,_=None:(lambda p:p+np.stack([0*p[:,0],-.13*np.clip(p[:,0],0,2)*(p[:,1]>.3),0*p[:,0]],1))(A(p,float)); brick(q,(0,.66,0),(1.14,.075,.58),(0,-2,0),'statue',.9); [q.add(tube([(x,0,z),(x,.3,z),(x,.60,z)],[.09,.06,.10],6),'dust',bias=.6) for x,z in((-.95,.42),(-.95,-.42),(0,.44),(.9,-.42))]; raw(q,[(-1.,.02,-.4),(1.,.02,-.4),(1.,.02,.4),(-1.,.02,.4)],[[0,1,2],[0,2,3]],'ink',.5,(0,1,0)); join(m,q); m.add(tube([(.66,.10,.50),(1.02,.10,.42)],[.085,.07],7),'dust',bias=.6); m.add(ell((-.2,.06,.20),(.62,.07,.26),(0,4,0),nu=9,nv=4),'sack',bias=-1.2); bowl(m,(-.50,.74,.10),.13,r); leaves(m,2341,(.6,.1,.50),4,11,(-.2,1),(0,0,1),.05,.09,high=.62,wide=.35)
    [pebble(m,(r.uniform(-1.1,1.1),.03,r.uniform(.56,.70)),r.uniform(.07,.12),r,('stone','moss','dust')) for _ in range(5)]
# ---------------------------------------------------------------------------------------------------------------- angels: 0.7 m round them is solid
def robe(m,rings,seed,ramp='statue',tone=.45,nu=11):           # (y, width, depth, x, z): folds cut into it, each with a light and a shade side
    r=RNG(seed); T=np.linspace(0,2*PI,nu,endpoint=False)+r.normal(0,.05,nu); fold=1+.085*(np.arange(nu)%2*2-1); V=[(x+w*f*np.sin(t),y,z+d*f*np.cos(t)) for y,w,d,x,z in rings for t,f in zip(T,fold)]; F=[];B=[]
    for j in range(len(rings)-1):
        for i in range(nu): a,b=j*nu+i,j*nu+(i+1)%nu; F+=[[a,b,a+nu],[b,b+nu,a+nu]]; B+=[tone+(.40 if i%2 else -.35)+(.12*j)]*2
    V=A(V); F=A(F); q=V[F]; n=np.cross(q[:,1]-q[:,0],q[:,2]-q[:,0]); c=A([((a[3]+b[3])/2,0,(a[4]+b[4])/2) for a,b in zip(rings,rings[1:]) for _ in range(2*nu)]); s=((q.mean(1)-c)*n*A((1,0,1))).sum(1)<0; F[s]=F[s][:,::-1]; raw(m,V,F,ramp,B)
def wing(m,o,q,seed,n=6,L=1.05,open_=.5,tone=.5):        # feathers from the shoulder down, each as long as the chisel liked
    r=RNG(seed); o=A(o,float)
    for k in range(n):
        u=k/max(1,n-1); a=np.radians(200-150*u*open_-30); l=L*(1-.38*u)*r.uniform(.88,1.06); d=A((q*abs(np.sin(a))*(.35+.55*u),np.cos(a),-.10)); d=d/np.linalg.norm(d); b=o+A((q*(.10+.16*u),.16*np.sin(u*2.4)+.02*k,-.05-.03*k)); s=A((-d[1],d[0],0))*.085; e=b+d*l; raw(m,[b-s*.9,b+s*.9,e+s*.9-d*.10,e,e-s*.9-d*.10],[[0,1,2],[0,2,4],[2,3,4]],'dust' if k%2 else 'statue',tone+r.choice((-.45,0,.35))+(.15 if k%2==0 else .25),(0,.2,1))
    m.add(tube([o+(0,.02,-.04),o+(q*.16,.22,-.08),o+(q*.34,.20,-.12)],[.07,.075,.035],5),'statue',bias=tone+.5)
def plinth(m,v,seed):
    r=RNG(seed)
    if v==0: brick(m,(0,.10,0),(.58,.16,.48),(2,8,-3),'stone',.3); brick(m,(.02,.42,0),(.43,.20,.36),(0,-5,2),'statue',.3); brick(m,(-.01,.68,0),(.50,.065,.42),(0,3,-3),'dust',.9); return .74
    if v==1: [m.add(tube([(0,.0+.34*k,0),(.02*k,.34+.34*k,0)],[.43-.03*k,.41-.03*k],9),('dust','statue')[k],bias=.5+.2*k) for k in(0,1)]; m.add(ell((.02,.68,0),(.44,.05,.42),(0,0,4),nu=9,nv=4),'statue',bias=1.1); return .70
    if v==2: rubble(m,0,0,.66,.58,.46,13,seed,FIELD); return .38
    return -.05                         # (it stands in the earth up to its shins)
def angel(m,v):
    r=RNG(2401+v); lean=(-5,7,-3,9,-8)[v]; y=plinth(m,(0,1,3,2,0)[v],2410+v); q=Model('q'); q.skinned=False; M=rot((0,(6,-9,4,0,-5)[v],lean)); q.fit=lambda p,_=None:A(p,float)@M.T+(0,y,0); k=.96; st=lambda *p,w=.06,t=.9:q.add(tube(p,[w*1.2,w,w*.8],6),'statue',bias=t)
    if v==3:                            # on its knees, both hands round a bowl, the head low
        robe(q,[(0,.46,.44,0,.06),(.30,.40,.38,0,.02),(.62,.26,.24,0,.02),(.92,.22,.17,0,.06),(1.04,.12,.10,0,.10)],2421,tone=.5); hd=A((.0,1.14,.24)); [st((s*.22,.90,.06),(s*.26,.62,.26),(s*.10,.56,.42)) for s in(1,-1)]; bowl(q,(0,.55,.44),.16,r); wing(q,(.12,.90,-.10),1,2431,6,.72,.5); wing(q,(-.12,.90,-.10),-1,2432,6,.62,.5)
    else:
        robe(q,[(0,.36,.31,0,0),(.55,.27,.23,.01,.01),(1.05,.22,.18,0,0),(1.38,.25,.16,0,-.01),(1.52,.11,.10,0,.0)],2425+v,tone=.45); hd=A((0,1.66,.05))
        if v==0: [st((s*.23,1.38,.02),(s*.28,1.08,.16),(s*.08,1.02,.34)) for s in(1,-1)]; bowl(q,(0,1.0,.38),.17,r); wing(q,(.14,1.36,-.10),1,2441); wing(q,(-.14,1.36,-.10),-1,2442)
        if v==1: [st((s*.23,1.38,.02),(s*.30,1.30,.20),(s*.07,1.62,.22)) for s in(1,-1)]; q.add(ell((0,1.64,.20),(.11,.09,.05),nu=7,nv=4),'statue',bias=1.2); wing(q,(.14,1.36,-.10),1,2443,6,1.05,.5); wing(q,(-.14,1.36,-.10),-1,2444,3,.62,.5)       # it does not want to see it. One wing has come down
        if v==2: st((.23,1.38,.02),(.33,1.05,.06),(.30,.74,.14)); st((-.23,1.38,.02),(-.36,1.18,.16),(-.42,1.26,.32)); bowl(q,(-.44,1.24,.36),.14,r,True); wing(q,(.14,1.36,-.10),1,2445,6,.92,.5); wing(q,(-.14,1.36,-.10),-1,2446,6,1.0,.55); hd=None      # nobody knows where its head is; its bowl it has turned over
        if v==4: [st((s*.23,1.38,.02),(s*.25,1.02,.08),(s*.20,.72,.18)) for s in(1,-1)]; wing(q,(.14,1.36,-.10),1,2447,2,.5,.6); wing(q,(-.14,1.36,-.10),-1,2448,6,1.1,.6)
    if hd is not None: q.add(ell(hd,(.135,.17,.14),(12 if v!=3 else 34,0,0),nu=9,nv=6),'statue',bias=.8); v!=1 and q.add(ell(hd+(0,-.03,.10 if v!=3 else .11),(.075,.10,.05),nu=7,nv=4),'ink',bias=.9); q.add(tube([hd+(-.11,.0,.05),hd+(0,.17,.07),hd+(.11,.0,.05)],[.04,.05,.04],5),'dust',bias=1.3)
    else: q.add(ell((0,1.53,0),(.10,.05,.09),nu=7,nv=3),'dust',bias=1.4)
    join(m,q); [pebble(m,(.62*np.cos(a),.03,.52*np.sin(a)),r.uniform(.07,.13),r,('stone','moss','dust')) for a in r.uniform(.2,2.9,5)]
    if v==2: m.add(ell((0,0,.05),(.52,.09,.42),nu=9,nv=4),'moss',bias=-1.)
    if v in(1,3): leaves(m,2451+v,(.14,.05,.42),4,10,(-.1,1),(0,0,1),.05,.09,high=.75+.5*(v==1),wide=.24)
# ---------------------------------------------------------------------------------------------------------------- yews
def yew(m,v=0):                         # older than the wall: several trunks that have grown into one, hollow; its crown hangs low and is thin on one side
    r=RNG(2501+v); lean=(.30,-.34,.12)[v]; top=[]; n=(5,5,6)[v]
    m.add(tube([(0,-.1,0),(.03,.25,0),(lean*.5,.9,0),(lean,1.5,-.02)],[.46,.36,.30,.24],8),'bark',bias=.35); raw(m,[(-.09,.12,.40),(.10,.10,.40),(lean*.4+.07,.78,.33),(lean*.4-.05,.84,.33)],[[0,1,2],[0,2,3]],'ink',1.2,(0,0,1))
    for i in range(n):
        a=2*PI*i/n+r.uniform(-.3,.3); L=r.uniform(1.0,1.6); p=A((lean*r.uniform(.3,.8),r.uniform(.8,1.3),0)); e=p+A((np.sin(a)*L,r.uniform(.9,1.5),np.cos(a)*L*.7)); k=(p+e)/2+A((np.sin(a+1.5)*.25,.12,np.cos(a+1.5)*.15)); m.add(tube([p,k,e],[.17,.11,.04],6),'bark',bias=r.choice((.1,.6,1.)) ); m.add(tube([A((np.sin(a)*.1,.3,np.cos(a)*.1)),A((np.sin(a)*.42,.08,np.cos(a)*.36)),A((np.sin(a)*.72,-.04,np.cos(a)*.6))],[.14,.10,.02],5),'bark',bias=.3); top.append(e)
    V=[];F=[];B=[];c0=A((lean,1.7,0)); puffs=[]
    for i,e in enumerate(top):
        if v==1 and i in(1,2): [m.add(tube([e,e+A((np.sin(b)*.5,.35,np.cos(b)*.3)),e+A((np.sin(b)*.7,.75,np.cos(b)*.4))],[.04,.025,.004],4),'bark',bias=.8) for b in r.uniform(0,6.28,3)]; continue      # (that side is dead)
        puffs+=[(e+(0,.10,0),A((.62,.30,.50))),((e+c0)/2+(r.normal(0,.15),.62,0),A((.60,.34,.48)))]+([((e*1.25+c0*-.25)+(0,-.12,.05),A((.36,.20,.30)))] if i%2 else [])
    for c,q in puffs:                    # needles in flat sprays, one over the other like slates, and every bough ends ragged
        m.add(ell(c,q*.86,(r.uniform(-12,12),0,r.uniform(-12,12)),nu=7,nv=4),'moss',bias=-2.3)
        for _ in range(int(52*q[0]/.6)):
            b=r.uniform(-.5,PI+.5); h=r.uniform(-.55,1.); w=np.sqrt(max(0,1-h*h*.8)); o=A((np.cos(b)*w,h,np.sin(b)*w)); p=c+o*q*r.uniform(.80,1.02); d=A((o[0],-.30-.35*(h<.3)+r.normal(0,.2),o[2]+.15)); d=d/np.linalg.norm(d)*r.uniform(.17,.34); t=np.cross(d,(0,0,1))*.9+A((.0,.0,.03)); t=t/(np.linalg.norm(t)+1e-6)*r.uniform(.055,.10); k=len(V); V+=[p-t,p+t,p+d]; F.append([k,k+1,k+2]); B.append(r.choice((-1.3,-.7,-.1,.5))+.55*(h-.2)-.35*(o[0]>.3))
    raw(m,V,F,'moss',B,(0,.6,.8))
    if v==2:                            # the sisters hung their bowls into it when there was nothing more to put into them
        for i in range(8): a=2*PI*i/8+r.uniform(-.2,.2); q=A((np.sin(a)*r.uniform(.7,1.35)+lean,r.uniform(2.0,2.3),np.cos(a)*r.uniform(.5,1.)+.15)); L=r.uniform(.30,.60); brick(m,q-(0,L/2,0),(.008,L/2,.008),(0,0,r.uniform(-3,3)),'sack',.6); bowl(m,q-(0,L+.10,0),r.uniform(.12,.15),r,i%3==0)
def scrub(m,v=0):                       # bramble over what is left of the wall: arching canes, leaves in threes
    r=RNG(2521+v); R,H=((1.25,1.15),(1.4,.95),(1.05,1.3))[v]
    for i in range(6): a=2.4*i; q=R*.55*np.sqrt((i+.3)/6); m.add(ell((q*np.sin(a),H*.34,q*np.cos(a)*.8),(R*r.uniform(.40,.55),H*r.uniform(.42,.60),R*r.uniform(.34,.45)),(0,r.uniform(0,90),0),nu=8,nv=5),'moss',bias=r.uniform(-2.3,-1.6))
    for i in range(13): a=r.uniform(0,2*PI); p=A((R*.5*np.sin(a),H*.5,R*.4*np.cos(a))); b=a+r.normal(0,.7); d=A((np.sin(b),0,np.cos(b)*.8))*r.uniform(.5,1.)*min(R,1.2); m.add(tube([p,p+d*.4+(0,H*r.uniform(.3,.6),0),p+d+(0,-H*.1,0)],[.030,.024,.004],3),('bark','leather')[i%2],bias=(.9,.1)[i%2])
    V=[];F=[];B=[]
    for _ in range(70): a=r.uniform(0,2*PI); q=R*np.sqrt(r.random())*.92; c=A((q*np.sin(a),H*(1.02-.55*(q/R)**2)*r.uniform(.72,1.05),q*np.cos(a)*.85)); d=A((r.normal(0,1),r.normal(0,.4),r.normal(0,1))); d=d/np.linalg.norm(d)*r.uniform(.09,.16); s=np.cross(d,(0,1,.5))*.7; k=len(V); V+=[c-d,c+s,c+d,c-s]; F+=[[k,k+1,k+2],[k,k+2,k+3]]; B+=[r.choice((-1.2,-.5,.2,.9))]*2
    raw(m,V,F,'moss',B,(0,.8,.6)); [m.add(ell((R*.7*np.sin(a),H*.55+r.uniform(-.1,.2),R*.6*np.cos(a)+.1),(.03,.032,.03),nu=5,nv=3),'red',bias=-.9) for a in r.uniform(-1.2,1.2,4)]
# ---------------------------------------------------------------------------------------------------------------- the crypt: three houses that were one
def rolled(W,Hr,lean,sag,seed,axis,D,he,roll,sink,pitch=0.):       # settled, then tipped over and sunk in as a whole
    f=bent(W,Hr,lean,sag,seed,axis,D,he); M=rot((pitch,0,roll)); return lambda v,_=None:f(v)@M.T-A((0,sink,0))
def side_wall(h,x,z,q,D,top,seed,big=1.3): stones(h.w,(x,0,z),(0,0,q),D,max(top(u) for u in np.linspace(0,D,7)),seed,top=top,ramps=PALE,big=big,moss=.16)
def vaulted(name,W,D,he,rise_,seed,roll,sink,what,lean=0.,hole=None):       # its gable to the front; roof of slabs
    h=House(name,seed,rolled(W,he+rise_,lean,.10,seed,'z',D,he,roll,sink)); m=h.w; r=RNG(seed); X=Model('q'); X.skinned=False; X.fit=lambda v,_=None:h.fit(A(v,float)+(-W/2,0,0)); c=W/2; gab=lambda u:he+rise_*max(0,1-abs(u-c)/c)-.04; e=noise(seed+5,1.8)
    hollow=(lambda u,y:abs(u-c)<.86 and .75<y<1.35+rise((u-c)/.86,.80)) if what=='bones' else (lambda u,y:abs(u-c)<.72 and .62<y<1.45+rise((u-c)/.72,.66))
    ashlar(X,0,W,0,gab,seed+1,skip=hollow,tone=-.10,moss=.08,high=he+rise_); ashlar(X,0,W,0,lambda u:.46+.05*e([u,0,0]),seed+2,z=.13,tone=.05,moss=.14,big=1.25,deep=.16,back=False)
    for q in (.22,W-.22): ashlar(X,q-.26,q+.26,0,lambda u:he*.86,seed+40+int(q*9),z=.34,tone=.10,deep=.34,big=.95); [raw(X,[(q+k*.25,0,.32),(q+k*.25,0,0),(q+k*.25,he*.82,0),(q+k*.25,he*.82,.32)],[[0,1,2],[0,2,3]],'wall',-.5,(k,0,0)) for k in(1,-1)]
    if what=='bones':                   # a window for those who lie in there, and they look out of it
        raw(X,[(c-.95,.66,-.12),(c+.95,.66,-.12),(c+.95,2.2,-.12),(c-.95,2.2,-.12)],[[0,1,2],[0,2,3]],'ink',1.2,(0,0,1)); ring(X,c,.90,1.30,.84,seed+20,z=.10); brick(X,(c,.70,.10),(1.05,.07,.18),(0,0,2),'statue',1.1)
        for j in range(4):
            for k in range(6-j%2): x=c-.68+.26*k+(.13 if j%2 else 0); Y=.86+.22*j; Y<1.30+rise((x-c)/.86,.76)-.10 and r.random()>.12 and (X.add(ell((x,Y,.0),(.110,.118,.09),(0,r.uniform(-24,24),r.uniform(-12,12)),nu=8,nv=5),'bone',bias=r.uniform(-1.1,.0)),[brick(X,(x+q*.044,Y-.012,.088),(.026,.030,.008),(0,0,0),'ink',2) for q in(1,-1)])
        bowl(X,(c+.55,.78,.16),.13,r); bowl(X,(c-.60,.78,.16),.13,r)
    else:                               # its window has been walled up, and the wall is being pushed out from within
        inside=lambda u:1.42+rise((u-c)/.72,.66); rocks(X,c-.70,c+.70,inside,seed+30,z=-.05,y0=.66,ramps=('stone','wall','dust'),skip=lambda u,y:np.hypot(u-c-.16,(y-1.35)*1.1)<.30); raw(X,[(c-.25,1.0,-.03),(c+.55,1.0,-.03),(c+.5,1.75,-.03),(c-.2,1.75,-.03)],[[0,1,2],[0,2,3]],'ink',1.6,(0,0,1)); ring(X,c,.76,1.40,.70,seed+21,z=.08)
        [X.add(tube([(c+.16+.05*k,1.16,-.02),(c+.16+.07*k,1.18,.14),(c+.16+.075*k,1.08,.19)],[.022,.02,.014],4),'bone',bias=.3) for k in range(-2,3)]
    u=c+.02; brick(X,(u,he+rise_*.62,.06),(.22,.045,.04),(0,0,3),'dust',1.1); bowl(X,(u,he+rise_*.62+.05,.07),.12,r)       # the sign in the gable
    join(m,X); [side_wall(h,x,z,q,D,lambda u:he-.05,seed+3) for x,z,q in((W/2,0,-1),(-W/2,-D,1))]; ho=holed(*hole,seed+9) if hole else None
    for q in (1,-1):
        S=Slope((q*(W/2+.26),he-.20,.24),(q*(W/2+.26),he-.20,-D),(0,he+rise_,.30),(0,he+rise_,-D)); use=ho if q>0 else None; shingles(h.r,S,seed+60+q,hole=use,w=.46,ex=.38,gone=.05,slip=.14,moss=.22,tone=-.05,ramps=('slate','stone','slate','wall','stone')); use and rafters(h.r,S,seed+70,use,.4,.3,.6)
        for t in np.linspace(.04,.96,7): p=S(0,t,.06); brick(h.r,(p[0],p[1],.24),(.20,.075,.17),(0,0,-q*np.degrees(np.arctan2(rise_+.2,W/2+.26))+r.uniform(-4,4)),r.choice(('statue','dust','statue')),1.0+r.uniform(-.3,.3))
    brick(h.r,(0,he+rise_+.10,.22),(.20,.16,.18),(0,8,4),'statue',1.); h.r.add(tube([(0,he+rise_+.24,.22),(0,he+rise_+.34,.22),(0,he+rise_+.50,.22)],[.09,.17,.21],8),'dust',bias=1.1); h.r.add(ell((0,he+rise_+.50,.22),(.17,.02,.17),nu=8,nv=3),'ink',bias=.8)      # a bowl of stone on the ridge
    h.solid(-W/2-.1,-D,W/2+.1,.1); h.body(-W/2+.12,-D+.1,W/2-.12,-.15,0,he-.15); h.attic((-W/2+.1,-D+.1,W/2-.1,-.1,he-.15),(-D+.1,-.1,0,he+rise_-.15),'z'); return h
def porch(name,seed=2661,W=4.9,D=4.6,he=3.05,rise_=1.5):      # between them: the door, and it is not shut. Steps go down behind it, and there is light where nobody should have light
    h=House(name,seed,rolled(W,he+rise_,-.02,.40,seed,'x',D,he,-1.,.12)); m=h.w; r=RNG(seed); X=Model('q'); X.skinned=False; X.fit=lambda v,_=None:h.fit(A(v,float)+(-W/2,0,0)); c=W/2-.05; hole_=lambda u,y:abs(u-c)<.98 and y<1.55+rise((u-c)/.98,.86)
    ashlar(X,0,W,0,lambda u:he-.1,seed+1,skip=hole_,tone=.05,moss=.06,high=he); ring(X,c,1.0,1.50,.92,seed+2,z=.12,tone=1.5); [column(X,c+q*1.22,.0,2.0,r,w=.13,z=.20,tone=1.1,lean=q*.03) for q in(1,-1)]
    raw(X,[(c-1.05,0,-1.3),(c+1.05,0,-1.3),(c+1.05,2.5,-1.3),(c-1.05,2.5,-1.3)],[[0,1,2],[0,2,3]],'ink',.9,(0,0,1)); raw(X,[(c-.62,.0,-1.25),(c+.45,.0,-1.25),(c+.40,1.15,-1.25),(c-.05,1.62,-1.25),(c-.55,1.20,-1.25)],[[0,1,2],[0,2,3],[0,3,4]],'fire',-2.3,(0,0,1)); raw(X,[(c-.36,.0,-1.2),(c+.22,.0,-1.2),(c+.18,.70,-1.2),(c-.08,.98,-1.2),(c-.32,.72,-1.2)],[[0,1,2],[0,2,3],[0,3,4]],'fire',.5,(0,0,1))
    sh=lambda P,z=-1.15:raw(X,[(c-.16+x,y,z) for x,y in P],[[0,i,i+1] for i in range(1,len(P)-1)],'char',.6,(0,0,1)); sh([(-.22,.28),(.16,.28),(.15,.56),(.04,.70),(-.10,.70),(-.20,.58)]); sh([(-.10,.68),(.02,.68),(.06,.80),(.0,.93),(-.10,.92),(-.15,.80)]); sh([(.10,.58),(.30,.60),(.30,.66),(.10,.66)]); sh([(.24,.66),(.40,.66),(.44,.76),(.20,.76)])      # somebody sits in there and eats; one sees only the shadow
    for k in range(4): brick(X,(c+r.normal(0,.03),.16-.05*k,-.15-.27*k),(.92-.04*k,.05,.14),(0,r.uniform(-2,2),r.uniform(-2,2)),'statue',1.1-.5*k)
    rw=RNG(seed+33)      # its two wings, of boards that have shrunk, in straps of iron; one stands open, the other hangs from one hinge
    for q,a in ((-1,62),(1,-16)):
        R=ry(a*-q if q<0 else a); o=A((c+q*.94,.05,-.10)); w=.90; P=lambda x,y,z=0:tuple(o+R@A((-q*x,y+(.0 if q<0 else -.05*x),z))); n_=R@A((0,0,1)); top=lambda x:1.50+.60*np.sin(min(1,x/w)*PI/2)**.8; raw(X,[P(.02,.02,-.03),P(w-.02,.02,-.03),P(w-.02,2.04,-.03),P(w*.5,1.94,-.03),P(.02,1.46,-.03)],[[0,1,2],[0,2,3],[0,3,4]],'ink',1.,(0,0,1)); E=(0,.20,.43,.66,.90)
        for k,(x0,x1) in enumerate(zip(E,E[1:])): b=((.1,1.1,-.5,.7),(.9,-.3,1.3,.2))[q>0][k]; d0=rw.uniform(0,.05)+(.34 if q>0 and k==3 else 0); d1=d0+rw.uniform(-.04,.04)+(.12 if q>0 and k==3 else 0); raw(X,[P(x0+.012,d0),P(x1-.012,d1),P(x1-.012,top(x1)-rw.uniform(0,.03)),P(x0+.012,top(x0)-rw.uniform(0,.03))],[[0,1,2],[0,2,3]],'wood',[b,b+.25],(0,0,1))
        for y,l in((.36,.80),(.98,.86),(1.46,.62)):      # (each strap ends in a fork)
            raw(X,[P(.0,y-.045,.03),P(l,y-.028,.03),P(l,y+.028,.03),P(.0,y+.045,.03),P(l-.03,y,.03),P(l+.07,y+.075,.03),P(l+.07,y-.075,.03)],[[0,1,2],[0,2,3],[4,2,5],[4,6,1]],'iron',[.2,.2,.5,-.2],(0,0,1)); [raw(X,[P(x-.018,y-.018,.045),P(x+.018,y-.018,.045),P(x+.018,y+.018,.045),P(x-.018,y+.018,.045)],[[0,1,2],[0,2,3]],'iron',2.2,(0,0,1)) for x in(.12,.34,.56) if x<l]
        X.add(tube([P(.76+.065*np.cos(t),1.17+.075*np.sin(t),.06) for t in np.linspace(0,2*PI,8)],[.014]*8,3),'rust',bias=1.9)
        R=ry(a*-q if q<0 else a); o=A((c+q*.94,.05,-.10)); w=.90; P=lambda x,y,z=0:tuple(o+R@A((-q*x,y+(.0 if q<0 else -.05*x),z))); raw(X,[P(0,0),P(w,0),P(w,2.10),P(w*.5,1.96),P(0,1.50)],[[0,1,2],[0,2,3],[0,3,4]],'bronze',-.1 if q<0 else .25,(0,0,1)); [raw(X,[P(.05,y-.03,.02),P(w-.04,y-.03,.02),P(w-.04,y+.03,.02),P(.05,y+.03,.02)],[[0,1,2],[0,2,3]],'iron',1.2,(0,0,1)) for y in(.35,.95,1.45)]
    bowl(X,(c-1.45,.02,.42),.14,r); bowl(X,(c-1.15,.02,.58),.13,r); bowl(X,(c+1.5,.02,.44),.14,r,True)
    join(m,X); ho=holed(.56,.90,seed+9,t0=.30,t1=.95); S=h.saddle(W,D,he-.12,rise_,seed,roof='slabs',moss=.2,hole=ho,ramps=('slate','stone','slate','wall','stone'),tone=-.15,w=.44,ex=.37,slip=.2,gone=.08); rafters(h.r,S,seed+21,ho,.5,.34,.5); h.solid(-W/2,-D,W/2,.1); h.lamp(c-W/2,.9,.9,3.2); return h
def lidhut(name='gr_hut',W=8.4,D=5.2,he=1.55,rise_=2.2,seed=2701):       # the gravedigger's: what he could not sell he lives under. Its roof is of coffin lids
    h=House(name,seed,bent(W,he+rise_,.05,.42,seed,'x',D,he)); m=h.w; r=RNG(seed); x0=-W/2; du=W*.64
    footing(m,(x0,0,0),(1,0,0),W,.40,seed,skip=[(du-.5,du+.5)]); boards(m,(x0,.20,0),(1,0,0),W,he-.1,seed+1,open_=[(du-.5,-1,du+.5,1.40)],gaps=.25); top=lambda u:he+rise_*max(0,1-abs(u-D/2)/(D/2))-.15; [boards(m,(x,.1,z),(0,0,q),D,he+rise_,seed+4,top=top) for x,z,q in((W/2,0,-1),(x0,-D,1))]
    door(m,(x0,0,0),(1,0,0),du,.86,1.42,seed+5); window(m,(x0,0,0),(1,0,0),W*.25,.98,.62,.50,seed+6,True,(1,2)); [timber(m,(x0+u,0,.05),(x0+u+r.normal(0,.04),he,.05),.17,.13,(0,0,1),.7,r=r) for u in(.08,W*.45,W-.08)]; timber(m,(x0-.1,he-.02,.06),(-x0+.1,he-.06,.06),.19,.15,(0,0,1),1.1,r=r,seg=5)
    for i,(u,t) in enumerate(((.45,-10),(.80,-5),(1.15,4),(6.95,8),(7.5,-7))): timber(m,(x0+u,.0,.42),(x0+u+np.sin(np.radians(t))*1.2,1.28,.12),.045,.045,(0,0,1),1.8,r=r,seg=1); brick(m,(x0+u-.01*t,.13,.42),(.095,.15,.02),(-12,0,-t),'iron',1.3+.3*(i%2)); brick(m,(x0+u+np.sin(np.radians(t))*1.2,1.30,.12),(.09,.02,.022),(0,0,-t),'wood',2.)      # his spades, one for each depth
    k=rise_/(D/2); S=Slope((x0-.36,he-.36*k*.62,.36),(-x0+.36,he-.36*k*.62,.36),(x0-.28,he+rise_,-D/2),(-x0+.28,he+rise_,-D/2)); deck(h.r,S,None,bias=-2.); L_=[(-.20,-.62),(.20,-.62),(.33,.28),(.17,.62),(-.17,.62),(-.33,.28)]; du_=unit(S.e1-S.e0); dv=unit(S.r0-S.e0); V=[];F=[];R=[];B=[]
    for j in range(3):
        u=-.15-.30*(j%2)
        while u<S.L:
            s=r.uniform(.94,1.10); c=S((u+.33)/S.L,(j+.52)/3.05,.07+.02*r.random()+.03*(2-j)); u+=.655; th=np.radians(r.normal(0,4)+(r.uniform(-20,20) if r.random()<.12 else 0)); flip=-1 if (j+int(u*3))%2 else 1; x=du_*np.cos(th)+dv*np.sin(th); y=dv*np.cos(th)-du_*np.sin(th); P=[c+x*a*s+y*b*s*flip*1.08 for a,b in L_]; n=len(V); V+=P+[p-S.n*.07 for p in P]; bi=r.choice((-.5,0,.45,.9)); ra=r.choice(('wood','bark','wood','rust')); F+=[[n,n+i,n+i+1] for i in range(1,5)]; B+=[bi]*4; R+=[ra]*4
            for i in range(6): e=(i+1)%6; F+=[[n+i,n+e,n+e+6],[n+i,n+e+6,n+i+6]]; B+=[bi-1.1]*2; R+=[ra]*2
            if r.random()<.7: m_=c+S.n*.03; q=len(V); [V.extend([m_+x*a+y*b*flip for a,b in Q]) for Q in(((-.022,-.42),(.022,-.42),(.022,.40),(-.022,.40)),((-.15,.10*1),(.15,.10),(.15,.15),(-.15,.15)))]; F+=[[q,q+1,q+2],[q,q+2,q+3],[q+4,q+5,q+6],[q+4,q+6,q+7]]; B+=[1.1]*4; R+=['iron']*4
    raw(h.r,V,F,R,B,S.n+A((0,0,.25))); h.r.add(tube([(x,he+rise_+.06,-D/2) for x in np.linspace(x0-.3,-x0+.3,9)],[.11]*9,5),'bark',bias=.9); h.smoke.append(chimney(h.r,(-2.5,he+rise_*.35,-D*.34),1.9,seed+80,lean=(-.14,0)))
    h.body(x0+.1,-D+.1,-x0-.1,-.1,0,he-.1); h.attic((x0+.1,-D+.05,-x0-.1,-.05,he-.1),(x0+.1,-x0-.1,-D/2,he+rise_-.14)); h.solid(x0-.2,-D-.2,-x0+.2,.27); h.lamp(x0+W*.25,1.,.9,2.4); return h
CRYPT=dict(gr_crypt_l=lambda n:vaulted(n,4.6,7.4,1.95,2.1,2601,3.,.16,'bones',lean=-.02),gr_crypt_r=lambda n:vaulted(n,4.6,7.2,1.95,2.0,2631,-6.5,.44,'shut',lean=-.01,hole=(.10,.42)),gr_crypt_m=porch,gr_hut=lidhut)
HOMES.update(CRYPT)
# ---------------------------------------------------------------------------------------------------------------- the chapel, the wall of bowls, the gate
def east(name='gr_east',W=7.2,seed=2801):        # the great window over the altar: its tracery has fallen out but for a few ribs, and the night stands in it
    s=Stretch(name,W,5.0,seed,.02,.12,.0,.12); m=s.m; r=s.r; c=W/2; w=2.05; y0=1.55; sp=2.7; e=noise(seed+5,1.6); gab=lambda u:min(5.55-.62*abs(u-c)**1.15,(2.2+.55*u+.25*e([u*3,0,0])) if u<1.3 else 9,(3.0+.9*(W-u)+.25*e([u*3,1,0])) if u>W-1.6 else 9)
    hole=lambda u,y:abs(u-c)<w and y0<y<sp+rise((u-c)/w,1.95); ashlar(m,0,W,0,gab,seed+1,skip=hole,tone=.05,moss=.05,high=5.6); ashlar(m,0,W,0,lambda u:.42,seed+2,z=.12,tone=.1,moss=.12,big=1.2,deep=.16,back=False); ring(m,c,w,sp,1.98,seed+3,keep=lambda t:not .18<t<.42,z=.10,tone=1.45); ring(m,c,w+.30,sp+.05,2.2,seed+4,keep=lambda t:t<-.25 or t>.66,z=.04,tone=.7)
    brick(m,(c,y0-.03,.12),(w+.22,.07,.24),(0,0,.8),'statue',1.3)
    for x,h,l in ((-1.02,1.75,.0),(0.,.62,.06),(1.0,2.10,-.02)): m.add(tube([(c+x,y0,-.05),(c+x+l,y0+h*.5,-.05),(c+x+l*2,y0+h,-.05)],[.085,.075,.07],6),'statue',bias=1.0)       # what is left of its ribs
    arc=lambda cx,w_,h_,y,T,d=.055:m.add(tube([(cx+w_*t,y+rise(t,h_),-.05) for t in T],[d]*len(T),5),'statue',bias=1.1); arc(c-1.52,.50,.62,y0+1.72,np.linspace(-1,1,7)); arc(c-.50,.52,.64,y0+1.72,np.linspace(-1,-.1,5)); arc(c+1.50,.50,.62,y0+2.0,np.linspace(-1,1,7)); m.add(tube([(c-.98+.46*np.cos(t),sp+.72+.46*np.sin(t),-.05) for t in np.linspace(-.6,3.6,9)],[.05]*9,5),'statue',bias=1.)
    for x,y,t in ((-1.72,y0+.55,0),(-1.30,y0+1.3,1),(1.40,y0+.7,0),(1.68,y0+1.55,2)): raw(m,[(c+x-.17,y-.3,-.07),(c+x+.15,y-.34,-.07),(c+x+.10,y+.25,-.07),(c+x-.14,y+.34,-.07)],[[0,1,2],[0,2,3]],('glassb','plumcloth','orange')[t],1.1,(0,0,1))      # some of its glass
    for q,h in ((.35,3.0),(W-.40,2.5)): ashlar(m,q-.32,q+.32,0,lambda u:h,seed+40+int(q*9),z=.36,tone=.15,deep=.34,big=1.05); [raw(m,[(q+k*.31,0,.34),(q+k*.31,0,0),(q+k*.31,h-.1,0),(q+k*.31,h-.1,.34)],[[0,1,2],[0,2,3]],'wall',-.5,(k,0,0)) for k in(1,-1)]
    leaves(m,2811,(W-1.1,.2,.10),6,26,(-.15,1),(0,0,1),.10,.12,high=3.6,wide=.55); q=Model('q'); q.skinned=False; q.fit=lambda v,_=None:m.fit(A(v,float)+(1.15,0,.14)); heap(q,2813,(.95,.40),.42,10,1); join(m,q); return s
def quire(name,seed,W,right):           # to both sides of it: a wall with seats in it, and who sat there is still named
    s=Stretch(name,W,3.0,seed,.03*(1 if right else -1),.16,.0,.10); m=s.m; r=s.r; e=noise(seed+5,1.5); top=lambda u:(2.9-.38*(u if right else W-u)+.28*e([u*1.7,0,0])); n=3; C=[W*(i+.5)/n for i in range(n)]; top_=top; top=lambda u:max(top_(u),2.02+.10*e([u*2,3,0])); seat=lambda u,y:any(abs(u-c)<.56 and .48<y<1.28+rise((u-c)/.56,.50) for c in C)
    ashlar(m,0,W,0,top,seed+1,skip=seat,tone=-.05,moss=.08,high=3.2); ashlar(m,0,W,0,lambda u:.44,seed+2,z=.12,tone=.1,moss=.10,big=1.1,deep=.20,back=False)
    for i,c in enumerate(C): raw(m,[(c-.62,.4,-.16),(c+.62,.4,-.16),(c+.62,1.9,-.16),(c-.62,1.9,-.16)],[[0,1,2],[0,2,3]],'ink',1.3,(0,0,1)); ring(m,c,.58,1.25,.52,seed+20+i,keep=(lambda t:True) if (i+right)%3 else (lambda t:t<.2),z=.08); brick(m,(c,.47,.05),(.60,.055,.22),(0,0,r.uniform(-3,3)),'statue',1.1); i!=1 and bowl(m,(c+r.uniform(-.2,.2),.54,.06),.14,r,i==2)
    scratched(m,C[1]-.25,1.15,seed+70,z=-.12); return s
def nave(name,L,seed,tall):             # the long walls of the chapel, seen from their ends: hewn, with what is left of the shafts that carried the vault
    m=cloisters.along(name,L,seed,tall); r=RNG(seed+9); z=-L/2+r.uniform(.7,1.1)
    while z<L/2-.3:
        H=tall+r.uniform(-.15,.75); x=r.normal(0,.03); m.add(tube([(x,0,z),(x,.16,z),(x,.20,z)],[.34,.34,.27],8),'statue',bias=.6); l=r.normal(0,.06); m.add(tube([(x,.18,z),(x+l*.5,H*.6,z),(x+l,H,z)],[.235,.215,.20],8),'statue',bias=.75); m.add(ell((x+l,H,z),(.20,.05,.20),(0,0,r.uniform(-14,14)),nu=8,nv=3),'dust',bias=1.3); z+=r.uniform(2.0,2.7)
    return m
def bowls_wall(name,W,seed,gap=None):   # for the ashes of those for whom there was no more earth: a niche for each, before each a bowl. The bowls are clean
    s=Stretch(name,W,1.85,seed,.02,.14,.02,.08); m=s.m; r=s.r; e=noise(seed+5,1.4); f=breach(W,1.85,*gap,seed+6,.5,1.5) if gap else (lambda u:1.85); top=lambda u:min(f(u),1.85+.10*e([u*1.5,0,0])); n=int(W/.62); C=[(W*(i+.5)/n+r.normal(0,.02),y) for y in(.34,.98) for i in range(n) if top(W*(i+.5)/n)>y+.55]
    skip=lambda u,y:any(abs(u-a)<.20 and b<y<b+.44 for a,b in C); ashlar(m,0,W,0,top,seed+1,skip=skip,tone=.0,moss=.08,big=.82,high=1.95)
    for a,b in C:
        raw(m,[(a-.21,b-.02,.005),(a+.21,b-.02,.005),(a+.21,b+.40,.005),(a-.21,b+.40,.005)],[[0,1,2],[0,2,3]],'ink',1.4,(0,0,1)); [brick(m,(a+k*.205,b+.19,.045),(.045,.20,.05),(0,0,r.uniform(-4,4)),'statue',.75+r.uniform(-.3,.3)) for k in(1,-1)]; [brick(m,(a+k*.11,b+.44,.045),(.135,.045,.05),(0,0,-k*28),'dust',1.2) for k in(1,-1)]; brick(m,(a,b-.03,.06),(.25,.035,.09),(0,0,r.uniform(-3,3)),'statue',1.1); q=r.random()
        if q<.62: bowl(m,(a,b+.02,.03),.115,r,q<.12)
        elif q<.74: m.add(ell((a,b+.14,.0),(.10,.11,.09),nu=7,nv=5),'bone',bias=-.5)
        elif q<.86: m.add(tube([(a,b,.0),(a,b+.10,0)],[.05,.04],5),'wax',bias=.4)
    for _ in range(int(W*.5)): brick(m,(r.uniform(.2,W-.2),.04,r.uniform(.25,.42)),(.09,.045,.06),(0,r.uniform(0,90),8),r.choice(PALE),.4)
    if gap: c=(gap[0]+gap[1])/2; q=Model('q'); q.skinned=False; q.fit=lambda v,_=None:m.fit(A(v,float)+(c,0,-.02)); heap(q,seed+7,((gap[1]-gap[0])*.6,.34),.42,10,0); join(m,q)
    return s
def gate(m):                            # the way to the Cloister: two towers that have moved apart, the arch between them held by nothing but habit. 9 m wide, the opening 5 m
    r=RNG(2901); w=2.55; y0=2.25; h=1.75
    for q,H,t in ((-1,5.3,2.2),(1,4.2,-3.4)):
        k=Model('q'); k.skinned=False; M=rz(t); k.fit=lambda v,_=None:A(v,float)@M.T+(q*3.55,0,0); e=noise(2903+q,1.3); top=lambda u:H+.30*e([u*1.8,0,0])-(.9 if q>0 and u>.3 else 0); win=lambda u,y:abs(u+.02)<.20 and 2.5<y<3.35; ashlar(k,-.98,.98,0,top,2905+q,z=.10,skip=win,tone=.02,moss=.07,big=1.12,high=H+.3); ashlar(k,-1.08,1.08,0,lambda u:.60,2907+q,z=.26,tone=.1,moss=.14,big=1.35,deep=.18,back=False); raw(k,[(-.26,2.4,-.05),(.26,2.4,-.05),(.26,3.45,-.05),(-.26,3.45,-.05)],[[0,1,2],[0,2,3]],'fire' if q<0 else 'ink',.1 if q<0 else 1.2,(0,0,1)); brick(k,(0,2.44,.16),(.32,.05,.12),(0,0,3),'statue',1.2); ring(k,0,.24,3.25,.28,2909+q,z=.16)
        [raw(k,[(s*.98,0,.08),(s*.98,0,-.9),(s*.98,H-.4,-.9),(s*.98,H-.4,.08)],[[0,1,2],[0,2,3]],'wall',-.6 if s*q<0 else -.2,(s,0,0)) for s in(1,-1)]; brick(k,(0,1.35,.17),(.30,.05,.16),(0,0,-4),'dust',1.); bowl(k,(0,1.40,.20),.15,r); leaves(k,2911+q,(q*.5,.1,.20),5,24,(-.1*q,1),(0,0,1),.10,.13,high=H-.9,wide=.55); join(m,k)
    wall_=lambda u:y0+h+1.15-.10*abs(u)-(.75 if .9<u<2.2 else 0)+.1*np.sin(u*4); k=Model('q'); k.skinned=False; k.fit=lambda v,_=None:A(v,float)+np.stack([0*A(v)[:,0],-.07*(A(v)[:,0]+1),0*A(v)[:,0]],1); ashlar(k,-w-.25,w+.25,y0-.1,wall_,2921,skip=lambda u,y:abs(u)<w and y<y0+rise(u/w,h)+.12,tone=-.05,moss=.06,high=5.3); ring(k,0,w,y0,h,2923,z=.16,tone=1.5); ring(k,0,w-.10,y0-.05,h-.12,2925,keep=lambda t:abs(t)>.25,z=-.10,tone=.6)
    brick(k,(0,y0+h+.62,.14),(.36,.05,.14),(0,0,-3),'statue',1.3); bowl(k,(0,y0+h+.66,.16),.20,r); join(m,k)       # a bowl over the door: whoever comes in hungry goes out hungry
    raw(m,[(-w-.1,0,-1.0),(w+.1,0,-1.0),(w+.1,y0+h-.1,-1.0),(-w-.1,y0+h-.1,-1.0)],[[0,1,2],[0,2,3]],'ink',.9,(0,0,1))
    for x in np.arange(-2.2,2.3,.44): L=(1.25+.35*np.sin(x*3))*(1 if x<1 else .55); m.add(tube([(x,y0+rise(x/w,h)-.02,-.45),(x+.02,y0+rise(x/w,h)-L,-.45)],[.035,.03],4),'iron',bias=1.3); brick(m,(x+.02,y0+rise(x/w,h)-L-.08,-.45),(.025,.10,.025),(0,45,0),'iron',2.)
    [timber(m,(-2.1,y,-.42),(1.0,y-.08,-.42),.06,.05,(0,0,1),.6,'iron',r=r) for y in(3.15,2.75)]
# ---------------------------------------------------------------------------------------------------------------- what else there is
def spire(m,v=0):                       # a yew that was clipped once, and then no more: a flame of dark green out of line
    r=RNG(2551+v); H=(3.9,3.2)[v]; l=(.07,-.11)[v]; X=lambda y:l*y+.07*np.sin(y*2.1+v); m.add(tube([(0,-.1,0),(X(.8),.8,0)],[.13,.10],6),'bark',bias=.2); P=[(.35,.30),(.8,.52),(1.5,.56),(H*.62,.44),(H*.82,.26),(H,.02)]; m.add(tube([(X(y),y,0) for y,_ in P],[w for _,w in P],8),'moss',bias=-1.7); V=[];F=[];B=[]
    for _ in range(105):
        y=.45+(H-.5)*r.random()**1.15; w=np.interp(y,[a for a,_ in P],[b for _,b in P]); a=r.uniform(-.35,PI+.35); o=A((np.cos(a),0,np.sin(a))); c=A((X(y),y,0))+o*w*r.uniform(.85,1.05); up=A((o[0]*.35+r.normal(0,.12),1,o[2]*.35))*r.uniform(.22,.44); s=A((-o[2],0,o[0]))*r.uniform(.07,.12); k=len(V); V+=[c-s,c+s,c+up]; F.append([k,k+1,k+2]); B.append(r.choice((-1.3,-.7,-.1,.5))+.3*(o[0]<-.2))
    raw(m,V,F,'moss',B,(0,.3,1))
def heap_(m,seed): heap(m,seed,(.95,.55),.38,0,0); r=RNG(seed+1); [pebble(m,(r.normal(0,.42),r.uniform(.05,.30),r.normal(0,.24)),r.uniform(.10,.19),r) for _ in range(11)]
def pit(m):                             # dug up again, or open from below: nobody has looked closely. Earth on one side, two planks, and at its edge a bowl that is being used
    r=RNG(2711); raw(m,[(.66*np.sin(t)*(1+.12*np.sin(t*5)),.02,1.28*np.cos(t)) for t in np.linspace(0,2*PI,14,endpoint=False)]+[(0,.02,0)],[[14,i,(i+1)%14] for i in range(14)],'earth',-1.9,(0,1,0)); [m.add(ell((.95+r.normal(0,.10),.02,z),(r.uniform(.26,.40),r.uniform(.12,.20),r.uniform(.28,.42)),(0,r.uniform(0,90),0),nu=8,nv=4),'earth',bias=r.uniform(-.1,1.)) for z in(-.8,-.25,.35,.85)]; [pebble(m,(.75*np.sin(t),.03,1.35*np.cos(t)),r.uniform(.06,.12),r,('earth','stone','earth'),r.uniform(-.2,1.)) for t in r.uniform(0,6.28,10)]
    timber(m,(-.95,.03,-.9),(-.78,.04,1.0),.15,.04,(0,1,0),1.2,r=r,seg=2); bowl(m,(-.74,.02,-1.25),.13,r); spoonlet(m,(-.50,.02,-1.22),20)
def ledger(m,v=0):                      # a stone in the floor, over somebody: worn by feet, askew, and grass has found its rim
    r=RNG(2771+v); w,l=((.46,.98),(.52,.86),(.40,.92))[v]; P=[(x*w+r.normal(0,.02),z*l+r.normal(0,.02)) for x,z in((-1,-1),(.1,-1.02),(1,-.98),(1.02,.2),(1,1),(-.2,1.02),(-.98,.98))]; t=r.uniform(-.006,.006,2); y=lambda x,z:.021+t[0]*x+t[1]*z; n=len(P); ra=('statue','dust','statue')[v]; split=v==1
    raw(m,[(0,y(0,0),0)]+[(x,y(x,z),z) for x,z in P],[[0,i+1,(i+1)%n+1] for i in range(n)],ra,[-.55-.3*(split and i<2) for i in range(n)],(0,1,0)); raw(m,[q for x,z in P for q in((x,y(x,z),z),(x,-.03,z))],[f for i in range(n) for f in([2*i,2*((i+1)%n),2*((i+1)%n)+1],[2*i,2*((i+1)%n)+1,2*i+1])],ra,-.9,(0,.2,1)); q=lambda x,z,a,b,e=0:brick(m,(x,y(x,z)+.004,z),(a,.004,b),(0,e,0),'ink',1.6)
    for k in range(7): a=PI*k/6; b=PI*(k+1)/6; k<6 and q(.17*np.cos((a+b)/2),-.38*l+.17*np.sin((a+b)/2),.046,.013,90-np.degrees((a+b)/2))      # a bowl
    q(0,-.38*l,.20,.014); [q(r.normal(0,.03),.05*l+.15*i,w*r.uniform(.35,.62),.013,r.normal(0,3)) for i in range(4)]; split and q(.08,.30,.5,.012,24)
    for _ in range(12): i=int(r.integers(n)); u=r.random(); x,z=(A(P[i])*(1-u)+A(P[(i+1)%n])*u)*1.03; raw(m,[(x-.05,0,z),(x+.05,0,z),(x+r.normal(0,.05),r.uniform(.09,.19),z)],[[0,1,2]],'moss',r.uniform(-.3,1.1),(0,.5,1))
# (what lies in a place where one fights is flatter than 3 cm: a warning on the floor is drawn over it)
def spread(m,v=0):                      # a cloth on the grass, bowls round it, and where they sat the grass has not got up again. They have eaten nothing: there was nothing
    r=RNG(2721+v); g=noise(2722+v,1.1); L,D=((2.5,.72),(1.5,.66))[v]; n=14; U=np.linspace(-L,L,n); Z=(-D,-D*.35,D*.35,D); P=A([[(x+.10*g([z*3,x,0]),.014+.012*min(1,abs(g([x*2,z*2,0]))),z+.10*g([x*1.2,z,4])+r.normal(0,.05)*(abs(z)==D)) for x in U] for z in Z]); V,F,C=cells(P); raw(m,V,F,'sack',[-1.45+.42*g([i*1.7,j*.35,0]) for j,i in C],(0,1,0))
    for i in range((6,4)[v]): x=-L+2*L*(i+.5)/(6,4)[v]+r.normal(0,.06); z=D*.62*(1 if i%2 else -1); bowl(m,(x,.05,z),r.uniform(.14,.17),r,i==3); spoonlet(m,(x+.20,.06,z-.05),r.uniform(20,110))
    m.add(tube([(.1,.04,0),(.12,.16,0)],[.055,.042],6),'wax',bias=.5); m.add(tube([(-.35,.04,.05),(-.36,.10,.05)],[.055,.045],6),'wax',bias=.1)
def remains(m,v=0):                     # somebody who has not got up again, and why should they: the bowl beside them is empty
    r=RNG(2731+v); m.add(ell((-.30,.10,-.06),(.135,.125,.15),(0,30,10),nu=9,nv=6),'bone',bias=-.1); [brick(m,(-.30+q*.05,.11,.085),(.028,.03,.01),(0,20,0),'ink',2) for q in(1,-1)]
    for k in range(5): x=.02+.10*k; m.add(tube([(x,.03,-.20),(x+.03,.15-.015*k,-.02),(x-.01,.03,.18)],[.014,.018,.010],4),'bone',bias=r.uniform(-.8,.3))
    for a,b in (((.55,.04,-.10),(.92,.04,-.30)),((.58,.04,.10),(.98,.04,.22)),((-.05,.04,.34),(.26,.04,.46))): m.add(tube([a,b],[.032,.026],5),'bone',bias=r.uniform(-.7,.2))
    bowl(m,(-.50,.02,.36),.14,r,v==1)
def lamp(m):                            # a bough, cut to length, a lantern hung into its fork
    r=RNG(2751); m.add(tube([(0,-.05,0),(-.05,.55,.01),(.04,1.15,0),(-.01,1.72,0)],[.058,.050,.044,.036],6),'bark',bias=1.1); m.add(tube([(.03,1.30,0),(.20,1.70,.02),(.42,1.84,.03),(.50,1.78,.03)],[.034,.030,.024,.012],5),'bark',bias=1.4); m.add(tube([(.42,1.83,.03),(.42,1.62,.03)],[.010,.010],3),'iron',bias=1.6); c=A((.42,1.42,.03)); brick(m,c+(0,.18,0),(.12,.03,.12),(4,12,3),'iron',2.); brick(m,c+(0,.24,0),(.07,.04,.07),(4,12,3),'iron',1.7); brick(m,c+(0,-.17,0),(.11,.025,.11),(4,12,3),'iron',2.); brick(m,c,(.075,.14,.075),(0,12,3),'fire',2.2); [brick(m,c+(a*.10,0,b*.10),(.014,.16,.014),(0,0,0),'iron',1.6) for a in(1,-1) for b in(1,-1)]
    [pebble(m,(.16*np.cos(a),.03,.14*np.sin(a)),.09,r) for a in(.2,1.7,3.0,4.6)]
def lid_open(m):                        # a coffin that is empty but for a spoon: its lid lies beside it
    r=RNG(2761); P=[(-.25,-.95),(.26,-.93),(.40,.40),(.22,.95),(-.20,.96),(-.40,.44)]; n=6; V=[(x,y,z) for y in(.05,.42) for x,z in P]+[(x*.84,.42,z*.92) for x,z in P]+[(x*.80,.10,z*.90) for x,z in P]; F=[];B=[]
    for i in range(n): j=(i+1)%n; F+=[[i,j,j+6],[i,j+6,i+6],[i+6,j+6,j+12],[i+6,j+12,i+12]]; B+=[.5+.2*(i%2)]*2+[1.6]*2
    raw(m,V,F[:],'wood',B,None); V_=A(V); raw(m,V_[18:24],[[0,i,i+1] for i in range(1,5)],'ink',.9,(0,1,0)); [raw(m,[V_[12+i],V_[12+(i+1)%n],V_[18+(i+1)%n],V_[18+i]],[[0,1,2],[0,2,3]],'bark',-.9,None) for i in range(n)]; spoonlet(m,(-.06,.13,.1),70); R=rot((0,16,0)); raw(m,[R@A((x*1.02+.50,.08+.34*(x<0)*1.,z)) for x,z in P],[[0,i,i+1] for i in range(1,5)],'wood',1.1,(0,1,.2))
MESHES=dict(
 gr_field_a=lambda:field('gr_field_a',4.5,3001,1.15,stones_=((1.2,.78,.26,9,'round'),(3.3,.62,.24,-7,'gable'))),gr_field_b=lambda:field('gr_field_b',4.5,3011,1.10,gap=(1.9,3.2),lean=-.03),gr_field_c=lambda:field('gr_field_c',4.5,3021,1.28,niches=(1.3,2.9),lean=.04),
 gr_field_d=lambda:field('gr_field_d',2.25,3031,1.18,stones_=((1.3,.70,.25,-10,'square'),),foot=0),gr_field_f=lambda:field('gr_field_f',6.75,3051,1.20,gap=(4.6,5.9),stones_=((1.0,.90,.28,6,'neck'),(2.1,.66,.25,-12,'round'),(3.2,.74,.26,5,'broken')),sag=.24),
 gr_knee=lambda:knee('gr_knee',4.5,3101),gr_knee_c=lambda:knee('gr_knee_c',2.25,3121,.58,.2),
 gr_row=lambda:row('gr_row',4.5,3131),gr_row_c=lambda:row('gr_row_c',2.25,3151,.9),
 gr_nave=lambda:nave('gr_nave',6.,3201,1.15),gr_nave_b=lambda:nave('gr_nave_b',8.,3211,1.05),gr_nave_c=lambda:nave('gr_nave_c',5.,3221,.85),gr_nave_d=lambda:nave('gr_nave_d',3.,3231,.8),
 gr_east=east,gr_quire=lambda:quire('gr_quire',2831,5.3,False),gr_quire_b=lambda:quire('gr_quire_b',2841,5.3,True),
 gr_bowls=lambda:bowls_wall('gr_bowls',5.6,2861),gr_bowls_b=lambda:bowls_wall('gr_bowls_b',5.4,2871,(2.2,3.9)),gr_bowls_c=lambda:bowls_wall('gr_bowls_c',4.4,2881))
ROUND=('round','gable','square','neck')
THINGS=dict(**{f'gr_stone_{k}{"ab"[j]}':small(v,2001+10*k+j,(.27,.25,.28,.24)[k]*(1,(1.05,1.05,.84,1.05)[k])[j],(.68,.60,.72,.58)[k]*(1,.86)[j],((-6,0,(4,-7,3,9)[k]),(-11,4,(-9,6,-12,-4)[k]))[j],(('bowl','cup'),('names','bowl'),('names',None),('cup','bowl'))[k][j],j==0) for k,v in enumerate(ROUND) for j in(0,1)},**{f'gr_crack_{k}':small(v,2001+10*k,(.27,.25,.28,.24)[k],(.68,.60,.72,.58)[k],(-6,0,(4,-7,3,9)[k]),'crack') for k,v in enumerate(ROUND)},
 gr_spoon=spoon,gr_spoon_b=lambda m:spoon(m,1),gr_spoon_c=lambda m:spoon(m,2),gr_sticks=sticks,gr_sticks_b=lambda m:sticks(m,1),gr_wire=wire,gr_kerb=kerbed,gr_rail=railed,gr_fresh=fresh,gr_broke=broke,**{f'gr_tall_{"abcd"[v]}':(lambda m,v=v:tall(m,v)) for v in range(4)},
 **{f'gr_tomb_{"abcd"[v]}':(lambda m,v=v:tomb_(m,v)) for v in range(4)},**{f'gr_angel_{"abcde"[v]}':(lambda m,v=v:angel(m,v)) for v in range(5)},gr_yew=yew,gr_yew_b=lambda m:yew(m,1),gr_yew_bowls=lambda m:yew(m,2),gr_scrub=scrub,gr_scrub_b=lambda m:scrub(m,1),gr_spire=spire,gr_spire_b=lambda m:spire(m,1),
 gr_heap=lambda m:heap_(m,3301),gr_pit=pit,gr_spread=spread,gr_spread_b=lambda m:spread(m,1),gr_bones=remains,gr_bones_b=lambda m:remains(m,1),gr_ledger=ledger,gr_ledger_b=lambda m:ledger(m,1),gr_ledger_c=lambda m:ledger(m,2),gr_lamp=lamp,gr_coffin=lid_open,gr_cart=crooked(props.cart,3401,.04,.04,5.),gr_gate=gate)
TURNED=('gr_tomb','gr_scrub','gr_spire','gr_yew','gr_heap','gr_bones','gr_lamp','gr_coffin','gr_cart','gr_pit','gr_spread')      # those that may stand any way round: nothing of them is left out
# ---------------------------------------------------------------------------------------------------------------- round the ground
WIDE=dict(gr_field_a=4.5,gr_field_b=4.5,gr_field_c=4.5,gr_field_d=2.25,gr_field_f=6.75,gr_knee=4.5,gr_knee_c=2.25,gr_row=4.5,gr_row_c=2.25,gr_bowls=5.6,gr_bowls_b=5.4,gr_bowls_c=4.4,**CL)
GATE=(170.,15.)                         # the nearer to it, the more of what stands round is hewn, and fallen
class Round(edges.Pieces):
    seed=53; wide=WIDE; much=dict(CM,gr_field_b=.7,gr_field_c=.7); apart=13; again=('cl_bones',); beside=.30; reach=1.15; heaps=(.62,2.6)
    def __init__(s,what): s.what=what
    def moved(s,k,p,m): return p+m*.12 if k=='gr_field_d' else p      # (stones lean against it)
    def near(s,c): return max(0.,1-np.hypot(c[0]-GATE[0],c[1]-GATE[1])/95)
    def north(s,r,c,m,L,solid,here):
        k=s.what(*(c+m*1.3)); pale=r.random()<1.25*s.near(c)
        if k=='graves': return []
        if np.hypot(c[0]-184,c[1]-76)<13: return ['cl_bones'] if L>5 else ['cl_wall_d','cl_wall_e']      # (the vault: who had no grave of their own)
        if k=='ruin' and abs(m[0])>.35: return ['cl_free_a','cl_free_b','cl_free_e','cl_free_c','cl_wall_d','cl_wall_f']      # (a walk with a roof stands across the picture, or one sees what it is made of)
        if k=='ruin': return ['cl_arc_b','cl_arc_c','cl_arc_d','cl_arc_e','cl_wall_a','cl_wall_b'] if solid(c,m,5.6) else ['cl_wall_b','cl_wall_d','cl_wall_e','cl_wall_f'] if solid(c,m,2.6) else ['cl_low','cl_low_c']
        if r.random()<.16: return []
        return ['cl_wall_a','cl_wall_b','cl_wall_d','cl_wall_f','cl_low_c'] if pale and solid(c,m,3.) else ['gr_field_a','gr_field_b','gr_field_c','gr_field_d','gr_field_f'] if solid(c,m,1.6) else ['gr_knee','gr_knee_c']
    def side(s,kind,m,c):
        k=s.what(*(c+m*1.3)); hewn=k=='ruin' or s.near(c)>.45
        if k=='graves': return []
        return (['cl_low','cl_low_c'] if hewn else ['gr_knee','gr_knee_c']) if kind=='south' else ['cl_along','cl_along_c'] if hewn else ['gr_row','gr_row_c']
    def heap(s,r,v,x,z):
        q=round(float(np.clip(v/.62,.7,1.15)),2); k='cl_heap' if s.what(x,z)=='ruin' or s.near((x,z))>.45 else ('gr_heap','gr_scrub','gr_heap')[int(r.integers(3))]; return k,int(r.integers(360)) if k[:2]=='gr' else int(r.integers(-30,31)),q,round(q*r.uniform(.85,1.2),2),q
LAID=('gr_field','gr_knee','gr_row','gr_bowls','gr_nave','gr_east','gr_quire','cl_arc_','cl_wall','cl_low','cl_along','cl_free','cl_bones')
def lay(at,rect,put,what,doors=()):
    """what(x,z): of which kind what is solid there is"""
    houses=[(64.6,44.5,79.4,53.3),(36.6,16.5,46.4,23.4),(116.6,87.5,135.4,90.3)]; edges.lay(Round(what),at,rect,put,houses,doors)
    put('gr_east',126,89.45,0); put('gr_quire',119.75,89.66,0); put('gr_quire_b',132.25,89.66,0)
def standing(x0,z0,x1,z1,t,seed=0):      # a wall that stands free: (mesh, x, z, yaw, sx, sy, sz, height) ...
    x0,x1=sorted((x0,x1)) if z0==z1 else (x0,x1); z0,z1=sorted((z0,z1)) if x0==x1 else (z0,z1); L=abs(x1-x0)+abs(z1-z0); r=RNG(int(x0*7+z0*13+x1)+seed); out=[]; u=0.; up=x0==x1
    if up and x0 in(118,134): return [({6:'gr_nave',8:'gr_nave_b',5:'gr_nave_c',3:'gr_nave_d'}[round(L)],x0,(z0+z1)/2,0,1,1,1,0)]
    hewn=x0>150 or z0==106; of=(['cl_along','cl_along_c'] if hewn else ['gr_row','gr_row_c']) if up else ['gr_bowls','gr_bowls_b','gr_bowls_c'] if z0==113 else ['cl_wall_a','cl_wall_b','cl_wall_d','cl_wall_e'] if z0==15 else ['cl_low','cl_low_c'] if hewn else ['gr_field_a','gr_field_b','gr_field_c','gr_field_f','gr_field_d']
    names,s=dealt(L,of,r,[],WIDE,CM)
    for k in names:
        w=WIDE[k]*s
        out.append((k,x0,z0+u+w/2,180*int(r.integers(2)),round(min(1.4,t/.74),2),r.uniform(.9,1.1),round(s*1.02,3),0) if up else (k,x0+u+w/2,z0+t/2-.24,0,round(s*1.01,3),r.uniform(.93,1.08),1,0)); u+=w
    return out
# ---------------------------------------------------------------------------------------------------------------- what the old things are made of here
HOUSES=[('gr_crypt_m',72,50.82,0,1),('gr_crypt_l',67.5,52.43,0,1),('gr_crypt_r',76.24,52.45,0,1),('gr_hut',41.5,22.72,0,1)]
# (a list: which of them, the part of the map decides. So no two parts are alike, and no picture has more sorts of them in it than before: each sort is a draw call)
S4=lambda k:[f'gr_stone_{k}a',f'gr_stone_{k}b']
SWAP=dict(grave_s0=S4(0),grave_s1=S4(1)[::-1],grave_s2=S4(2),grave_s3=S4(3)[::-1],grave_wire=['gr_wire'],grave_kerb=['gr_kerb'],grave_fence=['gr_rail'],grave_fresh=['gr_fresh'],grave_broken=['gr_broke'],grave_cross=['gr_sticks','gr_spoon_b','gr_sticks_b','gr_spoon'],
 grave0=['gr_tall_b','gr_tall_c','gr_tall_a','gr_tall_d'],grave1=['gr_tall_a','gr_tall_a','gr_tall_d','gr_tall_b'],grave2=['gr_tall_c','gr_tall_d','gr_tall_b','gr_tall_c'],tree=['gr_yew','gr_yew_b'],tree_b=['gr_yew_b','gr_yew'],cypress=['gr_spire','gr_spire_b'],cypress_b=['gr_spire','gr_spire_b'],thorn_a=['gr_scrub','gr_scrub_b'],thorn_b=['gr_scrub','gr_scrub_b'],thorn_c=['gr_scrub','gr_scrub_b'],thorn_low=['gr_scrub','gr_scrub_b'],
 column=['cl_pillar_a','cl_pillar_b','cl_pillar_a'],lantern=['gr_lamp'],brazier=['sc_brazier'],coffin=['sc_coffin'],coffin_open=['gr_coffin'],cart=['gr_cart'],trough=['oh_trough'],drum=['cl_scree'],stones=['cl_scree'],bones=['gr_bones','gr_bones_b'],offering=[''],bowls_tied=['oh_bowls'],wall_stub=['cl_footing'],fallen_cross=['cl_arch_down_b'],angel_down=['cl_arch_down'],pylon=['cl_pylon'],gatehouse_front=['gr_gate'])
ANGELS=['gr_angel_a','gr_angel_b','gr_angel_d','gr_angel_c','gr_angel_e']
def chosen(k,x,z):
    of=SWAP[k]; h=int(x//37)*3+int(z//33)*5
    if k in('grave_cross','grave_s0','grave_s1','grave_wire') and x<62 and 46<z<98: return ('gr_spoon','gr_spoon_c','gr_spoon_b')[int(x*7+z*3)%3]      # (where the poor lie)
    return of[h%len(of)]
def breaking(was,now): return 'gr_crack_'+was[-1] if was[:7]=='grave_s' else now      # (it breaks like stone, so it looks like stone, among the spoons, too)
def swap(place):
    walls=[]; n=c=h=0; tombs=['gr_tomb_c','gr_tomb_a','gr_tomb_d','gr_tomb_b']; k=0
    for p in place:
        if p[0].startswith(LAID): w=WIDE.get(p[0],6.)/2; a=np.radians(p[3]); t=A((0,1.)) if 'row' in p[0] or 'along' in p[0] or 'nave' in p[0] else A((1.,0)); d=A((t[0]*np.cos(a)+t[1]*np.sin(a),-t[0]*np.sin(a)+t[1]*np.cos(a)))*w; walls.append((p[1]-d[0],p[2]-d[1],p[1]+d[0],p[2]+d[1]))
    W=A(walls); gone=lambda x,z,far:len(W) and (lambda u:np.hypot(W[:,0]+(W[:,2]-W[:,0])*u-x,W[:,1]+(W[:,3]-W[:,1])*u-z).min()<far)(np.clip(((x-W[:,0])*(W[:,2]-W[:,0])+(z-W[:,1])*(W[:,3]-W[:,1]))/np.maximum((W[:,2]-W[:,0])**2+(W[:,3]-W[:,1])**2,1e-9),0,1))
    out=[]
    for p in place:
        was=p[0]; x,z=p[1],p[2]
        if was[:5]=='thorn' and (gone(x,z,1.05) or int(abs(x*3.7+z*9.1)*10)%100<34): continue
        if was[:7]=='cypress' and gone(x,z,.9): continue
        if was in('statue_a','statue_b'): p[0]=ANGELS[n%5]; n+=1
        elif was=='tomb':
            p[0]='gr_tomb_b' if abs(x-126)<1 and abs(z-93)<1 else tombs[k%4] if abs((p[3]+90)%180-90)<45 else tombs[k%2*2]; k+=1; p[3]=p[3] if abs(p[3])<45 else p[3]-180 if p[3]>90 else p[3]
        elif was=='column': p[0]='cl_pillar_b' if z<60 else SWAP[was][c%3]; c+=1
        elif was[:5]=='grave' and was[5:] in'012': p[0]='gr_tall_'+'badcbcad'[h%8]; h+=1
        elif was in SWAP: p[0]=chosen(was,x,z)
        out.append(p)
    place[:]=[p for p in out if p[0]]
    for i,p in enumerate(q for q in place if q[0]=='gr_yew' and q[7]>=4): p[0]='gr_yew_bowls' if i%4==1 else p[0]      # (only those one can walk up to)
LEFT=[('gr_scrub',147.5,9.3,40),('gr_spread',82.4,133.4,4),('gr_spread_b',27.6,69.6,-6),('oh_bowls_b',72.2,56.9,2),('oh_bowls',138.0,57.4,-2),('gr_spread_b',184.0,77.2,3),('oh_bowls_b',176.2,115.2,-3),('cl_bench',123.4,98.6,2),('cl_bench',128.9,98.4,-3),('cl_bench',123.1,103.2,-2),('cl_bench',129.0,103.4,3)]
LEFT+=[(f'gr_ledger{k}',x,z,t) for k,x,z,t in(('',124.6,96.2,-4),('_b',127.3,97.0,5),('_c',125.9,100.6,2),('_b',123.9,104.4,-8),('',128.2,104.9,7),('_c',119.9,98.6,11),('_b',132.2,98.2,-9),('',66.6,57.4,8),('_c',78.2,57.0,-6),('_b',69.3,59.0,-11),('',136.9,60.6,-5),('_c',139.1,67.2,9),('_b',137.1,71.4,4),('_c',173.6,119.4,6),('',180.2,121.2,-7),('_b',176.4,126.6,10),('',165.6,20.6,-9),('_b',173.9,21.4,7),('_c',181.0,73.4,-12),('',187.0,79.6,8))]
def patched(A_,seed=97):                 # where the floor is gone: what grows there has pushed the slabs aside
    r=RNG(seed); ways=[A(p['points'],float) for p in A_.get('paths',[])]; out=[]
    for q in A_['ground']:
        if q['kind']!='flagstone': continue
        s=q['shape']; P=A(s['poly']) if 'poly' in s else A([s['circle'][:2]])+A([[-1,-1],[1,1]])*s['circle'][2] if 'circle' in s else A([s['wall'][:2],s['wall'][2:4]])+A([[-1,-1],[1,1]])*s['wall'][4]/2*A((1,0)); (x0,z0),(x1,z1)=P.min(0),P.max(0)
        for _ in range(int((x1-x0)*(z1-z0)/9)):
            edge=r.random()<.55; x,z=r.uniform(x0,x1),r.uniform(z0,z1)
            if edge: k=int(r.integers(4)); x,z=((x0,z),(x1,z),(x,z0),(x,z1))[k]
            out.append(dict(kind=('grass','grass','earth')[int(r.integers(3))],shape=dict(poly=[list(p) for p in blob(x,z,r.uniform(.8,2.1)*(1.2 if edge else .8),r.uniform(.5,1.3)*(1.2 if edge else .8),int(r.integers(1e6)))])))
    return A_['ground']+out
FLOOR,MOON=.9,.16
BEAMS=[dict(x=124.2,z=92.6,n=2,w=1.25,h=4.6),dict(x=126.6,z=92.4,n=2,w=1.25,h=4.9),dict(x=128.6,z=92.8,n=1,w=1.1,h=4.2)]      # the moon through the window without glass
def strew(A_,at,place,put):
    for p in list(place):
        if p[0]=='gr_coffin': put('gr_pit',p[1]+.02,p[2]+.02,p[3])      # (what breaks is not drawn here, and where it stood nothing else may: area.rs asks)
worn=cloisters.worn
if __name__=='__main__':
    import sys
    pick=lambda n:len(sys.argv)<2 or any(a in n for a in sys.argv[1:])
    for n,b in MESHES.items():
        if pick(n): x=b(); (x.m if isinstance(x,Stretch) else x).save(40)
    for n,b in THINGS.items():
        if pick(n): m=Model(n); m.skinned=False; b(m); m.save(False if n.startswith(TURNED) else 60)
    for n,b in CRYPT.items():
        if pick(n): b(n).save()
