"""What breaks (docs/CONTENT.md, "Things that break"): crates, jars, barrels and the like, what is left of them on the ground, and the bits that fly.
Cheap: a room full of them is no dearer than one bush. Everything stays below 1.45 m, so that it hides nobody."""
import numpy as np, sys
from kit import *
import graveprops
A=np.array; PI=np.pi; box=cube
def plank(m,a,b,w=.09,t=.022,bias=.6,ramp='wood',up=(0,1,0)):       # a board from a to b: a box, turned
    a,b=A(a,float),A(b,float); d=b-a; L=np.linalg.norm(d); d/=L; u=A(up,float); u-=d*(u@d); u/=np.linalg.norm(u)+1e-9; s=np.cross(d,u); v,f=cube((0,0,0),(L/2,t,w),bev=.12); m.add((v@A([d,u,s])+(a+b)/2,f),ramp,bias=bias)
def crate(m,seed=0,s=1.):          # boards round a dark inside, a frame on the front and a slat across it, a lid that does not quite close
    r=np.random.default_rng(900+seed); w,h,d=.31*s,.27*s,.27*s; m.add(box((0,h,0),(w*.93,h*.95,d*.93),bev=.05),'ink',bias=.8)
    for k in range(3):
        y=h*(.34+.66*k); q=h*.27; m.add(box((0,y,d-.008),(w*.98,q,.016),bev=.08),'wood',bias=(1.,1.7,1.3)[(k+seed)%3]); m.add(box((w-.008,y,0),(.016,q,d*.98),bev=.08),'wood',bias=(-.3,.4,.1)[(k+seed)%3]); m.add(box((-w+.008,y,0),(.016,q,d*.98),bev=.08),'wood',bias=(.8,1.4,1.)[k])
    [m.add(box((x,h,d+.020),(.046,h,.018),bev=.1),'wood',bias=2.6) for x in(-w*.86,w*.86)]; [m.add(box((0,y,d+.018),(w*.76,.042,.014),bev=.1),'wood',bias=2.2) for y in(.045,2*h-.045)]
    if seed: m.add(box((0,h,d+.016),(.040,h*1.0,.012),(0,0,50),bev=.1),'wood',bias=2.4)
    for k in range(4): m.add(box((0,2*h+.014,-d+d*(.25+.5*k)),(w*1.04,.020,d*.215),(0,r.uniform(-2,2)+(6 if k==3 and seed else 0),0),bev=.10),'wood',bias=(1.6,2.3,1.9,2.6)[k])
