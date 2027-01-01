"""The room over the lychgate: timber and plaster, a hearth, what four people and a mule need. Everything round, worn and warm. North walls are bays of 2.25 m like everywhere."""
import numpy as np
from kit import *
from figures import weapon
from graveprops import courses
A=np.array; PI=np.pi; BAY=2.25; box=cube
def beam(m,a,b,w=.10,bias=.8,r=None): a,b=A(a,float),A(b,float); m.add(tube([a,(a+b)/2+(0 if r is None else r.normal(0,.012,3)),b],[w]*3,4,up=(.7,0,.7) if abs((b-a)[1])>abs((b-a)[0]) else (0,1,1)),'wood',bias=bias)
def inn_wall(m,v=0):      # plaster between black timbers; v 1 with a window, 2 with a shelf, 3 with pegs and coats
    r=np.random.default_rng(800+v); m.add(box((0,1.25,-.10),(BAY/2,1.25,.05)),'sack',bias=-1.0)
    for _ in range(7): m.add(ell((r.uniform(-1,1),r.uniform(.7,2.3),-.055),(r.uniform(.12,.30),r.uniform(.06,.16),.012),nu=9,nv=6),'sack',bias=r.choice((-1.7,-.5)))
    m.add(box((0,.30,-.02),(BAY/2,.30,.05)),'wood',bias=-.2); [m.add(box((-BAY/2+BAY/7*(k+.5),.30,.035),(BAY/14-.012,.29,.012),bev=.2),'wood',bias=r.choice((.0,.4,.7))) for k in range(7)]; m.add(box((0,.63,.02),(BAY/2,.045,.075),bev=.2),'wood',bias=1.3)
    m.add(box((-BAY/2,1.3,.02),(.10,1.3,.10),bev=.12),'wood',bias=.6); m.add(box((0,2.48,.03),(BAY/2,.11,.12),bev=.1),'wood',bias=.9)
    if v in (0,3): m.add(box((.36,1.55,-.03),(.055,.98,.05),(0,0,-32 if v==0 else 32),bev=.1),'wood',bias=.4)
    if v==1:              # small panes; the night outside, a candle on the sill
        m.add(box((0,1.52,-.045),(.60,.50,.02)),'blueblack',bias=.4); m.add(box((-.20,1.66,-.03),(.13,.12,.01)),'blueblack',bias=1.8); m.add(box((.30,1.36,-.03),(.13,.12,.01)),'blueblack',bias=1.3)
        [m.add(box((x,1.52,.0),(.022,.50,.03)),'wood',bias=1.4) for x in (-.36,0,.36)]; [m.add(box((0,y,.0),(.60,.020,.03)),'wood',bias=1.4) for y in (1.34,1.70)]
        for x in (-.66,.66): m.add(box((x,1.52,.02),(.065,.58,.06),bev=.12),'wood',bias=1.1)
        for y,w in ((.98,.80),(2.08,.76)): m.add(box((0,y,.05 if y<1 else .02),(w,.06,.12 if y<1 else .07),bev=.15),'wood',bias=1.6)
        for q in (1,-1): m.add(tube([(q*.62,2.06,.09),(q*.58,1.75,.10),(q*.66,1.40,.10),(q*.63,1.06,.10)],[.10,.085,.06,.10],8,flat=.5),'red',bias=-.4)
        m.add(tube([(.42,1.04,.10),(.42,1.17,.10)],[.034,.030],7),'wax',bias=.4)
    if v==2:              # jars, a loaf, a bowl
        for y in (1.25,1.80): m.add(box((.05,y,.10),(.80,.03,.14),bev=.2),'wood',bias=1.4); [m.add(slab([(0,0),(.0,-.16),(.14,0)],.02,(x,y-.03,.02),(0,-90,0)),'wood',bias=.9,flat=True) for x in (-.6,.7)]
        for k,(x,y,c,h) in enumerate(((-.58,1.28,'glassb',.17),(-.38,1.28,'red',.13),(-.16,1.28,'must',.20),(.52,1.28,'bronze',.15),(-.50,1.83,'sack',.19),(-.24,1.83,'glassb',.13),(.02,1.83,'soul',.12),(.62,1.83,'wicker',.20))): m.add(tube([(x,y,.11),(x,y+h*.2,.11),(x,y+h*.75,.11),(x,y+h,.11)],[.060,.078,.070,.045],9),c,bias=.6 if c!='soul' else -.8); m.add(ell((x,y+h+.01,.11),(.046,.022,.046),nu=8,nv=5),'leather',bias=1.2)
        m.add(ell((.18,1.33,.12),(.17,.075,.09)),'must',bias=1.); m.add(ell((.34,1.88,.12),(.12,.06,.09)),'wood',bias=1.8)
    if v==3:
        m.add(box((0,1.86,.03),(.86,.045,.035),bev=.2),'wood',bias=1.3)
        for x,c,L in ((-.62,'capeb',.98),(-.18,'plumcloth',.72),(.52,'leather',.86)): m.add(tube([(x,1.86,.08),(x,1.88,.16)],[.022,.026],6),'wood',bias=1.8); m.add(tube([(x,1.87,.13),(x+.01,1.70,.13),(x-.02,1.87-L*.6,.13),(x+.02,1.87-L,.12)],[.05,.15,.17,.19],9,flat=.55),c,bias=.5); m.add(tube([(x-.05,1.70,.21),(x-.07,1.87-L,.22)],[.012,.020],5),c,bias=-.8)
        m.add(ell((.14,1.80,.14),(.16,.045,.13)),'leather',bias=.2); m.add(ell((.14,1.86,.14),(.09,.08,.08)),'leather',bias=.5)
