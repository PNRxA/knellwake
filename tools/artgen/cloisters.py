"""The stone of Saint Ebb's: arcades, walls and houses of pale ashlar that somebody set by hand seven hundred years ago, and that nobody has mended since the silence.
Built like the rooms (halls.py): stretches of five to seven metres, each one mesh, bent as a whole at the end. u runs along a stretch, its foot is at z=0, what stands behind it lies at z<0.
* `arcade`: bays of their own breadth, height and fate (`whole`, `open`: its crown has come down, `stub`: only columns, `blind`: somebody has walled it up), on a low wall that stops feet; behind it
  the walk, and over the walk a roof of slates with holes in it.
* `wall_`, `low`, `along`, `heap`: walls without arches, what is left of one towards the south, one that one looks along, and what has fallen down.
`lay` puts them round the ground of an open map (openland.py asks for it): it follows the edge, rounds its steps off and fills what is left over with fallen stone.
`python3 cloisters.py [name]` writes the meshes. Nothing in here is solid: what stops feet are the edges in the game's data."""
import numpy as np
from kit import *
from oldhouses import *
from halls import Stretch,settled
PALE=('statue','statue','dust','statue','stone'); OLD=('statue','stone','dust','stone'); DIM=('wall','stone','wall')
def ashlar(m,a,b,y0,top,seed,z=0.,tone=0.,ramps=PALE,big=1.,skip=None,deep=.34,moss=.035,out=.055,back=True,high=None):
    """hewn stones in courses that wander: each a face of its own, a little out of line, with the light on its upper edge; where nothing lies on it one sees its top"""
    r=RNG(seed); g=noise(seed+1,.8); H=high or max(top(a+(b-a)*k/24) for k in range(25)); Y=[y0]
    while Y[-1]<H: Y.append(Y[-1]+r.uniform(.20,.33)*big)
    V=[];F=[];R=[];B=[]; W=lambda u,y:y+.05*g([u*.9,y*.5,0])
    def quad(p,ra,bi): k=len(V); V.extend(p); F.extend([[k,k+1,k+2],[k,k+2,k+3]]); R.extend([ra]*2); B.extend([bi]*2)
    for j,(p,q) in enumerate(zip(Y,Y[1:])):
        u=a-r.uniform(0,.30)*big; row=r.normal(0,.10)
        while u<b-.04:
            w=r.uniform(.26,.62)*big; c=u+w/2; l,h=max(u,a),min(u+w,b); u+=w; t=top((l+h)/2)
            if h-l<.07 or (p+q)/2>t or skip and skip((l+h)/2,(p+q)/2): continue
            e=lambda:r.uniform(.008,.020); zz=z+r.uniform(0,out)+(.05 if r.random()<.06 else 0); j_=lambda:r.normal(0,.006); k_=lambda:r.normal(0,.012)
            P=[(l+e(),W(l,p)+e()+k_(),zz+j_()),(h-e(),W(h,p)+e()+k_(),zz+j_()),(h-e(),W(h,q)-e()+k_(),zz+j_()),(l+e(),W(l,q)-e()+k_(),zz+j_())]; mo=r.random()<moss*3.5*(g([l*1.1,p*.6,9])>.55)*(1. if p<.45 else .25); ra='moss' if mo else r.choice(ramps); bi=.85+tone+row+r.choice((-.65,-.2,.1,.35,.5))-(.55 if p<.30 else 0)-(1.3 if mo else 0)-(.6 if ra=='dust' else 0)
            quad(P,ra,bi); bare=(q+Y[min(j+2,len(Y)-1)])/2>t or j+2>=len(Y); d=deep if bare else .06
            quad([P[3],P[2],(P[2][0],P[2][1],zz-d),(P[3][0],P[3][1],zz-d)],'moss' if bare and r.random()<.07 else ra,bi+(.85 if bare else .75)-(.0 if ra!='moss' else .2))
    if F: raw(m,V,F,R,B,(0,.5,1))
    if back:                            # the dark in the joints
        n=max(1,round((b-a)/.28)); us=np.linspace(a,b,n+1); ys=np.arange(y0,H+.01,.28); ys=ys if len(ys)>1 else A([y0,y0+.28]); P=A([[(u,y,z-.03) for u in us] for y in ys])
        patches(m,P,[[1 if (ys[j]+.42)<top((us[i]+us[i+1])/2) and not(skip and skip((us[i]+us[i+1])/2,(ys[j]+ys[j+1])/2)) else None for i in range(n)] for j in range(len(ys)-1)],lambda k:('wall',-1.6),(0,0,1),9)
def column(m,x,y0,y1,r,w=.13,z=-.12,tone=1.0,cap=True,lean=0.):          # round, on a worn base, a bell of plain leaves above it
    k=r.uniform(.92,1.1); X=lambda y:x+lean*(y-y0); n=7
    m.add(ell((x,y0+.05,z),(w*1.55,.07,w*1.55),(0,r.uniform(-9,9),r.uniform(-4,4)),pw=3.,nu=8,nv=4),'statue',bias=tone+.1); top=y1-(.20 if cap else 0); q=(y0+top)/2+r.uniform(-.15,.15)
    m.add(tube([(X(y0),y0+.06,z),(X(q),q,z),(X(top),top,z)],[w*k,w*k*.94,w*k*.90],n),'statue',bias=tone); m.add(tube([(X(q),q-.012,z),(X(q),q+.012,z)],[w*k*1.01]*2,n),'wall',bias=-.3)
    if cap: m.add(tube([(X(top),top-.02,z),(X(top),top+.10,z),(X(y1),y1-.02,z)],[w*.95,w*1.25,w*1.85],n),'dust',bias=tone-.1); brick(m,(X(y1),y1+.02,z),(w*1.95,.045,w*1.9),(0,r.uniform(-5,5),r.uniform(-4,4)),'statue',tone+.7)
def rise(x,h,p=1.22): return h*max(0,1-abs(x)**p)**.66       # a pointed arch that has sagged; x from -1 to 1
def ring(m,c,w,y,h,seed,keep=lambda q:True,tone=1.25,z=.06):    # its stones, each a wedge of its own length, some pushed out, some gone
    r=RNG(seed); n=int(r.integers(9,12)); T=np.linspace(-1,1,n+1)+np.concatenate([[0],r.normal(0,.018,n-1),[0]]); X=np.sin(T*PI/2); P=A([(c+w*x,y+rise(x,h)) for x in X]); M=A((c,y-.15*h))
    for i in range(n):
        if not keep((T[i]+T[i+1])/2): continue
        d=r.uniform(.19,.30); s=r.choice((0,0,0,-.05)) if abs(T[i]+T[i+1])<.9 else 0; e=.010; a,b=P[i],P[i+1]; t=unit(np.append(b-a,0))[:2]; a,b=a+t*e+(0,s),b-t*e+(0,s); na,nb=[unit(np.append(q-M,0))[:2] for q in(a,b)]; o=z+r.uniform(0,.03); A_,B_=a+na*d,b+nb*d
        bi=tone+r.choice((-.4,0,.25,.5)); V=[(*a,o),(*b,o),(*B_,o),(*A_,o),(*B_,o-.10),(*A_,o-.10)]; raw(m,V[:4],[[0,1,2],[0,2,3]],r.choice(('statue','dust','statue')),bi,(0,0,1)); raw(m,V,[[3,2,4],[3,4,5]],'statue',bi+.9,(0,1,.3))
        raw(m,[(*a,o),(*b,o),(*b,o-.32),(*a,o-.32)],[[0,1,2],[0,2,3]],'wall',-.6,(-na[0],-na[1]+.3,0))
