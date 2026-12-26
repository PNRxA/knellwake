"""Things of the orchards, the root cellar and the mill brook. The orchards: warm, crooked, too ripe. The brook: cool, wet wood, everything a little tilted."""
import numpy as np
from kit import *
from figures import A,weapon
from beasts import stalks,band
from placeprops import ring,box,lay
from roadfolk import rope
from roadprops import bm,berries,twig,wash_line
PI=np.pi; RNG=np.random.default_rng
def apple(m,p,s=.058,r=None,ramp='apple'): r=r or RNG(3); m.add(ell(p,(s,s*.92,s),nu=8,nv=6),ramp,bias=r.uniform(-.3,1.2))
# ---------------------------------------------------------------- trees that have been pruned for a hundred years: short, bent, forked at the height of a chest
def apple_trunk(m,seed,lean):
    r=RNG(seed); f=A((lean*.30,1.02,.0)); m.add(tube([(0,-.05,0),(lean*.10,.35,.02),(lean*.05,.72,-.02),f],[.25,.17,.155,.17],10),'bark',bias=.8); [m.add(tube([(.36*np.sin(a),.0,.34*np.cos(a)),(.16*np.sin(a),.20,.15*np.cos(a))],[.05,.10],6),'bark',bias=.4) for a in (.3,1.6,2.9,4.4,5.4)]
    m.add(ell((lean*.05+.10,.62,.12),(.07,.09,.05)),'ink',bias=.6); m.add(ell((-.12,.48,.08),(.09,.13,.07)),'moss',bias=.8)
    for k,a in enumerate((.4,1.9,3.3,4.8)): d=A((np.sin(a),0,np.cos(a)*.8)); p=f+d*.34+(0,.34,0); q=p+d*.36+(0,.36+.10*(k%2),0); m.add(tube([f-(0,.05,0),(f+p)/2+(0,-.03,0),p,q],[.115,.095,.075,.030],7),'bark',bias=.6+.4*(k%2)); m.add(tube([p,p+d*.10+(.12*np.cos(a),.24,-.12*np.sin(a)),p+d*.05+(.24*np.cos(a),.50,-.22*np.sin(a))],[.045,.032,.010],5),'bark',bias=1.)
def apple_tree_a(m): apple_trunk(m,1900,1.)
def apple_tree_b(m): apple_trunk(m,1901,-1.); m.add(tube([(.55,-.02,.38),(.30,.72,.16)],[.040,.034],6),'wood',bias=1.6); m.add(tube([(.21,.70,.15),(.31,.80,.17),(.40,.70,.16)],[.030]*3,5),'wood',bias=1.6)      # a prop under the heaviest branch
def apple_tree_old(m):    # half dead, held up by three props; somebody could not bring himself to do it
    apple_trunk(m,1911,1.4); [m.add(tube([(x,-.02,z),(x*.45,.95,z*.45)],[.045,.036],6),'wood',bias=1.4) for x,z in ((.85,.30),(-.55,.55),(.40,-.60))]; m.add(tube([(.20,.90,.10),(.55,1.35,.10),(.78,1.85,.02),(1.05,2.10,-.06)],[.11,.08,.05,.010],7),'bark',bias=1.4); m.add(tube([(.60,1.50,.08),(.50,1.95,.16),(.62,2.30,.18)],[.045,.028,.006],5),'bark',bias=1.4); [m.add(ell(p,(.10,.05,.09)),'moss',bias=b) for p,b in (((.22,.82,.18),.6),((-.02,.40,.20),1.),((.5,1.33,.12),.2))]; [m.add(ell((.10,.25+.13*k,.20),(.09,.022,.06)),'must',bias=1.2) for k in range(3)]
