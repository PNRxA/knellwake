"""The folk of Saltmere, stiff parts like those of beasts.py. Dark shapes against pale water; each has one pale or warm thing one looks for."""
import sys
import numpy as np
from kit import *
from figures import weapon
from beasts import basket,band,patch
from saltprops import drip,basketcage
A=np.array; PI=np.pi
def cone(m,rings,ramp,bias=0,n=18,tear=(0,.05,.01,.09,.03),open_=None):
    V,F=skirt(rings,n,open_); [V.__setitem__(((len(rings)-1)*n+i,1),V[(len(rings)-1)*n+i,1]+tear[i%len(tear)]) for i in range(n)]; m.add((V,F),ramp,bias=bias)
def hair(m,c,n,L,r,seed=0,ramp='weed',th=.024,back=.6):
    """strands that hang from the back and the sides"""
    g=np.random.default_rng(seed)
    for i in range(n): a=PI*(1-back)+2*PI*back*(i+.5)/n; d=A([np.sin(a),0,np.cos(a)]); l=L*g.uniform(.6,1.15); p=A(c,float)+d*r; m.add(tube([p,p+d*.05+(0,-l*.4,0),p+d*g.uniform(-.02,.07)+(0,-l,0)],[th,th*1.2,th*.25],4),ramp,bias=g.choice([-.9,-.2,.6]))
# ---------------------------------------------------------------- Cockler. Hips at the origin, .55 above the ground; bent so far that the basket is the highest thing
def ck_body(m):
    m.add(tube([(0,-.06,-.10),(0,.14,-.04),(0,.30,.16),(0,.32,.34)],[.19,.20,.19,.10],10),'drown',bias=.2); cone(m,[(.10,.19,.18,-.08),(-.10,.25,.23,-.09),(-.30,.28,.26,-.08)],'drown',-.3,14); patch(m,(.10,-.10,.13),.05,.05,(-12,20,8),'sack')
    basket(m,[(0,.22,-.20),(0,.46,-.24),(0,.78,-.28)],[.24,.34,.40],[.20,.27,.32],up=(0,0,1),nu=16,step=.085,seed=2,lining='ink'); g=np.random.default_rng(3)
    for i in range(46): a=g.uniform(0,6.28); r=np.sqrt(g.random()); m.add(ell((.35*r*np.sin(a),.80+.13*(1-r*r)+g.uniform(0,.04),-.285+.28*r*np.cos(a)),(.060,.040,.052),(g.uniform(-30,30),g.uniform(0,180),g.uniform(-30,30)),nu=8,nv=6),'shell',bias=g.choice([-1.3,-.3,.5,1.]))
    for q in (1,-1): m.add(tube([(q*.22,.70,-.10),(q*.20,.44,.14),(q*.12,.22,.26)],[.030]*3,5),'sack',bias=.7)
def ck_head(m):          # a cloth tied round, a long chin
    m.add(ell((0,.0,.05),(.115,.120,.135)),'drown',bias=1.6); m.add(ell((0,.035,.02),(.135,.125,.145)),'orange',bias=-.9); m.add(tube([(0,.02,.15),(0,-.03,.24)],[.030,.016],6),'drown',bias=2.2); [m.add(ell((q*.050,.0,.165),(.022,.020,.016)),'ink') for q in (1,-1)]; m.add(tube([(0,-.08,.02),(.05,-.16,.05),(.02,-.24,.07)],[.034,.026,.006],5),'orange',bias=-.6)
def ck_leg(m): m.add(tube([(0,.05,0),(0,-.20,.02),(0,-.42,0)],[.075,.055,.045],7),'drown',bias=-.4); m.add(ell((0,-.50,.05),(.075,.045,.135)),'drown',bias=1.2)
def ck_arm(m): m.add(tube([(0,.03,0),(0,-.22,.02),(0,-.44,0)],[.058,.048,.038],7),'drown',bias=.6); m.add(ell((0,-.49,.0),(.045,.055,.045)),'drown',bias=2.0)
def ck_rake(m):          # the rake is the hand
    m.add(tube([(0,.03,0),(0,-.24,.02),(0,-.40,0)],[.058,.048,.044],7),'drown',bias=.6); m.add(tube([(0,-.36,0),(0,-.66,0)],[.024,.024],5),'wood',bias=1.6); band(m,(0,-.42,0),.045,'sack',.018); m.add(tube([(-.22,-.66,0),(.22,-.66,0)],[.026]*2,5),'iron',bias=1.2)
    for x in np.linspace(-.21,.21,6): m.add(tube([(x,-.66,0),(x*1.08,-.74,.07),(x*1.1,-.76,.19)],[.018,.017,.004],4),'iron',bias=2.4)