def inn_side(m): m.add(box((0,.42,0),(.10,.42,BAY/2)),'sack',bias=-1.4); m.add(box((0,.86,0),(.14,.06,BAY/2),bev=.15),'wood',bias=1.4); m.add(box((0,.45,-BAY/2),(.13,.45,.10),bev=.12),'wood',bias=.8)
def inn_rail(m):          # the south wall, cut so low that it hides nothing
    m.add(box((0,.13,0),(BAY/2,.13,.10)),'wood',bias=.0); m.add(box((0,.28,0),(BAY/2,.045,.14),bev=.2),'wood',bias=1.3)
def hearth(m):            # stands 0.55 m behind the point the game gives it, against its wall
    k=Model('k'); hearth_(k); [m.V.append(v-A([0,0,.55])) for v in k.V]; m.N+=k.N; m.U+=k.U; m.B+=k.B; m.W+=k.W; m.F+=k.F; m.n=k.n
def hearth_(m):            # field stones, a mantel beam, a kettle over the fire
    r=np.random.default_rng(820); hole=lambda x,y:abs(x)<.62 and y<1.02-.5*max(0,abs(x)-.4); m.add(box((0,1.3,-.14),(1.06,1.3,.10)),'wall',bias=-1.4); courses(m,r,-1.06,1.06,0,1.30,.22,.22,skip=hole,d=.22); courses(m,r,-.80,.80,1.46,2.75,.10,.24,d=.22)
    m.add(box((0,.55,-.02),(.64,.55,.02)),'ink',bias=2.); m.add(ell((0,.35,.02),(.52,.42,.03)),'fire',bias=-1.6); m.add(box((0,1.38,.30),(1.20,.09,.28),bev=.15),'wood',bias=1.4); m.add(box((0,.04,.62),(1.05,.05,.36),bev=.1),'wall',bias=1.1)
    for x0,x1,z in ((-.42,.32,.16),(-.30,.44,.30),(-.36,.36,.23)): m.add(tube([(x0,.12+.2*(z-.16),z),(x1,.16+.2*(z-.16),z)],[.065,.055],7),'char',bias=.4); m.add(tube([(x0*.6,.17,z+.045),(x1*.6,.19,z+.045)],[.022,.018],5),'ember',bias=1.)
    for x,h in ((-.26,.34),(-.10,.50),(.08,.42),(.24,.30)): m.add(tube([(x,.16,.22),(x+.03,.16+h*.45,.22),(x-.02,.16+h,.22)],[.075,.060,.004],7),'fire',bias=1.4); m.add(tube([(x,.16,.27),(x+.01,.16+h*.5,.27)],[.040,.003],6),'fire',bias=3.)
    m.add(tube([(0,1.28,.24),(0,.98,.24)],[.012]*2,4),'iron',bias=1.4); m.add(tube([(0,.66,.24),(0,.72,.24),(0,.84,.24),(0,.92,.24)],[.09,.155,.145,.075],11),'iron',bias=1.2); m.add(ell((0,.94,.24),(.03,.03,.03)),'bronze',bias=1.6); m.add(tube([(.13,.80,.24),(.24,.84,.24),(.27,.91,.24)],[.030,.024,.018],6),'iron',bias=1.5); m.add(tube([(.13*np.cos(t),.88+.12*np.sin(t),.24) for t in np.linspace(0,PI,9)],[.012]*9,4),'iron',bias=1.8)
    for k,(x,c,h) in enumerate(((-.92,'wax',.16),(-.80,'wax',.10),(-.45,'bronze',.13),(.35,'glassb',.17),(.62,'red',.12),(.90,'wax',.19))): m.add(tube([(x,1.47,.36),(x,1.47+h*.6,.36),(x,1.47+h,.36)],[.034 if c=='wax' else .062,.032 if c=='wax' else .070,.028 if c=='wax' else .036],8),c,bias=.6)
    m.add(tube([(1.18,.0,.52),(1.10,.86,.26)],[.016]*2,5),'iron',bias=1.6)
