"""What stands in open country: dry-stone walls, orchard trees (trunks only, the crowns are drawn cards), farm things."""
import numpy as np
from kit import *
from figures import weapon
A=np.array; box_=box; box=cube; BAY=2.25
def drystone(m,x0,x1,h,seed,th=.24,gap=None,ax=0):
    """rounded stones over a dark core, a coping of stones on edge; ax 1 = runs along z"""
    r=np.random.default_rng(seed); P=(lambda x,y,z:(x,y,z)) if ax==0 else (lambda x,y,z:(z,y,x)); Q=lambda a:a if ax==0 else a[::-1]
    top=lambda x:h if gap is None else h*np.clip(abs(x-gap)/.75,.25,1)
    for a in np.arange(x0,x1-.01,.45): q=min(a+.45,x1); hh=min(top(a),top(q)); m.add(box(P((a+q)/2,hh*.45,0),Q(((q-a)/2,hh*.45,th*.70)),bev=.05),'ink',bias=2.0)
    y=0
    while y<h-.05:
        q=min(r.uniform(.17,.25),h-y); x=x0-r.uniform(0,.2)
        while x<x1:
            w=r.uniform(.24,.52); a,b=max(x,x0),min(x+w,x1)
            if b-a>.09 and y+q*.6<top((a+b)/2): m.add(ell(P((a+b)/2,y+q/2,r.uniform(-.02,.02)),Q(((b-a)/2-.010,q/2-.008,th)),(0,0,r.uniform(-3,3)),pw=5,nu=12,nv=7),'stone',bias=r.choice([-1.5,-.9,-.5,-.5,.0]))
            x+=w
        y+=q
    x=x0
    while x<x1-.03:
        w=min(r.uniform(.12,.22),x1-x); t=top(x+w/2)
        if t>h*.7: m.add(ell(P(x+w/2,t+.07,0),Q((w/2-.006,r.uniform(.09,.13),th*1.05)),(0,0,r.uniform(-12,12)) if ax==0 else (r.uniform(-12,12),0,0),pw=4,nu=10,nv=7),'stone' if r.random()<.75 else 'moss',bias=r.uniform(-.6,.7))
        x+=w
    if gap is not None:
        for _ in range(9): q=r.uniform(.07,.15); p=P(gap+r.normal(0,.5),q*.6,r.uniform(.2,.65)); m.add(ell(p,(q*1.2,q*.8,q),(r.uniform(-20,20),r.uniform(0,90),0),pw=4,nu=10,nv=7),'stone',bias=r.uniform(-.4,.8))
def post(m,h=1.25,w=.24): m.add(ell((0,h/2,0),(w,h/2,w*.9),(0,0,2),pw=7,nu=14,nv=9),'stone',bias=.2); m.add(ell((0,h+.03,0),(w*1.2,.09,w*1.1),pw=4),'stone',bias=.9); m.add(ell((-.05,h+.10,.03),(w*.8,.05,w*.6)),'moss',bias=.4)
def gatepost(m): post(m,1.75,.27); m.add(ell((0,2.0,0),(.17,.19,.17)),'stone',bias=.8); [m.add(tube([(.24,y,.12),(.36,y,.12)],[.03,.03],5),'iron',bias=1.5) for y in (.5,1.2)]
def weave(m,x0,x1,y0,y1,z=0,ramp='wicker',step=.085,stake=.28,r_=.022,seed=0,bow=0.):
    """a woven panel in the xy plane: withies run in and out between upright stakes"""
    g=np.random.default_rng(seed); n=max(2,int(round((x1-x0)/stake))); xs=np.linspace(x0,x1,n+1)
    Z=lambda x:z+bow*(1-((x-(x0+x1)/2)/((x1-x0)/2))**2)
    for x in xs: m.add(tube([(x,y0-.04,Z(x)),(x+g.normal(0,.01),y1+.10,Z(x))],[.024,.020],5),ramp,bias=.2)
    for j,y in enumerate(np.arange(y0+step/2,y1,step)):
        P=[(x,y+g.normal(0,.008),Z(x)+(.032 if (i+j)%2 else -.032)) for i,x in enumerate(xs)]; m.add(tube(P,[r_]*len(P),4),ramp,bias=[-.5,.3,.9][(j*7)%3])
