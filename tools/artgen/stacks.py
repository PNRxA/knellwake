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
from halls import Stretch,Beam,settled,crooked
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
def flatbook(m,c,a,r,s=1.,ramp=None,tone=0.,open_=False,tilt=0.,turn=None):       # one that lies there; open: two pages, some lines of writing
    c=A(c,float); R=(ry(a) if turn is None else A(turn)@ry(a))@rx(tilt); up=(0,1,.2) if turn is None else R[:,1]
    if open_:
        q=Faces(); P=lambda x,y,z:tuple(c+R@A([x*s,y*s,z*s]))
        for k in (1,-1): q.quad([P(k*.0,.030,.14),P(k*.13,.045,.13),P(k*.13,.045,-.13),P(k*.0,.030,-.14)],'sack',.6+tone+.3*k); q.quad([P(k*.13,.0,.13),P(k*.145,.0,.14),P(k*.145,.0,-.14),P(k*.13,.045,-.13)],'leather',0); [q.quad([P(k*.025,.046,z+.008),P(k*(.105 if j%3 else .07),.052,z+.008),P(k*(.105 if j%3 else .07),.052,z-.010),P(k*.025,.046,z-.010)],'ink',1.) for j,z in enumerate((-.085,-.045,-.005,.035,.075))]
        q.quad([P(-.145,.0,.15),P(.145,.0,.15),P(.13,.032,.13),P(-.13,.032,.13)],'sack',-.9); q.put(m,up); return
    ra,bi,_=HIDES[int(r.choice(len(HIDES),p=W_))]; ra=ramp or ra; x,z,h=.105*s*r.uniform(.8,1.25),.145*s*r.uniform(.85,1.15),.030*s*r.uniform(.7,1.5); V=[c+R@A([i*x,j,k*z]) for j in(0,2*h) for i,k in((-1,1),(1,1),(1,-1),(-1,-1))]; raw(m,V,[[4,5,6],[4,6,7]],ra,bi+.9+tone,up); e=int(r.integers(2)); raw(m,V,[[0,1,5],[0,5,4]],(ra,'sack')[e],(bi,-.5)[e]+tone,tuple(R@A([0,0,1]))); raw(m,V,[[1,2,6],[1,6,5]],('sack',ra)[e],(-.9,bi-.4)[e]+tone,tuple(R@A([1,0,0]))); raw(m,V,[[3,0,4],[3,4,7]],('sack',ra)[e],(-.9,bi-.4)[e]+tone,tuple(R@A([-1,0,0])))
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
    while y<H-.26: d=r.uniform(.34,.50) if fate!='bowls' else r.uniform(.30,.36); d=H-y if H-y-d<.24 else d; lev.append((y,d)); y+=d
    drop=int(r.integers(1,max(2,len(lev)-1))) if fate in('fallen','burnt') else -1; n=len(lev)
    for k,(y,d) in enumerate(lev):
        sag=r.uniform(.012,.060)*w/1.7*(1.3 if 0<k<n-1 else .6); til=r.normal(0,.013); side=r.choice((-1,1)); Y=lambda u,y=y,sag=sag,til=til:y+til*(u-c)-sag*(1-((u-c)/(w/2))**2)
        ramp,bi=('char',.2) if burnt else ('wood',.95+r.choice((-.3,0,.3)))
        if k==drop or k==drop+1 and r.random()<.5:                     # one peg has gone: the board hangs, everything has slid down into the corner
            f=min(y-.06,r.uniform(.22,.42)); Y=lambda u,y=y,f=f,side=side:y-f*np.clip(.5+side*(u-c)/w,0,1); board(q,a+.03,b-.03,Y,z-.17,z+.14,bias=bi,ramp=ramp,n=2); 
            for _ in range(5 if not burnt else 2): u=c+side*w*r.uniform(.18,.40); hides=HIDES if not burnt else CHAR; ra,bb=hides[int(r.integers(len(hides)))][:2]; t=side*r.uniform(20,70); e=r.uniform(.18,.27); v=A([np.cos(np.radians(t)),np.sin(np.radians(t))]); o=A([-v[1],v[0]]); p=A([u,Y(u)+.02]); P=[p,p+v*.08,p+v*.08+o*e*side,p+o*e*side]; q.quad([(*x,z+r.uniform(0,.06)) for x in P],ra,bb+tone+r.uniform(-.4,.5))
            continue
        board(q,a+.03,b-.03,Y,z-.17,z+.14,bias=bi,ramp=ramp,n=3)
        if fate=='bowls':               # washed, and put away in rows; nobody has come for them
            u=a+.20
            while u<b-.16: r.random()<.86 and bowl(s.m,(u,Y(u)+.005,z+.03+r.uniform(-.03,.03)),r.uniform(.095,.115),r,r.random()<.35); u+=r.uniform(.235,.30)
            continue
        if fate=='bare':
            if r.random()<.36: bowl(s.m,(c+r.uniform(-.3,.3)*w,Y(c)+.01,z+.03),r.uniform(.09,.12),r,r.random()<.3)
            elif r.random()<.35: tomes(q,r,*((a+.08,a+.08+w*r.uniform(.15,.35)) if r.random()<.5 else (b-.08-w*.3,b-.08)),Y,z+.04,d-.08,.05,tone=tone)
            continue
        tomes(q,r,a+.07,b-.07,Y,z+.04,d-.08,dict(full=.035,thin=.26,fallen=.16,burnt=.42)[fate],tone=tone,burnt=burnt)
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
def base(s,a,b,h=.55,ramps=('stone','wall','rust','stone')): cloisters.ashlar(s.m,a,b,0,lambda u:h+.07*np.sin(u*2.7+s.seed),s.seed+int(a*10)+1,z=.05,tone=-.75,ramps=ramps,big=.95,moss=.05,deep=.14,high=h+.07)      # low courses of what was lying about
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
    W,H=4.6,2.70; s=Stretch('sc_door',W,H,2039,.045,.12,.02); clay(s,0,2.78,[(.6,1.9,.3,.34)],.45); door(s.m,(0,0,.08),(1,0,0),1.55,.92,1.62,2040,bar=True,step=False); stand_(s,2.75,[(1.8,2.2,'bare')]); frame(s,(.05,2.45,W-.05),((.25,.7,.85,2.0),)); sums(s.m,2.18,1.5,2041,n=5); return s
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
        if fate=='chained':              # two slopes, and on them what was too dear to lend: each at its chain
            Y0,Y1=H*.56,H; q=Faces(); S=lambda k,t,z,h=0.:A([k*(.56-.50*t)+k*h*.69,Y0+(Y1-Y0)*t+h*.72,z]); n_=max(2,round(l/.55)); U=np.linspace(a,b,n_+1)
            for k in(1,-1):
                for u,v in zip(U,U[1:]): q.quad([S(k,0,u+.004),S(k,0,v-.004),S(k,1,v-.004),S(k,1,u+.004)],'wood',.55+r.choice((-.4,0,.35)))
                raw(m,[(k*.50,0,a),(k*.50,0,b),(k*.56,Y0,b),(k*.56,Y0,a)],[[0,1,2],[0,2,3]],'wood',-1.,(k,.1,0)); timber(m,S(k,.0,a-.02,.03),S(k,.0,b+.02,.03),.07,.07,(k*.7,.7,0),1.5,r=r,seg=2)
                u=a+.12; dn=unit(S(k,0,0)-S(k,1,0)); nn=A([k*.69,.72,0]); nn=unit(nn-dn*(nn@dn)); T=np.stack([np.cross(nn,dn),nn,dn],1)
                while u<b-.20:
                    w=r.uniform(.24,.34)
                    c=u+w/2; u+=w+r.uniform(.04,.20); top_=S(k,.97,c,.07); p=r.random()
                    if p<.20: m.add(tube([top_,S(k,.60,c+.05,.02),S(k,.2,c+r.uniform(-.1,.1),.02)],[.011]*3,3),'iron',bias=1.6); continue      # (its book is gone)
                    flatbook(m,S(k,.44,c,.012),r.uniform(-9,9),r,1.28,open_=p>.72,turn=T,tone=-.1); m.add(tube([top_,S(k,.90,c+.03,.05)],[.011]*2,3),'iron',bias=1.6)
            q.put(m,(0,1,0)); timber(m,(0,H+.03,a-.03),(0,H+.03+r.normal(0,.03),b+.03),.17,.07,(0,1,0),1.3,r=r,seg=3); m.add(tube([(0,H+.17,a),(.02,H+.15,(a+b)/2),(0,H+.17,b)],[.014]*3,4),'iron',bias=1.4); [m.add(tube([(0,H,z),(0,H+.19,z)],[.018]*2,4),'iron',bias=1.2) for z in(a+.02,b-.02)]
            k=r.random(); z=(a+b)/2+r.uniform(-.3,.3)*l; bowl(m,(0,H+.08,z),.10,r) if k<.35 else wax(m,(0,H+.07,z),r,4,.05,lit=False) if k<.6 else None; continue
        q=Faces(); X=lambda y:.55-.45*y/H; raw(m,[(k*(X(y)-.05),y,z) for k in(1,-1) for z in(a,b) for y in(0,H)],[[0,1,3],[0,3,2],[4,5,7],[4,7,6]],wood,-2.,(0,1,0)); rows=3 if H>1.15 else 2
        for side in (1,-1):
            o=Faces(); at=lambda u,y,z,side=side:(side*(X(y)+z),y,u)
            for k in range(rows):
                y=.07+k*(H-.10)/rows; d=(H-.10)/rows; sg=r.uniform(.01,.05); Y=lambda u,y=y,sg=sg:y-sg*(1-((u-(a+b)/2)/(l/2))**2); board(o,a,b,Y,-.10,.03,.025,.5 if not burnt else .0,wood,2,at)
                if fate=='bare': r.random()<.3 and bowl(m,at((a+b)/2+r.uniform(-.3,.3)*l,y+.01,-.02),.09,r); continue
                u=a+.04
                while u<b-.06:
                    if r.random()<(.08 if fate=='full' else .40): u+=r.uniform(.12,.45); continue
                    ra,bi,_=hides[int(r.choice(len(hides),p=None if burnt else W_))]; bi+=.35
                    for _ in range(int(r.integers(1,6))):
                        w=r.uniform(.085,.15); h=(d-.05)*r.uniform(.68,.97)
                        if u+w>b: break
                        zz=r.uniform(-.04,.03); t=r.choice((0,0,0,.05,-.05)); P=[at(u+.005,Y(u)+.0,zz),at(u+w-.005,Y(u+w),zz),at(u+w-.005+t,Y(u+w)+h,zz),at(u+.005+t,Y(u)+h,zz)]; bb=bi+r.choice((-.3,0,.3)); o.quad(P,ra,bb+.1); o.quad([P[3],P[2],at(u+w-.005+t,Y(u+w)+h,zz-.13),at(u+.005+t,Y(u)+h,zz-.13)],ra if r.random()<.5 else 'sack',bb+1. if r.random()<.5 else -.7); u+=w
            o.put(m,(side*.9,.5,0))
        for x,w in((.0,.20),): burnt and r.random()<.4 or timber(m,(x,H+.02,a-.02),(x+r.normal(0,.02),H+.02+r.normal(0,.03),b+.02),w,.06,(0,1,0),(1.3 if not burnt else .1)+r.choice((-.3,0,.3)),wood,r=r,seg=2,bend=.008)
        burnt or [pile(m,(r.uniform(-.05,.05),H+.05,z),int(r.integers(1,4)),r,1.) for z in np.arange(a+.3,b-.2,.55) if r.random()<.30]
        if not burnt: [timber(m,(k*.54,0,a),(k*.10,H+.03,a),.06,.05,(k,.4,0),.9,r=r,seg=1) for k in(1,-1)]
    l,H,fate=parts[-1]; end(L/2-.01,max(H,.5) if fate!='down' else .55,fate in('down','burnt'))
    if cap and fate not in('down','burnt'): brick(m,(.0,H*.60,L/2+.10),(.09,.018,.11),(0,r.uniform(-6,6),0),'wood',1.6); wax(m,(.0,H*.60+.02,L/2+.11),r,3,.045)
    q=Faces(); [leaf(q,(r.choice((-1,1))*r.uniform(.6,.95),0,r.uniform(-L/2,L/2)),r.uniform(0,180),r) for _ in range(int(L*.8))]; q.put(m,(0,1,0)); [flatbook(m,(r.choice((-1,1))*r.uniform(.62,.85),0,r.uniform(-L/2,L/2)),r.uniform(0,180),r,tone=-.5,open_=r.random()<.25) for _ in range(int(L*.4))]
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
 sc_cups_a=lambda:free_('sc_cups_a',[(1.7,1.75,'bowls'),(1.6,2.05,'bare'),(1.4,1.7,'bowls')],2261,.04,fallen=1,pages=2),sc_cups_b=lambda:free_('sc_cups_b',[(1.5,2.0,'thin'),(1.8,1.7,'bowls')],2267,-.05,fallen=2,pages=2),
 sc_char_a=lambda:free_('sc_char_a',[(1.6,2.0,'burnt'),(1.5,1.35,'burnt'),(1.6,1.9,'burnt')],2243,.07,.12,-.3),
 sc_char_b=lambda:free_('sc_char_b',[(1.5,1.2,'burnt'),(1.8,2.05,'burnt')],2251,-.08,.10,-.3),
)
RACKS=dict(
 sc_rack_a=lambda:rack('sc_rack_a',[(2.4,1.20,'chained'),(2.6,1.14,'chained')],2301,.03),
 sc_rack_b=lambda:rack('sc_rack_b',[(1.6,1.40,'thin'),(1.3,.5,'down'),(2.1,1.50,'full')],2311,-.09),
 sc_rack_c=lambda:rack('sc_rack_c',[(2.5,1.24,'chained')],2333,-.04),
 sc_rack_d=lambda:rack('sc_rack_d',[(1.6,1.50,'full'),(1.5,1.36,'full'),(1.7,1.52,'full'),(1.7,1.40,'thin')],2341,.10),
 sc_rack_e=lambda:rack('sc_rack_e',[(2.2,1.18,'chained'),(1.5,.5,'down'),(2.3,1.22,'chained')],2347,.02),
 sc_domino=lambda:rack('sc_domino',[(1.7,1.56,'full'),(1.6,1.50,'thin'),(1.7,1.58,'full')],2361,.30),sc_domino_b=lambda:rack('sc_domino_b',[(1.6,1.52,'full'),(1.7,1.60,'full'),(1.7,1.48,'thin')],2371,.34),sc_domino_c=lambda:rack('sc_domino_c',[(2.,1.5,'full'),(1.4,1.54,'bare'),(1.6,1.5,'thin')],2381,.20),
 sc_side_l=lambda:side_('sc_side_l',[(1.6,1.25,'full'),(1.3,1.0,'stone'),(1.6,1.15,'thin')],1,2401),sc_side_r=lambda:side_('sc_side_r',[(1.3,.95,'stone'),(1.7,1.25,'full'),(1.5,1.05,'thin')],-1,2411),
 sc_side_l2=lambda:side_('sc_side_l2',[(2.25,1.15,'full')],1,2423),sc_side_r2=lambda:side_('sc_side_r2',[(2.25,1.2,'thin')],-1,2437),
)
SILLS=dict(sc_low=lambda:low_('sc_low',4.5,2501),sc_low_b=lambda:low_('sc_low_b',4.5,2511,.42),sc_low_c=lambda:low_('sc_low_c',2.25,2521,.50))
WIDE=dict(sc_books_a=6.75,sc_books_b=6.7,sc_books_c=4.6,sc_books_d=4.6,sc_books_e=2.25,sc_books_f=2.25,sc_win=6.6,sc_notes=5.2,sc_door=4.6,sc_nook=4.4,sc_broken=6.2,sc_free_a=4.7,sc_free_b=6.7,sc_free_c=3.3,sc_free_d=2.3,sc_cups_a=4.7,sc_cups_b=3.3,sc_domino=5.,sc_domino_b=5.,sc_domino_c=5.,sc_char_a=4.7,sc_char_b=3.3,sc_rack_a=5.,sc_rack_b=5.,sc_rack_c=2.5,sc_rack_d=6.5,sc_rack_e=6.,sc_side_l=4.5,sc_side_r=4.5,sc_side_l2=2.25,sc_side_r2=2.25,sc_low=4.5,sc_low_b=4.5,sc_low_c=2.25)
# ---------------------------------------------------------------------------------------------------------------- things
def desk(m,v=0):                         # two boards of it are worn hollow where the wrists lay; nobody has tidied up. Stands across: x is its length
    r=RNG(3001+v*17); L=(1.10,1.02,1.16,1.06)[v]; y0,y1=.66,.84; S=lambda x,t,h=0.:(x,y0+(y1-y0)*t+h*.96+.02*np.sin(x*2+v),.40-.78*t+h*.25); hol=lambda x:.035*(np.exp(-((x+.28)/.12)**2)+np.exp(-((x-.16)/.12)**2)); q=Faces(); U=np.linspace(-L,L,13)
    for k in range(4):                   # the slope, in boards
        a,b=.25*k+.006,.25*k+.244; bb=1.0+r.choice((-.35,0,.3)); j=r.uniform(-.05,.05)
        for u,w in zip(U,U[1:]): c=(u+w)/2; h=hol(c)*(k<2); q.quad([S(u+j,a,-hol(u)*(k<2)),S(w+j,a,-hol(w)*(k<2)),S(w+j,b,-hol(w)*(k<2)),S(u+j,b,-hol(u)*(k<2))],'wood',bb+(1.2 if h>.018 else 0))
    for u,w in zip(U[::3],U[3::3]): q.quad([(u,y0-.10,.405),(w,y0-.10,.405),(w,y0-hol(w),.41),(u,y0-hol(u),.41)],'wood',.7)
    q.put(m,(0,.6,.8)); [raw(m,[(k*L,y0-.1,.40),(k*L,y1-.1,-.38),(k*L,y1+.0,-.38),(k*L,y0,.40)],[[0,1,2],[0,2,3]],'wood',.1,(k,0,0)) for k in(1,-1)]; raw(m,[(-L,y1-.1,-.39),(L,y1-.1,-.39),(L,y1+.02,-.39),(-L,y1+.02,-.39)],[[0,1,2],[0,2,3]],'wood',.3,(0,0,-1)); timber(m,(-L-.02,y0-.02,.43),(L+.03,y0-.01,.43),.07,.05,(0,.4,1),1.5,r=r,seg=3,bend=.008)
    for x in(-L*.80,L*.82): [timber(m,(x+r.normal(0,.02),0,z*1.15),(x,y0-.02,z*.85),.10,.09,(0,0,1),.5,r=r,seg=1) for z in(.34,-.32)]; timber(m,(x,.20,.36),(x,.24,-.34),.07,.07,(1,0,0),.3,r=r,seg=1)
    timber(m,(-L*.8,.22,0),(L*.82,.20,.02),.09,.07,(0,.5,1),.8,r=r,seg=2); T=rx(13); P=lambda x,t,h=.012:A(S(x,t,h))
    if v!=3: flatbook(m,P(-.06,.44),(4,-7,9)[v],r,1.5,open_=True,turn=T)
    bowl(m,P((.52,-.66,.60,.1)[v],(.48,.5,.35,.5)[v],.0),.115,r,v==3); w_=P((-.70,.74,-.84,.70)[v],.80); wax(m,w_,r,(6,4,7,3)[v],.085,lit=True,h=(.04,.17))
    for k in range(3): z_=(w_[0]+r.uniform(-.06,.06),w_[2]-.05)      # it has run over the back edge
    c=P((.84,.34,.34,-.3)[v],.72); m.add(tube([c,c+(0,.05,0),c+(0,.09,0)],[.035,.045,.02],6),'glassb',bias=.2); m.add(tube([c+(0,.08,0),c+(.10,.34,-.06)],[.006,.020],4,flat=.3),'sack',bias=.9)
    if v==0: pile(m,P(-.34,.86),2,r); raw(m,[P(.72,.30),P(.98,.26),P(1.0,.72),P(.76,.78)],[[0,1,2],[0,2,3]],'sack',.1,(0,1,.3))
    if v==1:                             # a list that goes on over the edge and along the floor
        V=[P(.22,.62,.02),P(.48,.60,.02),P(.24,.02,.03),P(.50,.0,.03),A((.24,.42,.50)),A((.50,.40,.50)),A((.22,.03,.56)),A((.48,.03,.58)),A((.10,.02,.94)),A((.36,.02,1.00))]; raw(m,V,[[2*k+i for i in t] for k in range(4) for t in([0,1,3],[0,3,2])],'sack',[.3,.3,-.2,-.2,-.7,-.7,.2,.2],(0,.7,.7)); [raw(m,[a+(b-a)*.15+(0,.008,.008),a+(b-a)*(.5+.35*r.random())+(0,.008,.008),a+(b-a)*.5+(0,.008,.022),a+(b-a)*.15+(0,.008,.022)],[[0,1,2],[0,2,3]],'ink',1.,(0,.7,.7)) for i in range(4) for t in(.2,.5,.8) for a,b in((V[2*i]*(1-t)+V[2*i+2]*t,V[2*i+1]*(1-t)+V[2*i+3]*t),)]
    if v==2: pile(m,P(.02,.90),1,r); pile(m,P(-.48,.72),3,r); q=Faces(); [leaf(q,P(x,t,.02),a,r,1.1) for x,t,a in((.28,.5,8),(.36,.34,-20))]; q.put(m,(0,1,.2))
    if v==3: [brick(m,P(-.62+.055*k,.30+.20*j,.008),(.007,.005,.055),(13,r.uniform(-9,9),0),'ink',2) for j in range(3) for k in range((12,9,4)[j])]      # days, in the wood
    # the stool: pushed back; one has gone over
    x,z,a=((-.05,.86,0),(-.42,.84,90),(.30,.92,0),(-.25,.78,0))[v]
    if a: c=A((x,.17,z)); m.add(tube([c-(.02,0,0),c+(.035,.01,0)],[.17,.17],9),'wood',bias=1.4); [m.add(tube([c+(.03,.09*np.sin(t),.09*np.cos(t)),c+(.40,.15*np.sin(t)-.02,.16*np.cos(t))],[.024,.020],4),'wood',bias=.9) for t in(.6,2.7,4.8)]
    else: m.add(tube([(x,.40,z),(x+.01,.45,z)],[.17,.175],9),'wood',bias=1.5); [m.add(tube([(x+.11*np.sin(t),.41,z+.11*np.cos(t)),(x+.18*np.sin(t),0,z+.18*np.cos(t))],[.026,.021],4),'wood',bias=.7) for t in(.5,2.6,4.7)]