def table(m):             # bread, a jug, a candle, five cups: one too many, or one missing
    m.add(box((0,.72,0),(.98,.045,.46),bev=.12),'wood',bias=1.4); [m.add(box((0,.767,z),(.96,.004,.006)),'ink') for z in (-.15,.15)]
    for x in (-.78,.78):
        for z in (-.32,.32): m.add(tube([(x,.70,z),(x*1.04,0,z*1.08)],[.055,.045],6),'wood',bias=.7)
    m.add(box((0,.22,0),(.78,.03,.03)),'wood',bias=.6); m.add(ell((-.28,.82,.05),(.20,.085,.13)),'must',bias=.9); m.add(ell((-.12,.80,.10),(.06,.05,.09)),'wax',bias=-.4); m.add(tube([(.30,.77,-.12),(.30,.86,-.12),(.30,.98,-.12),(.30,1.03,-.12)],[.075,.105,.075,.085],10),'bronze',bias=1.2); m.add(tube([(.38,.96,-.12),(.46,.92,-.12),(.40,.83,-.12)],[.016]*3,5),'bronze',bias=1.4)
    [m.add(tube([(x,.77,z),(x,.86,z)],[.040,.046],8),'wood',bias=2.) for x,z in ((-.70,.25),(-.62,-.24),(.05,-.26),(.62,.20),(.12,.27))]; m.add(tube([(.58,.77,-.14),(.58,.79,-.14)],[.09,.09],9),'iron',bias=1.4); m.add(tube([(.58,.78,-.14),(.58,.95,-.14)],[.036,.030],7),'wax',bias=.6); m.add(tube([(.58,.96,-.14),(.585,1.03,-.14),(.58,1.10,-.14)],[.012,.026,.002],7),'fire',bias=2.4)
def boards(m):            # the bare table
    m.add(box((0,.72,0),(.98,.045,.46),bev=.12),'wood',bias=1.1); [m.add(box((0,.767,z),(.96,.004,.006)),'ink') for z in (-.15,.15)]; m.add(box((0,.22,0),(.78,.03,.03)),'wood',bias=.6)
    [m.add(tube([(x,.70,z),(x*1.04,0,z*1.08)],[.055,.045],6),'wood',bias=.7) for x in (-.78,.78) for z in (-.32,.32)]
def table_alms(m):        # loaves in a row for whoever comes, a basket, a stack of bowls; one loaf is gone
    boards(m); [m.add(ell((-.74+.27*k,.83,-.10),(.115,.075,.15)),'must',bias=.7+.3*(k%2)) for k in (0,1,3)]; [m.add(box((-.74+.27*k,.895,-.10),(.07,.006,.012),(0,30,0)),'wax',bias=.2) for k in (0,1,3)]
    m.add(tube([(.60,.77,-.05),(.60,.88,-.05),(.60,.95,-.05)],[.16,.21,.20],12),'wicker',bias=.8); [m.add(ell((.60+a,.97,-.05+b),(.075,.065,.075)),'apple',bias=.6) for a,b in ((-.08,-.05),(.08,-.03),(.0,.08))]
    for k in range(4): m.add(tube([(-.30,.77+.032*k,.24),(-.30,.80+.032*k,.24)],[.075,.105],10),'bone',bias=.3+.5*(k%2))
    [m.add(tube([(x,.77,z),(x,.80,z)],[.07,.10],10),'bone',bias=.9) for x,z in ((.05,.24),(.36,.28))]
def table_linen(m):       # where they bound up wounds: rolls of linen, a bowl, a strip that hangs down, herbs, a candle
    boards(m); m.add(box((-.45,.772,.0),(.40,.008,.36)),'wax',bias=.2); m.add(box((-.62,.60,.468),(.12,.17,.008),(0,0,3)),'wax',bias=-.1)
    for x,z,y in ((-.70,-.16,.83),(-.52,-.16,.83),(-.61,-.16,.94)): m.add(tube([(x,y,z-.11),(x,y,z+.11)],[.075,.075],10),'wax',bias=.9); m.add(ell((x,y,z+.112),(.03,.03,.006)),'bone',bias=-1.)
    m.add(tube([(.12,.77,.08),(.12,.84,.08),(.12,.87,.08)],[.12,.20,.21],14),'bronze',bias=.8); m.add(ell((.12,.862,.08),(.17,.012,.17)),'glassb',bias=.4); m.add(box((.33,.79,.22),(.10,.012,.05),(0,24,0)),'gore',bias=.4)
    [m.add(tube([(.62+.05*k,.78,.20-.03*k),(.70+.05*k,.80,-.02-.03*k),(.72+.06*k,.80,-.20)],[.012,.020,.006],5),'moss',bias=.6+.3*(k%2)) for k in range(5)]
    m.add(tube([(-.18,.77,-.22),(-.18,.93,-.22)],[.036,.030],7),'wax',bias=.6); m.add(tube([(-.18,.94,-.22),(-.175,1.01,-.22),(-.18,1.08,-.22)],[.012,.026,.002],7),'fire',bias=2.4)