def hurdle(m): weave(m,-BAY/2+.05,BAY/2-.05,.10,.78,seed=2)
def trunk(m,seed,dead=False,gold=False):
    g=np.random.default_rng(seed); H=2.0 if not dead else 1.7; w=.20 if not dead else .23; k=g.uniform(-.2,.2,6)
    m.add(tube([(0,0,0),(k[0]*.6,H*.35,k[1]*.4),(k[2],H*.7,k[3]*.5),(k[4]*.8,H*1.12,0)],[w*1.35,w,w*.86,w*.5],9),'bark',bias=.6)
    for a in range(5): t=a*1.256+.3; m.add(tube([(0,.24,0),(np.cos(t)*w*1.5,.08,np.sin(t)*w*1.4),(np.cos(t)*w*2.8,-.03,np.sin(t)*w*2.4)],[w*.62,w*.45,.02],6),'bark',bias=.3)
    def limb(p,t,L,r,lv):
        d=A([np.cos(t),.55 if not dead else .35,np.sin(t)*.85]); q=A(p)+d*L*.5+A([0,.08,0]); e=A(p)+d*L+A([0,L*(.25 if not dead else .1),0]); m.add(tube([p,q,e],[r,r*.72,r*.3],6),'bark',bias=.3)
        if lv: 
            for s in (-.7,.6): limb(tuple((q+e)/2),t+s+g.uniform(-.2,.2),L*.55,r*.5,lv-1)
    for a in range(5 if not dead else 6): limb((k[2]*.8,H*g.uniform(.62,1.02),0),a*1.2+g.uniform(-.3,.3),g.uniform(.8,1.15)*(1 if not dead else 1.05),w*.5,2 if dead else 1)
    if dead: m.add(ell((.10,.85,.17),(.075,.11,.05)),'ink',bias=1); [m.add(ell((-.12+.05*k_,.35+.12*k_,.19),(.09,.035,.08)),'sack',bias=.8) for k_ in range(3)]
def stump(m): m.add(tube([(0,0,0),(0,.18,0),(.02,.46,0)],[.40,.30,.29],12),'bark',bias=.6); m.add(tube([(.02,.46,0),(.02,.475,0)],[.28,.27],14),'wood',bias=2.0); [m.add(tube([(.02+q*np.cos(t),.482,q*np.sin(t)) for t in np.linspace(0,6.28,13)],[.008]*13,4),'wood',bias=.2) for q in (.09,.18)]; [m.add(tube([(0,.14,0),(np.cos(t)*.34,.06,np.sin(t)*.32),(np.cos(t)*.62,-.02,np.sin(t)*.56)],[.14,.10,.02],6),'bark',bias=.4) for t in (.4,1.7,2.9,4.1,5.4)]; m.add(tube([(.12,.44,.05),(.42,1.0,-.10)],[.022,.024],6),'wood',bias=1.6); m.add(slab([(-.02,-.10),(.17,-.13),(.17,.13),(-.02,.08)],.02,(.10,.47,.05),(0,0,-28)),'steel',bias=.2,flat=True)
def sheaf_rows(m,c,h,r0,r1,n,ramp='straw',seed=0,bias=0.):
    g=np.random.default_rng(seed)
    for k in range(n): a=2*np.pi*k/n+g.normal(0,.05); m.add(tube([A(c)+(r0*np.cos(a),0,r0*np.sin(a)),A(c)+(r0*.82*np.cos(a),h*.5,r0*.82*np.sin(a)),A(c)+(r1*np.cos(a),h,r1*np.sin(a))],[.05,.045,.02],4),ramp,bias=bias+g.choice([-1.1,-.3,.4,.9]))
def haycock(m):
    m.add(ell((0,.52,0),(.98,.84,.92),pw=2.2,nu=20,nv=12,cut=(-.55,1)),'straw',bias=-.5); g=np.random.default_rng(3)
    for k in range(70):
        a=g.uniform(0,6.28); u=g.uniform(.05,1.25); f=lambda u:A([.99*np.cos(a)*np.cos(u-.25),max(.02,.52+.85*np.sin(u-.25)),.93*np.sin(a)*np.cos(u-.25)]); p,q=f(u),f(max(u-.42,-.3)); m.add(tube([p,(p+q)/2*1.03,q*1.03],[.012,.034,.010],4),'straw',bias=g.choice([-1.4,-.6,.5,1.0]))
    m.add(tube([(0,1.2,0),(.03,1.62,0)],[.03,.022],5),'wood',bias=1); 
    for s in (0,1.57): m.add(tube([(1.0*np.cos(s)*np.cos(t),.52+.88*np.sin(t),.95*np.sin(s)*np.cos(t)) for t in np.linspace(-.45,3.6,15)],[.016]*15,4),'leather',bias=1.5)