def scratched(m,x,y,seed,z=.055,n=5):   # names, and below them strokes for the days without supper
    r=RNG(seed)
    for k in range(2):
        u=x
        for _ in range(int(r.integers(4,7))): h=r.uniform(.05,.09); brick(m,(u,y-.13*k,z),(.008,h/2,.006),(0,0,r.uniform(-28,28)),'ink',2); r.random()<.5 and brick(m,(u+.02,y-.13*k+r.uniform(-.02,.03),z),(.026,.008,.006),(0,0,r.uniform(-30,30)),'ink',2); u+=r.uniform(.055,.085)
    for k in range(n): brick(m,(x+.05*k,y-.29,z),(.007,.045,.006),(0,0,r.uniform(-6,6)),'ink',2)
    brick(m,(x+.10,y-.29,z),(.13,.007,.006),(0,0,14),'ink',2)
def rooflet(m,a,b,H,seed,hole=None,back=2.05,up=.85,tone=-.25):    # the slates over the walk, from the arches up to the wall behind
    S=Slope((a-.12,H+.02,.20),(b+.12,H-.02,.20),(a-.08,H+up,-back),(b+.08,H+up-.04,-back)); shingles(m,S,seed,hole=hole,w=.42,ex=.37,gone=.05,slip=.16,moss=.16,tone=tone,ramps=('slate','slate','stone','slate','wall')); r=RNG(seed+1)
    if hole: rafters(m,S,seed+2,lambda x,t:hole(x,max(t,.12)),.45,.35,.62)
    timber(m,S(0,-.01,-.06),S(1,-.01,-.06),.10,.08,(0,0,1),.6,r=r,seg=5); return S
def arcade(name,bays,seed,H=2.58,roof=None,lean=.02,sag=.16,skew=.0,ground=.50,marks=(),inner=(),walk=True,ivy=()):
    """bays: (breadth, height of the arch over its springing, fate). roof: None or the hole in it"""
    W=sum(b[0] for b in bays); s=Stretch(name,W,H,seed,lean,sag,skew,.07); m=s.m; r=s.r; e=noise(seed+5,2.2); X=np.concatenate([[0],np.cumsum([b[0] for b in bays])]); y1=1.30; fate=[b[2] for b in bays]
    spring=[y1+r.normal(0,.05) for _ in X]
    def arch_(u):                       # which bay, and where in it, -1 to 1 over the opening
        k=min(len(bays)-1,int(np.searchsorted(X,u,side='right'))-1); k=max(0,k); c=(X[k]+X[k+1])/2; w=bays[k][0]/2-.20; return k,(u-c)/w,c,w
    def top(u):                         # where the wall over the arches ends
        k,x,c,w=arch_(u); f=bays[k][2]; t=H+.03*e([u*2,0,0])
        if f=='open': t=min(t,y1+.25+1.5*max(0,abs(x)-.42)**.8*1.5+.12*e([u*4,1,0]))
        if f=='stub': t=.3
        for i,q in ((k-1,abs(u-X[k])),(k+1,abs(u-X[k+1]))):
            if 0<=i<len(bays) and bays[i][2]=='stub' and f!='stub': t=min(t,y1+.5+q*2.6+.16*e([u*4,2,0]))
        return t
    def hollow(u,y):
        k,x,c,w=arch_(u); f=bays[k][2]; return f!='blind' and abs(x)<1 and y>ground and y<spring[k]+rise(x,bays[k][1])+.20 and (y>y1-.05 or True) or abs(x)>=1 and ground<y<y1+.02
    ashlar(m,0,W,y1+.02,top,seed+11,z=.0,skip=hollow,tone=-.10,high=H)
    low=lambda u:ground+.05*e([u*1.5,0,7])-(.20 if bays[arch_(u)[0]][2]=='stub' and e([u*2.,5,0])>.25 else 0)
    ashlar(m,0,W,0,low,seed+12,z=.06,tone=.0,deep=.36,big=.92,moss=.10,high=ground+.05)
    for k,x in enumerate(X):             # the columns; where both neighbours are gone one of them has broken off
        f={bays[i][2] for i in(k-1,k) if 0<=i<len(bays)}; h=spring[k]+.02 if f!={'stub'} else r.uniform(.80,1.15); column(m,x,ground-.02,h,r,w=.135,z=-.10,cap=f!={'stub'},lean=r.normal(0,.03))
    for k,(b,h,f) in enumerate(bays):
        c=(X[k]+X[k+1])/2; w=b/2-.20; y=(spring[k]+spring[k+1])/2+.04
        if f=='stub':
            q=r.choice((-1,1)); ring(m,c,w,y,h,seed+31+k,lambda t:False); continue
        broken=r.uniform(.30,.46); ring(m,c,w,y,h,seed+31+k,(lambda t:abs(t+.1)>broken) if f=='open' else (lambda t:True))
        if f=='blind': inside=lambda u,c=c,w=w,y=y,h=h:y+rise((u-c)/w,h)-.05; stones(m,(c-w-.02,ground-.05,-.16),(1,0,0),2*w+.04,y+h-ground,seed+51+k,top=lambda u,c=c,w=w:inside(c-w+u)-ground+.05,moss=.16,ramps=('stone','statue','stone','dust'))
    if walk:
        raw(m,[(0,.03,-.1),(W,.03,-.1),(W,.03,-2.1),(0,.03,-2.1)],[[0,1,2],[0,2,3]],'wall',-1.5,(0,1,0)); [flag(m,x,z,r.uniform(.24,.40),r) for x in np.arange(.4,W,.85) for z in(-.75,-1.45) if r.random()<.75]
        ashlar(m,0,W,0,lambda u:(H+.75 if not roof or roof is True else H+.65)-.12*(e([u*1.3,3,0])+1),seed+13,z=-2.1,tone=-1.25,ramps=DIM,big=1.35,out=.03,moss=.03)
        for what,x in inner:
            if what=='door': raw(m,[(x-.42,0,-2.03),(x+.42,0,-2.03),(x+.42,1.25,-2.03),(x,1.72,-2.03),(x-.42,1.25,-2.03)],[[0,1,2],[0,2,3],[0,3,4]],'ink',1.2,(0,0,1)); sandals(m,x+.64,-1.66,seed+3)
            if what=='board':            # the long table, scrubbed white; a bowl for each, a bench without anybody
                [timber(m,(x-2.5,.78,z),(x+2.6,.76+r.normal(0,.012),z),.24,.06,(0,1,0),1.7+r.normal(0,.3),r=r,seg=4,bend=.004) for z in(-1.34,-1.08,-.82)]; timber(m,(x-2.5,.72,-.68),(x+2.6,.70,-.68),.11,.03,(0,0,1),.5,r=r); [timber(m,(x+q*2.1,0,z),(x+q*2.1,.74,z),.10,.10,(0,0,1),.4,r=r,seg=1) for q in(1,-1) for z in(-.75,)]; [bowl(m,(x-2.2+.56*i+r.normal(0,.04),.80,-.86-.36*(i%2)),.13,r,i==5) for i in range(9)]
            if what=='bowls': [bowl(m,(x+.34*i+r.normal(0,.03),.05,-.62+r.normal(0,.03)),.12,r,i==3) for i in range(5)]
        if roof: rooflet(m,0,W,H,seed+14,hole=None if roof is True else roof)
    [scratched(m,x,y,seed+70+i) for i,(x,y) in enumerate(marks)]; [leaves(m,seed+80+i,(x,H-.1,.05),5,17,(r.normal(0,.25),-.8),(0,0,1),.10,.14,high=H+.1,wide=.62) for i,x in enumerate(ivy)]
    return s
def sandals(m,x,z,seed):                 # two soles and a strap: somebody has gone in, and did not want to be heard
    r=RNG(seed)
    for q in (-.10,.10): a=r.uniform(-26,26); R=ry(a); c=A((x+q,.05,z+r.uniform(-.05,.05))); m.add(ell(c,(.055,.022,.135),(0,a,0),nu=8,nv=4),'leather',bias=2.2); m.add(tube([c+R@A((-.055,.0,.03)),c+R@A((0,.06,.04)),c+R@A((.055,.0,.03))],[.014]*3,4),'wood',bias=-.6)
def drum(m,c,r,w=.15,L=.5,turn=None):    # a piece of a column that lies there
    c=A(c,float); a=r.uniform(0,PI) if turn is None else turn; d=A((np.cos(a),.0,np.sin(a)))*L/2; m.add(tube([c-d+(0,w*.9,0),c+d+(0,w*.9,0)],[w,w*.95],8),'statue',bias=r.uniform(-.2,.5)); brick