def bench(m): m.add(box((0,.42,0),(.90,.04,.16),bev=.2),'wood',bias=1.2); [m.add(box((x,.20,0),(.04,.20,.13)),'wood',bias=.5) for x in (-.66,.66)]
def stool(m): m.add(tube([(0,.42,0),(0,.49,0)],[.20,.21],11),'wood',bias=1.5); [m.add(tube([(.12*np.sin(a),.43,.12*np.cos(a)),(.21*np.sin(a),0,.21*np.cos(a))],[.030,.026],5),'wood',bias=.8) for a in (.4,2.5,4.6)]
def bunk(m):              # somebody has got up in a hurry
    m.add(box((0,.24,0),(1.0,.14,.46),bev=.08),'wood',bias=.6); m.add(ell((0,.42,0),(.96,.11,.42),pw=4),'linen',bias=1.6); m.add(ell((-.70,.53,0),(.22,.085,.32),pw=3),'wax',bias=-.3); m.add(ell((.28,.50,.04),(.62,.10,.45),pw=3.6),'red',bias=-.2); [m.add(box((x,.555,.04),(.035,.052,.40),bev=.3),'capeb',bias=1.4) for x in (.0,.25,.5)]; m.add(ell((-.26,.58,.20),(.13,.06,.26),(0,24,0)),'red',bias=.8)
    for x in (-.98,.98): m.add(box((x,.44 if x>0 else .56,0),(.05,.44 if x>0 else .56,.48),bev=.1),'wood',bias=1.)
def anvil(m):             # on an oak block; the hammer lies where she left it
    m.add(tube([(0,0,0),(0,.42,0)],[.27,.25],11),'wood',bias=.7); m.add(tube([(0,.12,0),(0,.18,0)],[.275,.275],11),'iron',bias=1.2); m.add(box((0,.47,0),(.19,.06,.12),bev=.2),'iron',bias=.8); m.add(box((0,.57,0),(.10,.07,.08),bev=.1),'iron',bias=.6); m.add(box((.02,.69,0),(.27,.065,.105),bev=.12),'iron',bias=1.6); m.add(tube([(-.24,.70,0),(-.38,.71,0),(-.52,.73,0)],[.085,.055,.006],8),'iron',bias=1.7); m.add(tube([(.12,.77,.02),(-.12,.775,.10)],[.016]*2,5),'wood',bias=2.); m.add(box((.14,.79,.01),(.035,.035,.07),(0,18,0),bev=.2),'steel',bias=.2)
def workbench(m):         # what is cracked and waits
    m.add(box((0,.74,0),(1.0,.05,.36),bev=.1),'wood',bias=1.1); [m.add(box((x,.35,0),(.06,.35,.30)),'wood',bias=.5) for x in (-.82,.82)]; m.add(box((0,.18,0),(.82,.025,.30)),'wood',bias=.7); m.add(tube([(-.62,.80,.0),(-.62,.86,.0),(-.62,.99,.0),(-.62,1.10,.0),(-.62,1.13,0)],[.19,.175,.125,.09,.03],13),'bronze',bias=1.4); m.add(tube([(-.55,.82,.165),(-.60,.92,.145),(-.54,1.0,.115)],[.010]*3,4),'ink')
    m.add(box((-.12,.83,-.10),(.10,.05,.09),bev=.2),'iron',bias=1.4); [m.add(tube([(.12+.13*k,.80,.16),(.18+.13*k,.80,-.14)],[.016,.014],5),['wood','iron'][k%2],bias=1.8) for k in range(4)]; m.add(slab([(-.05,0),(.05,0),(.045,.62),(0,.72),(-.045,.62)],.015,(.86,.82,.12),(-90,64,0),bevel=.4),'steel',bias=.6,flat=True); [m.add(tube([(x,.21,z),(x,.40,z)],[.10,.12],9),c,bias=.8) for x,z,c in ((-.5,.05,'wicker'),(.1,.0,'char'),(.5,.08,'bronze'))]
