"""The Undercroft: the cellars under the abbey, where one sees only as far as one's lamp reaches. Squat pillars of which no two are equally thick, walls of low crooked arches with what was put away in them
(skulls, bowls, casks, somebody), earth and roots that come in over them. Free walls of the map are what fills a cellar: casks on their bed, bones stacked like firewood, crocks in a trough, a length of
the vault that came down in one piece and lies there like the ribs of something that has eaten nothing. Whatever there is lies within a few steps of the ways: further off nobody sees it.
Laid round the ground by edges.py. `python3 undercroft.py [name]` writes the meshes. Nothing in here is solid: what stops feet are the edges in the game's data."""
import json
import numpy as np
from kit import *
from oldhouses import *
from halls import Stretch,Beam,crooked
from cloisters import ashlar,join,scratched,drum
from graves import spoonlet,pebble,slabp
from hightable import rib,part,within,quad,stack,dead,taper,cloth,kept
import cloisters,edges,placeprops
from edges import dealt,turned
OLD=('stone','statue','stone','wall','dust'); DIM=('wall','stone','wall'); CLAY=('rust','wicker','leather')
bow=lambda x,h:h*max(0.,1-x*x)**.5       # a round arch, low and broad: nobody down here ever needed more
# ---------------------------------------------------------------------------------------------------------------- what the cellar is made of
def wedges(m,c,w,y,h,seed,keep=lambda t:True,z=.08,tone=1.,d=(.28,.42),deep=.34,n=None):      # the stones of an arch: broad, none as long as the next, one or two have slipped
    r=RNG(seed); n=n or int(r.integers(7,10)); T=np.linspace(0,PI,n+1)+np.concatenate([[0],r.normal(0,.035,n-1),[0]]); M=A((c,y-.5*w))
    for i in range(n):
        if not keep((T[i]+T[i+1])/2/PI*2-1): continue
        q=r.uniform(*d); slip=-r.uniform(.04,.10) if r.random()<.16 else 0; P=[A((c-w*np.cos(t),y+h*np.sin(t)+slip)) for t in(T[i]+.018,T[i+1]-.018)]; N_=[unit(np.append(p-M,0))[:2] for p in P]; a,b=P; a2,b2=a+N_[0]*q,b+N_[1]*q; o=z+r.uniform(0,.06); bi=tone+r.choice((-.5,-.1,.2,.45)); ra=r.choice(('statue','dust','stone','statue'))
        raw(m,[(*a,o),(*b,o),(*b2,o),(*a2,o)],[[0,1,2],[0,2,3]],ra,bi,(0,0,1)); raw(m,[(*a2,o),(*b2,o),(*b2,o-.12),(*a2,o-.12)],[[0,1,2],[0,2,3]],ra,bi+.8,(0,1,.3)); raw(m,[(*a,o),(*b,o),(*b,o-deep),(*a,o-deep)],[[0,1,2],[0,2,3]],'wall',-.9,(-N_[0][0],-N_[0][1]+.2,0))
def skull_(m,c,s,r,sing=False,tone=.0,tilt=None):      # one of many: a hump of six faces, two holes, a jaw. `sing`: the mouth stands open
    c=A(c,float); t=r.normal(0,.16) if tilt is None else tilt; M=rx(-36)@rz(np.degrees(t)); P=lambda x,y,z:c+M@A((x*s,y*s,z*s)); n=7; T=np.linspace(0,2*PI,n,endpoint=False)+.4; bi=tone+.85+r.choice((-.5,-.2,0,.2)); ra='bone'
    V=[P(-.04,.20,.42)]+[P(.50*np.cos(a),.16+.50*np.sin(a),.02) for a in T]; raw(m,V,[[0,i+1,(i+1)%n+1] for i in range(n)],ra,[bi-.9+.55*np.sin(a+.4)-.25*np.cos(a) for a in T],(0,0,1)); d=.26 if sing else .05
    raw(m,[P(-.30,-.16,.22),P(.30,-.16,.22),P(.22,-.42-d,.24),P(-.22,-.42-d,.24)],[[0,1,2],[0,2,3]],ra,bi-.75,(0,0,1))
    for q in (1,-1): raw(m,[P(q*.21-.12,.10,.46),P(q*.21+.12,.10,.46),P(q*.20+.09,-.10,.44),P(q*.20-.09,-.10,.44)],[[0,1,2],[0,2,3]],'ink',2.,(0,0,1))
    sing and raw(m,[P(-.11,-.28,.30),P(.11,-.28,.30),P(.09,-.52,.32),P(-.09,-.52,.32)],[[0,1,2],[0,2,3]],'ink',2.,(0,0,1))
def knob(m,x,y,z,s,r,tone=0.): bi=tone+.5+r.choice((-1.1,-.6,-.2,.1)); T=np.linspace(0,2*PI,6)[:-1]+r.uniform(0,1); raw(m,[(x,y,z+s*.5)]+[(x+s*np.cos(a),y+s*.9*np.sin(a),z) for a in T],[[0,i+1,(i+1)%5+1] for i in range(5)],'bone',[bi-1.+.5*np.sin(a) for a in T],(0,0,1))      # the end of a long bone, seen from before
def cask(m,c,R,L,r,tone=0.,nu=9,tap=False,stove=False,back=False):     # it lies along z, its head towards us: staves, two hoops, a bottom of four boards
    c=A(c,float); t=r.uniform(0,.6); Z=(-L/2,-L/6,L/6,L/2); W=(.84,1.,1.,.84); T=np.linspace(0,2*PI,nu,endpoint=False)+t; ring_=lambda z,q:[c+(R*q*np.cos(a),R*q*np.sin(a),z) for a in T]; bias=tone+r.uniform(-.25,.3)
    V=[p for z,q in zip(Z,W) for p in ring_(z,q)]; F=[];B=[]; gone=int(r.integers(nu)) if stove else -1
    for j in range(3):
        for i in range(nu): F+=[[j*nu+i,j*nu+(i+1)%nu,(j+1)*nu+(i+1)%nu],[j*nu+i,(j+1)*nu+(i+1)%nu,(j+1)*nu+i]]; B+=[bias+(-.35,0,.35)[(i*7+int(t*9))%3]]*2
    V=A(V); F=A(F); n_=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); x=(n_*(V[F].mean(1)-c)*[1,1,0]).sum(1)<0; F[x]=F[x][:,::-1]; raw(m,V,F,'wood',B)
    for z,q in ((-L*.30,.965),(L*.30,.965),(L*.455,.875)): P=ring_(z-.028,q*1.03)+ring_(z+.028,q*1.03); f=A([[i,(i+1)%nu,nu+(i+1)%nu] for i in range(nu)]+[[i,nu+(i+1)%nu,nu+i] for i in range(nu)]); P=A(P); n_=np.cross(P[f[:,1]]-P[f[:,0]],P[f[:,2]]-P[f[:,0]]); x=(n_*(P[f].mean(1)-c)*[1,1,0]).sum(1)<0; f[x]=f[x][:,::-1]; raw(m,P,f,'iron',1.5)
    for s in ((1,-1) if back else (1,)):
        H=R*.80; E=np.linspace(-H,H,5); z=c[2]+s*(L/2-.05); raw(m,[c+(R*.84*np.cos(a),R*.84*np.sin(a),s*(L/2-.05)) for a in T]+[c+(0,0,s*(L/2-.05))],[[nu,i,(i+1)%nu] for i in range(nu)],'ink',1.5,(0,0,s))
        for k,(p,q) in enumerate(zip(E,E[1:])):
            if k==gone%4 and stove: continue
            f=lambda y:np.sqrt(max(0,H*H-y*y)); p,q=p+.008,q-.008; a,b=f(p*.97),f(q*.97); raw(m,[(c[0]+y_,c[1]+x_,z+s*.012) for x_,y_ in((p,-a),(p,a),(q,b),(q,-b))],[[0,1,2],[0,2,3]],'wood',bias+.15+(.35,-.2,.1,-.4)[k],(0,0,s))
    if tap: m.add(tube([c+(0,-R*.55,L/2-.06),c+(0,-R*.55,L/2+.10),c+(0,-R*.66,L/2+.12)],[.035,.03,.022],5),'bronze',bias=.6)
def crock(m,c,s,r,ramp=None,lid=None):   # clay, thrown by somebody in a hurry
    c=A(c,float); l=r.normal(0,.03,2); k=r.uniform(.85,1.15); P=[(0,.62),(.22,.92),(.62,1.),(.95,.62),(1.08,.70)]; m.add(tube([c+(l[0]*y*2,y*s*1.5*k,l[1]*y*2) for y,_ in P],[w*s*.62 for _,w in P],7),ramp or str(r.choice(CLAY)),bias=r.uniform(-.1,.7)); t=c+(l[0]*2.1,1.085*s*1.5*k,l[1]*2.1)
    m.add(ell(t,(s*.36,.008,s*.34),nu=7,nv=3),'ink' if not lid else 'wood',bias=1.2)
def root(m,P,w,r,ramp='bark',tone=.9,twigs=2): # it has come down through the joints, thinner the further it has got
    P=[A(p,float) for p in P]; n=len(P); m.add(tube([p+r.normal(0,.03,3)*(0<i<n-1) for i,p in enumerate(P)],[w*(1-.82*i/(n-1)) for i in range(n)],5),ramp,bias=tone+r.uniform(-.3,.3))
    for _ in range(twigs): i=int(r.integers(1,n)); p=P[i]; d=A((r.choice((-1,1))*r.uniform(.14,.34),-r.uniform(.10,.34),r.uniform(.0,.08))); m.add(tube([p,p+d*.6+(0,.03,0),p+d],[w*.35,w*.24,.006],4),ramp,bias=tone+r.uniform(-.2,.4))
def fill(m,W,top,seed,r,back=2.3,a=0.,up=.30):      # what lies on the vault: earth, as deep as the abbey is old, with stones in it. Over the wall one sees the cut through it
    g=noise(seed,1.2); n=max(3,round((W-a)/.62)); U=np.linspace(a,W,n+1); rows=[(-.16,0.,.0),(-.55,up*.75,.4),(-1.25,up,1.),(-back,up*.5,1.)]
    P=A([[(u+(.10*g([u*2,j,0]) if 0<i<n else 0),top(u)-.10+h+.13*k*g([u*1.3,j*1.7,4]),z+.10*k*g([u,j*2,8])) for i,u in enumerate(U)] for j,(z,h,k) in enumerate(rows)]); V,F,C=cells(P); raw(m,V,F,'earth',[(1.1,.25,-1.0)[j]+.5*g([i*1.9,j*2.3,1]) for j,i in C],(0,1,.3))
    for _ in range(int(W*.9)): u=r.uniform(a+.2,W-.2); z=r.uniform(-.9,-.2); pebble(m,(u,top(u)+.02+up*.7*min(1,-z*1.4),z),r.uniform(.07,.16),r,OLD)