def cask(m,c,r=.30,L=.42,ax='z',b=0.):
    T=dict(z=(90,0,0),x=(0,0,90),y=(0,0,0))[ax]; M=(rot(T),A(c)); m.add(tube([(0,-L,0),(0,-L*.5,0),(0,0,0),(0,L*.5,0),(0,L,0)],[r*.80,r*.96,r,r*.96,r*.80],14),'wood',bias=b,M=M)
    for y in (-.86,-.42,.42,.86): m.add(tube([(r*(1.0-.17*y*y)*np.cos(t),L*y,r*(1.0-.17*y*y)*np.sin(t)) for t in np.linspace(0,6.283,15)],[.018]*15,4),'iron',bias=1.6,M=M)
    m.add(tube([(0,L*.97,0),(0,L*.985,0)],[r*.72,r*.70],14),'wood',bias=b+1.0,M=M); m.add(tube([(0,-L*.97,0),(0,-L*.985,0)],[r*.72,r*.70],14),'wood',bias=b+1.0,M=M); m.add(ell((r*.98,0,0),(.03,.05,.05)),'sack',bias=.5,M=M)
def cask_stack(m):
    for x in (-.64,0,.64): cask(m,(x,.31,0),b=[.2,-.2,.4][int(x>0)+int(x>=0)])
    for x in (-.32,.32): cask(m,(x,.86,-.02),b=.3)
    cask(m,(.0,1.40,-.03),b=.6); m.add(box((0,.05,.40),(1.05,.05,.05)),'wood',bias=.6); m.add(box((0,.05,-.40),(1.05,.05,.05)),'wood',bias=.6)
def trough(m):
    m.add(box((0,.30,0),(1.15,.22,.34),bev=.2),'stone',bias=.1); m.add(box((0,.505,0),(1.02,.02,.23),bev=.05),'water',bias=1.2); [m.add(box((x,.10,0),(.14,.12,.30),bev=.15),'stone',bias=-.6) for x in (-.8,.8)]; [m.add(ell((x,.53,z),(.055,.05,.055)),'apple',bias=.6) for x,z in ((-.5,.05),(-.36,-.08),(.2,.06),(.55,-.05),(.62,.09))]; m.add(ell((-.9,.50,.22),(.24,.04,.10)),'moss',bias=.3)
def cider_press(m):
    """a great screw press over its stone bed: beam, screw, stack of cloths, juice"""
    m.add(tube([(0,0,0),(0,.30,0)],[1.45,1.42],22),'stone',bias=.1); m.add(tube([(1.30*np.cos(t),.36,1.30*np.sin(t)) for t in np.linspace(0,6.283,25)],[.11]*25,7),'stone',bias=.9); m.add(tube([(0,.31,0),(0,.325,0)],[1.2,1.2],22),'must',bias=1.0)
    for k in range(5): m.add(box((0,.42+.13*k,0),(.62-.02*k,.055,.52-.02*k),(0,3*(-1)**k,0),bev=.4),'sack' if k%2 else 'must',bias=.2)
    m.add(box((0,1.12,0),(.70,.06,.58),bev=.1),'wood',bias=1.2)
    for q in (1,-1): m.add(box((q*1.02,1.25,0),(.13,1.25,.15),bev=.08),'wood',bias=.6); m.add(box((q*1.02,.14,0),(.24,.14,.40),bev=.1),'wood',bias=.2); m.add(tube([(q*1.02,1.7,.02),(q*.62,2.18,.02)],[.07,.07],6),'wood',bias=.4)
    m.add(box((0,2.32,0),(1.38,.17,.20),bev=.08),'wood',bias=1.1); m.add(box((0,2.54,0),(1.0,.06,.16),bev=.1),'wood',bias=1.7)
    m.add(tube([(0,1.12,0),(0,2.95,0)],[.095,.095],9),'wood',bias=1.6); [m.add(tube([(.115*np.cos(t),1.22+.17*k+t*.027,.115*np.sin(t)) for t in np.linspace(0,6.283,11)],[.026]*11,4),'wood',bias=2.4) for k in range(10)]; m.add(tube([(-1.05,1.42,.32),(0,1.42,.0),(1.05,1.42,-.32)],[.045,.06,.045],6),'wood',bias=2.0)
    m.add(tube([(0,.33,1.18),(0,.33,1.50),(0,.22,1.62)],[.10,.09,.05],7),'stone',bias=.7); m.add(tube([(0,.24,1.62),(0,.10,1.64)],[.03,.02],5),'must',bias=2.0); cask(m,(0,.20,1.72),.26,.17,'y',.2); m.add(tube([(0,.33,1.72),(0,.345,1.72)],[.19,.19],12),'must',bias=1.8)
    g=np.random.default_rng(2); [m.add(ell((g.uniform(-.5,.5),.05,g.uniform(1.35,1.9)*(1 if k%2 else -1)),(.05,.05,.05)),'apple',bias=g.uniform(-.4,1)) for k in range(12)]