def apple_broken(m):      # the wind has split it: one half stands, one lies there with its apples still on
    r=RNG(1912); m.add(tube([(0,-.05,0),(-.05,.35,.02),(-.12,.72,-.02),(-.24,1.15,-.05),(-.42,1.62,-.10)],[.25,.17,.13,.09,.012],9),'bark',bias=.7); m.add(tube([(.02,.62,.08),(.10,.70,.12),(.06,.82,.08)],[.09,.05,.006],6),'wood',bias=2.2); m.add(slab([(-.07,-.30),(.09,-.26),(.06,.20),(0,.42),(-.05,.16)],.03,(.03,.62,.11),e=(-8,14,-10)),'wood',bias=2.)
    m.add(tube([(.08,.52,.10),(.40,.40,.22),(.95,.20,.38),(1.55,.16,.50),(2.05,.22,.52)],[.12,.12,.09,.06,.012],8),'bark',bias=1.)
    for k in range(9): t=.25+.085*k; p=A((.1+1.9*t,.40-.28*min(1,t*1.5),.12+.42*t)); d=A((r.uniform(.1,.5),r.uniform(.05,.35),(1 if k%2 else -1)*r.uniform(.3,.7))); m.add(tube([p,p+d*.6+(0,.05,0),p+d],[.034,.022,.005],5),'bark',bias=.8); [m.add(ell(p+d*u+r.normal(0,.07,3)*(1,.4,1),(.13,.045,.10),(r.uniform(-20,20),r.uniform(0,180),r.uniform(-20,20)),nu=8,nv=5),'leafgold' if r.random()<.6 else 'must',bias=r.uniform(-.8,.8)) for u in (.5,.8,1.)]
    [apple(m,(r.uniform(.6,2.2),.055,r.uniform(-.2,1.)),.055,r) for _ in range(12)]
def picking_net(m):       # spread under a tree for what falls; the corners on pegs
    r=RNG(1913); P=[(-1.3,-.75),(1.25,-.85),(1.35,.80),(-1.2,.85)]; q=lambda u,v:(1-u)*(1-v)*A(P[0])+u*(1-v)*A(P[1])+u*v*A(P[2])+(1-u)*v*A(P[3]); h=lambda u,v:.02+.05*max(0,np.sin(u*7+v*3))*np.sin(v*5+1)**2
    for k in range(13): u=k/12; m.add(tube([(*q(u,v)[:1],h(u,v),q(u,v)[1]) for v in np.linspace(0,1,9)],[.010]*9,4),'sack',bias=.8); 
    for k in range(9): v=k/8; m.add(tube([(*q(u,v)[:1],h(u,v),q(u,v)[1]) for u in np.linspace(0,1,11)],[.010 if 0<k<8 else .020]*11,4),'sack',bias=.8 if 0<k<8 else 1.4)
    [m.add(tube([(x*1.05,-.02,z*1.05),(x*1.1,.20,z*1.1)],[.022,.028],5),'wood',bias=1.4) for x,z in P]; [apple(m,(r.normal(0,.45),.07,r.normal(0,.28)),.058,r) for _ in range(22)]
def apples_lie(m):        # where they fell
    r=RNG(1940)
    for i in range(15): a=r.uniform(0,2*PI); q=1.05*np.sqrt(r.random()); m.add(ell((q*np.cos(a),.050,q*np.sin(a)*.8),(.066,.060,.064),nu=8,nv=6),'apple' if r.random()<.6 else 'must' if r.random()<.5 else 'leafgold',bias=r.uniform(-.5,1.3))
def picker_ladder(m):     # narrow at the top, as those for trees are; a basket hangs from a rung
    P=lambda s,u:(s*(.30-.22*u),2.75*u,.42-.62*u); [bm(m,P(s,0),P(s,1),.034,1.5) for s in (1,-1)]; [bm(m,P(1,u),P(-1,u),.020,2.) for u in np.linspace(.10,.93,9)]; x,y,z=P(.6,.40); m.add(tube([(x,y-.05,z+.05),(x,y-.30,z+.07),(x,y-.36,z+.07)],[.15,.12,.06],11),'wicker',bias=.8); ring(m,(x,y-.05,z+.05),.15,.018,'wicker',1.6,15); r=RNG(1902); [apple(m,(x+r.uniform(-.09,.09),y-.03,z+.05+r.uniform(-.08,.08)),.050,r) for _ in range(7)]
def apple_heap(m):        # raked together and left; those at the bottom are brown
    r=RNG(1903); m.add(ell((0,.02,0),(.88,.46,.76),pw=1.8),'must',bias=-1.)
    for i in range(120): a=r.uniform(0,2*PI); q=.95*np.sqrt(r.random()); h=max(0,.52*(1-(q/.98)**1.6)); m.add(ell((q*np.cos(a),h+r.uniform(-.02,.04)+.03,q*np.sin(a)*.86),(.098,.088,.094),nu=7,nv=5),'must' if h<.13 and r.random()<.7 else 'leafgold' if r.random()<.18 else 'apple',bias=r.uniform(-.6,1.2))
    bm(m,(.55,.02,.62),(-.15,.95,-.35),.022,1.6); m.add(box((-.17,.98,-.38),(.26,.022,.022),(0,38,0)),'wood',bias=1.2); [m.add(box((-.17+.055*k*np.cos(.66),.90,-.38-.055*k*np.sin(.66)),(.010,.07,.010)),'wood',bias=1.8) for k in range(-4,5)]