def ck_mound(m):         # what one sees while it is down there: sand that moves
    g=np.random.default_rng(5); m.add(ell((0,-.02,0),(.42,.13,.34)),'sand',bias=.6); [m.add(ell((g.uniform(-.34,.34),.05,g.uniform(-.24,.26)),(.09,.06,.08)),'sand',bias=g.choice([-1.2,.2,1.3])) for _ in range(12)]; [m.add(ell((g.uniform(-.2,.2),.10,g.uniform(-.1,.2)),(.045,.03,.04)),'shell',bias=.2) for _ in range(5)]
# ---------------------------------------------------------------- Creelman. Hips .85 above the ground
def cm_body(m):
    m.add(tube([(0,-.10,0),(0,.18,.0),(0,.46,-.01),(0,.62,-.02)],[.26,.30,.34,.16],12,flat=.84),'blueblack',bias=.4); cone(m,[(.02,.27,.24,0),(-.24,.35,.31,0),(-.58,.42,.37,-.01)],'blueblack',.0,20,open_=(9,351)); [m.add(ell((.02,y,.275-.02*abs(y-.2)),(.020,.020,.014)),'bone',bias=.6) for y in (.0,.16,.32)]
    cone(m,[(.64,.12,.12,-.02),(.54,.33,.27,-.02),(.38,.40,.32,-.03)],'drown',.4,18,tear=(0,.03,0,.06)); m.add(tube([(-.30,.42,.17),(0,.16,.30),(.28,-.10,.24)],[.034]*3,5),'sack',bias=.8); m.add(tube([(.30,.42,.17),(0,.20,.30),(-.28,-.02,.24)],[.034]*3,5),'sack',bias=.5)
def cm_head(m):          # a hat like a plate, a face of beard
    m.add(ell((0,.06,.02),(.115,.13,.12)),'drown',bias=1.8); m.add(tube([(0,.0,.10),(0,-.12,.15),(0,-.26,.12)],[.095,.085,.01],8,flat=.6),'linen',bias=1.4); [m.add(ell((q*.046,.07,.13),(.024,.020,.02)),'ink') for q in (1,-1)]; m.add(ell((0,.035,.145),(.028,.035,.035)),'drown',bias=2.6)
    m.add(tube([(0,.12,0),(0,.135,0)],[.46,.45],22),'wicker',bias=-1.2); m.add(tube([(0,.135,0),(0,.17,0),(0,.24,-.01),(0,.26,-.01)],[.40,.20,.17,.10],18),'wicker',bias=-.5); band(m,(0,.165,0),.19,'orange',.024,bias=-.4)
def cm_traps(m):         # three eel traps, one on the other, higher than the hat; origin between the shoulder blades
    for k,(y,x,w) in enumerate(((.02,0,.98),(.36,.05,.90),(.68,-.04,.78))): basketcage(m,(x,y,-.26),.20,.17,w,'x',k)
    for x in (-.26,.26): m.add(tube([(x,-.18,-.10),(x,.0,-.50),(x,.60,-.50),(x,.88,-.26),(x,.40,-.04),(x,-.10,.0)],[.022]*6,5),'sack',bias=.9)
    m.add(ell((.44,.30,-.10),(.07,.09,.07)),'orange',bias=.3); drip(m,(-.3,.0,-.40),.08,5,.4,seed=3)