def wain(m):
    """hay cart, shafts on the ground"""
    m.add(box((0,.55,0),(1.05,.05,.55),(0,0,-7),bev=.1),'wood',bias=.9)
    for z in (.55,-.55): [m.add(box((-.9+.36*k,.80-.045*k,z*1.02),(.03,.26,.028),(0,0,-7),bev=.1),'wood',bias=1.2) for k in range(6)]; [m.add(box((0,y,z*1.02),(1.08,.035,.03),(0,0,-7),bev=.1),'wood',bias=1.6) for y in (.80,1.02)]
    for z in (.70,-.70): m.add(tube([(-.35+.47*np.sin(t),.47+.47*np.cos(t),z) for t in np.linspace(0,6.283,21)],[.05]*21,6),'wood',bias=1.4); m.add(ell((-.35,.47,z),(.09,.09,.09)),'iron',bias=1.4); [m.add(tube([(-.35,.47,z),(-.35+.47*np.sin(t),.47+.47*np.cos(t),z)],[.028]*2,5),'wood',bias=1.0) for t in np.arange(0,6.2,.785)]
    m.add(ell((-.05,1.0,0),(1.02,.44,.56),(0,0,-7),pw=2.5),'straw',bias=-.3); sheaf=np.random.default_rng(7)
    for _ in range(38): a=sheaf.uniform(0,3.14); x=sheaf.uniform(-1.0,.95); p=A([x,1.0+.42*np.sin(a),.56*np.cos(a)]); m.add(tube([p,p+(sheaf.normal(0,.2),-.10,.12*np.cos(a)),p+(sheaf.normal(0,.3),-.30,.20*np.cos(a))],[.012,.03,.008],4),'straw',bias=sheaf.choice([-1.2,.3,.9]))
    for z in (.26,-.26): m.add(tube([(.95,.45,z),(2.05,.08,z)],[.05,.038],6),'wood',bias=1.3)
def ropepost(m): m.add(tube([(0,0,0),(.02,1.0,0)],[.075,.06],7),'wood',bias=1.0); [m.add(tube([(.085*np.cos(t),.70+.05*k+t*.008,.085*np.sin(t)) for t in np.linspace(0,6.283,11)],[.024]*11,4),'sack',bias=.8) for k in range(3)]; sheaf_rows(m,(0,.86,0),.34,.05,.15,9,seed=4)
def rope(m): m.add(tube([(x,.80-.22*(1-(2*x/BAY)**2),0) for x in np.linspace(-BAY/2,BAY/2,13)],[.026]*13,5),'sack',bias=.7); [m.add(tube([(x,.80-.22*(1-(2*x/BAY)**2),0),(x+.03,.44-.22*(1-(2*x/BAY)**2),.02)],[.03,.006],4),'straw',bias=.6) for x in np.linspace(-.9,.9,6)]
def barn(m,door=False):
    """one bay of the cider barn: stone foot, weathered boards, thatch that overhangs"""
    g=np.random.default_rng(5+door); drystone(m,-BAY/2,BAY/2,.62,9,th=.20); 
    for k in range(9): x=-BAY/2+BAY/9*(k+.5); m.add(box((x,1.55,-.02+g.uniform(-.015,.015)),(BAY/18-.008,.95,.06),bev=.1),'wood',bias=g.choice([-.9,-.4,.0,.3]))
    for x in (-BAY/2,): m.add(box((x,1.5,.06),(.11,1.5,.13),bev=.08),'wood',bias=1.0)
    m.add(box((0,2.50,.06),(BAY/2,.09,.13),bev=.08),'wood',bias=1.1); m.add(tube([(-BAY/2+.1,.7,.07),(BAY/2-.1,2.4,.07)],[.07,.07],5),'wood',bias=.7)
    if door: m.add(box((0,1.12,.10),(.62,1.12,.04),bev=.05),'ink',bias=1.5); [m.add(box((s*.98,1.12,.22),(.36,1.08,.04),(0,s*-24,0),bev=.05),'wood',bias=.9) for s in (1,-1)]; m.add(box((0,2.28,.14),(.72,.07,.08),bev=.1),'wood',bias=1.6)
    for j in range(4):       # thatch in courses
        for k in range(12): x=-BAY/2+BAY/12*(k+.5); m.add(tube([(x+g.normal(0,.02),3.55-.30*j,-.62+.27*j),(x,3.22-.30*j,-.30+.27*j),(x+g.normal(0,.03),2.98-.30*j-g.uniform(0,.10),-.02+.27*j)],[.09,.12,.05],5),'straw' if j else 'sack',bias=g.choice([-1.4,-.8,-.3,.3]))
    m.add(tube([(-BAY/2,3.62,-.66),(BAY/2,3.62,-.66)],[.13,.13],7),'sack',bias=.4)