def halfpier(m,x,y,r,w=.34,z=.02,ribs=((0,1),(.9,.5),(-.9,.5)),R=1.35,base=True):      # between two arches: thick, short, worn, and what is left of the ribs that went out from it over the room
    l=r.normal(0,.05); q=w*r.uniform(.86,1.16); m.add(tube([(x,.0,z),(x+l*.5,y*.5,z),(x+l,y-.16,z)],[q*1.02,q*.92,q*.96],8,flat=.85),str(r.choice(('stone','statue'))),bias=.55+r.uniform(-.2,.3)); m.add(tube([(x+l*.5,y*.5-.012,z),(x+l*.5,y*.5+.012,z)],[q*.94]*2,8,flat=.85),'wall',bias=-.8)
    if base: brick(m,(x,.10,z),(q*1.22,.12,q*.95),(0,r.uniform(-5,5),r.uniform(-3,3)),'stone',.3)
    m.add(tube([(x+l,y-.18,z),(x+l,y-.04,z),(x+l,y+.10,z)],[q*.98,q*1.20,q*1.36],8,flat=.85),'statue',bias=.5); brick(m,(x+l,y+.14,z),(q*1.42,.06,q*1.12),(0,r.uniform(-4,4),r.uniform(-4,4)),'dust',.8)
    for d in ribs:
        if r.random()<.80: rib(m,(x+l+.10*d[0],y+.16,z+.06*d[1]),d,R,r.uniform(.30,.66),r,.13,.8)
# ---------------------------------------------------------------------------------------------------------------- what was put away behind the arches
def inside(m,kind,c,w,y,h,seed,r):       # c: its middle, w: half its breadth, y: where the arch begins, h: how high it rises. All of it lies behind z=0
    top=lambda x:y+bow((x-c)/w,h); dark=lambda z,b=.9:quad(m,[(c-w-.05,0,z),(c+w+.05,0,z),(c+w+.05,y+h+.05,z),(c-w-.05,y+h+.05,z)],'ink',b)
    if kind=='skulls':                   # laid in rows between the long bones, by size, as it was kinder to those who had to do it
        dark(-.30); v=.14; row=0; s=.285
        while v<y+h-.10:
            if row%4==3: [knob(m,x,v+.02,-.14,.052,r) for x in np.arange(c-w+.06,c+w-.03,.115) if v+.06<top(x) and r.random()<.93]; v+=.125
            else: [skull_(m,(x+r.normal(0,.012),v+.09+r.normal(0,.010),-.20),s*r.uniform(.92,1.06),r,tone=-.1-.35*(v<.4)) for x in np.arange(c-w+.16+.08*(row%2),c+w-.12,.295) if v+.24<top(x) and r.random()<.95]; v+=.27
            row+=1
    if kind=='bowls':                    # a bowl for each of those who lie next door: washed, put away, never asked for again
        dark(-.42); n=int((y+h-.35)/.42)
        for j in range(n):
            v=.30+.42*j; e=w*min(1,max(.25,(1-max(0,(v+.16-y)/h)**2))**.5)-.05; t=r.normal(0,.03); timber(m,(c-e,v-t,-.16),(c+e,v+t,-.16),.06,.34,(0,0,1),1.2,r=r,seg=3,bend=.01); x=c-e+.17
            while x<c+e-.12:
                u=r.random(); y_=v+.03+t*(x-c)/e
                if u<.40: stack(m,(x,y_,-.14),int(r.integers(2,4)),.125,r)
                elif u<.86: bowl(m,(x,y_,-.14),.125,r,u>.74)
                x+=r.uniform(.29,.38)
    if kind=='casks':
        dark(-.95); R=w/2.35; [cask(m,(c+q*R*2.06+r.normal(0,.02),R*1.02+.06,-.44),R*r.uniform(.94,1.02),.85,r,tap=q==0,stove=q==1) for q in(-1,0,1)]; [cask(m,(c+q*R*1.03+r.normal(0,.03),R*2.80+.06,-.50),R*r.uniform(.84,.92),.80,r) for q in(-1,1) if R*3.5<y+h]; bowl(m,(c,.02,.12),.13,r)
        timber(m,(c-w,.05,-.10),(c+w,.05,-.10),.12,.10,(0,0,1),.5,r=r,seg=2)
    if kind in('dark','sitter'):         # it goes on behind there. Nobody has been sent to see how far
        dark(-1.4,.7); q=[(c-w,.0,-.1),(c+w,.0,-.1),(c+w*.8,.0,-1.4),(c-w*.8,.0,-1.4)]; quad(m,q,'wall',-1.9,(0,1,0)); [quad(m,[(c+s*w,0,-.05),(c+s*w*.8,0,-1.4),(c+s*w*.8,y+h*.5,-1.4),(c+s*w,y,-.05)],'wall',-1.6+.5*(s<0),(-s,0,0)) for s in(1,-1)]
        if kind=='sitter': dead(m,c+.05,.34,-.62,seed+3,int(r.integers(0,3)),'shroud' if seed%2 else 'leather',-.9 if seed%2 else .1); brick(m,(c,.15,-.62),(.62,.16,.34),(0,3,0),'stone',-.2); bowl(m,(c-.62,.02,-.14),.13,r); bowl(m,(c-.28,.02,-.05),.12,r,True)
        else: [quad(m,[(c-w*.72,.02-.0*k,-.18-.30*k),(c+w*.72,.02,-.18-.30*k),(c+w*.72,.02,-.44-.30*k),(c-w*.72,.02,-.44-.30*k)],'stone',-.4-.75*k,(0,1,0)) for k in range(3)]; [skull_(m,(c+w*.55,.14,-.20),.24,r)]
    if kind=='brick':                    # walled up, from this side. Something has taken out a few stones, from the other
        hx,hy=c+r.uniform(-.3,.3),r.uniform(.75,1.0); dark(-.45); ashlar(m,c-w,c+w,0,lambda u:top(u)+.04,seed+1,z=-.20,skip=lambda u,v:np.hypot((u-hx)/.40,(v-hy)/.34)<1,tone=-.35,ramps=('rust','leather','wall','rust','bark'),big=.72,moss=.03,high=y+h); [brick(m,(hx+r.uniform(-.6,.6),.07,r.uniform(.02,.20)),(.13,.07,.08),(0,r.uniform(0,90),r.uniform(-9,9)),'rust',.4) for _ in range(5)]; scratched(m,c-w*.75,y+.05,seed+2,z=-.13)
    if kind=='roots':                    # the yew in the court has looked for water for seven hundred years, and here it has found some
        dark(-.5); ashlar(m,c-w,c+w,0,lambda u:min(top(u),.35+.5*abs(u-c)/w),seed+1,z=-.20,tone=-.5,ramps=DIM,moss=.12,high=.95)
        for k in range(5): x=c+w*r.uniform(-.85,.85); e=c+w*r.uniform(-1.,1.); root(m,[(x,top(x)+.15,-.10),(x+(e-x)*.3,(y+h)*.72,.04),(x+(e-x)*.6+r.normal(0,.1),(y+h)*.42,-.02),(e,.30,.06),(e+r.uniform(-.3,.3),.04,.20)],r.uniform(.07,.14),r,twigs=2)
    if kind=='shore':                    # somebody meant to come back and do it properly
        dark(-.75); rubble(m,c,-.45,w*.9,.35,.9,0,seed+1); [brick(m,(c+w*r.uniform(-.8,.8),r.uniform(.15,.95),-.38+r.uniform(-.1,.1)),(r.uniform(.12,.22),.10,.13),(r.uniform(-20,20),r.uniform(-40,40),r.uniform(-25,25)),r.choice(OLD),.0+r.uniform(-.6,.4)) for _ in range(9)]
        a,b=c-w*.72,c+w*.70; timber(m,(a,-.02,-.02),(a+.10,y+h*.55,.0),.20,.18,(0,0,1),.9,r=r); timber(m,(b,-.02,.0),(b-.16,y+h*.50,.02),.17,.17,(0,0,1),.6,r=r); timber(m,(a-.15,y+h*.60,.04),(b+.12,y+h*.50,.05),.21,.18,(0,0,1),1.2,r=r); timber(m,(a+.16,.95,.06),(b-.25,y+h*.48,.08),.12,.10,(0,0,1),1.5,r=r); [brick(m,(q,.05,.02),(.20,.06,.16),(0,r.uniform(-20,20),0),'wood',.4) for q in(a,b)]
    if kind=='niche':                    # solid, but for a place for a light; and who was on duty here has counted
        ashlar(m,c-w,c+w,0,lambda u:top(u)+.04,seed+1,z=-.16,skip=lambda u,v:abs(u-c)<.34 and .70<v<1.30,tone=-.35,ramps=DIM+('stone',),big=1.15,moss=.05,high=y+h); quad(m,[(c-.38,.66,-.36),(c+.38,.66,-.36),(c+.38,1.34,-.36),(c-.38,1.34,-.36)],'ink',1.2); brick(m,(c,.66,-.06),(.44,.06,.20),(0,0,r.uniform(-4,4)),'statue',.9); skull_(m,(c-.16,.82,-.20),.25,r); [taper(m,c+x,.72,-.12+.04*(x>.1),q,r) for x,q in((.06,.20),(.17,.11),(.26,.16))]; scratched(m,c+.48,1.12,seed+5,z=-.08); m.add(tube([(c+.1,.64,-.02),(c+.11,.45,.0),(c+.10,.30,-.02)],[.03,.022,.006],4),'wax',bias=-.1)
def vault(name,bays,seed,H=2.75,lean=.0,sag=.20,ends=(1,1),marks=(),roots=2,earth=True,thick=None,y=(.78,1.0),crown=0.):
    """a stretch of the cellar's wall. bays: (breadth, what is behind its arch). thick: so broad is it if it stands free (one sees its top, and no earth)"""
    W=sum(b for b,_ in bays); s=Stretch(name,W,H,seed,lean,sag,.02,.10); m=s.m; r=s.r; e=noise(seed+5,1.3); X=np.concatenate([[0],np.cumsum([b for b,_ in bays])]); top=lambda u:H+.16*e([u*.9,0,0])+crown*(1-abs(2*u/W-1)**2); O=[((a+b)/2,(b-a)/2-.40,r.uniform(*y)) for a,b in zip(X,X[1:])]; O=[(c,w,q,min(H-.72-q,w*r.uniform(.78,.95))) for c,w,q in O]
    hole=lambda u,v:any(abs(u-c)<w and v<q+bow((u-c)/w,h) for c,w,q,h in O); ashlar(m,0,W,0,top,seed+1,skip=hole,tone=-.20,ramps=OLD,moss=.06,big=1.42,high=H+.25+max(0,crown),deep=thick or .34)
    for i,((c,w,q,h),(_,k)) in enumerate(zip(O,bays)): wedges(m,c,w,q,h,seed+20+i,tone=.95); inside(m,k,c,w,q,h,seed+40+10*i,r)
    for i,x in enumerate(X):
        if (i==0 and not ends[0]) or (i==len(X)-1 and not ends[1]): continue
        halfpier(m,min(max(x,.30),W-.30),(O[min(i,len(O)-1)][2]+O[max(i-1,0)][2])/2+.08,r)
    if earth:
        fill(m,W,top,seed+6,r)
        for _ in range(roots): u=r.uniform(.4,W-.4); L=r.uniform(.5,1.5); root(m,[(u,top(u)+.06,-.35),(u+.05,top(u)+.02,.06),(u+r.normal(0,.15),top(u)-L*.5,.14),(u+r.normal(0,.22),top(u)-L,.12)],r.uniform(.045,.085),r)
    [scratched(m,x,v,seed+70+i,z=.09) for i,(x,v) in enumerate(marks)]; kept(m); return s
def stub(name,W,seed,H=1.25):            # where somebody could stand behind it: the same wall, and its arches have gone
    s=Stretch(name,W,H,seed,.0,.10,.02,.10); m=s.m; r=s.r; e=noise(seed+5,1.5); top=lambda u:H*.86+.30*e([u*1.1,0,0]); ashlar(m,0,W,0,top,seed+1,tone=-.15,ramps=OLD,moss=.10,big=1.35,high=H*1.3,deep=.5); x=.45
    while x<W: halfpier(m,x,min(top(x)+.12,1.1),r,.30,ribs=((0,1),(.9,.4))[:1+(r.random()<.5)],R=.9); x+=r.uniform(1.9,2.6)
    kept(m); return s