def cm_leg(m): m.add(tube([(0,.05,0),(0,-.30,.01),(0,-.62,0)],[.10,.095,.075],8),'drown',bias=-.6); m.add(tube([(0,-.34,0),(0,-.40,0),(0,-.70,0)],[.12,.115,.085],9),'leather',bias=.4); m.add(ell((0,-.80,.07),(.10,.065,.19),pw=2.6),'leather',bias=.9)
def cm_arm_u(m): m.add(tube([(0,.04,0),(0,-.16,0),(0,-.34,0)],[.105,.100,.080],8),'blueblack',bias=.7)
def cm_arm_l(m): m.add(tube([(0,.03,0),(0,-.16,0),(0,-.32,0)],[.088,.088,.075],8),'blueblack',bias=.2); m.add(ell((0,-.38,.0),(.070,.08,.065)),'drown',bias=2.0)
def cm_gaff(m): m.add(tube([(0,1.0,0),(0,-1.7,0)],[.024,.028],6),'wood',bias=1.5); m.add(tube([(0,-1.66,0),(0,-1.86,0),(0,-1.98,.08),(0,-1.92,.20),(0,-1.78,.22)],[.032,.030,.026,.020,.003],6),'iron',bias=2.0); m.add(tube([(0,-1.7,0),(0,-2.05,-.01)],[.024,.003],5),'iron',bias=2.2)
# ---------------------------------------------------------------- Creel: a trap that waits, jaws of withies
def cr_base(m): basket(m,[(0,.02,0),(0,.14,0),(0,.26,0)],[.40,.44,.42],[.34,.38,.36],up=(0,0,1),nu=20,step=.075,seed=4,lining='ink'); m.add(ell((0,.16,0),(.13,.09,.12)),'red',bias=.2); m.add(tube([(.3,.05,.2),(.6,.02,.35),(.85,.02,.25)],[.02]*3,5),'sack',bias=.8)
def cr_jaw(m):           # half of the mouth, hinged at the origin, opens towards +z
    for i in range(7): a=PI*(i/6-.5); p=A([.40*np.sin(a),0,.36*np.cos(a)]); m.add(tube([p*(1,1,.05),p*(1.05,1,.6)+(0,.05,0),p*(.92,1,1.02)+(0,.02,0),p*(.72,1,1.12)+(0,-.07,0)],[.024,.026,.022,.004],5),'wicker',bias=[.8,.1][i%2])
    m.add(tube([(.40*np.sin(a),.03,.36*np.cos(a)) for a in np.linspace(-PI/2,PI/2,11)],[.026]*11,5),'wicker',bias=1.2)
# ---------------------------------------------------------------- Netmender: a woman like a mast. Hips 1.0 above the ground
def nm_body(m):
    m.add(tube([(0,-.04,0),(0,.18,.0),(0,.42,.01),(0,.56,.0)],[.125,.095,.140,.06],10,flat=.8),'drown',bias=.6); cone(m,[(.10,.115,.10,0),(-.20,.19,.17,0),(-.60,.25,.23,-.02),(-.97,.33,.31,-.04)],'drown',.1,20,tear=(0,.10,.02,.16,.05)); m.add(tube([(0,.50,.0),(0,.70,.02)],[.040,.036],7),'drown',bias=1.6)
    cone(m,[(.58,.07,.07,0),(.50,.18,.13,0),(.34,.20,.16,-.01),(.18,.13,.15,-.03)],'plumcloth',-.4,16,tear=(0,.08,.02)); band(m,(0,.08,0),.118,'sack',.022,bias=.6); m.add(tube([(.10,.06,.08),(.13,-.14,.13),(.12,-.34,.15)],[.018,.018,.018],5),'sack',bias=.4); m.add(ell((.12,-.40,.15),(.045,.08,.035)),'wood',bias=1.8)
def nm_head(m):          # origin at the throat
    m.add(ell((0,.14,.02),(.080,.135,.095)),'drown',bias=2.6); [m.add(ell((q*.036,.165,.096),(.026,.034,.018)),'ink') for q in (1,-1)]; m.add(tube([(-.022,.06,.095),(.022,.055,.095)],[.011]*2,4),'ink'); m.add(tube([(0,.15,.105),(0,.11,.135)],[.014,.012],5),'drown',bias=3.)
    m.add(ell((0,.19,-.015),(.115,.125,.120)),'orange',bias=-1.); m.add(tube([(-.10,.13,.05),(0,.27,.09),(.10,.13,.05)],[.024]*3,6),'orange',bias=-.4); hair(m,(0,.14,-.02),7,.62,.10,2,'weed',.022,.55)
