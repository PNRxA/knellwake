"""Rooms that somebody built by hand and nobody has kept straight: the insides of act 1, with the parts of the crooked houses (oldhouses.py).
A room is a line in `ROOMS`: which pieces stand round it, which beams go across, what its things are made of, and where people walk in it.
* `Stretch`: a few metres of wall as ONE mesh, seen from the south: bays of timber, plaster, boards or field stones between posts, bent as a whole at the end. Two stretches
  that lean against each other are two houses that were joined; the post between them hides the seam. u runs along it from its left end, its foot is at z=0.
* `beam`: a pair of beams high up, two parts of a `home` (view/homes.rs), each of which gives way on its own; its name begins with `beam_`, which makes it give way at a touch.
* `walks`: where feet go, from the map's own data: the painter makes the floor pale and smooth there (`worn`, view/painter.rs).
`python3 halls.py` writes the meshes; area.py asks `ROOMS` what to put up. Nothing in here is solid: what stops feet are the edges of the ground in the game's data."""
import numpy as np
from kit import *
from oldhouses import *
import homeprops
# ---------------------------------------------------------------------------------------------------------------- walls
def settled(W,H,seed,lean=.03,sag=.12,skew=.0,belly=.09):     # how a stretch of wall has settled: every post its own way, the plate in waves, the whole a little out of line
    g=noise(seed+71,.9); k=noise(seed+72,.7); q=noise(seed+73,1.1); O=A([1.,0,0])
    def f(v,_=None):
        v=A(v,float).copy(); y=np.clip(v[:,1],0,None); u=np.clip(v[:,0]/W,0,1); s=np.clip(y/H,0,1.2); x=v[:,:1]*O
        v[:,0]+=(lean+.030*g(x))*y; v[:,1]+=-sag*s*4*u*(1-u)+.07*q(x)*s; v[:,2]+=skew*(u-.5)*W+belly*k(v*[1,.8,0])*np.clip(y,0,1.6)/1.6-.03*y; return v
    return f
class Stretch:
    def __init__(s,name,W,H,seed,lean=.03,sag=.12,skew=0.,belly=.09):
        s.m=Model(name); s.m.skinned=False; s.W,s.H,s.r=W,H,RNG(seed); s.seed=seed; f=settled(W,H,seed,lean,sag,skew,belly); s.m.fit=lambda v,b=None:f(v)-A([W/2,0,0]); s.lamps=[]
    def T(s,a,b,w=.14,z=.06,bi=.6,z1=None,**k): timber(s.m,(a[0],a[1],z),(b[0],b[1],z if z1 is None else z1),w,.13,(0,0,1),bi,r=s.r,**k)
    def plaster(s,a,b,bare=(),foot=.42,top=None,tone=-.9,open_=()):      # from u=a to u=b; what is bare shows the wattle
        W=b-a; t=(lambda u:top(u+a)-foot) if top else None; footing(s.m,(a,0,0),(1,0,0),W,foot+.06,s.seed+int(a*10)); wall(s.m,(a,foot,-.04),(1,0,0),W,(max(top(a+W*k/8) for k in range(9)) if top else s.H)-foot,s.seed+int(a*10)+3,top=t,bare=[(u-a,y-foot,p,q) for u,y,p,q in bare],open_=open_,tone=tone,cell=.125)
    def planks(s,a,b,top=None,tone=-.2,foot=.0): boards(s.m,(a,foot,-.02),(1,0,0),b-a,(max(top(a+(b-a)*k/8) for k in range(9)) if top else s.H)-foot,s.seed+int(a*10)+5,top=(lambda u:top(u+a)-foot) if top else None,tone=tone)
    def masonry(s,a,b,H=None,top=None,**k): stones(s.m,(a,0,-.04),(1,0,0),b-a,H or s.H,s.seed+int(a*10)+7,top=(lambda u:top(u+a)) if top else None,**k)
    def post(s,u,h=None,w=.20,lean=0.,bi=.7): s.T((u,.0),(u+lean,(h or s.H)+.04),w,.08,bi)
    def plate(s,a,b,y=None,y1=None,w=.21,bi=1.1): y=y or s.H; s.T((a,y),(b,y if y1 is None else y1),w,.07,bi,seg=max(3,int((b-a)/.9)))
    def brace(s,u,y,u1,y1,w=.13): s.T((u,y),(u1,y1),w,.05,.4,bend=.06)
    def joists(s,us,y=None,out=(.35,1.0),w=.13):   # what is left of the floor above: its beams stick out of the wall, each sawn or broken off somewhere else
        for u in us: L=s.r.uniform(*out); timber(s.m,(u,(y or s.H)+.10,-.10),(u+s.r.normal(0,.05),(y or s.H)+.05-.10*L*s.r.random(),L),w*s.r.uniform(.85,1.2),.14,(0,1,0),.7,r=s.r,seg=2); brick(s.m,(u,(y or s.H)+.02,L-.02),(w*.36,.045,.02),(0,0,s.r.uniform(-9,9)),'wood',1.9)
    def window(s,u,y,w,h,lit=False,shut=(1,2),**k): window(s.m,(0,0,0),(1,0,0),u,y,w,h,s.seed+int(u*10)+11,lit,shut,**k)
    def shelf(s,u,y,L,what,tilt=0.):                # a board on two pegs; what: (offset, kind)
        r=s.r; Y=lambda x:y+tilt*x; timber(s.m,(u-L/2,Y(-L/2),.15),(u+L/2,Y(L/2),.15),.05,.26,(0,0,1),1.4,r=r,bend=.02); [timber(s.m,(u+q*L*.36,Y(q*L*.36)-.20,.02),(u+q*L*.36,Y(q*L*.36)-.03,.20),.05,.05,(1,0,0),.9,r=r,seg=1) for q in(1,-1)]
        for x,k in what:
            c=A((u+x,Y(x)+.03,.15))
            if k=='bowl': bowl(s.m,c,r.uniform(.085,.11),r)
            elif k=='over': bowl(s.m,c,r.uniform(.085,.11),r,True)
            elif k=='plate': s.m.add(ell(c+(0,.13,-.06),(.12,.12,.018),(-12,0,0),nu=9,nv=4),'bone',bias=-.5)
            else: h=r.uniform(.13,.21); s.m.add(tube([c,c+(0,h*.3,0),c+(0,h*.8,0),c+(0,h,0)],[.050,.070,.058,.036],7),k,bias=.3); s.m.add(ell(c+(0,h,0),(.030,.006,.030),nu=6,nv=3),'ink')
    def save(s,cull='eye'): s.m.save(cull)