def kerb(name,W,seed,gone=.35):          # to the south, and round water: the lowest course of a wall, sunk, tipped, as high as a knee at most
    s=Stretch(name,W,1.,seed,0,.0,.02,.10); m=s.m; r=s.r; e=noise(seed+5,1.1); ashlar(m,0,W,0,lambda u:.24+.05*e([u*2,0,0]),seed+1,tone=-.15,ramps=OLD,deep=.46,moss=.10,big=1.1,high=.3,back=False); u=.0
    while u<W-.25:
        w=min(r.uniform(.42,.90),W-u); c=u+w/2; u+=w; r.random()<gone or brick(m,(c,.34+.03*e([c*2,0,0]),-.20),(w/2-.012,.10,.25),(r.uniform(-5,5),r.uniform(-5,5),r.uniform(-5,5)),str(r.choice(OLD)),.35+r.uniform(-.4,.4))
    quad(m,[(0,0,-.46),(W,0,-.46),(W,.22,-.46),(0,.22,-.46)],'wall',-.9,(0,0,-1)); return s
def flank(name,L,seed,H=.85,props=1):    # a wall one looks along; where the vault sat on it there are stumps, and where it gave way somebody has put timber
    m=cloisters.along(name,L,seed,H); r=RNG(seed+9)
    for i in range(props):
        z=-L/2+L*(i+.5)/props+r.normal(0,.2); q=part(m,(0,0,z),(r.uniform(-3,3),r.uniform(-9,9),r.uniform(-4,4)))
        if (i+seed)%2: halfpier(q,0,r.uniform(1.15,1.4),r,.33,z=0,ribs=((1,.2),(-1,.1)),R=1.)
        else: [timber(q,(x,-.02,.0),(x*.55,1.55,.03),.17,.16,(0,0,1),.7,r=r,seg=2) for x in(-.42,.42)]; timber(q,(-.55,1.58,.03),(.58,1.64,.03),.20,.20,(0,0,1),1.2,r=r,seg=2); timber(q,(-.3,.5,.1),(.3,1.3,.1),.10,.08,(0,0,1),1.5,r=r,seg=1)
        join(m,q)
    return m
# ---------------------------------------------------------------------------------------------------------------- free walls: what fills a cellar, 1.1 m broad. They are seen from any side but the back
def casks(name,W,seed,two=.45):          # on their bed, head by head; a second row lies on some, and one has run out: for whom?
    s=Stretch(name,W,1.,seed,.0,.0,.0,.0); m=s.m; r=s.r; g=noise(seed+3,.8); f=m.fit; m.fit=lambda v,b=None:(lambda v:v+np.stack([0*v[:,0],0*v[:,0],.09*g(v*[.7,0,0])],1))(f(v)); n=round(W/.92); R0=W/n/2
    for z in (-.34,.34): timber(m,(.0,.09,z),(W,.09,z),.17,.18,(0,0,1),.5,r=r,seg=5,bend=.006)
    R=[R0*r.uniform(.88,1.02) for _ in range(n)]; X=[R0*(2*i+1)+r.normal(0,.015) for i in range(n)]
    for i,(x,q) in enumerate(zip(X,R)): cask(m,(x,.17+q,r.normal(0,.04)),q,1.02*r.uniform(.92,1.04),r,tap=i%3==1,stove=r.random()<.15,nu=10)
    run=e=0
    for i in range(n-1):
        run=run+1 if r.random()<two+.25*(run>0) and run<3 else 0
        if run: q=R0*r.uniform(.72,.86); cask(m,((X[i]+X[i+1])/2,.17+R0*1.78+q*.86,r.normal(0,.05)),q,.84,r,nu=9,tap=False); e=i
    [bowl(m,(X[i],.02,.52),.12,r,r.random()<.3) for i in range(n) if i%3==1]; x=X[0]+R0*.3; taper(m,x,.17+R[0]*2-.03,.18,.14,r); taper(m,x+.13,.17+R[0]*2-.04,.10,.08,r); [brick(m,(R0*2*i+.02,.20,.50),(.08,.10,.06),(0,0,r.uniform(-20,20)),'wood',1.) for i in range(1,n)]; return s
def ossuary(name,W,seed,H=.92):          # those for whom there was no more earth, stacked like firewood: the long bones outside, the heads on top, one and all looking at who comes
    s=Stretch(name,W,1.,seed,.0,.0,.0,.0); m=s.m; r=s.r; g=noise(seed+3,.8); f=m.fit; m.fit=lambda v,b=None:(lambda v:v+np.stack([0*v[:,0],0*v[:,0],.10*g(v*[.7,0,0])],1))(f(v)); h=lambda u:H+.13*g([u*1.6,3,0])-.30*max(0,abs(2*u/W-1)-.8)/.2; zf=lambda v:.46-.10*v
    n=max(4,round(W/.5)); U=np.linspace(0,W,n+1); P=A([[(u,(h(u)-.02)*k,z*(1-.16*k)) for u in U] for z,k in((.44,0),(.44,1),(0,1.08),(-.44,1),(-.44,0))]); V,F,C=cells(P); raw(m,V,F,['ink' if j in(0,3) else 'bone' for j,_ in C],[(1.6,-2.3,-2.5,1.)[j] for j,_ in C],None if 0 else (0,1,.01)); [raw(m,[(x,0,-.44),(x,0,.44),(x,h(x)*.95,.37),(x,h(x)*1.05,0),(x,h(x)*.95,-.37)],[[0,1,2],[0,2,3],[0,3,4]],'bone',-2.6,(q,0,0)) for x,q in((.02,-1),(W-.02,1))]
    v=.10; row=0
    while v<H+.15:
        if row%3==1: [skull_(m,(x+r.normal(0,.01),v+.08,zf(v)-.02),.27*r.uniform(.94,1.06),r,tone=-.2) for x in np.arange(.15+.1*(row%2),W-.1,.285) if v+.18<h(x)]; v+=.265
        else: [knob(m,x,v,zf(v)+.01,.050*r.uniform(.85,1.15),r,-.2) for x in np.arange(.08+.05*(row%2),W-.03,.118) if v+.03<h(x) and r.random()<.96]; v+=.105
        row+=1
    for q,x in ((-1,.0),(1,W)):          # its ends: bones laid across, so that it holds
        for v in np.arange(.10,H-.10,.15): a=.40-.08*v; m.add(tube([(x+q*.03,v,-a),(x+q*.05,v+.01,a)],[.045,.045],5),'bone',bias=-1.3+r.uniform(-.5,.4))
    for x in np.arange(.18,W-.1,.31):
        for k,z in enumerate((.27,.02,-.23)):
            if r.random()<.86: skull_(m,(x+r.normal(0,.03)+.12*(k%2),h(x)+.10+.05*(k==1),z),.29*r.uniform(.9,1.1),r,tone=.1,tilt=r.normal(0,.22))
    for k in range(2+int(W>3)): x=W*(.22+.31*k)+r.normal(0,.1); taper(m,x,h(x)+.03,.40,r.uniform(.10,.20),r)
    for _ in range(4): x=r.uniform(.3,W-.3); m.add(tube([(x,.03,.54),(x+r.uniform(.2,.4),.03,.54+r.uniform(-.05,.1))],[.035,.03],4),'bone',bias=-1.)
    return s
def crocks(name,W,seed):                 # a trough for salt, hewn out of one length of stone after the other. Meat went in there once; then the crocks were put in, to have them out of the way
    s=Stretch(name,W,1.,seed,.0,.0,.0,.0); m=s.m; r=s.r; g=noise(seed+3,.8); f=m.fit; m.fit=lambda v,b=None:(lambda v:v+np.stack([0*v[:,0],0*v[:,0],.09*g(v*[.7,0,0])],1))(f(v)); u=0.
    while u<W-.1:
        w=r.uniform(1.0,1.9); w=W-u if W-u-w<.7 else w; c=u+w/2; t=r.uniform(-2,2); h=r.uniform(.44,.56); ra=str(r.choice(('statue','stone','dust'))); k=w/2-.02
        brick(m,(c,h/2,.44),(k,h/2,.09),(-3,t*.4,t),ra,.25); brick(m,(c,h/2,-.44),(k,h/2,.09),(3,t*.4,t),ra,-.1); [brick(m,(c+q*(k-.06),h/2-.01,0),(.07,h/2,.38),(0,0,t),ra,.0) for q in(1,-1)]; quad(m,[(c-k,h*.62,-.36),(c+k,h*.62,-.36),(c+k,h*.62,.36),(c-k,h*.62,.36)],'dust',-1.9,(0,1,0)); what=int(r.integers(4)) if 0<u else 0; x=u+.24; u+=w
        if what==3: brick(m,(c-.15*w,h+.06,.02),(w*.30,.055,.50),(3,r.uniform(-14,14),4),'statue',.9); bowl(m,(c-.15*w,h+.12,.05),.15,r); skull_(m,(c-.15*w+.33,h+.22,.10),.25,r); continue
        while x<c+k-.12:
            for z in (-.17,.17):
                if r.random()<.80: crock(m,(x+r.normal(0,.03),h*.62,z+r.normal(0,.03)),r.uniform(.19,.30),r,lid=r.random()<.25)
            x+=r.uniform(.34,.44)
    for _ in range(3): x=r.uniform(.3,W-.3); bowl(m,(x,.02,.66),.12,r,r.random()<.5)
    return s
def carcass(name,W,seed):                # a length of the vault has come down in one piece, and lies on its springers: ribs, the thin stones between them, and where they are gone the dark
    s=Stretch(name,W,1.,seed,.0,.0,.0,.0); m=s.m; r=s.r; g=noise(seed+3,.8); f=m.fit; m.fit=lambda v,b=None:(lambda v:v+np.stack([0*v[:,0],.06*g(v*[.8,0,0]+[0,0,5])*(v[:,1]>.3),.10*g(v*[.7,0,0])],1))(f(v)); T=np.linspace(-1.35,1.35,7); pt=lambda u,t,R=1.:A((u+.10*np.sin(t*1.4)*g([u,1,0]),max(0,1.02*R*np.cos(t)+.04*g([u*2,t,0])),.55*R*np.sin(t)/np.sin(1.35)))
    n=max(3,round(W/.88)); X=[W*(i+.0)/n for i in range(n+1)]; X[0]=.10; X[-1]=W-.10; U=np.linspace(0.04,W-.04,max(4,round(W/.44))+1); P=A([[pt(u,t,.90) for u in U] for t in T]); keep=[[g([i*1.3,j*1.1,7])<.62 and r.random()<.93 for i in range(len(U)-1)] for j in range(6)]; V,F,C=cells(P,keep); raw(m,V,F,['stone' if (i*5+j*3)%4 else 'wall' for j,i in C],[-.25+(.35,-.3,.1)[(i*7+j*11)%3] for j,i in C],(0,1,.01))
    Q=A([[pt(u,t,.72) for u in(.05,W-.05)] for t in T]); V,F,C=cells(Q); raw(m,V,F,'ink',1.2,(0,1,.01)); [raw(m,[pt(x,t,.88) for t in T]+[(x,0,0)],[[7,i,i+1] for i in range(6)],'ink',1.4,(q,0,0)) for x,q in((.06,-1),(W-.06,1))]
    for i,x in enumerate(X):             # the ribs: each in wedges; one in four has lost its back
        lost=i%4==2; T_=np.linspace(-1.42,1.42,8)
        for a,b in zip(T_,T_[1:]):
            if lost and abs(a+b)<.9: continue
            p,q=pt(x,a),pt(x,b); d=q-p; L=np.linalg.norm(d); M=np.degrees(np.arctan2(-d[1],d[2])); brick(m,(p+q)/2,(.115*r.uniform(.9,1.1),.085,L/2-.008),(M,r.uniform(-3,3),0),str(r.choice(('statue','dust','statue'))),.55+r.uniform(-.35,.35))
    for _ in range(round(W*1.6)): q=r.uniform(.08,.17); brick(m,(r.uniform(.1,W-.1),q*.4,r.choice((-1,1,1))*r.uniform(.52,.66)),(q*1.25,q*.6,q*.8),(r.uniform(-14,14),r.uniform(0,90),r.uniform(-14,14)),str(r.choice(OLD)),.2+r.uniform(-.5,.4))
    return s