def nm_arm_u(m): m.add(tube([(0,.02,0),(0,-.20,0),(0,-.40,0)],[.048,.040,.034],7),'plumcloth',bias=-.2)
def nm_arm_l(m): m.add(tube([(0,.02,0),(0,-.10,0),(0,-.22,0)],[.050,.052,.030],7),'plumcloth',bias=-.5); m.add(tube([(0,-.18,0),(0,-.42,0)],[.025,.021],6),'drown',bias=2.); m.add(ell((0,-.46,.01),(.032,.05,.03)),'drown',bias=2.6)
def nm_needle(m): m.add(slab([(-.035,.28),(.035,.28),(.045,-.30),(0,-.56),(-.045,-.30)],.016,bevel=.3),'shell',bias=.6,flat=True); m.add(tube([(0,.1,0),(0,-.22,0)],[.045,.045],6),'sack',bias=.6)
# ---------------------------------------------------------------- Grey Angler: a heron in a stole. Body middle 1.25 above the ground
def ga_body(m):
    m.add(tube([(0,.10,.34),(0,.06,.18),(0,-.02,-.06),(0,-.10,-.34),(0,-.16,-.58)],[.10,.21,.25,.17,.03],12,flat=1.1,up=(0,1,0)),'blueblack',bias=1.6); g=np.random.default_rng(4)
    for i in range(14): a=g.uniform(-1.2,1.2); m.add(tube([(.17*np.sin(a),.02-.16*np.cos(a),.20),(.19*np.sin(a),-.14-.12*np.cos(a),.24),(.16*np.sin(a),-.36-.1*np.cos(a),.20)],[.022,.022,.004],4),'linen',bias=g.choice([.6,1.6,2.2]))
    # the stole: over the shoulders, down in front, a sign at each end
    for q in (1,-1): m.add(tube([(q*.10,.26,-.02),(q*.13,.22,.24),(q*.12,-.04,.35),(q*.11,-.34,.34),(q*.12,-.62,.30)],[.062]*5,8,flat=.28,up=(0,.3,1)),'plumcloth',bias=.9); m.add(tube([(q*.07,-.56,.335),(q*.17,-.56,.325)],[.018]*2,4),'gold',bias=.6); m.add(tube([(q*.12,-.48,.35),(q*.12,-.60,.335)],[.016]*2,4),'gold',bias=.6); m.add(tube([(q*.075,-.66,.30),(q*.165,-.66,.295)],[.022]*2,5),'gold',bias=.2)
def ga_wing(m):          # folded against the side, hinge at the shoulder, lies towards -z
    for k in range(6): m.add(slab([(0,.05-.02*k),(-.30,.10-.05*k),(-.60-.03*k,-.02-.07*k),(-.34,-.10-.05*k),(-.02,-.08-.02*k)],.014,(0,0,-.02*k),(0,-90,0)),'blueblack',bias=[1.9,.8,.2,1.2,-.2,.6][k],flat=True)
def ga_neck(m): m.add(tube([(0,.03,0),(0,-.18,0),(0,-.36,0)],[.075,.058,.052],8),'blueblack',bias=2.4); m.add(tube([(0,.0,.05),(0,-.34,.04)],[.030,.026],5),'linen',bias=2.2)
def ga_head(m):          # bill along +z, .70 long
    m.add(ell((0,.0,.02),(.075,.078,.120)),'blueblack',bias=2.6); m.add(ell((0,.055,-.02),(.060,.040,.12)),'ink',bias=1.); m.add(tube([(0,.05,-.10),(0,.02,-.30),(0,-.10,-.46)],[.026,.020,.003],5),'ink',bias=1.); m.add(tube([(0,.0,.10),(0,-.012,.36),(0,-.03,.70)],[.045,.028,.003],7),'gold',bias=-.6); m.add(tube([(0,-.028,.10),(0,-.034,.66)],[.018,.003],5),'orange',bias=-.8)
    for q in (1,-1): m.add(ell((q*.062,.020,.065),(.020,.024,.024)),'gold',bias=1.2); m.add(ell((q*.076,.020,.070),(.010,.012,.012)),'ink')