def coats(s,u,y=1.84):                 # three pegs, two coats; nobody has come back for the third
    s.T((u-.62,y),(u+.60,y+.05),.09,.05,1.3); r=s.r
    for x,c,L in ((-.38,'capeb',1.0),(.08,'plumcloth',.78),(.48,None,0)):
        timber(s.m,(u+x,y+.03,.08),(u+x,y+.07,.20),.045,.045,(0,1,0),1.8,r=r,seg=1)
        if not c: continue
        V=[];n=5;g=noise(400+int(x*10),2.)
        for j,(h,w) in enumerate(((0,.05),(.10,.17),(.45,.17),(1.,.21))): V.append([(u+x+w*(2*i/(n-1)-1)+.02*g([i,j,0]),y-h*L+(.05*g([i*1.5,0,3]) if h==1 else 0),.15+.07*np.sin(PI*i/(n-1))+.045*(i%2)) for i in range(n)])
        P=A(V); v,f,C=cells(P); raw(s.m,v,f,c,[.5+(-.9 if b%2 else .4)-.3*a for a,b in C],(0,0,1))
# ---- the room over the lychgate: three houses that were joined, low field stones in the west, the gable with the hearth, and a patched one in the east
def gh_west():
    W,H=5.6,2.28; s=Stretch('gh_west',W,H,611,lean=-.045,sag=.20,skew=.02); s.masonry(0,1.62,H=1.0,top=lambda u:1.0-.16*np.sin(u*2.1)); s.plaster(0,1.9,[(.52,2.02,.34,.16)],foot=.86); s.plaster(1.9,W,[(2.25,.72,.28,.24),(4.95,1.55,.40,.48)])
    s.window(3.42,1.42,.96,.80,shut=(2,1)); s.shelf(.92,1.42,1.35,((-.48,'over'),(-.22,'over'),(.06,'bowl'),(.46,'glassb')),.05); s.shelf(.98,1.86,1.15,((-.36,'plate'),(-.06,'plate'),(.38,'plate')),-.06)
    s.post(.02,H,.22); s.post(1.86,H,.19,.05); s.post(W-.06,H+.1,.24,-.08); s.brace(4.15,.55,5.35,1.95); s.plate(-.1,W,H,H-.02); s.joists((.42,1.16,2.1,2.9,3.7,4.5,5.15),H,(.25,1.05)); return s
def gh_gable():
    W,H=6.5,2.55; top=lambda u:H+1.30*max(0,1-abs(u-3.4)/3.25)**.92; s=Stretch('gh_gable',W,H+.6,623,lean=.02,sag=.06,skew=-.03)
    s.plaster(0,2.3,[(1.35,1.15,.36,.42),(.55,2.05,.26,.20)],top=lambda u:top(u)-.06); s.plaster(4.5,W,[(5.5,2.05,.42,.26)],top=lambda u:top(u)-.06); s.plaster(2.3,4.5,top=lambda u:top(u)-.06,foot=.2)
    s.post(.06,H+.08,.23,.04); s.post(W-.05,H,.22,-.05); s.post(2.05,top(2.05)-.1,.17,.06); s.post(4.78,top(4.78)-.1,.18,-.05); s.brace(.2,.62,1.9,2.1); s.brace(6.35,.70,4.95,1.95); s.plate(.0,2.2,H,H+.05,.17); s.plate(4.6,W,H-.02,H+.04,.17)
    for q,x in ((-1,-.12),(1,W+.10)): s.T((x,H-.10),(3.4,H+1.34),.20,.10,1.3,bend=.03,seg=5)      # the two rafters over the gable
    s.T((1.75,H+.66),(5.05,H+.60),.13,.08,.9); s.joists((.55,1.2,5.5,6.1),H,(.25,.7)); return s
def gh_east():
    W,H=7.05,2.42; s=Stretch('gh_east',W,H,637,lean=.055,sag=.17,skew=.02); s.plaster(0,2.6,[(.45,1.9,.30,.26)]); s.planks(2.55,3.80,tone=-.5); s.plaster(3.75,W,[(6.3,1.0,.42,.50),(5.2,2.0,.36,.2)])
    s.window(1.72,1.46,.92,.78,shut=(1,2),boarded=True); coats(s,3.18)
    s.post(.02,H,.20); s.post(2.56,H,.18,.04); s.post(3.80,H,.20,-.05); s.post(W-.02,H,.23,-.03); s.brace(4.95,2.2,6.2,.62); s.plate(-.05,W+.12,H+.02,H-.05); s.joists((.7,1.5,2.3,3.2,4.1,5.0,5.9,6.6),H,(.25,1.15))
    for y,a,b in ((.62,5.75,6.95),(1.02,5.6,6.85)): s.T((a,y),(b,y+s.r.normal(0,.06)),.16,.10,1.5)   # (two boards over the hole; one still sees in)
    return s
# ---------------------------------------------------------------------------------------------------------------- what is cut off so that one sees in
def side(name,L,seed,post=(),H=.70):    # a wall one looks along: its stones, what is left of the plaster, posts that end anywhere. Runs from z=-L/2 to L/2
    m=Model(name); m.skinned=False; r=RNG(seed); g=noise(seed+1,.8); b=noise(seed+2,.35); h=lambda z:H+.20*g([0,0,z]); w=lambda z:.11*b([0,0,z])
    z=-L/2; U=np.linspace(-L/2,L/2,int(L/.45)+1); P=A([[(w(z)+x,(h(z)-.06)*(k not in(0,3)),z) for z in U] for k,x in enumerate((-.13,-.12,.12,.13))]); V,F,C=cells(P); raw(m,V,F,'sack',[(-1.3 if a!=1 else -.1)+r.choice((-.3,0,.3)) for a,_ in C],(0,1,0))
    while z<L/2-.1:                     # field stones along its foot, on both sides, and a few on top
        k=min(r.uniform(.34,.66),L/2-z); c=z+k/2; z+=k
        for q in (1,-1): m.add(ell((w(c)+q*.13,.14,c),(.10,.17,k/2+.02),(0,r.uniform(-9,9),0),pw=2.8,nu=7,nv=5),r.choice(['stone','wall','wall']),bias=r.choice((-.9,-.3,.2)))
        if r.random()<.45: m.add(ell((w(c),h(c),c),(.19,.10,k/2+.03),(r.uniform(-8,8),r.uniform(-14,14),0),pw=2.7,nu=7,nv=5),r.choice(['stone','wall','moss']),bias=r.choice((-.5,.1,.5)))
    for z,t in post: timber(m,(w(z),0,z),(w(z)+r.normal(0,.05),t,z+r.normal(0,.05)),.21,.20,(0,0,1),.9,r=r,seg=2)
    for (a,t),(c,u) in zip(post,post[1:]):
        if r.random()<.62: timber(m,(w(a),min(t,h(a)+.18)-.03,a),(w(c),h(c)+.02,c),.15,.12,(0,1,0),1.3,r=r,seg=4)
    return m
