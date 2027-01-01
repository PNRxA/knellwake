"""The Scriptorium: a library that somebody built by hand over three hundred years, and that nobody has kept since the silence. Shelves that sag and lean, books in sets and in
heaps, timber and plaster between them, long desks with candles grown together. Built like the rooms (halls.py) and laid like the Cloister (cloisters.py): stretches of five to
seven metres, each one mesh, bent as a whole at the end. u runs along a stretch, its foot is at z=0, what stands behind it lies at z<0.
* `bay`: one stand of shelves with a fate of its own (`full`, `thin`, `bare`: nothing but a bowl is left, `fallen`: its boards have let go, `burnt`). A book is one face, a little
  crooked, and its upper edge; between them one sees the dark (two or four triangles each, not twelve).
* `books_`: a wall of such bays to the north; `wall_`: timber and plaster on low stones between them; `low`: what is cut off towards the south; `rack`: shelves one looks along.
`lay` puts them round the ground (openland.py asks for it), `standing` makes the free walls of the map, `SWAP` says what its things are made of here, `ROOMS_` what each room has that one remembers.
`python3 stacks.py [name]` writes the meshes. Nothing in here is solid: what stops feet are the edges in the game's data."""
import numpy as np
from kit import *
from oldhouses import *
from halls import Stretch,settled,crooked
import cloisters
from cloisters import join
# bindings: what a set of volumes is bound in, and how often. Strong red is the warden's and the warnings'
HIDES=[('leather',.9,5),('bark',.6,5),('wood',.9,4),('mould',.2,4),('capeb',1.5,3),('bronze',.0,3),('plumcloth',-1.2,2),('blueblack',.0,2),('sack',-1.9,2),('moss',-.3,2),('linen',-.2,2),('must',-1.3,1),('orange',-1.2,1)]
W_=A([w for *_,w in HIDES],float); W_/=W_.sum(); CHAR=[('char',.0,6),('ink',1.5,4),('bark',-1.6,1)]
class Faces:                             # single faces gathered up, so that a wall of books is one call
    def __init__(s): s.V=[];s.F=[];s.R=[];s.B=[]
    def quad(s,p,ra,bi): k=len(s.V); s.V.extend(p); s.F.extend([[k,k+1,k+2],[k,k+2,k+3]]); s.R.extend([ra]*2); s.B.extend([bi]*2)
    def put(s,m,out=(0,.6,.8)):
        if s.F: raw(m,s.V,s.F,s.R,s.B,out)
def tomes(q,r,u0,u1,Y,z,room,gap=.10,deep=.13,tone=0.,burnt=False,low=.52,at=None):
    """books on a board from u0 to u1. Y(u): the board; room: how high one may be; they come in sets, and where one is missing its neighbours lean into the gap"""
    at=at or (lambda u,y,z:(u,y,z)); u=u0; lean=0.; hides=CHAR if burnt else HIDES; w_=None if burnt else W_
    def one(u,w,h,t,ra,bi,zz,band=None):
        a,b=u+.004,u+w-.004; ya,yb=Y(a),Y(b); s=np.tan(np.radians(t)); P=[at(a,ya,zz),at(b,yb,zz),at(b+s*h,yb+h,zz),at(a+s*h,ya+h-.004,zz)]; q.quad(P,ra,bi)
        q.quad([P[3],P[2],at(b+s*h,yb+h,zz-deep),at(a+s*h,ya+h-.004,zz-deep)],ra if r.random()<.62 else 'sack',bi+.95 if r.random()<.62 else -.7+tone)
        if band:
            for k in band: q.quad([at(a+s*h*k,ya+h*k,zz+.006),at(b+s*h*k,yb+h*k,zz+.006),at(b+s*h*(k+.07),yb+h*(k+.07),zz+.006),at(a+s*h*(k+.07),ya+h*(k+.07),zz+.006)],'gold' if not burnt else 'char',-.9)
    while u<u1-.05:
        p=r.random()
        if p<gap:                       # nobody has brought it back
            w=r.uniform(.10,.42); u+=w; lean=r.uniform(8,24) if r.random()<.7 else 0
            if u<u1-.34 and room>.2 and r.random()<.24:      # a few that lie
                h=0.
                for _ in range(int(min(r.integers(2,6),room/.06-1))):
                    ra,bi=hides[int(r.choice(len(hides),p=w_))][:2]; l,t=r.uniform(.20,.29),r.uniform(-.02,.03); a,b=u+t,u+t+l; ya,yb=Y(a)+h,Y(b)+h; bi+=tone; h+=.058
                    q.quad([at(a,ya,z+.02),at(b,yb,z+.02),at(b,yb+.05,z+.02),at(a,ya+.05,z+.02)],ra,bi+r.choice((-.3,.2))); q.quad([at(a,ya+.05,z+.02),at(b,yb+.05,z+.02),at(b,yb+.05,z-.13),at(a,ya+.05,z-.13)],ra,bi+1.)
                u+=.33; lean=0
            continue
        ra,bi,_=hides[int(r.choice(len(hides),p=w_))]; n=int(r.integers(3,9)) if p>.55 else int(r.integers(1,4)); w=r.uniform(.055,.125); h=room*r.uniform(low,.94); band=([.72] if r.random()<.5 else [.18,.72]) if n>2 and r.random()<.45 else None; row=r.choice((-.3,0,.3))
        for k in range(n):
            w1=w*r.uniform(.85,1.15); h1=h*(r.uniform(.95,1.03) if n>2 else r.uniform(.8,1.06)); h1=min(h1,room*.97)
            if u+w1>u1: break
            if n>4 and r.random()<.07: u+=w1; lean=-r.uniform(5,14); continue
            one(u,w1,h1*(np.cos(np.radians(lean))),-lean if lean>0 else lean,ra,bi+tone+row+r.choice((-.35,0,.2,.4)),z+r.uniform(-.045,.02),band); lean*=.45; lean=0 if abs(lean)<3 else lean; u+=w1
def board(q,u0,u1,Y,z0,z1,th=.045,bias=.9,ramp='wood',n=4,at=None):     # a shelf seen from the front and from above, bowed under what it has carried
    at=at or (lambda u,y,z:(u,y,z)); U=np.linspace(u0,u1,n+1)
    for a,b in zip(U,U[1:]): q.quad([at(a,Y(a)-th,z1),at(b,Y(b)-th,z1),at(b,Y(b),z1),at(a,Y(a),z1)],ramp,bias+.1); q.quad([at(a,Y(a),z1),at(b,Y(b),z1),at(b,Y(b),z0),at(a,Y(a),z0)],ramp,bias+.75)