def ladder(m): [m.add(tube([(s*.22,0,.5),(s*.17,2.7,-.35)],[.035,.03],5),'wood',bias=1.5) for s in (1,-1)]; [m.add(tube([(-.22,.3+.3*k,.41-.095*k),(.22,.3+.3*k,.41-.095*k)],[.024]*2,5),'wood',bias=1.8) for k in range(8)]
def basket(m): m.add(tube([(0,0,0),(0,.16,0),(0,.34,0)],[.17,.23,.27],12),'wicker',bias=.2); [m.add(tube([((.18+.27*y)*np.cos(t),y,(.18+.27*y)*np.sin(t)) for t in np.linspace(0,6.283,15)],[.02]*15,4),'wicker',bias=[.9,-.4][k%2]) for k,y in enumerate(np.arange(.03,.36,.055))]; g=np.random.default_rng(1); [m.add(ell((g.uniform(-.16,.16),.35+g.uniform(0,.07),g.uniform(-.16,.16)),(.062,.058,.062)),'apple',bias=g.uniform(-.2,1)) for _ in range(14)]
def swing(m):            # hangs from a bough that belongs to the tree beside it
    m.add(tube([(-1.0,2.35,-.12),(-.3,2.52,.0),(.55,2.46,.0)],[.10,.075,.03],7),'bark',bias=.6); [m.add(tube([(x,2.50,0),(x+.02,1.5,.03),(x+.01,.52,.06)],[.022,.02,.022],5),'sack',bias=1.2) for x in (-.24,.24)]; m.add(cube((0,.50,.06),(.33,.028,.12),(0,4,3)),'wood',bias=1.6); m.add(tube([(.24,.52,.06),(.27,.36,.08)],[.03,.012],5),'red',bias=.4)
def shrine(m):           # an empty bowl under a little roof; ribbons for those who are not served
    m.add(tube([(0,0,0),(.02,.9,0),(0,1.62,0)],[.085,.070,.062],8),'wood',bias=.8); m.add(ell((0,.05,0),(.30,.10,.26),pw=3),'stone',bias=.5); m.add(ell((.16,.10,.17),(.10,.07,.09)),'moss',bias=.4)
    m.add(cube((0,1.62,0),(.34,.035,.05)),'wood',bias=1.2); [m.add(cube((s*.17,1.86,.02),(.24,.030,.24),(0,0,s*-40)),'wood',bias=[.4,1.4][s>0]) for s in (1,-1)]; [m.add(tube([(s*.31,1.62,0),(s*.29,1.78,0)],[.03,.03],5),'wood',bias=.9) for s in (1,-1)]; m.add(tube([(0,2.0,-.24),(0,2.02,.30)],[.035,.035],6),'wood',bias=1.8)
    m.add(cube((0,1.22,.10),(.20,.022,.13)),'wood',bias=1.4); m.add(tube([(0,1.245,.12),(0,1.29,.12),(0,1.36,.12),(0,1.39,.12)],[.07,.125,.155,.160],12),'bronze',bias=2.2); m.add(ell((0,1.392,.125),(.135,.008,.130)),'ink')
    for k,(x,r_) in enumerate(((-.36,'red'),(-.30,'leafgold'),(.31,'red'),(.37,'linen'))): m.add(tube([(x,1.60,.05),(x+.03,1.40,.08),(x-.02,1.16-.05*(k%3),.09)],[.024,.022,.006],4),r_,bias=1.0+.4*(k%2))
    for k in range(6): m.add(ell((-.25+.09*k,.16+.02*(k%2),.24),(.045,.042,.045)),'apple' if k%2 else 'leafred',bias=.6)
