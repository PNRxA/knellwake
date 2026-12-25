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
if __name__=='__main__':
    M=dict(inn_wall=lambda m:inn_wall(m,0),inn_window=lambda m:inn_wall(m,1),inn_shelf=lambda m:inn_wall(m,2),inn_pegs=lambda m:inn_wall(m,3),inn_side=inn_side,inn_rail=inn_rail)
    P=dict(hearth=hearth,table=table,bench=bench,stool=stool,bunk=bunk,anvil=anvil,workbench=workbench,rug=rug,trestle_table=table,pallet=bunk,kettle=kettle_stool,woodpile=woodpile,herbs=herbs,trapdoor=trapdoor,manger=manger,kettle_stool=kettle_stool)
    for n,b in M.items(): weapon(n,b,False)
    for n,b in P.items(): weapon(n,b)