def sill(name,L,seed,low=.20):          # the south wall, sawn off above its foot: nobody is hidden by it
    m=Model(name); m.skinned=False; f=settled(L,1.,seed,0,0,.02,.16); m.fit=lambda v,b=None:f(v*A([1,1,1.]))-A([L/2,0,0])+(v[:,1:2]*0+1)*A([0,0,0]); r=RNG(seed); g=noise(seed+1,1.1); u=0.
    while u<L-.1:
        k=min(r.uniform(.30,.62),L-u); c=u+k/2; u+=k; z=.12*g([c*.5,0,0]); m.add(ell((c,.09,z),(k/2+.02,.15+.03*g([c,0,3]),.19),(0,r.uniform(-9,9),r.uniform(-5,5)),pw=2.8,nu=8,nv=5),r.choice(['stone','wall','wall','moss']),bias=r.choice((-.9,-.3,.2)))
    a=.0
    while a<L-.3:                       # the sole plate, in lengths, one gone
        b=min(a+r.uniform(1.6,2.9),L)
        if r.random()>.16: timber(m,(a+.03,low+.06,.12*g([a*.5,0,0])),(b-.05,low+.06+r.normal(0,.02),.12*g([b*.5,0,0])),.24,.13,(0,1,0),r.choice((.7,1.1)),r=r,seg=4,bend=.02); timber(m,(b-.06,low-.02,.12*g([b*.5,0,0])),(b-.06+r.normal(0,.03),low+r.uniform(.10,.34),.12*g([b*.5,0,0])),.17,.16,(0,0,1),1.0,r=r,seg=1)
        a=b
    return m
def front(name,parts,seed,lean=0.):     # what one sees of the same house from its yard: a low crooked front, a roof of slabs over it. parts: (kind, from, to)
    L=parts[-1][2]; H=1.50; s=Stretch(name,L,H,seed,lean,.14,.02,.08); r=s.r; g=noise(seed+4,.7); m=s.m
    for k,a,b in parts:
        if k=='stones': s.masonry(a,b,H=H+.02)
        elif k=='boards': s.planks(a,b,tone=-.5); footing(m,(a,0,0),(1,0,0),b-a,.3,seed+int(a*7))
        else: s.plaster(a,b,[(a+(b-a)*r.uniform(.2,.8),r.uniform(.72,1.0),.34,.26)] if k!='lit' else [],tone=-1.05)
        c=(a+b)/2
        if k=='door': door(m,(0,0,0),(1,0,0),c,.94,1.30,seed+int(c*9),bar=True)
        if k in('lit','dark'): s.window(c,.86,.74,.52,k=='lit',(1,2) if k=='lit' else (1,1),boarded=k=='dark')
        s.post(a+.05,H,.17,r.normal(0,.05)); s.post(b-.05,H,.17,r.normal(0,.05))
    S=Slope((-.15,H-.02,.24),(L+.15,H-.04,.24),(-.05,H+.40,-.84),(L+.05,H+.38,-.84)); shingles(m,S,seed+20,gone=.07,slip=.15,moss=.10,tone=-.35,ramps=('slate','slate','rust','wood','bark')); x=0.
    while x<.97:                        # ridge stones, laid end to end; some have slid off
        k=min(r.uniform(.5,1.05)/L,1-x); r.random()<.82 and m.add(tube([S(x+.006,1.0+r.normal(0,.02),.05),S(x+k-.006,1.0+r.normal(0,.02),.05)],[.095,.085],5),r.choice(['slate','wall','slate','moss']),bias=r.choice((-.5,.1,.6))); x+=k
    [timber(m,S(x,-.06,-.05),S(x,.30,-.05),.09,.08,(0,1,0),.8,r=r,seg=1) for x in np.arange(.03,1,.62/L)]; return s
def cheek(name,L,seed):                  # the wall beside the steps: field stones, higher at the house; runs from z=-L/2 to L/2
    m=Model(name); m.skinned=False; r=RNG(seed); g=noise(seed+1,1.2); z0=-L/2; y=0.; H=lambda z:1.02-.50*(z-z0)/L+.10*g([0,0,z]); brick(m,(0,.2,0),(.16,.2,L/2-.04),(0,0,0),'wall',-1.9)
    while y<1.1:
        h=r.uniform(.20,.28); z=z0-r.uniform(0,.1)
        while z<L/2-.05:
            k=min(r.uniform(.30,.60),L/2+.04-z); c=z+k/2; z+=k; Y=y+h/2
            if Y<H(c): m.add(ell((r.normal(0,.03),Y,c),((.25-.08*Y)*r.uniform(.9,1.15),h/2+.02,k/2+.02),(r.uniform(-8,8),r.uniform(-10,10),0),pw=2.8,nu=8,nv=5),'moss' if Y+h>H(c) and r.random()<.4 else r.choice(['stone','wall','wall','stone']),bias=r.choice((-.9,-.4,.1,.4)))
        y+=h
    return m
def treads(m):                           # three steps of whatever was there, hollow where everybody puts a foot; no two stones alike: low enough to walk over
    r=RNG(655)
    for k,(z,y) in enumerate(((-1.72,.17),(-.25,.12),(1.32,.08))):
        x=-1.72+r.uniform(0,.08)
        while x<1.55:
            w=r.uniform(.62,1.25); w=1.74-x if 1.74-x-w<.45 else w; d=.56*r.uniform(.82,1.2); c=A((x+w/2,0,z+r.normal(0,.05))); x+=w; n=7; R_=ry(r.uniform(-5,5)); hol=lambda u:np.exp(-((c[0]+u)/.70)**2); g=noise(int(r.integers(9999)),2.2)
            T=[(u,v) for v,us in((-.5,(-.46,-.15,.18,.45)),(-.05,(-.5,-.2,.16,.5)),(.47,(-.47,-.16,.2,.46))) for u in us]; P=A([[((u+.02*g([u*9,v*9,0]))*(w-.05),y*(1-.55*hol(u*w)*(v>-.4))+.015*g([u*5,v*5,1]),(v+.05*g([u*7,v*7,2]))*d) for u,v in T[4*i:4*i+4]] for i in range(3)]+[[((u)*(w-.05),-.02,.49*d) for u,v in T[8:]]])
            V,F,C=cells(P); raw(m,V@R_.T+c,F,r.choice(['stone','wall','wall']),[(.3,1.0,-1.4)[i]+(.9*hol(P[i][q][0]) if i<2 else 0)+r.choice((-.3,0,.25)) for i,q in C],(0,1,.5))
    [stone(m,(x,.03,z),(s,.06,s*.8),r) for x,z,s in((-1.45,-.9,.13),(1.5,.55,.16),(1.2,.75,.09),(-1.5,2.0,.12),(.2,-1.05,.08))]