def ga_leg_u(m): m.add(tube([(0,.06,0),(0,-.10,0),(0,-.26,0),(0,-.58,0)],[.085,.070,.032,.030],7),'blueblack',bias=1.2); m.add(ell((0,-.60,0),(.045,.045,.045)),'gold',bias=-1.4)
def ga_leg_l(m): m.add(tube([(0,.0,0),(0,-.66,0)],[.028,.024],6),'gold',bias=-1.6); [m.add(tube([(0,-.66,0),(.13*np.sin(a),-.69,.19*np.cos(a))],[.022,.008],5),'gold',bias=-1.2) for a in (-.6,0,.6,PI)]
# ---------------------------------------------------------------- Strandling: long, drowned, no legs to speak of. Everything lies along -z from the neck
def sl_head(m): m.add(ell((0,.0,.10),(.105,.105,.150)),'drown',bias=2.4); [m.add(ell((q*.048,.028,.215),(.032,.034,.024)),'ink') for q in (1,-1)]; m.add(ell((0,-.045,.225),(.040,.045,.03)),'ink'); hair(m,(0,.05,.04),13,.80,.09,3,'weed',.030,.75)
def sl_chest(m): m.add(tube([(0,.0,.05),(0,.01,-.14),(0,.0,-.40),(0,-.01,-.56)],[.07,.19,.15,.11],10,flat=.72,up=(0,1,0)),'drown',bias=1.0); [m.add(tube([(q*.05,.10,-.10-.09*k),(q*.15,.05,-.13-.09*k),(q*.17,-.05,-.15-.09*k)],[.014]*3,4),'drown',bias=2.4) for q in (1,-1) for k in range(4)]; m.add(tube([(0,.12,.0),(0,.115,-.5)],[.020,.018],5),'drown',bias=2.8)
def sl_seg(m): m.add(tube([(0,0,.05),(0,.0,-.20),(0,0,-.46)],[.125,.110,.090],9,flat=.8,up=(0,1,0)),'drown',bias=.7); m.add(tube([(0,.09,.0),(0,.075,-.44)],[.018,.016],5),'drown',bias=2.2)
def sl_tail(m): m.add(tube([(0,0,.05),(0,.0,-.30),(0,0,-.66)],[.09,.055,.02],8),'drown',bias=.4); [m.add(tube([(0,0,-.30),(q*.10,.0,-.66),(q*.20,.0,-1.0)],[.03,.045,.004],6,flat=.3,up=(0,1,0)),'weed',bias=.3) for q in (1,-1,0)]
def glass_arm(m):        # the arm of the Shallow Twin that comes out of the water, up along +y, the hand at .62
    m.add(tube([(0,-.30,0),(0,.10,0),(0,.38,0)],[.105,.095,.080],9),'cape',bias=.4); m.add(tube([(0,.34,0),(0,.42,0),(0,.54,0)],[.092,.072,.060],9),'steel',bias=.6); m.add(ell((0,.62,0),(.065,.075,.065)),'steel',bias=1.6)
def sl_arm_u(m): m.add(tube([(0,.03,0),(0,-.22,0),(0,-.46,0)],[.055,.042,.036],7),'drown',bias=1.3)
def sl_arm_l(m): m.add(tube([(0,.02,0),(0,-.24,0),(0,-.46,0)],[.040,.034,.026],7),'drown',bias=1.6); m.add(ell((0,-.52,.0),(.05,.07,.025)),'drown',bias=2.2); [m.add(tube([(.018*k,-.56,0),(.036*k,-.68,.02),(.036*k,-.74,.06)],[.015,.013,.003],4),'drown',bias=2.6) for k in (-1.5,-.5,.5,1.5)]
# ---------------------------------------------------------------- The Tidewife. Waist 2.55 above the ground
def tw_skirt(m):         # the ribs of a ship, nets between them. Waist at the origin, hem at y = -2.5
    def rib(a,y): u=np.clip(-y/2.5,0,1); r=.46+1.05*np.sin(u*1.75)**1.15; return A([np.sin(a)*r,y,np.cos(a)*r*.92-.10*u])
    cone(m,[(.05,.42,.36,0),(-.5,.62,.56,-.02),(-1.3,.98,.90,-.05),(-2.1,1.16,1.06,-.08)],'ink',2.6,24,tear=(0,.3,.1,.5,.2))
    for i in range(14): a=2*PI*(i+.5)/14; ys=np.linspace(.08,-2.5+(.35 if i%3==1 else 0),10); m.add(tube([rib(a,y) for y in ys],[.085]*9+[.035],7),'wood',bias=[1.3,.6,.9][i%3])
    for y,b in ((-.35,.3),(-.95,.6),(-1.60,.2)): m.add(tube([rib(a,y)*(1.03,1,1.03) for a in np.linspace(0,2*PI,29)],[.055]*29,6),'wood',bias=b)
    g=np.random.default_rng(2)             # nets: a slanting mesh hung over the ribs, with what has caught in it
    for k in range(18):
        a0=2*PI*k/18
        for s in (1,-1): m.add(tube([rib(a0+s*u*.9,-.15-2.1*u)*(1.07,1,1.07) for u in np.linspace(0,1,9)],[.017]*9,4),'sack',bias=.2)
    for _ in range(26): a=g.uniform(0,6.28); y=g.uniform(-2.1,-.3); p=rib(a,y)*(1.10,1,1.10); m.add(ell(p,(.075,.055,.065),(0,g.uniform(0,180),0)),str(g.choice(['shell','shell','orange','weed'])),bias=g.uniform(-.8,.8))
    for i in range(16): a=2*PI*i/16; p=rib(a,-1.5-.5*(i%3)/2)*(1.06,1,1.06); m.add(tube([p,p+(.03,-.35,.03),p+(0,-.75,.02)],[.05,.055,.006],5),'weed',bias=g.uniform(-.8,.8))