def flatbook(m,c,a,r,s=1.,ramp=None,tone=0.,open_=False,tilt=0.):       # one that lies there; open: two pages, some lines of writing
    c=A(c,float); R=ry(a)@rx(tilt)
    if open_:
        q=Faces(); P=lambda x,y,z:tuple(c+R@A([x*s,y*s,z*s]))
        for k in (1,-1): q.quad([P(k*.0,.030,.14),P(k*.13,.045,.13),P(k*.13,.045,-.13),P(k*.0,.030,-.14)],'sack',.6+tone+.3*k); q.quad([P(k*.13,.0,.13),P(k*.145,.0,.14),P(k*.145,.0,-.14),P(k*.13,.045,-.13)],'leather',0); [q.quad([P(k*.025,.046,z+.008),P(k*(.105 if j%3 else .07),.052,z+.008),P(k*(.105 if j%3 else .07),.052,z-.010),P(k*.025,.046,z-.010)],'ink',1.) for j,z in enumerate((-.085,-.045,-.005,.035,.075))]
        q.quad([P(-.145,.0,.15),P(.145,.0,.15),P(.13,.032,.13),P(-.13,.032,.13)],'sack',-.9); q.put(m,(0,1,.2)); return
    ra,bi,_=HIDES[int(r.choice(len(HIDES),p=W_))]; ra=ramp or ra; x,z,h=.105*s*r.uniform(.8,1.25),.145*s*r.uniform(.85,1.15),.030*s*r.uniform(.7,1.5); V=[c+R@A([i*x,j,k*z]) for j in(0,2*h) for i,k in((-1,1),(1,1),(1,-1),(-1,-1))]; raw(m,V,[[4,5,6],[4,6,7]],ra,bi+.9+tone,(0,1,0)); e=int(r.integers(2)); raw(m,V,[[0,1,5],[0,5,4]],(ra,'sack')[e],(bi,-.5)[e]+tone,tuple(R@A([0,0,1]))); raw(m,V,[[1,2,6],[1,6,5]],('sack',ra)[e],(-.9,bi-.4)[e]+tone,tuple(R@A([1,0,0]))); raw(m,V,[[3,0,4],[3,4,7]],('sack',ra)[e],(-.9,bi-.4)[e]+tone,tuple(R@A([-1,0,0])))
def pile(m,c,n,r,s=1.,spread=.03,turn=24,tone=0.):                      # one on another, no edge over the next
    c=A(c,float); y=0.; a=r.uniform(0,180)
    for k in range(n): flatbook(m,c+(r.normal(0,spread),y,r.normal(0,spread)),a+r.uniform(-turn,turn),r,s,tone=tone); y+=.062*s
def leaf(q,c,a,r,s=1.,tone=0.): R=ry(a); q.quad([tuple(A(c,float)+R@A([x*s,y,z*s])) for x,y,z in((-.075,.012,.10),(.075,.014+.02*r.random(),.10),(.075,.012,-.10),(-.075,.014+.02*r.random(),-.10))],'sack',tone+r.uniform(-.5,.9))
def spill(m,r,x0,x1,z0,z1,n,pages=0,heap_=.0):                            # what has slid off and lies there
    q=Faces()
    for _ in range(n): x,z=r.uniform(x0,x1),r.uniform(z0,z1); k=r.random(); flatbook(m,(x,heap_*r.random(),z),r.uniform(0,180),r,r.uniform(.8,1.15),open_=k<.16,tilt=r.uniform(-6,6) if heap_ else 0)
    for _ in range(pages): leaf(q,(r.uniform(x0-.3,x1+.3),0,r.uniform(z0,z1+.3)),r.uniform(0,180),r)
    q.put(m,(0,1,0))
def wax(m,c,r,n=5,w=.09,lit=True,h=(.05,.20)):                          # stumps that have run into one
    c=A(c,float); m.add(ell(c+(0,.006,0),(w*1.5,.022,w*1.2),nu=8,nv=4),'wax',bias=-.7)
    for k in range(n): a=2.4*k+r.random(); d=w*np.sqrt(k/n); x,z=c[0]+d*np.cos(a)*1.3,c[2]+d*np.sin(a); H=r.uniform(*h); y=c[1]; m.add(tube([(x,y,z),(x,y+H*.3,z),(x+r.normal(0,.004),y+H,z)],[.036,.026,.022],5),'wax',bias=.4+r.uniform(-.5,.4)); lit and (k%2==0 or n<3) and m.add(tube([(x,y+H,z),(x+.003,y+H+.045,z),(x,y+H+.11,z)],[.008,.022,.002],5),'fire',bias=2.4)
def bay(s,q,a,b,H,fate='full',tone=0.,z=.0,foot=.10):
    """one stand of shelves from u=a to u=b: a back, boards, and what is left on them"""
    r=s.r; c,w=(a+b)/2,b-a; burnt=fate=='burnt'; raw(s.m,[(a,0,z-.20),(b,0,z-.20),(b,H,z-.20),(a,H,z-.20)],[[0,1,2],[0,2,3]],'ink' if burnt else 'wood',.5 if burnt else -2.2,(0,0,1)); y=foot; lev=[]
    while y<H-.26: d=r.uniform(.34,.50); d=H-y if H-y-d<.24 else d; lev.append((y,d)); y+=d
    drop=int(r.integers(1,max(2,len(lev)-1))) if fate in('fallen','burnt') else -1; n=len(lev)
    for k,(y,d) in enumerate(lev):
        sag=r.uniform(.012,.060)*w/1.7*(1.3 if 0<k<n-1 else .6); til=r.normal(0,.013); side=r.choice((-1,1)); Y=lambda u,y=y,sag=sag,til=til:y+til*(u-c)-sag*(1-((u-c)/(w/2))**2)
        ramp,bi=('char',.2) if burnt else ('wood',.95+r.choice((-.3,0,.3)))
        if k==drop or k==drop+1 and r.random()<.5:                     # one peg has gone: the board hangs, everything has slid down into the corner
            f=min(y-.06,r.uniform(.22,.42)); Y=lambda u,y=y,f=f,side=side:y-f*np.clip(.5+side*(u-c)/w,0,1); board(q,a+.03,b-.03,Y,z-.17,z+.14,bias=bi,ramp=ramp,n=2); 
            for _ in range(5 if not burnt else 2): u=c+side*w*r.uniform(.18,.40); hides=HIDES if not burnt else CHAR; ra,bb=hides[int(r.integers(len(hides)))][:2]; t=side*r.uniform(20,70); e=r.uniform(.18,.27); v=A([np.cos(np.radians(t)),np.sin(np.radians(t))]); o=A([-v[1],v[0]]); p=A([u,Y(u)+.02]); P=[p,p+v*.08,p+v*.08+o*e*side,p+o*e*side]; q.quad([(*x,z+r.uniform(0,.06)) for x in P],ra,bb+tone+r.uniform(-.4,.5))
            continue
        board(q,a+.03,b-.03,Y,z-.17,z+.14,bias=bi,ramp=ramp,n=3)
        if fate=='bare': 
            if r.random()<.36: bowl(s.m,(c+r.uniform(-.3,.3)*w,Y(c)+.01,z+.03),r.uniform(.09,.12),r,r.random()<.3)
            elif r.random()<.35: tomes(q,r,*((a+.08,a+.08+w*r.uniform(.15,.35)) if r.random()<.5 else (b-.08-w*.3,b-.08)),Y,z+.04,d-.08,.05,tone=tone)
            continue
        tomes(q,r,a+.07,b-.07,Y,z+.04,d-.08,dict(full=.06,thin=.34,fallen=.16,burnt=.42)[fate],tone=tone,burnt=burnt)
    return H