# ---------------------------------------------------------------------------------------------------------------- the choir
def choir(name,seed,bays,W,H,crown=0.,t=1.2):       # it sang while they ate. When nothing was left to eat it sang on; and when nobody was left to sing, somebody has put them back in their places
    s=Stretch(name,W,H,seed,.0,.16,.0,.06); m=s.m; r=s.r; e=noise(seed+5,1.3); top=lambda u:H+.18*e([u*.9,0,0])+crown*(1-abs(2*u/W-1)**2); X=np.concatenate([[0],np.cumsum(bays)]); O=[((a+b)/2,(b-a)/2-.36) for a,b in zip(X,X[1:])]; O=[(c,w,.95+.12*(w>1.5),min(w*.92,top(c)-1.75)) for c,w in O]; q=part(m,(0,0,t/2-.10)); f=q.fit; q.fit=lambda v,_=None:m.fit(f(v)); hole=lambda u,v:any(abs(u-c)<w and .34<v<y+bow((u-c)/w,h) for c,w,y,h in O)
    ashlar(q,0,W,0,top,seed+1,skip=hole,tone=-.05,ramps=OLD,moss=.04,big=1.4,high=H+crown+.3,deep=t-.1); [wedges(q,c,w,y,h,seed+20+i,tone=1.15,z=.10) for i,(c,w,y,h) in enumerate(O)]
    for c,w,y,h in O:                    # each row a step higher than the one before it
        quad(q,[(c-w-.05,.3,-.95),(c+w+.05,.3,-.95),(c+w+.05,y+h+.05,-.95),(c-w-.05,y+h+.05,-.95)],'ink',.9); J=int((y+h-.62)/.34); brick(q,(c,.36,.02),(w+.06,.05,.14),(0,0,r.uniform(-1,1)),'statue',1.)
        for j in range(J):
            z=-.14-.15*j; v=.42+.325*j; e_=w*max(0.,1-max(0,(v+.26-y)/h)**2)**.5-.03; quad(q,[(c-w,v,z-.10),(c+w,v,z-.10),(c+w,v,z+.10),(c-w,v,z+.10)],'wall',-1.2,(0,1,0))
            for x in np.arange(-e_+.19+.10*(j%2),e_-.14,.375): r.random()<.955 and skull_(q,(c+x+r.normal(0,.012),v+.24,z),.36*r.uniform(.94,1.07),r,sing=r.random()<.90,tone=.15-.10*j,tilt=r.normal(0,.09))
        for x in np.arange(c-w+.2,c+w-.1,.42): r.random()<.7 and (bowl(q,(x,.41,.06),.10,r) if r.random()<.6 else taper(q,x,.41,.06,r.uniform(.08,.18),r))
    for i,x in enumerate(X): halfpier(q,min(max(x,.34),W-.34),1.15,r,.34,z=.04,ribs=((0,1),(.9,.5),(-.9,.5)),R=1.5)
    join(m,q); kept(m,t/2+.13); return s
# ---------------------------------------------------------------------------------------------------------------- stairs, cells, larder
def stair(name,seed,W=6.2,deep=2.5,earth=True):      # the way out: a low broad arch, and behind it steps that were worn hollow by those who carried
    H=3.5; s=Stretch(name,W,H,seed,.0,.10,.0,.06); m=s.m; r=s.r; c=W/2; w,y,h=2.12,1.35,1.35; e=noise(seed+5,1.4); top=lambda u:H-.35*abs(u-c)**1.3*.5+.16*e([u*1.3,0,0]); ashlar(m,0,W,0,top,seed+1,skip=lambda u,v:abs(u-c)<w and v<y+bow((u-c)/w,h),tone=-.05,ramps=OLD,moss=.05,big=1.4,high=H+.3,deep=.34 if earth else .9); wedges(m,c,w,y,h,seed+2,z=.16,tone=1.3,n=11); wedges(m,c,w+.34,y,h+.34,seed+3,keep=lambda t:abs(t)>.3,z=.04,tone=.5,n=13)
    for q in (1,-1): halfpier(m,c+q*(w+.42),1.25,r,.34,z=.06,ribs=((0,1),(q*.9,.5)),R=1.3)
    quad(m,[(c-w-.1,0,-deep),(c+w+.1,0,-deep),(c+w+.1,y+h,-deep),(c-w-.1,y+h,-deep)],'ink',.9); n=8 if earth else 5; z0=-.22 if earth else -.46; dz=(deep+z0-.06)/n
    for k in range(n): z=z0-dz*(k+.5); v=.11+(.17 if earth else .24)*k; a=w-.03-.03*k; U=np.linspace(-a,a,6); d=[.035*np.exp(-(x/.8)**2) for x in U]; P=A([[(c+x,v-q,z+dz/2) for x,q in zip(U,d)],[(c+x,v-q,z-dz/2) for x,q in zip(U,d)]]); V,F,C=cells(P); raw(m,V,F,'statue',[1.1-.16*k+.5*(i==2) for _,i in C],(0,1,0)); quad(m,[(c-a,v-.24,z+dz/2),(c+a,v-.24,z+dz/2),(c+a,v,z+dz/2),(c-a,v,z+dz/2)],'stone',-.5-.12*k)
    for q in (1,-1): quad(m,[(c+q*w,0,0),(c+q*(w-.2),0,-deep+.1),(c+q*(w-.2),y+h*.4,-deep+.1),(c+q*w,y+.1,0)],'wall',-.9 if q>0 else -.2,(-q,0,0))
    earth and fill(m,W,top,seed+6,r,2.0); earth and [root(m,[(u,top(u)+.05,-.3),(u+.05,top(u),.08),(u+.1,top(u)-.6,.18),(u-.05,top(u)-1.1,.16)],.07,r) for u in(.5,W-.9)]; kept(m,.26); return s
def cellwall(name,W,seed,n=3):           # the back of the novices' cells: whitewash, a peg, a niche, a count of days
    H=1.95; s=Stretch(name,W,H,seed,.01,.14,.02,.06); m=s.m; r=s.r; e=noise(seed+5,1.3); top=lambda u:H+.12*e([u*1.2,0,0]); q=part(m,(0,0,.38)); f=q.fit; q.fit=lambda v,_=None:m.fit(f(v)); N=[W*(i+.5)/n+r.normal(0,.2) for i in range(n)]; ashlar(q,0,W,0,top,seed+1,skip=lambda u,v:any(abs(u-c)<.27 and .95<v<1.40 for c in N),tone=-.25,ramps=('dust','statue','dust','stone'),moss=.05,big=1.3,high=H+.2,deep=.9)
    for i,c in enumerate(N): quad(q,[(c-.3,.9,-.16),(c+.3,.9,-.16),(c+.3,1.45,-.16),(c-.3,1.45,-.16)],'ink',1.2); bowl(q,(c,.97,-.02),.13,r,i%3==2); scratched(q,c+.55,1.35,seed+9+i,z=.09,n=5+3*i); timber(q,(c-1.15,1.42,.06),(c-.55,1.46,.06),.08,.06,(0,0,1),1.,r=r,seg=2)
    c=N[0]-.85; P=A([[(c+(.07+.05*j)*(2*i/4-1),1.44-.30*j,.14+.06*np.sin(PI*i/4)+.05*(i%2)) for i in range(5)] for j in range(4)]); V,F,C=cells(P); raw(q,V,F,'leather',[.3+(-.8 if b%2 else .3)-.2*a for a,b in C],(0,0,1)); join(m,q); kept(m,.60); return s
def larder(name,seed,bays,W): H=2.5; s=vault(name,bays,seed,H,earth=False,thick=1.1); s.m.V=[v+A((0,0,.48)) for v in s.m.V]; return s
# ---------------------------------------------------------------------------------------------------------------- things that stop feet
def flare(m,y,R,r):                      # the foot of the vault over a pillar, cut through: thin stones in two rings, rubble and earth between them, its rim broken
    n=9; T=np.linspace(0,2*PI,n,endpoint=False)+r.uniform(0,.6); P=A([[(R*k*np.cos(a),y+h*(1 if j<2 else r.uniform(.72,1.1)),R*k*np.sin(a)) for a in T] for j,(h,k) in enumerate(((0,.86),(.36,1.02),(.66,1.38)))]); V=P.reshape(-1,3); F=[[j*n+i,j*n+(i+1)%n,(j+1)*n+(i+1)%n,(j+1)*n+i] for j in range(2) for i in range(n)]; raw(m,V,[f for a,b,c,d in F for f in([a,b,c],[a,c,d])],[x for _ in F for x in[str(r.choice(('stone','wall')))]*2],[x for k,_ in enumerate(F) for x in[(-.1 if k<n else .15)+r.uniform(-.35,.35)]*2],None)
    c=A((0,y+.74,0)); top=P[2]; rim=top*[.80,1,.80]-[0,.04,0]; raw(m,np.concatenate([top,rim]),[f for i in range(n) for f in([i,(i+1)%n,n+(i+1)%n],[i,n+(i+1)%n,n+i])],'statue',[x for i in range(n) for x in[.55+r.uniform(-.4,.3)]*2],(0,1,0)); raw(m,np.concatenate([rim,[c]]),[[n,i,(i+1)%n] for i in range(n)],'earth',[-.2+.3*(i%3) for i in range(n)],(0,1,0))
