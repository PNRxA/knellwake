"""The Rookery: Mother Rook, the roots that hold up her tree, the wood of dead elms with its nests; and the four who are always hungry (Rowanfall)."""
import numpy as np
from kit import *
from figures import A,weapon,leg,cloth
from roadfolk import limb_arms,head,H0,torso
from beasts import stalks
from placeprops import ring
from roadprops import bm
PI=np.pi; RNG=np.random.default_rng
def quill(m,p,d,L,w,ramp='rook',bias=0.,up=(0,1,0),bend=.10): d=A(d,float)/np.linalg.norm(d); p=A(p,float); m.add(tube([p,p+d*L*.45+A(up)*bend*L*.6,p+d*L*.85+A(up)*bend*L*.3,p+d*L],[w*.45,w,w*.75,w*.10],5,flat=.22,up=up),ramp,bias=bias)
# ---------------------------------------------------------------- Mother Rook: as large as a cart, ragged; one eye is white. Origin in the middle of the body, beak towards +z
def plume(m,p,d,L,w,ramp,bias,**k): quill(m,p,d,L,w,ramp,bias-1.5,**k)      # black by day as well
def mr_body(m):
    r=RNG(2101); m.add(ell((0,.02,-.05),(.52,.50,.88),(-10,0,0),pw=2.1,nu=22,nv=15),'rook',bias=-1.2); m.add(ell((0,.18,.45),(.40,.42,.46)),'rook',bias=-0.8); m.add(ell((0,-.22,.20),(.36,.30,.52)),'blueblack',bias=-1.1)
    for z,n,R in ((-.75,7,.34),(-.50,9,.46),(-.25,11,.51),(.0,11,.51),(.25,10,.46),(.50,9,.40)):
        for a in np.linspace(-2.2,2.2,n): s=np.sin(a); c=np.cos(a); plume(m,(R*s,.10+.46*c*(R/.51),z),(s*.35,-.10+.22*c,-1),r.uniform(.30,.46),r.uniform(.055,.085),'rook' if r.random()<.75 else 'blueblack',r.choice([-.4,.3,.9,1.6]),up=(s,c,.2))
    for a in np.linspace(-1.2,1.2,9): plume(m,(.34*np.sin(a),-.18-.18*np.cos(a),.62),(np.sin(a)*.4,-1,-.25),r.uniform(.22,.36),.055,'blueblack',r.uniform(0,1.4),up=(0,0,1))
    [m.add(tube([(x,y,z),(x*1.2,y+.16,z-.10),(x*1.25,y+.24,z-.22)],[.030,.020,.004],5),'bark',bias=1.) for x,y,z in ((.16,.46,-.10),(-.20,.44,.15),(.05,.50,-.35))]      # twigs of her nest still stick in her back
def mr_neck(m): r=RNG(2102); m.add(tube([(0,-.10,-.10),(0,.10,.10),(0,.30,.28)],[.30,.24,.19],11),'rook',bias=-0.9); [plume(m,(R*np.sin(a),y+R*np.cos(a)*.7,z),(np.sin(a)*.7,-.35+.4*np.cos(a),-.8),r.uniform(.16,.28),.045,'rook',r.uniform(-.2,1.6),up=(np.sin(a),np.cos(a),0)) for y,z,R in ((.02,.05,.24),(.16,.18,.21),(.27,.27,.17)) for a in np.linspace(-2.6,2.6,10)]
def mr_head(m):           # origin at the back of the skull; bald around the beak, like an old rook; the white eye is on her left
    r=RNG(2103); m.add(ell((0,.05,.12),(.215,.205,.27)),'rook',bias=-0.6); m.add(ell((0,.00,.31),(.155,.150,.16)),'bone',bias=-.6); m.add(tube([(0,.03,.38),(0,.03,.62),(0,-.02,.88),(0,-.10,1.06)],[.125,.098,.060,.006],10,flat=1.15),'bone',bias=.2); m.add(tube([(0,.128,.42),(0,.120,.62),(0,.04,.90)],[.022,.020,.006],5),'bone',bias=1.4)
    [m.add(tube([(q*.05,.09,.44),(q*.045,.075,.54)],[.016,.008],5),'ink') for q in (1,-1)]
    for q in (1,-1):
        m.add(ell((q*.150,.105,.245),(.050,.062,.060)),'ink'); m.add(ell((q*.178,.112,.262),(.032,.044,.044)),'white' if q>0 else 'gold',bias=1.6 if q>0 else .8)
        if q<0: m.add(ell((q*.200,.114,.276),(.012,.018,.018)),'ink')
    m.add(tube([(.12,.24,.20),(.185,.13,.30),(.17,.00,.36)],[.012,.016,.010],5),'flesh',bias=.8); [plume(m,(.17*np.sin(a),.05+.18*np.cos(a),.05),(np.sin(a)*.6,.35+.5*np.cos(a),-1),r.uniform(.14,.30),.040,'rook',r.uniform(0,1.6),up=(np.sin(a),np.cos(a),0)) for a in np.linspace(-2.2,2.2,13)]