# ---------------------------------------------------------------------------------------------------------------- beams
class Beam:                              # two parts that give way each on its own, and a box for the shadow; its posts stand on the walls
    def __init__(b,name,seed): b.name=name; b.r=RNG(seed); b.w,b.rr,b.s=[Model(f'{name}_{k}') for k in 'wrs']; [setattr(m,'skinned',False) for m in(b.w,b.rr,b.s)]
    def run(b,m,P,w=.23,bi=.8,iron=()):  # along the points, never straight; a strap of iron where it was mended
        for p,q in zip(P,P[1:]): timber(m,p,q,w,w*.95,(0,.5,.8),bi,r=b.r,seg=4,bend=.025)
        for c in iron: brick(m,A(c)+(0,.0,.02),(.07,w*.60,w*.58),(0,0,b.r.uniform(-8,8)),'iron',.9)
    def hang(b,m,at,L,what):
        at=A(at,float); m.add(tube([at,at-(0,L,0)],[.010,.010],3),'sack',bias=.8); c=at-(0,L,0)
        if what=='herbs': [m.add(tube([c,c+(a*.07,-.16,z*.05),c+(a*.10,-.34,z*.07)],[.012,.040,.006],4),b.r.choice(['moss','wicker']),bias=b.r.uniform(-.6,.6)) for a,z in((-1,.2),(0,1),(1,0))]
        elif what=='ladle': m.add(tube([c,c-(0,.30,0)],[.014,.012],4),'wood',bias=1.8); m.add(ell(c-(0,.34,-.03),(.055,.045,.05),nu=7,nv=4),'wood',bias=1.2)
        elif what=='hook': m.add(tube([c,c-(0,.10,0),c-(-.06,.17,0),c-(-.10,.10,0)],[.014]*4,4),'iron',bias=1.6)      # for a ham: bare
    def save(b): b.w.save('eye'); b.rr.save('eye'); b.s.save(False)
def beam_gate():                         # right across the room from its west wall, in two lengths scarfed over the middle; x from -9.6. It bows round the place over the dog's basket, and the east
    b=Beam('beam_gate',671); y=2.72; z=lambda x:.45*x/9.6-.80*np.exp(-((x+3.0)/2.3)**2)      # length has broken off before the beds: an iron chain from the rafters has held it since
    P=[(-9.55,y+.04,z(-9.55)),(-7.2,y-.06,z(-7.2)+.04),(-5.2,y-.13,z(-5.2)),(-3.1,y-.17,z(-3.1)),(-1.2,y-.20,z(-1.2)),(.25,y-.26,z(.25)-.04)]; b.run(b.w,P,.25,.75,[(-.35,y-.22,z(-.35)),(-5.0,y-.12,z(-5.))]); timber(b.w,(-9.5,0,z(-9.5)),(-9.56,y-.05,z(-9.5)),.24,.22,(0,0,1),.9,r=b.r); timber(b.w,(-9.5,1.72,z(-9.5)),(-8.55,y-.14,z(-8.6)),.15,.13,(0,0,1),1.1,r=b.r,bend=.07)
    b.run(b.rr,[(-.25,y-.14,z(0)+.04),(2.2,y-.18,z(2.2)-.04),(4.4,y-.10,z(4.4)+.05),(6.2,y-.20,z(6.2))],.25,.75,[(.35,y-.19,z(.35)),(5.3,y-.14,z(5.3))]); [timber(b.rr,(6.1,y-.19+d,z(6.2)),(6.2+l,y-.24+d*1.5,z(6.2)),.06,.05,(0,0,1),2.,r=b.r,seg=1) for d,l in((-.07,.28),(.0,.46),(.07,.20))]
    for k in range(9): c=A((5.3+.006*k,y+.06+.15*k,z(5.3))); b.rr.add(tube([c-(0,.07,0),c+((.035,0,0) if k%2 else (0,0,.035)),c+(0,.07,0),c-((.035,0,0) if k%2 else (0,0,.035)),c-(0,.07,0)],[.014]*5,3),'iron',bias=1.3)
    [b.hang(b.w,(x,y-.25,z(x)+.06),L,k) for x,L,k in((-7.4,.12,'herbs'),(-6.9,.18,'herbs'),(-1.5,.22,'hook'),(-1.0,.16,'hook'))]; [b.hang(b.rr,(x,y-.22,z(x)+.06),L,k) for x,L,k in((2.0,.15,'ladle'),(2.3,.10,'ladle'),(4.5,.14,'herbs'))]
    brick(b.s,(-1.7,y-.1,-.2),(7.9,.12,.12),(0,-1.5,0),'wood'); return b
def beam_stump():                        # the second one came down in some winter: its two ends are still in the walls, one on a prop
    b=Beam('beam_stump',677); y=2.55
    b.run(b.w,[(-9.5,y,.1),(-7.9,y-.05,.0),(-6.9,y-.16,-.05)],.24,.7); timber(b.w,(-9.5,0,.1),(-9.45,y,.1),.23,.2,(0,0,1),.9,r=b.r); timber(b.w,(-9.45,1.5,.1),(-8.5,y-.1,.05),.14,.13,(0,0,1),1.1,r=b.r,bend=.07); [timber(b.w,(-6.95,y-.14+d,-.05),(-6.95+l,y-.2+d*1.5,-.05),.06,.05,(0,0,1),2.,r=b.r,seg=1) for d,l in((-.07,.30),(.0,.16),(.07,.36))]
    b.run(b.rr,[(9.5,y-.05,-.1),(8.6,y-.12,-.05),(7.7,y-.30,.0)],.23,.8); timber(b.rr,(9.5,0,-.1),(9.5,y,-.1),.22,.2,(0,0,1),.9,r=b.r); [timber(b.rr,(7.75,y-.28+d,.0),(7.75-l,y-.38+d*1.5,.0),.06,.05,(0,0,1),2.,r=b.r,seg=1) for d,l in((-.06,.20),(.06,.34))]; b.hang(b.rr,(8.5,y-.22,.0),.15,'herbs')
    brick(b.s,(-8.2,y-.1,0),(1.3,.12,.12),(0,0,0),'wood'); brick(b.s,(8.6,y-.15,0),(.9,.12,.12),(0,0,0),'wood'); return b