def pillar(m,v):                         # 0: round and fat, its ribs still there. 1: it has settled, and is held by timber and iron. 2: built anew out of whatever lay about, a light in it. 3: it has given way
    r=RNG(3301+v); H=(1.75,1.85,1.65,.85)[v]; q=part(m,turn=((0,0,0),(2,20,5.5),(0,-9,-2.5),(0,0,4))[v])
    if v in(0,1,3):
        R=(.60,.44,.56)[min(v,2)]; brick(q,(0,.10,0),(R*1.28,.14,R*1.28),(0,r.uniform(-9,9),r.uniform(-3,3)),'stone',.1); q.add(tube([(0,.22,0),(0,.32,0),(0,.42,0)],[R*1.20,R*1.16,R*.98],10),'statue',bias=.3); y=.40
        while y<H-.08: h=min(r.uniform(.36,.56),H-y); ox,oz=r.normal(0,.022,2); k=R*r.uniform(.93,1.03); q.add(tube([(ox,y+.008,oz),(ox,y+h*.5,oz),(ox,y+h-.008,oz)],[k*.97,k,k*.97],10),str(r.choice(('stone','statue','stone'))),bias=.45+r.uniform(-.35,.35)); y+=h
        if v<2:
            q.add(tube([(0,H-.03,0),(0,H+.12,0),(0,H+.30,0)],[R*1.02,R*1.28,R*1.52],10),'statue',bias=.45); brick(q,(0,H+.36,0),(R*1.42,.075,R*1.42),(0,(4,38)[v],2),'dust',.7)
            for i,a in enumerate(np.arange(8)*PI/4+.15):
                if i in((),(1,5,6))[v]: continue
                rib(q,(R*.95*np.cos(a),H+.42,R*.95*np.sin(a)),(np.cos(a),np.sin(a)),1.45,r.uniform(.22,.62)*(1. if np.sin(a)<.5 else .7),r,.13,.55)
            flare(q,H+.42,R,r)
        else: [brick(q,(r.uniform(-.25,.25),H+.06,r.uniform(-.25,.25)),(.22,.12,.18),(r.uniform(-16,16),r.uniform(0,90),r.uniform(-16,16)),str(r.choice(OLD)),.6) for _ in range(3)]
    else:
        y=0; w=.56
        while y<H:                       # course after course, no two alike: brick, stone, a grave slab
            h=r.uniform(.15,.27); t=r.uniform(-5,5); k=w*r.uniform(.92,1.06)*(1.12 if y<.2 else 1)
            if .72<y<1.25: [brick(q,(x*k*.72,y+h/2,0),(k*.27,h/2-.006,k*.95),(0,t*.4,0),str(r.choice(OLD)),.2+r.uniform(-.4,.4)) for x in(1,-1)]
            else: a=r.uniform(.3,.7); [brick(q,((lo+hi)/2*k*2-k,y+h/2,0),((hi-lo)*k-.006,h/2-.006,k*.95),(0,t,0),str(r.choice(OLD+('rust',))),.2+r.uniform(-.4,.4)) for lo,hi in((0,a),(a,1))]
            y+=h
        quad(q,[(-.35,.7,.20),(.35,.7,.20),(.35,1.4,.20),(-.35,1.4,.20)],'ink',1.2); skull_(q,(-.13,.98,.34),.27,r); taper(q,.10,.84,.36,.22,r); taper(q,.20,.84,.42,.12,r); brick(q,(0,y+.06,0),(.74,.08,.72),(0,7,-2),'statue',.6); H=y
        for a,u in ((.5,.45),(1.9,.30),(3.3,.55),(4.9,.5)): rib(q,(.5*np.cos(a),H+.12,.5*np.sin(a)),(np.cos(a),np.sin(a)),1.45,u,r,.14,.55)
        flare(q,H+.13,.50,r)
    if v==1:                             # a strap and two struts: somebody was afraid of it
        for y in (.72,1.38): q.add(tube([(0,y-.035,0),(0,y+.035,0)],[.475,.475],10),'iron',bias=1.3)
        timber(m,(.78,-.02,.26),(.30,2.05,.14),.17,.16,(0,0,1),.9,r=r); timber(m,(-.66,-.02,.42),(-.12,1.75,.34),.15,.15,(0,0,1),.6,r=r); brick(m,(.76,.05,.28),(.20,.06,.20),(0,20,0),'wood',.4)
    join(m,q)
    if v==3: drum(m,(.58,0,.42),r,.34,.50,.7); within(m,lambda b:rib(b,(0,0,0),(1,0),1.4,.5,r,.13,.6),(-.55,.12,.35),(86,40,0)); [brick(m,(r.uniform(-.75,.75),.08,r.uniform(-.1,.75)),(.15,.08,.12),(r.uniform(-12,12),r.uniform(0,90),0),str(r.choice(OLD)),.2) for _ in range(7)]
    if v==0: [root(m,[(x,H+.85,z),(x*1.25,H+.45,z*1.2),(x*1.3+.05,H-.1,z*1.25),(x*1.2,H-.7,z*1.2)],.06,r) for x,z in((-.45,.50),(.30,.62))]
    kept(m,round_=.86); [pebble(m,(r.choice((-1,1))*r.uniform(.5,.85),.04,r.uniform(.1,.75)),r.uniform(.07,.13),r,OLD) for _ in range(5)]
def tomb(m,v):                           # a box of stone. 0: shut, and laid for him who lies in it. 1: its lid has been pushed aside, from below. 2: two bowls and nobody
    r=RNG(3401+v); t=(2,-4,3)[v]; brick(m,(0,.07,0),(1.04,.09,.58),(0,t,0),'stone',.1); [brick(m,(-.70+.47*k,.38,.40),(.215,.24,.05),(0,t*.5,r.uniform(-2,2)),str(r.choice(('stone','statue'))),.15+r.uniform(-.3,.3)) for k in range(4)]; brick(m,(0,.38,-.02),(.92,.25,.40),(0,t*.5,0),'wall',-.6)
    if v==1: quad(m,[(-.85,.64,-.38),(.85,.64,-.38),(.85,.64,.38),(-.85,.64,.38)],'ink',1.3,(0,1,0)); skull_(m,(-.50,.72,.12),.28,r); brick(m,(.28,.72,-.08),(.64,.075,.42),(4,20,-7),'statue',.6); brick(m,(-.78,.66,0),(.08,.05,.42),(0,0,0),'stone',.4)
    else: brick(m,(0,.72,0),(1.0,.085,.52),(0,t,r.uniform(-2,2)),'statue',.5)
    if v==0: within(m,lambda q:cloth(q,-.62,.66,-.36,.46,.82,3409,.34,ramp='sack',tone=-1.9),(0,0,0),(0,t,0)); bowl(m,(-.05,.84,.14),.15,r); spoonlet(m,(.16,.85,.16),80); taper(m,-.42,.84,.05,.12,r); taper(m,.48,.84,-.05,.07,r)
    if v==2: bowl(m,(-.42,.81,.10),.15,r); bowl(m,(.35,.81,.05),.15,r,True); m.add(ell((.0,.83,-.05),(.34,.05,.12),(0,6,0),nu=8,nv=4),'stone',bias=.2)
    [pebble(m,(r.uniform(-1,1),.03,r.uniform(.5,.68)),r.uniform(.05,.11),r,OLD) for _ in range(5)]
def tun(m,v=0):                          # so large that somebody had to get in to scrub it. There is a small door in its head, and it stands ajar
    r=RNG(3451+v); q=part(m,(0,0,0),(0,(4,-7)[v],(1.5,-2)[v])); cask(q,(0,1.06,-.05),.92,1.55,r,nu=13,stove=False); [brick(q,(x,.16,z),(.20,.18,.16),(0,0,-x*26),'wood',.4) for x in(-.62,.62) for z in(-.45,.45)]; [timber(q,(-.95,.07,z),(.95,.07,z),.18,.16,(0,0,1),.3,r=r,seg=2) for z in(-.45,.45)]
    z=.755; quad(q,[(-.24,.42,z),(.24,.42,z),(.24,.92,z),(-.24,.92,z)],'ink',1.8); within(q,lambda b:(brick(b,(.23,.25,.02),(.23,.25,.03),(0,0,0),'wood',1.3),brick(b,(.23,.25,.05),(.03,.22,.02),(0,0,0),'iron',1.5)),(-.24,.42,z),(0,-48,0)); timber(q,(-.80,1.18,z+.03),(.80,1.16,z+.03),.15,.05,(0,0,1),1.1,r=r,seg=2); scratched(q,-.45,1.62,3459+v,z=z+.01); join(m,q); kept(m,round_=1.16); bowl(m,(.10,.02,1.02),.15,r,v==1); m.add(ell((.10,.012,.98),(.42,.008,.26),(0,12,0),nu=9,nv=3),'plumcloth',bias=-2.)
def stall(m,v=0):                        # four seats for those who sang; who is left sits there still, with the mouth open
    r=RNG(3471+v); brick(m,(0,.08,.0),(1.24,.08,.44),(0,0,0),'wood',-.3); lean=(.02,-.03)[v]; X=np.linspace(-1.18,1.18,5)
    for i,x in enumerate(X): h=1.55+r.uniform(-.12,.22); timber(m,(x,.1,-.30),(x+lean,h,-.34),.09,.14,(0,0,1),.7,r=r,seg=2); brick(m,(x,.52,-.02),(.045,.36,.30),(0,0,r.uniform(-2,2)),'wood',.3); brick(m,(x,.90,.02),(.06,.04,.34),(0,0,0),'wood',1.1)
    for i,(a,b) in enumerate(zip(X,X[1:])):
        h=1.45-(.5 if (i,v)==(2,0) else 0); raw(m,[(a+.05,.15,-.31),(b-.05,.15,-.31),(b-.05+lean,h,-.35),((a+b)/2+lean,h+.17,-.35),(a+.05+lean,h,-.35)],[[0,1,2],[0,2,4],[2,3,4]],'wood',(-.4,.0,-.7,-.2)[i],(0,0,1)); raw(m,[(a+.05,.15,-.37),(b-.05,.15,-.37),(b-.05+lean,h,-.39),((a+b)/2+lean,h+.17,-.39),(a+.05+lean,h,-.39)],[[0,1,2],[0,2,4],[2,3,4]],'wood',-.9,(0,0,-1)); up=(i+v)%4==1; brick(m,((a+b)/2,.50 if not up else .68,-.08 if not up else -.24),((b-a)/2-.05,.035 if not up else .20,.24 if not up else .04),(0,0,r.uniform(-2,2)),'wood',1.1)
        if (i+v)%4 in(0,2): dead(m,(a+b)/2,.60,-.06,3480+v*7+i,0,'shroud' if i else 'leather',-1.1 if i else .0); skull_(m,((a+b)/2+.0,1.33,.10),.25,r,sing=True)
    timber(m,(-1.25,1.66,-.36),(1.2,1.60+lean,-.36),.13,.12,(0,0,1),1.1,r=r,seg=3)
def bay_(m):                             # one bay of it still stands as it was built: four pillars, the ribs crossed over them, and under it water in which one does not see the floor
    r=RNG(3501); H=1.35; C=[(-2.1,-1.7),(2.0,-1.8),(2.2,1.6),(-2.0,1.75)]
    for i,(x,z) in enumerate(C): l=r.normal(0,.05,2); k=.34*r.uniform(.85,1.2); m.add(tube([(x,-.1,z),(x+l[0]*.5,H*.5,z+l[1]*.5),(x+l[0],H,z+l[1])],[k*1.05,k*.95,k],9),'stone',bias=.5); m.add(tube([(x,.0,z),(x,.16,z)],[k*1.10,k*1.07],9),'moss',bias=-.9); m.add(tube([(x+l[0],H-.02,z+l[1]),(x+l[0],H+.24,z+l[1])],[k,k*1.55],9),'statue',bias=.5); brick(m,(x+l[0],H+.29,z+l[1]),(k*1.5,.06,k*1.5),(0,r.uniform(-9,9),r.uniform(-4,4)),'dust',.8)
    def arc(a,b,h,keep,w=.13,tone=.9):
        a,b=A((a[0],H+.33,a[1])),A((b[0],H+.33,b[1])); n=max(7,int(np.linalg.norm(b-a)/.36)); T=np.linspace(0,PI,n+1); P=[a+(b-a)*(1-np.cos(t))/2+A((0,h*np.sin(t)**.85,0)) for t in T]
        for k,(p,q) in enumerate(zip(P,P[1:])):
            if not keep((k+.5)/n): continue
            d=q-p; L=np.linalg.norm(d); M=np.stack([unit(np.cross((0,1,0),d)),unit(np.cross(d,np.cross((0,1,0),d))),d/L],1); V=A([[x,y_,z] for x in(-1,1) for y_ in(-1,1) for z in(-1,1)],float)*(w,w*.95,L/2-.01)@M.T+(p+q)/2+r.normal(0,.008,3); F=A([[2,6,7],[2,7,3],[0,1,3],[0,3,2],[4,7,5],[4,6,7]]); raw(m,V,F[:2],str(r.choice(('statue','dust'))),tone+.6,(0,1,0)); raw(m,V,F[2:],str(r.choice(('statue','stone'))),tone-.6+r.uniform(-.3,.3)); raw(m,V,[[1,5,7],[1,7,3],[0,4,6],[0,6,2],[0,1,5],[0,5,4]],'stone',tone-.5+r.uniform(-.3,.3))
    arc(C[0],C[1],.95,lambda t:True); arc(C[3],C[2],.95,lambda t:t<.34 or t>.72); arc(C[0],C[3],.85,lambda t:True); arc(C[1],C[2],.85,lambda t:t<.66); arc(C[0],C[2],1.35,lambda t:True,.12); arc(C[1],C[3],1.35,lambda t:t>.20,.12)
    q=part(m,(.05,H+1.70,-.02),(8,20,4)); q.add(tube([(0,-.20,0),(0,0,0),(0,.16,0)],[.20,.36,.34],9),'dust',bias=.5); join(m,q)       # the keystone: a bowl, cut upside down
    root(m,[(.1,H+1.6,.0),(.15,H+1.0,.10),(.0,H+.5,.05),(.1,H-.1,.1),(.05,.02,.1)],.05,r,twigs=4)