def mr_jaw(m): m.add(tube([(0,.0,.0),(0,-.02,.26),(0,-.05,.50),(0,-.08,.62)],[.095,.078,.046,.005],9,flat=.7),'bone',bias=-.5); m.add(ell((0,.035,.22),(.045,.018,.20)),'gore',bias=.8)
def mr_wing(m):           # hinge at the shoulder, spreads along +x, 1.15 m; the hand hangs on its end. Feathered all round: raised, one sees it from below and from the front
    r=RNG(2104); m.add(tube([(0,0,.06),(.45,.06,.16),(.85,.05,.14),(1.15,.0,.04)],[.140,.095,.070,.060],8,flat=.7),'rook',bias=-0.9)
    for k in range(12): plume(m,(.06+.100*k,-.02,.06),(.10+.05*k*.8,-.10,-1),r.uniform(.78,1.02) if k%5!=3 else .52,.098,'rook',(.2,1.,-.4,.7)[k%4],bend=-.04)
    for k in range(11): plume(m,(.03+.11*k,.055,.12),(.15,-.02,-1),r.uniform(.40,.54),.080,'blueblack' if k%3 else 'rook',r.uniform(.4,1.5),bend=.03)
    for k in range(12): plume(m,(.02+.098*k,-.055,.13),(.22,-.10,-1),r.uniform(.36,.58),.078,'rook' if k%3 else 'blueblack',r.uniform(-.2,1.3),bend=-.02)      # its underside
    for k in range(12): t=k/11; plume(m,(.02+1.08*t,.045*(-1)**k,.13+.10*np.sin(PI*t)),(.62,.10*(-1)**k,-.62),r.uniform(.24,.36),.066,'rook',r.uniform(.2,1.7),bend=.04)      # the leading edge: short ones that lap over the bone
def mr_tip(m):            # twelve fingers, one broken, one missing
    r=RNG(2105); m.add(tube([(0,0,.02),(.30,.02,.04),(.52,.0,-.02)],[.066,.048,.024],7,flat=.7),'rook',bias=-0.7)
    for k in range(12):
        if k!=7: a=np.radians(-90+8.2*k); plume(m,(.045*k,-.01,-.02),(np.cos(a),-.06,np.sin(a)),(.88+.042*k)*(.45 if k==4 else r.uniform(.9,1.06)),.084,'rook',(.3,1.1,-.3)[k%3],bend=-.05)
    for k in range(8): a=np.radians(-84+9*k); plume(m,(.05*k,.03*(-1)**k,.03),(np.cos(a),.02,np.sin(a)),r.uniform(.36,.50),.070,'blueblack' if k%3 else 'rook',r.uniform(.2,1.4),bend=.02)
def mr_tail(m): r=RNG(2106); [plume(m,(.05*k,.0,0),(.16*k,-.12-.02*abs(k),-1),r.uniform(.62,.86) if k!=2 else .40,.090,'rook',(.2,1.,-.3)[k%3],bend=-.05) for k in range(-3,4)]; m.add(ell((0,.02,-.02),(.24,.12,.20)),'rook',bias=-0.9)
def mr_leg(m):            # along -y, 0.70 long: feathered thigh, scaly shin
    r=RNG(2107); m.add(tube([(0,.10,0),(0,-.10,0),(0,-.30,.02)],[.17,.150,.065],9),'rook',bias=-1.1); [plume(m,(.12*np.sin(a),-.06,.12*np.cos(a)),(np.sin(a)*.3,-1,np.cos(a)*.3),r.uniform(.18,.28),.045,'rook',r.uniform(0,1.4),up=(np.sin(a),0,np.cos(a))) for a in np.arange(0,6,.8)]; m.add(tube([(0,-.28,.02),(0,-.50,-.02),(0,-.70,.0)],[.050,.042,.050],7),'char',bias=1.4); [m.add(tube([(.044*np.sin(t),-.34-.06*k,.044*np.cos(t)) for t in np.linspace(0,2*PI,9)],[.012]*9,4),'char',bias=2.2) for k in range(6)]
def mr_foot(m):           # three toes forward, one back
    for a,L in ((-32,.36),(0,.42),(32,.36),(180,.26)): t=np.radians(a); d=A((np.sin(t),0,np.cos(t))); m.add(tube([(0,.05,0),d*L*.4+(0,.085,0),d*L*.8+(0,.04,0),d*L*.95+(0,.03,0)],[.045,.042,.034,.030],6),'char',bias=1.5); m.add(tube([d*L*.92+(0,.035,0),d*L*1.10+(0,.055,0),d*L*1.25+(0,-.005,0)],[.028,.020,.002],5),'bone',bias=.4)