# ---------------------------------------------------------------------------------------------------------------- things
def hearth(m):                           # field stones that have sunk to one side, a mantel nobody has planed, a fire, and over it a pot with nothing in it. Stands 0.55 m behind its place
    r=RNG(681); g=noise(682,.9); q=Model('q'); q.skinned=False; q.fit=lambda v,b=None:v+np.stack([.035*v[:,1]+.05*g(v*[1,.7,0])*v[:,1],-.03*v[:,0]*np.clip(v[:,1],0,1.5),v[:,2]*0-.55],1)
    mouth=lambda x,y:abs(x)<.60-.05*y and y<1.04-.55*max(0,abs(x)-.28)
    def lay(x0,x1,y0,y1,z,d,skip=None,big=1.,narrow=0.):
        y=y0
        while y<y1:
            h=r.uniform(.22,.33)*big; k=narrow*(y-y0); u=x0+k-r.uniform(0,.06)
            while u<x1-k-.05:
                w=min(r.uniform(.30,.58)*big,x1-k+.05-u); c=u+w/2; u+=w
                if not(skip and skip(c,y+h/2)): q.add(ell((c,y+h/2,z+r.uniform(-.02,.03)),(w/2+.02,h/2+.02,d),(r.uniform(-6,6),r.uniform(-8,8),r.uniform(-8,8)),pw=r.uniform(2.5,3.3),nu=8,nv=5),r.choice(['stone','wall','wall','rust']),bias=r.choice((-.9,-.4,.1,.5)))
            y+=h
    raw(q,[(-1.05,0,-.04),(1.05,0,-.04),(1.05,1.4,-.04),(-1.05,1.4,-.04),(.62,2.9,-.04),(-.62,2.9,-.04)],[[0,1,2],[0,2,3],[3,2,4],[3,4,5]],'wall',-1.9,(0,0,1)); lay(-1.10,1.10,0,1.26,.10,.24,mouth); lay(-.92,.92,1.48,3.0,.02,.17,narrow=.17)
    raw(q,[(-.66,0,.16),(.66,0,.16),(.62,.85,.16),(.30,1.08,.16),(-.30,1.08,.16),(-.62,.85,.16)],[[0,1,2],[0,2,3],[0,3,4],[0,4,5]],'ink',1.6,(0,0,1)); q.add(ell((0,.36,.18),(.50,.42,.02),nu=10,nv=5),'fire',bias=-1.8)
    timber(q,(-1.28,1.36,.24),(1.26,1.40,.24),.20,.50,(0,0,1),1.3,r=r,seg=5,bend=.02); [flag(q,x,z,s,r) for x,z,s in((-.75,.60,.36),(-.05,.66,.42),(.68,.58,.38),(.25,.98,.24),(-.45,.98,.22))]
    for x0,x1,z in ((-.42,.34,.24),(-.28,.42,.36)): q.add(tube([(x0,.12,z),(x1,.17,z)],[.065,.052],6),'char',bias=.4); q.add(tube([(x0*.6,.18,z+.04),(x1*.6,.20,z+.04)],[.022,.018],4),'ember',bias=1.)
    for x,h in ((-.26,.30),(-.10,.46),(.09,.38),(.24,.27)): q.add(tube([(x,.16,.28),(x+.03,.16+h*.45,.28),(x-.02,.16+h,.28)],[.075,.060,.004],6),'fire',bias=1.4); q.add(tube([(x,.16,.33),(x+.01,.16+h*.5,.33)],[.040,.003],5),'fire',bias=3.)
    q.add(tube([(.02,1.25,.30),(.0,1.02,.30)],[.012]*2,3),'iron',bias=1.4); q.add(tube([(0,.66,.30),(0,.73,.30),(0,.88,.30)],[.09,.155,.150],9),'iron',bias=1.2); q.add(ell((0,.88,.30),(.125,.008,.11),nu=9,nv=3),'ink',bias=.8)
    for x,c,h in ((-.95,'wax',.15),(-.80,'wax',.08),(.92,'wax',.19)): q.add(tube([(x,1.45,.40),(x,1.45+h,.40)],[.034,.028],6),c,bias=.6)
    bowl(q,(-.36,1.46,.38),.10,r); bowl(q,(-.10,1.47,.36),.10,r,True); bowl(q,(.18,1.47,.40),.09,r); q.add(tube([(1.26,.0,.56),(1.12,.95,.34)],[.016]*2,4),'iron',bias=1.6)
    for k in 'V N U B W F'.split(): setattr(m,k,getattr(q,k))
    m.n=q.n
def laid(m):                             # supper is laid for six. Nobody has filled anything
    r=RNG(690); L=.98
    for z in (-.33,-.11,.11,.33): timber(m,(-L+r.uniform(-.05,.05),.74,z),(L+r.uniform(-.05,.05),.74+r.normal(0,.014),z),.22,.055,(0,1,0),r.choice((.5,.9,1.3)),r=r,bend=.005,seg=3)
    timber(m,(-L,.69,.43),(L,.68,.43),.10,.03,(0,0,1),.2,r=r,bend=.006)
    for x in (-L*.78,L*.78): [timber(m,(x,0,z*1.15),(x,.72,z*.8),.10,.09,(0,0,1),.3,r=r,seg=1) for z in(.36,-.36)]
    timber(m,(-L*.78,.22,0),(L*.78,.24,0),.08,.07,(0,0,1),.5,r=r,seg=2)
    for i,x in enumerate((-.70,-.02,.62)):
        for q in (1,-1):
            c=A((x+r.normal(0,.04),.775,q*.24+r.normal(0,.02)))
            bowl(m,c,r.uniform(.105,.125),r,i==2 and q<0); brick(m,c+(.17,.005,0),(.010,.006,.085),(0,r.uniform(-14,14),0),'wood',2.2)
    m.add(tube([(.32,.77,.0),(.32,.79,.0)],[.08,.08],7),'iron',bias=1.2); m.add(tube([(.32,.78,0),(.32,.92,0)],[.034,.028],6),'wax',bias=.6); m.add(tube([(.32,.93,0),(.325,1.0,0),(.32,1.07,0)],[.012,.026,.002],5),'fire',bias=2.4)
def hollow_bench(m):                     # forty years of supper: a hollow for each of two who always sat there
    r=RNG(700); U=np.linspace(-.92,.92,13); dip=lambda x:.065*(np.exp(-((x+.42)/.20)**2)+np.exp(-((x-.40)/.22)**2)); P=A([[(x,(.45-dip(x)*k)*t+(.36 if t==0 else 0),z+.015*np.sin(x*3)) for x in U] for z,k,t in((-.17,.5,1),(0,1,1),(.17,.8,1),(.175,.0,0))]); V,F,C=cells(P); raw(m,V,F,'wood',[(1.0,1.6,.2)[a]+(.7 if dip((U[b]+U[b+1])/2)>.04 and a<2 else 0) for a,b in C],(0,1,.5))
    for x in (-.70,.66): timber(m,(x,0,.02),(x+r.normal(0,.04),.38,0),.20,.09,(0,0,1),.5,r=r,seg=1)
def bed(m,v=0):                          # a box of boards with straw in it; somebody has got up, somebody has not come back
    r=RNG(710+v)
    for z in (-.44,.44): timber(m,(-1.0,.30,z),(1.0,.28+r.normal(0,.02),z),.30,.06,(0,0,1) if z>0 else (0,0,-1),.8,r=r,seg=3,bend=.01); timber(m,(-1.0,.44,z),(1.0,.42,z),.08,.10,(0,1,0),1.5,r=r,seg=3,bend=.01)
    for x,h in ((-1.0,.82),(1.0,.52)): [timber(m,(x+r.normal(0,.01),h*.45+.13*k,-.48),(x,h*.45+.13*k+r.normal(0,.02),.48),.13,.05,(1,0,0) if k<2 else (0,1,0),.9+.2*k,r=r,seg=2) for k in range(3)]; [timber(m,(x,0,z),(x+r.normal(0,.03),h+.12,z),.10,.10,(0,0,1),1.,r=r,seg=1) for z in(-.47,.47)]
    g=noise(711+v,1.6); U=np.linspace(-.95,.95,12); Z=np.linspace(-.41,.41,6); P=A([[(x,.42+.05*g([x*1.5,z*2,0]),z) for x in U] for z in Z]); V,F,C=cells(P); raw(m,V,F,'linen',[-.3+r.choice((-.35,0,.3)) for _ in C],(0,1,0)); m.add(ell((-.72,.52,.02),(.19,.08,.27),(0,8,0),pw=3,nu=10,nv=6),'sack',bias=.5)
    a,b=((-.25,.90),(.10,.93))[v]; U=np.linspace(a,b,9); Z=np.linspace(-.50,.50,7); P=A([[(x+.10*g([z*2,0,4])*(x==a),.53+.06*g([x*2.2,z*2.2,2])-.16*(abs(z)>.45),z) for x in U] for z in Z]); V,F,C=cells(P); raw(m,V,F,('red','capeb')[v],[(-.5,-.1)[v]+(1.2 if j in(2,5) else 0)+r.choice((-.3,0,.3)) for i,j in C],(0,1,.3))