def basket_stack(m):
    r=RNG(1904)
    for x,z,y,R in ((-.22,0,0,.26),(.26,.10,0,.25),(.02,.02,.36,.24)):
        [ring(m,(x,y+.05+.055*k,z),R*(.80+.035*k),.030,'wicker',.2+.7*(k%2),17) for k in range(6)]; m.add(tube([(x,y+.01,z),(x,y+.30,z)],[R*.76,R*.92],12),'wicker',bias=-.8); m.add(ell((x,y+.30,z),(R*.9,.05,R*.9)),'must',bias=-.6); [apple(m,(x+r.uniform(-.8,.8)*R*.8,y+.35+r.uniform(0,.05),z+r.uniform(-.8,.8)*R*.8),.055,r,'apple' if r.random()<.75 else 'leafgold') for _ in range(13)]
def bee_skeps(m):         # a bench, four hives of straw rope like loaves, one of them has fallen silent
    m.add(box((0,.42,0),(.88,.030,.24),bev=.1),'wood',bias=.8); [bm(m,(x,-.02,z),(x*.96,.42,z*.8),.040,.6) for x in (-.74,.74) for z in (-.17,.17)]; bm(m,(-.92,.0,-.25),(-.92,1.32,-.22),.035,1.); bm(m,(.92,.0,-.25),(.92,1.32,-.22),.035,1.); m.add(box((0,1.34,-.12),(1.05,.025,.30),(14,0,0)),'wood',bias=1.4)
    for i,x in enumerate((-.63,-.21,.21,.63)): [ring(m,(x,.48+.062*k,0),.185*np.sqrt(max(.05,1-(k/6.6)**2.4)),.040,'straw' if i!=2 else 'must',(.3+.6*(k%2))-(1.2 if i==2 else 0),15) for k in range(7)]; m.add(ell((x,.62,0),(.15,.26,.15)),'straw' if i!=2 else 'must',bias=-.8); m.add(ell((x,.505,.205),(.042,.030,.014)),'ink'); m.add(tube([(x,.90,0),(x,.97,.01)],[.030,.012],6),'straw',bias=1.2)
    r=RNG(1905); [m.add(ell((r.uniform(-.8,.8),r.uniform(.55,1.2),r.uniform(.18,.34)),(.016,.012,.012),nu=6,nv=4),'gold' if k%2 else 'ink',bias=1.2) for k in range(16)]
def wheelbarrow(m):
    m.add(slab([(-.46,.0),(.40,-.05),(.56,.28),(-.52,.24)],.27,(.0,.36,0),bevel=.04),'wood',bias=.6,flat=True); [m.add(box((0,.50+.07*k,.285),(.48,.026,.012),(0,0,2)),'wood',bias=1.6) for k in range(2)]; [bm(m,(-1.0,.50,q*.27),(.62,.26,q*.12),.028,1.6) for q in (1,-1)]; [bm(m,(-.34,.36,q*.24),(-.40,.0,q*.27),.026,.8) for q in (1,-1)]; k=Model('k'); ring(k,(0,0,0),.21,.035,'wood',1.2,17); [k.add(tube([(-.2*np.sin(a),0,-.2*np.cos(a)),(.2*np.sin(a),0,.2*np.cos(a))],[.018]*2,5),'wood',bias=1.) for a in (0,PI/3,2*PI/3)]; lay(m,k,rx(90),(.68,.22,0),floor=-9)
    r=RNG(1906); [apple(m,(r.uniform(-.38,.42),.62+r.uniform(-.02,.07),r.uniform(-.2,.2)),.062,r,'apple' if r.random()<.7 else 'moss') for _ in range(34)]