# ---------------------------------------------------------------- a nest root: comes up like a knee, thick as a barrel, beats like something with a heart. Origin on the ground
def nr_root(m):
    r=RNG(2110); m.add(tube([(-1.22,-.55,.10),(-.80,.26,.08),(-.32,.85,.0),(.08,1.12,-.04),(.45,.88,.0),(.82,.28,.06),(1.20,-.55,.12)],[.26,.29,.33,.35,.31,.27,.22],13),'bark',bias=.4)
    f=lambda t:A((-.95+1.9*t,1.12*np.sin(PI*t)**.8,.0))
    for k in range(5): m.add(tube([f(t)+.30*A((0,np.cos(1.25*k+5*t),np.sin(1.25*k+5*t))) for t in np.linspace(.06,.94,11)],[.030,.055,.070,.060,.075,.065,.070,.055,.060,.045,.02],6),'bark',bias=(.0,1.3,.6,1.6,-.3)[k])
    for P in ([(-.62,.62,.24),(-.44,.80,.31),(-.30,.90,.27),(-.12,1.08,.33)],[(.0,1.02,.32),(.14,1.10,.31),(.24,.98,.34),(.40,.92,.27)],[(.44,.72,.27),(.55,.66,.29),(.60,.50,.25)]): m.add(tube(P,[.02]+[.062]*(len(P)-2)+[.02],6),'ink'); m.add(tube([A(q)+(0,0,.028) for q in P],[.010]+[.036]*(len(P)-2)+[.010],6),'ember',bias=.9)      # what beats in it shows through the cracks
    [m.add(tube([(x,.02,z),(x*1.35,.14,z*1.35),(x*1.8,-.02,z*1.8)],[.07,.055,.012],6),'bark',bias=.8) for x,z in ((-.55,.42),(.6,.40),(-.7,-.35),(.75,-.35),(.05,.55))]; stalks(m,(.0,1.36,-.05),.10,.32,.02,.20,16,seed=71,ramp='bark',th=.020,bias=.8); [m.add(ell((r.uniform(-.9,.9),.03,r.uniform(-.4,.7)),(r.uniform(.05,.14),.06,.08),nu=7,nv=5),'earth',bias=r.uniform(0,1.4)) for _ in range(16)]
def half(m,q):            # split: pale inside, still smoking
    r=RNG(2112+q); m.add(tube([(q*1.02,-.12,.12),(q*.78,.25,.08),(q*.52,.52,.02),(q*.40,.72,.0)],[.23,.28,.30,.26],12),'bark',bias=.3); m.add(ell((q*.37,.74,.0),(.22,.17,.23),(0,0,-q*28)),'wax',bias=-.2); m.add(ell((q*.36,.78,.02),(.11,.07,.12),(0,0,-q*28)),'char',bias=.8); [m.add(tube([(q*.36+r.normal(0,.10),.74,r.normal(0,.10)),(q*.28+r.normal(0,.12),.98+r.uniform(0,.12),r.normal(0,.14))],[.035,.004],4),'wood',bias=2.) for _ in range(9)]; [m.add(tube([(x*q,.02,z),(x*1.35*q,.12,z*1.35),(x*1.8*q,-.02,z*1.8)],[.07,.05,.01],6),'bark',bias=.8) for x,z in ((.6,.40),(.75,-.35))]
def nr_half_l(m): half(m,-1)
def nr_half_r(m): half(m,1)
# ---------------------------------------------------------------- the wood
def nest(m,p,s=1.,seed=0,eggs=False):
    r=RNG(2120+seed); p=A(p,float)
    for k in range(int(46*s)): a=r.uniform(0,2*PI); R=s*(.34+.10*r.random()); y=r.uniform(-.10,.12)*s; b=a+r.uniform(.5,1.1); c=(a+b)/2; m.add(tube([p+(R*np.cos(a),y,R*np.sin(a)),p+(R*.96*np.cos(c),y+r.normal(0,.05)*s,R*.96*np.sin(c)),p+(R*1.15*np.cos(b),y+r.normal(0,.08)*s,R*1.15*np.sin(b))],[.016*s+.006,.020*s+.006,.005],4),'bark' if k%4 else 'wicker',bias=r.uniform(-.6,1.8))
    m.add(ell(p+(0,-.03*s,0),(.34*s,.13*s,.34*s)),'bark',bias=-1.2); m.add(ell(p+(0,.06*s,0),(.22*s,.05*s,.22*s)),'wicker',bias=-.2)
    if eggs: [m.add(ell(p+(x*s,.13*s,z*s),(.055*s,.075*s,.055*s),(20,30*k,10)),'shell',bias=.8) for k,(x,z) in enumerate(((-.07,.03),(.07,.05),(.01,-.07)))]