def lamp(m,v=0):                         # the wheel of a cart, hung from a rope, and it has never hung straight; what burns on it has dripped for years
    r=RNG(3101+v); t=rx((7,-9)[v])@rz((5,-12)[v]); R=.52; c=A((0,2.60,0)); P=lambda a,q=R,y=0.:c+t@A([q*np.sin(a),y,q*np.cos(a)]); n=13; m.add(tube([(0,6.0,0),(.02,4.6,.01),(0,3.34,0)],[.013]*3,3),'sack',bias=-1.6); m.add(tube([P(x) for x in np.linspace(0,2*PI,n)],[.050]*n,4),'wood',bias=1.5)
    [m.add(tube([P(a,.05),P(a)],[.028]*2,4),'wood',bias=1.) for a in np.arange(.2,6.2,2*PI/5)]; m.add(ell(c,(.10,.08,.10),nu=7,nv=4),'wood',bias=1.6); [m.add(tube([P(a,.50,.03),(0,3.36,0)],[.011]*2,3),'sack',bias=-.5) for a in(.4,2.5,4.6)]
    for i,a in enumerate(np.arange(.5,6.3,2*PI/6)):
        if v and i in(1,2,4): m.add(ell(P(a,R,.05),(.06,.03,.06),nu=6,nv=3),'wax',bias=-.4); continue
        b=P(a,R,.03); h=r.uniform(.07,.18); m.add(tube([b,b+(0,h*.3,0),b+(0,h,0)],[.052,.036,.028],5),'wax',bias=.5); m.add(tube([b+(0,h,0),b+(.003,h+.05,0),b+(0,h+.14,0)],[.010,.030,.002],5),'fire',bias=2.4); r.random()<.6 and m.add(tube([b+(.0,-.03,.03),b+(0,-.15-.1*r.random(),.03)],[.022,.006],4),'wax',bias=-.3)