def heap(m,seed,R=(.9,.55),h=.40,n=15,pieces=1):       # what has come down from a wall: hewn stones, drums, a wedge or two, grass between them
    r=RNG(seed); rubble(m,0,0,R[0],R[1],h*.8,0,seed)
    for _ in range(n): a,q=r.uniform(0,2*PI),np.sqrt(r.random()); s=r.uniform(.10,.21)*(1.15-.4*q); brick(m,(R[0]*q*np.cos(a),h*.8*(1-q)**1.1+s*.30,R[1]*q*np.sin(a)),(s*r.uniform(.9,1.6),s*.55,s),(r.uniform(-15,15),r.uniform(-40,40),r.uniform(-15,15)),r.choice(PALE),.5+r.uniform(-.8,.5))
    [drum(m,(r.uniform(-.5,.5)*R[0],h*.15,R[1]*r.uniform(.3,.9)),r) for _ in range(pieces)]
def wall_(name,W,seed,H=2.5,gap=None,windows=(),niches=(),lean=.02,sag=.18,tower=(),marks=(),door_=None):       # a wall without arches: small windows with nothing behind them, a niche for a dish, buttresses
    s=Stretch(name,W,H,seed,lean,sag,.02,.09); m=s.m; r=s.r; e=noise(seed+5,1.7); f=breach(W,H,*gap,seed+6,.75,2.0) if gap else (lambda u:H); top=lambda u:min(f(u),H+.16*e([u*1.4,0,0]))
    win=lambda u,y:any(abs(u-c)<.20 and .95<y<1.78 or abs(u-c)<.20*(1-(y-1.78)/.3) and 1.78<=y<2.08 for c in windows) or any(abs(u-c)<.24 and .72<y<1.18 for c in niches) or door_ is not None and abs(u-door_)<.50 and y<1.45
    ashlar(m,0,W,0,top,seed+1,skip=win,tone=-.1,moss=.07); ashlar(m,0,W,0,lambda u:.30,seed+2,z=.10,tone=.1,moss=.12,big=1.2,deep=.12,back=False)
    for c in windows: raw(m,[(c-.24,.9,-.10),(c+.24,.9,-.10),(c+.24,2.12,-.10),(c-.24,2.12,-.10)],[[0,1,2],[0,2,3]],'ink',1.,(0,0,1)); brick(m,(c,.90,.06),(.32,.05,.10),(0,0,r.uniform(-4,4)),'statue',1.1); [brick(m,(c+q*.25,1.35+.28*k,.05),(.055+.02*(k%2),.13,.04),(0,0,r.uniform(-3,3)),'dust',.5+r.normal(0,.2)) for q in(1,-1) for k in(-1,0,1)]; [brick(m,(c+q*.14,1.93,.05),(.055,.20,.04),(0,0,q*34),'dust',.8) for q in(1,-1)]
    for c in niches: raw(m,[(c-.27,.68,-.14),(c+.27,.68,-.14),(c+.27,1.22,-.14),(c-.27,1.22,-.14)],[[0,1,2],[0,2,3]],'ink',1.6,(0,0,1)); brick(m,(c,.70,.05),(.33,.045,.16),(0,0,r.uniform(-3,3)),'statue',1.2); brick(m,(c,1.24,.05),(.36,.07,.09),(0,0,r.uniform(-4,4)),'dust',.8); bowl(m,(c,.75,.02),.13,r)
    for c in tower: ashlar(m,c-.24,c+.24,0,lambda u:min(f(c)-.1,1.9),seed+40+int(c*9),z=.26,tone=.15,deep=.26,big=.95); raw(m,[(c+.23,0,.24),(c+.23,0,-.02),(c+.23,min(f(c),1.85),-.02),(c+.23,min(f(c),1.85),.24)],[[0,1,2],[0,2,3]],'wall',-.9,(1,0,0))
    if door_ is not None: raw(m,[(door_-.52,0,-.12),(door_+.52,0,-.12),(door_+.52,1.5,-.12),(door_-.52,1.5,-.12)],[[0,1,2],[0,2,3]],'ink',1.2,(0,0,1)); door(m,(0,0,-.02),(1,0,0),door_,.84,1.42,seed+8,bar=True); ring(m,door_,.52,1.15,.48,seed+9); sandals(m,door_+.66,.26,seed)
    if gap: c=(gap[0]+gap[1])/2; q=Model('q'); q.skinned=False; q.fit=lambda v,_=None:m.fit(A(v,float)+(c,0,-.05)); heap(q,seed+7,((gap[1]-gap[0])*.62,.26),.55,13,0); join(m,q)
    [scratched(m,x,y,seed+70+i) for i,(x,y) in enumerate(marks)]; return s
def join(m,q): m.F+=[f+m.n for f in q.F]; m.V+=q.V; m.N+=q.N; m.U+=q.U; m.B+=q.B; m.W+=q.W; m.n+=q.n
def low(name,W,seed,H=.66,gone=.25,cope=.6):       # what stands to the south, or is left of a wall: no higher than a knee or a hip, its coping in pieces
    s=Stretch(name,W,1.,seed,0,.0,.02,.10); m=s.m; r=s.r; e=noise(seed+5,1.1); t=lambda u:H*(1+.10*e([u*2.3,1,0])-(.45 if e([u*.9,7,0])>1-2*gone else 0)); ashlar(m,0,W,0,t,seed+1,tone=.05,deep=.40,moss=.14,high=H*1.1); u=.05
    while u<W-.3:
        w=min(r.uniform(.45,.95),W-u); c=u+w/2; u+=w
        if r.random()<cope: brick(m,(c,t(c)+.055,-.17),(w/2-.015,.055,.25),(r.uniform(-3,3),r.uniform(-4,4),r.uniform(-4,4)),r.choice(('statue','dust')),1.0+r.uniform(-.3,.3))
    return s
def along(name,L,seed,H=.95):            # a wall one looks along: no two stones of its crown alike, here and there it has lost some; from z=-L/2 to L/2
    m=Model(name); m.skinned=False; r=RNG(seed); g=noise(seed+1,1.3); b=noise(seed+2,.5); h=lambda z:max(.30,H+.20*g([0,0,z])-.75*max(0,g([0,5,z*.7])-.25)); x_=lambda z:.10*b([0,0,z]); z=-L/2
    while z<L/2-.08:
        k=min(r.uniform(.24,.56),L/2-z); k=L/2-z if L/2-z-k<.15 else k; c=z+k/2; z+=k; y=h(c)+r.normal(0,.03); X=x_(c)+r.normal(0,.025); w=r.uniform(.19,.27); tw=r.uniform(-9,9); brick(m,(X,y/2-.06,c),(w-.04,y/2,k/2+.01),(0,tw*.4,0),'wall',-1.2)
        for q in (1,-1):
            for v in range(3): brick(m,(X+q*(w-.05)+r.normal(0,.012),.16+v*.30,c+r.uniform(-.06,.06)),(.07,min(.135,max(.02,(y-.16-v*.30)/2+.07)),k/2-.012),(0,tw*.5,0),r.choice(PALE),-.1+r.choice((-.5,0,.3))) if .05+v*.30<y else None
        u=r.random(); top=lambda a,f,l,t:brick(m,(X+a,y+.02+r.normal(0,.02),c+r.uniform(-.03,.03)),(f,r.uniform(.05,.09),l),(r.uniform(-6,6),tw+t,r.uniform(-7,7)),r.choice(('statue','dust','statue','stone')),.85+r.uniform(-.55,.4))
        if u<.50: a=r.uniform(-.35,.35)*w; top(-w/2+a/2,(w+a)/2-.01,k/2-.015,r.uniform(-4,4)); top(w/2+a/2,(w-a)/2-.01,k/2-.03,r.uniform(-4,4))
        elif u<.86: top(0,w+r.uniform(-.02,.04),k/2-.012,0)
    for _ in range(int(L*1.6)): q=r.uniform(.06,.14); brick(m,(r.choice((-1,1))*r.uniform(.30,.46),q*.4,r.uniform(-L/2,L/2)),(q*1.2,q*.6,q),(r.uniform(-12,12),r.uniform(0,90),r.uniform(-12,12)),r.choice(PALE),.3+r.uniform(-.6,.5))
    return m