def stand(s,bays,tone=0.,top=True,ends=True):  # several of them side by side, each of its own height, with the posts that hold them; bays: (width, height, fate)
    q=Faces(); r=s.r; u=0.; X=[]
    for w,H,f in bays: bay(s,q,u,u+w,H,f,tone); X.append((u,u+w,H,f)); u+=w
    q.put(s.m); hs=[x[2] for x in X]
    for k in range(len(X)+1):
        x=X[k][0] if k<len(X) else X[-1][1]; h=max(hs[max(0,k-1)],hs[min(k,len(X)-1)]); burnt='burnt' in(X[max(0,k-1)][3],X[min(k,len(X)-1)][3]); timber(s.m,(x,0,.03),(x+r.normal(0,.02),h+r.uniform(-.02,.08),.03),r.uniform(.09,.14),.30,(0,0,1),r.uniform(.5,1.1) if not burnt else .1,'wood' if not burnt else 'char',bend=.012,r=r,seg=3)
    if top:
        for a,b,H,f in X:
            if f=='burnt' and r.random()<.6: continue
            y=H+.03; timber(s.m,(a-.07,y+r.normal(0,.02),-.01),(b+.07,y+r.normal(0,.03),-.01),.10,.42,(0,0,1),1.3 if f!='burnt' else .3,'wood' if f!='burnt' else 'char',r=r,seg=2,bend=.008)
            if f!='burnt' and r.random()<.75: [pile(s.m,(x,y+.05,-.02),int(r.integers(1,5)),r,1.05) for x in r.uniform(a+.15,b-.15,int(r.integers(1,4)))]
            elif r.random()<.5: bowl(s.m,((a+b)/2,y+.06,.03),.11,r,True)
def ladder(m,x,h,r,z=.66,lean=.08): [timber(m,(x+k*.19,0,z),(x+k*.16+lean,h,.16),.055,.05,(0,.3,1),1.5,r=r,seg=2) for k in(1,-1)]; [timber(m,(x-.20+lean*t+r.normal(0,.01),h*t,z-(z-.16)*t+.03),(x+.20+lean*t,h*t+r.normal(0,.02),z-(z-.16)*t+.03),.045,.04,(0,.3,1),1.6,r=r,seg=1) for t in np.arange(.10,.97,.30/h) if r.random()>.10]
def books_(name,bays,seed,lean=.02,sag=.10,skew=.0,tone=0.,steps=None,fallen=8,pages=6):
    W=sum(b[0] for b in bays); H=max(b[1] for b in bays); s=Stretch(name,W,H,seed,lean,sag,skew,.06); stand(s,bays,tone)
    if steps: ladder(s.m,steps,H*.93,s.r)
    spill(s.m,s.r,.3,W-.3,.24,.58,fallen,pages); return s
# ---------------------------------------------------------------------------------------------------------------- timber and plaster
def sums(m,x,y,seed,z=.055,n=6):       # what somebody owed, and the days
    r=RNG(seed)
    for k in range(3):
        u=x
        for _ in range(int(r.integers(3,8))): h=r.uniform(.04,.075); brick(m,(u,y-.13*k,z),(.008,h/2,.006),(0,0,r.uniform(-24,24)),'ink',2); r.random()<.4 and brick(m,(u+.02,y-.13*k+r.uniform(-.02,.03),z),(.024,.008,.006),(0,0,r.uniform(-30,30)),'ink',2); u+=r.uniform(.055,.085)
    brick(m,(x+.20,y-.37,z),(.24,.007,.006),(0,0,1.5),'ink',2); [brick(m,(x+.05*k,y-.48,z),(.007,.045,.006),(0,0,r.uniform(-6,6)),'ink',2) for k in range(n)]; brick(m,(x+.11,y-.48,z),(.14,.007,.006),(0,0,13),'ink',2)
def pinned(s,x0,x1,y0,y1,n):            # pages on nails, the lowest ones torn off
    q=Faces(); r=s.r
    for _ in range(n): x,y=r.uniform(x0,x1),r.uniform(y0,y1); w,h,t=r.uniform(.08,.13),r.uniform(.11,.18),r.uniform(-.06,.06); z=.055+.02*r.random(); q.quad([(x-w,y-h+t*w,z+.02),(x+w,y-h*r.uniform(.5,1.05)-t*w,z+.03),(x+w,y+h-t*w,z),(x-w,y+h+t*w,z)],'sack',r.uniform(-.4,.7)); [q.quad([(x-w*.7,y+h*v-.008,z+.012),(x+w*(.7 if v<.5 else .3),y+h*v-.008-t*w,z+.012),(x+w*(.7 if v<.5 else .3),y+h*v+.008-t*w,z+.012),(x-w*.7,y+h*v+.008,z+.012)],'ink',.8) for v in(.6,.3,.0,-.3)]
    q.put(s.m,(0,0,1))
def casement(s,u,y0,w,h,broken=()):     # a tall window of small panes in lead, its frame long out of square; the night behind it
    r=s.r; m=s.m; raw(m,[(u-w/2,y0,-.03),(u+w/2,y0,-.03),(u+w/2,y0+h,-.03),(u-w/2,y0+h,-.03)],[[0,1,2],[0,2,3]],'ink',1.,(0,0,1)); q=Faces(); nx,ny=max(2,round(w/.24)),max(3,round(h/.30)); g=noise(s.seed+int(u*9),1.1); P=lambda i,j:(u-w/2+w*i/nx+.014*g([i,j,0]),y0+h*j/ny+.014*g([i,j,4]),-.005+.02*g([i,j,7]))
    for j in range(ny):
        for i in range(nx):
            if (i,j) in broken or r.random()<.07: continue
            a,b,c,d=P(i,j),P(i+1,j),P(i+1,j+1),P(i,j+1); e=.012; q.quad([(a[0]+e,a[1]+e,a[2]),(b[0]-e,b[1]+e,b[2]),(c[0]-e,c[1]-e,c[2]),(d[0]+e,d[1]-e,d[2])],r.choice(('glassb','glassb','water','ice')),r.choice((.2,.7,1.2,1.7)))
    q.put(m,(0,0,1)); [timber(m,(u+k*(w/2+.05),y0-.06,.03),(u+k*(w/2+.05)+r.normal(0,.02),y0+h+.08,.03),.12,.14,(0,0,1),1.,r=r,seg=2) for k in(1,-1)]; timber(m,(u-w/2-.15,y0+h+.06,.05),(u+w/2+.15,y0+h+.03,.05),.14,.18,(0,0,1),1.3,r=r,seg=2); timber(m,(u-w/2-.18,y0-.07,.12),(u+w/2+.18,y0-.05,.12),.11,.30,(0,0,1),1.5,r=r,seg=2); timber(m,(u,y0,.02),(u+r.normal(0,.02),y0+h,.02),.06,.05,(0,0,1),.7,r=r,seg=2)