def afloat(m,v=0):                       # what swims there: a cask that is half full of nothing, and bowls, each with a light; somebody must have set them on the water not long ago
    r=RNG(3521+v)
    if v==0: q=part(m,(0,.0,0),(4,24,6)); cask(q,(0,.02,0),.40,1.0,r,nu=10); join(m,q); [bowl(m,(x,-.02,z),.15,r) for x,z in((.95,.5),(-.9,.3))]
    else:
        for x,z in ((0,0),(.85,.35),(-.75,.45),(.3,-.55),(-.35,1.0)): bowl(m,(x,-.02,z),.17,r); taper(m,x,.04,z,r.uniform(.08,.16),r)
# ---------------------------------------------------------------------------------------------------------------- what one steps over
def heap(m):                             # out of the vault: stones, a rib, earth; and it has brought somebody along
    r=RNG(3551); m.add(ell((0,.0,0),(1.05,.30,.62),nu=10,nv=5,cut=(0,1)),'earth',bias=-.6); [brick(m,(1.0*q*np.cos(a),.36*(1-q)+.07,.62*q*np.sin(a)),(s*r.uniform(1.,1.6),s*.62,s),(r.uniform(-18,18),r.uniform(0,180),r.uniform(-18,18)),str(r.choice(OLD)),.25+r.uniform(-.6,.5)) for s,a,q in((r.uniform(.12,.25),r.uniform(0,6.28),r.random()**.5) for _ in range(13))]; within(m,lambda q:rib(q,(0,0,0),(1,0),1.3,.55,r,.12,.6),(-.5,.22,.25),(84,14,0)); skull_(m,(.52,.20,.52),.25,r)
def skulls(m):                           # a shelf has given way; somebody has begun to put them in order, and has got as far as the third
    r=RNG(3561); [skull_(m,(-.62+.29*i,.13,.10+r.normal(0,.02)),.26,r,tilt=r.normal(0,.05)) for i in range(3)]; [skull_(m,(.45+r.normal(0,.28),.11+.14*(i>4),-.12+r.normal(0,.16)-.1*(i>4)),.25,r,tilt=r.uniform(-1.2,1.2)) for i in range(7)]; [m.add(tube([(x,.03,z),(x+.34*np.cos(a),.035,z+.34*np.sin(a))],[.034,.030],4),'bone',bias=-.9+r.uniform(-.3,.4)) for x,z,a in zip(r.uniform(-.7,.9,9),r.uniform(-.4,.45,9),r.uniform(0,6,9))]; bowl(m,(-.95,.02,.25),.13,r)
def shards(m): r=RNG(3571); q=part(m,(.1,.19,0),(0,30,84)); crock(q,(0,-.2,0),.30,r,'rust'); join(m,q); [brick(m,(r.normal(0,.5),.03,r.normal(.1,.26)),(r.uniform(.05,.12),.018,r.uniform(.04,.09)),(r.uniform(-14,14),r.uniform(0,90),r.uniform(-14,14)),str(r.choice(CLAY)),.5+r.uniform(-.4,.5)) for _ in range(11)]; crock(m,(-.72,0,-.15),.22,r,'wicker'); bowl(m,(.72,.02,.28),.13,r,True)
def runner(m,v=0):                       # a root across the floor, that has lifted a stone on its way
    r=RNG(3581+v); P=[(-1.3,.00,-.3),(-.7,.06,-.05),(-.1,.08,-.12),(.5,.06,.14),(1.1,.03,.05),(1.5,.0,.25)]; root(m,P,.085,r,twigs=0); root(m,[(-.3,.05,-.1),(.0,.05,.25),(.35,.03,.5),(.75,.0,.62)],.05,r,twigs=0); root(m,[(.5,.05,.1),(.8,.05,-.25),(1.2,.0,-.5)],.045,r,twigs=0); brick(m,(-.75,.07,.18),(.34,.035,.24),(11,r.uniform(-20,20),-9),'stone',.3); [pebble(m,(r.normal(0,.7),.03,r.normal(0,.3)),r.uniform(.05,.09),r,OLD) for _ in range(5)]
def wax(m):                              # here somebody has burnt down one light after the other, for years
    r=RNG(3591); m.add(ell((0,.0,0),(.52,.10,.34),nu=10,nv=4,cut=(0,1)),'wax',bias=-.9); m.add(ell((.14,.05,-.04),(.28,.10,.20),nu=8,nv=4,cut=(0,1)),'wax',bias=-.3); [m.add(tube([(x,.02,z),(x+r.normal(0,.01),h,z)],[.05,.034],6),'wax',bias=.5) for x,z,h in((-.26,.06,.18),(-.08,-.10,.30),(.10,.08,.15),(.22,-.07,.36),(.36,.08,.20),(-.40,-.06,.12))]
def keystone(m):                         # of the vault: a round of stone with a face that opens its mouth; the rain came through there
    r=RNG(3601); q=part(m,(0,.22,0),(28,-12,8)); q.add(tube([(0,-.20,0),(0,-.06,0),(0,.12,0)],[.24,.44,.42],10),'statue',bias=.3); q.add(ell((0,.12,0),(.36,.05,.36),nu=10,nv=3),'dust',bias=.5); [q.add(ell((x,.155,z),(a,.02,b),nu=6,nv=3),'ink',bias=1.5) for x,z,a,b in((-.13,-.08,.055,.05),(.13,-.08,.055,.05),(0,.13,.085,.10))]; join(m,q); [within(m,lambda b,a=a:rib(b,(0,0,0),(1,0),1.3,.28,r,.12,.5),(.42*np.cos(a),.10,.34*np.sin(a)),(84,-np.degrees(a),0)) for a in(.4,2.6,4.6)]; [pebble(m,(r.uniform(-.9,.9),.03,r.uniform(-.5,.6)),r.uniform(.06,.12),r,OLD) for _ in range(7)]
def fire(m):                             # a pan that was made for an ox, on three legs; what burns in it was part of a cask
    r=RNG(3611); q=part(m,turn=(0,14,2)); [q.add(tube([(.34*np.sin(a),-.02,.30*np.cos(a)),(.17*np.sin(a),.44,.15*np.cos(a)),(.30*np.sin(a),.86,.28*np.cos(a))],[.032,.026,.028],4),'iron',bias=1.7) for a in(.3,2.4,4.4)]; q.add(tube([(0,.66,0),(0,.76,0),(0,.90,0)],[.14,.30,.38],9),'iron',bias=1.2); q.add(tube([(0,.89,0),(0,.94,0)],[.385,.385],9),'iron',bias=2.3); q.add(ell((0,.94,0),(.33,.03,.33),nu=9,nv=3),'ink',bias=1)
    [brick(q,(.24*t*np.cos(a),.965+r.uniform(0,.03),.24*t*np.sin(a)),(.065,.035,.045),(r.uniform(-30,30),r.uniform(0,90),0),'ember' if k%3 else 'ink',r.uniform(-4.2,-1.8) if k%3 else 1.) for k,(a,t) in enumerate(zip(r.uniform(0,6.28,11),r.random(11)**.5))]; timber(q,(-.30,.96,.10),(.26,1.04,-.06),.07,.05,(0,1,0),.3,'bark',r=r,seg=2); join(m,q)
def stack_(m):                           # four small casks and a rope that no longer holds
    r=RNG(3621); [cask(m,(x,.245,0),.235,.60,r,nu=8,stove=x>.3) for x in(-.46,.02,.47)]; [cask(m,(x,.64,z),.215,.56,r,nu=8) for x,z in((-.22,.02),(.25,-.03))]; cask(m,(.02,1.00,.0),.19,.50,r,nu=8); m.add(tube([(-.70,.05,.20),(-.52,.55,.30),(-.02,1.21,.20),(.20,1.12,.24),(.42,.70,.31),(.52,.52,.34)],[.018]*6,4),'sack',bias=.4); brick(m,(-.70,.06,.0),(.09,.07,.20),(0,0,-20),'wood',.6)
def shelf_(m):                           # the cellarer's books: who has drunk how much, and, lower down, out of what
    r=RNG(3631); [timber(m,(x,-.02,-.04),(x+.03,1.32+r.uniform(-.06,.05),-.06),.07,.32,(0,0,1),.8,r=r,seg=2) for x in(-.66,.64)]; quad(m,[(-.64,.05,-.19),(.64,.05,-.19),(.66,1.25,-.20),(-.62,1.25,-.20)],'ink',1.1); quad(m,[(-.64,.05,-.20),(.64,.05,-.20),(.66,1.25,-.21),(-.62,1.25,-.21)],'wood',-.8,(0,0,-1))
    for j,y in enumerate((.10,.48,.86,1.25)):
        t=r.normal(0,.02); timber(m,(-.67,y-t,-.03),(.67,y+t,-.03),.05,.32,(0,0,1),1.1,r=r,seg=2); x=-.52
        if j==3: break
        while x<.55:
            if j==2 and x<.15 or j==1 and x>.1: h=r.uniform(.20,.27); w=r.uniform(.05,.08); brick(m,(x-.03,y+.03+h/2,.0),(w/2,h/2,.10),(0,0,r.choice((0,0,-9))),str(r.choice(('leather','plumcloth','rust','sack'))),r.uniform(-.6,.4)); x+=w+.015
            elif j==0: crock(m,(x,y+.03,.0),.17,r); x+=r.uniform(.24,.34)
            else: stack(m,(x,y+.03,.0),int(r.integers(1,4)),.10,r); x+=r.uniform(.24,.30)