# ---------------------------------------------------------------------------------------------------------------- things
def pillar(m,v):                         # a column of drums that have slid on each other; `v` 0: what is left of two arches springs from it, 1: it leans, 2: its upper half lies round it
    r=RNG(1301+v); y=.20; x=z=0.; n=(5,4,2)[v]; lean=(.02,.075,-.03)[v]; brick(m,(0,.07,0),(.40,.08,.40),(0,r.uniform(-8,8),0),'statue',.5); m.add(ell((0,.17,0),(.35,.08,.35),pw=2.6,nu=10,nv=4),'statue',bias=1.)
    for k in range(n):
        h=r.uniform(.34,.44); x+=lean*.4+r.normal(0,.022); z+=r.normal(0,.018); w=.235-.008*k; m.add(tube([(x,y,z),(x,y+.02,z),(x,y+h-.02,z),(x,y+h,z)],[w*.90,w,w*.98,w*.88],9),r.choice(('statue','dust','statue')),bias=.85+r.choice((-.4,0,.3))); y+=h
    if v<2: m.add(tube([(x,y,z),(x,y+.08,z),(x,y+.24,z)],[.23,.28,.38],9),'dust',bias=.9); m.add(ell((x,y+.27,z),(.37,.06,.35),(r.uniform(-4,4),r.uniform(-12,12),r.uniform(-5,5)),pw=3.2,nu=10,nv=4),'statue',bias=1.3); v==1 and [brick(m,(x+a,y+.36+.5*h,z+b),(w_,h,d_),(r.uniform(-4,4),t,r.uniform(-5,5)),c_,1.+e_) for a,b,w_,h,d_,t,c_,e_ in((-.10,.02,.19,.11,.17,14,'dust',0),(.16,-.05,.12,.07,.14,-20,'statue',.3))]; y+=.33
    if v==0:
        for q in (1,-1):
            n_=(3,2)[q<0]
            for k in range(n_): a=.16+.30*k; c=A((x+q*(.30+.62*(1-np.cos(a))),y+.02+.95*np.sin(a)*.85,z)); brick(m,c,(.15,.16,.20),(0,r.uniform(-4,4),-q*np.degrees(a)*.8),r.choice(('statue','dust')),1.1+r.uniform(-.3,.4))
        brick(m,(x,y+.20,z),(.20,.22,.20),(0,3,0),'statue',.7); leaves(m,1390,(x+.1,y-.05,z+.22),4,14,(.1,-.9),(0,0,1),.06,.10,high=3.,wide=.3)
    for _ in range((5,7,9)[v]): q=r.uniform(.07,.15); a=r.uniform(-.4,PI+.4); brick(m,(np.cos(a)*r.uniform(.45,.75),q*.45,np.sin(a)*r.uniform(.42,.62)),(q*1.25,q*.6,q),(r.uniform(-15,15),r.uniform(0,90),r.uniform(-12,12)),r.choice(PALE),.6+r.uniform(-.6,.5))
    if v==2: drum(m,(.42,0,.50),r,.21,.42,.5)
def chest(m):                            # an abbot on his own tomb, worn to a shape by hands; the bowl on his breast has a hollow where a coin was laid every winter
    r=RNG(1331)
    brick(m,(0,.08,0),(1.02,.09,.60),(0,1.5,.6),'statue',.2); brick(m,(0,.44,0),(.84,.30,.42),(0,0,-.5),'wall',-.6); ring_=lambda x:[brick(m,(x+q*.15,.38,.45),(.032,.20,.035),(0,0,q*2),'dust',.9) for q in(1,-1)]
    for k in range(5): x=-.66+.33*k+r.normal(0,.01); raw(m,[(x-.12,.20,.432),(x+.12,.20,.432),(x+.12,.55,.432),(x,.70,.432),(x-.12,.55,.432)],[[0,1,2],[0,2,3],[0,3,4]],'ink',1.5,(0,0,1)); ring_(x); [brick(m,(x+q*.07,.61,.45),(.026,.10,.03),(0,0,q*42),'dust',1.1) for q in(1,-1)]
    for a,b,t in ((-1.02,.28,1.6),(.31,1.0,-3.2)): brick(m,((a+b)/2,.80+.01*t,0),((b-a)/2,.065,.56),(0,t*.5,t),'statue',1.)
    m.add(ell((.08,.94,0),(.55,.11,.19),(0,2,0),pw=2.3,nu=12,nv=6),'dust',bias=.5); m.add(ell((-.56,.97,0),(.13,.11,.12),nu=9,nv=6),'dust',bias=.9); brick(m,(-.62,.89,0),(.18,.045,.22),(0,4,0),'statue',.6); [m.add(tube([(-.30,.98,q*.19),(-.05,1.05,q*.13),(.05,1.06,q*.03)],[.05,.045,.035],6),'dust',bias=.8) for q in(1,-1)]; bowl(m,(.10,1.02,.0),.11,r); [brick(m,(r.uniform(-.9,.9),.05,.72),(.09,.045,.06),(0,r.uniform(0,90),8),'statue',.4) for _ in range(4)]
def bench(m):                            # forty brothers, seven hundred years: two hollows, polished
    U=np.linspace(-.95,.95,15); dip=lambda x:.075*(np.exp(-((x+.42)/.19)**2)+np.exp(-((x-.44)/.21)**2)); P=A([[(x,(.43-dip(x)*k)*t+(.28 if t==0 else 0),z+.02*np.sin(x*4)) for x in U] for z,k,t in((-.20,.4,1),(0,1,1),(.20,.9,1),(.21,.0,0))]); V,F,C=cells(P); raw(m,V,F,'statue',[(1.2,1.7,.1)[a]+(1.1 if dip((U[b]+U[b+1])/2)>.04 and a<2 else 0) for a,b in C],(0,1,.5))
    [brick(m,(x,.15,.0),(.13,.16,.15),(0,t,0),'dust',.2) for x,t in((-.68,4),(.70,-6))]; bowl(m,(.02,.43,-.03),.10,RNG(1351))
def arch_down(m,v=0):                    # an arch that lies in the grass as it fell, its columns beside it; one steps over it
    r=RNG(1361+v); w,h=((1.25,1.9),(1.05,1.5))[v]; T=np.linspace(-1,1,11); P=[A((w*np.sin(t*PI/2),-.2-rise(np.sin(t*PI/2),h))) for t in T]
    for i,(a,b) in enumerate(zip(P,P[1:])):
        if i in((2,),(4,7))[v]: continue
        c=(a+b)/2+r.normal(0,.05,2); d=b-a; slid=.22*(i>5)*(v==0); brick(m,(c[0]*1.1+slid,.09+r.uniform(-.03,.03),c[1]*1.05+slid*.6),(np.hypot(*d)/2+.02,.11,.20),(r.uniform(-7,7),turned(d)+r.uniform(-9,9),r.uniform(-7,7)),r.choice(('statue','dust','statue')),.75+r.uniform(-.5,.4))
    for q,t,L in ((-1,1.45,.9),(1,1.15,.62)): c=A((q*(w+.05),0,.55+.1*q)); drum(m,c,r,.13,L,t); d=A((np.cos(t),0,np.sin(t))); drum(m,c+d*(L*.5+.34)+(q*.12,0,0),r,.125,.44,t+r.uniform(-.5,.5)); m.add(ell(c-d*(L/2+.16)+(0,.13,0),(.22,.14,.22),(50,30*q,10),pw=3.,nu=8,nv=4),'dust',bias=.7)
    for _ in range(9): q=r.uniform(.06,.13); brick(m,(r.normal(0,.9),q*.35,r.normal(-.7,.8)),(q*1.2,q*.5,q),(r.uniform(-12,12),r.uniform(0,90),r.uniform(-12,12)),r.choice(PALE),.3+r.uniform(-.6,.5))