def base(s,a,b,h=.55,ramps=('stone','wall','rust','wall','stone')): cloisters.ashlar(s.m,a,b,0,lambda u:h+.07*np.sin(u*2.7+s.seed),s.seed+int(a*10)+1,z=.05,tone=-.75,ramps=ramps,big=.95,moss=.05,deep=.14,high=h+.07)      # low courses of what was lying about
def clay(s,a,b,bare=(),foot=.5,top=None): base(s,a,b,foot+.05); W=b-a; wall(s.m,(a,foot,-.04),(1,0,0),W,(top(a) if top else s.H)-foot,s.seed+int(a*10)+3,bare=[(u-a,y-foot,p,q) for u,y,p,q in bare],tone=-1.35,cell=.15,damp=.0)
def frame(s,us,brace=(),y=None):          # its timber: posts, the plate, what is left of the joists of the floor above
    [s.post(u,(y or s.H)+.02,s.r.uniform(.16,.23),s.r.normal(0,.05)) for u in us]; [s.brace(*b) for b in brace]; s.plate(us[0]-.08,us[-1]+.08,y or s.H,(y or s.H)+s.r.normal(0,.04)); s.joists(np.arange(us[0]+.3,us[-1],.82)+s.r.uniform(-.14,.14,len(np.arange(us[0]+.3,us[-1],.82))),y or s.H,(.2,.95))
def sc_win():        # the great window over a desk nobody has cleared, between two stands of shelves
    W,H=6.6,2.95; s=Stretch('sc_win',W,H,2011,.03,.16,.02); clay(s,1.75,4.95,[(4.55,.95,.26,.24)],.62); casement(s,3.3,1.05,1.55,1.60,((1,0),(4,3),(5,3))); stand_(s,0,[(1.72,2.75,'thin')]); stand_(s,4.95,[(1.65,2.95,'fallen')]); frame(s,(1.8,4.9)); wax(s.m,(2.62,1.02,.18),s.r,4,.06); pile(s.m,(3.9,1.02,.14),3,s.r); spill(s.m,s.r,.3,6.2,.24,.55,6,5); return s
def stand_(s,u0,bays,tone=0.):
    f=s.m.fit; s.m.fit=lambda v,b=None:f(A(v,float)+(u0,0,0)); stand(s,bays,tone); s.m.fit=f
def sc_notes():      # everything that is overdue
    W,H=5.2,2.75; s=Stretch('sc_notes',W,H,2023,-.035,.18,-.01); clay(s,0,W,[(4.5,2.1,.34,.26),(.5,1.1,.28,.3)],.5); pinned(s,1.2,3.3,1.15,2.2,13); sums(s.m,3.75,1.45,2024); frame(s,(.05,.9,3.55,W-.05),((4.9,.7,3.7,2.2),)); s.shelf(2.3,.92,1.5,((-.5,'bowl'),(-.2,'bowl'),(.15,'over'),(.5,'bowl')),.03); return s
def sc_door():       # where the brothers went up to bed; shut with a beam, and with shelves moved half before it
    W,H=4.6,2.70; s=Stretch('sc_door',W,H,2039,.045,.12,.02); clay(s,0,W,[(.6,1.9,.3,.34)],.45); raw(s.m,[(1.0,0,.02),(2.1,0,.02),(2.1,1.72,.02),(1.0,1.72,.02)],[[0,1,2],[0,2,3]],'ink',1,(0,0,1)); door(s.m,(0,0,.08),(1,0,0),1.55,.92,1.62,2040,bar=True,step=False); stand_(s,2.75,[(1.8,2.2,'bare')]); frame(s,(.05,2.45,W-.05),((.25,.7,.85,2.0),)); sums(s.m,2.18,1.5,2041,n=5); return s
def sc_nook():       # a niche in the wall: candles that have run down over the stones for a hundred years, and a bowl before them
    W,H=4.4,2.60; s=Stretch('sc_nook',W,H,2053,-.04,.14,.0); clay(s,0,W,[(3.7,1.0,.36,.3)],.55); x=1.7; raw(s.m,[(x-.62,.60,.035),(x+.62,.60,.035),(x+.58,1.45,.035),(x,1.80,.035),(x-.58,1.45,.035)],[[0,1,2],[0,2,3],[0,3,4]],'ink',1.3,(0,0,1)); cloisters.ring(s.m,x,.58,1.15,.60,2054,z=.08,tone=.2); timber(s.m,(x-.80,.60,.16),(x+.80,.58,.16),.15,.36,(0,0,1),1.2,r=s.r); wax(s.m,(x-.12,.67,.18),s.r,8,.17); bowl(s.m,(x+.42,.67,.22),.11,s.r)
    for k,h in((-.5,.30),(-.25,.48),(.02,.36),(.2,.22)): s.m.add(tube([(x+k,.60,.34),(x+k+.02,.60-h*.6,.35),(x+k,.60-h,.35)],[.045,.030,.012],5),'wax',bias=-.3)
    frame(s,(.05,2.75,W-.05),((3.0,.7,4.1,2.0),)); s.shelf(3.55,1.55,1.1,((-.3,'over'),(.1,'bowl')),-.04); return s
def sc_broken():     # the wall has come in: laths, rafters, the night
    W,H=6.2,2.8; s=Stretch('sc_broken',W,H,2069,.05,.20,-.02); f=breach(W,H,2.2,4.5,2070,.5,2.2); r=s.r; cloisters.ashlar(s.m,0,W,0,lambda u:min(.62,f(u)),2071,z=.05,tone=-.75,ramps=('stone','wall','rust','wall'),deep=.3,high=.62); [wall(s.m,(a,.55,-.04),(1,0,0),b-a,H-.55,2072+int(a),top=lambda u,a=a:max(.0,f(u+a)-.55),tone=-1.35,cell=.15,damp=0,bare=[(c,d,.3,.3)]) for a,b,c,d in((0,2.7,1.9,.9),(4.0,W,.5,1.1))]
    void(s.m,1.9,4.8,-.10,H,2.2); [s.post(u,h,.19,l) for u,h,l in((.06,H,.03),(1.7,2.2,-.05),(4.95,2.5,.06),(W-.05,H,-.04))]; s.plate(-.05,1.9,H,H-.12); s.plate(4.8,W+.05,H-.06,H); [timber(s.m,(u,.5,-.05),(u+t,h,-.03),.05,.04,(0,0,1),1.1,r=r,seg=1) for u,t,h in((2.3,.1,1.9),(2.75,-.05,1.3),(3.3,.15,1.0),(3.9,.0,1.5),(4.3,-.08,2.0))]; timber(s.m,(2.0,2.35,.05),(4.1,.35,.55),.17,.15,(0,0,1),.9,r=r); q=Model('q'); q.skinned=False; q.fit=lambda v,_=None:s.m.fit(A(v,float)+(3.3,0,.15)); rubble(q,0,0,1.3,.34,.34,5,2073); join(s.m,q); return s