def rug(m):               # rags, plaited round and round
    for k,(c,b) in enumerate((('red',-.6),('wicker',-.4),('capeb',1.2),('sack',-.8),('red',.0),('plumcloth',.2))): q=1.0-.155*k; m.add(ell((0,.0,0),(1.35*q,.018+.006*k,.92*q),nu=26,nv=5),c,bias=b)
def woodpile(m):
    r=np.random.default_rng(830); [(m.add(tube([(-.52+.21*i+(.1 if j%2 else 0),.10+.165*j,-.20),(-.52+.21*i+(.1 if j%2 else 0),.10+.165*j,.22+r.uniform(-.04,.04))],[.098]*2,8),'bark',bias=r.uniform(.3,1.4)),m.add(ell((-.52+.21*i+(.1 if j%2 else 0),.10+.165*j,.255),(.076,.076,.012),nu=9,nv=4),'sack',bias=r.uniform(-.8,.4))) for j in range(4) for i in range(6-j)]
def herbs(m):             # hang from a beam overhead; put it against the wall
    m.add(tube([(-1.0,2.30,.35),(1.0,2.30,.35)],[.035]*2,6),'wood',bias=1.2); r=np.random.default_rng(840)
    for k,x in enumerate(np.linspace(-.85,.85,7)): c=['moss','wheat','plumcloth','moss','leafgold','wheat','moss'][k]; L=r.uniform(.24,.40); m.add(tube([(x,2.30,.35),(x,2.20,.36)],[.008]*2,4),'sack',bias=1.); [m.add(tube([(x,2.21,.36),(x+a*.10,2.21-L*.55,.36+.05*b),(x+a*.14,2.21-L,.36+.06*b)],[.018,.045,.006],5),c,bias=r.uniform(-.6,.8)) for a,b in ((-1,.2),(0,1),(1,.1),(.4,-.6))]
def trapdoor(m):          # the stair down: an opening with a rail on two sides, light from below
    m.add(box((0,.012,0),(.80,.012,.98)),'ink',bias=1.); [m.add(box((0,.02-.0*k,-.80+.30*k),(.70,.012,.12),bev=.1),'wood',bias=1.9-.42*k) for k in range(5)]
    for x in (-.86,.86): m.add(box((x,.05,0),(.07,.05,1.05),bev=.15),'wood',bias=1.3)
    m.add(box((0,.05,1.02),(.92,.05,.07),bev=.15),'wood',bias=1.4); [m.add(tube([(x,.05,z),(x,.92,z)],[.045,.040],6),'wood',bias=1.1) for x,z in ((-.86,-1.0),(-.86,0),(-.86,1.02),(.86,1.02),(0,1.02))]; m.add(tube([(-.86,.90,-1.05),(-.86,.92,1.02),(.90,.90,1.02)],[.045]*3,6,up=(0,1,0)),'wood',bias=1.7); m.add(tube([(-.86,.50,-1.0),(-.86,.50,1.02),(.86,.50,1.02)],[.026]*3,5,up=(0,1,0)),'wood',bias=.9)
def manger(m):            # Penny's corner: straw, a rack
    r=np.random.default_rng(850); [m.add(tube([(x,.03,z),(x+.24*np.cos(a),.05,z+.24*np.sin(a))],[.020,.010],4),'straw',bias=r.uniform(-1.6,-.2)) for x,z,a in zip(r.normal(0,.55,70),r.normal(.35,.32,70),r.uniform(0,6.28,70))]; m.add(box((0,.42,-.30),(.72,.05,.20),bev=.1),'wood',bias=.8); m.add(box((0,.62,-.10),(.74,.16,.035),bev=.1),'wood',bias=1.2); [m.add(box((x,.36,-.28),(.05,.42,.20)),'wood',bias=.7) for x in (-.72,.72)]; [m.add(ell((r.uniform(-.55,.55),.70+r.uniform(0,.08),-.28),(.17,.09,.13),nu=8,nv=6),'straw',bias=r.uniform(-1.2,-.1)) for _ in range(9)]