def footings(m,v=0):                     # where a wall once stood: its lowest course in the grass, and a corner of the next one
    r=RNG(1365+v); g=noise(1367+v,.9)
    for p,q in (((-2.4,0),(2.3,.12)),((2.3,.1),(2.45,-1.9)))[:2-v]:
        p,q=A(p,float),A(q,float); L=np.hypot(*(q-p)); d=(q-p)/L; u=0.
        while u<L:
            k=r.uniform(.28,.62); c=p+d*(u+k/2)+A((-d[1],d[0]))*.08*g([u,0,0]); u+=k; n=g([u*.9,3,0])
            if n<-.25: continue
            H=.05 if n<.8 else .10; brick(m,(c[0],H*.6,c[1]),(k/2-.015,H,.20),(r.uniform(-5,5),turned(d)+r.uniform(-7,7),r.uniform(-5,5)),r.choice(PALE),.55+r.uniform(-.6,.4)); r.random()<.4 and brick(m,(c[0]+r.normal(0,.1),.05,c[1]+r.uniform(.28,.42)),(.11,.06,.08),(0,r.uniform(0,90),r.uniform(-9,9)),r.choice(PALE),.2)
def shoesrow(m):                         # by the door, in a row, the smallest last
    r=RNG(1371); [sandals(m,-1.1+.42*i+r.normal(0,.04),r.normal(0,.05),1372+i) for i in range(6) if i!=3]
def scree(m,v=0): r=RNG(1381+v); [brick(m,(r.normal(0,.34),q*.35,r.normal(0,.24)),(q*1.2,q*.5,q),(r.uniform(-14,14),r.uniform(0,90),r.uniform(-14,14)),r.choice(PALE),.3+r.uniform(-.7,.5)) for q in r.uniform(.07,.17,7)]
def paled(of,seed,lean=.05,sag=.03,twist=4.,more=-.1):        # a thing of the old dark stone in the pale one, and no longer straight
    from halls import crooked
    def b(m): crooked(of,seed,lean,sag,twist)(m); [u.__setitem__((u[:,0]==RAMP['wall'],1),u[u[:,0]==RAMP['wall'],1]+more) or u.__setitem__((u[:,0]==RAMP['wall'],0),RAMP['statue']) for u in m.U]
    return b
import props
A_=lambda v:np.array(v,float)
SWAP=dict(column=['cl_pillar_a','cl_pillar_c','cl_pillar_b'],tomb='cl_tomb',grave0='cl_grave_a',grave1='cl_grave_b',grave2='cl_grave_c',statue_a='cl_saint_a',statue_b='cl_saint_b',well='gh_well',trough='oh_trough',drum='cl_heap_b',stones=['cl_scree','cl_scree_b'],table_alms='oh_bare',table_laid='oh_bowls_b',trestle_table='gh_table',bread_basket='gh_basket',bench='cl_bench',lantern='cl_lantern',pylon='cl_pylon',wall_stub='cl_footing',fallen_cross='cl_arch_down')
# what tells of them, put down by hand: mesh, x, z, yaw. All of it low enough to step over
LEFT=[('cl_bench',93.0,90.55,2),('cl_bench',146.6,109.75,-3),('cl_bench',80.5,86.9,1),('cl_bench',99.2,111.9,-4),('cl_bench',155.8,66.3,3),('oh_bowls',131.0,110.0,1),('oh_bowls',142.6,110.15,-2),('oh_bowls_b',129.5,122.9,2),('oh_bowls_b',112.0,126.9,-3),('cl_sandals',124.6,85.75,3),('cl_sandals',151.6,66.35,-4),('oh_bowls_b',71.6,167.5,3)]
def swap(place):
    n={}
    for p in place:
        to=SWAP.get(p[0]); k=p[0]
        if isinstance(to,list): to=to[n.get(k,0)%len(to)]; n[k]=n.get(k,0)+1
        if to: p[0]=to
FLOOR,MOON=1.6,.46                       # how much paler its floors are than elsewhere, and how much of the ground the moon finds
def bones(name,W,seed):                  # the wall of the charnel: niches full of skulls and long bones, swept clean below
    s=wall_(name,W,seed,2.62,lean=.02,sag=.14); m=s.m; r=s.r; n=round(W/1.65)
    for i in range(n):
        c=W*(i+.5)/n; w=.58; y=.50+r.normal(0,.04); h=.62; brick(m,(c,y+h*.72,.055),(w+.02,h*.95,.02),(0,0,r.uniform(-1,1)),'ink',1.); ring(m,c,w,y+h,.55,seed+20+i,z=.09)
        for j in range(4):
            for k in range(5-j%2):
                x=c-w+.13+.232*k+(.1 if j%2 else 0); Y=y+.10+.235*j
                if Y>y+h+rise((x-c)/w,.5)-.12 or r.random()<.10: continue
                if (i+j)%4==3: m.add(tube([(x,Y-.02,.05),(x+r.normal(0,.01),Y-.02,.16)],[.062,.055],6),'bone',bias=r.uniform(-1.6,-.5)); continue
                m.add(ell((x,Y,.10),(.100,.108,.085),(0,r.uniform(-20,20),r.uniform(-9,9)),nu=8,nv=6),'bone',bias=r.uniform(-1.1,.1)); [brick(m,(x+q*.040,Y-.012,.185),(.024,.026,.006),(0,0,0),'ink',2) for q in(1,-1)]
        brick(m,(c,y-.02,.10),(w+.08,.05,.15),(0,0,r.uniform(-2,2)),'dust',1.2)
    return s