def stand_wax(m,v=0):                    # a pole of iron, or a stump of oak: one does not see much of it any more
    r=RNG(3131+v)
    if v: timber(m,(0,0,0),(.05,.86,.0),.24,.24,(0,0,1),.7,r=r,seg=3); c=A((.05,.88,0)); [timber(m,(0,.05,0),(.28*np.sin(a),.02,.28*np.cos(a)),.10,.08,(0,1,0),.6,r=r,seg=1) for a in(.5,2.6,4.7)]
    else: m.add(tube([(0,0,0),(.0,.06,0),(.02,.50,0),(.07,1.0,0)],[.13,.032,.028,.03],6),'iron',bias=1.3); [m.add(tube([(0,.10,0),(.24*np.sin(a),.0,.24*np.cos(a))],[.03,.025],4),'iron',bias=1.2) for a in(.4,2.5,4.6)]; c=A((.07,1.0,0)); m.add(tube([c,c+(0,.03,0)],[.13,.16],8),'iron',bias=1.5); c=c+(0,.03,0)
    wax(m,c,r,7,.12,h=(.06,.26)); [m.add(tube([c+(.13*np.sin(a),0,.11*np.cos(a)),c+(.15*np.sin(a),-.12-.25*r.random(),.13*np.cos(a))],[.035,.010],4),'wax',bias=-.3) for a in(.3,-.5,1.2,2.)]; m.add(ell((.10,.01,.12),(.12,.015,.09),nu=7,nv=3),'wax',bias=-.6)
def post(m,v=0):                         # an oak that has carried three floors: twisted, split, banded with iron; of what it carried the ends are left
    r=RNG(3161+v); l=(.10,-.14,.05)[v]; h=(3.05,3.2,1.75)[v]; g=noise(3165+v,1.4); n=6
    for k in range(5): a=k*2*PI/5+r.random(); m.add(ell((.26*np.cos(a),.10,.24*np.sin(a)),(.17,.14,.15),(0,r.uniform(0,90),0),pw=2.8,nu=6,nv=4),r.choice(['stone','wall','rust']),bias=r.uniform(-.6,.6))
    C=[A((l*t*h/3+.05*g([0,t*2,0]),t*h,.04*g([3,t*2,0]))) for t in np.linspace(0,1,n)]; w=[.24,.20,.185,.19,.18,.20]
    V=[];F=[];B=[]
    for k,c in enumerate(C): e=.5*k/n+.2; V+=[c+A((w[k]*np.cos(e+a),0,w[k]*np.sin(e+a))) for a in np.arange(6)*PI/3+.1]
    F=[f for k in range(n-1) for i in range(6) for f in([k*6+i,k*6+(i+1)%6,k*6+6+(i+1)%6],[k*6+i,k*6+6+(i+1)%6,k*6+6+i])]; m.add((A(V),A(F)),'wood',bias=.9,flat=True); [m.add(tube([C[k]+(0,-.05,0),C[k]+(0,.05,0)],[w[k]*1.1]*2,7),'char',bias=1.6) for k in((2,),(1,3),(1,))[v]]
    if v<2:
        for q,y,x in((1,2.45,.72),(-1,2.35,.60)): timber(m,C[4]+(q*.10,-.25,0),(q*x+l,y+.72,0),.13,.13,(0,0,1),1.,r=r,seg=2,bend=.06)
        timber(m,(-.95+l,h+.06,0),((1.05,.72)[v]+l,h+.02,.02),.24,.22,(0,.5,1),1.3,r=r,seg=3); [timber(m,(x+l,h+.20,-.28),(x+l+.03,h+.22,.22+.25*r.random()),.12,.11,(0,1,0),.9,r=r,seg=1) for x in(-.7,-.1,.5)]
    else: [timber(m,C[-1]+(x,-.15,z),C[-1]+(x*1.6,t,z),.07,.06,(0,0,1),1.6,r=r,seg=1) for x,z,t in((-.08,.05,.30),(.05,.0,.18),(.10,.06,.42))]
    [brick(m,(C[2]+C[3])/2+(-.09+.045*k,0,.19),(.008,.06,.01),(0,0,r.uniform(-9,9)),'ink',2) for k in range(5)]; brick(m,(C[2]+C[3])/2+(0,0,.195),(.12,.008,.01),(0,0,20),'ink',2)