def span(name,L,seed,whole=True):        # what is left of the vault between two pillars: one arch, with a few of the stones it carried. It gives way at a touch
    b=Beam(name,seed); r=b.r; y0,h=2.28,1.05; n=round(L/.40); T=np.linspace(0,PI,n+1); P=[A((-L/2*np.cos(t),y0+h*np.sin(t)**.8-.10*np.exp(-((np.cos(t)-.3)/.3)**2),.05*np.sin(t*3+seed))) for t in T]
    for k,(p,q) in enumerate(zip(P,P[1:])):
        u=(k+.5)/n
        if not whole and .40<u<.66: continue
        m=b.w if u<.5 else b.rr; d=q-p; L_=np.linalg.norm(d); a=np.degrees(np.arctan2(d[1],d[0])); brick(m,(p+q)/2+(0,-.03*(k%5==2),0),(L_/2-.010,.15*r.uniform(.9,1.1),.17),(0,0,a),str(r.choice(('statue','stone','dust'))),.55+r.uniform(-.4,.4)); .2<u<.85 and r.random()<.62 and brick(m,(p+q)/2+(r.normal(0,.05),.24,-.02),(L_/2*r.uniform(.6,.95),r.uniform(.06,.12),.20),(r.uniform(-5,5),r.uniform(-5,5),a+r.uniform(-6,6)),str(r.choice(OLD)),.3+r.uniform(-.4,.4))
    i=int(n*.28); root(b.w,[P[i]+(0,.25,.1),P[i]+(.05,-.1,.22),P[i]+(-.05,-.55,.20),P[i]+(.02,-.95,.18)],.05,r)
    i=int(n*.74); root(b.rr,[P[i]+(0,.25,.1),P[i]+(.05,-.1,.22),P[i]+(.1,-.40,.20)],.045,r)
    brick(b.s,(-L*.27,y0+h*.75,0),(L*.22,.14,.16),(0,0,18),'stone'); brick(b.s,(L*.27,y0+h*.75,0),(L*.22,.14,.16),(0,0,-18),'stone'); return b
MESHES=dict(
 uc_vault_a=lambda:vault('uc_vault_a',[(3.1,'skulls'),(2.9,'bowls')],3001,2.80,.01),
 uc_vault_b=lambda:vault('uc_vault_b',[(3.2,'casks'),(2.8,'dark')],3011,2.70,-.015),
 uc_vault_c=lambda:vault('uc_vault_c',[(3.0,'brick'),(3.0,'roots')],3021,2.75,.02,roots=3),
 uc_vault_d=lambda:vault('uc_vault_d',[(3.0,'shore'),(3.1,'skulls')],3031,2.65,-.01),
 uc_vault_e=lambda:vault('uc_vault_e',[(2.6,'sitter'),(2.6,'niche')],3041,2.70,.0),
 uc_vault_f=lambda:vault('uc_vault_f',[(3.0,'niche')],3051,2.60,.02),uc_vault_g=lambda:vault('uc_vault_g',[(2.3,'roots')],3061,2.60,-.02),
 uc_stub=lambda:stub('uc_stub',4.6,3071),uc_stub_b=lambda:stub('uc_stub_b',2.3,3079),
 uc_kerb=lambda:kerb('uc_kerb',2.25,3121),
 uc_side=lambda:flank('uc_side',4.5,3131),uc_side_b=lambda:flank('uc_side_b',4.5,3142),uc_side_c=lambda:flank('uc_side_c',2.25,3150,.9,0),
 uc_casks=lambda:casks('uc_casks',5.2,3201),uc_casks_b=lambda:casks('uc_casks_b',5.2,3209,.6),uc_bones=lambda:ossuary('uc_bones',5.2,3221),uc_bones_b=lambda:ossuary('uc_bones_b',5.2,3229,1.05),
 uc_crocks=lambda:crocks('uc_crocks',5.2,3241),uc_crocks_b=lambda:crocks('uc_crocks_b',5.2,3249),uc_ribs=lambda:carcass('uc_ribs',5.2,3261),uc_ribs_b=lambda:carcass('uc_ribs_b',5.2,3269),
 uc_casks_c=lambda:casks('uc_casks_c',2.6,3211,.5),uc_bones_c=lambda:ossuary('uc_bones_c',2.6,3231,.85),uc_crocks_c=lambda:crocks('uc_crocks_c',2.6,3251),uc_ribs_c=lambda:carcass('uc_ribs_c',2.6,3277),
 uc_choir_m=lambda:choir('uc_choir_m',3701,[6.4],6.4,2.9,.75),uc_choir_l=lambda:choir('uc_choir_l',3711,[2.9,3.1],6.0,2.6,.1),uc_choir_r=lambda:choir('uc_choir_r',3721,[3.1,2.9],6.0,2.6,.1),
 uc_stair=lambda:stair('uc_stair',3731),uc_stair_b=lambda:stair('uc_stair_b',3739,deep=.86,earth=False),
 uc_cell=lambda:cellwall('uc_cell',6.8,3751),uc_cell_b=lambda:cellwall('uc_cell_b',6.8,3757,2),
 uc_larder=lambda:larder('uc_larder',3761,[(2.6,'bowls'),(2.5,'casks')],5.1),uc_larder_b=lambda:larder('uc_larder_b',3771,[(2.5,'casks'),(2.6,'bowls')],5.1))
THINGS=dict(**{f'uc_pillar_{"abcd"[v]}':(lambda m,v=v:pillar(m,v)) for v in range(4)},**{f'uc_tomb_{"abc"[v]}':(lambda m,v=v:tomb(m,v)) for v in range(3)},uc_tun=tun,uc_tun_b=lambda m:tun(m,1),uc_stall=stall,uc_bay=bay_,uc_afloat=afloat,uc_afloat_b=lambda m:afloat(m,1),
 uc_heap=heap,uc_skulls=skulls,uc_shards=shards,uc_root=runner,uc_wax=wax,uc_keystone=keystone,uc_fire=fire,uc_stack=stack_,uc_shelf=shelf_)