def house(name,W,D,he,rise_,seed,lean=.02,sag=.30,door_u=.5,windows=(),tower=(),gap=None,lit=(),hole=None,chim=None,marks=(),ivy=()):
    """a house of hewn stone under slates, built like those of the village (`House`): walls, roof and shadow are parts of their own. gap: where its front has come down"""
    h=House(name,seed,bent(W,he+rise_,lean,sag,seed,'x',D,he)); m=h.w; x0=-W/2; r=RNG(seed); e=noise(seed+5,1.9); X=Model('q'); X.skinned=False; X.fit=lambda v,_=None:h.fit(A(v,float)+(x0,0,0)); f=breach(W,he,*gap,seed+6,.70,1.9) if gap else (lambda u:he+.06)
    win=lambda u,y:any(abs(u-c)<.21 and .95<y<1.80 or abs(u-c)<.21*(1-(y-1.8)/.3) and 1.8<=y<2.1 for c in windows) or door_u and abs(u-door_u*W)<.52 and y<1.5
    if gap: void(X,gap[0]-.8,gap[1]+.8,-.12,he+.1,2.4)
    ashlar(X,0,W,0,f,seed+1,skip=win,tone=-.05); ashlar(X,0,W,0,lambda u:.32,seed+2,z=.11,tone=.1,moss=.12,big=1.2,deep=.12,back=False,skip=lambda u,y:door_u and abs(u-door_u*W)<.52)
    for c in windows:
        l=c in lit; raw(X,[(c-.25,.9,-.09),(c+.25,.9,-.09),(c+.25,2.14,-.09),(c-.25,2.14,-.09)],[[0,1,2],[0,2,3]],'fire' if l else 'blueblack',.2 if l else -.4,(0,0,1)); brick(X,(c,1.45,-.04),(.018,.52,.02),(0,0,0),'iron',.6); [brick(X,(c,y,-.04),(.22,.016,.02),(0,0,0),'iron',.6) for y in(1.2,1.6)]
        brick(X,(c,.90,.07),(.34,.05,.11),(0,0,r.uniform(-4,4)),'statue',1.5); [brick(X,(c+q*.26,1.10+.27*k,.055),(.055+.022*(k%2),.125,.04),(0,0,r.uniform(-3,3)),'dust',1.+r.normal(0,.2)) for q in(1,-1) for k in range(3)]; [brick(X,(c+q*.145,1.97,.055),(.055,.21,.04),(0,0,q*34),'dust',1.3) for q in(1,-1)]
        if l: h.lamp(x0+c,1.2,.9,2.2)
    for c in tower: ashlar(X,c-.25,c+.25,0,lambda u:min(f(c)-.1,he*.78),seed+40+int(c*9),z=.36,tone=.2,deep=.36,big=.95); raw(X,[(c+.24,0,.34),(c+.24,0,0),(c+.24,he*.74,0),(c+.24,he*.74,.34)],[[0,1,2],[0,2,3]],'wall',-.6,(1,0,0)); raw(X,[(c-.24,0,.34),(c-.24,0,0),(c-.24,he*.74,0),(c-.24,he*.74,.34)],[[0,1,2],[0,2,3]],'wall',-.2,(-1,0,0))
    if door_u: door(X,(0,0,-.02),(1,0,0),door_u*W,.90,1.50,seed+8,bar=True); ring(X,door_u*W,.56,1.2,.50,seed+9); sandals(X,door_u*W+.74,.42,seed)
    join(m,X); side=lambda u:he-.05+rise_*max(0,1-abs(u-D/2)/(D/2)); [stones(m,(x,0,z),(0,0,q),D,he+rise_-.1,seed+3,top=side,ramps=PALE,big=1.25) for x,z,q in((W/2,0,-1),(x0,-D,1))]
    ho=holed(*hole,seed+9) if hole else None; S=h.saddle(W,D,he,rise_,seed,roof='slabs',moss=.20,hole=ho,ramps=('slate','stone','slate','wall','stone'),tone=-.15,w=.42,ex=.36,slip=.18,gone=.07)
    if hole: rafters(h.r,S,seed+21,ho,.40,.34,.55)
    h.solid(x0-.20,-D-.28,W/2+.20,.27)
    if gap: q=Model('q'); q.skinned=False; c=(gap[0]+gap[1])/2+x0; q.fit=lambda v,_=None:h.fit(A(v,float)+(c,0,-.35)); heap(q,seed+7,((gap[1]-gap[0])*.55,.55),.62,20,1); join(m,q)
    if chim is not None: c=(W*chim,he+rise_*.45,-D*.38); k=chimney(h.r,c,rise_*.55+.95,seed+80,lean=(.10,0)); lit and h.smoke.append(k); h.body(c[0]-.3,c[2]-.25,c[0]+.3,c[2]+.25,c[1],c[1]+rise_*.55+.9)
    [leaves(h.w,seed+50+i,(x,.1,.08),6,22,(r.normal(0,.15),1),(0,0,1),.10,.13,high=he-.25) for i,x in enumerate(ivy)]; [scratched(X,x,y,seed+70+i) for i,(x,y) in enumerate(marks)]; return h
MESHES=dict(
 cl_arc_a=lambda:arcade('cl_arc_a',[(2.35,.98,'whole'),(2.05,.84,'whole'),(2.35,1.02,'whole')],901,2.62,True,.03,.30,.02,marks=((5.2,.42),),inner=(('door',3.35),('bowls',.8))),
 cl_arc_b=lambda:arcade('cl_arc_b',[(2.10,.90,'whole'),(2.45,1.0,'open'),(2.20,.88,'whole')],913,2.52,holed(.30,.72,914),-.05,.34,-.03,ivy=(1.2,5.6)),
 cl_arc_c=lambda:arcade('cl_arc_c',[(2.30,.95,'open'),(2.15,.9,'stub'),(2.30,.9,'stub')],927,2.50,None,.05,.12,.02,inner=(('door',1.0),)),
 cl_arc_d=lambda:arcade('cl_arc_d',[(2.15,.94,'blind'),(2.35,.90,'whole')],939,2.60,True,-.02,.14,.01,marks=((.45,.42),),inner=(('bowls',2.6),),ivy=(4.0,)),
 cl_wall_a=lambda:wall_('cl_wall_a',6.6,961,2.55,windows=(1.5,5.1),niches=(3.3,),tower=(.3,6.3),marks=((3.9,1.5),)),
 cl_wall_b=lambda:wall_('cl_wall_b',6.4,973,2.45,gap=(2.3,4.5),windows=(1.1,),tower=(.3,),lean=-.04),
 cl_wall_c=lambda:wall_('cl_wall_c',4.4,985,2.35,door_=2.7,windows=(1.1,),tower=(.25,),lean=.035),
 cl_wall_d=lambda:wall_('cl_wall_d',2.3,997,2.30,tower=(.3,),lean=-.03,sag=.05),
 cl_wall_e=lambda:wall_('cl_wall_e',2.3,999,2.45,windows=(1.2,),lean=.04,sag=.05),
 cl_wall_f=lambda:wall_('cl_wall_f',2.4,1001,2.35,gap=(1.5,2.9),lean=.02,sag=.05),
 cl_low=lambda:low('cl_low',4.5,1031),cl_low_b=lambda:low('cl_low_b',4.5,1039,.62,.55,.35),cl_low_c=lambda:low('cl_low_c',2.25,1043,.68,.2),
 cl_along=lambda:along('cl_along',4.5,1051),cl_along_b=lambda:along('cl_along_b',4.5,1061,.80),cl_along_c=lambda:along('cl_along_c',2.25,1069,.9),
 cl_bones=lambda:bones('cl_bones',6.75,1083),
 cl_free_a=lambda:arcade('cl_free_a',[(2.15,.90,'whole'),(2.25,.95,'open'),(2.15,.9,'stub')],1091,2.35,None,.05,.16,.0,.55,walk=False),
 cl_free_b=lambda:arcade('cl_free_b',[(2.10,.9,'stub'),(2.30,.92,'whole')],1097,2.30,None,-.05,.08,.0,.52,walk=False,ivy=(4.2,)),
 cl_free_c=lambda:arcade('cl_free_c',[(2.20,.9,'stub'),(2.10,.9,'open'),(2.30,.9,'stub')],1103,2.25,None,.03,.10,.0,.58,walk=False),
 cl_free_e=lambda:arcade('cl_free_e',[(2.20,.92,'whole'),(2.30,.9,'stub')],1117,2.32,None,.06,.10,.0,.56,walk=False,marks=((3.0,.40),)),
 cl_free_f=lambda:arcade('cl_free_f',[(2.15,.90,'open'),(2.25,.95,'whole'),(2.20,.92,'whole')],1123,2.38,None,-.045,.20,.0,.54,walk=False,ivy=(.3,)),
 cl_arc_t=lambda:arcade('cl_arc_t',[(2.25,.95,'whole'),(2.35,1.0,'whole'),(2.15,.9,'open')],1129,2.60,holed(.62,1.05,1130),.03,.24,.01,inner=(('board',3.3),)),
 cl_free_d=lambda:wall_('cl_free_d',4.5,1109,1.55,gap=(2.0,3.4),lean=.04,sag=.1),
 cl_arc_e=lambda:arcade('cl_arc_e',[(2.20,.86,'whole'),(2.30,.95,'open')],947,2.48,holed(.45,1.05,948),.045,.12,-.02),
)
THINGS=dict(**{f'cl_pillar_{k}':(lambda m,v=v:pillar(m,v)) for v,k in enumerate('abc')},cl_tomb=chest,cl_bench=bench,cl_sandals=shoesrow,cl_scree=scree,cl_arch_down=arch_down,cl_arch_down_b=lambda m:arch_down(m,1),cl_footing=footings,cl_footing_b=lambda m:footings(m,1),cl_pylon=paled(props.pylon,1413,.02,.0,2.),cl_scree_b=lambda m:scree(m,1),cl_grave_a=paled(lambda m:props.grave(m,0),1401,.09),cl_grave_b=paled(lambda m:props.grave(m,1),1403,-.07),cl_grave_c=paled(lambda m:props.grave(m,2),1405,.05),
 cl_saint_a=paled(lambda m:props.statue(m,'sword'),1407,-.03,.02,3.,.0),cl_saint_b=paled(lambda m:props.statue(m,'pray'),1409,.045,.02,3.,.0),cl_lantern=paled(props.lantern,1411,.035,.0,3.),cl_heap=lambda m:heap(m,1003),cl_heap_b=lambda m:heap(m,1011,(.70,.50),.36,11,1),cl_heap_c=lambda m:heap(m,1019,(1.15,.60),.46,18,2))