def jar(m,v=0):                    # clay, tied up with a cloth, or open with a lip
    c,b=(('must',-1.3),('sack',-1.1))[v]; P=[(0,.13),(.05,.17),(.20,.235),(.34,.215),(.45,.13),(.50,.115),(.54,.145)] if not v else [(0,.12),(.06,.18),(.26,.21),(.42,.18),(.52,.11),(.57,.10),(.60,.13)]
    m.add(skirt([(y,w,w) for y,w in P],14),c,bias=b); m.add(ell((0,P[-1][0]-.012,0),(P[-1][1]*.92,.012,P[-1][1]*.92),nu=10,nv=4),'ink',bias=.6); m.add(tube([(.20*np.sin(t),.30,.20*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.012]*13,4),c,bias=b+1.)
    if v: m.add(ell((0,.60,0),(.135,.055,.135),nu=11,nv=6),'linen',bias=.9); m.add(tube([(.115*np.sin(t),.555,.115*np.cos(t)) for t in np.linspace(0,2*PI,11)],[.014]*11,4),'wicker',bias=.4)
    else: m.add(ell((-.10,.30,.17),(.06,.09,.03),nu=8,nv=5),c,bias=b+1.2)
def oil(m):                        # iron bands, a wick that burns at the mouth: this one one does not strike beside oneself
    m.add(skirt([(0,.15,.15),(.06,.20,.20),(.24,.235,.235),(.38,.19,.19),(.46,.10,.10),(.54,.095,.095),(.57,.12,.12)],14),'rust',bias=.2)
    for y,w in((.10,.215),(.33,.215)): m.add(tube([(w*np.sin(t),y,w*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.016]*13,4),'iron',bias=1.6)
    m.add(ell((0,.565,0),(.10,.012,.10),nu=9,nv=4),'ink'); m.add(tube([(0,.55,0),(.01,.62,0),(.0,.66,.01)],[.026,.022,.016],5),'char',bias=1.); m.add(tube([(0,.64,0),(.004,.71,0),(-.004,.79,0),(.0,.86,0)],[.022,.050,.032,.003],7),'fire',bias=1.8); m.add(tube([(.01,.65,.02),(.012,.72,.02),(.01,.77,.02)],[.014,.024,.002],5),'fire',bias=3.2)
    m.add(ell((.02,.30,.215),(.055,.07,.02),nu=8,nv=5),'fire',bias=-.6)
def sack(m,v=0):
    s=(1.,.88)[v]; l=(4,-13)[v]; m.add(ell((0,.27*s,0),(.255*s,.29*s,.215*s),(0,0,l),pw=2.6,nu=12,nv=9),'sack',bias=(-.7,-1.1)[v]); q=rz(l)@A((0,.55*s,0)); m.add(tube([q-(0,.06,0),q,q+(0,.10*s,0)],[.085*s,.045*s,.095*s],8),'sack',bias=-.1); m.add(tube([q+(.052*s*np.sin(t),0,.052*s*np.cos(t)) for t in np.linspace(0,2*PI,8)],[.014]*8,4),'wicker',bias=.2)
    m.add(ell((.08,.20,.19*s),(.09,.05,.03),nu=8,nv=5),'sack',bias=-1.7)
def barrel(m):
    n=13; r=np.random.default_rng(915); R=lambda y:.27+.065*np.sin(PI*y/.86)
    for i in range(n):
        a=2*PI*i/n; c,s=np.cos(a),np.sin(a); Y=[0,.43,.86]; V=[]; h=PI/n*.96
        for y in Y:
            for q in(-h,h): V.append((R(y)*np.sin(a+q)*1.02,y,R(y)*np.cos(a+q)*1.02))
        m.add((A(V),A([[0,1,3],[0,3,2],[2,3,5],[2,5,4]])),'wood',bias=float(r.choice((.0,.5,.9))),flat=True)
    m.add(skirt([(.02,.24,.24),(.43,.31,.31),(.84,.24,.24)],10),'ink',bias=1.)
    for y in(.10,.29,.57,.76): m.add(tube([((R(y)+.012)*np.sin(t),y,(R(y)+.012)*np.cos(t)) for t in np.linspace(0,2*PI,15)],[.019]*15,4),'iron',bias=1.5)
    m.add(ell((0,.835,0),(.262,.014,.262),nu=13,nv=4),'wood',bias=1.6); [m.add(box((0,.85,z),(.24,.004,.005)),'ink') for z in(-.08,.08)]
def stool(m): m.add(tube([(0,.40,0),(0,.46,0)],[.19,.20],10),'wood',bias=1.4); [m.add(tube([(.11*np.sin(a),.41,.11*np.cos(a)),(.19*np.sin(a),0,.19*np.cos(a))],[.030,.026],5),'wood',bias=.7) for a in(.4,2.5,4.6)]
def table(m):                      # bare boards, one bowl, one that has been turned over
    [m.add(box((0,.70,z),(.96,.030,.115),bev=.1),'wood',bias=b) for z,b in((-.25,.9),(0,1.3),(.25,.7))]; [m.add(tube([(x,.68,z),(x*1.06,0,z*1.15)],[.050,.042],5),'wood',bias=.4) for x in(-.76,.76) for z in(-.28,.28)]; m.add(box((0,.24,0),(.76,.028,.03)),'wood',bias=.4)
    m.add(tube([(-.34,.73,.06),(-.34,.77,.06)],[.07,.10],9),'bone',bias=.2); m.add(ell((.30,.765,-.08),(.10,.045,.10),nu=9,nv=5),'bone',bias=-.5); m.add(tube([(.62,.73,.12),(.62,.84,.12)],[.036,.030],6),'wax',bias=.2)
def fence(m,seed=0):               # a light hurdle: two rails, split pales
    r=np.random.default_rng(930+seed); L=.76
    for y in(.26,.62): plank(m,(-L,y+r.normal(0,.02),-.03),(L,y+r.normal(0,.03),-.03),.035,.022,.4,up=(0,0,1))
    for x in np.linspace(-L+.05,L-.05,8):
        if seed and abs(x-.33)<.1: continue
        h=r.uniform(.68,.92); t=r.normal(0,.03); m.add(slab([(-.052,0),(.052,0),(.046,h),(.0,h+.07),(-.046,h)],.016,(x,0,.0),(0,0,-t*60)),'wood',bias=float(r.choice((.6,1.,1.5))),flat=True)
def shrub(m,v=0):                  # twigs and a few leaves that have stayed
    r=np.random.default_rng(940+v); 
    for k in range(15): a=2*PI*k/15+r.normal(0,.2); q=r.uniform(.18,.40); h=r.uniform(.32,.78); P=[(0,0,0),(q*.45*np.sin(a),h*.55,q*.45*np.cos(a)),(q*np.sin(a),h,q*np.cos(a))]; m.add(tube(P,[.022,.015,.005],4),'bark',bias=r.uniform(.3,1.4))
    for k in range(30 if not v else 22): a=r.uniform(0,2*PI); q=.36*np.sqrt(r.random()); y=.22+.52*r.random()*(1-q); m.add(ell((q*np.sin(a),y,q*np.cos(a)),(.085,.040,.070),(r.uniform(-40,40),r.uniform(0,360),r.uniform(-40,40)),nu=6,nv=4),('moss','moss','mould')[k%3] if not v else ('mould','bark','must')[k%3],bias=r.uniform(-1.6,.0) if v else r.uniform(-.6,1.))
def candles(m):                    # three on an iron foot, lower than those the monks lit
    m.add(tube([(0,0,0),(0,.05,0),(0,.10,0),(0,.70,0),(0,.75,0)],[.18,.15,.035,.030,.15],9),'iron',bias=1.4)
    for x,z,h in((-.085,.03,.17),(.08,.03,.24),(0,-.07,.12)): m.add(tube([(x,.75,z),(x,.75+h,z)],[.036,.030],7),'wax',bias=.5); m.add(tube([(x,.755+h,z),(x+.003,.81+h,z),(x,.89+h,z)],[.012,.028,.002],6),'fire',bias=2.4)
def books(m):
    r=np.random.default_rng(955)
    for x,z,n in((-.12,-.05,6),(.17,.08,4),(-.02,.22,2)):
        y=0
        for k in range(n): h=r.uniform(.028,.05); c=('red','plumcloth','leather','capeb','blueblack','leather')[int(r.integers(6))]; e=(0,r.uniform(-25,25),0); m.add(box((x+r.normal(0,.015),y+h,z),(.155,h,.115),e,bev=.1),c,bias=r.uniform(.3,1.4)); m.add(box((x+.012,y+h,z+.006),(.148,h*.7,.115),e),'wax',bias=-.3); y+=2*h
def shelf(m):                      # a stand of books that belongs to no wall: tall enough to fall on somebody
    r=np.random.default_rng(960); [m.add(box((x,.68,0),(.035,.68,.20),bev=.1),'wood',bias=.8) for x in(-.70,.70)]; m.add(box((0,.68,-.17),(.68,.66,.02)),'wood',bias=-.8)
    for k,y in enumerate((.06,.48,.90,1.34)): m.add(box((0,y,0),(.70,.028,.20),bev=.12),'wood',bias=1.3)
    for y in(.09,.51,.93):
        x=-.64
        while x<.60:
            w=r.uniform(.028,.055); h=r.uniform(.12,.165)
            if r.random()<.86: m.add(box((x+w,y+h,.02),(w*.92,h,.13),(0,0,r.choice((0,0,0,9))),bev=.1),('red','leather','plumcloth','bronze','capeb','blueblack')[int(r.integers(6))],bias=float(r.uniform(-.1,1.3)))
            x+=2*w+.006
def stack(m):                      # crates and a keg on top of each other, a rope that no longer holds
    from kit import ry
    def at(f,c,a): 
        k=Model('k'); k.skinned=False; f(k); [m.V.append(v@ry(a).T+A(c)) for v in k.V]; m.N+=[n@ry(a).T for n in k.N]; m.U+=k.U; m.B+=k.B; m.W+=k.W; m.F+=[q+m.n for q in k.F]; m.n+=k.n
    at(lambda k:crate(k,0,1.02),(-.31,0,.02),4); at(lambda k:crate(k,1,1.),(.33,0,-.03),-6); at(lambda k:crate(k,0,.92),(-.02,.56,-.02),11); m.add(tube([(-.18,1.20,-.02),(-.10,1.20,-.02),(.10,1.20,-.02),(.18,1.20,-.02)],[.12,.16,.16,.12],10),'wood',bias=1.1); [m.add(tube([(x,1.20+.165*np.sin(t),-.02+.165*np.cos(t)) for t in np.linspace(0,2*PI,11)],[.014]*11,4),'iron',bias=1.6) for x in(-.09,.09)]
    m.add(tube([(-.36,.50,.31),(-.10,.62,.33),(.22,.54,.31),(.50,.34,.32)],[.018]*4,5),'wicker',bias=.8)
def hay(m):
    r=np.random.default_rng(970); m.add(ell((0,.35,0),(.58,.43,.48),nu=16,nv=9),'straw',bias=-4.2)
    for k in range(230): a=r.uniform(0,2*PI); b=r.uniform(.0,1.35); c=A([.62*np.cos(b)*np.sin(a),.36+.46*np.sin(b),.52*np.cos(b)*np.cos(a)]); d=A([np.sin(a)*.10+r.normal(0,.05),-.12+r.normal(0,.05),np.cos(a)*.10+r.normal(0,.05)]); m.add(tube([c-d*.4,c+d+(c-A([0,.36,0]))*.08],[.021,.008],3),'straw',bias=r.uniform(-3.2,-1.2))
def cart(m):                       # a hand cart: two wheels, a load of sacks under a net of rope
    m.add(box((0,.44,0),(.78,.030,.38),bev=.1),'wood',bias=.8); [m.add(box((0,.58,z),(.78,.11,.022),bev=.1),'wood',bias=b) for z,b in((.38,1.2),(-.38,.5))]; m.add(box((-.78,.58,0),(.022,.11,.38),bev=.1),'wood',bias=.8)
    for z in(.44,-.44):
        m.add(tube([(.05+.36*np.sin(t),.37+.36*np.cos(t),z) for t in np.linspace(0,2*PI,17)],[.032]*17,5),'wood',bias=.6); [m.add(tube([(.05,.37,z),(.05+.35*np.sin(t),.37+.35*np.cos(t),z)],[.020,.016],4),'wood',bias=1.2) for t in np.arange(0,2*PI,PI/3)]; m.add(ell((.05,.37,z),(.06,.06,.05),nu=8,nv=5),'iron',bias=1.4)
    [m.add(tube([(.72,.46,z),(1.18,.40,z*.8)],[.032,.026],5),'wood',bias=1.) for z in(.28,-.28)]
    for x,z,a,b in((-.45,.05,8,-.7),(.0,-.06,-10,-1.1),(.42,.08,20,-.8)): m.add(ell((x,.66,z),(.25,.17,.24),(0,a,0),pw=2.6,nu=11,nv=7),'sack',bias=b)
    m.add(tube([(-.70,.66,.36),(-.3,.86,.12),(.2,.84,-.02),(.70,.64,-.34)],[.015]*4,4),'wicker',bias=1.)
# --- what is left: flat on the ground, a few boards, a few shards
def wreck_wood(m,v=0):
    r=np.random.default_rng(980+v)
    for k in range(7): x,z,a=r.normal(0,.26),r.normal(0,.22),r.uniform(0,PI); q=r.uniform(.12,.27); d=A([np.cos(a)*q,0,np.sin(a)*q]); c=A([x,.025+.012*k,z]); plank(m,c-d,c+d+(0,r.uniform(0,.03),0),.050,.013,float(r.choice((.0,.5,1.1))))
    for k in range(4): m.add(slab([(-.05,-.02),(.07,0),(-.04,.025)],.010,(r.normal(0,.36),.015,r.normal(0,.30)),(90,r.uniform(0,360),0)),'wood',bias=1.4,flat=True)
def wreck_iron(m): wreck_wood(m,3); [m.add(tube([(x+.26*np.sin(t),.03+.02*np.cos(t),z+.22*np.cos(t)) for t in np.linspace(0,5.4,12)],[.014]*12,4),'iron',bias=1.4) for x,z in((-.10,.06),(.16,-.08))]
def wreck_clay(m):
    r=np.random.default_rng(990); m.add(skirt([(0,.13,.13),(.05,.17,.17),(.10,.195,.19)],9,(-150,90)),'must',bias=-.4)
    for k in range(9): a=r.uniform(0,2*PI); q=r.uniform(.12,.40); m.add(ell((q*np.sin(a),.018,q*np.cos(a)),(r.uniform(.04,.085),.012,r.uniform(.03,.06)),(r.uniform(-14,14),r.uniform(0,360),0),nu=5,nv=3),'must',bias=r.uniform(-.8,.9))
def wreck_oil(m):
    r=np.random.default_rng(995); m.add(ell((0,.004,0),(.62,.006,.48),nu=15,nv=3),'char',bias=-.6); [m.add(ell((r.normal(0,.3),.008,r.normal(0,.24)),(.18,.006,.13),nu=8,nv=3),'char',bias=.4) for _ in range(4)]
    for k in range(8): a=r.uniform(0,2*PI); q=r.uniform(.10,.42); m.add(ell((q*np.sin(a),.022,q*np.cos(a)),(r.uniform(.04,.08),.012,.045),(r.uniform(-14,14),r.uniform(0,360),0),nu=5,nv=3),'rust',bias=r.uniform(-.8,.6))
def wreck_sack(m):
    r=np.random.default_rng(1000); m.add(ell((.02,.045,0),(.30,.05,.22),(0,20,0),nu=11,nv=5),'sack',bias=-1.3); m.add(ell((-.16,.06,.05),(.13,.05,.10),(0,-30,8),nu=8,nv=5),'sack',bias=-.7); m.add(ell((.22,.018,.12),(.24,.022,.16),nu=10,nv=4),'wheat',bias=.6); [m.add(ell((r.normal(.25,.18),.012,r.normal(.14,.13)),(.03,.012,.025),nu=5,nv=3),'wheat',bias=1.2) for _ in range(8)]
def wreck_stone(m):
    r=np.random.default_rng(1005); [m.add(box((x,h,z),(w,h,d),(r.uniform(-9,9),r.uniform(0,180),r.uniform(-9,9)),bev=.25),'stone',bias=b) for x,z,w,h,d,b in((-.10,.05,.16,.07,.10,.4),(.18,-.04,.11,.055,.09,.9),(.05,.22,.08,.04,.06,.2),(-.28,-.10,.07,.04,.05,.7),(.34,.14,.05,.03,.04,.5))]; m.add(box((0,.05,-.08),(.20,.06,.075),(0,6,0),bev=.2),'stone',bias=-.3)
def wreck_straw(m):
    r=np.random.default_rng(1010); m.add(ell((0,.02,0),(.55,.035,.42),nu=13,nv=4),'straw',bias=-2.3)
    for k in range(55): a=r.uniform(0,2*PI); c=A([r.normal(0,.33),.03+.03*r.random(),r.normal(0,.26)]); d=A([np.sin(a),r.uniform(-.08,.12),np.cos(a)])*r.uniform(.07,.14); m.add(tube([c-d,c+d],[.013,.007],3),'straw',bias=r.uniform(-2.4,-.8))
def wreck_leaf(m):
    r=np.random.default_rng(1015); [m.add(tube([(0,0,0),(.05*np.sin(a),.10,.05*np.cos(a)),(.12*np.sin(a),.16,.12*np.cos(a))],[.022,.016,.012],4),'bark',bias=1.) for a in(.3,2.2,4.4)]
    for k in range(20): a=r.uniform(0,2*PI); m.add(ell((r.normal(0,.27),.014,r.normal(0,.22)),(.075,.012,.05),(0,r.uniform(0,360),0),nu=5,nv=3),('moss','must','bark')[k%3],bias=r.uniform(-.8,.7))
def wreck_wax(m): m.add(tube([(-.30,.05,.02),(.32,.04,.10)],[.030,.030],6),'iron',bias=1.4); m.add(tube([(.32,.0,.10),(.36,.09,.10)],[.15,.12],9),'iron',bias=1.); m.add(ell((-.30,.05,.02),(.05,.13,.13),nu=8,nv=5),'iron',bias=1.2); [m.add(tube([(x,.03,z),(x+.15,.03,z+q)],[.030,.027],6),'wax',bias=.3) for x,z,q in((-.44,.20,.05),(-.12,-.20,-.06),(.10,.24,.10))]
def wreck_books(m):
    r=np.random.default_rng(1020)
    for k in range(9): x,z=r.normal(0,.30),r.normal(0,.24); e=(0,r.uniform(0,180),r.uniform(-7,7)); c=('red','plumcloth','leather','capeb','blueblack')[k%5]; m.add(box((x,.03+.02*(k%3),z),(.14,.022,.105),e,bev=.1),c,bias=r.uniform(.2,1.2)); k%3==0 and m.add(box((x+.02,.058+.02*(k%3),z),(.125,.006,.095),e),'wax',bias=.2)
# --- bits that fly
def bit_plank(m): m.add(slab([(-.17,-.032),(.15,-.030),(.19,.004),(.13,.030),(-.15,.034),(-.20,.008)],.012),'wood',bias=1.,flat=True)
def bit_shard(m): m.add(slab([(-.07,-.03),(.05,-.05),(.08,.02),(.0,.065),(-.06,.03)],.014),'must',bias=.2,flat=True)
def bit_straw(m): [m.add(tube([(-.10,a*.02,a*.02),(.10,a*.05,-a*.03)],[.012,.006],3),'straw',bias=-1.+.4*a) for a in(-1,0,1)]
def bit_leaf(m): m.add(ell((0,0,0),(.07,.010,.045),nu=6,nv=3),'moss',bias=.3)
def bit_twig(m): m.add(tube([(-.13,0,0),(.0,.02,0),(.12,-.01,.02)],[.016,.013,.005],4),'bark',bias=1.)
def bit_rag(m): m.add(slab([(-.09,-.06),(.07,-.07),(.10,.03),(.0,.08),(-.08,.05)],.010),'sack',bias=-.6,flat=True)
def bit_wax(m): m.add(tube([(-.07,0,0),(.07,0,0)],[.030,.027],6),'wax',bias=.4)
def cracked(k):                    # the small stones of the graveyard, those that will not stand another winter: a crack from the shoulder to the foot, a corner gone
    def f(m):
        graveprops.grave_a(m,k); V=np.concatenate(m.V); top=V[:,1].max(); z=V[:,2].max()+.004; w=V[:,0].max()*.75
        for P in([(-.55*w,top*.86),(-.20*w,top*.72),(-.28*w,top*.58),(.18*w,top*.42),(.08*w,top*.28),(.36*w,top*.10)],[(-.24*w,top*.64),(.30*w,top*.74),(.62*w,top*.66)],[(.14*w,top*.40),(-.40*w,top*.30)]): m.add(tube([(x,y,z) for x,y in P],[.020]*len(P),4),'ink',bias=.4); m.add(tube([(x+.018,y-.012,z) for x,y in P],[.009]*len(P),3),'dust',bias=1.2)
        [m.add(box((x,.035,z+.10+q),(.055,.035,.045),(0,30*x*10,0),bev=.25),'stone',bias=.8) for x,q in((-.15,.02),(.02,.10),(.17,.0))]
    return f
P=dict(br_crate=crate,br_crate_b=lambda m:crate(m,1),br_jar=jar,br_jar_b=lambda m:jar(m,1),br_oil=oil,br_sack=sack,br_sack_b=lambda m:sack(m,1),br_barrel=barrel,br_stool=stool,br_table=table,br_fence=fence,br_fence_b=lambda m:fence(m,1),br_shrub=shrub,br_shrub_b=lambda m:shrub(m,1),br_candles=candles,br_books=books,br_shelf=shelf,br_stack=stack,br_hay=hay,br_cart=cart,
 br_wreck_wood=wreck_wood,br_wreck_wood_b=lambda m:wreck_wood(m,1),br_wreck_iron=wreck_iron,br_wreck_clay=wreck_clay,br_wreck_oil=wreck_oil,br_wreck_sack=wreck_sack,br_wreck_stone=wreck_stone,br_wreck_straw=wreck_straw,br_wreck_leaf=wreck_leaf,br_wreck_wax=wreck_wax,br_wreck_books=wreck_books,
 br_bit_plank=bit_plank,br_bit_shard=bit_shard,br_bit_straw=bit_straw,br_bit_leaf=bit_leaf,br_bit_twig=bit_twig,br_bit_rag=bit_rag,br_bit_wax=bit_wax,**{f'br_grave_s{k}':cracked(k) for k in range(4)})
if __name__=='__main__':
    for n,b in P.items():
        if len(sys.argv)<2 or sys.argv[1] in n: m=Model(n); m.skinned=False; b(m); m.save()