def tower(m,v=0):                        # nobody has put them back: so they stand where they stand
    r=RNG(3201+v); [pile(m,(x,0,z),n,r,1.25,.035,16) for x,z,n in(((-.10,-.05,9),(.24,.08,4),(.02,.30,2)),((.06,-.08,6),(-.26,.04,5),(.10,.26,3)),((-.02,0,12),(.28,.12,2),(-.24,.20,1)))[v]]; flatbook(m,(.38,.0,.34),40,r,1.15,open_=True); q=Faces(); [leaf(q,(r.uniform(-.5,.6),0,r.uniform(.2,.6)),r.uniform(0,180),r) for _ in range(4)]; q.put(m,(0,1,0))
    if v==2: bowl(m,(-.02,.94,.0),.11,r)
def case(m):                             # a stand of shelves that belongs to no wall, and leans as far as it can
    s=Stretch('q',1.35,1.35,3233,.10,.05,.0,.04); f=s.m.fit; stand(s,[(1.35,1.32,'thin')]); raw(s.m,[(0,0,-.2),(0,1.3,-.2),(0,1.3,.14),(0,0,.14)],[[0,1,2],[0,2,3]],'wood',.1,(-1,0,0)); raw(s.m,[(1.35,0,-.2),(1.35,1.3,-.2),(1.35,1.3,.14),(1.35,0,.14)],[[0,1,2],[0,2,3]],'wood',-.2,(1,0,0)); raw(s.m,[(0,0,-.21),(1.35,0,-.21),(1.35,1.3,-.21),(0,1.3,-.21)],[[0,1,2],[0,2,3]],'wood',.3,(0,0,-1)); join(m,s.m)
def fall(m,v=0):                         # a stand that comes down when somebody walks by, 2.25 m wide (view/topple.rs); then one sees its back: rough boards, two bars across
    H=3.3; s=Stretch('q',2.25,H,3241+v,.0,.03,.0,.03); r=s.r; stand(s,[(1.15,H,'full'),(1.10,3.05,'thin')] if v==0 else [(1.05,3.1,'thin'),(1.20,H,'full')]); u=0.
    while u<2.2: w=min(r.uniform(.20,.34),2.25-u); timber(s.m,(u+w/2,r.uniform(0,.06),-.25),(u+w/2+r.normal(0,.02),H-r.uniform(0,.25),-.25),w*.94,.03,(0,0,-1),r.uniform(-.1,1.),r=r,seg=2,bend=.004); u+=w
    [timber(s.m,(.04,y,-.30),(2.2,y+r.normal(0,.06),-.30),.15,.05,(0,0,-1),1.5,r=r,seg=2) for y in(.6,1.75,2.85)]; [raw(s.m,[(x,0,-.26),(x,H-.1,-.26),(x,H-.1,.14),(x,0,.14)],[[0,1,2],[0,2,3]],'wood',0,(k,0,0)) for x,k in((0,-1),(2.25,1))]; join(m,s.m)
def master(m):                           # he sat above the others. The desk stands on what he had read; behind it a back like that of a throne, out of true, and its curtain in rags
    r=RNG(3251); [timber(m,(-1.85,.10,z),(1.85,.10+r.normal(0,.01),z),.34,.14,(0,1,0),.9+r.choice((-.3,0,.3)),r=r,seg=3,bend=.006) for z in(-.66,-.30,.06,.42,.76)]; raw(m,[(-1.85,0,.94),(1.85,0,.94),(1.85,.14,.94),(-1.85,.14,.94)],[[0,1,2],[0,2,3]],'wood',-.2,(0,0,1))
    for x,n in((-1.18,8),(-.84,7),(.80,8),(1.16,8),(-1.0,8),(.98,7)): pile(m,(x,.17,.06 if abs(x) not in(1.0,.98) else .36),n,r,1.3,.02,12)      # its legs are books
    for k,z in enumerate((-.24,.04,.32,.58)): timber(m,(-1.52+r.uniform(-.05,.05),.86-.035*k,z),(1.55+r.uniform(-.05,.05),.83-.035*k,z),.285,.07,(0,1,0),(1.3,.9,1.5,1.1)[k],r=r,seg=4,bend=.006)
    timber(m,(-1.5,.66,.68),(1.5,.64,.68),.16,.05,(0,0,1),.5,r=r)
    flatbook(m,(.0,.86,.30),0,r,2.5,open_=True,tilt=7); m.add(tube([(.02,.95,.60),(.05,.72,.74),(.03,.50,.78)],[.018,.022,.014],4,flat=.3),'red',bias=-.6)
    for x,z,n in((-1.22,-.06,6),(-.80,-.16,3),(.92,-.14,7),(1.28,.10,3)): pile(m,(x,.88,z),n,r,1.15,.025,14)
    wax(m,(-.56,.86,.36),r,9,.15,h=(.08,.32)); wax(m,(.62,.84,.44),r,7,.12,h=(.06,.26)); bowl(m,(.98,.83,.50),.13,r); [m.add(tube([(x,.80,.72),(x+.01,.80-h*.6,.735),(x,.80-h,.73)],[.05,.032,.010],5),'wax',bias=-.3) for x,h in((-.66,.34),(-.50,.50),(-.40,.22),(.60,.40),(.72,.26))]
    for k in range(6): x=-.80+.32*k; h=(2.5,2.95,3.25,3.3,2.9,2.55)[k]; raw(m,[(x-.155,.16,-.74),(x+.155,.16,-.74),(x+.165,h+.1*(k<3),-.78),(x-.165,h-.1*(k<3)+.1*(k>2),-.78)],[[0,1,2],[0,2,3]],'wood',(.1,.4,-.1,.3,0,.5)[k],(0,0,1))
    [timber(m,(q*1.02,.14,-.70),(q*(.98+.10*(q>0)),2.75,-.74),.18,.18,(0,0,1),1.,r=r) for q in(1,-1)]; timber(m,(-1.25,2.72,-.60),(1.28,2.60,-.58),.20,.44,(0,.6,.8),1.4,r=r,seg=4); timber(m,(-1.15,2.78,-.66),(.02,3.55,-.70),.16,.18,(0,0,1),1.2,r=r); timber(m,(1.22,2.68,-.66),(-.04,3.52,-.70),.16,.18,(0,0,1),1.2,r=r)
    for q in(1,-1):                       # cloth, moth-eaten
        n=5; V=[]; L=(1.55,1.05)[q>0]
        for j in range(5): V.append([(q*(1.10-.10*(j==2)+.05*(i-2)*(1+.5*j/4))+.02*np.sin(j*2+i),2.58-L*j/4+(r.uniform(-.14,.10) if j==4 else 0),-.46+.06*(i%2)) for i in range(n)])
        v,f,C=cells(A(V)); raw(m,v,f,'capeb',[1.0+(-.8 if b%2 else .5)-.15*a for a,b in C],(0,0,1))
    sums(m,-.34,2.35,3260,z=-.72,n=9)