def kettle_stool(m): stool(m); m.add(ell((0,.60,0),(.12,.10,.12)),'bronze',bias=1.); m.add(tube([(.10,.60,0),(.19,.66,0)],[.022,.016],5),'bronze',bias=1.4)
# ---------------------------------------------------------------- what people have brought with them
Q8=[(.62,.0),(.34,.0),(.0,.0),(-.34,.0),(-.62,.0),(.40,.52),(.0,.52),(-.40,.52)]      # places of the eight candles of the hearse: x, height above the lower rail (view/area.rs knows them too)
def hearse(m):            # an iron frame with eight spikes. For every place that has its bells back a candle is lit
    [m.add(tube([(q*.10,.98,0),(q*.16,.30,z*.14),(q*.34,.02,z*.30)],[.034,.034,.050],6),'iron',bias=1.2) for q in (1,-1) for z in (1,-1)]; m.add(tube([(0,.90,0),(0,1.62,0),(0,1.92,0)],[.040,.034,.010],7),'iron',bias=1.6); m.add(ell((0,1.94,0),(.045,.07,.045)),'gold',bias=.6)
    for w,y in ((.68,1.02),(.46,1.54)): m.add(tube([(-w,y+.03,0),(-w*.9,y,0),(w*.9,y,0),(w,y+.03,0)],[.012,.034,.034,.012],6),'iron',bias=2.)
    m.add(tube([(-.60,1.02,0),(-.22,1.40,0),(0,1.54,0)],[.020]*3,5),'iron',bias=1.2); m.add(tube([(.60,1.02,0),(.22,1.40,0),(0,1.54,0)],[.020]*3,5),'iron',bias=1.2)
    r=np.random.default_rng(900)
    for x,y in Q8: m.add(tube([(x,1.05+y,0),(x,1.075+y,0),(x,1.09+y,0)],[.020,.075,.070],9),'iron',bias=2.4); m.add(tube([(x,1.09+y,0),(x,1.27+y,0)],[.036,.030],8),'wax',bias=.5); m.add(tube([(x,1.27+y,0),(x,1.295+y,0)],[.007]*2,4),'ink'); m.add(ell((x+.02*r.normal(),1.10+y,.03),(.045,.022,.030),nu=8,nv=5),'wax',bias=-.4)
def wax_table(m):         # Maud's: a vat over embers, dipped candles that hang in pairs, moulds
    m.add(box((0,.60,0),(.95,.045,.36),bev=.1),'wood',bias=1.2); [m.add(box((x,.29,z),(.05,.29,.05)),'wood',bias=.4) for x in (-.84,.84) for z in (-.26,.26)]
    m.add(tube([(-.58,.645,.02),(-.58,.70,.02),(-.58,.93,.02),(-.58,.96,.02)],[.15,.21,.23,.24],14),'bronze',bias=.6); m.add(ell((-.58,.955,.02),(.20,.014,.20),nu=14,nv=4),'wax',bias=.9); m.add(tube([(-.50,.95,.06),(-.36,1.18,.12)],[.016,.012],5),'wood',bias=1.6)
    for x in (-.12,.86): m.add(tube([(x,.64,-.14),(x,1.32,-.14)],[.028,.022],6),'wood',bias=.9)
    for z,y in ((-.14,1.30),(.0,1.24)):
        m.add(tube([(-.16,y,z),(.90,y,z)],[.018]*2,5),'wood',bias=1.8)
        for k in range(8): x=-.04+.125*k; m.add(tube([(x,y-.02,z+.02),(x,y-.05,z+.02),(x,y-.30-.03*(k%3==0),z+.02)],[.005,.018,.030],6),'wax',bias=.9-.5*(k%2))
    [m.add(box((.20+.13*k,.67,.22),(.045,.030,.10),bev=.1),'leather',bias=1.2) for k in range(3)]; m.add(ell((.70,.68,.18),(.10,.045,.08)),'wax',bias=.2)
def osk_shelf(m):         # bottles, books, a skull he talks to; everything labelled, nothing where the label says
    m.add(box((0,.62,-.10),(.78,.62,.05)),'wood',bias=-1.4); [m.add(box((x,.62,.02),(.04,.64,.17),bev=.1),'wood',bias=1.) for x in (-.78,.78)]; r=np.random.default_rng(910)
    for y in (.10,.52,.94,1.26): m.add(box((0,y,.03),(.80,.024,.18),bev=.15),'wood',bias=1.5)
    for y in (.12,.54,.96):
        x=-.68
        while x<.66:
            k=r.random(); w=r.uniform(.035,.055)
            if k<.55: c=['glassb','soul','red','gold','bronze','sky'][int(r.integers(6))]; m.add(tube([(x+w,y,.10),(x+w,y+.15,.10),(x+w,y+.19,.10),(x+w,y+.25,.10)],[w,w,w*.4,w*.45],8),c,bias=.8 if c!='soul' else -.6); x+=2*w+.03
            elif k<.9: h=r.uniform(.20,.28); m.add(box((x+.03,y+h/2,.08),(.027,h/2,.09)),['red','leather','capeb','moss','must'][int(r.integers(5))],bias=r.uniform(-.2,1.)); x+=.07
            else: x+=.10
    m.add(ell((-.34,1.38,.04),(.095,.10,.105)),'bone',bias=.2); [m.add(ell((-.34+q*.036,1.39,.135),(.024,.026,.02)),'ink') for q in (1,-1)]; m.add(tube([(.30,1.28,.04),(.30,1.42,.04),(.30,1.46,.04),(.30,1.54,.04)],[.09,.09,.03,.035],10),'glassb',bias=1.2); m.add(box((.02,1.32,.05),(.13,.035,.10),(0,18,0),bev=.1),'red',bias=.4); m.add(box((.03,1.38,.05),(.11,.028,.09),(0,-9,0),bev=.1),'must',bias=.8)