def pallet_(m,c,b,seed):                 # straw in a sack on the floor, a blanket, no two thrown alike; its head is to the north
    r=RNG(seed); g=noise(seed+1,2.); k=r.uniform(-.25,.25)
    def sheet(x0,x1,z0,z1,y,ramp,bias,nx,nz,puff=.03,stripe=()):
        X=np.linspace(x0,x1,nx); Z=np.linspace(z0,z1,nz); P=A([[(x+k*z*.3+.05*g([z*1.5,0,1]),(y+puff*g([x*3,z*3,y*9]))*(.35 if i in(0,nx-1) or j==nz-1 else 1),z+.05*g([x*2,3,0])) for i,x in enumerate(X)] for j,z in enumerate(Z)]); V,F,C=cells(P); raw(m,V,F,ramp,[bias+(1.3 if j in stripe else 0)+r.choice((-.25,0,.25)) for j,i in C],(0,1,.2))
    sheet(-.42,.42,-.88,.86,.14,'sack',.2,7,10); sheet(-.46,.44,-.30+r.uniform(-.1,.2),.92,.21,c,b,7,11,.045,(2,5)); m.add(ell((.02,.19,-.66),(.24,.08,.13),(0,r.uniform(-14,14),0),nu=10,nv=5),'linen',bias=.4)
def runner(m):                           # plaited from rags, most of its colour washed out; it has never lain straight, and one corner is turned over
    r=RNG(720); g=noise(721,.9); n=26; U=-2.3+4.6*np.concatenate([[0],np.cumsum(k:=r.uniform(.5,1.6,n))/k.sum()]); C=['sack','wicker','must','sack','plumcloth','red','capeb','wicker']; mid=lambda x:.30*np.sin(x*1.15+.4)+.10*g([x,0,0]); P=A([[(x+.10*g([z*2,x*.5,5]),.022+.014*g([x*3,z*3,0]),mid(x)+z*(1+.16*g([x*1.2,0,2]))) for x in U] for z in(-.58,-.2,.2,.58)]); V,F,K=cells(P); pick=[C[i*3%8] if r.random()<.6 else C[int(r.integers(8))] for i in range(n)]
    raw(m,V,F,[pick[i] for j,i in K],[(-1.5 if j!=1 else -.8)-.4*(pick[i]=='red')+r.choice((-.35,0,.3)) for j,i in K],(0,1,0)); a,b,c=P[-1][-1],P[-1][-4],P[1][-1]; raw(m,[a+(-.50,.05,-.46),b+(0,.03,0),c+(0,.03,.1)],[[0,1,2]],'sack',.2,(0,1,0))
    for z in np.linspace(-.5,.5,9): [m.add(tube([(q*2.28,.02,mid(q*2.3)+z),(q*(2.40+r.uniform(0,.08)),.012,mid(q*2.3)+z*1.1)],[.014,.006],3),'sack',bias=.3) for q in(1,-1)]
def rug(m):                              # round, or was meant to be: rags plaited in rings, trodden thin where one stands before the fire
    r=RNG(725); g=noise(726,1.); n=22; T=np.linspace(0,2*PI,n,endpoint=False); k=lambda t,q:q*(1+.085*g([np.cos(t),np.sin(t),0])+.02*g([3*np.cos(t),3*np.sin(t),q])); C=[('red',-1.1),('wicker',-1.0),('capeb',.0),('red',-.5),('sack',-1.),('plumcloth',-.5),('red',-.7)]; Q=np.linspace(1,0,8)
    for i,(c,b) in enumerate(C):
        V=[(1.34*k(t,q)*np.cos(t),.018+.006*i,.92*k(t,q)*np.sin(t)) for q in Q[i:i+2] for t in T]; F=[f for a in range(n) for f in([a,(a+1)%n,(a+1)%n+n],[a,(a+1)%n+n,a+n])]; raw(m,V,F,[c if r.random()>.10 else 'sack' for a in range(n) for _ in(0,1)],[b+r.choice((-.3,0,.25))+(.5 if 2<a<9 else 0) for a in range(n) for _ in(0,1)],(0,1,0))
def rags(m):                             # all that lies on the floor of the Gatehouse, as one mesh: it costs one draw call instead of five. Round 12.3, 3.6
    for of,x,z in((rug,13.6,.4),(runner,11.6,4.4),(lambda q:pallet_(q,'red',-1.,712),10.2,6.9),(lambda q:pallet_(q,'plumcloth',-.2,713),11.8,7.0),(lambda q:pallet_(q,'moss',-.1,714),13.4,6.9)): q=Model('q'); q.skinned=False; q.fit=lambda v,_=None,x=x,z=z:A(v,float)+A([x-12.3,0,z-3.6]); of(q); m.F+=[f+m.n for f in q.F]; m.V+=q.V; m.N+=q.N; m.U+=q.U; m.B+=q.B; m.W+=q.W; m.n+=q.n
def crooked(of,seed,lean=.06,sag=.05,twist=6.):      # a thing that stood straight, as somebody would have made it who had no plane
    def b(m):
        g=noise(seed,1.3); h=noise(seed+1,1.1); R_=ry(RNG(seed).uniform(-twist,twist)); q=Model('q'); q.skinned=False
        q.fit=lambda v,_=None:(lambda v:(v+np.stack([(lean+.05*g(v*A([1,1,0])))*v[:,1],sag*h(v*A([1.4,.3,1]))*np.clip(v[:,1],0,1),.04*g(v*A([1,1,0])+3)*v[:,1]],1))@R_.T)(A(v,float)); of(q)
        for k in 'V N U B W F'.split(): setattr(m,k,getattr(q,k))
        m.n=q.n
    return b
