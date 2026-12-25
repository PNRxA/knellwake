"""Everything that stands in Saint Ebb's Cloister: wall modules (never turned, so hidden faces are cut away) and loose props (may be turned)."""
import numpy as np
from kit import *
from figures import weapon, hood
A=np.array; box_=box; box=cube; BAY=2.25
def pier(m,x,h,seed,w=.27,cap_=True):
    r=np.random.default_rng(seed); m.add(box((x,.10,0),(w*1.45,.10,w*1.45),bev=.12),'wall',bias=.9); m.add(box((x,.26,0),(w*1.2,.07,w*1.2),bev=.2),'wall',bias=.6)
    y=.33
    while y<h-.02:
        q=min(.34,h-y); m.add(box((x,y+q/2,0),(w*.72,q/2-.008,w*.72),bev=.12),'wall',bias=r.choice([-.2,.2,.5])); y+=q
    for a,c in ((1,1),(-1,1),(1,-1),(-1,-1),(0,1.25)): m.add(tube([(x+a*w*.72,.32,c*w*.72),(x+a*w*.72,h,c*w*.72)],[w*.30]*2,8),'wall',bias=1.0 if a<=0 else .3)
    if cap_: m.add(box((x,h+.05,0),(w*1.25,.06,w*1.25),bev=.2),'wall',bias=1.3); m.add(box((x,h-.06,0),(w*1.05,.05,w*1.05),bev=.3),'wall',bias=.4)
def arcpt(u,span,rise):     # pointed arch, u 0..1 from the left spring to the right one
    R_=(span*span/4+rise*rise)/span; s=1 if u<.5 else -1; q=u*2 if u<.5 else (1-u)*2; am=np.arcsin(min(1,rise/R_)); a=q*am; x=-span/2+R_-R_*np.cos(a); return A([x*s if s>0 else -x, R_*np.sin(a),0])
def arch(m,c,r,H_=1.28,ri=1.12,part=(0,1),ramp='wall',th=.27,lip=True):
    """one pointed arch with its spandrels, springing at H_"""
    sp=BAY-.62
    for k in range(14):
        u0,u1=k/14,(k+1)/14; um=(u0+u1)/2
        if not part[0]<=um<=part[1]: continue
        p,q=arcpt(u0,sp,ri),arcpt(u1,sp,ri); o=A([c,H_+.10,0]); t=q-p; ang=np.degrees(np.arctan2(t[1],t[0])); n=A([-t[1],t[0],0])/np.linalg.norm(t)
        m.add(box((p+q)/2+o+n*.13,(np.linalg.norm(t)/2+.012,.13,th),(0,0,ang),bev=.16),ramp,bias=r.choice([.6,1.0,1.3])); 
        if lip: m.add(tube([p+o+(0,0,th-.07),q+o+(0,0,th-.07)],[.055,.055],6),ramp,bias=1.6)
def spandrel(m,c,r,H_=1.28,ri=1.12,top=3.0,ramp='wall'):
    sp=BAY-.62
    for y0 in np.arange(H_+.12,top,.26):
        for s in (-1,1):
            e=[-p_[0] for p_ in [arcpt(u,sp,ri) for u in np.linspace(0,.5,30)] if p_[1]<=y0+.13-H_-.1]; inn=(min(e) if e else sp/2)+.26 if y0+.13<H_+ri+.1 else 0
            xa,xb=inn,BAY/2; q=xa
            while xb-xa>.05 and q<xb-.02: w=min(r.uniform(.3,.5),xb-q); m.add(box((c+s*(q+w/2),y0+.13,0),(w/2-.008,.122,.20),bev=.16),ramp,bias=r.choice([-.5,-.2,.1,.4])); q+=w
def stones(m,r,x,n,sx=.75,z=(-.2,.75),ramp='wall',big=.20):
    for _ in range(n): q=r.uniform(.07,big); px=x+r.normal(0,sx); m.add(box((px,q*.5+max(0,.30-abs(px-x)*.35)*r.random(),r.uniform(*z)),(q*1.25,q*.8,q),(r.uniform(-25,25),r.uniform(0,90),r.uniform(-25,25)),bev=.25),ramp,bias=r.uniform(.2,1.4))