def flail(m): m.add(tube([(-.75,.03,0),(.45,.03,.10)],[.022,.024],6),'wood',bias=1.6); m.add(tube([(.45,.03,.10),(.52,.04,.16)],[.018,.018],5),'leather',bias=1.2); m.add(tube([(.52,.04,.16),(.86,.04,-.22)],[.036,.040],7),'wood',bias=1.2)
def fork(m): m.add(tube([(-.8,.03,0),(.5,.03,0)],[.022,.022],6),'wood',bias=1.6); [m.add(tube([(.5,.03,0),(.62,.03,z),(.92,.05,z*1.1)],[.02,.018,.005],5),'iron',bias=2.0) for z in (-.12,0,.12)]
def sheaf(m): sh=np.random.default_rng(3); m.add(tube([(-.42,.12,0),(0,.13,0),(.40,.12,0)],[.15,.10,.17],9),'straw',bias=-.6); [m.add(tube([(-.5+sh.uniform(-.08,.08),.12+.11*np.sin(a),.15*np.cos(a)),(0,.13+.09*np.sin(a),.10*np.cos(a)),(.52+sh.uniform(-.08,.1),.12+.14*np.sin(a),.20*np.cos(a))],[.02,.022,.01],4),'straw',bias=sh.choice([-.9,.2,.9])) for a in np.linspace(-.3,3.4,17)]; m.add(tube([(.0,.13+.115*np.sin(t),.115*np.cos(t)) for t in np.linspace(0,6.283,11)],[.022]*11,5),'red',bias=.4)
def wreck(m):            # a hay cart that has lost a wheel
    k=Model('_'); k.skinned=False; wain(k); R_=rot((-14,0,-9))
    for v,n,u,b,w,f in zip(k.V,k.N,k.U,k.B,k.W,k.F): m.V.append(np.maximum(v@R_.T+A([0,.02,0]),[-9,.0,-9])); m.N.append(n@R_.T); m.U.append(u); m.B.append(b); m.W.append(w); m.F.append(f+m.n)
    m.n+=k.n; c=A([1.1,.05,1.15]); m.add(tube([c+(.45*np.sin(t),.03*np.sin(t),.45*np.cos(t)) for t in np.linspace(0,6.283,21)],[.05]*21,6),'wood',bias=1.4); [m.add(tube([c,c+(.45*np.sin(t),.03*np.sin(t),.45*np.cos(t))],[.026]*2,5),'wood',bias=1.0) for t in np.arange(0,6.2,.785)]
def wet(f):               # the same after a week of rain, at night
    def g(m): k=Model('k'); add=k.add; k.add=lambda shape,ramp,bone='pelvis',bias=0.,**o: add(shape,'wicker' if ramp in('straw','stubble') else ramp,bone,bias-1.3 if ramp in('straw','stubble') else bias-.4,**o); f(k); m.V+=k.V; m.N+=k.N; m.U+=k.U; m.B+=k.B; m.W+=k.W; m.F+=k.F; m.n=k.n
    return g
if __name__=='__main__':
    M=dict(dry=lambda m:drystone(m,-BAY/2,BAY/2,.95,1),dry_b=lambda m:drystone(m,-BAY/2,BAY/2,.95,2),dry_gap=lambda m:drystone(m,-BAY/2,BAY/2,.95,3,gap=.2),dry_low=lambda m:drystone(m,-BAY/2,BAY/2,.58,4),dry_low_b=lambda m:drystone(m,-BAY/2,BAY/2,.58,5),
     dry_side=lambda m:drystone(m,-BAY/2,BAY/2,.85,6,ax=1),dry_side_b=lambda m:drystone(m,-BAY/2,BAY/2,.85,7,ax=1),dry_post=post,hurdle=hurdle,rope=rope,ropepost=ropepost,barn=barn,barn_door=lambda m:barn(m,True))
    P=dict(gatepost=gatepost,rowan_a=lambda m:trunk(m,11),rowan_b=lambda m:trunk(m,23),rowan_dead=lambda m:trunk(m,35,True),stump=stump,haycock=haycock,cider_press=cider_press,cask_stack=cask_stack,trough=trough,wain=wain,cask=lambda m:cask(m,(0,0,0),ax='y'),ladder=ladder,swing=swing,shrine=shrine,flail=flail,fork=fork,sheaf=sheaf,wreck=wreck,basket=basket)
    P.update(haycock_wet=wet(haycock),sheaf_wet=wet(sheaf))
    for n,b in M.items(): weapon(n,b,True)
    for n,b in P.items(): weapon(n,b)