# ---------------------------------------------------------------------------------------------------------------- shelves that stand free
def free_(name,bays,seed,lean=.03,sag=.08,tone=0.,deep=.86,fallen=7,pages=5,lid=True):     # two rows back to back, seen from the front: one looks down on what somebody has put on top and never fetched
    W=sum(b[0] for b in bays); H=max(b[1] for b in bays); s=Stretch(name,W,H,seed,lean,sag,.0,.05); f=s.m.fit; s.m.fit=lambda v,b=None:f(A(v,float)+(0,0,.34)); stand(s,bays,tone,top=False); r=s.r; u=0.
    for w,h,fate in bays:
        burnt=fate=='burnt'; ra,bi=('char',.1) if burnt else ('wood',1.15)
        for k in range(3):
            if burnt and r.random()<.45: continue
            a,b=u-.05+r.uniform(-.03,.05),u+w+.05+r.uniform(-.05,.03); z=-.66+.30*k+.02*r.random(); timber(s.m,(a,h+.02,z),(b,h+.02+r.normal(0,.025),z+r.normal(0,.02)),.285,.07,(0,1,0),bi+r.choice((-.35,0,.3)),ra,r=r,seg=2,bend=.006)
        raw(s.m,[(u-.02,h-.06,.16),(u+w+.02,h-.06,.16),(u+w+.02,h+.05,.16),(u-.02,h+.05,.16)],[[0,1,2],[0,2,3]],ra,bi+.1,(0,0,1))
        for x in np.arange(u+.25,u+w-.1,.62):
            if burnt or r.random()<.45: continue
            pile(s.m,(x+r.uniform(-.1,.1),h+.055,r.uniform(-.55,-.05)),int(r.integers(1,5)),r,1.1)
        u+=w
    for x,l in((0,bays[0]),(W,bays[-1])): c='char' if l[2]=='burnt' else 'wood'; raw(s.m,[(x,0,.1),(x,l[1],.1),(x,l[1],-.78),(x,0,-.78)],[[0,1,2],[0,2,3]],c,-.2,(1 if x else -1,0,0))
    spill(s.m,r,.3,W-.3,.24,.52,fallen,pages); s.m.fit=f; return s
def rack(name,parts,seed,tip=.0,cap=True):   # one looks along it: both sides slope, so that one reads the backs of the books from above. parts: (length, height, fate); from z=-L/2 to L/2
    m=Model(name); m.skinned=False; r=RNG(seed); L=sum(p[0] for p in parts); g=noise(seed+1,.55); h_=noise(seed+2,.9); z0=-L/2; m.fit=lambda v,_=None:(lambda v:np.stack([v[:,0]+(tip+.085*g(v*[0,0,1.]))*np.clip(v[:,1],0,None)+.05*g(v*[0,0,1.]+7),v[:,1]*(1+.05*h_(v*[0,0,1.])),v[:,2]],1))(A(v,float))
    def end(z,H,plain=False):            # upright boards, the middle one highest; somebody has cut a number into it
        for x,w,t in((-.33,.30,.66),(.0,.34,1.0),(.33,.30,.72)): h=H*t+r.uniform(-.04,.06); q=r.uniform(-.02,.02); raw(m,[(x-w/2+.006,0,z),(x+w/2-.006,0,z),(x*.62+w*.40+q,h,z),(x*.62-w*.40+q,h+r.uniform(-.05,.05),z)],[[0,1,2],[0,2,3]],'wood',.3+r.choice((-.5,0,.4)),(0,0,1))
        if not plain: [brick(m,(-.05+.045*k,H*.72,z+.012),(.008,.055,.006),(0,0,r.uniform(-8,8)),'ink',2) for k in range(int(r.integers(2,5)))]
    for l,H,fate in parts:
        a,b=z0+.03,z0+l-.03; z0+=l; burnt=fate=='burnt'; hides=CHAR if burnt else HIDES; wood='char' if burnt else 'wood'
        if fate=='down':                 # this length has given way: boards across each other, books under them
            for k in range(4): x,t=r.uniform(-.2,.2),r.uniform(-50,50); c=A((x,.16+.09*k,(a+b)/2+r.uniform(-.25,.25)*l)); d=A((np.sin(np.radians(t)),r.uniform(-.22,.22),np.cos(np.radians(t))))*min(l*.52,.95); timber(m,c-d,c+d,.24,.05,(0,1,0),1.1+r.uniform(-.5,.4),r=r,seg=1)
            for _ in range(int(9*l)): x,z=r.normal(0,.27),r.uniform(a,b); flatbook(m,(np.clip(x,-.55,.55),max(.02,.30-.5*abs(x))*r.uniform(.5,1.1),z),r.uniform(0,180),r,1.1,open_=r.random()<.12,tilt=r.uniform(-22,22))
            continue
        q=Faces(); X=lambda y:.50-.33*y/H; raw(m,[(k*(X(y)-.05),y,z) for k in(1,-1) for z in(a,b) for y in(0,H)],[[0,1,3],[0,3,2],[4,5,7],[4,7,6]],wood,-2.,(0,1,0)); rows=3 if H>1.15 else 2
        for side in (1,-1):
            o=Faces(); at=lambda u,y,z,side=side:(side*(X(y)+z),y,u)
            for k in range(rows):
                y=.07+k*(H-.10)/rows; d=(H-.10)/rows; sg=r.uniform(.01,.05); Y=lambda u,y=y,sg=sg:y-sg*(1-((u-(a+b)/2)/(l/2))**2); board(o,a,b,Y,-.10,.07,.04,.9 if not burnt else .1,wood,2,at)
                if fate=='bare': r.random()<.3 and bowl(m,at((a+b)/2+r.uniform(-.3,.3)*l,y+.01,-.02),.09,r); continue
                u=a+.04
                while u<b-.06:
                    if r.random()<(.08 if fate=='full' else .40): u+=r.uniform(.12,.45); continue
                    ra,bi,_=hides[int(r.choice(len(hides),p=None if burnt else W_))]
                    for _ in range(int(r.integers(1,6))):
                        w=r.uniform(.085,.15); h=(d-.05)*r.uniform(.68,.97)
                        if u+w>b: break
                        zz=r.uniform(-.04,.03); t=r.choice((0,0,0,.05,-.05)); P=[at(u+.005,Y(u)+.0,zz),at(u+w-.005,Y(u+w),zz),at(u+w-.005+t,Y(u+w)+h,zz),at(u+.005+t,Y(u)+h,zz)]; bb=bi+r.choice((-.3,0,.3)); o.quad(P,ra,bb+.1); o.quad([P[3],P[2],at(u+w-.005+t,Y(u+w)+h,zz-.13),at(u+.005+t,Y(u)+h,zz-.13)],ra if r.random()<.5 else 'sack',bb+1. if r.random()<.5 else -.7); u+=w
            o.put(m,(side*.9,.5,0))
        for x,w in((-.085,.17),(.09,.16)): burnt and r.random()<.4 or timber(m,(x,H+.02,a-.02),(x+r.normal(0,.02),H+.02+r.normal(0,.03),b+.02),w,.06,(0,1,0),(1.3 if not burnt else .1)+r.choice((-.3,0,.3)),wood,r=r,seg=2,bend=.008)
        burnt or [pile(m,(r.uniform(-.05,.05),H+.05,z),int(r.integers(1,4)),r,1.) for z in np.arange(a+.3,b-.2,.55) if r.random()<.45]
        if not burnt: [timber(m,(k*.50,0,z_),(k*.17,H+.03,z_),.07,.06,(k,.4,0),.9,r=r,seg=1) for k in(1,-1) for z_ in(a,)]
    l,H,fate=parts[-1]; end(L/2-.01,max(H,.5) if fate!='down' else .55,fate in('down','burnt'))
    if cap and fate not in('down','burnt'): brick(m,(.0,H*.60,L/2+.10),(.09,.018,.11),(0,r.uniform(-6,6),0),'wood',1.6); wax(m,(.0,H*.60+.02,L/2+.11),r,3,.045)
    q=Faces(); [leaf(q,(r.choice((-1,1))*r.uniform(.6,.95),0,r.uniform(-L/2,L/2)),r.uniform(0,180),r) for _ in range(int(L*1.3))]; q.put(m,(0,1,0)); [flatbook(m,(r.choice((-1,1))*r.uniform(.58,.85),0,r.uniform(-L/2,L/2)),r.uniform(0,180),r,open_=r.random()<.25) for _ in range(int(L*.9))]
    return m