# --- north side: tall. Every module spans x -1.125..1.125; its pier stands at the left end
def bay(m,seed=0):
    r=np.random.default_rng(50+seed); pier(m,-BAY/2,1.28,seed); arch(m,0,r); spandrel(m,0,r)
    m.add(box((0,3.02,.03),(BAY/2,.06,.30),bev=.2),'wall',bias=1.3)
    if seed==1:       # ivy hangs from the string course
        for k in range(9): x=r.uniform(-1,.2); y=2.95; P=[(x,y,.24)]; [P.append((x+r.normal(0,.05),y-.16*(i+1),.27+.01*i)) for i in range(r.integers(3,8))]; m.add(tube(P,[.05]*(len(P)-1)+[.01],5,flat=.5),'moss',bias=r.uniform(-1,.6))
def bay_half(m,side=1):     # an arch broken off near one of its springers
    r=np.random.default_rng(71+side); pier(m,-BAY/2,1.28 if side>0 else .95,4,cap_=side>0); arch(m,0,r,part=(0,.24) if side>0 else (.72,1)); stones(m,r,-BAY/2 if side<0 else .2,18)
    if side<0: m.add(tube([(-1.4,.20,.55),(-.55,.22,.9)],[.17,.16],9),'wall',bias=1.0)
def pier_end(m): pier(m,0,1.28,9); m.add(box((0,2.2,0),(.24,.9,.20),bev=.1),'wall',bias=.1); m.add(box((0,3.02,.03),(.32,.06,.30),bev=.2),'wall',bias=1.3)
def rear(m,v=0):        # wall behind the walk, dark
    r=np.random.default_rng(7+v); y=0;k=0
    while y<3.55:
        q=min(.27*r.uniform(.85,1.15),3.6-y); x=-BAY/2-(k%2)*r.uniform(.1,.25)
        while x<BAY/2-.02:
            w=r.uniform(.30,.55);a,c=max(x,-BAY/2),min(x+w,BAY/2)
            if c-a>.05: m.add(box(((a+c)/2,y+q/2,r.uniform(-.015,.02)),((c-a)/2-.010,q/2-.010,.15),bev=.18),'wall',bias=r.choice((-1.6,-1.6,-1.9,-1.2)))
            x+=w
        y+=q;k+=1
    P=[(-.28,.42),(.28,.42),(.28,1.02),(.17,1.34),(0,1.55),(-.17,1.34),(-.28,1.02)]
    if v==0: m.add(slab(P,.04,(0,0,.17)),'ink',bias=2,flat=True)
    if v==1:            # a niche with skulls
        m.add(slab(P,.04,(0,0,.17)),'ink',bias=1,flat=True); [m.add(ell((-.17+.17*(k%3),.52+.17*(k//3),.24),(.08,.085,.07)),'bone',bias=-1.4) for k in range(7)]
def glass(m,seed=0):
    """church wall with a great traceried window lit from inside"""
    r=np.random.default_rng(90+seed); k=0; y=0
    def inside(x,y): 
        if y<.95 or y>3.75: return False
        h=1.0 if y<2.35 else np.sqrt(max(0,1-((y-2.35)/1.4)**1.7)); return abs(x)<.82*h
    while y<4.3:
        q=.27; x=-BAY/2-(k%2)*.15
        while x<BAY/2-.02:
            w=r.uniform(.28,.46);a,c=max(x,-BAY/2),min(x+w,BAY/2); mid=(a+c)/2
            if c-a>.05 and not (inside(mid,y+.13) and inside(a+.05,y+.13) and inside(c-.05,y+.13)): m.add(box((mid,y+q/2,r.uniform(-.01,.015)),((c-a)/2-.008,q/2-.008,.17),bev=.18),'wall',bias=r.choice((-.5,-.2,.0,.3)))
            x+=w
        y+=q;k+=1
    E=[(-.82,.95),(-.82,2.35),(-.76,2.8),(-.58,3.25),(-.30,3.58),(0,3.75),(.30,3.58),(.58,3.25),(.76,2.8),(.82,2.35),(.82,.95)]
    m.add(tube([(x*1.02,y,.17) for x,y in E],[.075]*len(E),7),'wall',bias=1.7); m.add(box((0,.92,.2),(.98,.06,.16)),'wall',bias=1.8)
    # panes: small quarries of glass, each its own colour
    n=0
    for yy in np.arange(1.0,3.7,.17):
        for xx in np.arange(-.76,.77,.19):
            if not inside(xx,yy+.05): continue
            n+=1; mid_=abs(xx)<.27; ro=np.hypot(xx,yy-2.75)
            ramp='ember' if ro<.20 else ('soul' if .20<ro<.36 else ('fire' if mid_ and 1.2<yy<2.3 else ('gore' if (n*7)%5==0 else 'glassb')))
            m.add(slab([(xx-.085,yy-.075),(xx+.085,yy-.075),(xx+.085,yy+.075),(xx-.085,yy+.075)],.01,(0,0,.03)),ramp,bias=[-1.4,-.6,.2,-.9][(n*5+int(yy*9))%4]+(.6 if mid_ else 0),flat=True)
    for x in (-.275,.275): m.add(tube([(x,.95,.10),(x,2.45,.10),(0 if False else x*.55,2.9,.10)],[.034,.034,.026],5),'wall',bias=1.0)
    m.add(tube([(.36*np.sin(t),2.75+.36*np.cos(t),.10) for t in np.linspace(0,6.283,19)],[.034]*19,5),'wall',bias=1.0)
    for s in (1,-1): m.add(tube([(s*.82,2.35,.10),(s*.62,2.62,.10),(s*.36,2.75,.10)],[.03]*3,5),'wall',bias=.9)
    m.add(box((-BAY/2,1.2,.22),(.20,1.2,.24),bev=.12),'wall',bias=.6); m.add(box((-BAY/2,2.62,.16),(.17,.30,.20),(-18,0,0),bev=.12),'wall',bias=1.2); m.add(box((-BAY/2,3.4,.10),(.14,.75,.14),bev=.12),'wall',bias=.3)      # buttress
    for x in np.arange(-.98,1.1,.45): m.add(box((x,4.42,.02),(.15,.16,.18),bev=.15),'wall',bias=.8)
def ossuary(m,seed=0):
    """wall packed with skulls and long bones between stone ribs"""
    r=np.random.default_rng(120+seed); m.add(box((0,1.3,-.10),(BAY/2,1.3,.10),bev=.05),'ink',bias=2)
    m.add(box((-BAY/2,1.3,.05),(.15,1.3,.20),bev=.1),'wall',bias=.8); m.add(box((0,2.68,.05),(BAY/2,.09,.26),bev=.15),'wall',bias=1.5); m.add(box((0,.12,.06),(BAY/2,.12,.24),bev=.1),'wall',bias=.8)
    for j in range(9):
        y=.36+.262*j
        if j%3==2:
            for i in range(13): x=-.92+.160*i; m.add(tube([(x,y,-.02),(x,y,.12)],[.07,.062],7),'bone',bias=r.uniform(-1.9,-.6)); m.add(ell((x,y,.12),(.066,.066,.03)),'bone',bias=r.uniform(-1.2,-.2))
        else:
            for i in range(9):
                x=-.88+.232*i+(.1 if j%3 else 0)
                if x>1.05: continue
                p=A([x,y+r.normal(0,.01),.06]); b=r.uniform(-1.3,.0); m.add(ell(p,(.100,.112,.10),nu=12,nv=8),'bone',bias=b); [m.add(ell(p+(s_*.040,-.012,.088),(.030,.034,.026),nu=8,nv=6),'ink') for s_ in (1,-1)]; m.add(ell(p+(0,-.085,.035),(.055,.035,.055),nu=8,nv=6),'bone',bias=b-.4)
def ruin(m,seed=0):
    """a wall worn down to a ragged edge, moss on the crown; low enough to look over in places"""
    r=np.random.default_rng(140+seed); hs=[1.3+.5*np.sin(k*1.1+seed*2.4)+r.uniform(-.2,.2) for k in range(6)]
    for k in range(6):
        y=0
        while y<hs[k]:
            q=.25; o=(int(y/.25)%2)*.12; m.add(box((-BAY/2+.1875+.375*k+o-.06,y+q/2,r.uniform(-.02,.02)),(.18,q/2-.008,.19),bev=.18),'wall',bias=r.choice((-.5,-.2,.1,.4))); y+=q
        m.add(ell((-BAY/2+.1875+.375*k,y+.0,0),(.17,.055,.17),nu=9,nv=6),'moss',bias=.1)
    stones(m,r,0,7,.6,(.25,.6),big=.13)
# --- south side: low, so that it hides nobody
def parapet(m,seed=0,broken=False):
    r=np.random.default_rng(160+seed); n=6
    for k in range(n):
        x=-BAY/2+BAY/n*(k+.5); hh=2 if not broken else [2,2,1,0,1,2][k]
        for j in range(hh): m.add(box((x+(j%2)*.10-.05,.17+.27*j,0),(BAY/n/2-.006,.127,.17),bev=.16),'wall',bias=r.choice((-.4,0,.3)))
        if hh==2: m.add(box((x,.60,0),(BAY/n/2-.004,.055,.23),bev=.2),'wall',bias=r.choice((1.0,1.3,1.5)))
    m.add(box((-BAY/2,.38,0),(.17,.38,.21),bev=.12),'wall',bias=.6); m.add(box((-BAY/2,.80,0),(.23,.06,.27),bev=.2),'wall',bias=1.6)
    if broken: stones(m,r,.1,9,.35,(-.35,.45),big=.14)
def railing(m,n=12,sp=BAY/12):
    r=np.random.default_rng(4)
    for y in (.22,1.02): m.add(tube([(-BAY/2,y,0),(BAY/2,y,0)],[.026]*2,5),'iron',bias=1.0)
    for i in range(n):
        x=-BAY/2+i*sp; b=r.normal(0,.02); h=1.30+.16*(i%4==0); m.add(tube([(x,0,0),(x+b,h,0)],[.022]*2,5),'iron',bias=1.4); m.add(slab([(-.045,0),(0,-.05),(.045,0),(0,.17)],.015,(x+b,h,0)),'iron',bias=2.2,flat=True)
        if i==0: m.add(box((x,.7,0),(.06,.75,.06),bev=.2),'iron',bias=1.2); m.add(ell((x,1.56,0),(.075,.08,.075)),'iron',bias=2)
# --- sides: seen from above and from their south end. Length along z
def sidewall(m,seed=0,hgt=1.05):
    r=np.random.default_rng(180+seed); n=5
    for k in range(n):
        z=-BAY/2+BAY/n*(k+.5); h=hgt-(.27 if r.random()<.18 else 0)
        for j in range(int(h/.26)): m.add(box((0,.13+.26*j,z+(j%2)*.08-.04),(.19,.122,BAY/n/2-.006),bev=.16),'wall',bias=r.choice((-.5,-.1,.2)))
        m.add(box((r.uniform(-.015,.015),int(h/.26)*.26+.05,z),(.25,.06,BAY/n/2-.008),bev=.2),'wall',bias=r.choice((.7,1.0,1.3)))
    m.add(box((0,.62,-BAY/2),(.24,.62,.24),bev=.12),'wall',bias=.5); m.add(box((0,1.29,-BAY/2),(.32,.07,.32),bev=.2),'wall',bias=1.5); m.add(box((0,1.42,-BAY/2),(.20,.08,.20),bev=.3),'wall',bias=1.1)
def post(m): 
    m.add(box((0,.62,0),(.24,.62,.24),bev=.12),'wall',bias=.5); m.add(box((0,1.29,0),(.32,.07,.32),bev=.2),'wall',bias=1.5); m.add(box((0,1.42,0),(.20,.08,.20),bev=.3),'wall',bias=1.1)
def pylon(m):          # gate pier with a hooded niche and a finial: marks a way through
    m.add(box((0,.12,0),(.52,.12,.46),bev=.12),'wall',bias=.6); r=np.random.default_rng(3)
    for j in range(8): m.add(box((0,.37+.27*j,0),(.36,.128,.32),bev=.12),'wall',bias=r.choice((-.3,0,.3)))
    for q in (1,-1): m.add(tube([(q*.36,.24,.32),(q*.36,2.36,.32)],[.07]*2,7),'wall',bias=.9)
    m.add(slab([(-.17,.85),(.17,.85),(.17,1.45),(.10,1.68),(0,1.82),(-.10,1.68),(-.17,1.45)],.02,(0,0,.33)),'ink',bias=1,flat=True); m.add(box((0,2.44,0),(.50,.08,.44),bev=.2),'wall',bias=1.5)
    for k in range(4): m.add(box((0,2.58+.17*k,0),(.36-.085*k,.09,.32-.075*k),bev=.2),'wall',bias=.8)
    m.add(ell((0,3.30,0),(.09,.12,.09)),'wall',bias=1.6); m.add(tube([(0,3.38,0),(0,3.72,0)],[.03,.01],5),'iron',bias=2); m.add(tube([(-.10,3.58,0),(.10,3.58,0)],[.02,.02],5),'iron',bias=2)
def statue(m,kind):
    m.add(box((0,.18,0),(.62,.18,.52),bev=.12),'statue',bias=-.7); m.add(box((0,.62,0),(.46,.30,.38),bev=.10),'statue',bias=-1.); m.add(box((0,.96,0),(.56,.07,.46),bev=.2),'statue',bias=-.2)
    B=1.03; V,F=skirt([(1.62,.16,.13,0),(1.45,.30,.20,0),(1.1,.26,.21,.02),(.6,.30,.25,.02),(0,.40,.33,0)],20); m.add((V+(0,B,0),F),'statue',bias=-.4)
    for k in range(7): a=-1.2+.4*k; m.add(tube([(np.sin(a)*.24,B+1.0,np.cos(a)*.20),(np.sin(a)*.29,B+.55,np.cos(a)*.26),(np.sin(a)*.38,B+.04,np.cos(a)*.33)],[.02,.034,.02],5),'statue',bias=.5)
    h=A([0,B+1.80,.06]); m.add(ell(h+(0,-.01,.03),(.10,.13,.10)),'statue',bias=.1); m.add(ell(h+(0,-.02,.10),(.06,.09,.05)),'ink'); hood(m,h,(.17,.20,.19),'statue','pelvis',bias=.2,peak=.03)
    if kind=='sword':
        for q in (1,-1): m.add(tube([(q*.26,B+1.42,.0),(q*.32,B+1.12,.16),(q*.05,B+1.05,.33)],[.095,.085,.07],8),'statue',bias=.1)
        m.add(slab([(-.05,B+.95),(.05,B+.95),(.045,B+.12),(0,B+.0),(-.045,B+.12)],.03,(0,0,.38),bevel=.4),'statue',bias=.9,flat=True); m.add(box((0,B+1.0,.38),(.20,.035,.04)),'statue',bias=.9); m.add(cap((0,B+1.0,.38),(0,B+1.22,.38),.03,.03),'statue',bias=.6)
    else:
        for q in (1,-1): m.add(tube([(q*.26,B+1.42,.0),(q*.34,B+1.10,.14),(q*.04,B+1.30,.30)],[.095,.085,.06],8),'statue',bias=.1)
    for q in (1,-1):        # folded wings
        r0=A([q*.12,B+1.40,-.16]); 
        for k in range(7):
            u=k/6; b=r0+(q*(.10+.34*u),.42-.25*(u-.45)**2*4,-.04-.02*k); L=1.35-.55*u; d=A([q*(.05+.16*u),-1,0]); d/=np.linalg.norm(d); n=A([d[1],-d[0],0])*.062
            m.add((A([b+n*.7,b+d*L*.6+n,b+d*L,b+d*L*.65-n,b-n*.7]),A([[0,1,4],[1,3,4],[1,2,3]])),'statue',bias=[-.6,.4][k%2],flat=True)
        m.add(tube([r0,r0+(q*.16,.42,-.05),r0+(q*.40,.22,-.10)],[.06,.07,.03],7),'statue',bias=.6)
def tomb(m):
    """table tomb with a lying knight"""
    m.add(box((0,.10,0),(1.02,.10,.62),bev=.08),'wall',bias=.6); m.add(box((0,.48,0),(.88,.30,.48),bev=.06),'wall',bias=-.2)
    for k in range(4): x=-.62+.415*k; m.add(slab([(x-.14,.24),(x+.14,.24),(x+.14,.52),(x+.08,.66),(x,.73),(x-.08,.66),(x-.14,.52)],.02,(0,0,.485)),'ink',bias=1,flat=True); m.add(tube([(x-.15,.24,.50),(x-.15,.53,.50),(x-.08,.67,.50),(x,.75,.50),(x+.08,.67,.50),(x+.15,.53,.50),(x+.15,.24,.50)],[.02]*7,5),'wall',bias=1.5)
    m.add(box((0,.84,0),(1.0,.075,.58),bev=.12),'wall',bias=1.0)
    m.add(ell((.05,.98,0),(.50,.12,.20),pw=2.4),'statue',bias=.2); m.add(ell((-.58,1.0,0),(.13,.12,.12)),'statue',bias=.6); m.add(box((-.62,.94,0),(.17,.04,.22),bev=.3),'statue',bias=0); m.add(slab([(-.35,-.03),(.55,-.03),(.62,0),(.55,.03),(-.35,.03)],.02,(0,1.11,.0),(90,0,0)),'statue',bias=1.4,flat=True)
def grave(m,v):
    if v==0: m.add(slab([(-.34,0),(.34,0),(.34,.80),(.22,1.02),(0,1.15),(-.22,1.02),(-.34,.80)],.09,e=(-4,0,3),bevel=.10),'wall',bias=.6,flat=True); m.add(box((0,.72,.11),(.035,.22,.02)),'ink',bias=1); m.add(box((0,.78,.11),(.13,.035,.02)),'ink',bias=1)
    if v==1:
        m.add(box((0,.12,0),(.30,.12,.20),bev=.15),'wall',bias=.3); m.add(box((0,.85,0),(.085,.72,.07),bev=.12),'wall',bias=.7); m.add(box((0,1.15,0),(.34,.085,.07),bev=.12),'wall',bias=1.0); m.add(tube([(.21*np.cos(t),1.15+.21*np.sin(t),0) for t in np.linspace(0,6.283,17)],[.05]*17,6),'wall',bias=.6)
    if v==2: m.add(slab([(-.38,0),(.36,0),(.36,.62),(.05,.70),(-.10,.52),(-.38,.60)],.10,e=(-10,0,-6),bevel=.1),'wall',bias=.4,flat=True)
    m.add(ell((0,.02,.10),(.50,.10,.28)),'moss',bias=-.4)
def lantern(m):
    m.add(ell((0,.05,0),(.20,.07,.18),pw=3),'iron',bias=1.6); m.add(tube([(0,0,0),(0,1.9,0),(.10,2.10,0),(.32,2.12,0),(.40,2.0,0)],[.042,.036,.034,.03,.02],7),'iron',bias=1.8)
    for y in (.6,1.3): m.add(ell((0,y,0),(.07,.05,.07)),'iron',bias=2.6)
    c=A([.40,1.70,0]); m.add(tube([c+(0,.30,0),c+(0,.22,0)],[.015]*2,4),'iron',bias=2); m.add(ell(c+(0,.17,0),(.15,.07,.15),pw=1.6),'iron',bias=2.4); m.add(box(c+(0,-.17,0),(.125,.025,.125),bev=.3),'iron',bias=2.4); m.add(box(c+(0,.0,0),(.075,.135,.075),bev=.4),'fire',bias=2.2)
    for a in (1,-1):
        for b in (1,-1): m.add(tube([c+(a*.11,.14,b*.11),c+(a*.11,-.16,b*.11)],[.018]*2,4),'iron',bias=2)
def column(m):
    pier(m,0,1.5,3,cap_=False); m.add(box((.08,1.55,0),(.17,.07,.16),(8,20,12),bev=.3),'wall',bias=.8)
    r=np.random.default_rng(2)
    for _ in range(9): q=r.uniform(.07,.16); m.add(box((r.uniform(-.7,.7),q*.6,r.uniform(.25,.65)),(q*1.2,q*.8,q),(r.uniform(-25,25),r.uniform(0,90),0),bev=.25),'wall',bias=r.uniform(.2,1.2))
def drum(m): m.add(tube([(-.5,.24,0),(.5,.24,0)],[.24,.24],12),'wall',bias=.8); m.add(tube([(-.5,.24,.0),(-.52,.24,.0)],[.24,.24],12),'wall',bias=1.6)
def candle(m,h): m.add(tube([(0,0,0),(0,h*.5,0),(0,h,0)],[.062,.050,.050],7),'wax',bias=-.4); m.add(ell((0,.012,.0),(.09,.02,.09)),'wax',bias=-.6)
def well(m):
    r=np.random.default_rng(11)
    for j in range(3):
        for k in range(12): a=(k+.5*(j%2))*np.pi/6; m.add(box((.78*np.sin(a),.13+.24*j,.78*np.cos(a)),(.195,.115,.13),(0,np.degrees(a),0),bev=.18),'wall',bias=r.choice((0,.3,.6)))
    for k in range(12): a=k*np.pi/6; m.add(box((.78*np.sin(a),.78,.78*np.cos(a)),(.21,.05,.18),(0,np.degrees(a),0),bev=.2),'wall',bias=r.choice((1.1,1.5)))
    m.add(ell((0,.62,0),(.68,.02,.68)),'ink',bias=1)
    for q in (1,-1): m.add(tube([(q*.86,.0,0),(q*.86,2.05,0)],[.07,.06],7),'wood',bias=1.2)
    m.add(tube([(-1.0,2.02,0),(1.0,2.02,0)],[.075]*2,7),'wood',bias=1.6); m.add(tube([(-.3,1.92,0),(.3,1.92,0)],[.12]*2,9),'wood',bias=.6); m.add(tube([(.1,1.9,.1),(.1,1.2,.1)],[.016]*2,4),'leather',bias=2); m.add(tube([(.1,1.2,.1),(.1,.95,.1)],[.13,.10],9),'iron',bias=2)
def tree(m,seed=0):
    """dead yew: a twisted trunk and bare, reaching branches"""
    r=np.random.default_rng(30+seed)
    def grow(p,d,L,w,lv):
        P=[p];q=p.copy(); 
        for k in range(4): d=d+r.normal(0,.20,3)+A([0,.06,0]); d/=np.linalg.norm(d); q=q+d*L/4; P.append(q.copy())
        m.add(tube(P,np.linspace(w,w*.62 if lv<3 else .006,5),8 if lv<2 else 5),'bark',bias=[.6,.4,.2,.0][min(lv,3)])
        if lv<3:
            for k in range([3,3,2][lv]): e=d+r.normal(0,.75,3); e[1]=abs(e[1])*.6+.15; e/=np.linalg.norm(e); grow(P[r.integers(2,5)],e,L*r.uniform(.55,.8),w*.55,lv+1)
    grow(A([0.,0,0]),A([.12,1,.05]),1.7,.24,0)
    for k in range(6): a=k*1.05+.3; m.add(tube([(0,.28,0),(.28*np.sin(a),.10,.28*np.cos(a)),(.62*np.sin(a),.0,.62*np.cos(a))],[.15,.09,.01],6),'bark',bias=.6)
def brazier(m):
    for k in range(3): a=k*2.094; m.add(tube([(.30*np.sin(a),0,.30*np.cos(a)),(.10*np.sin(a),.45,.10*np.cos(a)),(.27*np.sin(a),.80,.27*np.cos(a))],[.03]*3,5),'iron',bias=1.8)
    m.add(tube([(0,.66,0),(0,.74,0),(0,.90,0)],[.16,.27,.34],12),'iron',bias=1.4); m.add(tube([(.34*np.sin(t),.90,.34*np.cos(t)) for t in np.linspace(0,6.28,17)],[.028]*17,5),'iron',bias=2.4); m.add(ell((0,.86,0),(.30,.05,.30)),'ink',bias=1); r=np.random.default_rng(5)
    for k in range(26): a=r.uniform(0,6.28); q=.27*np.sqrt(r.random()); m.add(box((q*np.cos(a),.91+.03*r.random(),q*np.sin(a)),(.05,.035,.045),(r.uniform(-30,30),r.uniform(0,90),0)),'ember' if k%5<3 else 'ink',bias=r.uniform(-4.4,-1.6) if k%5<3 else 1)
def coffin(m,open_=False):
    P=[(-.26,-.95),(.26,-.95),(.40,.42),(.22,.95),(-.22,.95),(-.40,.42)]; m.add(slab(P,.20,(0,.22,0),(90,0,0)),'wood',bias=.6,flat=True); m.add(slab([(x*.8,y*.9) for x,y in P],.012,(0,.425,0),(90,0,0)),'ink' if open_ else 'wood',bias=1.4,flat=True)
    if not open_: m.add(box((0,.45,0),(.045,.018,.62)),'bronze',bias=1); m.add(box((0,.45,-.25),(.20,.018,.045)),'bronze',bias=1)
    else: m.add(ell((0,.46,-.62),(.12,.09,.12)),'bone',bias=0); [m.add(tube([(s*.16,.46,-.3+.13*k),(0,.49,-.32+.13*k)],[.02,.02],5),'bone',bias=0) for k in range(4) for s in (1,-1)]
def greatbell(m):
    """one of the seven: fallen, cracked, half sunk in the floor"""
    T=dict(M=(rot((0,20,64)),A([0,.62,0]))); a=lambda s,*q,**k:m.add(s,*q,**{**k,**T})
    P=[(0,1.55,0),(0,1.50,0),(0,1.35,0),(0,1.0,0),(0,.55,0),(0,.18,0),(0,.0,0)]; a(tube(P,[.05,.42,.60,.70,.78,.98,1.12],26),'bronze',bias=.9)
    for y,r_,w in ((.02,1.12,.055),(.22,.965,.03),(.30,.93,.03),(1.02,.70,.03),(1.10,.685,.03)): a(tube([(r_*np.sin(t),y,r_*np.cos(t)) for t in np.linspace(0,6.283,33)],[w]*33,6),'bronze',bias=1.9)
    for k in range(18): t=k*np.pi/9; a(box((.76*np.sin(t),.62,.76*np.cos(t)),(.045,.10,.03),(0,np.degrees(t),0)),'bronze',bias=1.8)
    a(ell((0,.03,0),(1.03,.10,1.03)),'ink',bias=1); a(tube([(.95*np.sin(2.6),.0,.95*np.cos(2.6)),(.84*np.sin(2.5),.35,.84*np.cos(2.5)),(.80*np.sin(2.7),.7,.80*np.cos(2.7)),(.74*np.sin(2.6),1.0,.74*np.cos(2.6))],[.07,.05,.045,.01],5),'ink',bias=0)
    a(tube([(-.2,1.5,0),(-.2,1.8,0),(.2,1.8,0),(.2,1.5,0)],[.07]*4,7),'bronze',bias=1.2)
    r=np.random.default_rng(8); stones(m,r,.2,16,.9,(.4,1.1),big=.16); stones(m,r,-.6,10,.5,(-.9,-.4),big=.16)
def cart(m):
    m.add(box((0,.52,0),(.95,.05,.50),(0,0,-9),bev=.1),'wood',bias=.8)
    for z in (.48,-.48): [m.add(box((-.8+.32*k,.72-.05*k,z),(.035,.22,.03),(0,0,-9)),'wood',bias=1.0) for k in range(6)]; m.add(box((0,.86,z),(.95,.035,.035),(0,0,-9)),'wood',bias=1.4)
    for z in (.62,-.62): m.add(tube([(-.35+.42*np.sin(t),.42+.42*np.cos(t),z) for t in np.linspace(0,6.28,19)],[.045]*19,6),'wood',bias=1.4); [m.add(tube([(-.35,.42,z),(-.35+.42*np.sin(t),.42+.42*np.cos(t),z)],[.026]*2,5),'wood',bias=1) for t in np.arange(0,6.2,1.047)]
    m.add(tube([(.8,.40,.25),(1.75,.10,.25)],[.045,.035],6),'wood',bias=1.2); m.add(tube([(.8,.40,-.25),(1.75,.10,-.25)],[.045,.035],6),'wood',bias=1.2)
    r=np.random.default_rng(4); [m.add(cap((r.uniform(-.7,.5),.70+.06*r.random(),r.uniform(-.35,.35)),(r.uniform(-.7,.5),.74,r.uniform(-.35,.35)),.09,.07),'shroud',bias=r.uniform(-.5,.8)) for k in range(7)]
def bones(m):
    r=np.random.default_rng(6)
    for k in range(26): x,z=r.normal(0,.42),r.normal(0,.26); y=max(0,.34-np.hypot(x,z*1.4)*.5)*r.random()+.05; t=r.uniform(0,3.14); m.add(tube([(x-.16*np.cos(t),y,z-.16*np.sin(t)),(x+.16*np.cos(t),y+r.uniform(-.03,.05),z+.16*np.sin(t))],[.032,.026],6),'bone',bias=r.uniform(-1.1,.2))
    for k in range(9): x,z=r.normal(0,.36),r.normal(.05,.20); p=A([x,max(.09,.40-np.hypot(x,z*1.4)*.6),z]); m.add(ell(p,(.10,.112,.115)),'bone',bias=r.uniform(-.6,.4)); [m.add(ell(p+(s_*.042,-.005,.092),(.030,.034,.028)),'ink') for s_ in (1,-1)]
def tuft(m,seed=0):
    r=np.random.default_rng(seed)
    for k in range(16): a=r.uniform(0,6.28); q=r.uniform(0,.22); l=r.uniform(.14,.34); m.add(tube([(q*np.cos(a),0,q*np.sin(a)*.7),(q*np.cos(a)*1.3,l*.6,q*np.sin(a)*.8),(q*np.cos(a)*1.9,l,q*np.sin(a)*1.1)],[.018,.014,.003],4),'moss',bias=r.uniform(-.4,1.6))
if __name__=='__main__':
    M=dict(bay=lambda m:bay(m,0),bay_ivy=lambda m:bay(m,1),bay_l=lambda m:bay_half(m,1),bay_r=lambda m:bay_half(m,-1),pier_end=pier_end,rear=rear,rear_skulls=lambda m:rear(m,1),glass=glass,ossuary=ossuary,ossuary_b=lambda m:ossuary(m,1),
     ruin=ruin,ruin_b=lambda m:ruin(m,1),parapet=parapet,parapet_b=lambda m:parapet(m,1,True),railing=railing,sidewall=sidewall,sidewall_b=lambda m:sidewall(m,2),post=post,pylon=pylon)
    P=dict(statue_a=lambda m:statue(m,'sword'),statue_b=lambda m:statue(m,'pray'),tomb=tomb,grave0=lambda m:grave(m,0),grave1=lambda m:grave(m,1),grave2=lambda m:grave(m,2),lantern=lantern,column=column,drum=drum,candle0=lambda m:candle(m,.16),candle1=lambda m:candle(m,.27),candle2=lambda m:candle(m,.40),
     well=well,tree=tree,tree_b=lambda m:tree(m,4),brazier=brazier,coffin=coffin,coffin_open=lambda m:coffin(m,True),greatbell=greatbell,cart=cart,bones=bones,tuft=tuft)
    for n,b in M.items(): weapon(n,b,True)
    for n,b in P.items(): weapon(n,b)