def smudge_pot(m):        # an iron pot full of wet straw that glows: its smoke keeps the wasps off
    m.add(tube([(0,.0,0),(0,.05,0),(0,.20,0),(0,.36,0),(0,.42,0)],[.14,.20,.255,.225,.24],13),'iron',bias=.6); m.add(ell((0,.40,0),(.20,.07,.20)),'char',bias=.4); [m.add(ell((.09*np.sin(a),.44,.09*np.cos(a)),(.05,.028,.045),nu=7,nv=5),'ember',bias=.6) for a in (.4,2.2,4.1)]; stalks(m,(0,.36,0),.08,.24,.05,.18,11,seed=61,ramp='must',th=.014); m.add(tube([(.23*np.cos(t),.42+.30*np.sin(t),0) for t in np.linspace(.1,PI-.1,11)],[.012]*11,4),'iron',bias=1.6); [m.add(tube([(.17*np.sin(a),.06,.17*np.cos(a)),(.23*np.sin(a),-.02,.23*np.cos(a))],[.030,.022],5),'iron',bias=1.) for a in (.5,2.6,4.7)]
def cellar_mound(m):      # a hill with a door: turf, two stone cheeks, planks, a lantern over the lintel
    m.add(ell((0,.0,-.5),(1.85,1.42,1.32),pw=2.1,nu=26,nv=16),'grass',bias=-.6); r=RNG(1907); top=lambda x,z:1.42*np.sqrt(max(.0,1-(x/1.85)**2-((z+.5)/1.32)**2)); f=lambda q0:(lambda a,h:(1.85*np.sqrt(1-h*h)*np.cos(a),-.5+1.32*np.sqrt(1-h*h)*np.sin(a)))(r.uniform(0,2*PI),r.uniform(.06,1-q0*.6))
    for i in range(80): x,z=f(0); m.add(ell((x,top(x,z)-.02,z),(r.uniform(.12,.30),r.uniform(.07,.14),r.uniform(.10,.20)),nu=9,nv=6),'grass' if i%5 else 'must',bias=r.uniform(-1.,1.4))      # turf in sods, no two of one green
    for i in range(60):
        x,z=f(0); y=top(x,z)
        for _ in range(6): u,v=r.normal(0,.07,2); H=r.uniform(.14,.30); m.add(tube([(x+u,y-.03,z+v),(x+u*1.6,y+H*.6,z+v+.02),(x+u*2.6+.05,y+H,z+v+.03)],[.018,.014,.003],4),'grass' if i%3 else 'stubble',bias=r.uniform(-.2,1.8))
    for i in range(9): x,z=f(.5); m.add(cube((x,top(x,z)-.02,z),(r.uniform(.07,.15),.07,r.uniform(.06,.11)),(0,r.uniform(0,90),0),bev=.3),'wall',bias=r.uniform(0,1.4))
    [m.add(ell((x,top(x,z)+.05,z),(.030,.025,.030),nu=7,nv=5),'wax' if k%2 else 'heather',bias=1.) for k in range(12) for x,z in [f(.1)]]
    for q in (1,-1): [m.add(box((q*(.66+.02*(j%2)),.14+.25*j,.92-.04*j),(.17,.12,.26),(0,q*(3-j*2),0),bev=.14),'wall',bias=r.uniform(-.2,1.2)) for j in range(5)]
    m.add(box((0,1.40,.86),(.86,.11,.24),bev=.12),'wall',bias=1.); m.add(box((0,.66,.80),(.50,.66,.05)),'ink'); [m.add(box((-.36+.18*k,.64,.86),(.082,.62,.025),bev=.1),'wood',bias=(.6,1.2,.9,1.4,.7)[k]) for k in range(5)]; [m.add(box((0,y,.892),(.44,.040,.012)),'iron',bias=1.2) for y in (.30,1.0)]; ring(m,(.26,.64,.91),.05,.012,'iron',1.8,11); m.add(tube([(0,1.50,1.08),(0,1.38,1.18)],[.016]*2,5),'iron',bias=1.4); m.add(box((0,1.26,1.18),(.055,.075,.055)),'fire',bias=1.2); m.add(tube([(0,1.33,1.18),(0,1.40,1.18)],[.08,.01],6),'iron',bias=1.2)
    [m.add(ell((q*.95,.10,1.02),(.20,.13,.16)),'moss',bias=.8) for q in (1,-1)]