# ---------------------------------------------------------------------------------------------------------------- what is cut off so that one sees in
def low_(name,W,seed,H=.50,what='stones'):      # to the south: the foot of a wall, its sill in lengths, what stood against it
    s=Stretch(name,W,1.,seed,0,.0,.02,.12); r=s.r; e=noise(seed+5,1.2); t=lambda u:H*(1+.16*e([u*1.7,1,0])); cloisters.ashlar(s.m,0,W,0,t,seed+1,tone=-.9,ramps=('stone','wall','rust','wall','stone'),deep=.30,moss=.05,high=H*1.15); u=.05
    while u<W-.35:
        w=min(r.uniform(.8,1.9),W-u); c=u+w/2
        if r.random()<.72: timber(s.m,(u+.03,t(u)+.04,-.15),(u+w-.04,t(u+w)+.04,-.15),.26,.12,(0,1,0),r.uniform(.5,1.2),r=r,seg=2); r.random()<.55 and timber(s.m,(u+w-.1,t(u+w),-.15),(u+w-.1+r.normal(0,.04),t(u+w)+r.uniform(.12,.34),-.15),.15,.15,(0,0,1),.9,r=r,seg=1)
        k=r.random(); y=t(c)+.11
        if k<.42: [pile(s.m,(c+x,y,-.15),int(r.integers(1,4)),r) for x in(-.25,.12)[:int(r.integers(1,3))]]
        elif k<.5: wax(s.m,(c,y,-.15),r,3,.05,lit=False)
        u+=w
    return s
def side_(name,parts,q,seed):            # to the west (q=1: the room is to its right) or east: a wall one looks along, with shelves against it. parts: (length, height, fate)
    m=Model(name); m.skinned=False; r=RNG(seed); L=sum(p[0] for p in parts); g=noise(seed+1,.7); z0=-L/2; m.fit=lambda v,_=None:(lambda v:np.stack([v[:,0]+.07*g(v*[0,0,1.])+.05*g(v*[0,0,1.]+5)*v[:,1],v[:,1],v[:,2]],1))(A(v,float))
    for l,H,fate in parts:
        a,b=z0+.02,z0+l-.02; z0+=l; n=max(2,round(l/.55)); U=np.linspace(a,b,n+1); o=Faces(); top=[H+.10*g([0,3,u]) for u in U]
        for k in range(n): raw(m,[(-q*.30,top[k],U[k]),(q*.0,top[k],U[k]),(q*.0,top[k+1],U[k+1]),(-q*.30,top[k+1],U[k+1])],[[0,1,2],[0,2,3]],'wood' if fate!='stone' else r.choice(['stone','wall','rust']),r.choice((.3,.8,1.2)) if fate!='stone' else r.choice((-.3,.2,.6)),(0,1,0))
        X=lambda y:.34*(1-y/H); at=lambda u,y,z:(q*(X(y)+z),y,u); raw(m,[at(a,0,-.06),at(b,0,-.06),at(b,H,-.06),at(a,H,-.06)],[[0,1,2],[0,2,3]],'wood' if fate!='stone' else 'wall',-1.9,(q,.4,0))
        if fate=='stone':
            y=0.
            while y<H-.05:
                h=min(r.uniform(.2,.32),H-y); u=a-r.uniform(0,.2)
                while u<b: w=r.uniform(.25,.6); u0,u1=max(u,a),min(u+w,b); u+=w; u1-u0>.06 and o.quad([at(u0+.01,y+.01,r.uniform(-.02,.03)),at(u1-.01,y+.01,r.uniform(-.02,.03)),at(u1-.01,y+h-.01,r.uniform(-.02,.03)),at(u0+.01,y+h-.01,r.uniform(-.02,.03))],r.choice(['stone','wall','rust']),r.choice((-.9,-.4,.1)))
                y+=h
        else:
            for k in range(3):
                y=.06+k*(H-.06)/3; d=(H-.06)/3; Y=lambda u,y=y:y-.025*(1-((u-(a+b)/2)/(l/2))**2); board(o,a,b,Y,-.08,.07,.035,.8,'wood',2,at); u=a+.03
                while u<b-.06:
                    if r.random()<(.10 if fate=='full' else .42): u+=r.uniform(.12,.5); continue
                    ra,bi,_=HIDES[int(r.choice(len(HIDES),p=W_))]
                    for _ in range(int(r.integers(1,6))):
                        w=r.uniform(.085,.15); h=(d-.04)*r.uniform(.68,.98)
                        if u+w>b: break
                        P=[at(u+.005,Y(u),0),at(u+w-.005,Y(u+w),0),at(u+w-.005,Y(u+w)+h,0),at(u+.005,Y(u)+h,0)]; bb=bi+r.choice((-.3,0,.3)); o.quad(P,ra,bb); o.quad([P[3],P[2],at(u+w-.005,Y(u+w)+h,-.12),at(u+.005,Y(u)+h,-.12)],ra if r.random()<.5 else 'sack',bb+1. if r.random()<.5 else -.7); u+=w
        o.put(m,(q*.8,.6,0)); z=a; timber(m,(q*.36,0,z),(-q*.02,H+r.uniform(-.1,.3),z),.13,.13,(q*.5,.2,1),.8,r=r,seg=2)
        r.random()<.7 and pile(m,(-q*.15,H+.03,(a+b)/2+r.uniform(-.3,.3)*l),int(r.integers(1,4)),r)
    l,H,_=parts[-1]; raw(m,[(-q*.30,0,L/2),(q*.34,0,L/2),(q*.02,H+.05,L/2),(-q*.30,H+.05,L/2)],[[0,1,2],[0,2,3]],'wood',-.1,(0,0,1)); timber(m,(-q*.1,0,L/2+.02),(-q*.12,H+.16,L/2+.02),.17,.12,(0,0,1),.9,r=r,seg=2)
    [flatbook(m,(q*r.uniform(.5,.9),0,r.uniform(-L/2,L/2)),r.uniform(0,180),r,open_=r.random()<.25) for _ in range(int(L))]; return m