def beam_(name,seed,L=8.,y=3.0):         # from post to post, bowed under what it once carried; below it a line on which pages were hung to dry, and still hang
    b=Beam(name,seed); r=b.r; z=lambda x:.10*np.sin(x*.9+seed); dip=lambda x:-.16*(1-(x/(L/2))**2)
    for m,xs in((b.w,np.linspace(-L/2-.25,.2,4)),(b.rr,np.linspace(-.25,L/2+.25,4))):
        b.run(m,[(x,y+dip(x)+(.05 if m is b.rr else 0),z(x)) for x in xs],.25,.75,[(xs[1],y+dip(xs[1]),z(xs[1]))]); q=Faces(); a=xs[0]+.5; e=xs[-1]-.4; cord=lambda x:y-.62-.20*np.sin(PI*np.clip((x-a)/(e-a),0,1))
        m.add(tube([(x,cord(x),.16) for x in np.linspace(a,e,6)],[.009]*6,3),'sack',bias=.6); [m.add(tube([(x,y-.1,.10),(x,cord(x),.16)],[.009]*2,3),'sack',bias=.4) for x in(a,e)]
        for x in np.arange(a+.2,e-.15,.30):
            if r.random()<.25: continue
            w,h,t=r.uniform(.10,.13),r.uniform(.24,.34),r.uniform(-.04,.04); c=cord(x); q.quad([(x-w,c-h+t,.19),(x+w,c-h*r.uniform(.8,1.)-t,.21),(x+w,c,.17),(x-w,c,.17)],'sack',r.uniform(-.5,.6)); [q.quad([(x-w*.7,c-h*v-.008,.215),(x+w*.6,c-h*v-.008,.215),(x+w*.6,c-h*v+.008,.215),(x-w*.7,c-h*v+.008,.215)],'ink',.8) for v in(.25,.45,.65)]
        q.put(m,(0,0,1))
    brick(b.s,(0,y-.1,0),(L/2,.12,.12),(0,0,0),'wood'); return b
BEAMS=dict(beam_pages=lambda:beam_('beam_pages',3701),beam_pages_b=lambda:beam_('beam_pages_b',3709))
OVER=[('beam_pages',70,35.1,0,1),('beam_pages_b',62,35.5,4,1),('beam_pages_b',78,35.5,-4,-1)]      # where they hang: from post to post, north of everybody who copies or fights
def kettle(m):                           # when there was nothing else they boiled the bindings: leather is leather
    r=RNG(3301); [stone(m,(.36*np.cos(a),.09,.34*np.sin(a)),(.15,.11,.13),r) for a in np.arange(7)*.9]; m.add(ell((0,.05,0),(.28,.05,.26),nu=8,nv=3),'char',bias=.3); [m.add(tube([(.2*np.cos(a),.08,.2*np.sin(a)),(-.05*np.cos(a),.16,0)],[.05,.035],5),'char',bias=.6) for a in(.4,2.4,4.3)]
    for x,h in((-.14,.20),(.02,.30),(.16,.22)): m.add(tube([(x,.10,.10),(x+.02,.10+h*.5,.12),(x,.10+h,.12)],[.07,.05,.004],5),'fire',bias=1.5)
    for a in(.5,2.6,4.7): m.add(tube([(.46*np.sin(a),0,.44*np.cos(a)),(.0,1.50,0)],[.030,.024],5),'iron',bias=1.2)
    m.add(tube([(0,1.46,0),(0,.92,0)],[.012]*2,3),'iron',bias=1.5); m.add(tube([(0,.34,0),(0,.40,0),(0,.58,0),(0,.80,0),(0,.86,0)],[.14,.28,.37,.33,.36],10),'iron',bias=1.); m.add(ell((0,.84,0),(.32,.012,.32),nu=10,nv=3),'leather',bias=-.6)
    for x,z,a,t in((-.12,.02,20,-38),(.14,-.06,-30,34),(.02,.14,70,-16)): flatbook(m,(x,.86,z),a,r,.95,ramp=('leather','capeb','must')[int(r.integers(3))],tone=.3,tilt=t)
    timber(m,(.24,.80,.10),(.46,1.34,.02),.045,.04,(0,0,1),1.8,r=r,seg=2); bowl(m,(.52,.0,.36),.12,r); bowl(m,(.30,.0,.56),.12,r,True)
def binders(m,v=0):                      # covers without anything between them, a hide that has been cut from all sides, needles, thread, a knife
    r=RNG(3321+v); L=1.15
    for z in(-.33,-.11,.11,.33): timber(m,(-L+r.uniform(-.05,.05),.76,z),(L+r.uniform(-.05,.05),.75+r.normal(0,.014),z),.22,.055,(0,1,0),r.choice((.6,.9,1.3)),r=r,bend=.005,seg=3)
    timber(m,(-L,.70,.43),(L,.69,.43),.10,.03,(0,0,1),.3,r=r); [timber(m,(x,0,z*1.2),(x,.74,z*.85),.11,.10,(0,0,1),.4,r=r,seg=1) for x in(-L*.8,L*.78) for z in(.34,-.34)]; timber(m,(-L*.8,.22,0),(L*.78,.25,0),.08,.07,(0,0,1),.6,r=r,seg=2)
    a=np.sort(r.uniform(0,2*PI,11)); x0=(-.35,.45)[v]; P=[(x0+r.uniform(.34,.56)*np.cos(t),.795,.34*r.uniform(.6,1.05)*np.sin(t)) for t in a]; raw(m,[(x0,.80,0)]+P,[[0,i+1,(i+1)%11+1] for i in range(11)],'leather',[r.choice((.4,.7,1.)) for _ in range(11)],(0,1,0))
    for x,z,t in(((.55,.1,12),(.84,-.14,-20),(.62,-.24,40)),((-.75,.05,-10),(-.45,-.18,30),(-.82,-.26,4)))[v]:      # open covers, empty
        R=ry(t); c=A((x,.79,z)); [raw(m,[c+R@A(p) for p in((k*.01,.0,.13),(k*.17,.05,.13),(k*.17,.05,-.13),(k*.01,.0,-.13))],[[0,1,2],[0,2,3]],('must','capeb')[v],.5+.4*k,(0,1,0)) for k in(1,-1)]
    wax(m,(x0+(.95,-.95)[v]*.9,.78,-.28),r,4,.07); m.add(tube([(x0+.2,.81,.2),(x0+.42,.81,.26)],[.014,.010],4),'steel',bias=1.); m.add(tube([(x0-.1,.80,-.3),(x0-.02,.90,-.3)],[.07,.06],7),'sack',bias=.6)
    for k in range(4): x=-.7+.45*k; h=r.uniform(.25,.5); raw(m,[(x-.05,.72,.455),(x+.05,.72,.455),(x+.03+.03*r.random(),.72-h,.47),(x-.03,.72-h*.9,.47)],[[0,1,2],[0,2,3]],'leather',r.uniform(-.1,.8),(0,0,1))      # strips, cut as thin as soup wants them
def ceiling(m,v=0):                      # a piece of the floor above, and of the roof above that: it has come down in one night. All of it low enough to step over
    r=RNG(3351+v); R=((2.1,1.35),(1.6,1.0))[v]; 
    for k in range((7,5)[v]): a=r.uniform(-.5,.5)+(PI/2 if k%3==2 else 0); c=A((r.uniform(-.8,.8)*R[0]*.7,.12+.05*(k%3),r.uniform(-.7,.7)*R[1]*.7)); d=A((np.cos(a),r.uniform(-.06,.06),np.sin(a)*.8))*r.uniform(.6,1.25); timber(m,c-d,c+d,.17,.13,(0,1,0),r.uniform(.5,1.4),r=r,seg=2); 
    for _ in range((58,36)[v]):          # shingles, plaster with the laths still in it
        a,q=r.uniform(0,2*PI),np.sqrt(r.random())*1.1; c=A((R[0]*q*np.cos(a),.14*max(0,1-q)+.03+.04*r.random(),R[1]*q*np.sin(a))); M=rot((r.uniform(-14,14)*(1.2-q),r.uniform(0,180),r.uniform(-14,14)*(1.2-q))); w,l=r.uniform(.09,.17),r.uniform(.12,.20); p=r.random(); raw(m,[c+M@A(x) for x in((-w,0,l),(w,0,l),(w*.9,0,-l),(-w,0,-l*.8))],[[0,1,2],[0,2,3]],r.choice(['slate','rust','slate']) if p<.55 else 'sack',r.uniform(-.6,.8) if p<.55 else r.uniform(-1.4,-.4),(0,1,.1))
    for _ in range(9): stone(m,(r.uniform(-1,1)*R[0],.05,r.uniform(-1,1)*R[1]),(r.uniform(.06,.13),.06,r.uniform(.05,.10)),r,nu=5,nv=4)
    [flatbook(m,(r.uniform(-1,1)*R[0],.10,r.uniform(-1,1)*R[1]),r.uniform(0,180),r,1.1,open_=k%3==0,tilt=8) for k in range(6)]; leaves(m,3361+v,(.3,.05,.1),4,5,(.2,0),(0,1,0),.05,.14,size=.06)
def tree(m,v=0):                         # it has come up through the boards, and bears what the wind has brought it: pages
    r=RNG(3401+v); g=noise(3402+v,1.); q=Faces(); tips=[]
    def limb(p,d,L,w,k):
        P=[p]; 
        for i in range(4): d=unit(d+A((r.normal(0,.22),.10*(k>0),r.normal(0,.20)))); P.append(P[-1]+d*L/4)
        m.add(tube(P,np.linspace(w,w*.55,5),6 if k<1 else 4),'bark',bias=.5+.3*k); tips.extend(P[3:] if k else [])
        if k<2:
            for j in range((5,3)[k]): a=j*2*PI/(5,3)[k]+r.random(); i=int(r.integers(2,5)); limb(P[i],unit(A((np.cos(a),.75-.25*k,np.sin(a)*.8))),L*r.uniform(.52,.70),w*.5,k+1)
    limb(A((0,-.05,0)),A(((.10,-.12)[v],1,.02)),1.9,.17,0)
    for a in np.arange(6)*1.05+.3: m.add(tube([(0,.20,0),(.30*np.cos(a),.07,.26*np.sin(a)),(.62*np.cos(a+.2),-.02,.52*np.sin(a+.2))],[.10,.065,.02],4),'bark',bias=.4)
    for t in tips:
        for _ in range(2): c=t+r.normal(0,.13,3); M=rot((r.uniform(-50,50),r.uniform(0,180),r.uniform(-50,50))); s=r.uniform(.8,1.2); q.quad([tuple(c+M@A([x*s,0,z*s])) for x,z in((-.07,.10),(.07,.10),(.07,-.10),(-.07,-.10))],'sack',r.uniform(-.8,.8))
    for a in np.arange(8)*.8: timber(m,(.5*np.cos(a),.0,.45*np.sin(a)),(.78*np.cos(a),.10+.1*r.random(),.72*np.sin(a)),.16,.04,(0,1,0),1.,r=r,seg=1)      # the boards it has lifted
    q.put(m,(0,.8,.6))