def elm(m,seed,H=8.6):   # dead: grey, bark comes off in long strips; the crown is only bones
    r=RNG(seed); s=1 if seed%2 else -1; P=[(0,-.1,0),(.04*s,1.2,.0),(-.06*s,2.8,.03),(.10*s,4.6,.0),(.0,6.4,.02),(.25*s,H,.0)]; W=[.46,.34,.29,.23,.15,.03]; ys=[p[1] for p in P]; m.add(tube(P,W,12),'bark',bias=0.2); f=lambda y:A([np.interp(y,ys,[p[k] for p in P]) for k in range(3)]); rad=lambda y:np.interp(y,ys,W)
    [m.add(tube([(.62*np.sin(a),-.02,.58*np.cos(a)),(.36*np.sin(a+.1),.22,.36*np.cos(a+.1)),(.27*np.sin(a+.2),.85,.27*np.cos(a+.2))],[.05,.12,.05],6),'bark',bias=0.5) for a in np.arange(.2,6.2,1.05)]
    for k in range(9): a=r.uniform(-1.6,1.6); y=r.uniform(.3,3.4); L=r.uniform(.6,1.5); R=[rad(y+L*t)+.006 for t in (0,.5,1)]; m.add(tube([f(y+L*t)+(R[i]*np.sin(a+.1*(i==1)),0,R[i]*np.cos(a+.1*(i==1))) for i,t in enumerate((0,.5,1))],[.035,.060,.015],5,flat=.5),'bark',bias=r.uniform(-.4,1.2))
    m.add(ell((.10*s,1.75,.27),(.085,.15,.06)),'ink'); m.add(tube([(.10*s+.10*np.sin(t),1.75+.17*np.cos(t),.285) for t in np.linspace(0,2*PI,13)],[.022]*13,5),'bark',bias=1.5)
    for k in range(11):
        y=3.4+.46*k; a=2.4*k+r.uniform(-.3,.3); L=(2.0-.13*k)*r.uniform(.8,1.1); d=A((np.sin(a),0,np.cos(a)*.75)); p=f(y); q=p+d*L*.55+(0,L*.30,0); e=p+d*L+(0,L*.75,0); m.add(tube([p,p+d*L*.28+(0,L*.08,0),q,e],[rad(y)*.62,rad(y)*.45,.050,.008],6),'bark',bias=0.5+.3*(k%3))
        for j in range(3): t=(.45,.65,.85)[j]; o=p+(e-p)*t+(0,-.08*L,0); b=a+(1 if j%2 else -1)*r.uniform(.5,1.1); g=A((np.sin(b),r.uniform(.2,.9),np.cos(b))); m.add(tube([o,o+g*.21*L,o+g*.37*L+(0,.05,0)],[.030,.018,.003],4),'bark',bias=1.1)
    for k in range(2): a=2.4*(2+3*k); y=3.4+.46*(2+3*k); nest(m,f(y)+A((np.sin(a),0,np.cos(a)*.75))*.95+(0,.55,0),.85,seed+k)
def elm_a(m): elm(m,2131)
def elm_b(m): elm(m,2132,7.8)
def elm_fallen(m):        # 6 m; it took its roots along
    m.add(tube([(-2.7,.42,0),(-1.2,.40,.05),(.6,.36,-.03),(2.0,.30,.04),(3.2,.24,.0)],[.42,.36,.31,.24,.12],12),'bark',bias=0.2); m.add(ell((-2.85,.55,0),(.22,.78,.74)),'earth',bias=.4); [m.add(tube([(-2.9,.55+.3*np.sin(a),.3*np.cos(a)),(-3.15,.55+.8*np.sin(a),.8*np.cos(a)),(-3.05,.65+1.15*np.sin(a),1.15*np.cos(a))],[.12,.07,.012],6),'bark',bias=0.9) for a in np.arange(-.3,5.6,.62)]
    [m.add(tube([(x,.42,z*.2),(x+.35,.60+h*.5,z*.6),(x+.75,.60+h,z)],[.10,.055,.008],6),'bark',bias=1.1) for x,z,h in ((.6,.9,.5),(1.3,-.8,.7),(1.9,.7,.4),(2.3,-.5,.5))]; [m.add(tube([(x,.70,.10),(x+.5,.72,.16),(x+1.0,.66,.12)],[.02,.07,.02],5,flat=.4),'bark',bias=b) for x,b in ((-2.2,.4),(-.9,1.),(.2,.1))]; [m.add(ell((x,.58,.20),(.16,.045,.11)),'moss',bias=b) for x,b in ((-1.7,.4),(-.3,1.),(1.1,.6))]; nest(m,(2.75,.18,.55),.8,9)
def fall_bough(m):        # what she tears out of the crown: a forked bough with half a nest in its fork. Origin in its middle, 1.7 m
    r=RNG(2141); m.add(tube([(-.85,.10,0),(-.35,.02,.03),(.10,-.02,0),(.50,.10,-.12),(.90,.30,-.22)],[.105,.115,.095,.060,.012],8),'bark',bias=.4); m.add(tube([(.05,-.02,0),(.42,-.06,.22),(.82,.02,.46)],[.080,.055,.010],7),'bark',bias=.8)
    m.add(ell((-.86,.10,0),(.035,.095,.095)),'wood',bias=1.8); [m.add(tube([(x,.03,z),(x+.16,.10+h,z+.12*q),(x+.30,.12+1.7*h,z+.26*q)],[.030,.020,.004],5),'bark',bias=1.2) for x,z,q,h in ((-.40,.05,1,.12),(-.15,0,-1,.16),(.40,-.06,-1,.10),(.45,.20,1,.14),(.62,-.12,1,.16))]
    for _ in range(26): t=r.uniform(0,2*PI); d=A((np.cos(t+1.4),r.uniform(-.25,.35),np.sin(t+1.4)))*.20; c=A((.24+.20*np.cos(t),.07+r.normal(0,.03),.05+.17*np.sin(t))); m.add(tube([c-d,c,c+d],[.004,.013,.004],4),'straw' if r.random()<.35 else 'bark',bias=r.uniform(.2,1.8))