def needle(m): m.add(tube([(0,.04,-.26),(0,.045,.10),(0,.04,.26)],[.016,.018,.003],6),'steel',bias=1.6); ring(m,(0,.045,-.28),.035,.010,'steel',1.8,11); m.add(tube([(0,.045,-.30),(.10,.02,-.22),(.02,.015,-.05),(.16,.015,.08)],[.010]*4,4),'red',bias=.8)
# ---------------------------------------------------------------- the root cellar
def root_shelf(m):        # 2.4 m; turnips in sand, jars in rows, a string of onions
    r=RNG(1910); [bm(m,(x,0,z),(x,1.42,z),.040,.6) for x in (-1.18,1.18) for z in (-.24,.24)]
    for j,y in enumerate((.20,.68,1.14)):
        m.add(box((0,y,0),(1.22,.030,.28),bev=.1),'wood',bias=.8+.2*j)
        if j==0: [m.add(ell((-1.05+.175*k,y+.12,r.uniform(-.1,.12)),(.085,.080,.082)),'wax' if k%3 else 'plumcloth',bias=r.uniform(-.2,1.)) for k in range(13)]; [m.add(tube([(-1.05+.175*k,y+.19,.0),(-1.03+.175*k,y+.27,.02)],[.022,.004],4),'moss',bias=1.) for k in range(13)]
        if j==1:
            for k in range(9): x=-1.02+.255*k; c=['glassb','apple','leafgold','glassb','red','moss','leafgold','apple','glassb'][k]; m.add(tube([(x,y+.03,.05),(x,y+.20,.05),(x,y+.25,.05)],[.080,.080,.055],9),c,bias=.6); m.add(ell((x,y+.27,.05),(.062,.022,.062)),'sack',bias=1.4)
        if j==2: [m.add(ell((-1.0+.22*k,y+.10,r.uniform(-.08,.08)),(.10,.09,.095)),'orange' if k%4==1 else 'must' if k%2 else 'leafgold',bias=r.uniform(-.2,.9)) for k in range(10)]
    [m.add(ell((1.24+.03*(k%2),1.30-.10*k,.27),(.050,.048,.048)),'wicker',bias=.4+.5*(k%2)) for k in range(7)]
def straw_bin(m): [m.add(box((0,.12+.17*j,q*.40),(.56,.072,.020)),'wood',bias=.6+.4*(j%2)) for j in range(4) for q in (1,-1)]; [m.add(box((q*.56,.12+.17*j,0),(.020,.072,.40)),'wood',bias=.5+.4*(j%2)) for j in range(4) for q in (1,-1)]; m.add(ell((0,.62,0),(.52,.16,.36)),'straw',bias=-.4); stalks(m,(0,.50,0),.20,.62,.16,.10,34,seed=62,ramp='straw',th=.016,sq=.75,bias=.4); [m.add(ell((x,.76,z),(.075,.070,.075)),'apple',bias=.6) for x,z in ((-.2,.1),(.05,.2),(.25,-.05))]
# ---------------------------------------------------------------- the brook
def millstone(m): k=Model('k'); k.add(tube([(0,-.11,0),(0,.11,0)],[.66,.66],26),'wall',bias=.8); k.add(tube([(0,.112,0),(0,.114,0)],[.13,.13],12),'ink'); [k.add(tube([(.16*np.sin(a),.118,.16*np.cos(a)),(.60*np.sin(a+.3),.118,.60*np.cos(a+.3))],[.014,.018],4),'ink',bias=1.4) for a in np.arange(0,6.2,PI/6)]; lay(m,k,rx(70),(0,.64,.0),floor=-9); m.add(ell((.35,.06,.16),(.22,.10,.16)),'wall',bias=.4); m.add(ell((-.45,.10,.05),(.24,.16,.16)),'moss',bias=.6)
def sluice(m):            # a frame, a board with teeth, a hand wheel one can turn
    [bm(m,(x,-.05,0),(x,1.55,0),.070,.8) for x in (-.46,.46)]; m.add(box((0,1.55,0),(.60,.070,.085),bev=.1),'wood',bias=1.4); m.add(box((0,.40,-.02),(.40,.46,.035),bev=.04),'wood',bias=.2); [m.add(box((0,.15+.22*k,.02),(.40,.012,.006)),'ink') for k in range(4)]; m.add(box((0,1.15,.0),(.045,.50,.030)),'iron',bias=.8); [m.add(box((.055,.80+.10*k,.0),(.022,.022,.028)),'iron',bias=1.6) for k in range(8)]
    k=Model('k'); ring(k,(0,0,0),.27,.026,'red',.6,21); [k.add(tube([(0,0,0),(.27*np.sin(a),0,.27*np.cos(a))],[.018]*2,5),'iron',bias=1.4) for a in np.arange(0,6.2,PI/3)]; [k.add(ell((.27*np.sin(a),0,.27*np.cos(a)),(.040,.040,.040)),'wood',bias=1.8) for a in np.arange(0,6.2,PI/3)]; k.add(ell((0,.02,0),(.05,.05,.05)),'iron',bias=2.); lay(m,k,rx(90),(0,1.16,.20),floor=-9); m.add(tube([(0,1.16,0),(0,1.16,.2)],[.030]*2,6),'iron',bias=1.)
