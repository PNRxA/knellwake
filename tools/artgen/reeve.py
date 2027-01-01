"""Rowanfall when it is a village: the Reeve with his scales, and the things of the green. The Reeve is a coat that has kept the accounts for too long: no head,
only a beam and two pans, and everything he has ever taken lies in them."""
import numpy as np
from kit import *
from figures import A,weapon
from beasts import stalks,band
from placeprops import ring,lay
from roadfolk import rope
from roadprops import bm,berries,twig
PI=np.pi; RNG=np.random.default_rng; COAT='char'
def coin(m,p,r=None,s=.055): r=r or RNG(5); k=Model('k'); k.add(tube([(0,-.010,0),(0,.010,0)],[s,s],9),'gold',bias=r.uniform(-.2,1.4)); lay(m,k,rx(r.uniform(-40,40))@rz(r.uniform(-40,40)),p,floor=-9)
# origin of the coat at the hips, 1.10 above the floor; the collar is 0.92 above that
def rv_coat(m):           # long, black, stiff as a board, buttoned to the top; brass on the seams
    V=[(-1.02,.46,.38),(-.62,.38,.32),(-.20,.29,.245),(.0,.265,.225),(.30,.31,.24),(.60,.35,.24),(.78,.27,.19),(.88,.13,.125)]; m.add(tube([(0,y,0) for y,_,_ in V],[w for _,w,_ in V],16,flat=.80),COAT,bias=.2)
    for a in np.arange(.25,6.3,.55): m.add(tube([(.270*np.sin(a),-.05,.215*np.cos(a)),(.385*np.sin(a),-.62,.305*np.cos(a)),(.475*np.sin(a),-1.06,.375*np.cos(a))],[.014,.030,.016],5),COAT,bias=1.3 if int(a*5)%2 else .7)
    [m.add(ell((0,-.02+.115*k,.225+.028*min(k,4)-.02*max(0,k-5)),(.026,.026,.016)),'gold',bias=1.2) for k in range(8)]; [m.add(tube([(q*.05,.80,.17),(q*.10,.40,.255),(q*.09,-.05,.235),(q*.16,-.62,.315),(q*.19,-1.02,.37)],[.012]*5,5),'gold',bias=-.4) for q in (1,-1)]
    [m.add(ell((q*.33,.72,0),(.135,.090,.140)),COAT,bias=1.) for q in (1,-1)]; [m.add(tube([(q*.44+.02*np.sin(t),.70,.13*np.cos(t)) for t in np.linspace(-1.4,1.4,7)],[.018]*7,5),'gold',bias=.6) for q in (1,-1)]
    m.add(tube([(0,.84,0),(0,.93,.0),(0,1.02,-.01)],[.150,.165,.190],14,flat=.86),COAT,bias=1.2); m.add(tube([(0,.99,0),(0,1.0,0)],[.150,.150],14),'ink'); m.add(tube([(.185*np.sin(t),1.02,.160*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.014]*19,5),'gold',bias=.6)
    m.add(tube([(.275*np.sin(t),.0,.225*np.cos(t)) for t in np.linspace(0,2*PI,21)],[.034]*21,6),'leather',bias=1.); m.add(box((0,.0,.235),(.055,.050,.018)),'gold',bias=1.4)
    for k in range(7): m.add(tube([(.20+.012*k+.022*np.cos(t),-.05-.055*k+.028*np.sin(t),.19+.012*k) for t in np.linspace(0,2*PI,9)],[.008]*9,4),'iron',bias=1.6)
    m.add(box((.33,-.56,.26),(.145,.19,.055),(8,18,-6),bev=.06),'leather',bias=.6); m.add(box((.335,-.56,.262),(.150,.17,.040),(8,18,-6)),'wax',bias=.4); [m.add(box((.33+q*.12,-.56+p*.165,.318),(.026,.026,.010),(8,18,-6)),'gold',bias=.8) for q in (1,-1) for p in (1,-1)]      # the ledger
def rv_leg(m): m.add(tube([(0,.05,0),(0,-.45,.02),(0,-.95,0)],[.115,.090,.075],8),'char',bias=-.4); m.add(ell((0,-1.02,.07),(.085,.070,.175)),'leather',bias=.2); m.add(box((0,-.99,.17),(.055,.035,.020)),'gold',bias=1.)
def rv_arm_u(m): m.add(tube([(0,.04,0),(0,-.22,0),(0,-.46,0)],[.110,.095,.085],9),COAT,bias=.6)
def rv_arm_l(m): m.add(tube([(0,.02,0),(0,-.24,0),(0,-.40,0)],[.085,.090,.125],9),COAT,bias=.9); m.add(tube([(.128*np.sin(t),-.395,.128*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.018]*13,5),'gold',bias=.6); m.add(ell((0,-.49,.01),(.050,.085,.055)),'wax',bias=.2); [m.add(tube([(x,-.54,.02),(x*1.3,-.63,.045),(x*1.2,-.70,.03)],[.016,.013,.006],5),'wax',bias=.6) for x in (-.034,-.011,.012,.035)]
def rv_rod(m):            # taller than a man, brass at both ends; along -y, origin in the hand
    m.add(tube([(0,.95,0),(0,-1.15,0)],[.026,.026],8),'wood',bias=.0); [m.add(tube([(0,y-.10,0),(0,y,0),(0,y+.10,0)],[.034,.046,.034],9),'gold',bias=.9) for y in (.95,-1.15)]; [m.add(tube([(0,y,0),(0,y+.02,0)],[.034,.034],8),'gold',bias=.4) for y in (.5,.0,-.5)]; m.add(ell((0,-1.31,0),(.065,.075,.065)),'gold',bias=1.4); m.add(ell((0,1.10,0),(.050,.060,.050)),'gold',bias=1.4)
def rv_post(m): m.add(tube([(0,-.20,0),(0,.10,0),(0,.40,0),(0,.52,0)],[.060,.034,.028,.040],9),'gold',bias=.5); m.add(ell((0,.04,0),(.070,.040,.070)),'gold',bias=1.2); m.add(tube([(0,.52,0),(.0,.66,0),(.0,.76,0)],[.030,.055,.004],8),'gold',bias=1.4)
def rv_beam(m):           # 1.3 m from pan to pan, balances on the post
    m.add(tube([(-.66,-.03,0),(-.34,.05,0),(0,.03,0),(.34,.05,0),(.66,-.03,0)],[.020,.034,.052,.034,.020],8),'gold',bias=.8); [m.add(tube([(q*.66+.035*np.cos(t),-.05+.035*np.sin(t),0) for t in np.linspace(0,2*PI,11)],[.010]*11,4),'iron',bias=1.4) for q in (1,-1)]; m.add(tube([(0,.0,.05),(0,-.18,.06),(0,-.30,.05)],[.014,.020,.003],6),'red',bias=.8)      # the tongue
    [m.add(ell((q*.052,.045,.058),(.030,.030,.012)),'ink') for q in (1,-1)]; [m.add(ell((q*.052,.045,.069),(.013,.013,.006)),'fire',bias=1.) for q in (1,-1)]      # two holes in the brass, and one feels looked at
def rv_pan(m):            # origin at the hook; the dish hangs 0.62 below
    [m.add(tube([(0,0,0),(.25*np.sin(a),-.60,.25*np.cos(a))],[.008,.008],4),'iron',bias=1.8) for a in (.3,2.4,4.5)]; m.add(tube([(0,-.72,0),(0,-.71,0),(0,-.66,0),(0,-.60,0),(0,-.605,0)],[.03,.15,.245,.285,.265],18),'gold',bias=.4)
def heap(m,n):            # what lies in it, five sizes
    r=RNG(2000+n); R=.10+.030*n; [coin(m,(R*np.sqrt(r.random())*np.cos(a),-.665+.018*n*r.random()+.012*n,R*np.sqrt(r.random())*np.sin(a)),r,.052) for a in r.uniform(0,2*PI,7+7*n)]; m.add(ell((0,-.67,0),(R,.018+.022*n,R)),'gold',bias=-.4)
    if n>=2: m.add(tube([(.04,-.62+.02*n,.03),(.05,-.55+.02*n,.03),(.06,-.51+.02*n,.03)],[.050,.036,.010],8),'bronze',bias=1.)
    if n>=4: m.add(box((-.07,-.60+.02*n,.02),(.065,.045,.045),(0,24,8)),'must',bias=.8); m.add(box((-.07,-.60+.02*n,.066),(.018,.018,.004),(0,24,8)),'gold',bias=1.4)
def rv_heap1(m): heap(m,1)
def rv_heap2(m): heap(m,2)
def rv_heap3(m): heap(m,3)
def rv_heap4(m): heap(m,4)
def rv_heap5(m): heap(m,5)
def coin_loose(m): coin(m,(0,.02,0),RNG(8),.06)
# ---------------------------------------------------------------- things of the village
def cottage_door(M):      # shut; light under it (it hangs in the wall behind it)
    m=Model('k')
    m.add(box((0,1.0,-.03),(.56,1.02,.05)),'ink'); [m.add(box((-.36+.18*k,1.02,.03),(.085,.94,.030),bev=.08),'wood',bias=(.4,1.2,.7,1.4,.6)[k]) for k in range(5)]; [m.add(box((q*.53,1.03,.03),(.065,1.05,.065),bev=.12),'wood',bias=1.) for q in (1,-1)]; m.add(box((0,2.08,.04),(.64,.075,.085),bev=.12),'wood',bias=1.4); [m.add(box((-.06,y,.068),(.36,.035,.010)),'iron',bias=1.2) for y in (.42,1.6)]; ring(m,(.24,1.02,.085),.045,.011,'iron',1.8,11); m.add(box((0,.045,.045),(.44,.022,.020)),'fire',bias=1.4); m.add(box((0,.0,.16),(.62,.035,.18),bev=.15),'wall',bias=1.2); twig(m,(-.05,1.86,.09),(.3,-1,.2),.30,4); lay(M,m,np.eye(3),(0,0,-.40),floor=-9)
def village_oven(m):      # for everybody; twelve loaves at a time
    m.add(tube([(0,0,0),(0,.70,0)],[1.02,.98],20),'wall',bias=.4); r=RNG(2010)
    for j in range(3): [m.add(cube((1.0*np.sin(a),.12+.235*j,1.0*np.cos(a)),(.17,.105,.07),(0,np.degrees(a),0),bev=.18),'wall',bias=r.uniform(-.2,1.3)) for a in np.arange(j*.17,6.28+j*.17,.35)]
    m.add(ell((0,.72,-.05),(.95,.78,.88)),'sack',bias=.5); m.add(tube([(.36*np.sin(t),.86+.34*np.cos(t),.80) for t in np.linspace(-1.75,1.75,13)],[.085]*13,7),'rust',bias=.8); m.add(ell((0,.90,.76),(.30,.27,.06)),'ink'); m.add(ell((0,.76,.79),(.24,.085,.06)),'ember',bias=.8); [m.add(ell((x,.79,.83),(.05,.035,.03)),'fire',bias=.6) for x in (-.12,.02,.14)]; m.add(box((0,.72,.96),(.52,.045,.18),bev=.1),'wall',bias=1.6); m.add(tube([(.15,1.42,-.30),(.15,2.05,-.34)],[.17,.14],10),'rust',bias=.3); [m.add(ell((x,.80,.98),(.12,.075,.09)),'wicker',bias=b) for x,b in ((-.30,.7),(-.04,1.2),(.24,.8))]; bm(m,(1.05,.0,.55),(.80,1.75,.05),.024,1.8)
def bread_basket(m): r=RNG(2011); [ring(m,(0,.05+.05*k,0),.17+.012*k,.028,'wicker',.2+.7*(k%2),15) for k in range(5)]; m.add(ell((0,.24,0),(.20,.05,.17)),'wax',bias=.6); [m.add(ell((x,.29,z),(.10,.06,.07),(0,t,0)),'wicker',bias=b) for x,z,t,b in ((-.07,.03,20,.6),(.08,-.02,-30,1.2),(.0,.08,70,.9))]; m.add(tube([(.20*np.cos(t),.25+.24*np.sin(t),0) for t in np.linspace(0,PI,11)],[.018]*11,5),'wicker',bias=1.2)
def toll_post(m): bm(m,(0,-.05,0),(0,1.25,0),.10,.6); m.add(box((0,1.02,0),(.15,.12,.15),bev=.1),'wood',bias=1.2); m.add(tube([(0,1.02,-.17),(0,1.02,.20)],[.045,.045],8),'iron',bias=1.4); m.add(ell((0,1.30,0),(.12,.06,.12)),'wood',bias=1.8)
def toll_arm(m):          # 5 m of red and white, a stone at the short end. Origin in its hinge, the bar runs along +x
    for k in range(10): m.add(tube([(.10+.49*k,0,0),(.10+.49*(k+1),0,0)],[.055-.0022*k,.053-.0022*k],7),'red' if k%2 else 'wax',bias=.6)
    m.add(tube([(.10,0,0),(-.62,0,0)],[.060,.070],7),'wood',bias=.8); m.add(box((-.70,-.10,0),(.17,.20,.15),bev=.3),'wall',bias=.8); m.add(tube([(4.9,0,0),(4.92,-.34,0)],[.012,.012],4),'iron',bias=1.2); m.add(tube([(4.92,-.34,0),(4.92,-.44,0),(4.92,-.52,0)],[.02,.05,.075],9),'bronze',bias=1.)
def toll_booth(m):        # striped, a shelf, a slot for money, a rule for everything
    m.add(box((0,1.05,0),(.80,1.05,.72),bev=.02),'wax',bias=.2); [m.add(box((-.66+.33*k,1.05,.725),(.082,1.03,.008)),'red',bias=.4) for k in range(5)]; m.add(box((0,1.42,.74),(.50,.36,.012)),'ink'); m.add(box((0,1.02,.86),(.62,.030,.16),bev=.1),'wood',bias=1.); m.add(tube([(0,2.08,0),(0,2.14,0),(0,2.75,0),(0,2.88,0)],[1.02,1.06,.12,.02],4,up=(1,0,1)),'red',bias=-.4); m.add(ell((0,2.92,0),(.06,.07,.06)),'gold',bias=1.2)
    m.add(box((.24,1.12,.86),(.10,.07,.08)),'iron',bias=.8); m.add(box((.24,1.195,.86),(.05,.006,.010)),'ink'); m.add(box((-.24,1.07,.88),(.13,.016,.09),(0,12,0)),'wax',bias=1.); [m.add(box((-.24,1.088,.84+.03*k),(.09,.001,.004),(0,12,0)),'ink') for k in range(4)]; r=RNG(2012); [coin(m,(.02+r.uniform(-.06,.06),1.065,.90+r.uniform(-.05,.05)),r,.032) for _ in range(6)]
def maypole(m):           # ribbons that have hung there through many winters, a wreath gone brown
    m.add(tube([(0,-.05,0),(0,2.6,0),(0,5.2,0)],[.105,.085,.055],9),'wood',bias=1.4); [m.add(tube([(.10*np.sin(a+k*2.1),.3+k*.62,.10*np.cos(a+k*2.1)) for a in np.linspace(0,5,9)],[.020]*9,4),'red',bias=-.4) for k in range(7)]; [m.add(tube([(.42*np.cos(a),4.60,.42*np.sin(a)),(.46*np.cos(a+.2),4.64,.46*np.sin(a+.2)),(.42*np.cos(a+.4),4.58,.42*np.sin(a+.4))],[.03,.07,.01],6),'must' if k%3 else 'leafred',bias=.2+.5*(k%2)) for k,a in enumerate(np.arange(0,2*PI,.2))]; [bm(m,(.42*np.cos(a),4.60,.42*np.sin(a)),(0,4.95,0),.012,1.,'sack') for a in (0,2.1,4.2)]
    for k,(a,c) in enumerate(zip(np.arange(0,6.2,.78),['red','leafgold','plumcloth','wax','moss','red','wax','plumcloth'])): d=A((np.cos(a),0,np.sin(a))); L=.6+.5*(k%3); m.add(tube([d*.42+(0,4.55,0),d*.62+(0,3.7,0),d*(.55+.1*(k%2))+(0,2.9,0),d*(.70+.12*(k%2))+(.05,2.9-L,.0)],[.030,.050,.044,.012],5,flat=.25),c,bias=-.2)
    [m.add(ell((.22*np.sin(a),.06,.22*np.cos(a)),(.13,.09,.11),nu=8,nv=5),'wall',bias=.8) for a in np.arange(0,6.2,1.05)]
def village_pump(m): m.add(box((0,.62,0),(.15,.62,.15),bev=.08),'wood',bias=.4); m.add(box((0,1.26,0),(.19,.05,.19),bev=.1),'wood',bias=1.4); m.add(tube([(0,.88,.14),(0,.90,.34),(0,.80,.42)],[.050,.045,.040],8),'iron',bias=.8); m.add(tube([(.14,1.02,0),(.34,1.18,0),(.62,.78,0),(.66,.62,0)],[.026,.030,.024,.034],6),'iron',bias=1.4); m.add(box((0,.17,.46),(.36,.17,.24),bev=.08),'wall',bias=.8); m.add(box((0,.31,.46),(.29,.02,.17)),'water',bias=.8); m.add(ell((-.3,.05,.2),(.16,.06,.12)),'moss',bias=.8)
def village_bench(m): m.add(box((0,.44,0),(.80,.035,.17),bev=.15),'wood',bias=1.); [m.add(box((x,.21,0),(.05,.21,.14),bev=.1),'wood',bias=.4) for x in (-.6,.6)]; m.add(box((0,.78,-.17),(.80,.10,.025),(-8,0,0),bev=.1),'wood',bias=1.4); [m.add(box((x,.62,-.16),(.035,.26,.025),(-8,0,0)),'wood',bias=.8) for x in (-.6,.6)]
def straw_wall(m):        # 2 m of it; bales, sheaves, whatever they had
    r=RNG(2013); m.add(box((0,1.05,0),(1.02,1.05,.40),bev=.03),'straw',bias=-1.4); r2=RNG(2015); [m.add(tube([(x,2.11,z),(x+.16*np.cos(a),2.15,z+.16*np.sin(a)),(x+.34*np.cos(a),2.11,z+.34*np.sin(a))],[.05,.07,.03],5),('straw','stubble')[k%2],bias=r2.uniform(-1.,.9)) for k in range(46) for x,z,a in [(r2.uniform(-1.,.9),r2.uniform(-.42,.36),r2.uniform(0,6.3))]]
    for j in range(5): [m.add(box((-.75+.52*i+(.24 if j%2 else 0),.22+.44*j,.0),(.27,.21,.50+r.uniform(-.05,.05)),(r.uniform(-5,5),r.uniform(-7,7),r.uniform(-6,6)),bev=.16),'straw' if (i+j)%3 else 'stubble',bias=r.uniform(-.6,.6)) for i in range(4)]
    stalks(m,(0,2.1,0),.10,.5,.0,.36,34,seed=81,ramp='straw',th=.018,sq=.8); stalks(m,(0,.3,.3),.7,1.0,-.1,-.3,30,seed=82,ramp='stubble',th=.016,sq=.35); [m.add(tube([(x,.0,.56),(x+.04,1.2,.60),(x-.02,2.25,.34)],[.030]*3,5),'wood',bias=1.4) for x in (-.7,.65)]
def straw_wall_ash(m):    # thin, ragged, spread about; stumps of the poles that held it
    r=RNG(2014)
    for k in range(64):
        x,z=r.uniform(-1.08,1.08),np.clip(r.normal(0,.30),-.75,.75); q=1-abs(z)/.95; m.add(ell((x,.012+.03*q,z),(r.uniform(.07,.20)*(.5+.6*q),.018+.045*q,r.uniform(.05,.13)*(.5+.6*q)),(0,r.uniform(0,180),0),nu=7,nv=4),('char','char','bone','rust')[k%4] if k%4<2 or q>.5 else 'char',bias=(r.uniform(-.6,1.2) if k%4!=2 else -2.2))
    for _ in range(9): x,z=r.uniform(-.9,.9),r.normal(0,.2); m.add(ell((x,.07,z),(.035,.018,.022),nu=6,nv=4),'fire',bias=-1.4)
    [m.add(tube([(x,.02,.3),(x+.06,.42+.2*(k%2),.28)],[.034,.016],5),'char',bias=1.) for k,x in enumerate((-.7,.65))]
def torch(m): bm(m,(0,-.42,0),(0,.30,0),.022,1.4); rope(m,[(0,.22,0),(0,.34,0),(0,.46,0)],.055,'sack',b=-.4,k=4); m.add(ell((0,.48,0),(.06,.06,.06)),'char',bias=.6)
if __name__=='__main__':
    P={k:v for k,v in globals().items() if callable(v) and (k[:3]=='rv_' or k in 'coin_loose cottage_door village_oven bread_basket toll_post toll_arm toll_booth maypole village_pump village_bench straw_wall straw_wall_ash torch'.split())}
    for n,b in P.items(): weapon(n,b)