def heap(m,seed,R=(.95,.60),h=.42,n=24,boards_=3):       # books as they slid down, boards across them
    r=RNG(seed); g=noise(seed,2.); T=np.linspace(0,2*PI,9); Q=(0,.45,.8,1.); P=A([[[R[0]*q*np.cos(t)*(1+.15*g([np.cos(t),np.sin(t),0])),h*.72*(1-q)**1.1-.02*(q==1),R[1]*q*np.sin(t)] for t in T] for q in Q]); V,F,C=cells(P); raw(m,V,F,'bark',[-1.6+.4*((j*7+i*3)%3) for j,i in C],(0,1,.3))
    for _ in range(boards_): a=r.uniform(0,PI); c=A((r.normal(0,.25),h*.55,r.normal(0,.15))); d=A((np.cos(a),r.uniform(-.25,.25),np.sin(a)))*r.uniform(.5,.85); timber(m,c-d,c+d,.20,.05,(0,1,0),1.1+r.uniform(-.6,.4),r=r,seg=1)
    for _ in range(n): a,q=r.uniform(0,2*PI),np.sqrt(r.random()); flatbook(m,(R[0]*q*np.cos(a),h*.80*(1-q)**1.05+.02,R[1]*q*np.sin(a)),r.uniform(0,180),r,r.uniform(.95,1.3),open_=r.random()<.14,tilt=r.uniform(-20,20))
    q=Faces(); [leaf(q,(R[0]*1.25*r.uniform(-1,1),0,R[1]*1.3*r.uniform(-.6,1)),r.uniform(0,180),r) for _ in range(6)]; q.put(m,(0,1,0))
MESHES=dict(
 sc_books_a=lambda:books_('sc_books_a',[(1.7,3.10,'full'),(2.05,2.75,'fallen'),(1.45,2.95,'full'),(1.55,2.60,'thin')],2101,.03,.10,.01,steps=3.0),
 sc_books_b=lambda:books_('sc_books_b',[(1.5,2.60,'thin'),(1.8,3.05,'full'),(1.9,2.85,'full'),(1.5,2.35,'bare')],2113,-.045,.12,-.01),
 sc_books_c=lambda:books_('sc_books_c',[(1.9,2.95,'full'),(1.35,2.45,'fallen'),(1.35,2.7,'thin')],2129,.05,.08,.01),
 sc_books_d=lambda:books_('sc_books_d',[(1.25,2.4,'bare'),(1.65,2.85,'fallen'),(1.7,3.05,'full')],2141,-.03,.10,.0,steps=3.6),
 sc_books_e=lambda:books_('sc_books_e',[(2.25,2.75,'full')],2153,.03,.05),sc_books_f=lambda:books_('sc_books_f',[(2.25,2.50,'thin')],2161,-.05,.05),
 sc_win=sc_win,sc_notes=sc_notes,sc_door=sc_door,sc_nook=sc_nook,sc_broken=sc_broken,
 sc_free_a=lambda:free_('sc_free_a',[(1.6,2.15,'full'),(1.5,1.95,'fallen'),(1.6,2.25,'full')],2203,.03),
 sc_free_b=lambda:free_('sc_free_b',[(1.7,2.05,'thin'),(1.5,2.2,'full'),(1.6,1.55,'bare'),(1.9,2.1,'full')],2213,-.04),
 sc_free_c=lambda:free_('sc_free_c',[(1.55,1.8,'fallen'),(1.75,2.1,'full')],2221,.055),
 sc_free_d=lambda:free_('sc_free_d',[(2.3,2.0,'full')],2237,-.03),
 sc_char_a=lambda:free_('sc_char_a',[(1.6,2.0,'burnt'),(1.5,1.35,'burnt'),(1.6,1.9,'burnt')],2243,.07,.12,-.3),
 sc_char_b=lambda:free_('sc_char_b',[(1.5,1.2,'burnt'),(1.8,2.05,'burnt')],2251,-.08,.10,-.3),
)
RACKS=dict(
 sc_rack_a=lambda:rack('sc_rack_a',[(1.7,1.42,'full'),(1.5,1.28,'thin'),(1.8,1.46,'full')],2301,.05),
 sc_rack_b=lambda:rack('sc_rack_b',[(1.6,1.30,'thin'),(1.3,.5,'down'),(2.1,1.44,'full')],2311,-.06),
 sc_rack_c=lambda:rack('sc_rack_c',[(1.5,1.46,'full'),(1.0,1.2,'bare')],2333,-.05),
 sc_rack_d=lambda:rack('sc_rack_d',[(1.5,1.38,'full'),(1.9,1.45,'full'),(1.6,1.16,'thin'),(1.5,1.4,'full')],2341,.03),
 sc_side_l=lambda:side_('sc_side_l',[(1.6,1.25,'full'),(1.3,1.0,'stone'),(1.6,1.15,'thin')],1,2401),sc_side_r=lambda:side_('sc_side_r',[(1.3,.95,'stone'),(1.7,1.25,'full'),(1.5,1.05,'thin')],-1,2411),
 sc_side_l2=lambda:side_('sc_side_l2',[(2.25,1.15,'full')],1,2423),sc_side_r2=lambda:side_('sc_side_r2',[(2.25,1.2,'thin')],-1,2437),
)
SILLS=dict(sc_low=lambda:low_('sc_low',4.5,2501),sc_low_b=lambda:low_('sc_low_b',4.5,2511,.42),sc_low_c=lambda:low_('sc_low_c',2.25,2521,.50))
WIDE=dict(sc_books_a=6.75,sc_books_b=6.7,sc_books_c=4.6,sc_books_d=4.6,sc_books_e=2.25,sc_books_f=2.25,sc_win=6.6,sc_notes=5.2,sc_door=4.6,sc_nook=4.4,sc_broken=6.2,sc_free_a=4.7,sc_free_b=6.7,sc_free_c=3.3,sc_free_d=2.3,sc_char_a=4.7,sc_char_b=3.3,sc_rack_a=5.,sc_rack_b=5.,sc_rack_c=2.5,sc_rack_d=6.5,sc_side_l=4.5,sc_side_r=4.5,sc_side_l2=2.25,sc_side_r2=2.25,sc_low=4.5,sc_low_b=4.5,sc_low_c=2.25)
THINGS=dict(sc_heap=lambda m:heap(m,2601),sc_heap_b=lambda m:heap(m,2609,(.75,.55),.36,17,2),sc_heap_c=lambda m:heap(m,2617,(1.2,.65),.50,32,4))
# ---------------------------------------------------------------------------------------------------------------- round the ground of the map
NORTH=dict(sc_books_a=3,sc_books_b=3,sc_books_c=2,sc_books_d=2,sc_books_e=.6,sc_books_f=.6,sc_win=2.2,sc_notes=1.3,sc_door=1.2,sc_nook=1.3,sc_broken=.5)      # how often
def dealt(L,of,r,last,much=None):        # pieces that together are as long as L, no kind twice within three
    out=[]; left=L
    while left>1.1 or not out:
        fit=[k for k in of if WIDE[k]<=left*1.15 and k not in last[-2:]] or [k for k in of if WIDE[k]<=left*1.15] or [min(of,key=lambda k:WIDE[k])]; p=A([(much or {}).get(k,1.)*WIDE[k] for k in fit],float); k=fit[int(r.choice(len(fit),p=p/p.sum()))]; out.append(k); last.append(k); left-=WIDE[k]
    return out,L/sum(WIDE[k] for k in out)