# the houses; `homes` of the looks say where they stand (tools/maps/act1.py)
STONE=dict(
 cl_cellar=lambda n:house(n,11.0,4.9,2.45,1.95,1201,.02,.46,.30,(1.3,5.6,7.6,9.7),(.3,4.5,10.7),chim=.30,ivy=(4.6,)),
 cl_guest=lambda n:house(n,8.3,4.6,2.55,2.1,1213,-.03,.36,.62,(1.3,3.1,7.1),(.3,),chim=-.28,lit=(3.1,),ivy=(-3.6,)),
 cl_guest_b=lambda n:house(n,6.5,4.3,2.20,1.7,1223,.045,.30,0,(1.2,),(6.2,),gap=(2.6,5.2),hole=(.38,.86)),
 cl_dorter=lambda n:house(n,9.2,4.9,2.65,2.0,1237,.03,.42,.16,(3.0,4.7),(2.2,9.0),gap=(5.6,8.2),hole=(.58,.92),ivy=(-.9,)),
 cl_warm=lambda n:house(n,7.4,4.6,2.35,2.1,1249,-.045,.34,.72,(1.2,3.1),(.3,7.1),chim=-.34),
 cl_fire=lambda n:house(n,7.2,4.5,2.5,1.9,1271,.035,.38,.24,(3.4,5.3),(.3,6.9),chim=.28,lit=(3.4,),ivy=(3.2,)),
 cl_small=lambda n:house(n,5.2,4.4,2.40,1.8,1259,.05,.26,.34,(3.9,),(.3,),chim=.25),
)
HOMES.update(STONE)
# where they stand: all of them within what is solid on the map anyway, so nothing that stops feet has moved
HOUSES=[('cl_cellar',69,166.7,0,1),('cl_guest',130.5,167.7,0,1),('cl_guest_b',138.3,167.65,-1,1),('cl_small',123,85.1,1,1),('cl_warm',70,141.6,1,1),('cl_warm',98,157.6,-1,-1),('cl_dorter',155.1,165.6-100,0,1),('cl_fire',138,65.6,1,-1)]
def strew(A,at,place,put,seed=91):        # on the way through the grass there is no picture without a trace of what stood there: where neither wall nor house is near, something of it lies in the grass
    r=RNG(seed); STONE_=('cl_','grave','angel'); near=[(p[1],p[2]) for p in place if p[0].startswith(STONE_) and not p[0].startswith(('cl_scree','cl_lantern'))]; all_=[(p[1],p[2]) for p in place if not p[0].startswith(('tuft','stones','cl_scree'))]; n=0; of=['cl_arch_down','cl_footing','cl_arch_down_b','cl_footing_b']
    for w in A.get('paths',[]):
        P=A_(w['points']); L=np.hypot(*np.diff(P,axis=0).T); T=np.concatenate([[0],np.cumsum(L)])
        for u in np.arange(3,T[-1],3.):
            c=A_([np.interp(u,T,P[:,k]) for k in(0,1)])
            if any(abs(c[0]-x)<7.5 and -6.5<z-c[1]<5. for x,z in near): continue
            for _ in range(40):
                a=r.uniform(0,2*PI); q=w['width']/2+r.uniform(1.6,4.2); x,z=c[0]+q*np.cos(a),c[1]+q*np.sin(a)*.8
                if float(at(x,z))<2.4 or any(np.hypot(x-e,z-f)<2.7 for e,f in all_) or min(np.hypot(*(P-(x,z)).T))<w['width']/2+1.2: continue
                put(of[n%4],x,z,int(r.integers(-28,29))); near.append((x,z)); all_.append((x,z)); n+=1; break
    print(n,'traces in the grass')
def worn(A,geo):                         # where feet went for seven hundred years: along the ways of the map, and where the brothers stood
    return dict(lines=[[[[round(float(x),2),round(float(z),2)] for x,z in p['points']],round(p['width']*.62,2)] for p in A.get('paths',[])],spots=[[p['at'][0],p['at'][1],2.2] for p in A.get('pieces',[])])
# ---------------------------------------------------------------------------------------------------------------- round the ground of an open map
WIDE=dict(cl_arc_a=6.75,cl_arc_b=6.75,cl_arc_c=6.75,cl_arc_d=4.5,cl_arc_e=4.5,cl_wall_a=6.6,cl_wall_b=6.4,cl_wall_c=4.4,cl_wall_d=2.3,cl_wall_e=2.3,cl_wall_f=2.4,cl_bones=6.75,cl_free_a=6.55,cl_free_b=4.4,cl_free_c=6.6,cl_free_d=4.5,cl_free_e=4.5,cl_free_f=6.6,cl_arc_t=6.75,cl_low=4.5,cl_low_b=4.5,cl_low_c=2.25,cl_along=4.5,cl_along_b=4.5,cl_along_c=2.25)
def outline(free,q,R=1.9,off=.28):        # the edge of the free ground with its steps rounded off towards the solid: loops of points in cells, the solid on their right; and what is left before them
    from scipy import ndimage as nd
    f=np.pad(free,90); d=nd.distance_transform_edt(~f)*q; big=d<R; C=nd.distance_transform_edt(big)*q>R-off; C|=f; step={}
    for (dj,di),(a,b) in {(0,1):((0,1),(1,1)),(0,-1):((1,0),(0,0)),(1,0):((1,1),(1,0)),(-1,0):((0,0),(0,1))}.items():
        for j,i in zip(*np.nonzero(C&~np.roll(C,(-dj,-di),(0,1)))): step.setdefault((j+a[0],i+a[1]),[]).append((j+b[0],i+b[1]))
    loops=[]
    while step:
        s=next(iter(step)); P=[s]; c=s
        while c in step:
            o=step[c]; n=o.pop(); 
            if not o: del step[c]
            P.append(n); c=n
            if c==s: break
        P=A(P[:-1],float)[:,::-1]-90
        if len(P)>24: loops.append(nd.gaussian_filter1d(P,11.,axis=0,mode='wrap'))
    return loops,(C&~f)[90:-90,90:-90],d[90:-90,90:-90]
def within(p,x,z): return sum((az>z)!=(bz>z) and x<(bx-ax)*(z-az)/(bz-az)+ax for (ax,az),(bx,bz) in zip(p,p[1:]+p[:1]))%2==1
def straight(P,t):                       # fewer points, none further off than t
    def go(i,j):
        a,b=P[i],P[j]; e=b-a; L=np.hypot(*e)+1e-9; d=np.abs((P[i+1:j]-a)@A([-e[1],e[0]])/L) if j>i+1 else A([])
        if not len(d) or d.max()<t: return [i]
        k=i+1+int(d.argmax()); return go(i,k)+go(k,j)
    k=int(np.argmax(np.hypot(*(P-P[0]).T))); return go(0,k)+go(k,len(P)-1)+[len(P)-1]      # (it is closed)
def dealt(L,of,r,last):                  # pieces that together are as long as L, no kind twice within three
    out=[]; left=L
    while left>1.1 or not out:
        fit=[k for k in of if WIDE[k]<=left*1.16 and k not in last[-2:]] or [k for k in of if WIDE[k]<=left*1.16] or [min(of,key=lambda k:WIDE[k])]
        p=A([WIDE[k]*(2.2 if k[:6]=='cl_arc' else .35 if k=='cl_free_d' else 1) for k in fit]); k=fit[int(r.choice(len(fit),p=p/p.sum()))]; out.append(k); last.append(k); left-=WIDE[k]
    return out,L/sum(WIDE[k] for k in out)