def chart(m):                            # the whole valley on one hide, and seven tables in it, each ticked off; one is still without its tick
    r=RNG(3451); g=noise(3452,1.1); nx,nz=17,11; X=np.linspace(-3.1,3.1,nx); Z=np.linspace(-2.1,2.1,nz); P=A([[(x+.12*g([x*.7,z,0]),.016+.012*g([x*2,z*2,4])+.10*max(0,abs(x)-2.7)*(z>1.2 or z<-1.3),z+.10*g([x,z*.7,2])) for x in X] for z in Z]); torn=lambda i,j:(i in(0,1) and j==0) or (i==nx-2 and j>nz-4) or (i,j) in((9,0),(10,0),(0,7)); K=[[not torn(i,j) for i in range(nx-1)] for j in range(nz-1)]; V,F,C=cells(P,K)
    raw(m,V,F,'sack',[-2.1+.35*g([X[i]*1.3,Z[j]*1.3,9])-(.45 if i in(0,nx-2) or j in(0,nz-2) else 0) for j,i in C],(0,1,0)); y=.045; q=Faces()
    def stroke(pts,w,ra,bi): [q.quad([(a[0]-n[0],y,a[1]-n[1]),(a[0]+n[0],y,a[1]+n[1]),(b[0]+n[0],y,b[1]+n[1]),(b[0]-n[0],y,b[1]-n[1])],ra,bi) for a,b in zip(pts,pts[1:]) for n in(unit(A((-(b[1]-a[1]),b[0]-a[0],0)))[:2]*w,)]
    stroke([(-2.7,-.9),(-1.9,-.5),(-1.2,-.7),(-.4,-.1),(.5,.1),(1.2,.7),(2.1,.8),(2.8,1.4)],.055,'blueblack',.9); stroke([(-.4,-.1),(-.6,.8),(-1.3,1.7)],.035,'blueblack',.9)
    for x,z in((-2.2,.6),(-1.9,.8),(-1.6,.55),(1.6,-1.2),(1.9,-1.0),(2.2,-1.25),(2.5,-.9),(.1,-1.3)): stroke([(x-.17,z+.10),(x,z-.14),(x+.17,z+.10)],.018,'ink',1.)
    T=[(-2.3,-1.4),(-1.1,-1.3),(-.9,.35),(.3,1.3),(.9,-.6),(1.9,.1),(2.3,-.2+2.0)]; stroke(T,.010,'leather',.2)
    for i,(x,z) in enumerate(T): stroke([(x+.17*np.cos(a),z+.13*np.sin(a)) for a in np.linspace(0,2*PI,9)],.020,'ink',1.); i!=5 and stroke([(x-.10,z-.02),(x-.02,z+.10),(x+.20,z-.22)],.024,'capeb',2.4)
    q.put(m,(0,1,0)); [pile(m,(x,.03,z),n,r,1.2) for x,z,n in((-2.95,-1.85,2),(2.75,-1.8,1),(-2.9,1.9,1))]; wax(m,(2.6,.03,-1.5),r,4,.07,h=(.04,.12)); [stone(m,(x,.06,z),(.10,.07,.08),r) for x,z in((2.5,1.0),(-.4,2.0))]
def opened(m):                           # every book on the laying of tables, open at the same page, in rows before his desk
    r=RNG(3501)
    for j,z in enumerate((-.72,-.24,.26,.78)):
        for i in range(9): x=-2.5+.625*i+r.normal(0,.05)+.15*(j%2); (r.random()<.10 or abs(x)<.5 and j<1) or flatbook(m,(x,.0,z+r.normal(0,.04)),r.uniform(-13,13),r,1.25*r.uniform(.9,1.1),open_=True,tone=-.75)
    wax(m,(-2.95,0,.0),r,4,.08); wax(m,(2.95,0,.3),r,3,.07)
def soles(m):                            # one goes in on bare feet. Two rows of them have not been fetched
    r=RNG(3521); [cloisters.sandals(m,-1.9+.42*i+r.normal(0,.04),-.28*k+r.normal(0,.05),3522+i+20*k) for k in(0,1) for i in range(10) if (i,k) not in((3,0),(7,0),(1,1),(5,1),(6,1))]
def queue(m): r=RNG(3531); [bowl(m,(-3.1+.62*i+r.normal(0,.05),.0,.10*np.sin(i)+r.normal(0,.04)),r.uniform(.13,.16),r,i in(3,8)) for i in range(11) if i!=5]; wax(m,(.0,.0,-.02),r,8,.13,h=(.05,.24))      # they have put down a bowl each, to keep their places
def gap(m):                              # the boards are gone here: one looks down between the joists, and on one of them stands a bowl. Somebody had to burn something
    r=RNG(3801); g=noise(3802,1.6); n=12; q=Faces()
    for k in range(6): z=-.72+.27*k; a,b=-1.15+.35*g([0,k*.9,0])+.5*(k in(0,5)),1.10+.35*g([5,k*.9,0])-.5*(k in(0,5)); q.quad([(a,.006,z),(b,.006,z),(b,.006,z+.265),(a,.006,z+.265)],'ink',.0); [q.quad([(x,.010,z),(x+s_*r.uniform(.08,.34),.012,z+.05+.1*r.random()),(x,.010,z+.25)][:3]+[(x-s_*.02,.010,z+.13)],'wood',1.5) for x,s_ in((a,1),(b,-1))]
    for x in(-.85,-.1,.62): q.quad([(x-.07,.012,-.66),(x+.07,.012,-.66),(x+.07+.02*r.random(),.012,.84),(x-.07,.012,.84)],'wood',-.3)
    q.put(m,(0,1,0)); bowl(m,(-.1,.02,.22),.13,r); [timber(m,(x,.05,z),(x+l,.06+t,z+d),.20,.045,(0,1,0),1.2+r.uniform(-.4,.4),r=r,seg=2) for x,z,l,d,t in((-1.5,1.0,1.4,.12,.0),(.3,1.12,1.2,-.16,.04),(1.25,-.5,.5,1.1,.0))]; [m.add(tube([(x,.03,z),(x+.02,.10,z)],[.012,.016],4),'iron',bias=2.) for x,z in((-1.2,1.04),(.5,1.1),(1.4,-.2))]
def tally(m):                            # chalk on the boards: so many mouths, so many loaves, and it does not come out
    r=RNG(3811); q=Faces()
    def stroke(a,b,w=.014): a,b=A(a,float),A(b,float); n=unit(A((-(b-a)[1],(b-a)[0],0)))[:2]*w; q.quad([(a[0]-n[0],.008,a[1]-n[1]),(a[0]+n[0],.008,a[1]+n[1]),(b[0]+n[0],.008,b[1]+n[1]),(b[0]-n[0],.008,b[1]-n[1])],'sack',r.uniform(-.9,.1))
    for j in range(6):
        x=-1.5; z=-.85+.30*j
        for k in range(int(r.integers(9,24))): stroke((x+r.normal(0,.01),z-.10),(x+r.normal(0,.015),z+.09)); x+=.085 if k%5!=4 else .17; k%5==3 and stroke((x-.36,z+.06),(x+.02,z-.08))
    stroke((-1.6,.92),(1.2,.97),.018); [stroke((x-.10,1.05),(x+.10,1.27),.02) or stroke((x+.10,1.05),(x-.10,1.27),.02) for x in(.5,.9)]; stroke((-1.7,-1.05),(1.5,.5),.022); q.put(m,(0,1,0)); bowl(m,(1.55,0,.85),.13,r); wax(m,(-1.75,0,.9),r,3,.06); m.add(ell((1.2,.025,1.15),(.05,.022,.025),(0,30,0),nu=6,nv=4),'bone',bias=.3)
def flat(m):                             # a small stand that lies on its face; what was in it has run out on both sides
    r=RNG(3821); [timber(m,(-.95,.26+.015*k,z),(.95,.24,z+r.normal(0,.03)),.26,.035,(0,1,0),.8+r.choice((-.4,0,.4)),r=r,seg=2,bend=.004) for k,z in enumerate((-.42,-.14,.14,.42))]; raw(m,[(-.95,0,.56),(.95,0,.56),(.95,.24,.56),(-.95,.25,.56)],[[0,1,2],[0,2,3]],'wood',.1,(0,0,1)); [raw(m,[(k*.96,0,-.56),(k*.96,0,.56),(k*.96,.25,.56),(k*.96,.25,-.56)],[[0,1,2],[0,2,3]],'wood',-.3,(k,0,0)) for k in(1,-1)]; [timber(m,(x,.29,-.58),(x+.03,.29,.58),.12,.04,(0,1,0),1.6,r=r,seg=1) for x in(-.6,.55)]
    spill(m,r,-1.3,1.3,.60,1.05,13,7,.05); spill(m,r,1.05,1.7,-.5,.6,6,3); flatbook(m,(.1,.29,-.05),25,r,1.2,open_=True)