def bridge_post(m): bm(m,(0,-.05,0),(0,1.02,0),.095,.7); m.add(ell((0,1.03,0),(.105,.05,.105)),'wood',bias=1.6); rope(m,[(-.12,.80,.0),(0,.76,.12),(.12,.80,0),(0,.84,-.12),(-.12,.80,0)],.030,'sack',b=.8,k=9); m.add(ell((.04,.05,.07),(.13,.06,.10)),'moss',bias=.6)
def punt(m):              # drawn up on the bank, a pole across it, a cushion somebody has forgotten
    m.add(slab([(-1.50,.30),(-1.16,.02),(1.16,.02),(1.50,.30),(1.42,.34),(-1.42,.34)],.40,(0,.0,0),bevel=.04),'wood',bias=.0,flat=True); m.add(box((0,.33,0),(1.28,.012,.33)),'ink',bias=1.); [m.add(box((0,.345,q*.38),(1.44,.030,.030)),'wood',bias=1.8) for q in (1,-1)]; [m.add(box((x,.345,0),(.09,.024,.37)),'wood',bias=1.4) for x in (-.62,.55)]; [m.add(box((q*1.36,.345,0),(.15,.024,.38)),'wood',bias=1.6) for q in (1,-1)]; bm(m,(-1.7,.42,-.22),(1.5,.40,.26),.022,1.8); m.add(box((.55,.40,.0),(.15,.045,.17),(0,12,0),bev=.4),'red',bias=.2); rope(m,[(1.4,.33,.0),(1.75,.10,.12),(2.0,.03,.02)],.026,'sack',b=.8)
def eel_basket(m):
    k=Model('k'); [ring(k,(0,-.55+.10*j,0),.10+.13*np.sin(PI*(j+1.4)/13),.022,'wicker',.2+.7*(j%2),13) for j in range(12)]; [k.add(tube([(.11*np.sin(a),-.56,.11*np.cos(a)),(.235*np.sin(a),0,.235*np.cos(a)),(.09*np.sin(a),.58,.09*np.cos(a))],[.012]*3,4),'wicker',bias=1.2) for a in np.arange(0,6.2,PI/5)]; k.add(tube([(0,-.50,0),(0,.50,0)],[.12,.10],9),'ink',bias=.6); lay(m,k,rz(82),(0,.22,0),floor=-9); m.add(tube([(.52,.14,.08),(.66,.05,.16),(.60,.02,.30),(.74,.02,.40)],[.026,.030,.026,.008],7),'rook',bias=.8); m.add(ell((.74,.02,.40),(.02,.012,.02)),'rook',bias=1.6)
def jug_heap(m):          # empty, all of them
    for x,z,y,t,l,c in ((-.32,.0,0,0,0,'bronze'),(.02,-.10,0,30,0,'must'),(.34,.06,0,0,86,'bronze'),(-.10,.30,0,40,88,'leather'),(.18,.34,0,-20,0,'bronze'),(-.44,.32,0,70,84,'must')):
        k=Model('k'); k.add(tube([(0,0,0),(0,.06,0),(0,.20,0),(0,.31,0),(0,.38,0),(0,.42,0)],[.10,.145,.150,.075,.055,.070],11),c,bias=1.); k.add(tube([(.06,.38,0),(.17,.34,0),(.14,.20,0)],[.018]*3,5),c,bias=1.4); k.add(tube([(0,.421,0),(0,.423,0)],[.05,.05],8),'ink'); lay(m,k,ry(t)@rz(l),(x,.15 if l else 0,z),floor=-9)
    m.add(ell((.52,.008,.18),(.20,.006,.12)),'must',bias=-1.2)