def tool_wall(m):         # Tamsin's: every tool on its nail; the spoons she makes from what is left over
    m.add(box((0,1.02,-.05),(.95,.42,.03),bev=.05),'wood',bias=-.2); [m.add(box((0,.70+.32*k,-.02),(.95,.018,.012)),'wood',bias=1.4) for k in range(3)]
    for x,L,c in ((-.80,.34,'iron'),(-.62,.28,'iron'),(-.42,.38,'steel')): m.add(tube([(x,1.34,.01),(x,1.34-L,.02)],[.016,.018],5),'wood',bias=1.8); m.add(box((x,1.36,.02),(.075,.045,.045),bev=.15),c,bias=1.6)
    m.add(tube([(-.20,1.36,.01),(-.16,1.10,.02),(-.22,.82,.02)],[.012,.020,.012],5),'iron',bias=2.); m.add(tube([(-.10,1.36,.01),(-.14,1.10,.02),(-.08,.82,.02)],[.012,.020,.012],5),'iron',bias=2.)
    m.add(tube([(.12+.13*np.sin(t),1.16+.14*np.cos(t),.01) for t in np.linspace(-2.5,2.5,11)],[.026]*11,5),'iron',bias=1.8)
    for k in range(6): x=.40+.095*k; m.add(tube([(x,1.36,.01),(x,1.16,.02)],[.010,.012],5),'steel',bias=1.2); m.add(ell((x,1.11,.03),(.032,.050,.014)),'steel',bias=2.)
    m.add(box((0,.42,.04),(.62,.18,.16),bev=.08),'wood',bias=.8); [m.add(box((x,.42,.045),(.03,.19,.165)),'iron',bias=1.4) for x in (-.42,.42)]; m.add(box((0,.62,.04),(.64,.03,.17),bev=.2),'wood',bias=1.6)
def dresser(m):           # seen from above as it stands along the side wall: plates, a cheese, bread, a jug with asters
    m.add(box((0,.42,0),(.20,.42,1.05),bev=.05),'wood',bias=.3); m.add(box((0,.86,0),(.25,.035,1.10),bev=.1),'wood',bias=1.6); [m.add(box((.205,.42,z),(.010,.30,.28),bev=.1),'wood',bias=1.1) for z in (-.68,0,.68)]
    for k in range(4): m.add(ell((.0,.905+.022*k,-.82),(.135-.004*k,.012,.135),nu=14,nv=4),'linen',bias=1.2-.5*(k%2))
    m.add(tube([(0,.895,-.40),(0,1.0,-.40)],[.14,.14],14),'gold',bias=-.4); m.add(ell((.03,.96,.0),(.12,.07,.19)),'wicker',bias=.8); [m.add(box((.03,1.02,-.09+.09*k),(.06,.010,.012)),'wax',bias=.0) for k in range(3)]
    m.add(tube([(0,.895,.42),(0,.98,.42),(0,1.07,.42),(0,1.12,.42)],[.06,.10,.07,.075],10),'glassb',bias=.8); r=np.random.default_rng(920); [m.add(ell((r.normal(0,.07),1.20+r.uniform(0,.12),.42+r.normal(0,.08)),(.035,.030,.035),nu=7,nv=5),['heather','heather','wax','gold'][i%4],bias=r.uniform(-.2,1.)) for i in range(11)]; [m.add(tube([(0,1.10,.42),(r.normal(0,.05),1.22,.42+r.normal(0,.06))],[.008]*2,4),'moss',bias=1.) for _ in range(6)]
    [m.add(tube([(x,.895,z),(x,.97,z)],[.040,.046],8),'bronze',bias=.6) for x,z in ((.06,.78),(-.08,.84),(.02,.95))]