def fall_sheaf(m):        # torn off his back and thrown high: a wisp of straw as thick as a man, its band half open. 1.2 m
    r=RNG(2142); m.add(tube([(0,-.55,0),(0,-.18,0),(0,.02,0),(0,.30,0),(0,.55,0)],[.24,.20,.13,.25,.34],10),'straw',bias=-.3); m.add(tube([(0,-.02,0),(0,.07,0)],[.155,.150],10),'red',bias=.4)
    for k in range(46): a=r.uniform(0,2*PI); q=1 if k%3 else -1; R=r.uniform(.10,.16); e=r.uniform(.30,.52); m.add(tube([(R*np.sin(a),.03*q,R*np.cos(a)),(R*1.7*np.sin(a),.30*q,R*1.7*np.cos(a)),(e*np.sin(a),r.uniform(.52,.74)*q,e*np.cos(a))],[.018,.022,.005],4),'straw',bias=r.uniform(-.6,1.8))
def elm_stump(m): r=RNG(2134); m.add(tube([(0,-.05,0),(0,.30,0),(0,.55,0)],[.62,.50,.48],14),'bark',bias=0.4); m.add(tube([(0,.55,0),(0,.57,0)],[.47,.46],14),'wood',bias=1.6); [m.add(tube([(R*np.sin(t),.575,R*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.009]*17,4),'wood',bias=.2) for R in (.12,.22,.32,.41)]; [m.add(tube([(.75*np.sin(a),-.02,.75*np.cos(a)),(.48*np.sin(a),.16,.48*np.cos(a)),(.40*np.sin(a),.42,.40*np.cos(a))],[.04,.12,.05],6),'bark',bias=0.7) for a in np.arange(0,6.2,.9)]; [m.add(tube([(x,.55,-.25+.05*k),(x+r.normal(0,.04),.95+.1*(k%3),-.30)],[.05,.006],5),'wood',bias=1.4) for k,x in enumerate((-.2,.0,.2,.35))]; [m.add(ell((.44,.20+.12*k,.28),(.13,.030,.10)),'must',bias=1.2) for k in range(2)]
def root_foot(m): r=RNG(2135); [m.add(tube([(.55*np.sin(a),-.05,.50*np.cos(a)),(.28*np.sin(a),.16,.25*np.cos(a)),(.10*np.sin(a),.50,.08*np.cos(a))],[.03,.10,.09],6),'bark',bias=r.uniform(0,1.2)) for a in np.arange(.2,6.2,.8)]; m.add(tube([(0,0,0),(0,.30,0),(-.03,.60,0)],[.26,.22,.20],10),'bark',bias=.2)
def root_arch(m):         # feet 3 m apart (the other one is `root_foot`); one goes under it. Origin at the left foot
    root_foot(m); P=[(0,.0,0),(.05,1.1,.0),(.55,2.15,-.04),(1.5,2.70,.0),(2.45,2.15,.04),(2.95,1.1,.0),(3.0,.0,0)]; m.add(tube(P,[.30,.24,.25,.29,.25,.24,.28],11),'bark',bias=.2)
    for k in range(3): m.add(tube([A(p)+.24*A((0,np.cos(2.1*k+i*.9),np.sin(2.1*k+i*.9))) for i,p in enumerate(P)],[.05,.07,.08,.06,.08,.07,.04],6),'bark',bias=(1.2,.5,1.6)[k])
    [m.add(tube([(x,2.45,z),(x+.04,2.45-L*.5,z+.04),(x-.03,2.45-L,z)],[.022,.016,.004],4),'bark',bias=.8) for x,z,L in ((.9,.08,.7),(1.2,-.1,.45),(1.55,.05,.9),(1.9,.1,.5),(2.2,-.05,.65))]; [m.add(ell((x,2.84-.16*abs(x-1.5),.0),(.22,.06,.18)),'moss',bias=.6) for x in (.9,1.5,2.0)]
def nest_low(m): r=RNG(2137); nest(m,(0,.16,0),1.25,20,True); nest(m,(0,.02,0),1.35,21); [quill(m,(r.uniform(-.6,.6),.04,r.uniform(-.6,.6)),(np.cos(a),0,np.sin(a)),.22,.026,'rook',.8) for a in np.arange(0,6,1.3)]
def nest_tree(m):         # her tree: as thick as a house door is wide, and above it a crown made of nothing but nests
    m.add(tube([(0,-.1,0),(.1,1.0,0),(-.1,2.4,.04),(.1,3.8,0),(0,5.0,0)],[1.45,1.05,.92,.98,1.15],18),'bark',bias=-.4)
    for k in range(11): a=.57*k; m.add(tube([(2.3*np.sin(a),-.05,2.15*np.cos(a)),(1.5*np.sin(a+.05),.35,1.42*np.cos(a+.05)),(1.05*np.sin(a+.1),1.3,1.0*np.cos(a+.1)),(.90*np.sin(a+.3),2.9,.86*np.cos(a+.3)),(1.05*np.sin(a+.4),4.6,1.0*np.cos(a+.4))],[.08,.26,.22,.17,.14],7),'bark',bias=(.2,1.,.5,1.4)[k%4])
    m.add(ell((.1,2.15,.93),(.26,.42,.14)),'ink'); m.add(ell((.1,2.10,1.0),(.12,.16,.06)),'ember',bias=.4); m.add(tube([(.1+.29*np.sin(t),2.15+.46*np.cos(t),1.0) for t in np.linspace(0,2*PI,15)],[.07]*15,6),'bark',bias=1.2)
    for k in range(9): a=.7*k; d=A((np.sin(a),0,np.cos(a)*.8)); m.add(tube([d*.7+(0,4.2,0),d*1.7+(0,5.0,0),d*2.9+(0,5.5+.3*(k%2),0)],[.42,.28,.10],8),'bark',bias=.3+.5*(k%2)); nest(m,d*2.5+(0,5.65,0),1.55,40+k,k%3==0); nest(m,d*1.45+(0,5.75+.2*(k%2),0),1.6,60+k)
    nest(m,(0,6.2,0),2.4,80,True); [m.add(tube([(1.9*np.sin(a),5.3,1.6*np.cos(a)),(2.1*np.sin(a),4.7,1.8*np.cos(a)),(2.0*np.sin(a),4.0-.4*(i%3),1.75*np.cos(a))],[.03,.022,.004],4),'bark',bias=.6) for i,a in enumerate(np.arange(0,6.2,.5))]
def hollow_elm(m):        # a door in a tree, light behind it. Opens to the south
    m.add(tube([(0,-.1,-.2),(.05,1.4,-.2),(-.1,3.0,-.15),(.15,4.6,-.2),(.1,6.6,-.2)],[1.95,1.55,1.38,1.10,.70],20),'bark',bias=0.1)
    for k in range(13):
        a=.48*k+.2
        if abs(((a+PI)%(2*PI))-PI)>.42: m.add(tube([(2.75*np.sin(a),-.05,-.2+2.5*np.cos(a)),(2.0*np.sin(a),.4,-.2+1.9*np.cos(a)),(1.52*np.sin(a+.05),1.5,-.2+1.5*np.cos(a+.05)),(1.34*np.sin(a+.1),3.2,-.2+1.32*np.cos(a+.1))],[.08,.30,.24,.10],7),'statue',bias=(-.4,.3,-.1,.6)[k%4])
    m.add(ell((0,.95,1.22),(.62,1.10,.24)),'ink'); m.add(ell((0,.75,1.33),(.46,.82,.16)),'fire',bias=-1.2); m.add(tube([(.66*np.sin(t),.92+1.14*np.cos(t),1.34) for t in np.linspace(-2.5,2.5,17)],[.15,.17,.16,.14,.15,.17,.16,.15,.17,.15,.16,.14,.17,.15,.16,.17,.15],7),'bark',bias=1.4)
    for k,x in enumerate((-.44,-.22,.03,.26,.43)): m.add(tube([(x,2.05,1.42),(x+.02,1.80,1.46),(x,1.52-.2*(k%3),1.46)],[.010,.009,.008],4),'sack',bias=.6); m.add(ell((x,1.50-.2*(k%3),1.46),(.035,.05,.02)),('gold','steel','bone')[k%3],bias=1.)      # shiny things on strings instead of a curtain
    [m.add(tube([(np.sin(a)*1.1,4.2+.3*(k%2),-.2+np.cos(a)*.8),(np.sin(a)*1.9,5.2,-.2+np.cos(a)*1.4),(np.sin(a)*2.5,6.2,-.2+np.cos(a)*1.9)],[.26,.13,.02],7),'bark',bias=0.9) for k,a in enumerate((.9,2.1,3.4,4.5,5.6))]; nest(m,(-1.35,5.1,.75),1.1,90)
def elm_in(m):            # the inside of the tree, 1.75 m of it: ribs of old wood that go up into the dark, faces +z
    r=RNG(2150); m.add(cube((0,1.35,-.22),(.95,1.38,.16),bev=.1),'bark',bias=-1.); [m.add(tube([(x+r.normal(0,.04),-.05,.06),(x+r.normal(0,.07),.7,-.02),(x+r.normal(0,.07),1.6,.0),(x+r.normal(0,.05),2.75,-.10)],[.17,.12,.13,.08],7),'bark',bias=b) for x,b in ((-.80,.4),(-.50,1.1),(-.22,-.1),(.08,.8),(.36,.2),(.62,1.3),(.86,.3))]; [m.add(ell((x,y,.10),(.13,.035,.09)),'must',bias=1.) for x,y in ((-.45,.55),(.40,.85))]
def elm_in_b(m):          # with a niche, and somebody's things in it
    elm_in(m); m.add(ell((.05,1.25,.05),(.34,.30,.12)),'ink'); m.add(cube((.05,.98,.12),(.36,.035,.10),bev=.2),'bark',bias=1.6); m.add(tube([(-.10,1.01,.14),(-.10,1.13,.14)],[.045,.04],7),'wax',bias=.6); m.add(tube([(-.10,1.13,.14),(-.095,1.20,.14),(-.10,1.28,.14)],[.014,.030,.002],7),'fire',bias=2.2); m.add(ell((.10,1.06,.14),(.05,.05,.05)),'gold',bias=1.); m.add(tube([(.24,1.01,.14),(.24,1.12,.14)],[.03,.05],8),'steel',bias=1.2)
def elm_in_low(m): m.add(tube([(-.95,.10,.0),(-.4,.24,.05),(.2,.18,-.03),(.95,.12,.02)],[.13,.19,.17,.12],8),'bark',bias=.4); m.add(tube([(-.8,.02,.22),(-.1,.10,.24),(.7,.02,.20)],[.06,.10,.04],7),'bark',bias=1.)
def root_spot(m):         # the ground is split here; something breathes under it
    [m.add(tube([(.12*np.sin(a),.012,.10*np.cos(a)),(.42*np.sin(a+.15),.012,.36*np.cos(a+.15)),(.85*np.sin(a-.1),.008,.72*np.cos(a-.1))],[.05,.035,.004],4,flat=.3),'ink',bias=.4) for a in np.arange(.2,6.2,.8)]; [m.add(ell((.30*np.sin(a),.02,.26*np.cos(a)),(.14,.06,.10),nu=8,nv=5),'earth',bias=.4+.6*(int(a*3)%2)) for a in np.arange(.5,6.2,.8)]
def feather_heap(m):
    r=RNG(2142); m.add(ell((0,.0,0),(.40,.10,.32)),'rook',bias=-1.8)
    for a,b in zip(r.uniform(0,2*PI,34),r.uniform(0,2*PI,34)): q=np.sqrt(r.random()); quill(m,(.42*q*np.cos(a),.03+.10*r.random(),.34*q*np.sin(a)),(np.cos(b),r.uniform(-.1,.25),np.sin(b)),r.uniform(.20,.38),r.uniform(.025,.040),'rook' if r.random()<.75 else 'blueblack',r.uniform(-1.9,.2))
def bone_charm(m):        # hangs from a branch: small bones, a spoon, a ring
    m.add(tube([(0,.0,0),(0,-.35,0)],[.008,.008],4),'sack',bias=.6); m.add(tube([(-.22,-.35,0),(0,-.33,0),(.22,-.36,0)],[.014,.018,.014],5),'bone',bias=.6); [m.add(tube([(x,-.35,0),(x,-.35-L,0)],[.006]*2,4),'sack',bias=.6) for x,L in ((-.2,.25),(-.07,.42),(.08,.30),(.2,.38))]; m.add(ell((-.2,-.64,0),(.035,.055,.03)),'bone',bias=.8); ring(m,(-.07,-.81,0),.045,.012,'gold',1.4,11); m.add(tube([(.08,-.64,0),(.08,-.80,0)],[.010,.026],5),'steel',bias=1.8); m.add(tube([(.2,-.72,0),(.2,-.92,0)],[.020,.012],5),'bone',bias=.4)
def root_stair(m): [m.add(tube([(-.30*np.cos(.35*k),.20*(k+1),-.30*np.sin(.35*k)),(-1.05*np.cos(.35*k),.20*(k+1)+.03,-1.05*np.sin(.35*k))],[.10,.13],7,flat=.6),'bark',bias=.3+.5*(k%3)) for k in range(8)]; m.add(tube([(0,-.05,0),(.05,.8,.0),(-.03,1.8,.0)],[.42,.34,.30],11),'bark',bias=.2)
def shiny_shelf(m):       # what she has been brought in forty years; each has its place
    r=RNG(2143); [m.add(box((0,.42+.46*k,-.05),(1.55-.12*k,.035,.17),bev=.2),'bark',bias=1.1) for k in range(3)]; [m.add(tube([(x,0,-.12),(x*1.02,1.5,-.12)],[.06,.045],6),'bark',bias=.4) for x in (-1.35,1.35)]
    for k in range(3):
        for i in range(9):
            x=-1.25+.31*i+r.normal(0,.03); y=.455+.46*k; q=int(r.integers(6))
            if q==0: m.add(ell((x,y+.06,0),(.06,.06,.06)),'gold',bias=1.)
            if q==1: m.add(tube([(x,y,0),(x,y+.05,0),(x,y+.13,0)],[.05,.07,.04],8),'steel',bias=1.4)
            if q==2: ring(m,(x,y+.07,.02),.055,.013,'gold',1.4,11)
            if q==3: m.add(box((x,y+.07,0),(.05,.07,.02)),'glassb',bias=1.4)
            if q==4: m.add(tube([(x,y+.13,0),(x,y+.02,0)],[.02,.065],8),'bronze',bias=1.)
            if q==5: m.add(ell((x,y+.04,0),(.05,.04,.05)),'shell',bias=1.)
# ---------------------------------------------------------------- the four who are always hungry: Sunday clothes, best manners, very little left inside of them
COAT=[('must','leafgold'),('blueblack','red'),('moss','wax'),('plumcloth','gold')]
def hungry(v):
    m=Model('hungry_'+'abcd'[v]); c,t=COAT[v]; m.part='body'; leg(m,'char','x','leather','leather',.058,.050,.060,bias=.2,toe=.24)
    m.add(tube([(0,.88,-.01),(0,1.02,-.01),(0,1.22,.0),(0,1.40,-.01),(0,1.52,-.02)],[.110,.100,.128,.150,.062],12,flat=.80),'wax','spine_02',.2)
    if v%2: cloth(m,[(1.46,.130,.115,-.02),(1.25,.180,.155,.005),(1.02,.165,.150,.0),(.58,.225,.215,.0),(.14,.275,.262,.0)],c,.2,n=26,tear=(0,.01,.0,.03,.01),w=torso); m.add(tube([(.168*np.sin(a),1.03,.0+.155*np.cos(a)) for a in np.linspace(0,2*PI,19)],[.018]*19,5),t,'pelvis',.4)
    else: cloth(m,[(1.47,.140,.115,-.02),(1.25,.190,.160,.005),(1.02,.178,.160,.0),(.66,.215,.205,.0)],c,.3,n=20,open_=(18,342),tear=(0,.0,.02,.0),w=torso); [m.add(ell((q*.055,y,.172-.02*(y>1.3)),(.016,.016,.010)),'gold','spine_02',1.) for q in (1,-1) for y in (1.34,1.22,1.10)]
    m.add(tube([(-.07,1.49,.085),(0,1.465,.11),(.07,1.49,.085)],[.020,.026,.020],5),t,'spine_03',.8); [m.add(tube([(0,1.465,.115),(q*.045,1.40,.135),(q*.03,1.33,.14)],[.020,.026,.006],5,flat=.5),t,'spine_03',.4) for q in (1,-1)]
    limb_arms(m,c,c,'bone',(.056,.046,.036),.6,roll='wax',skin_b=.2); m.part='head'; h=H0+(0,-.01,.02)
    m.add(ell(h+(0,.03,-.01),(.118,.128,.132)),'bone','Head',.5); m.add(ell(h+(0,-.075,.045),(.080,.058,.080)),'bone','Head',.2); [m.add(ell(h+(q*.048,.012,.108),(.030,.034,.020)),'ink','Head') for q in (1,-1)]; [m.add(ell(h+(q*.048,.004,.122),(.009,.009,.006)),'soul','Head',1.6) for q in (1,-1)]; m.add(slab([(-.013,-.02),(.013,-.02),(0,.022)],.012,h+(0,-.038,.122)),'ink','Head',flat=True); [m.add(box(h+(-.036+.018*i,-.080,.118),(.007,.013,.006)),'wax','Head',.6) for i in range(5)]
    if v==0: m.add(tube([h+(0,.105,-.01),h+(0,.12,-.01),h+(0,.125,-.01)],[.205,.215,.13],16),'char','Head',.6); m.add(tube([h+(0,.12,-.01),h+(0,.26,-.015),h+(0,.27,-.015)],[.125,.118,.02],14),'char','Head',.2); m.add(tube([h+(.128*np.sin(a),.145,-.01+.128*np.cos(a)) for a in np.linspace(0,2*PI,17)],[.014]*17,4),t,'Head',.4)
    if v==1: m.add(ell(h+(0,.055,-.03),(.128,.115,.125)),'must','Head',.4); m.add(ell(h+(0,.17,-.05),(.07,.06,.07)),'must','Head',.9); [m.add(ell(h+(q*.10,.09,.05),(.026,.026,.02)),'wax','Head',.8) for q in (1,-1)]
    if v==2: [m.add(tube([h+(x,.15,-.02),h+(x*1.8+.03,.165,.06),h+(x*2.2+.05,.10,.09)],[.022,.018,.004],5),'must','Head',.6) for x in (-.05,0,.04)]
    if v==3: m.add(tube([h+(.135*np.sin(a),.03+.10*np.cos(a),-.02) for a in np.linspace(-2.2,2.2,15)],[.030]*15,6),'leafgold','Head',.2); m.add(ell(h+(0,.075,-.045),(.130,.105,.120)),'leafgold','Head',-.2)
    m.save()
if __name__=='__main__':
    [hungry(v) for v in range(4)]
    for n,b in {k:v for k,v in globals().items() if callable(v) and (k[:3] in('mr_','nr_') or k[:5]=='fall_' or k in 'elm_in elm_in_b elm_in_low root_spot elm_a elm_b elm_fallen elm_stump root_foot root_arch nest_low nest_tree hollow_elm feather_heap bone_charm root_stair shiny_shelf'.split())}.items(): weapon(n,b)