def sleeper(m):                          # somebody has slept here: a bed of books, the thick ones under the head; a cloak, a bowl, and the last of a candle
    r=RNG(3831)
    for i in range(4):
        for j in range(8): (i,j)!=(3,6) and flatbook(m,(-.42+.28*i+r.normal(0,.02),0,-.95+.28*j+r.normal(0,.02)),r.choice((0,90))+r.uniform(-7,7),r,1.2,open_=r.random()<.1,tone=-.3)
    for x in(-.28,.02,.30): pile(m,(x,.05,-.95),2,r,1.25)
    g=noise(3832,1.6); X=np.linspace(-.60,.66,8); Z=np.linspace(-.35,1.25,9); P=A([[(x+.08*g([x,z*1.3,1]),.13+.045*g([x*2.4,z*2,3]) if 0<i<7 else .03,z+.07*g([x*1.5,z,5])) for i,x in enumerate(X)] for z in Z]); V,F,C=cells(P); raw(m,V,F,'plumcloth',[-.2+r.choice((-.35,0,.35)) for _ in C],(0,1,.2)); bowl(m,(.95,0,-.62),.13,r); wax(m,(-.95,0,-.75),r,4,.07,h=(.03,.10)); _c.sandals(m,.95,.95,3833)
def trail(m): r=RNG(3841); [flatbook(m,(-1.9+.42*k+r.normal(0,.10),0,.35*np.sin(k*.8)+r.normal(0,.12)),r.uniform(0,180),r,r.uniform(1.,1.3),open_=k%4==1) for k in range(10)]; spill(m,r,-1.6,1.9,-.4,.6,0,14)      # from one shelf to the next, as they fell from somebody's arms
def prints(m):                           # somebody has stepped into the ink, and walked on, and stopped, and turned round
    r=RNG(3541); a=np.linspace(0,2*PI,14)[:-1]; raw(m,[(0,.012,0)]+[((.62+.2*np.sin(3*t))*np.cos(t),.010,(.34+.1*np.sin(2*t+1))*np.sin(t)) for t in a],[[0,i+1,(i+1)%13+1] for i in range(13)],'ink',1.2,(0,1,0)); q=Faces(); x,z,d=.6,.0,.06
    for k in range(17):
        x+=.40*np.cos(d); z+=.40*np.sin(d); d+=r.normal(.0,.10); s=(-1)**k*.10; R=ry(-np.degrees(d)-90); c=A((x-s*np.sin(d),.012,z+s*np.cos(d))); f=max(.35,1-k*.045)
        for p in (((-.045,-.02),(.045,-.02),(.05*f,-.13*f),(-.04*f,-.14*f)),((-.03,.10*f),(.03,.10*f),(.032,.02),(-.03,.02))): q.quad([tuple(c+R@A([u,0,v])) for u,v in p],'ink',1.1)
    q.put(m,(0,1,0))
def drift(m): heap(m,3561,(1.25,.70),.40,44,2)
def innards(m):                          # what was between the covers: nobody could eat that
    r=RNG(3581); q=Faces()
    for _ in range(26): a,d=r.uniform(0,2*PI),np.sqrt(r.random()); c=A((1.0*d*np.cos(a),.26*(1-d)+.01,.6*d*np.sin(a))); R=ry(r.uniform(0,180))@rx(r.uniform(-14,14)); h=r.uniform(.03,.09); V=[c+R@A(p) for p in((-.10,0,.14),(.10,0,.14),(.10,0,-.14),(-.10,0,-.14),(-.10,h,.14),(.10,h,.14),(.10,h,-.14),(-.10,h,-.14))]; raw(m,V,[[4,5,6],[4,6,7]],'sack',r.uniform(-.4,.5),(0,1,0)); [raw(m,[V[i],V[j],V[j+4],V[i+4]],[[0,1,2],[0,2,3]],'sack',-1.3,tuple(V[i]+V[j]-2*c)) for i,j in((0,1),(1,2),(3,0))]
    [leaf(q,(r.normal(0,.9),0,r.normal(0,.55)),r.uniform(0,180),r) for _ in range(12)]; q.put(m,(0,1,0))
import props,placeprops,cloisters as _c
THINGS=dict(sc_desk=desk,sc_desk_b=lambda m:desk(m,1),sc_desk_c=lambda m:desk(m,2),sc_desk_d=lambda m:desk(m,3),sc_lamp=lamp,sc_stand=stand_wax,sc_stand_b=lambda m:stand_wax(m,1),sc_post=post,sc_post_b=lambda m:post(m,1),sc_post_c=lambda m:post(m,2),sc_tower=tower,sc_tower_c=lambda m:tower(m,2),sc_case=case,sc_fall=fall,sc_fall_b=lambda m:fall(m,1),sc_master=master,sc_kettle=kettle,sc_bind=binders,sc_bind_b=lambda m:binders(m,1),
 sc_ceiling=ceiling,sc_ceiling_b=lambda m:ceiling(m,1),sc_tree=tree,sc_tree_b=lambda m:tree(m,1),sc_chart=chart,sc_opened=opened,sc_soles=soles,sc_gap=gap,sc_tally=tally,sc_flat=flat,sc_sleeper=sleeper,sc_trail=trail,sc_queue=queue,sc_prints=prints,sc_drift=drift,sc_innards=innards,sc_globe=crooked(placeprops.great_globe,3601,.05,.03,0.),sc_press=crooked(placeprops.book_press,3603,-.05,.04,6.),sc_brazier=crooked(props.brazier,3605,.04,.02,0.),sc_barrel=crooked(placeprops.barrel,3607,.05,.03,0.),sc_coffin=crooked(props.coffin,3609,.0,.03,0.),
 sc_heap=lambda m:heap(m,2617,(1.0,.66),.44,30,3))
# ---------------------------------------------------------------------------------------------------------------- round the ground of the map
NORTH=dict(sc_books_a=3,sc_books_b=3,sc_books_c=2,sc_books_d=2,sc_books_e=.25,sc_books_f=.25,sc_win=2.2,sc_notes=1.3,sc_door=1.2,sc_nook=1.3,sc_broken=.5,sc_low_c=.25,sc_side_l2=.2,sc_side_r2=.2)      # how often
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
            into=max(float(at(*(a+(b-a)*k))) for k in np.linspace(.08,.92,max(3,int(L/.3)))); a,b=[p+m*float(np.clip(into+.12,-.3,1.3)) for p in(a,b)]      # (behind every corner of the ground)
            c=(a+b)/2; kind='north' if m[1]<-.52 else 'south' if m[1]>.60 else 'side'; burnt=near(A_,*c,'burnt_stacks')<19
            if kind=='north':
                of=[k for k in NORTH if k[:6] not in('sc_low','sc_sid') and (k!='sc_broken' or r.random()<.5)] if solid(c,m,5.0) else ['sc_low','sc_low_b','sc_low_c']
                if burnt and of[0]!='sc_low': of=['sc_broken','sc_char_a','sc_char_b','sc_nook']
            else: of=['sc_low','sc_low_b','sc_low_c'] if kind=='south' else ['sc_side_l','sc_side_l2'] if m[0]<0 else ['sc_side_r','sc_side_r2']
            if t[0]<0 and kind!='side': a,b,t=b,a,-t
            seen={k for k,x,z in put_ if np.hypot(x-c[0],z-c[1])<17}; few=[k for k in of if k not in seen]; of=few if any(WIDE[k]<=L*1.15 for k in few) else of; names,s=dealt(L,of,r,last if kind=='north' else [],NORTH); u=0.
            for k in names:
                w=WIDE[k]*s; p=a+t*(u+w/2)+m*(.42 if kind=='north' else 0); u+=w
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
        if v<.70: break
        gx,gz=X0+(i+.5)*q,Z0+(j+.5)*q; y,x_=np.ogrid[0:D.shape[0],0:D.shape[1]]; D[np.hypot(x_-i,(y-j)*1.25)*q<3.1]=0; k='sc_heap'; s=round(float(np.clip(v/.62,.62,1.15)),2); put(k,gx,gz,int(r.integers(360)),s,round(s*r.uniform(.9,1.35),2),round(s*r.uniform(.85,1.2),2)); n+=1      # (one mesh, turned any way: the engine draws them in one call)
    print(len(put_),'stretches to the north,',n,'heaps')