def bedroll(m,c='capeb',b=.6):          # straw mattress, a blanket thrown back, a bundle for a pillow
    m.add(box((0,.07,0),(.42,.07,.88),bev=.3),'sack',bias=.4); m.add(box((.02,.13,.20),(.44,.045,.64),(0,3,0),bev=.35),c,bias=b); m.add(box((.06,.17,-.36),(.40,.030,.14),(0,8,3),bev=.35),c,bias=b+.9); m.add(ell((0,.18,-.70),(.25,.09,.14)),'linen',bias=1.1)
    [m.add(box((.02,.178,.20+.18*k),(.435,.004,.022),(0,3,0)),'sack',bias=1.) for k in (-1,1,2)]
def dog_bed(m):           # a basket with an old cloak in it, a bone
    r=np.random.default_rng(930); [m.add(tube([(.42*np.sin(t),.05+.045*j,.32*np.cos(t)) for t in np.linspace(0,6.2832,19)],[.034]*19,5),'wicker',bias=.4+.6*(j%2)) for j in range(3)]; m.add(ell((0,.07,0),(.37,.07,.27)),'plumcloth',bias=.4); m.add(ell((-.12,.12,.04),(.18,.05,.13),(0,30,0)),'plumcloth',bias=1.1); m.add(tube([(.12,.15,.10),(.27,.15,.16)],[.018]*2,5),'bone',bias=1.); [m.add(ell((x,.15,z),(.030,.026,.030),nu=7,nv=5),'bone',bias=1.) for x,z in ((.11,.085),(.13,.12),(.27,.145),(.28,.18))]
def runner(m):            # a long mat of rags, 4.6 m
    r=np.random.default_rng(940); C=['wicker','red','sack','capeb','wicker','plumcloth','red','sack','must','capeb']
    for k in range(46): x=-2.25+.10*k; m.add(box((x,.012,r.normal(0,.012)),(.050,.012,.72)),C[(k//2+k//7)%10],bias=r.uniform(-1.0,-.1))
    [m.add(box((q*2.36,.010,-.68+.085*k),(.05,.008,.012)),'sack',bias=.6) for q in (1,-1) for k in range(17)]
def toys(m):              # a horse, a cart, three knights and a bowl as small as theirs; somebody has been called away to eat
    m.add(box((0,.13,0),(.10,.045,.035),(0,30,0),bev=.2),'wood',bias=1.8); m.add(box((.07,.20,-.05),(.030,.055,.024),(0,30,20),bev=.2),'wood',bias=1.8); [m.add(tube([(x,.0,z),(x*.9,.11,z*.9)],[.012]*2,4),'wood',bias=1.) for x,z in ((.08,-.02),(.05,-.07),(-.05,.06),(-.08,.02))]
    m.add(box((-.34,.09,.10),(.10,.035,.065),(0,-20,0),bev=.1),'red',bias=.4); [m.add(tube([(-.34+dx,.05,.10+dz-.01),(-.34+dx,.05,.10+dz+.01)],[.045]*2,9),'wood',bias=1.4) for dx in (-.07,.07) for dz in (-.08,.08)]
    for x,z,c in ((.30,.14,'capeb'),(.40,.02,'red'),(.36,-.16,'gold')): m.add(tube([(x,0,z),(x,.10,z)],[.032,.022],7),c,bias=.6); m.add(ell((x,.125,z),(.022,.026,.022),nu=7,nv=5),'wax',bias=.6)
    m.add(tube([(.05,0,.26),(.05,.02,.26),(.05,.05,.26)],[.028,.046,.054],9),'wood',bias=1.6); m.add(ell((.05,.05,.26),(.044,.004,.044),nu=8,nv=3),'ink')
if __name__=='__main__':
    M=dict(inn_wall=lambda m:inn_wall(m,0),inn_window=lambda m:inn_wall(m,1),inn_shelf=lambda m:inn_wall(m,2),inn_pegs=lambda m:inn_wall(m,3),inn_side=inn_side,inn_rail=inn_rail)
    P=dict(hearth=hearth,table=table,bench=bench,stool=stool,bunk=bunk,anvil=anvil,workbench=workbench,rug=rug,trestle_table=table,table_alms=table_alms,table_linen=table_linen,pallet=bunk,kettle=kettle_stool,woodpile=woodpile,herbs=herbs,trapdoor=trapdoor,manger=manger,kettle_stool=kettle_stool,
        hearse=hearse,wax_table=wax_table,osk_shelf=osk_shelf,tool_wall=tool_wall,dresser=dresser,bedroll=bedroll,bedroll_b=lambda m:bedroll(m,'plumcloth',.3),bedroll_c=lambda m:bedroll(m,'moss',.6),dog_bed=dog_bed,runner=runner,toys=toys)
    for n,b in M.items(): weapon(n,b,False)
    for n,b in P.items(): weapon(n,b)