def side_board(m):                       # along a side wall: plates for a dozen, all of them clean, and a cloth under which there is nothing
    r=RNG(730); [timber(m,(x,.86,-1.06),(x+r.normal(0,.02),.84,1.05),.17,.05,(0,1,0),.8+.5*(x>0),r=r,seg=4,bend=.008) for x in(-.13,.03,.17)]; raw(m,[(.20,0,-1.0),(.20,0,1.0),(.20,.82,1.0),(.20,.82,-1.0)],[[0,1,2],[0,2,3]],'wood',-.3,(1,0,0)); raw(m,[(-.2,0,1.0),(.20,0,1.0),(.20,.82,1.0),(-.2,.82,1.0)],[[0,1,2],[0,2,3]],'wood',.2,(0,0,1))
    for z in (-.34,.30): timber(m,(-.18+.19,.0,z),(.19,.82,z),.06,.05,(1,0,0),1.,r=r,seg=1)
    for k in range(4): m.add(ell((.02,.90+.022*k,-.78),(.125-.004*k,.012,.125),nu=10,nv=3),'bone',bias=.3-.5*(k%2))
    [(m.add(ell((.02+x,.895,z),(.10,.012,.10),nu=9,nv=3),'bone',bias=.2),m.add(ell((.02+x,.905,z),(.066,.006,.066),nu=8,nv=3),'bone',bias=-1.5)) for x,z in((.03,-.42),(-.04,-.14),(.05,.14))]; bowl(m,(.0,.88,.48),.11,r); bowl(m,(.05,.88,.78),.10,r,True)
def empty_basket(m): c=A((0,0,0)); m.add(tube([c,c+(0,.16,0),c+(0,.34,0)],[.18,.24,.27],10),'wicker',bias=-.9); m.add(ell((0,.345,0),(.235,.012,.235),nu=10,nv=3),'ink',bias=.9); m.add(tube([(.27*np.cos(t),.34,.27*np.sin(t)) for t in np.linspace(0,2*PI,11)],[.026]*11,4),'wicker',bias=.6)
def well(m):                             # a ring of field stones that leans, a crossbeam on two posts, a bucket on the rim
    r=RNG(740); y=0.
    for k in range(4):
        h=.22; n=13-k%2; [m.add(ell((np.cos(a)*(.92-.03*k),y+h/2,np.sin(a)*(.84-.03*k)),(.24,h/2+.025,.16),(0,90-np.degrees(a)+r.uniform(-8,8),r.uniform(-6,6)),pw=2.8,nu=7,nv=5),'moss' if k==3 and r.random()<.3 else r.choice(['stone','wall','stone','wall']),bias=r.choice((-.8,-.3,.1,.5))) for a in np.arange(n)*2*PI/n+k*.24]; y+=h*.96
    m.add(ell((0,.70,0),(.72,.02,.64),nu=12,nv=3),'ink',bias=.3)
    for q in (-1,1): timber(m,(q*.98,0,0),(q*.90+.06,1.92+.07*q,-.02),.14,.13,(0,0,1),.8,r=r)
    timber(m,(-1.12,1.86,0),(1.18,2.0,0),.15,.14,(0,0,1),1.2,r=r,seg=4); m.add(tube([(.12,1.90,.04),(.10,.98,.10)],[.014]*2,4),'sack',bias=.6); m.add(tube([(.10,.70,.10),(.10,.98,.10)],[.11,.14],8),'wood',bias=1.2); m.add(ell((.10,.98,.10),(.11,.008,.11),nu=8,nv=3),'ink',bias=.4)
MESHES=dict(gh_west=gh_west,gh_gable=gh_gable,gh_east=gh_east,gh_front=lambda:front('gh_front',(('stones',0,2.9),('door',2.9,4.7),('lit',4.7,7.3),('boards',7.3,8.9)),811,-.02),gh_front_b=lambda:front('gh_front_b',(('boards',0,2.1),('dark',2.1,4.6),('stones',4.6,6.9)),823,.03),gh_front_c=lambda:front('gh_front_c',(('lit',0,2.3),('stones',2.3,4.2),('dark',4.2,6.0)),837,-.03),
    gh_side=lambda:side('gh_side',12.3,641,((-6.0,1.45),(-3.4,1.0),(-.9,1.25),(1.9,.85),(4.0,1.15),(6.05,.95))),gh_side_b=lambda:side('gh_side_b',12.3,643,((-6.0,1.30),(-3.9,1.15),(-.6,.9),(1.4,1.2),(4.4,.8),(6.05,1.05))),gh_sill=lambda:sill('gh_sill',10.9,645),gh_sill_b=lambda:sill('gh_sill_b',4.2,647),gh_cheek=lambda:cheek('gh_cheek',3.5,651),beam_gate=beam_gate,beam_stump=beam_stump)
THINGS=dict(gh_steps=treads,gh_hearth=hearth,gh_table=laid,gh_bench=hollow_bench,gh_bed=bed,gh_bed_b=lambda m:bed(m,1),gh_rags=rags,gh_board=side_board,gh_basket=empty_basket,gh_well=well,**{'gh_'+k:crooked(getattr(homeprops,f),n,*a) for k,f,n,*a in(('shelf','osk_shelf',750,-.07,.06,2),('tools','tool_wall',752,.0,.10,0),('wax','wax_table',753,.03,.06,5),('workbench','workbench',754,.04,.07,5),('manger','manger',755,.05,.06,3))})
# ================================================================================================================ the rooms
# pieces: mesh, x, z, yaw, and from which height up it hides somebody; x is its middle. swap: what things are made of here. beams: as `homes`. worn: where feet go, and how far
ROOMS=dict(gatehouse=dict(
    pieces=[('gh_west',7.7,-4.14),('gh_gable',13.65,-4.16),('gh_east',20.45,-4.14),('gh_side',4.84,2.05),('gh_side_b',24.18,2.05),('gh_sill',10.45,8.28),('gh_sill_b',22.05,8.28),('gh_cheek',15.68,10.1),('gh_cheek',20.32,10.1),('gh_steps',18,9.9),('gh_rags',12.3,3.6),('oh_bowls',12.1,12.9,-2),('oh_sacks',24.6,26.1,20),('tuft',1.0,12.7),('tuft',20.9,12.6),('tuft',25.3,23.6),
        ('gh_front_b',3.1,11.84),('gh_front',11.0,11.82),('gh_front_c',23.35,11.84)],
    open=[(-.28,12.2,-.28,28),(26.28,12.2,26.28,28),(-.2,28.28,26.2,28.28)], candles=[(25.66,16.8,3,.26),(.36,21.6,4,.26),(16.4,10.9,3,.2)],
    floors=[((12.5,-4,15.6,-2.1),'slab')],     # (flags before the fire)
    ways=[((6,27.6),(18,10),2.3),((25.6,20.5),(18,10),2.1),((18,10),(14.4,-.9)),((18,10),(17,-.2)),((18,10),(9.6,3.9)),((9.6,.8),(13.6,-1.4)),((18,10),(20.6,15.2)),((6,27.6),(6.4,16),1.9),((18,12.4),(10.5,12.7)),((13,22),(18,12))],
    spots=[(14,-1.6,1.5),(17,-.5,1.0),(9,3.5,1.5),(20.7,15.3,1.4),(18.2,18.3,1.0),(10.45,12.7,1.1),(13,20.2,2.0),(6,27.4,1.7),(25.4,20.5,1.7),(7.4,7.3,1.0),(18,8.2,1.3)],
    beams=[('beam_gate',14.5,1.2,0,1),('beam_stump',14.5,7.7,0,1)],
    swap=dict(hearth='gh_hearth',trestle_table='gh_table',pallet=[('gh_bed',180),('gh_bed_b',172)],rug='',osk_shelf='gh_shelf',tool_wall='gh_tools',wax_table='gh_wax',workbench='gh_workbench',manger='gh_manger',trough='oh_trough',bench='gh_bench',basket='gh_basket',runner='',dresser='gh_board',bedroll='',bedroll_b='',bedroll_c='',well='gh_well')))