def tw_torso(m):         # a figurehead: carved wood, a sash of net, worn paint. Origin at the waist
    m.add(tube([(0,-.10,0),(0,.22,.02),(0,.58,.06),(0,.92,.05),(0,1.10,.02)],[.36,.29,.40,.42,.17],14,flat=.80),'wood',bias=1.5); m.add(tube([(0,1.02,.02),(0,1.40,.06)],[.14,.12],9),'wood',bias=1.9)
    for k in range(6): m.add(tube([(-.36+.02*k,.95-.17*k,.10+.02*k),(-.05,.72-.14*k,.42-.03*k),(.34-.01*k,.44-.12*k,.20)],[.022]*3,4),'sack',bias=.5)
    m.add(tube([(.40,.98,-.05),(.10,.80,.38),(-.28,.30,.26)],[.075,.080,.070],8,flat=.5),'red',bias=.2); m.add(ell((0,.10,.31),(.10,.10,.06)),'gold',bias=.6); [m.add(ell((q*.44,.96,.0),(.17,.15,.18)),'wood',bias=1.6) for q in (1,-1)]; drip(m,(0,1.0,-.02),.40,14,.7,seed=6)
def tw_copper(m):        # the head: a ship's copper, big enough for forty, its lid half open; who looks out of it? Origin at the neck
    m.add(tube([(0,.0,0),(0,.07,0),(0,.26,0),(0,.48,0),(0,.66,0),(0,.76,0)],[.20,.37,.52,.53,.45,.41],18),'bronze',bias=1.2); hoop=lambda y,R,w,c,b,dz=0.: m.add(tube([(R*np.sin(t),y,R*np.cos(t)+dz) for t in np.linspace(0,2*PI,23)],[w]*23,5),c,bias=b)
    hoop(.77,.43,.042,'bronze',3.2); hoop(.60,.495,.020,'iron',1.2); [m.add(ell((.505*np.sin(a),.60,.505*np.cos(a)),(.024,)*3,nu=6,nv=4),'bronze',bias=3.4) for a in np.linspace(0,2*PI,14,endpoint=False)]; m.add(ell((0,.20,-.02),(.47,.10,.47),cut=(-1.,.2)),'char',bias=.2)       # black below, where the fire was
    m.add(ell((0,.79,0),(.385,.06,.385)),'ink'); m.add(ell((0,.80,-.12),(.25,.10,.20)),'fire',bias=.2); [m.add(ell((q*.145,.875,.27),(.066,.072,.05)),'ink') for q in (1,-1)]; [m.add(ell((q*.145,.875,.31),(.034,.038,.02)),'ember',bias=1.3) for q in (1,-1)]
    c,s_=np.cos(np.radians(33)),np.sin(np.radians(33)); P=lambda x,y,z:(x,.80+y*c+(z+.42)*s_,-.42+(z+.42)*c-y*s_)          # the lid, hinged behind
    m.add(ell(P(0,.035,0),(.455,.065,.455),(-33,0,0),nu=20,nv=8),'bronze',bias=1.9); m.add(tube([P(.455*np.sin(t),0,.455*np.cos(t)) for t in np.linspace(0,2*PI,23)],[.028]*23,5),'bronze',bias=3.4); m.add(tube([P(-.10,.08,0),P(-.09,.20,0),P(.09,.20,0),P(.10,.08,0)],[.026]*4,6),'iron',bias=1.8)
    [m.add(tube([(q*.50,.60,-.13),(q*.66,.60,-.11),(q*.68,.56,.0),(q*.66,.60,.11),(q*.50,.60,.13)],[.032]*5,6),'iron',bias=1.6) for q in (1,-1)]; [m.add(tube([(.43*np.sin(a),.74,.43*np.cos(a)),(.52*np.sin(a),.56,.52*np.cos(a)),(.54*np.sin(a),.56-l,.54*np.cos(a))],[.05,.042,.006],6),'drown',bias=1.6) for a,l in ((.55,.26),(-.35,.38),(-1.2,.22))]          # it runs over
    hair(m,(0,.14,0),16,1.7,.44,9,'weed',.050,.62)