def turned(t): return float(np.degrees(np.arctan2(-t[1],t[0])))      # of something whose front looks down the screen
def lay(at,rect,put,cluster,homes=(),doors=(),courts=(),water=(),wins=None,seed=77):
    """everything round the ground: arcades and walls to its north, what is low to its south, walls one looks along at its sides, and fallen stone in every step that is left over"""
    import sys; sys.setrecursionlimit(9000); r=RNG(seed); X0,Z0,X1,Z1=rect; q=.1; nx,nz=int((X1-X0)/q),int((Z1-Z0)/q); z,x=np.mgrid[0:nz,0:nx]; free=at(X0+(x+.5)*q,Z0+(z+.5)*q)>0
    wet=lambda x,z:any(np.hypot(*(A(w,float)-(x,z)).T).min()<2.4 or within(w,x,z) for w in water)
    loops,over,deep=outline(free,q); last=[]; put_=[]; houses=[]
    for n,hx,hz,yaw,side in homes: p=A([put_at for pl in plan(n,hx,hz,yaw,side) for put_at in pl]); houses.append((*p.min(0),*p.max(0)))
    solid=lambda c,m,to:all(float(at(*(c+m*k)))<-.05 for k in np.arange(.6,to,.5))
    for P in loops:
        P=P*q+(X0,Z0); k0=int(np.argmax(np.hypot(*(P-P.mean(0)).T))); P=np.roll(P,-k0,0); P=np.concatenate([P,P[:1]]); I=straight(P,.60); V=[P[i] for i in I]
        for a,b in zip(V,V[1:]):
            L=np.hypot(*(b-a)); t=(b-a)/max(L,1e-6); m=A([-t[1],t[0]])
            if L<.7: continue
            if wet(*((a+b)/2)): continue
            if float(at(*((a+b)/2+m*.8)))>float(at(*((a+b)/2-m*.8))): m=-m
            into=max(float(at(*(a+(b-a)*k))) for k in np.linspace(.08,.92,max(3,int(L/.3)))); a,b=[p+m*float(np.clip(into+.12,-.3,.9)) for p in(a,b)]      # (behind every corner of the ground)
            c=(a+b)/2; kind='north' if m[1]<-.52 else 'south' if m[1]>.60 else 'side'; here=next((k for k,(x0,z0,x1,z1) in courts if x0-1.5<c[0]<x1+1.5 and abs(c[1]-z0)<1.8),None)
            if kind=='north':
                ruin=min(1,.30+.35*(c[0]>100)+r.uniform(-.25,.25)); of=(['cl_arc_a','cl_arc_b','cl_arc_d','cl_arc_e']+(['cl_wall_a','cl_wall_c'] if here is None else [])+(['cl_arc_c','cl_wall_b'] if ruin>.45 else [])) if solid(c,m,5.6) else ['cl_wall_a','cl_wall_b','cl_wall_c'] if solid(c,m,3.6) else ['cl_low','cl_low_b','cl_low_c']
                if here=='ossuary': of=['cl_bones']
                if c[1]<110 and c[1]>108 and 123<c[0]<151: of=['cl_arc_t']
                if of[0]!='cl_low' and L<5.: of=of+['cl_wall_d','cl_wall_e','cl_wall_f']
            else: of=['cl_low','cl_low_b','cl_low_c'] if kind=='south' else ['cl_along','cl_along_b','cl_along_c']
            if t[0]<0 and kind!='side': a,b,t=b,a,-t
            seen={k for k,x,z in put_ if np.hypot(x-c[0],z-c[1])<15}; few=[k for k in of if k not in seen or k=='cl_bones']; of=few if any(WIDE[k]<=L*1.16 for k in few) else of
            names,s=dealt(L,of,r,last); u=0.
            for k in names:
                w=WIDE[k]*s; p=a+t*(u+w/2)+m*(.14 if kind=='north' else 0); u+=w
                if any(x0-.9<p[0]<x1+.9 and z0-.5<p[1]<z1+1.3 for x0,z0,x1,z1 in houses) or any(min(d[0],d[2])-.8<p[0]<max(d[0],d[2])+.8 and min(d[1],d[3])-.8<p[1]<max(d[1],d[3])+.8 for d in doors): continue
                sy=r.uniform(.94,1.07)
                if kind=='side': g=p+m*.27; put(k,g[0],g[1],round(float(np.degrees(np.arctan2(t[0],t[1])))+180*int(r.integers(2)),1),1,sy,round(s*1.03,3))
                elif kind=='south': g=p+m*.30; put(k,g[0],g[1],round(turned(t),1),round(s*1.02,3),sy,1)
                else:
                    put(k,p[0],p[1],round(turned(t),1),round(s*1.01,3),sy,1); put_.append((k,*p))
                    if wins is not None and k in('cl_arc_a','cl_arc_b','cl_arc_d','cl_arc_t','cl_arc_e') and abs(t[1])<.3 and (here or r.random()<.45): wins.append(dict(x=round(float(p[0])-.2,2),z=round(float(p[1])+1.75,2),n=3 if w>5 else 2,w=1.25,h=4.3))      # (the moon through the arches)
                    if here!='ossuary' and k[:6]=='cl_arc' and r.random()<.55: g=p-m*.34+t*(r.uniform(-.3,.3)*w); cluster(g[0],g[1],int(r.integers(4,7)),.34)
    # what is left over of the steps
    left=over&(deep>.20); D=np.where(left,deep,0); n=0
    while True:
        j,i=np.unravel_index(int(D.argmax()),D.shape); v=D[j,i]
        if v<.42: break
        gx,gz=X0+(i+.5)*q,Z0+(j+.5)*q; y,x_=np.ogrid[0:D.shape[0],0:D.shape[1]]; D[np.hypot(x_-i,(y-j)*1.25)*q<1.9]=0
        if wet(gx,gz) or any(x0-.4<gx<x1+.4 and z0-.2<gz<z1+.1 for x0,z0,x1,z1 in houses): continue
        k=('cl_heap','cl_heap_b','cl_heap','cl_heap_c','thorn_low')[int(r.integers(5))]; s=round(float(np.clip(v/.62,.62,1.15)),2); put(k,gx,gz,int(r.integers(-30,31))+180*int(r.integers(2)),s,round(s*r.uniform(.9,1.3),2),s); n+=1
    print(len(put_),'stretches to the north,',n,'heaps')
def standing(x0,z0,x1,z1,t,seed=0):      # a wall that stands free: (mesh, x, z, yaw, sx, sy, sz, height) ...
    L=np.hypot(x1-x0,z1-z0); a,b=A((x0,z0),float),A((x1,z1),float); d=(b-a)/L; r=RNG(int(abs(x0*7+z0*13+x1))+seed); out=[]; up=abs(d[0])<.53
    if d[0]<0 and not up: a,b,d=b,a,-d
    of=['cl_along','cl_along_b','cl_along_c'] if up else ['cl_low_c','cl_low'] if L<3.6 else ['cl_free_a','cl_free_b','cl_free_c','cl_free_d','cl_free_e','cl_free_f']; names,s=dealt(L,of,r,[]); u=0.
    for k in names:
        w=WIDE[k]*s; p=a+d*(u+w/2); u+=w
        if up: out.append((k,p[0],p[1],round(float(np.degrees(np.arctan2(d[0],d[1])))+180*int(r.integers(2)),1),round(min(1.4,t/.74),2),r.uniform(.85,1.1),round(s*1.02,3),0))
        else: n=A((-d[1],d[0])); n=n if n[1]>0 else -n; g=p+n*(t/2-.22); out.append((k,g[0],g[1],round(turned(d),1),round(s*1.01,3),r.uniform(.92,1.08),1,0))
    return out
if __name__=='__main__':
    import sys
    for n,b in MESHES.items():
        if len(sys.argv)<2 or any(a in n for a in sys.argv[1:]): x=b(); x.save(*(() if isinstance(x,Stretch) else (False,)))
    for n,b in THINGS.items():
        if len(sys.argv)<2 or any(a in n for a in sys.argv[1:]): m=Model(n); m.skinned=False; b(m); m.save(False)
    for n,b in STONE.items():
        if len(sys.argv)<2 or any(a in n for a in sys.argv[1:]): b(n).save()