BEAMS_=dict(beam_span=lambda:span('beam_span',6.,3651),beam_span_b=lambda:span('beam_span_b',6.,3659,False),beam_span_c=lambda:span('beam_span_c',7.9,3671,False))
FREE=('uc_casks','uc_bones','uc_crocks','uc_ribs','uc_kerb')           # seen from any side but the back: nothing of them is left out
# ---------------------------------------------------------------------------------------------------------------- round the ground
WIDE=dict(uc_vault_a=6.,uc_vault_b=6.,uc_vault_c=6.,uc_vault_d=6.1,uc_vault_e=5.2,uc_vault_f=3.,uc_vault_g=2.3,uc_stub=4.6,uc_stub_b=2.3,uc_kerb=2.25,uc_side=4.5,uc_side_b=4.5,uc_side_c=2.25)
DATA=json.load(open(D+'../../data/undercroft.json')); WAYS=[(A(p['points'],float),p['width']/2) for p in json.load(open(D+'../../assets/areas/undercroft.json'))['paths'] if len(p['points'])>1]
KEEP=[q['at'] for k in('finds','props','waypoints','people') for q in DATA.get(k,[])]+[p for e in DATA['events'] for p in e['points']]+[e['at'][:2] for e in DATA['exits']]      # where something is found, stands or breaks
def off(x,z): return min(float(np.min([np.hypot(*(a+(b-a)*np.clip(((x-a[0])*(b-a)[0]+(z-a[1])*(b-a)[1])/max((b-a)@(b-a),1e-9),0,1)-(x,z))) for a,b in zip(P,P[1:])]))-w for P,w in WAYS)      # metres to the next way
def fought(x,z,more=0.): return any(np.hypot(x-a,z-b)<r+more for g in DATA['groups'] for a,b,r in [g['zone']])
CANDLES=[]                               # (x, z, how many, how high): `lights` sets them down
class Round(edges.Pieces):
    """walls of arches to the north, with earth on them; kerbs to the south; at the sides a wall with timber under what it no longer holds; and in every step that is left over what came down"""
    seed=67; wide=WIDE; much=dict(uc_vault_f=.6,uc_vault_g=.5,uc_stub_b=.5); apart=13; beside=.28; reach=1.8; heaps=(.60,2.5); slack=1.18
    def __init__(s,what): s.what=what
    def north(s,r,c,m,L,solid,here):
        k=(int(c[0]//40)+2*int(c[1]//40))%4      # (no two parts of the cellar are alike, and no picture has more sorts in it than it can pay for)
        if solid(c,m,6.): return (['uc_vault_a','uc_vault_e','uc_vault_f'],['uc_vault_b','uc_vault_c','uc_vault_g'],['uc_vault_d','uc_vault_e','uc_vault_g'],['uc_vault_a','uc_vault_c','uc_vault_f'])[k]
        return ['uc_stub','uc_stub_b'] if solid(c,m,2.8) else ['uc_kerb']
    def moved(s,k,p,m): return p+m*next((d for x,z,d in BACK if np.hypot(p[0]-x,p[1]-z)<.9),0.)
    def after(s,r,k,p,t,m,w,scale,here):
        if k[:8]=='uc_vault' and off(*p)<9 and r.random()<.75: g=p-m*.36+t*r.uniform(-.3,.3)*w; CANDLES.append((g[0],g[1],int(r.integers(3,6)),0))
    def side(s,kind,m,c): return ['uc_kerb'] if kind=='south' else ['uc_side' if int(c[1]//64)%2 else 'uc_side_b','uc_side_c']
    def heap(s,r,v,x,z): q=round(float(np.clip(v/.62,.7,1.2)),2); return 'uc_heap',int(r.integers(360)),q,round(q*r.uniform(.85,1.2),2),q
BACK=(); CORNERS=[('uc_side_c',45.5,65,0,1,1,.8)]; NUDGE=((23.385,158.398,0,.12),(24.376,158.507,0,.12),(71.666,26.587,-.12,0))      # (steps too small for a piece of wall, and places where one would cut off a corner one can stand in)
POOL=next(b['shape']['poly'] for b in json.load(open(D+'../../assets/areas/undercroft.json'))['masses'] if b['kind']=='water')      # water in which one does not see the floor
def lay(at,rect,put,what,doors=()):
    CANDLES.clear(); rim=[tuple(A(a)+(A(b)-A(a))*u) for a,b in zip(POOL,POOL[1:]+POOL[:1]) for u in np.arange(0,1,.1)]
    def nudged(k,x,z,*a): d=next((q[2:] for q in NUDGE if np.hypot(q[0]-x,q[1]-z)<.6),(0,0)); put(k,x+d[0],z+d[1],*a)
    edges.lay(Round(what),at,rect,nudged,[(20.9,7.,27.1,10.4)],doors,water=[rim]); put('uc_stair',24.,9.94,0); put('uc_stair_b',172.,14.32,0); mid=A(POOL).mean(0); r=RNG(71)
    for a,b in zip(POOL,POOL[1:]+POOL[:1]):      # a kerb round the pool, its back to the water
        a,b=A(a,float),A(b,float); L=np.hypot(*(b-a)); t=(b-a)/L; n=A((-t[1],t[0])); n=-n if (mid-a)@n>0 else n; t=A((n[1],-n[0])); a,b=(a,b) if (b-a)@t>0 else (b,a); of,s=dealt(L,['uc_kerb'],r,[],WIDE); u=0.
        for k in of: w=WIDE[k]*s; p=a+t*(u+w/2); u+=w; put(k,p[0],p[1],round(turned(t),1),round(s*1.02,3),r.uniform(.95,1.15),1)
    for q in (('uc_bay',110.3,100.2,8),('uc_afloat',112.4,103.0,30),('uc_afloat_b',107.2,102.6,0),('uc_afloat_b',113.4,97.6,140),*CORNERS): put(*q)
    CANDLES.extend([(107.2,102.6,3,.06),(113.4,97.6,3,.06),(151.5,128.1,2,0),(156.4,125.2,2,0),(164.5,125.1,2,0),(169.6,133.2,2,0),(27.5,64.9,2,0),(19.2,63.5,2,0)])
# which of the free walls is what: where it begins (x, z) in metres of the map. From none does one see a second of its kind
KINDS={'casks':((32,20),(44,74),(85,107),(110,85),(128,79),(19,139),(163,105),(63,135)),'bones':((27,32),(63,74),(68,118),(90,88),(154,52),(73,15),(41,147),(179,99)),'crocks':((47,52),(36,100),(100,96),(156,31),(13,123),(43,13)),'ribs':((52,41),(51,109),(55,133),(124,68),(163,39),(99,115),(105,137))}
def standing(x0,z0,x1,z1,t,seed=0):      # a wall that stands free: (mesh, x, z, yaw, sx, sy, sz, height) ...
    L=np.hypot(x1-x0,z1-z0); a,b=A((x0,z0),float),A((x1,z1),float); d=(b-a)/L; r=RNG(int(abs(x0*7+z0*13+x1))+seed); out=[]; mid=(a+b)/2; here=lambda x,z:min(np.hypot(x-x0,z-z0),np.hypot(x-x1,z-z1))<1.6; up=abs(d[0])<.3
    if not up and d[0]<0 or up and ((b-a)[0]*0+A((-d[1],d[0]))@(min((P[i] for P,_ in WAYS for i in range(len(P))),key=lambda q:np.hypot(*(q-mid)))-mid))<0: a,b,d=b,a,-d
    k=next((k for k,v in KINDS.items() if any(here(*q) for q in v)),None)
    if here(133,39): of,s=['uc_choir_l','uc_choir_m','uc_choir_r'],L/18.4; wide=dict(uc_choir_l=6.,uc_choir_m=6.4,uc_choir_r=6.)
    elif z0==z1==14: of,s=['uc_larder','uc_larder_b'],L/10.2; wide=dict(uc_larder=5.1,uc_larder_b=5.1); of=of[::-1] if x0>170 else of
    elif z0==z1==62: of,s=['uc_cell','uc_cell_b','uc_cell'],L/20.4; wide=dict(uc_cell=6.8,uc_cell_b=6.8)
    elif k: n=max(1,round(L/2.6)); of=[f'uc_{k}'+('_b' if int(x0)%2 else '') for i in range(n//2)]+[f'uc_{k}_c']*(n%2); of=of[::-1] if int(z0)%2 else of; s=L/n/2.6; wide={q:2.6 if q.endswith('_c') else 5.2 for q in of}; CANDLES_ON.append((k,mid,d,L))
    else: of,s=dealt(L,['uc_side','uc_side_b','uc_side_c'],r,[],WIDE); wide=WIDE
    u=0.
    for q in of:
        w=wide[q]*s; p=a+d*(u+w/2); u+=w
        if q[:7]=='uc_side': out.append((q,p[0],p[1],round(float(np.degrees(np.arctan2(d[0],d[1]))),1),round(t/.74,2),r.uniform(.95,1.1),round(s*1.02,3),0))
        else: out.append((q,p[0],p[1],round(turned(d),1),round(s,3),1,1,0))
    return out
CANDLES_ON=[]                            # (what, where, along, how long): somebody has put lights on some of them
# ---------------------------------------------------------------------------------------------------------------- what the old things are made of here
SWAP=dict(cask_stack=['uc_tun','uc_tun_b'],choir_stall=['uc_stall'],brazier=['uc_fire'],lantern=['gr_lamp'],candle_stand=['sc_stand'],barrel=['sc_barrel'],coffin=['sc_coffin'],trestle_table=['gh_table'],table_linen=['gh_table'],pallet=['gh_bed_b'],
 skull_heap=['uc_skulls'],chalk_ring=['uc_wax'],crock_broken=['uc_shards'],habit_heap=['oh_bowls'],bowls_tied=['oh_bowls'],angel_down=['uc_keystone'],bones=['gr_bones'])
BREAKS=dict(br_stack='uc_stack',br_shelf='uc_shelf',br_crate_b='br_crate',br_sack_b='br_sack',br_jar_b='br_jar',sc_barrel='br_barrel')      # (what has been put there for breaking)
NAVE=((56,54),(62,54),(70,54),(76,54),(56,70),(62,70),(70,70),(76,70),(111,25),(118.7,26.9))      # (what is left of the vault springs from these, so they are whole)
OVER=[('beam_span',59,54,0,1),('beam_span_b',73,54,0,-1),('beam_span_b',59,70,0,1),('beam_span',73,70,0,-1),('beam_span_c',114.85,25.94,-13.7,1)]
def swap(place):
    n=0
    for p in place:
        was,x,z=p[0],p[1],p[2]
        if was=='vault_pillar':
            k=int(x*3+z*5)%8; v='a' if any(np.hypot(x-a,z-b)<1 for a,b in NAVE) else ('aabaabaa','ccdcccdc')[(int(x//40)+int(z//40))%2][k]; p[0]='uc_pillar_'+v; p[3]=int(x*37+z*11)%360 if v in 'ad' else int(x*7+z*3)%31-15; q=(.94,1.0,1.06,1.)[int(x+z)%4]; p[4]=p[6]=q; p[5]=(1.,.93,1.07)[int(x*2+z)%3] if v!='a' else 1.
            if v=='c': LAMPS.append((x,z+.95))
        elif was=='tomb': p[0]='uc_tomb_'+'abcaba'[int(x//40+z//40)%3*2+n%2]; n+=1; p[3]=(p[3]+90)%180-90
        elif was in SWAP: of=SWAP[was]; p[0]=of[int(x//7+z//5)%len(of)]
    place[:]=[p for p in place if p[0]]
LAMPS=[]
def lights(place,cluster,lamp):                # the walls that `lay` has chosen, what stands on the bones, the niches in the pillars
    for x,z,n,y in CANDLES: cluster(x,z,n,.20 if not y else .5,raised=y,r=2.5)
    for k,c,d,L in CANDLES_ON:
        if k=='bones': cluster(c[0]+d[0]*L*.2,c[1]+d[1]*L*.2+.1,3,.10,raised=1.02,r=3.)
        elif L>6.5: p=c-d*(L/2+.75); cluster(p[0],p[1],3,.16,r=2.4)
    for p in place: p[0]=='uc_wax' and cluster(p[1],p[2],2,.24,raised=.05,r=2.3)
    lamp(dict(p=[24.,1.5,11.6],r=2.8,s=2.2,k=1,cast=0,flick=1))
    for x,z in LAMPS: lamp(dict(p=[round(x,2),1.0,round(z,2)],r=2.1,s=2.4,k=1,cast=0,flick=1))
    for x,z in ((135.5,41.3),(139.6,41.5),(144.4,41.5),(148.5,41.3)): lamp(dict(p=[x,2.,z],r=3.9,s=2.9,k=1,cast=0,flick=1))
HALLS=((8,8,48,36),(50,44,82,80),(24,112,62,150),(88,10,120,36),(124,38,160,70),(156,8,188,34),(144,118,178,152),(10,58,42,84))      # (where there were rooms the floor is of slabs; between them it is what the feet have made of it)
def patched(A_,seed=97):
    r=RNG(seed); out=[]; spot=lambda kind,x,z,a,b:out.append(dict(kind=kind,shape=dict(poly=[list(p) for p in blob(x,z,a,b,int(r.integers(1e6)))])))
    base=[dict(q) for q in A_['ground']][:1]; base[0]=dict(base[0],kind='mud')
    for x0,z0,x1,z1 in HALLS:
        for x in np.arange(x0+2.5,x1,4.6):
            for z in np.arange(z0+2,z1,3.6): r.random()<.90 and spot('flagstone',x+r.normal(0,.6),z+r.normal(0,.5),r.uniform(2.9,4.2),r.uniform(2.2,3.2))
    for _ in range(330):
        x,z=r.uniform(3,193),r.uniform(5,160)
        if fought(x,z,-1): continue
        q=r.uniform(1.,2.4); spot(('cobble','flagstone','cobble','earth','flagstone','flagstone')[int(r.integers(6))],x,z,q*1.6,q)
    return base+out+[q for q in A_['ground'] if q['kind']=='mud']
def worn(A_,geo): return dict(lines=[[[[round(float(x),2),round(float(z),2)] for x,z in p['points']],round(p['width']*WAY,2)] for p in A_.get('paths',[])],spots=[])
LEFT=[]
LOW=('uc_skulls','uc_root','uc_shards','uc_wax','uc_keystone','oh_bowls')
def strew(A_,at,place,put):              # within a few steps of the ways, and never where one fights
    place[:]=[p for p in place if not(p[0] in LOW+('gr_bones',) and fought(p[1],p[2]))]; r=RNG(101); n=0
    for P,w in WAYS:
        t=np.concatenate([[0],np.cumsum(np.hypot(*np.diff(P,axis=0).T))]); side=1
        for u in np.arange(2.5,t[-1]-1,4.6):
            k=min(max(int(np.searchsorted(t,u)),1),len(P)-1); d=(P[k]-P[k-1])/(np.hypot(*(P[k]-P[k-1]))+1e-9); c=P[k-1]+d*(u-t[k-1])
            for _ in range(8):
                x,z=c+A((-d[1],d[0]))*side*(w+r.uniform(.5,3.6))+d*r.uniform(-1,1)
                if at(x,z)<1.1 or off(x,z)<.35 or fought(x,z,.6) or any(np.hypot(x-a,z-b)<1.9 for a,b in KEEP) or any(np.hypot(p[1]-x,p[2]-z)<(3.0 if p[0] in LOW else 1.7) for p in place): continue
                of=[LOW[(int(x//50)*2+int(z//50)*3+i)%6] for i in(0,1)]; near={p[0] for p in place if np.hypot(p[1]-x,p[2]-z)<9}; of=[q for q in of if q not in near] or of; q=of[int(r.integers(len(of)))]; put(q,x,z,int(r.integers(360)) if 'root' in q or q=='uc_shards' else int(r.integers(-24,25))); n+=1; break
            side=-side
    print(n,'things beside the ways')
LOOK=dict(moon_tint=[.74,.98,.90],fog_color=[.060,.085,.075],shaft_color=[.030,.050,.050])
WAY=.45; FLOOR,MOON=.1,0.; BEAMS=[dict(x=24.3,z=12.4,n=1,w=3.4,h=3.6,kind='cloud'),dict(x=172.3,z=16.6,n=1,w=3.2,h=3.4,kind='cloud'),dict(x=110.4,z=101.,n=1,w=3.0,h=4.6,kind='cloud')]; CLOUDS=3; FLOOD=.24; HOUSES=[]
def lit(name):                           # the other way round: the engine turns the normal of a face over that runs against the clock, and then lamplight falls on its back. In the open hardly anybody sees that; down here there is no other light
    f=D+f'mesh/{name}.kmsh'; b=open(f,'rb').read(); n=int.from_bytes(b[4:8],'little'); h=json.loads(b[8:8+n]); k='<u2' if h['nv']<65536 else '<u4'; z=h['ni']*int(k[2]); F=np.frombuffer(b[-z:],k).reshape(-1,3); open(f,'wb').write(b[:-z]+F[:,::-1].astype(k).tobytes())
if __name__=='__main__':
    import sys
    pick=lambda n:len(sys.argv)<2 or any(a in n for a in sys.argv[1:])
    for n,b in MESHES.items():
        if pick(n): x=b(); x.m.save(False if n.startswith(FREE) else 50) if isinstance(x,Stretch) else x.save(False); lit(n)
    for n,b in THINGS.items():
        if pick(n): m=Model(n); m.skinned=False; b(m); m.save(False); lit(n)
    for n,b in BEAMS_.items():
        if pick(n): b().save(); [lit(f'{n}_{k}') for k in 'wrs']