def swap(name,place):                    # what the things of the map are made of here: another mesh, several in turn, each with a turn of its own
    n={}
    for p in place:
        to=ROOMS[name]['swap'].get(p[0]); k=p[0]
        if isinstance(to,list): to=to[n.get(k,0)%len(to)]; n[k]=n.get(k,0)+1
        if to=='': p[0]=''            # (a part of something else now)
        if to: p[0],p[3]=(to,p[3]) if isinstance(to,str) else (to[0],(p[3]+to[1])%360)
    place[:]=[p for p in place if p[0]]
def walks(geo,links,wide=1.5,q=.25):       # where feet go: the shortest ways between places, round everything solid, and a little off the walls. Gives lines with their breadth
    import heapq
    W=np.concatenate([np.array(p['poly']) for p in geo['walk']]); X0,Z0=W.min(0)-.5; n,m=((W.max(0)+.5-[X0,Z0])/q).astype(int)+1; z,x=np.mgrid[0:m,0:n]; x=X0+(x+.5)*q; z=Z0+(z+.5)*q; ok=np.zeros((m,n),bool)
    for p in geo['walk']:
        P=p['poly']; r=np.zeros((m,n),bool)
        for (ax,az),(bx,bz) in zip(P,P[1:]+P[:1]):
            if az!=bz: r^=((az>z)!=(bz>z))&(x<(bx-ax)*(z-az)/(bz-az)+ax)
        ok|=r
    def line(a,b,t): (x0,z0),(x1,z1)=a,b; u=np.clip(((x-x0)*(x1-x0)+(z-z0)*(z1-z0))/max((x1-x0)**2+(z1-z0)**2,1e-9),0,1); return np.hypot(x0+(x1-x0)*u-x,z0+(z1-z0)*u-z)<t
    for b in geo.get('block',[]):
        if 'wall' in b: w=b['wall']; ok&=~line(w[:2],w[2:4],w[4]/2)
        else:
            P=b['poly']; r=np.zeros((m,n),bool)
            for (ax,az),(bx,bz) in zip(P,P[1:]+P[:1]):
                if az!=bz: r^=((az>z)!=(bz>z))&(x<(bx-ax)*(z-az)/(bz-az)+ax)
            ok&=~r
    for p in geo.get('props',[]):
        a=np.radians(p.get('yaw',0)); tx,tz=p.get('to') or (0,0); dx,dz=tx*np.cos(a)+tz*np.sin(a),-tx*np.sin(a)+tz*np.cos(a); X,Z=p['at']; s=1 if p.get('mid') else 0; ok&=~line((X-dx*s,Z-dz*s),(X+dx,Z+dz),p['r'])
    from scipy import ndimage as nd; d=nd.distance_transform_edt(ok)*q; cost=1+2.2*np.clip(1.-d,0,1)**1.5+40*(~ok); out=[]
    cell=lambda p:(min(m-1,max(0,int((p[1]-Z0)/q))),min(n-1,max(0,int((p[0]-X0)/q))))
    for a,b,*w_ in links:
        s,g=cell(a),cell(b); best={s:0.}; came={}; heap=[(0.,s)]
        while heap:
            c,u=heapq.heappop(heap)
            if u==g: break
            if c>best[u]+1e-9: continue
            for dj in(-1,0,1):
                for di in(-1,0,1):
                    v=(u[0]+dj,u[1]+di)
                    if v==u or not(0<=v[0]<m and 0<=v[1]<n): continue
                    k=c+np.hypot(dj,di)*(cost[u]+cost[v])/2
                    if k<best.get(v,1e18): best[v]=k; came[v]=u; heapq.heappush(heap,(k,v))
        P=[g]
        while P[-1]!=s: P.append(came[P[-1]])
        P=A([(X0+(i+.5)*q,Z0+(j+.5)*q) for j,i in P[::-1]]); P=np.stack([nd.gaussian_filter1d(P[:,k],3.,mode='nearest') for k in(0,1)],1); P=P[::3] if len(P)%3==1 else np.concatenate([P[::3],P[-1:]]); P[0],P[-1]=a,b; out.append([[[round(float(u),2),round(float(v),2)] for u,v in P],w_[0] if w_ else wide])
    return out
def worn(name,geo): R=ROOMS[name]; return dict(lines=walks(geo,R['ways'],R.get('wide',1.5)),spots=[list(s) for s in R.get('spots',())])
def put_up(name,geo,runs,put,cluster):     # everything round the ground of a map: its pieces, and along the edges that have none (`open`) field stones and fences
    R=ROOMS[name]; r=RNG(R.get('seed',5)); doors=[e['door'] for e in geo.get('exits',[]) if e.get('door')]
    for m,x,z,*more in R['pieces']: put(m,x,z,more[0] if more else 0,1,1,1,more[1] if len(more)>1 else 0)
    for x0,z0,x1,z1 in R.get('open',()):
        L=np.hypot(x1-x0,z1-z0); n=max(1,round(L/2.25)); upright=abs(x1-x0)<.1; low=R.get('low',()); k=0
        for i in range(n):
            u=(i+.5)/n; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u
            if any(min(a,c)-.9<x<max(a,c)+.9 and min(b,d)-.9<z<max(b,d)+.9 for a,b,c,d,_ in doors): continue      # (a door stands there, and brings its own piers)
            if upright: put('oh_wall' if r.random()<.6 else 'oh_wall_b',x+r.normal(0,.04),z,90+r.uniform(-3,3),L/n/2.25*1.02,r.uniform(.95,1.2),.9)
            else:
                k+=1; stone_=k%3==1; put(('oh_wall','oh_wall_b')[k%2] if stone_ else ('oh_fence','oh_fence_b')[int(r.integers(2))],x,z+r.normal(0,.04),r.uniform(-3,3),L/n/2.25*1.03,r.uniform(.60,.72) if stone_ else r.uniform(.80,1.),.8 if stone_ else 1)
    for c in R.get('candles',()): cluster(*c)
if __name__=='__main__':
    import sys
    if sys.argv[1:2]==['--room']:       # (for tools/maps/gaps.py: everything that stands there, and where)
        R=ROOMS.get(sys.argv[2]); print(json.dumps([list(p) for p in R['pieces']]+[[b[0]+k,*b[1:4]] for b in R['beams'] for k in('_w','_r')] if R else [])); sys.exit()
    for n,b in MESHES.items():
        if len(sys.argv)<2 or any(a in n for a in sys.argv[1:]): b().save(*(() if isinstance(b(),(Stretch,Beam)) else (False,)))
    for n,b in THINGS.items():
        if len(sys.argv)<2 or any(a in n for a in sys.argv[1:]): m=Model(n); m.skinned=False; b(m); m.save(False)