def standing(x0,z0,x1,z1,t,seed=0):      # shelves that stand free: (mesh, x, z, yaw, sx, sy, sz, height) ...
    L=np.hypot(x1-x0,z1-z0); a,b=A((x0,z0),float),A((x1,z1),float); d=(b-a)/L; r=RNG(int(abs(x0*7+z0*13+x1))+seed); out=[]; up=abs(d[0])<.60; burnt=np.hypot((x0+x1)/2-122,(z0+z1)/2-76)<17
    if (d[0]<0 and not up) or (d[1]<0 and up): a,b,d=b,a,-d
    if up and 24<x0<44 and 100<min(z0,z1)<102: return [(k,x0,101.2+2.45+4.9*i,0,.92,1.,.97,0) for i,k in enumerate((('sc_domino','sc_domino_b'),('sc_domino_b','sc_domino_c'))[int(x0)%2])]      # (the one leans on the other: it was pinned to a shelf that they do)
    of=['sc_cups_a','sc_cups_b'] if not up and np.hypot((x0+x1)/2-156,(z0+z1)/2-24)<16 else ['sc_rack_a','sc_rack_b','sc_rack_c','sc_rack_d','sc_rack_e'] if up else ['sc_char_a','sc_char_b'] if burnt else ['sc_free_a','sc_free_b','sc_free_c','sc_free_d']; names,s=dealt(L,of,r,[],dict(sc_free_d=.15,sc_rack_c=.2,sc_free_c=.5,sc_char_b=.6,sc_cups_b=.6)); u=0.
    for k in names:
        w=WIDE[k]*s; p=a+d*(u+w/2); u+=w
        if up: out.append((k,p[0],p[1],round(float(np.degrees(np.arctan2(d[0],d[1]))),1),.93,r.uniform(.92,1.10),round(s*1.01,3),0))
        else: out.append((k,p[0],p[1],round(cloisters.turned(d),1),round(s*1.0,3),r.uniform(.92,1.08),1,0))
    return out
# ---------------------------------------------------------------------------------------------------------------- what is in it
LOOK=dict(moon_tint=[.70,.92,1.06],fog_color=[.130,.100,.085],shaft_color=[.034,.048,.060])
SWAP=dict(writing_desk=['sc_desk','sc_desk_b','sc_desk_c','sc_desk_d','sc_desk_c'],lamp_hang='sc_lamp',candle_stand=['sc_stand','sc_stand_b'],oak_post=['sc_post','sc_post_b','sc_post_c'],book_pile=['sc_tower','sc_tower_c'],master_desk='sc_master',great_globe='sc_globe',book_press='sc_press',trestle_table=['sc_bind','sc_bind_b'],brazier='sc_brazier',barrel='sc_barrel',
 coffin='sc_coffin',well='gh_well',statue_a='cl_saint_a',statue_b='cl_saint_b',tree='sc_tree',tree_b='sc_tree_b',drum='sc_innards',book_drift='sc_drift',bones='',br_shelf='sc_case',br_books='sc_tower')
def swap(place):
    n={}
    for p in place:
        to=SWAP.get(p[0]); k=p[0]
        if isinstance(to,list): to=to[n.get(k,0)%len(to)]; n[k]=n.get(k,0)+1
        if to is not None: p[0]=to
        if to=='sc_lamp': p[3]=int(p[1]*47+p[2]*31)%360      # (one mesh, hung askew another way each time)
    place[:]=[p for p in place if p[0]]
HOLES=[(28.5,27.5,2.6,3.),(124.,81.5,2.4,2.6),(76.5,45.6,1.2,1.7),(99.,119.5,1.6,2.),(163.,84.,1.5,1.9),(47.,110.5,1.4,1.8)]      # where the ceiling has come down: x, z, and how far
LIE=['sc_trail','sc_gap','sc_sleeper','sc_tally','sc_flat']
def rooms(A_,geo,place,lights,put,cluster,wins,walkm):      # what each room has that one remembers
    at={p['key']:p['at'] for p in A_.get('pieces',[])}
    x,z=at['book_door']; put('sc_soles',x-3.6,z+7.6,2); put('sc_soles',x+4.2,z+4.6,-4); put('sc_queue',x+.2,z-2.2,1); lights.append(dict(p=[x+.2,.5,z-2.],r=3.4,s=2.6,k=1,cast=0,flick=1))
    x,z=at['copy_hall']; put('sc_prints',x-4.2,z+2.2,-14)
    x,z=at['map_room']; put('sc_chart',x+.4,z+4.2,-5)
    x,z=at['master_desk']; put('sc_opened',x,z-3.1,0)
    x,z=at['bindery']; put('sc_innards',x+6.2,z+1.2,30)
    for q in place:                       # the fire under the kettle is lower than that of a brazier
        if q[0]=='sc_brazier' and np.hypot(q[1]-at['bindery'][0],q[2]-at['bindery'][1])<14:
            q[0]='sc_kettle'
            for l in lights:
                if np.hypot(l['p'][0]-q[1],l['p'][2]-q[2])<.5: l.pop('flame',None); l['p'][1]=.5; l['r']=3.6
    for i,(x,z,rx_,rz_) in enumerate(HOLES):
        put(('sc_ceiling','sc_ceiling_b')[i>1],x+(-.2 if i!=0 else 4.4),z+(.4 if i!=0 else 4.2),(8,-20,14,-9,24,-15)[i]); wins.append(dict(x=x-.6,z=z,n=3 if i<2 else 2,w=rx_*.9,h=rz_*3.,kind='cloud')); wins.append(dict(x=x+rx_*1.1,z=z+1.2,n=2,w=rx_*.5,h=rz_*1.6,kind='cloud'))
    strew(A_,geo,place,lights,put,walkm)
def strew(A_,geo,place,lights,put,walkm,step=14.,seed=83):      # no picture of bare boards: wherever nothing stands for a few metres, somebody has left something. All of it low
    r=RNG(seed); big=lambda n:not n.startswith(('sc_lamp','tuft','stones')); things=[(p[1],p[2],2.5 if p[0].startswith('sc_') else 1.6) for p in place if big(p[0])]+[(q['at'][0],q['at'][1],1.4) for q in geo['props']]+[(q['at'][0],q['at'][1],1.6) for k in('finds','people','waypoints','topples') for q in geo.get(k,[])]; walls=[b['wall'] for b in geo['block'] if 'wall' in b]
    for x0,z0,x1,z1,_ in walls: n=int(np.hypot(x1-x0,z1-z0)/1.)+1; things+=[(x0+(x1-x0)*u,z0+(z1-z0)*u,1.9) for u in np.linspace(0,1,n)]
    lain=[]; n=0; W=A([p for w in geo['walk'] for p in w['poly']]); X0,Z0=W.min(0); X1,Z1=W.max(0)
    for z_ in np.arange(Z0+3,Z1,step*.72):
        for x_ in np.arange(X0+3+r.uniform(0,4),X1,step):
            for _ in range(24):
                x,z=x_+r.uniform(-2.6,2.6),z_+r.uniform(-2.,2.)
                if walkm(x,z)<1.7 or any(np.hypot(x-a,(z-b)*1.15)<c+1.1 for a,b,c in things): continue
                laid=near(A_,x,z,'reading_garden')<15 or near(A_,x,z,'burnt_stacks')<17; of=[k for k in LIE if not(laid and k in('sc_gap','sc_tally')) and all(np.hypot(x-a,z-b)>(46 if k!='sc_trail' else 38) for q,a,b in lain if q==k)]
                if not of: break
                k=of[n%len(of)]; n+=1; put(k,x,z,int(r.integers(-25,26))+(180 if k in('sc_trail','sc_gap') and r.random()<.5 else 0)); lain.append((k,x,z)); things.append((x,z,3.4)); break
    print(len(lain),'things on bare boards')
def open_to_the_sky(x,z): return (abs(x-114)<4 and 17<z<24) or (abs(x-154.4)<4.6 and 114<z<119.5) or any(abs(x-a)<c+1.5 and abs(z-b)<d+1.5 for a,b,c,d in HOLES)
def dry(rect):                            # no rain but under the holes: the rest of the room as a few upright boxes
    x0,z0,w,d=rect; H=sorted([(x-a,z-b,x+a,z+b) for x,z,a,b in HOLES]); cut=sorted({x0-20,x0+w+20,*[v for h in H for v in(h[0],h[2])]}); out=[]
    for a,b in zip(cut,cut[1:]):
        Z=sorted((h[1],h[3]) for h in H if h[0]<=a and h[2]>=b); z=z0-20
        for p,q in Z: out.append([a,z,b,p]); z=q
        out.append([a,z,b,z0+d+20])
    return [[round(float(v),2) for v in q] for q in out]
def worn(A_,geo): return dict(lines=[[[[round(float(x),2),round(float(z),2)] for x,z in p['points']],round(p['width']*.62,2)] for p in A_.get('paths',[])],spots=[[p['at'][0],p['at'][1],2.2] for p in A_.get('pieces',[])])
if __name__=='__main__':
    import sys
    pick=lambda n:len(sys.argv)<2 or any(a in n for a in sys.argv[1:])
    for n,b in MESHES.items(): pick(n) and b().m.save(50 if any(k in n for k in('free','char','cups')) else 'eye')
    for n,b in {**RACKS,**SILLS}.items():
        if pick(n): x=b(); (x.m if isinstance(x,Stretch) else x).save(40)
    for n,b in BEAMS.items(): pick(n) and b().save()
    for n,b in THINGS.items():
        if pick(n): m=Model(n); m.skinned=False; b(m); m.save(False)