def washing_stone(m): m.add(box((0,.24,0),(.50,.22,.32),(8,4,0),bev=.22),'wall',bias=1.); [m.add(box((0,.462+.0*k,-.18+.09*k),(.40,.008,.012),(8,4,0)),'wall',bias=-.6) for k in range(5)]; m.add(tube([(-.22,.49,.05),(.02,.52,.10),(.24,.47,.02)],[.07,.085,.06],8,flat=.6),'wax',bias=.6); m.add(box((.40,.52,-.12),(.055,.030,.035),(0,20,0),bev=.3),'leafgold',bias=1.2); m.add(tube([(.55,.03,.38),(.72,.30,.30)],[.035,.028],6),'wood',bias=1.6); m.add(ell((-.42,.05,.26),(.16,.07,.12)),'moss',bias=.8)
def reeds(m):
    r=RNG(1920)
    for i in range(26): x,z=r.normal(0,.28),r.normal(0,.16); h=r.uniform(.34,.60); l=r.normal(0,.07); m.add(tube([(x,0,z),(x+l*.4,h*.6,z),(x+l*1.5,h,z+.02)],[.014,.018,.003],4,flat=.4),'moss' if i%3 else 'stubble',bias=r.uniform(-.2,1.4))
    for i in range(5): x,z=r.normal(0,.22),r.normal(0,.12); m.add(tube([(x,0,z),(x,.46,z)],[.008,.008],4),'moss',bias=1.); m.add(tube([(x,.44,z),(x,.50,z),(x,.58,z)],[.020,.028,.018],6),'must',bias=.2)
def lilies(m):            # flat leaves with a cut in them, two flowers
    r=RNG(1921)
    for x,z,R in ((-.5,.0,.20),(-.05,.12,.24),(.40,-.06,.18),(.16,-.26,.15),(-.28,-.24,.14),(.66,.20,.13)): a0=r.uniform(0,6); P=[(x+R*np.sin(a0+a),.012,z+R*.9*np.cos(a0+a)) for a in np.linspace(.22,2*PI-.22,17)]; V=[(x,.014,z)]+P; F=[t for i in range(1,17) for t in ([0,i,i+1],[0,i+1,i])]; m.add((A(V),A(F)),'moss',bias=r.uniform(.4,1.6)); m.add(tube([(x,.018,z),(x+R*.8*np.sin(a0+PI),.018,z+R*.7*np.cos(a0+PI))],[.008,.004],4),'grass',bias=2.)
    for x,z in ((-.05,.12),(.42,-.06)): [m.add(tube([(x,.03,z),(x+.07*np.sin(a),.07,z+.06*np.cos(a)),(x+.10*np.sin(a),.11,z+.09*np.cos(a))],[.012,.030,.004],5,flat=.5),'wax',bias=1.2) for a in np.arange(0,6.2,.8)]; m.add(ell((x,.07,z),(.028,.024,.028)),'gold',bias=1.)
def boulder(m,seed):      # grown out of the ground, split by frost, moss on top
    r=RNG(seed)
    for x,z,w,h,d,b in ((0,0,.78,1.15,.60,.5),(.66,.26,.46,.66,.42,1.2),(-.62,.22,.50,.82,.44,.0),(.18,.50,.36,.40,.30,.9)):
        V,F=ell((0,0,0),(w,h*.62,d),(0,0,0),pw=2.5,nu=13,nv=9); V=np.array(V); k=r.normal(0,1,(3,3))*3.1; V*=(1+.10*np.sin(V@k[0]+1)+.07*np.sin(V@k[1]*1.7))[:,None]; V=V@rot((r.uniform(-14,14),r.uniform(0,180),r.uniform(-14,14))).T+A((x,h*.30,z)); m.add((V,F),'wall',bias=b,flat=True)
        m.add(ell((x-.04,h*.84,z-.02),(w*.52,.09,d*.50)),'moss',bias=r.uniform(.2,1.2)); [m.add(ell((x+r.uniform(-.6,.6)*w,h*r.uniform(.25,.7),z+d*.86),(.09,.05,.03)),'moss',bias=.4) for _ in range(2)]
    stalks(m,(0,0,.3),.60,.80,.0,.26,20,seed=seed,ramp='grass',th=.014,sq=.7)