def near(A_,x,z,key): return min([np.hypot(p['at'][0]-x,p['at'][1]-z) for p in A_.get('pieces',[]) if p['key']==key],default=99.)
def lay(A_,at,rect,put,cluster,doors=(),wins=None,lights=None,seed=61):
    """shelves and walls to the north of the ground, what is low to its south, shelves one looks along at its sides, and heaps of books in every step that is left over (after cloisters.lay)"""
    import sys; sys.setrecursionlimit(9000); r=RNG(seed); X0,Z0,X1,Z1=rect; q=.1; nx,nz=int((X1-X0)/q),int((Z1-Z0)/q); z,x=np.mgrid[0:nz,0:nx]; free=at(X0+(x+.5)*q,Z0+(z+.5)*q)>0
    loops,over,deep=cloisters.outline(free,q); last=[]; put_=[]; solid=lambda c,m,to:all(float(at(*(c+m*k)))<-.05 for k in np.arange(.6,to,.5))
    for P in loops:
        P=P*q+(X0,Z0); k0=int(np.argmax(np.hypot(*(P-P.mean(0)).T))); P=np.roll(P,-k0,0); P=np.concatenate([P,P[:1]]); V=[P[i] for i in cloisters.straight(P,.60)]
        for a,b in zip(V,V[1:]):
            L=np.hypot(*(b-a)); t=(b-a)/max(L,1e-6); m=A([-t[1],t[0]])
            if L<.7: continue
            if float(at(*((a+b)/2+m*.8)))>float(at(*((a+b)/2-m*.8))): m=-m
            into=max(float(at(*(a+(b-a)*k))) for k in np.linspace(.08,.92,max(3,int(L/.3)))); a,b=[p+m*float(np.clip(into+.12,-.3,.9)) for p in(a,b)]      # (behind every corner of the ground)
            c=(a+b)/2; kind='north' if m[1]<-.52 else 'south' if m[1]>.60 else 'side'; burnt=near(A_,*c,'burnt_stacks')<19
            if kind=='north':
                of=[k for k in NORTH if k!='sc_broken' or r.random()<.5] if solid(c,m,5.0) else ['sc_low','sc_low_b','sc_low_c']
                if burnt and of[0]!='sc_low': of=['sc_broken','sc_char_a','sc_char_b','sc_nook']
            else: of=['sc_low','sc_low_b','sc_low_c'] if kind=='south' else ['sc_side_l','sc_side_l2'] if m[0]<0 else ['sc_side_r','sc_side_r2']
            if t[0]<0 and kind!='side': a,b,t=b,a,-t
            seen={k for k,x,z in put_ if np.hypot(x-c[0],z-c[1])<17}; few=[k for k in of if k not in seen]; of=few if any(WIDE[k]<=L*1.15 for k in few) else of; names,s=dealt(L,of,r,last,NORTH); u=0.
            for k in names:
                w=WIDE[k]*s; p=a+t*(u+w/2)+m*(.12 if kind=='north' else 0); u+=w
                if any(min(d[0],d[2])-.8<p[0]<max(d[0],d[2])+.8 and min(d[1],d[3])-.8<p[1]<max(d[1],d[3])+.8 for d in doors): continue
                sy=r.uniform(.94,1.07)
                if kind=='side': g=p+m*.36; yaw=float(np.degrees(np.arctan2(t[0],t[1]))); yaw=yaw+180 if abs(yaw)>90 else yaw; put(k,g[0],g[1],round((yaw+180)%360-180,1),1,sy,round(s*1.02,3))
                elif kind=='south': g=p+m*.30; put(k,g[0],g[1],round(cloisters.turned(t),1),round(s*1.02,3),sy,1)
                else:
                    if k[:7]=='sc_char': p=p+m*.45
                    put(k,p[0],p[1],round(cloisters.turned(t),1),round(s*1.01,3),sy,1); put_.append((k,*p)); n_=A((t[1],-t[0])); n_=n_ if n_[1]>0 else -n_
                    for of_,u_ in((('sc_win',0.),)): 
                        if k==of_ and abs(t[1])<.35:
                            if wins is not None: wins.append(dict(x=round(float(p[0])-.3,2),z=round(float(p[1])+1.9,2),n=2,w=1.0,h=4.6))
                            if lights is not None: g=p+n_*.9; lights.append(dict(p=[round(float(g[0]),2),1.0,round(float(g[1]),2)],r=2.7,s=1.6,k=5,cast=0,flick=0))
                    if k=='sc_nook' and lights is not None: g=p+t*(-.5*s)+n_*.7; lights.append(dict(p=[round(float(g[0]),2),.9,round(float(g[1]),2)],r=3.4,s=2.7,k=1,cast=1,flick=1))
    left=over&(deep>.20); D=np.where(left,deep,0); n=0
    while True:
        j,i=np.unravel_index(int(D.argmax()),D.shape); v=D[j,i]
        if v<.42: break
        gx,gz=X0+(i+.5)*q,Z0+(j+.5)*q; y,x_=np.ogrid[0:D.shape[0],0:D.shape[1]]; D[np.hypot(x_-i,(y-j)*1.25)*q<1.9]=0; k=('sc_heap','sc_heap_b','sc_heap_c')[int(r.integers(3))]; s=round(float(np.clip(v/.62,.62,1.15)),2); put(k,gx,gz,int(r.integers(-30,31))+180*int(r.integers(2)),s,round(s*r.uniform(.9,1.3),2),s); n+=1
    print(len(put_),'stretches to the north,',n,'heaps')
def standing(x0,z0,x1,z1,t,seed=0):      # shelves that stand free: (mesh, x, z, yaw, sx, sy, sz, height) ...
    L=np.hypot(x1-x0,z1-z0); a,b=A((x0,z0),float),A((x1,z1),float); d=(b-a)/L; r=RNG(int(abs(x0*7+z0*13+x1))+seed); out=[]; up=abs(d[0])<.60; burnt=np.hypot((x0+x1)/2-122,(z0+z1)/2-76)<17
    if (d[0]<0 and not up) or (d[1]<0 and up): a,b,d=b,a,-d
    of=['sc_rack_a','sc_rack_b','sc_rack_c','sc_rack_d'] if up else ['sc_char_a','sc_char_b'] if burnt else ['sc_free_a','sc_free_b','sc_free_c','sc_free_d']; names,s=dealt(L,of,r,[]); u=0.
    for k in names:
        w=WIDE[k]*s; p=a+d*(u+w/2); u+=w
        if up: out.append((k,p[0],p[1],round(float(np.degrees(np.arctan2(d[0],d[1]))),1),1.,r.uniform(.92,1.10),round(s*1.01,3),0))
        else: out.append((k,p[0],p[1],round(cloisters.turned(d),1),round(s*1.0,3),r.uniform(.92,1.08),1,0))
    return out
if __name__=='__main__':
    import sys
    pick=lambda n:len(sys.argv)<2 or any(a in n for a in sys.argv[1:])
    for n,b in MESHES.items(): pick(n) and b().m.save(50 if 'free' in n or 'char' in n else 'eye')
    for n,b in {**RACKS,**SILLS}.items():
        if pick(n): x=b(); (x.m if isinstance(x,Stretch) else x).save(40)
    for n,b in THINGS.items():
        if pick(n): m=Model(n); m.skinned=False; b(m); m.save(False)
