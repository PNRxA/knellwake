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
def tw_buoy(m):          # the head: a bell buoy in its cage, a lamp above; origin at the neck
    m.add(tube([(0,.0,0),(0,.10,0),(0,.26,0),(0,.34,0)],[.20,.42,.44,.30],16),'red',bias=.5); m.add(tube([(.445*np.sin(t),.18,.445*np.cos(t)) for t in np.linspace(0,2*PI,21)],[.035]*21,5),'linen',bias=2.)
    for i in range(4): a=PI/4+PI/2*i; m.add(tube([(.36*np.sin(a),.32,.36*np.cos(a)),(.24*np.sin(a),.86,.24*np.cos(a)),(.05*np.sin(a),1.18,.05*np.cos(a))],[.038,.034,.030],6),'iron',bias=1.4)
    m.add(tube([(0,.94,0),(0,.90,0),(0,.78,0),(0,.60,0),(0,.52,0)],[.05,.12,.15,.20,.24],12),'bronze',bias=2.6); m.add(tube([(.24*np.sin(t),.52,.24*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.022]*17,5),'bronze',bias=3.6); m.add(ell((0,.44,0),(.055,.07,.055)),'iron',bias=.6)
    m.add(tube([(0,1.16,0),(0,1.36,0)],[.10,.09],8),'fire',bias=1.4); m.add(ell((0,1.42,0),(.14,.06,.14)),'iron',bias=1.6); [m.add(ell((q*.15,.20,.40),(.060,.070,.05)),'ink') for q in (1,-1)]; [m.add(ell((q*.15,.20,.435),(.026,.030,.02)),'ember',bias=1.) for q in (1,-1)]; hair(m,(0,.16,0),16,1.7,.40,9,'weed',.050,.62)
def tw_arm_u(m): m.add(tube([(0,.08,0),(0,-.45,0),(0,-.98,0)],[.17,.13,.115],9),'wood',bias=1.2); band(m,(0,-.30,0),.145,'sack',.03); band(m,(0,-.38,0),.143,'sack',.03,bias=-.4); drip(m,(0,-.6,0),.12,6,.6,seed=4)
def tw_arm_l(m): m.add(tube([(0,.04,0),(0,-.50,0),(0,-.96,0)],[.125,.110,.085],9),'wood',bias=1.4); m.add(ell((0,-1.06,.0),(.12,.15,.09)),'wood',bias=1.8); [m.add(tube([(.045*k,-1.14,.0),(.075*k,-1.34,.05),(.070*k,-1.46,.14)],[.036,.030,.008],5),'wood',bias=1.9) for k in (-1.5,-.5,.5,1.5)]
def sea_link(m): m.add(tube([(0,.0,0),(.075,-.11,0),(0,-.24,0),(-.075,-.11,0),(0,0,0)],[.030]*5,5),'iron',bias=1.8)
def sea_spout(m):        # a jet of water 1 m high: broad foot, narrow neck, a crown that fans out and falls back. The game stretches it
    g=np.random.default_rng(6); Y0=[-.05,.12,.35,.60,.80,.93]; R0=[.34,.22,.165,.14,.12,.015]; rad=lambda y: np.interp(y,Y0,R0)
    m.add(tube([(0,y,0) for y in Y0],R0,14),'drown',bias=1.3)
    for i in range(11):      # streaks of white that run up it
        a=2*PI*i/11+g.uniform(-.2,.2); y0=g.uniform(-.04,.25); y1=g.uniform(.6,.95); m.add(tube([(np.sin(a+t*.5)*rad(y)*1.02,y,np.cos(a+t*.5)*rad(y)*1.02) for t in np.linspace(0,1,6) for y in (y0+(y1-y0)*t,)],[.008,.022,.028,.026,.018,.004],5),'foam',bias=g.choice([.2,1.,1.6]))
    for i in range(30):      # the crown: thin jets that fly up and out, each its own way, and drops beyond them
        a=2.4*i; d=A([np.sin(a),0,np.cos(a)]); q=np.sqrt((i+.5)/30); L=.10+.42*q*g.uniform(.7,1.15); h=g.uniform(.84,1.16)-.22*q; w=g.uniform(.022,.050)*(1.2-.5*q); y0=g.uniform(.45,.75)
        P=[d*rad(y0)*.8+(0,y0,0),d*(.10+L*.40)+(0,y0+(h-y0)*.62,0),d*(.10+L*.75)+(0,h,0),d*(.10+L)+(0,h-.02-.10*q,0)]; m.add(tube(P,[w*1.5,w*1.3,w,.004],5),['foam','drown','foam','ice'][i%4],bias=[1.4,2.2,.5,.6][i%4])
        if i%2: e=P[-1]+d*g.uniform(.04,.14)+(0,g.uniform(-.10,.06),0); r=g.uniform(.014,.030); m.add(ell(e,(r*1.3,r*.6,r*1.3),nu=6,nv=5),'foam',bias=1.6)
    n=30; m.add(tube([((.45+.035*np.sin(k*2.3))*np.sin(2*PI*k/n),.01,(.45+.035*np.sin(k*2.3))*np.cos(2*PI*k/n)) for k in range(n+1)],[.035+.018*np.sin(k*1.7) for k in range(n+1)],6),'foam',bias=.9)
def sea_wave(m):         # a piece of breaker .92 m wide, 1 m high, that runs towards +z and curls over
    x=np.linspace(-.48,.48,9); P=[(-.62,-.03),(-.40,.22),(-.18,.60),(.02,.90),(.24,1.0),(.42,.90),(.46,.74),(.33,.78),(.18,.66),(.10,.40),(.16,.14),(.34,-.03)]; V=[];F=[]; wob=lambda u: np.sin(u*PI/.48)          # (the same at both ends: the pieces join)
    for u in x:
        for z,y in P: V.append((u,y*(1+.04*wob(u)),z+.03*wob(u+.2)))
    n=len(P)
    for i in range(len(x)-1):
        for k in range(n-1): a=i*n+k; F+=[[a,a+1,a+n],[a+1,a+n+1,a+n]]
    m.add((A(V),A(F)),'drown',bias=.7); g=np.random.default_rng(3); X=np.linspace(-.50,.50,15); r=.055+.022*np.sin(X*PI/.25*1.0)
    for z,y,k,b in ((.20,1.0,1.25,1.3),(.40,.92,1.0,.7),(.38,.0,.9,.8)): m.add(tube([(u,y*(1+.04*wob(u))+.012*np.sin(u*PI/.125),z+.03*wob(u+.2)) for u in X],r*k,7),'foam',bias=b)
    for i in range(7): u=-.42+.14*i+g.uniform(-.03,.03); L=g.uniform(.10,.30); m.add(tube([(u,.90,.44),(u,.90-L*.6,.49),(u,.90-L,.47)],[.034,.026,.004],5),'foam',bias=[1.2,.3][i%2])
    for i in range(6): u=-.40+.16*i; h=g.uniform(.45,.85); m.add(tube([(u,.04,-.56),(u+.03,h*.5,-.33),(u+.02,h,-.09)],[.004,.016,.004],4),'foam',bias=-.8)
if __name__=='__main__':
    P={k:v for k,v in list(globals().items()) if k[:3] in('ck_','cm_','cr_','nm_','ga_','sl_','tw_') or k in('sea_link','glass_arm','sea_spout','sea_wave')}
    for n,f in P.items():
        if len(sys.argv)<2 or n.startswith(sys.argv[1]): weapon(n,f)