def boulder_a(m): boulder(m,1950)
def boulder_b(m): boulder(m,1951)
def flour_sack(m): m.add(ell((0,.18,0),(.22,.20,.17),pw=2.8),'sack',bias=1.4); m.add(tube([(0,.34,0),(.02,.41,0),(.03,.47,0)],[.085,.042,.085],8),'sack',bias=2.); band(m,(.02,.40,0),.046,'red',.012)
# ---------------------------------------------------------------- the mill: a house of boards on stone, a loft door with a hoist, and the wheel
def mill_wall(m,v=0):
    r=RNG(1930+v); [m.add(box((-1.0+.38*i+(.14 if j%2 else 0)-.05,.14+.24*j,0),(.18,.112,.10),bev=.16),'wall',bias=r.uniform(-.4,1.)) for j in range(4) for i in range(6)]; m.add(box((0,.48,-.08),(1.125,.48,.04)),'ink'); m.add(box((0,1.0,.02),(1.125,.050,.12),bev=.1),'wood',bias=1.2); [m.add(box((-1.02+.205*i,1.86,.0),(.095,.84,.035),bev=.06),'wood',bias=r.choice((-.2,.2,.6))) for i in range(11)]; [m.add(box((x,1.86,.045),(.060,.86,.030)),'wood',bias=1.) for x in (-1.10,1.10)]; m.add(box((0,2.70,.04),(1.125,.060,.09),bev=.1),'wood',bias=1.4)
    if v==1: m.add(box((0,1.86,.045),(.36,.38,.02)),'fire',bias=-.4); [m.add(box((x,1.86,.065),(.020,.38,.015)),'wood',bias=1.6) for x in (-.36,0,.36)]; [m.add(box((0,y,.065),(.38,.020,.015)),'wood',bias=1.6) for y in (1.48,1.86,2.24)]; m.add(box((0,1.44,.10),(.44,.030,.09)),'wood',bias=1.8)
    if v==2: m.add(box((0,.98,.05),(.62,.98,.05)),'ink'); [m.add(box((-.40+.20*k,.96,.10),(.092,.94,.025),bev=.08),'wood',bias=(.8,1.4,1.,1.6,.9)[k]) for k in range(5)]; [m.add(box((0,y,.135),(.50,.040,.012)),'iron',bias=1.2) for y in (.4,1.5)]; bm(m,(0,2.52,.0),(0,2.62,.62),.050,1.6); m.add(tube([(0,2.60,.58),(0,2.10,.58)],[.010]*2,4),'sack',bias=1.4); m.add(ell((0,1.98,.58),(.13,.14,.11),pw=2.6),'sack',bias=1.4)
def mill_wall_b(m): mill_wall(m,1)
def mill_door(m): mill_wall(m,2)
def mill_side(m): m.add(box((0,.50,0),(.12,.50,1.125),bev=.04),'wall',bias=.0); [m.add(box((.0,.13+.25*j,-.95+.38*i+.1*(j%2)),(.14,.105,.17),bev=.2),'wall',bias=.8*((i+j)%2)) for j in range(4) for i in range(6)]; m.add(box((0,1.0,0),(.15,.05,1.125),bev=.1),'wood',bias=1.4)
def mill_wheel(m):        # 3.4 m across; its axle lies along x, origin in the hub
    for x in (-.42,.42):
        k=Model('k'); ring(k,(0,0,0),1.52,.065,'wood',.6,33); ring(k,(0,0,0),1.18,.045,'wood',.2,29); [k.add(tube([(0,0,0),(1.52*np.sin(a),0,1.52*np.cos(a))],[.055,.050],5),'wood',bias=1.) for a in np.arange(0,6.2,PI/4)]; lay(m,k,rz(90),(x,0,0),floor=-9)
    for a in np.arange(0,6.2,PI/8): c,s=np.cos(a),np.sin(a); m.add(box((0,1.50*c,1.50*s),(.45,.030,.23),(np.degrees(a),0,0)),'wood' if int(a*8/PI+.1)%3 else 'moss',bias=.8+.6*(int(a*8/PI+.1)%2))
    m.add(tube([(-.85,0,0),(.85,0,0)],[.10,.10],9),'wood',bias=.4); [m.add(tube([(x-.03,0,0),(x+.03,0,0)],[.17,.17],11),'iron',bias=1.2) for x in (-.42,.42)]
def mill_stand(m): [bm(m,(x,-.05,z),(x,1.30,z*.25),.080,.6) for x in (-.72,.72) for z in (-.55,.55)]; [m.add(box((x,1.28,0),(.10,.08,.28),bev=.1),'wood',bias=1.4) for x in (-.72,.72)]
if __name__=='__main__':
    P={k:v for k,v in globals().items() if callable(v) and k in 'apple_tree_a apple_tree_b apple_tree_old apple_broken picking_net picker_ladder apple_heap basket_stack bee_skeps wheelbarrow smudge_pot cellar_mound needle root_shelf straw_bin millstone sluice bridge_post punt eel_basket jug_heap washing_stone reeds lilies flour_sack mill_wall mill_wall_b mill_door mill_side mill_wheel mill_stand boulder_a boulder_b apples_lie'.split()}
    for n,b in P.items(): weapon(n,b)