def tw_arm_u(m): m.add(tube([(0,.08,0),(0,-.45,0),(0,-.98,0)],[.17,.13,.115],9),'wood',bias=1.2); band(m,(0,-.30,0),.145,'sack',.03); band(m,(0,-.38,0),.143,'sack',.03,bias=-.4); drip(m,(0,-.6,0),.12,6,.6,seed=4)
def tw_arm_l(m): m.add(tube([(0,.04,0),(0,-.50,0),(0,-.96,0)],[.125,.110,.085],9),'wood',bias=1.4); m.add(ell((0,-1.06,.0),(.12,.15,.09)),'wood',bias=1.8); [m.add(tube([(.045*k,-1.14,.0),(.075*k,-1.34,.05),(.070*k,-1.46,.14)],[.036,.030,.008],5),'wood',bias=1.9) for k in (-1.5,-.5,.5,1.5)]
def sea_link(m): m.add(tube([(0,.0,0),(.075,-.11,0),(0,-.24,0),(-.075,-.11,0),(0,0,0)],[.030]*5,5),'iron',bias=1.8)
def drop(m,c,r,b=1.4): m.add(ell(c,(r,r*.62,r),nu=8,nv=6),'foam',bias=b)          # (stretched upwards by the game: falling drops are long)
def foot(m,r,n,seed,h=.022):       # foam that boils round the foot
    g=np.random.default_rng(seed)
    for k in range(n): a=2*PI*k/n+g.uniform(-.1,.1); q=r*g.uniform(.86,1.12); w=g.uniform(.045,.105); m.add(ell((q*np.sin(a),.0,q*np.cos(a)),(w,h*g.uniform(.4,.9),w*.8),nu=9,nv=6),'foam',bias=g.choice([.2,.8,1.3]))
def jet(m,P,w,ramp='drown',bias=1.4):      # a strand of water with a round head
    m.add(tube(P,[w*1.25,w*1.05,w*.9,w*.95][:len(P)] if len(P)<=4 else [w]*len(P),8),ramp,bias=bias); m.add(ell(P[-1],(w*1.02,w*.40,w*1.02),nu=9,nv=7),'foam',bias=1.2)
def sea_spout_a(m):      # it rises: a dome that swells, first drops above it
    g=np.random.default_rng(6); m.add(tube([(0,-.05,0),(0,.16,0),(0,.42,0),(0,.66,0),(0,.82,0),(0,.90,0)],[.36,.25,.20,.215,.15,.03],14),'drown',bias=1.2); m.add(ell((.02,.83,0),(.12,.06,.12)),'foam',bias=.9)
    for i in range(8): a=2.4*i; d=A([np.sin(a),0,np.cos(a)]); h=g.uniform(.45,.78); jet(m,[d*.24+(0,.02,0),d*.21+(0,h*.5,0),d*.25+(0,h*.85,0),d*.31+(0,h,0)],g.uniform(.045,.075),bias=g.choice([.4,1.6]))
    for i in range(12): a=2.4*i+.7; r=g.uniform(.10,.40); drop(m,(r*np.sin(a),g.uniform(.86,1.10)-.4*r,r*np.cos(a)),g.uniform(.018,.040))
    foot(m,.42,13,1)
def sea_spout_b(m):      # it stands: a thin neck, a ragged head with gaps in it, water comes down again outside
    g=np.random.default_rng(9); m.add(tube([(0,-.05,0),(0,.14,0),(0,.40,0),(0,.64,0),(0,.78,0)],[.30,.17,.115,.12,.05],12),'drown',bias=1.1)
    for i in range(7): a=2*PI*i/7+g.uniform(-.2,.2); m.add(tube([(.12*np.sin(a+t*.6)*(1.3-.4*t),.06+.62*t,.12*np.cos(a+t*.6)*(1.3-.4*t)) for t in np.linspace(0,1,5)],[.012,.030,.034,.026,.010],6),'foam',bias=g.choice([.3,1.2]))
    for i in range(9):
        a=2*PI*i/9+g.uniform(-.25,.25); d=A([np.sin(a),0,np.cos(a)]); L=g.uniform(.24,.44); h=g.uniform(.80,1.0); w=g.uniform(.045,.080)
        jet(m,[d*.05+(0,.60,0),d*L*.45+(0,h*.92,0),d*L*.80+(0,h,0),d*L+(0,h-.07,0)],w,['drown','foam','drown'][i%3],[1.8,.6,.9][i%3])
        for k in range(3): drop(m,d*(L+.03+.05*k)+(0,h-.20-.19*k*g.uniform(.8,1.3),0),w*g.uniform(.35,.6))
    foot(m,.44,15,2); foot(m,.33,9,5,.05)
def sea_spout_c(m):      # it falls: the neck has torn, lumps in the air, a low ring runs outwards
    g=np.random.default_rng(12); m.add(tube([(0,-.05,0),(0,.07,0),(0,.19,0),(0,.27,0)],[.30,.17,.08,.015],12),'drown',bias=.9)
    for c,r in (((.04,.52,.0),.12),((-.07,.68,.05),.085),((.09,.76,-.03),.06),((-.02,.88,.02),.045)): m.add(ell(c,(r,r*.75,r),nu=11,nv=8),'drown',bias=1.7); m.add(ell(A(c)+(-r*.3,r*.35,r*.2),(r*.6,r*.35,r*.6),nu=8,nv=6),'foam',bias=1.2)
    for i in range(17): a=2*PI*i/17+g.uniform(-.15,.15); d=A([np.sin(a),0,np.cos(a)]); h=g.uniform(.05,.21); jet(m,[d*.38+(0,-.02,0),d*.47+(0,h*.7,0),d*.56+(0,h,0),d*g.uniform(.60,.72)+(0,h*.80,0)],g.uniform(.018,.042),['drown','foam'][i%2],[1.5,.5][i%2])
    for i in range(26): a=2.4*i; r=.12+.42*np.sqrt(i/26); drop(m,(r*np.sin(a),g.uniform(.15,.95)*(1.15-r),r*np.cos(a)),g.uniform(.014,.036))
    foot(m,.58,19,3)
def sea_wave(m):         # a piece of breaker .92 m wide, 1 m high, that runs towards +z and curls over: dark at the foot, light shines through under the crest
    x=np.linspace(-.48,.48,9); P=[(-.62,-.03),(-.40,.22),(-.18,.60),(.02,.90),(.24,1.0),(.42,.90),(.46,.74),(.33,.78),(.18,.66),(.10,.40),(.16,.14),(.34,-.03)]; n=len(P); wob=lambda u: np.sin(u*PI/.48)          # (the same at both ends: the pieces join)
    V=A([(u,y*(1+.05*wob(u)),z+.05*wob(u+.2)) for u in x for z,y in P]); band=[-.3,.8,1.9,2.6,2.4,1.6,.2,.6,1.4,.4,-.5]
    for k in range(n-1): m.add((V,A([f for i in range(len(x)-1) for f in ([i*n+k,i*n+k+1,(i+1)*n+k],[i*n+k+1,(i+1)*n+k+1,(i+1)*n+k])])),'drown',bias=band[k])
    g=np.random.default_rng(3)
    for i in range(13):  # the crest breaks up: lumps of foam of every size with gaps between them
        u=-.46+.92*i/12+g.uniform(-.02,.02); r=g.uniform(.035,.095); t=g.uniform(-.06,.22)
        if i%4!=1: m.add(ell((u,1.0+.05*wob(u)-t*.5,.22+t),(r,r*.62,r*1.1),nu=9,nv=7),'foam',bias=g.choice([.5,1.1,1.7]))
        if i%2: drop(m,(u+.03,1.08+g.uniform(0,.16),.10+g.uniform(-.15,.35)),g.uniform(.014,.030))
        drop(m,(u,.62*g.uniform(.3,1.1),.50+g.uniform(-.03,.12)),g.uniform(.016,.034))
    for i in range(9): u=-.45+.9*i/8; w=g.uniform(.05,.10); m.add(ell((u,.01,.42+g.uniform(-.06,.10)),(w,.05,w*.9),nu=9,nv=6),'foam',bias=g.choice([.4,1.2]))
    for i in range(5): u=-.36+.18*i; h=g.uniform(.5,.85); m.add(tube([(u,.06,-.55),(u+.03,h*.55,-.31),(u+.01,h,-.08)],[.006,.018,.006],5),'foam',bias=-.4)
if __name__=='__main__':
    P={k:v for k,v in list(globals().items()) if k[:3] in('ck_','cm_','cr_','nm_','ga_','sl_','tw_') or k in('sea_link','glass_arm','sea_spout_a','sea_spout_b','sea_spout_c','sea_wave')}
    for n,f in P.items():
        if len(sys.argv)<2 or n.startswith(sys.argv[1]): weapon(n,f)
