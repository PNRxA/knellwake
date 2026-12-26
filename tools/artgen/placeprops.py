"""What tells the last places of act 1 apart: the almonry (houses, washing, barrels, the oven), the scriptorium (walls of books, lamps, desks),
the undercroft (pillars and vaults), the court of the belfry (frames with bells, ropes). North walls are bays of 2.25 m like everywhere."""
import numpy as np
from kit import *
from figures import weapon
from graveprops import courses, ivy
from laneprops import lay, wheel
from homeprops import inn_wall
A=np.array; PI=np.pi; BAY=2.25; box=cube; RNG=np.random.default_rng
def ring(m,c,R,w,ramp,bias=0,n=21,ax='y'):
    c=A(c,float); f={'y':lambda t:(R*np.sin(t),0,R*np.cos(t)),'z':lambda t:(R*np.sin(t),R*np.cos(t),0),'x':lambda t:(0,R*np.sin(t),R*np.cos(t))}[ax]; m.add(tube([c+f(t) for t in np.linspace(0,2*PI,n)],[w]*n,5),ramp,bias=bias)
# ---------------------------------------------------------------- almonry
def barrel(m):
    n=14; r=RNG(1000)
    for i in range(n): a,b=2*PI*i/n+.02,2*PI*(i+1)/n-.02; R=[(.0,.235),(.22,.300),(.44,.318),(.66,.300),(.88,.235)]; V=[(q*np.sin(t),y,q*np.cos(t)) for y,q in R for t in (a,b)]; F=[f for k in range(4) for f in ([2*k,2*k+1,2*k+3],[2*k,2*k+3,2*k+2])]; m.add((A(V),A(F)),'wood',bias=r.choice((.6,1.1,1.6)),flat=False)
    [ring(m,(0,y,0),q,.018,'iron',1.4) for y,q in ((.10,.268),(.27,.312),(.61,.312),(.78,.268))]; m.add(tube([(0,.84,0),(0,.845,0)],[.225,.225],14),'wood',bias=1.9); [m.add(box((x,.852,0),(.004,.003,.21)),'ink') for x in (-.09,.0,.09)]; m.add(ell((.10,.86,.09),(.028,.018,.028),nu=7,nv=5),'wood',bias=.4)
def stave(m): m.add(tube([(-.30,0,0),(0,.05,0),(.30,0,0)],[.050,.062,.050],6,flat=.35),'wood',bias=1.3)
def hoop(m): ring(m,(0,0,0),.29,.020,'iron',1.6,17)
def wash_line(m):         # 3.4 m of it: sheets, a habit, stockings; the wind has got into them
    r=RNG(1010); [m.add(tube([(x,-.05,0),(x*1.02,1.95,0)],[.045,.034],6),'wood',bias=1.1) for x in (-1.7,1.7)]; f=lambda t:A([-1.7+3.4*t,1.86-.22*4*t*(1-t),0]); m.add(tube([f(t) for t in np.linspace(0,1,11)],[.012]*11,4),'sack',bias=.8)
    x=.05
    for w,L,c,b in ((.24,1.15,'wax',-.1),(.13,.72,'sack',-.8),(.25,1.25,'linen',2.4),(.08,.50,'red',-.3),(.17,.95,'wax',-.6)):
        n,k=7,6; V=[];F=[]
        for j in range(k):
            for i in range(n): p=f(x+w*i/(n-1)); v=j/(k-1); V.append(p+A([.05*np.sin(3*v+i),-L*v,.16*np.sin(v*2.4+i*1.1)*v+.22*v*v]))
        for j in range(k-1):
            for i in range(n-1): a=j*n+i; F+=[[a,a+1,a+n+1],[a,a+n+1,a+n]]
        m.add((A(V),A(F)),c,bias=b); [m.add(tube([f(x+w*q)+(0,.05,0),f(x+w*q)-(0,.06,0)],[.012,.012],4),'wood',bias=2.) for q in (.12,.88)]; x+=w+.03
def beehive(m): [m.add(tube([(0,.30+.075*i,0),(0,.375+.075*i,0)],[R,R*.97],16),'must',bias=(.2,.9)[i%2]) for i,R in enumerate((.27,.285,.28,.26,.225,.17,.10))]; m.add(box((0,.27,0),(.33,.03,.30),bev=.15),'wood',bias=1.2); [m.add(box((x,.12,z),(.03,.13,.03)),'wood',bias=.6) for x in (-.24,.24) for z in (-.2,.2)]; m.add(ell((0,.36,.275),(.055,.035,.02)),'ink'); [m.add(ell(p,(.012,.010,.014),nu=5,nv=4),'gold',bias=1.) for p in ((.10,.42,.33),(-.08,.52,.34),(.04,.62,.30),(.2,.7,.2))]
def great_oven(m):        # a dome of brick as big as a cart; the mouth glows
    r=RNG(1020); m.add(box((0,.38,.0),(1.35,.38,.95),bev=.05),'wall',bias=.4); m.add(box((0,.80,.05),(1.42,.05,1.02),bev=.15),'wall',bias=1.4); m.add(ell((0,.84,-.05),(1.15,1.05,.85),nu=26,nv=14,cut=(0,1)),'rust',bias=.1)
    for j in range(7):
        t=j/7*PI/2; n=int(18*np.cos(t))+2
        for i in range(n): a=2*PI*(i+.5*(j%2))/n; p=A([1.16*np.cos(t)*np.sin(a),.86+1.06*np.sin(t+.10),-.05+.86*np.cos(t)*np.cos(a)]); np.cos(a)>-.2 and not(abs(p[0])<.50 and p[1]<1.42 and p[2]>.2) and m.add(ell(p,(.145,.062,.05),(-57*t*np.cos(a),a*57,0),pw=4,nu=8,nv=5),'rust',bias=r.choice((-.6,.3,1.,1.5)))
    m.add(tube([(-.46,.84,.80),(-.46,1.08,.80),(-.32,1.34,.76),(0,1.46,.72),(.32,1.34,.76),(.46,1.08,.80),(.46,.84,.80)],[.085]*7,6),'wall',bias=1.2); m.add(slab([(-.42,.0),(.42,.0),(.42,.24),(.28,.48),(0,.58),(-.28,.48),(-.42,.24)],.02,(0,.85,.70)),'fire',bias=-.9,flat=True); [m.add(tube([(x,.87,.74),(x+.03,.87+h*.5,.74),(x,.87+h,.74)],[.08,.06,.004],6),'fire',bias=1.8) for x,h in ((-.22,.22),(-.04,.36),(.16,.28))]
    m.add(box((0,2.35,-.35),(.30,.75,.26),bev=.05),'wall',bias=.3); m.add(box((0,3.08,-.35),(.38,.07,.34),bev=.2),'wall',bias=1.2); m.add(tube([(1.25,.0,.95),(1.02,1.75,.70)],[.024,.022],5),'wood',bias=1.6); m.add(slab([(-.16,0),(.16,0),(.18,.30),(0,.42),(-.18,.30)],.015,(1.00,1.72,.70),(-8,0,8)),'wood',bias=1.9,flat=True); [m.add(ell((-.85+.24*i,.92,.86),(.115,.065,.085)),'must',bias=b) for i,b in enumerate((.8,1.2))]
def house(m,v=0):         # the wall of a house, 2.9 m high: stone below, timber above; v 0 plain, 1 a lit window, 2 a door
    r=RNG(1030+v); m.add(box((0,1.4,-.14),(BAY/2,1.4,.06)),'sack',bias=-1.7); hole=(lambda x,y:abs(x)<.52 and y<2.0) if v==2 else (lambda x,y:False); courses(m,r,-BAY/2,BAY/2,0,1.0,0,.26,skip=hole,d=.13)
    m.add(box((0,1.95,-.05),(BAY/2,.95,.05)),'sack',bias=-.7); [m.add(ell((r.uniform(-1,1),r.uniform(1.2,2.7),-.005),(r.uniform(.10,.26),r.uniform(.05,.12),.012),nu=8,nv=5),'sack',bias=r.choice((-1.6,-.1))) for _ in range(6)]
    for y in (1.05,2.82): m.add(box((0,y,.05),(BAY/2,.085,.12),bev=.12),'wood',bias=.9)
    m.add(box((-BAY/2,1.9,.05),(.09,.92,.11),bev=.12),'wood',bias=.6)
    if v==0: [m.add(box((q*.30,1.92,.02),(.06,.98,.06),(0,0,q*30),bev=.1),'wood',bias=.4) for q in (1,-1)]
    if v==1: m.add(box((.05,1.92,.0),(.40,.42,.02)),'fire',bias=.2); [m.add(box((.05+x,1.92,.04),(.020,.42,.02)),'wood',bias=.2) for x in (-.14,.14)]; m.add(box((.05,1.92,.04),(.40,.018,.02)),'wood',bias=.2); [m.add(box((.05+q*.58,1.92,.08),(.15,.44,.025),(0,q*24,0),bev=.1),'wood',bias=1.3) for q in (1,-1)]; m.add(box((.05,1.45,.12),(.52,.045,.10),bev=.2),'wood',bias=1.5); [m.add(ell((.05+x,1.55,.14),(.07,.07,.06),nu=8,nv=6),'moss',bias=b) for x,b in ((-.3,.2),(-.1,.9),(.14,.3),(.32,.8))]; m.add(ell((-.02,1.62,.16),(.03,.03,.03)),'red',bias=.8)
    if v==2: m.add(box((0,1.0,-.02),(.46,1.0,.04)),'wood',bias=.2); [m.add(box((-.36+.18*i,1.0,.03),(.080,.98,.012),bev=.2),'wood',bias=b) for i,b in enumerate((.3,.8,.5,.9,.4))]; [m.add(box((0,y,.05),(.42,.035,.012)),'iron',bias=1.4) for y in (.45,1.5)]; [m.add(box((q*.55,1.0,.08),(.08,1.02,.12),bev=.12),'wood',bias=1.) for q in (1,-1)]; m.add(box((0,2.05,.10),(.66,.08,.16),bev=.12),'wood',bias=1.4); m.add(box((0,.05,.30),(.56,.06,.20),bev=.15),'wall',bias=1.1); m.add(ell((.28,1.0,.06),(.03,.045,.03)),'iron',bias=2.); m.add(tube([(.74,1.62,.10),(.74,1.70,.26),(.74,1.62,.32)],[.016]*3,5),'iron',bias=1.6); m.add(tube([(.74,1.60,.32),(.74,1.40,.32)],[.055,.05],7),'fire',bias=.8)
def chimney(m): m.add(box((0,.45,0),(.32,.62,.30),bev=.05),'wall',bias=.4); m.add(box((0,1.08,0),(.40,.07,.38),bev=.2),'wall',bias=1.2); [m.add(tube([(x,1.12,0),(x,1.34,0)],[.09,.075],8),'rust',bias=.9) for x in (-.14,.14)]
# ---------------------------------------------------------------- scriptorium
def brick(c,r,e=(0,0,0)):  # six plain sides: there are hundreds of books
    q=A([(-1,-1,-1),(1,-1,-1),(1,1,-1),(-1,1,-1),(-1,-1,1),(1,-1,1),(1,1,1),(-1,1,1)],float)*A(r,float)@rot(e).T+A(c,float); return q,A([[4,5,6],[4,6,7],[1,0,3],[1,3,2],[3,7,6],[3,6,2],[0,4,7],[0,7,3],[5,1,2],[5,2,6]])
SPINES=['red','leather','capeb','bronze','blueblack','must','plumcloth','gold','sack','moss']
def books(m,r,x0,x1,y,z,d=.10,h=(.20,.31),face=1,gap=.10,ramps=SPINES):
    x=x0
    while x<x1-.04:
        w=r.uniform(.045,.100)
        if r.random()<gap: x+=r.uniform(.05,.16); continue
        w=min(w,x1-x); H=r.uniform(*h); c=ramps[int(r.integers(len(ramps)))]; t=(0,0,r.choice((0,0,0,0,9,-7))); m.add(brick((x+w/2,y+H/2,z),(w/2-.004,H/2,d),t),c,bias=r.uniform(-.7,.9),flat=True); r.random()<.22 and m.add(brick((x+w/2,y+H*.72,z+face*(d+.003)),(w/2-.008,.010,.003),t),'gold',bias=.4,flat=True); x+=w
def shelf(m,v=0,wide=BAY,high=3.35):   # a bay of the wall of books, 3.4 m high
    r=RNG(1100+v); m.add(box((0,high/2,-.20),(wide/2,high/2,.05)),'wood',bias=-1.6); [m.add(box((x,high/2,0),(.05,high/2,.17),bev=.1),'wood',bias=1.0) for x in (-wide/2+.03,)]; n=8
    for k in range(n): y=.12+k*(high-.25)/n; m.add(box((0,y,0),(wide/2,.022,.165),bev=.15),'wood',bias=1.3); books(m,r,-wide/2+.09,wide/2-.02,y+.022,.02,gap=.05 if v!=2 else .22)
    m.add(box((0,.06,.03),(wide/2,.06,.19),bev=.1),'wood',bias=.4); m.add(box((0,high-.02,.04),(wide/2+.02,.07,.24),bev=.2),'wood',bias=1.6); m.add(box((0,high+.08,.02),(wide/2,.04,.19),bev=.2),'wood',bias=.8)
    if v==1: [m.add(tube([(q*.17+.35,0,.62),(q*.15+.35,3.0,.20)],[.030,.026],6),'wood',bias=1.8) for q in (1,-1)]; [m.add(tube([(.19,y,.62-.14*y),(.51,y,.62-.14*y)],[.020]*2,5),'wood',bias=1.5) for y in np.arange(.3,2.9,.33)]
    if v==2: [m.add(box((r.uniform(-.8,.8),.03,.45+r.uniform(-.1,.2)),(.10,.025,.13),(0,r.uniform(0,180),0),bev=.1),SPINES[i],bias=.5) for i in range(5)]
def shelf_fall(m,v=0):    # the same bay with a back one gets to see: rough boards, two bars across, wedges
    shelf(m,v); r=RNG(1160+v); n=9
    for i in range(n): m.add(box((-BAY/2+BAY*(i+.5)/n,3.35/2+r.uniform(-.03,.03),-.275),(BAY/n/2-.008,3.35/2-.02,.02),bev=.1),'wood',bias=r.choice((-.3,.2,.6,1.)))
    for y in (.55,1.75,2.90): m.add(box((0,y,-.32),(BAY/2-.03,.075,.03),(0,0,r.uniform(-1.5,1.5)),bev=.1),'wood',bias=1.7); [m.add(ell((x,y,-.352),(.022,.022,.01),nu=6,nv=4),'iron',bias=2.) for x in (-.9,-.3,.3,.9)]
def loose_book(m,c='red'): m.add(box((0,0,0),(.13,.030,.17),bev=.1),c,bias=.4); m.add(box((.012,0,0),(.125,.020,.158)),'wax',bias=.2)
def shelf_side(m):       # a rack like a roof, 2.25 m along z: both sides lean, so that from above one reads the backs of the books
    r=RNG(1110); H=1.42; m.add((A([(-.50,0,-BAY/2),(.50,0,-BAY/2),(.12,H,-BAY/2),(-.12,H,-BAY/2),(-.50,0,BAY/2),(.50,0,BAY/2),(.12,H,BAY/2),(-.12,H,BAY/2)]),A([[0,3,7],[0,7,4],[1,5,6],[1,6,2],[3,2,6],[3,6,7],[4,7,6],[4,6,5]])),'wood',bias=-1.4)
    for q in (1,-1):
        k=Model('k')
        for j in range(3): y=.05+j*.46; k.add(brick((0,y,.05),(BAY/2,.020,.10)),'wood',bias=1.4,flat=True); books(k,r,-BAY/2+.03,BAY/2-.03,y+.020,.05,d=.07,h=(.30,.40),gap=.07)
        k.add(brick((-BAY/2+.02,H/2,.06),(.035,H/2,.11)),'wood',bias=.9,flat=True); lay(m,k,ry(90*q)@rx(-16.5),(q*.49,0,0),floor=-9)
    m.add(box((0,H+.05,0),(.17,.045,BAY/2),bev=.15),'wood',bias=1.7)
def shelf_end(m): m.add(slab([(-.56,0),(.56,0),(.24,1.52),(-.24,1.52)],.07,(0,0,0),bevel=.03),'wood',bias=1.0,flat=True); m.add(slab([(-.40,.25),(.40,.25),(.20,1.28),(-.20,1.28)],.012,(0,0,.075)),'wood',bias=-.2,flat=True); m.add(tube([(0,1.48,0),(0,1.66,0),(0,1.78,0)],[.20,.10,.13],9),'wood',bias=1.7); m.add(box((0,1.45,.10),(.14,.10,.014),bev=.1),'gold',bias=.0); [m.add(box((0,1.48-.05*i,.117),(.085,.007,.003)),'ink') for i in range(2)]; m.add(tube([(0,1.62,.09),(0,1.66,.26),(0,1.56,.30)],[.014]*3,5),'gold',bias=.6); m.add(tube([(0,1.55,.30),(0,1.51,.30)],[.05,.05],8),'gold',bias=.4); m.add(tube([(0,1.54,.30),(0,1.66,.30)],[.026,.022],7),'wax',bias=.5); m.add(tube([(0,1.665,.30),(.003,1.71,.30),(0,1.78,.30)],[.010,.024,.002],7),'fire',bias=2.4)
def shelf_low(m): r=RNG(1120); m.add(box((0,.45,-.12),(BAY/2,.45,.04)),'wood',bias=-1.); [(m.add(box((0,y,0),(BAY/2,.022,.15),bev=.15),'wood',bias=1.3),y<.8 and books(m,r,-BAY/2+.05,BAY/2-.03,y+.022,.02,gap=.12)) for y in (.10,.50,.90)]
def writing_desk(m):      # a slope, an open book, a candle, a stool that has been pushed back
    m.add(box((0,.62,0),(.80,.035,.36),bev=.1),'wood',bias=.9); [m.add(box((q*.70,.31,0),(.05,.31,.30),bev=.08),'wood',bias=.5) for q in (1,-1)]; m.add(box((0,.80,-.04),(.72,.025,.30),(24,0,0),bev=.1),'wood',bias=1.5); [m.add(box((q*.72,.72,-.04),(.03,.11,.28)),'wood',bias=.8) for q in (1,-1)]
    for q in (1,-1): m.add(box((-.10+q*.125,.840,-.02),(.120,.012,.17),(24,0,q*5)),'wax',bias=.8); [m.add(box((-.10+q*.125,.858+.032*(1.5-j)*.9,-.02-.062*(1.5-j)),(.085,.003,.006),(24,0,q*5)),'ink' if j else 'red') for j in range(4)]
    m.add(tube([(.52,.92,-.24),(.52,1.06,-.24)],[.032,.028],7),'wax',bias=.4); m.add(tube([(.52,1.065,-.24),(.523,1.11,-.24),(.52,1.18,-.24)],[.010,.024,.002],7),'fire',bias=2.4); m.add(tube([(.34,.90,-.16),(.34,.97,-.16)],[.032,.026],7),'glassb',bias=.4); m.add(tube([(.34,.97,-.16),(.46,1.22,-.26)],[.005,.018],5,flat=.3),'wax',bias=.8); m.add(box((-.55,.93,-.14),(.10,.05,.13),(24,14,0),bev=.1),'red',bias=.2); m.add(box((-.54,1.01,-.17),(.09,.04,.12),(24,-8,0),bev=.1),'bronze',bias=1.); [m.add(tube([(.06+.13*np.sin(a),.40,.72+.13*np.cos(a)),(.06+.19*np.sin(a),0,.72+.19*np.cos(a))],[.026,.022],5),'wood',bias=.8) for a in (.5,2.6,4.7)]; m.add(tube([(.06,.40,.72),(.06,.45,.72)],[.18,.18],11),'wood',bias=1.5)
def book_pile(m):
    r=RNG(1130)
    for x,z,n in ((-.16,-.05,6),(.18,.05,4),(.02,.26,2)): y=0; [(m.add(box((x+r.normal(0,.015),y+.028,z+r.normal(0,.012)),(.125,.026,.165),(0,r.uniform(-24,24),0),bev=.1),SPINES[int(r.integers(10))],bias=r.uniform(-.2,1.1)),m.add(box((x,y+.028,z+.004),(.119,.018,.168),(0,0,0)),'wax',bias=-.4)) for y in np.arange(n)*.056]
    m.add(box((.40,.10,.16),(.10,.13,.022),(0,-20,-62),bev=.1),'red',bias=.6)
def book_press(m): [m.add(box((q*.42,.75,0),(.07,.75,.10),bev=.08),'wood',bias=.9) for q in (1,-1)]; m.add(box((0,.45,0),(.50,.07,.24),bev=.1),'wood',bias=1.1); m.add(box((0,1.48,0),(.56,.10,.15),bev=.1),'wood',bias=1.4); m.add(tube([(0,.95,0),(0,1.95,0)],[.055,.055],9),'wood',bias=1.8); [m.add(ell((0,1.02+.07*i,0),(.068,.014,.068),(6,0,0),nu=10,nv=5),'wood',bias=2.2) for i in range(6)]; m.add(box((0,.90,0),(.40,.05,.21),bev=.1),'wood',bias=1.2); m.add(tube([(-.42,1.88,.10),(.42,1.88,-.10)],[.026]*2,6),'iron',bias=1.6); [m.add(box((0,.56+.07*i,0),(.24,.030,.17),(0,(-6,5,-2,7)[i],0),bev=.1),c,bias=.6) for i,c in enumerate(('red','sack','bronze','capeb'))]
def great_globe(m):
    m.add(ell((0,1.15,0),(.78,.78,.78),nu=30,nv=20),'sky',bias=-3.4); r=RNG(1140)
    for i in range(34): a,b=r.normal((.4,2.6,4.6)[i%3],.38),r.normal((.35,-.1,.5)[i%3],.28); p=A([np.cos(b)*np.sin(a),np.sin(b),np.cos(b)*np.cos(a)]); m.add(ell(A([0,1.15,0])+p*.775,(r.uniform(.08,.17),r.uniform(.05,.12),.02),(-57*b,57*a,0),nu=9,nv=5),'must' if i%4 else 'moss',bias=r.uniform(-.4,.8))
    ring(m,(0,1.15,0),.90,.045,'gold',-.4,31,'z'); ring(m,(0,1.15,0),.92,.050,'wood',1.4,31); [m.add(tube([(.92*np.sin(a),1.12,.92*np.cos(a)),(.66*np.sin(a),.25,.66*np.cos(a)),(.80*np.sin(a),0,.80*np.cos(a))],[.050,.045,.055],7),'wood',bias=1.) for a in (.6,2.2,3.8,5.4)]; ring(m,(0,.28,0),.62,.030,'wood',.6)
def master_desk(m):       # raised on a step, a canopy behind it; far too many books
    r=RNG(1150); m.add(box((0,.10,.1),(1.7,.10,1.0),bev=.05),'wood',bias=.6); m.add(box((0,.62,0),(1.25,.44,.42),bev=.03),'wood',bias=.4); [m.add(box((x,.64,.43),(.30,.30,.014),bev=.04),'wood',bias=-.4) for x in (-.8,0,.8)]; m.add(box((0,1.09,.02),(1.35,.045,.52),bev=.12),'wood',bias=1.6); m.add(box((0,2.0,-.72),(.85,1.75,.07),bev=.03),'wood',bias=.0); m.add(slab([(-1.05,0),(1.05,0),(.80,.30),(0,.95),(-.80,.30)],.12,(0,3.62,-.62),bevel=.06),'wood',bias=1.2,flat=True); m.add(ell((0,3.95,-.48),(.16,.16,.05)),'gold',bias=.4); [m.add(tube([(q*.80,3.55,-.55),(q*.86,2.6,-.48),(q*.98,1.6,-.42),(q*.92,.9,-.44)],[.10,.13,.10,.15],8,flat=.5),'red',bias=-.5) for q in (1,-1)]
    for x,n in ((-1.05,6),(-.72,4),(.78,7),(1.08,3)): [m.add(box((x+r.normal(0,.012),1.165+.062*i,-.08),(.14,.029,.19),(0,r.uniform(-14,14),0),bev=.1),SPINES[int(r.integers(10))],bias=r.uniform(-.2,1.)) for i in range(n)]
    for q in (1,-1): m.add(box((q*.17,1.165,.10),(.165,.022,.22),(4,0,q*5)),'wax',bias=.8); [m.add(box((q*.17,1.192,.00+.05*j),(.12,.003,.007),(4,0,q*5)),'ink' if j else 'red') for j in range(5)]
    for x,h in ((-.46,.22),(.50,.30)): m.add(tube([(x,1.13,.28),(x,1.13+h,.28)],[.040,.034],7),'wax',bias=.5); m.add(tube([(x,1.14+h,.28),(x+.004,1.20+h,.28),(x,1.30+h,.28)],[.012,.030,.002],7),'fire',bias=2.4)
def candle_stand(m): m.add(tube([(0,0,0),(0,.05,0),(0,.10,0),(0,.95,0),(0,1.00,0)],[.20,.17,.035,.030,.12],10),'iron',bias=1.3); [(m.add(tube([(x,1.0,z),(x,1.0+h,z)],[.030,.026],7),'wax',bias=.5),m.add(tube([(x,1.005+h,z),(x+.003,1.05+h,z),(x,1.13+h,z)],[.010,.025,.002],7),'fire',bias=2.4)) for x,z,h in ((-.07,.03,.16),(.07,.02,.22),(0,-.06,.12))]
def lamp_hang(m):         # a cart wheel with candles, on one rope
    m.add(tube([(0,4.6,0),(0,3.35,0)],[.012]*2,4),'wood',bias=-.2); [m.add(tube([(0,4.62+.16*i,0),(0,4.62+.16*i+.12-.012*i,0)],[.012]*2,4),'wood',bias=-.6-.1*i) for i in range(9)]; ring(m,(0,2.60,0),.50,.050,'wood',1.6,25); m.add(ell((0,2.62,0),(.11,.09,.11)),'wood',bias=1.8)
    for a in np.arange(0,6.2,PI/3): m.add(tube([(0,2.61,0),(.5*np.sin(a),2.60,.5*np.cos(a))],[.026]*2,5),'wood',bias=1.2)
    for a in np.arange(.5,6.2,2*PI/3): m.add(tube([(.48*np.sin(a),2.62,.48*np.cos(a)),(0,3.38,0)],[.012]*2,4),'wood',bias=.6)
    for i,a in enumerate(np.arange(.25,6.2,PI/3)): x,z,h=.5*np.sin(a),.5*np.cos(a),(.13,.19,.10)[i%3]; m.add(tube([(x,2.63,z),(x,2.65+h,z)],[.036,.030],7),'wax',bias=.5); m.add(tube([(x,2.655+h,z),(x,2.71+h,z),(x,2.80+h,z)],[.012,.032,.002],7),'fire',bias=2.4)
def oak_post(m):          # carries the ceiling of the library: a foot of stone, a shaft with a ring, braces that go up into the dark
    m.add(box((0,.12,0),(.34,.12,.34),bev=.14),'wall',bias=.6); m.add(box((0,1.75,0),(.19,1.55,.19),bev=.20),'wood',bias=.9); [m.add(box((0,y,0),(.24,.05,.24),bev=.15),'wood',bias=1.9) for y in (.34,1.12,2.55)]
    for q in (1,-1): m.add(tube([(q*.14,2.55,0),(q*.40,2.95,0),(q*.86,3.28,0)],[.10,.10,.09],6),'wood',bias=1.2)
    m.add(box((0,3.36,0),(1.05,.11,.15),bev=.1),'wood',bias=1.5); m.add(box((0,1.75,.20),(.09,.42,.012),bev=.1),'gold',bias=-.5)
# ---------------------------------------------------------------- undercroft
def vault_pillar(m):      # thick and short: four round shafts in one, above them the ribs go up into the dark
    r=RNG(1200); m.add(box((0,.13,0),(.82,.13,.82),bev=.12),'wall',bias=.5); m.add(tube([(0,.24,0),(0,.36,0),(0,.46,0)],[.78,.76,.62],20),'wall',bias=1.2)
    for a in (PI/4,3*PI/4,5*PI/4,7*PI/4): m.add(tube([(.34*np.sin(a),.4,.34*np.cos(a)),(.34*np.sin(a),2.1,.34*np.cos(a))],[.27,.27],12),'wall',bias=.5)
    m.add(tube([(0,.4,0),(0,2.1,0)],[.44,.44],12),'wall',bias=-.8); [m.add(tube([(0,y,0),(0,y+.035,0)],[.625,.625],20),'wall',bias=-1.7) for y in (.98,1.54)]
    m.add(tube([(0,2.08,0),(0,2.18,0),(0,2.34,0)],[.62,.70,.82],20),'wall',bias=1.4); m.add(box((0,2.42,0),(.80,.09,.80),bev=.10),'wall',bias=1.8)
    up=lambda y:.52+.50*((y-2.5)/1.2)**1.5; cut=[2.50,2.66,2.80,2.92]; y=2.98      # it goes on upwards, and so do the ribs of the vault: darker, then in slices, until the dark has them
    while y<3.75: cut+=[y,y+.075*(3.85-y)/.85]; y+=.13
    P_=list(zip(cut[:4],cut[1:4]))+[(2.92,2.98)]+list(zip(cut[4::2],cut[5::2]))
    for a0,b0 in P_:
        t=(a0-2.5)/1.25; m.add(tube([(0,a0,0),(0,b0,0)],[.50,.50],16),'wall',bias=-.6-1.5*t)
        for q in range(4): a=PI/4+q*PI/2; R1,R2=up(a0),up(b0); m.add(tube([(R1*np.sin(a),a0,R1*np.cos(a)),(R2*np.sin(a),b0,R2*np.cos(a))],[.14,.14],7),'wall',bias=.4-1.3*t)
    [m.add(ell((.52*np.sin(a),y,.52*np.cos(a)),(.16,.13,.10),(0,57*a,0),nu=8,nv=5),'moss',bias=-1.) for a,y in ((.2,.55),(-.7,.75),(1.2,.5))]
def vault_wall(m,v=0):    # rough stones, a rib at the left of every bay, a niche with bones or a drain
    r=RNG(1210+v); m.add(box((0,1.5,-.22),(BAY/2,1.5,.06)),'wall',bias=-2.2); hole=(lambda x,y:abs(x-.05)<.44 and .55<y<1.62-.5*abs(x-.05)) if v==1 else (lambda x,y:False); courses(m,r,-BAY/2,BAY/2,0,3.0,-.02,.36,skip=hole,d=.15); m.add(tube([(-BAY/2,0,.10),(-BAY/2,1.7,.10),(-BAY/2+.12,2.5,.20),(-BAY/2+.45,3.1,.42)],[.17,.16,.15,.13],8),'wall',bias=.8); m.add(tube([(-BAY/2,1.62,.10),(-BAY/2,1.76,.10)],[.22,.23],9),'wall',bias=1.3)
    if v==1: m.add(box((.05,1.0,-.14),(.42,.52,.02)),'ink',bias=1.); m.add(box((.05,.54,.02),(.50,.05,.14),bev=.15),'wall',bias=1.3); [m.add(ell((.05+x,.68,.02),(.095,.100,.095)),'bone',bias=b) for x,b in ((-.26,-.9),(-.02,-.4),(.24,-1.1))]; [m.add(ell((.05+x+q*.035,.69,.105),(.024,.026,.02),nu=6,nv=5),'ink') for x in (-.26,-.02,.24) for q in (1,-1)]
    if v==2: m.add(tube([(.2,1.10,.0),(.2,1.10,.14)],[.17,.17],12),'iron',bias=.6); m.add(ell((.2,1.10,.15),(.13,.13,.02)),'ink'); m.add(tube([(.2,1.02,.16),(.22,.6,.20),(.20,.04,.22)],[.06,.07,.10],7,flat=.4),'water',bias=2.4); [m.add(ell((.2+x,y,.12),(.12,.16,.04),nu=8,nv=6),'moss',bias=-.6) for x,y in ((-.12,.7),(.16,.4),(0,.2))]
def vault_side(m): r=RNG(1220); [m.add(box((r.uniform(-.02,.02),.28+.42*j,-BAY/2+BAY/4*(i+.5)),(.22,.20,BAY/8-.015),bev=.10),'wall',bias=r.choice((-.5,0,.5))) for j in range(3) for i in range(4)]; m.add(box((0,1.38,0),(.27,.07,BAY/2),bev=.15),'wall',bias=1.2)
def vault_low(m): r=RNG(1230); [m.add(box((-BAY/2+BAY/4*(i+.5),.17,0),(BAY/8-.012,.17,.20),(0,r.uniform(-3,3),0),bev=.14),'wall',bias=r.choice((0,.4,.9))) for i in range(4)]
def rubble(m): r=RNG(1240); [m.add(box((r.normal(0,.36),.10+max(0,.30-.5*abs(r.normal(0,.4)))*r.random(),r.normal(0,.26)),tuple(r.uniform(.07,.22,3)),tuple(r.uniform(-40,40,3)),bev=.12),'wall',bias=r.uniform(-.2,1.3)) for _ in range(19)]; [m.add(ell((r.normal(0,.4),.05,r.normal(.1,.3)),(.10,.06,.09),nu=7,nv=5),'moss',bias=-.4) for _ in range(4)]
# ---------------------------------------------------------------- the court of the belfry
def bell_shape(m,c,s,ramp='bronze',b=1.4):
    c=A(c,float); m.add(tube([c+A(p)*s for p in ((0,1.0,0),(0,.94,0),(0,.80,0),(0,.45,0),(0,.14,0),(0,0,0))],[.10*s,.36*s,.44*s,.52*s,.72*s,.86*s],22),ramp,bias=b); ring(m,c+(0,.015*s,0),.86*s,.040*s,ramp,b+.9,25); [ring(m,c+(0,y*s,0),R*s,.020*s,ramp,b-1.2,25) for y,R in ((.22,.68),(.72,.468))]; m.add(ell(c+(0,-.06*s,0),(.09*s,.13*s,.09*s)),'iron',bias=1.4)
def bell_frame(m):        # 4 m high, oak as thick as a man; a bell in it, its wheel and rope
    for q in (1,-1):
        for z in (-.8,.8): m.add(box((q*1.55,1.95,z*.62),(.15,2.05,.15),(z*9,0,q*4),bev=.08),'wood',bias=.8)
        m.add(box((q*1.60,.14,0),(.19,.14,1.05),bev=.1),'wood',bias=.4); m.add(box((q*1.50,3.95,0),(.17,.15,.75),bev=.1),'wood',bias=1.3); m.add(box((q*1.58,1.5,0),(.10,.10,.62),bev=.1),'wood',bias=.5); m.add(box((q*.98,.75,.50),(.09,.95,.08),(0,0,q*48),bev=.1),'wood',bias=.6)
    m.add(box((0,3.95,-.45),(1.75,.14,.13),bev=.1),'wood',bias=.9); m.add(box((0,3.95,.45),(1.75,.14,.13),bev=.1),'wood',bias=1.4); m.add(box((0,.16,.55),(1.7,.13,.12),bev=.1),'wood',bias=1.); m.add(tube([(-1.5,3.55,0),(1.5,3.55,0)],[.14,.14],8),'wood',bias=1.6); [m.add(tube([(x,3.70,0),(x,3.25,0)],[.05]*2,6),'iron',bias=1.6) for x in (-.18,.18)]
    bell_shape(m,(0,2.02,0),1.18); ring(m,(1.18,3.45,0),.72,.050,'wood',1.8,25,'x'); [m.add(tube([(1.18,3.45,0),(1.18,3.45+.70*np.sin(t),.70*np.cos(t))],[.028]*2,5),'wood',bias=1.2) for t in np.arange(0,6.2,.785)]; m.add(tube([(1.18,3.45,.74),(1.20,2.2,.78),(1.16,1.0,.80),(1.22,.50,.84)],[.024,.024,.026,.045],6),'sack',bias=1.4); m.add(tube([(1.17,1.35,.79),(1.17,1.05,.80)],[.045,.045],7),'red',bias=.4)
def scaffold(m):          # 4 m of poles and boards, rope at the knots, a bucket on a hoist
    r=RNG(1300); X=(-2.0,0,2.0)
    for x in X:
        for z in (-.55,.55): m.add(tube([(x+r.normal(0,.03),-.05,z),(x+r.normal(0,.06),4.1+r.uniform(0,.4),z)],[.060,.048],6),'wood',bias=1.2)
        [m.add(tube([(x,y,-.75),(x,y,.75)],[.042]*2,5),'wood',bias=1.) for y in (1.7,3.3)]
    for y in (1.62,3.22): [m.add(tube([(-2.35,y,z),(2.35,y,z)],[.044]*2,5),'wood',bias=1.4) for z in (-.55,.55)]; [m.add(box((r.uniform(-.15,.15),y+.10,-.45+.22*i),(2.2,.022,.10),(0,r.uniform(-1.5,1.5),0),bev=.1),'wood',bias=r.choice((.9,1.5,1.9))) for i in range(5) if not(y>3 and i==4)]
    m.add(tube([(-2.0,.1,.55),(0,3.2,.55)],[.040]*2,5),'wood',bias=.7); m.add(tube([(2.0,.1,.58),(0,3.2,.58)],[.040]*2,5),'wood',bias=.9); [m.add(ell((x,y,z),(.085,.070,.085),nu=8,nv=6),'sack',bias=.8) for x in X for y in (1.64,3.24) for z in (-.55,.55)]
    [m.add(tube([(1.05+q*.17,0,1.05),(1.05+q*.15,3.5,.62)],[.032,.028],6),'wood',bias=1.8) for q in (1,-1)]; [m.add(tube([(.89,y,1.05-.123*y),(1.21,y,1.05-.123*y)],[.020]*2,5),'wood',bias=1.6) for y in np.arange(.3,3.4,.34)]; m.add(tube([(-2.35,4.1,.3),(-2.95,4.2,.3)],[.05]*2,6),'wood',bias=1.); m.add(tube([(-2.9,4.15,.3),(-2.9,1.2,.3)],[.012]*2,4),'sack',bias=1.2); m.add(tube([(-2.9,1.2,.3),(-2.9,.92,.3)],[.15,.11],10),'wood',bias=1.4); m.add(ell((-2.9,1.2,.3),(.12,.05,.12)),'wall',bias=1.)
def rope_lift(m): [m.add(box((q*.62,1.75,-.1),(.10,1.75,.10),bev=.08),'wood',bias=.8) for q in (1,-1)]; m.add(box((0,3.5,-.1),(.85,.12,.14),bev=.1),'wood',bias=1.4); ring(m,(0,3.22,-.1),.24,.055,'wood',1.6,17,'z'); m.add(box((0,.10,.08),(.56,.06,.46),bev=.08),'wood',bias=1.3); [m.add(tube([(x,.14,z),(0,1.7,.0),(.0,3.0,-.05)],[.018,.020,.022],5),'sack',bias=1.2) for x in (-.5,.5) for z in (-.32,.46)]; m.add(tube([(.24,3.2,-.1),(.30,1.6,.02),(.26,.4,.10)],[.022,.022,.03],5),'sack',bias=.8); m.add(ell((.27,.32,.12),(.16,.09,.14)),'sack',bias=.2)
def far_wall(m):          # a wall of the court, high, with buttress and blind arch
    r=RNG(1310); courses(m,r,-BAY/2,BAY/2,0,3.7,-.02,.38,d=.15); m.add(box((-BAY/2,1.75,.18),(.24,1.75,.30),bev=.06),'wall',bias=.4); m.add(box((-BAY/2,3.55,.18),(.32,.09,.38),bev=.2),'wall',bias=1.4); m.add(box((0,3.78,.04),(BAY/2,.10,.24),bev=.15),'wall',bias=1.3); m.add(tube([(.1-.62,.4,.10),(.1-.62,1.7,.10),(.1-.45,2.35,.10),(.1,2.75,.10),(.1+.45,2.35,.10),(.1+.62,1.7,.10),(.1+.62,.4,.10)],[.07]*7,6),'wall',bias=1.); m.add(slab([(-.56,0),(.56,0),(.56,1.35),(.40,1.92),(0,2.25),(-.40,1.92),(-.56,1.35)],.02,(.1,.42,.02)),'wall',bias=-1.6,flat=True)
# ---------------------------------------------------------------- by the wayside: low enough to step over, big enough to be remembered
def fallen_tree(m):       # an ash the storm has laid down, 5 m; roots torn out, bark off where people have sat
    r=RNG(1400); P=[(-2.3,.20,.10),(-1.2,.24,.02),(.2,.22,-.05),(1.4,.18,.05),(2.6,.12,.20)]; m.add(tube(P,[.30,.25,.21,.16,.07],10),'bark',bias=.6)
    for i in range(11): a=r.uniform(0,6.28); L=r.uniform(.35,.70); y,z=np.sin(a),np.cos(a); m.add(tube([(-2.35,.22+.08*y,.10+.10*z),(-2.60,max(.06,.24+.16*y),.10+.30*z),(-2.70-r.uniform(0,.2),max(.02,.24+.30*y),.10+L*z)],[.085,.055,.008],5),'bark',bias=r.uniform(-.8,.8))
    m.add(ell((-2.55,.14,.12),(.28,.16,.42)),'earth',bias=.4)
    for x,q,L in ((.5,1,1.1),(1.0,-1,1.3),(1.7,1,.9),(2.1,-1,.8)): m.add(tube([(x,.18,.02*q),(x+L*.5,.26,q*L*.45),(x+L*.9,.16,q*L*.85),(x+L*1.15,.05,q*L)],[.085,.060,.035,.006],6),'bark',bias=.4); [m.add(tube([(x+L*k,.24,q*L*k*.9),(x+L*k+.32,.16+.12*j,q*(L*k*.9+(.24 if j else -.10)))],[.022,.004],4),'bark',bias=.9) for k in (.5,.8) for j in (0,1)]
    m.add(ell((-.2,.425,-.0),(.62,.030,.14)),'wicker',bias=.9)
    for x,z in ((-1.5,.20),(-1.0,-.16),(1.0,.14)): m.add(ell((x,.36,z),(.26,.07,.13)),'moss',bias=r.uniform(-.4,.6))
    for x,z,q in ((-1.75,.30,.09),(-1.62,.33,.07),(-1.88,.31,.06)): m.add(ell((x,.27,z),(q,.024,q*.8)),'gold',bias=-.6)
def broken_cart(m):       # an axle has gone; what lay on it has rolled off
    r=RNG(1410); m.add(box((0,.24,0),(.95,.035,.48),(0,0,-9),bev=.05),'wood',bias=.8); [m.add(box((.10*k-.0,.27+.0*k,.0),(.004,.036,.47),(0,0,-9)),'ink') for k in (-6,-3,0,3,6)]; [m.add(box((0,.34,z),(.93,.075,.025),(0,0,-9),bev=.1),'wood',bias=1.4) for z in (-.46,.46)]
    def wheel(c,e,R=.42):
        k=Model('k'); ring(k,(0,0,0),R,.040,'wood',1.2,17); ring(k,(0,0,0),R+.03,.016,'iron',1.4,17); [k.add(tube([(0,0,0),(R*np.sin(a),0,R*np.cos(a))],[.030,.024],5),'wood',bias=.9) for a in np.arange(0,6.2,PI/4)]; k.add(ell((0,0,0),(.08,.06,.08)),'iron',bias=1.4); lay(m,k,e,c,floor=-9)
    wheel((1.45,.06,.55),rx(6)); wheel((-.55,.24,.62),rx(44)); m.add(tube([(.9,.10,-.12),(1.9,.05,-.38)],[.040,.034],6),'wood',bias=1.); m.add(tube([(.9,.10,.12),(1.85,.05,.02)],[.040,.034],6),'wood',bias=1.2)
    for x,z,c in ((-1.05,.55,'wicker'),(-1.35,.15,'sack'),(-1.15,-.35,'sack')): m.add(ell((x,.15,z),(.24,.17,.20),(0,r.uniform(0,90),0)),c,bias=r.uniform(-.2,.9))
    for _ in range(16): m.add(ell((r.normal(-1.3,.35),.05,r.normal(.35,.45)),(.060,.052,.060),nu=8,nv=6),'apple',bias=r.uniform(-.8,.8))
def fallen_cross(m):      # a wayside cross, thrown on its back; somebody still brings flowers
    m.add(box((-1.05,.16,0),(.30,.16,.30),(0,14,0),bev=.12),'wall',bias=.9); m.add(box((-1.05,.34,0),(.20,.05,.20),(0,14,3),bev=.2),'wall',bias=1.7)
    m.add(box((.20,.20,.05),(.85,.11,.13),(0,-7,-3),bev=.12),'wall',bias=1.2); m.add(box((.62,.24,.00),(.12,.10,.48),(0,-7,-3),bev=.12),'wall',bias=1.5); m.add(tube([(.62+.27*np.cos(t)*1.,.25,.0+.27*np.sin(t)) for t in np.linspace(0,6.2832,15)],[.055]*15,6),'wall',bias=.8)
    [m.add(ell((x,.29,z),(.13,.04,.09)),'moss',bias=b) for x,z,b in ((-.2,.10,.2),(.35,.0,-.4),(.75,.30,.4),(.95,-.05,0))]; r=RNG(1420)
    [(m.add(ell((r.normal(.10,.14),.07,r.normal(.42,.07)),(.040,.034,.040),nu=7,nv=5),['red','wax','gold'][i%3],bias=r.uniform(-.2,.9))) for i in range(9)]; [m.add(tube([(.10+r.normal(0,.1),.03,.55),(.10+r.normal(0,.12),.05,.38)],[.010]*2,4),'moss',bias=1.) for _ in range(6)]
def camp(m):              # they left in the night: a ring of stones with embers, a pot, a blanket, one shoe
    r=RNG(1430); [m.add(ell((.44*np.sin(a),.08,.40*np.cos(a)),(.13,.10,.11),(0,57*a,0),pw=3,nu=8,nv=6),'wall',bias=r.uniform(-.2,1.1)) for a in np.arange(0,6.2,.63)]; m.add(ell((0,.03,0),(.36,.04,.33)),'char',bias=.4)
    [m.add(tube([(.26*np.sin(a),.05,.24*np.cos(a)),(.04*np.sin(a+2),.13,.04*np.cos(a+2))],[.045,.035],6),'char',bias=.8) for a in (.4,1.7,2.9,4.1,5.4)]; [m.add(ell((r.normal(0,.10),.09,r.normal(0,.10)),(.045,.030,.045),nu=7,nv=5),'fire',bias=r.uniform(-1.2,.8)) for _ in range(9)]
    m.add(tube([(.78,.03,.30),(.78,.10,.30),(.78,.24,.30)],[.10,.17,.15],12),'iron',bias=1.2); m.add(tube([(.78+.15*np.cos(t),.24+.12*np.sin(t),.30) for t in np.linspace(0,PI,7)],[.012]*7,4),'iron',bias=2.)
    m.add(box((-1.05,.05,.10),(.62,.045,.36),(0,24,0),bev=.4),'plumcloth',bias=.2); m.add(box((-1.28,.10,.22),(.30,.04,.30),(0,40,4),bev=.4),'plumcloth',bias=1.1); m.add(ell((-1.45,.13,-.10),(.20,.11,.15),(0,30,0)),'sack',bias=.8)
    m.add(ell((.30,.06,.78),(.13,.06,.06),(0,20,0)),'leather',bias=1.2); m.add(tube([(-.35,.05,.85),(-.95,.05,.98)],[.022,.022],5),'wood',bias=1.6)
def bell_shard(m):        # a small bell, cracked, half sunk into the ground on its side
    k=Model('k'); bell_shape(k,(0,0,0),.62,b=1.2); k.add(slab([(-.02,0),(.05,.0),(.02,.26),(.07,.44),(-.01,.40),(-.05,.20)],.02,(.10,.04,.50),e=(-14,0,0)),'ink'); lay(m,k,rz(-68)@ry(30),(.20,-.02,0),floor=-9); r=RNG(1440)
    [m.add(box((r.normal(-.55,.22),.05,r.normal(.30,.22)),(r.uniform(.05,.13),.022,r.uniform(.04,.10)),tuple(r.uniform(-30,30,3)),bev=.1),'bronze',bias=r.uniform(.2,2.)) for _ in range(7)]; [m.add(ell((x,.05,z),(.24,.09,.13)),'moss',bias=b) for x,z,b in ((.35,.42,.3),(-.1,.45,-.3),(.55,-.05,0))]
def ox_bones(m):          # an ox in its yoke; nobody has taken the harness off
    r=RNG(1450); m.add(tube([(-.9,.16,0),(-.3,.22,.02),(.4,.20,.0),(1.0,.12,.06)],[.050,.060,.055,.035],7),'bone',bias=.2)
    for i in range(8):
        x=-.72+.17*i; h=.44-.03*abs(i-3)
        for q in (1,-1): m.add(tube([(x,.21,.02),(x+.02,h,q*.20),(x+.05,h*.72,q*.40),(x+.07,.04,q*.46)],[.026,.028,.022,.010],5),'bone',bias=.6-.12*i*(q>0))
    m.add(ell((-1.28,.15,.03),(.21,.13,.14),(0,8,0)),'bone',bias=.9); m.add(ell((-1.48,.10,.05),(.13,.085,.095)),'bone',bias=.5); [m.add(ell((-1.33,.19,.03+q*.115),(.040,.040,.025)),'ink') for q in (1,-1)]
    [m.add(tube([(-1.18,.24,q*.12),(-1.14,.34,q*.30),(-1.26,.46,q*.46),(-1.40,.54,q*.48)],[.042,.036,.024,.004],6),'must',bias=.8) for q in (1,-1)]; m.add(tube([(-.98,.10,-.75),(-1.0,.30,-.25),(-1.0,.30,.25),(-.98,.10,.75)],[.045,.060,.060,.045],7),'wood',bias=.9); m.add(tube([(-.95,.12,.7),(-.2,.05,.85),(.7,.04,.6),(1.2,.03,.7)],[.014]*4,4),'red',bias=-.2)
    [m.add(tube([(x,.05,z),(x+dx,.05,z+dz)],[.034,.030],6),'bone',bias=.3) for x,z,dx,dz in ((.75,.35,.45,.18),(.85,-.30,.40,-.25),(-.75,.60,-.30,.20))]
def pilgrim_pack(m):      # a hat, a staff, a pack burst open: letters, a loaf, a candle that is still burning
    r=RNG(1460); m.add(ell((-.10,.17,-.05),(.32,.18,.25),(0,18,0)),'leather',bias=.7); m.add(box((-.10,.22,.16),(.20,.09,.05),(-14,18,0),bev=.2),'leather',bias=1.5); m.add(tube([(-1.2,.04,.42),(.9,.05,.62)],[.026,.022],6),'wood',bias=1.6); m.add(ell((-1.2,.05,.42),(.05,.05,.05)),'gold',bias=.6)
    m.add(tube([(.62,.02,-.05),(.62,.035,-.05)],[.27,.26],16),'must',bias=.4); m.add(ell((.62,.08,-.05),(.14,.09,.13)),'must',bias=.8); m.add(tube([(.62+.145*np.sin(t),.06,-.05+.135*np.cos(t)) for t in np.linspace(0,6.28,15)],[.016]*15,4),'red',bias=.4)
    [m.add(box((r.normal(.10,.35),.015,r.normal(.42,.16)),(.085,.006,.06),(0,r.uniform(0,180),0)),'wax',bias=r.uniform(-.3,.9)) for _ in range(8)]; m.add(ell((-.62,.07,.20),(.14,.07,.09)),'wicker',bias=.9); m.add(tube([(.22,.0,.20),(.22,.13,.20)],[.045,.034],8),'wax',bias=.5); m.add(tube([(.22,.135,.20),(.224,.18,.20),(.22,.25,.20)],[.010,.026,.002],7),'fire',bias=2.4)
def wall_stub(m):         # what is left of a field wall: three courses, two courses, none
    r=RNG(1470)
    for j,(a,b) in enumerate(((-1.6,1.7),(-1.5,.8),(-1.2,.1))):
        x=a
        while x<b: w=r.uniform(.24,.46); m.add(ell((x+w/2,.09+.165*j,r.normal(0,.025)),(w*.54,.10,.19-.02*j),(0,r.uniform(-7,7),0),pw=3.4,nu=9,nv=6),'wall',bias=r.uniform(-.2,1.4)); x+=w
    [m.add(ell((r.uniform(.6,2.2),.07,r.normal(.25,.25)),(.14,.09,.11),(0,r.uniform(0,180),0),pw=3,nu=8,nv=6),'wall',bias=r.uniform(-.2,1.)) for _ in range(6)]; [m.add(ell((x,y,.05),(.22,.06,.15)),'moss',bias=.2) for x,y in ((-1.1,.44),(.2,.30),(-.4,.45))]
def habit_heap(m):        # seven habits, folded, seven pairs of sandals in a row: they undressed and went somewhere
    r=RNG(1510)
    for i in range(7): x=-1.35+.45*i; m.add(box((x,.06,0),(.17,.06,.20),(0,r.uniform(-9,9),0),bev=.4),'plumcloth',bias=r.uniform(-2.0,-1.2)); m.add(box((x,.13,.01),(.15,.03,.17),(0,r.uniform(-12,12),0),bev=.4),'plumcloth',bias=r.uniform(-1.2,-.5)); m.add(tube([(x-.14,.165,.02),(x,.175,.04),(x+.14,.165,.02)],[.016]*3,5),'sack',bias=1.); [m.add(ell((x+q*.055,.03,.42+r.uniform(-.03,.03)),(.036,.024,.10),(0,r.uniform(-9,9),0)),'leather',bias=.9) for q in (1,-1)]
def garden_plot(m):       # a bed of herbs with a string round it, half dug, the spade still in it
    r=RNG(1520); m.add(ell((0,.0,0),(1.25,.07,.75),pw=6,nu=26,nv=5),'earth',bias=-.4)
    for j in range(3):
        for i in range(7):
            if i>4 and j>0: continue
            x,z=-1.0+.33*i,-.45+.42*j; [m.add(tube([(x,.05,z),(x+.09*np.cos(a),.17,z+.09*np.sin(a)),(x+.17*np.cos(a),.15,z+.15*np.sin(a))],[.012,.034,.004],5),['moss','weed','heather'][j],bias=r.uniform(-.2,1.2)) for a in np.arange(0,6.2,1.26)]
    [m.add(tube([(x,.0,z),(x,.34,z)],[.026,.020],5),'wood',bias=1.2) for x in (-1.25,1.25) for z in (-.78,.78)]; [m.add(tube([(x0,.28,z0),((x0+x1)/2,.24,(z0+z1)/2),(x1,.28,z1)],[.009]*3,4),'sack',bias=1.2) for x0,z0,x1,z1 in ((-1.25,-.78,1.25,-.78),(-1.25,.78,1.25,.78),(-1.25,-.78,-1.25,.78),(1.25,-.78,1.25,.78))]
    m.add(tube([(.80,.10,.22),(1.02,.56,.10)],[.024,.022],6),'wood',bias=1.8); m.add(ell((.85,.08,.55),(.30,.10,.18)),'earth',bias=.6)
def angel_down(m):        # a stone angel has come off its roof: face down, one wing a step away
    m.add(tube([(-.95,.16,-.04),(-.90,.20,-.04),(-.1,.20,.0),(.42,.20,.02),(.78,.22,.04),(.92,.20,.05)],[.30,.33,.24,.15,.21,.10],14,flat=.62),'statue',bias=.2); m.add(ell((1.10,.17,.07),(.135,.13,.12)),'statue',bias=.7); [m.add(ell((1.02,.23,.07+q*.05),(.10,.07,.06)),'statue',bias=.1) for q in (1,-1)]; [m.add(tube([(.74,.16,.04+q*.18),(1.05,.08,q*.36),(1.42,.07,q*.24)],[.075,.060,.038],7),'statue',bias=.5) for q in (1,-1)]; [m.add(tube([(-.6+.25*k,.36,-.2+.09*k),(.5+.1*k,.38,-.16+.09*k)],[.03,.02],5),'statue',bias=1.) for k in range(5)]
    f=lambda c,t,s:[m.add(slab([(-.02,-.05),(.62-.09*i,-.045),(.74-.10*i,.0),(.62-.09*i,.045),(-.02,.05)],.03,(c[0]+.02*i,c[1]+.012*i,c[2]+s*.10*i),e=(-90,t+s*7*i,0),bevel=.3),'statue',bias=.4+.25*(i%2)) for i in range(6)]
    f((.25,.40,-.25),62,1); f((-1.25,.05,.55),-160,1); r=RNG(1530); [m.add(box((r.normal(-.5,.6),.05,r.normal(.45,.2)),tuple(r.uniform(.04,.11,3)),tuple(r.uniform(-40,40,3)),bev=.12),'statue',bias=r.uniform(.2,1.4)) for _ in range(9)]; [m.add(ell((x,.38,z),(.20,.05,.12)),'moss',bias=b) for x,z,b in ((-.3,.05,.2),(.4,-.08,-.3))]
def chalk_ring(m):        # somebody has drawn a ring of names on the floor, put a candle to each, and stood in it
    r=RNG(1540)
    for R_,w in ((1.15,.022),(.88,.016)): m.add(tube([(R_*np.sin(t),.008,R_*.98*np.cos(t)) for t in np.linspace(0,6.2832,41)],[w]*41,4,flat=.3),'wax',bias=-.3)
    for i in range(24): a=PI*2*i/24+.05; x,z=1.01*np.sin(a),1.0*np.cos(a); m.add(box((x,.010,z),(.012+.03*r.random(),.004,.045),(0,57*a+r.uniform(-20,20),0)),'wax',bias=.1)
    for i in range(6): a=PI*2*i/6+.3; x,z=1.24*np.sin(a),1.2*np.cos(a); h=r.uniform(.05,.16); m.add(ell((x,.015,z),(.075,.018,.065)),'wax',bias=-.4); m.add(tube([(x,.0,z),(x,h,z)],[.036,.030],7),'wax',bias=.5); i%3==0 and m.add(tube([(x,h+.005,z),(x+.004,h+.05,z),(x,h+.12,z)],[.010,.026,.002],7),'fire',bias=2.4)
    [m.add(ell((q*.10,.02,.05),(.040,.022,.115),(0,q*8,0)),'leather',bias=1.) for q in (1,-1)]
def table_laid(m):        # a low board on trestles in the grass, a cloth over it, bread, a jug, bowls for four, nobody has touched it; three spoons
    r=RNG(1550); T=.47; [m.add(box((0,T-.03,-.42+.21*k),(1.12,.028,.10),bev=.12),'wood',bias=(1.2,.5,1.5,.8,1.1)[k]) for k in range(5)]
    for x in (-.80,.80): m.add(box((x,T-.085,0),(.045,.035,.44),bev=.1),'wood',bias=.4); [m.add(tube([(x,T-.08,q*.30),(x*1.03,-.02,q*.47)],[.042,.036],6),'wood',bias=.9) for q in (1,-1)]; m.add(box((x,.17,0),(.028,.024,.36)),'wood',bias=.2)
    m.add(box((-.10,T+.008,0),(.72,.010,.515),bev=.04),'wax',bias=.2); [m.add(box((-.10,T-.075,q*.520),(.72,.085,.010),bev=.05),'wax',bias=-.3) for q in (1,-1)]; [m.add(box((-.10,T-.13,q*.532),(.72,.012,.004)),'red',bias=.4) for q in (1,-1)]; [m.add(box((-.10+q*.60,T+.019,0),(.018,.003,.515)),'red',bias=.4) for q in (1,-1)]
    for x,z in ((-.62,-.28),(.42,-.32),(-.55,.30),(.50,.30)): m.add(tube([(x,T+.01,z),(x,T+.055,z),(x,T+.05,z)],[.06,.115,.09],12),'wood',bias=1.4); m.add(ell((x,T+.050,z),(.088,.010,.088)),'must',bias=.4)
    for x,z in ((-.40,-.26),(.22,-.30),(-.32,.32)): m.add(tube([(x,T+.022,z-.09),(x,T+.022,z+.06)],[.010,.012],4),'steel',bias=1.8); m.add(ell((x,T+.024,z+.09),(.028,.010,.042)),'steel',bias=2.2)
    m.add(ell((-.07,T+.07,-.02),(.21,.075,.13),(0,30,0)),'wicker',bias=.8); [m.add(box((-.07+.07*k,T+.135,-.02-.03*k),(.012,.006,.075),(0,30,0)),'wax',bias=.4) for k in (-1,0,1)]; m.add(tube([(.90,T,.10),(.90,T+.06,.10),(.90,T+.11,.10),(.90,T+.135,.10)],[.055,.085,.050,.058],10),'bronze',bias=1.); [m.add(ell((.16+r.normal(0,.05),T+.045,.16+r.normal(0,.05)),(.042,.038,.042),nu=8,nv=6),'apple',bias=r.uniform(-.2,.9)) for _ in range(4)]
    for q in (1,-1): m.add(tube([(-.72,.13,q*.88),(.66,.12,q*.92)],[.125,.110],9),'bark',bias=.9); [m.add(ell((x,.13,q*(.88+.02*(x>0))),(.012,.108,.108)),'wood',bias=1.8) for x in (-.725,.665)]      # logs to sit on
def net_of_bells(m):      # little hand bells, tied together and thrown away, so that nobody could ring them
    r=RNG(1560); m.add(tube([(1.0*np.sin(t)*(1+.12*np.sin(3*t)),.03,.55*np.cos(t)*(1+.15*np.cos(2*t))) for t in np.linspace(0,6.2832,25)],[.018]*25,5),'sack',bias=.6)
    for i in range(13):
        a=6.28*i/13; q=1.0 if i%3 else .45; x,z=1.0*q*np.sin(a),.55*q*np.cos(a); k=Model('k'); s_=r.uniform(.13,.19); k.add(tube([(0,0,0),(0,.05*s_/.15,0),(0,.13*s_/.15,0),(0,.16*s_/.15,0)],[s_,s_*.72,s_*.5,s_*.1],10),'gold' if i%4 else 'bronze',bias=r.uniform(-1.2,.2)); k.add(tube([(0,.15*s_/.15,0),(0,.34*s_/.15,0)],[.018,.020],5),'wood',bias=1.); lay(m,k,ry(r.uniform(0,360))@rx(r.uniform(60,100)),(x,s_*.62,z),floor=-9)
def book_drift(m):        # swept together, or slid together: a hundred books, some open
    r=RNG(1480)
    for i in range(70): q=np.sqrt(r.random()); a=r.uniform(0,6.28); x,z=1.15*q*np.cos(a),.62*q*np.sin(a); y=.04+.34*(1-q)**1.1+r.uniform(0,.03); m.add(box((x,y,z),(.125,.028,.165),(r.uniform(-24,24),r.uniform(0,180),r.uniform(-20,20)),bev=.1),SPINES[int(r.integers(10))],bias=r.uniform(-.4,1.1))
    for x,y,z,t in ((.55,.16,.38,20),(-.6,.14,.44,-30),(.05,.36,.12,5)): [m.add(box((x+q*.085,y,z),(.085,.012,.12),(8,t,q*9)),'wax',bias=.9) for q in (1,-1)]
def lectern_down(m):      # knocked over; the ink has run
    m.add(ell((.55,.004,.50),(.55,.006,.24)),'ink',bias=.6); m.add(box((-.30,.16,0),(.70,.07,.08),(0,12,-6),bev=.1),'wood',bias=1.1); m.add(box((-1.02,.17,-.15),(.05,.17,.28),(0,12,0),bev=.1),'wood',bias=.7); m.add(box((.52,.28,.10),(.05,.30,.36),(0,12,-34),bev=.08),'wood',bias=1.6); m.add(ell((.72,.05,.42),(.05,.05,.05)),'glassb',bias=.6); r=RNG(1490)
    [m.add(box((r.normal(.4,.6),.014,r.normal(.35,.30)),(.11,.005,.08),(0,r.uniform(0,180),0)),'wax',bias=r.uniform(-.4,.9)) for _ in range(12)]; [m.add(box((r.normal(.4,.6),.021,r.normal(.35,.3)),(.06,.002,.005),(0,r.uniform(0,180),0)),'ink') for _ in range(9)]
def skull_heap(m):        # an ossuary shelf has given way
    r=RNG(1500)
    for i in range(34):
        q=np.sqrt(r.random()); a=r.uniform(0,6.28); x,z=1.0*q*np.cos(a),.52*q*np.sin(a); y=.09+.30*(1-q); t=r.uniform(-60,60); m.add(ell((x,y,z),(.098,.100,.108),(0,t,0),nu=10,nv=7),'bone',bias=r.uniform(-1.1,.7)); f=np.radians(t); [m.add(ell((x+.092*np.sin(f)+q_*.036*np.cos(f),y+.006,z+.092*np.cos(f)-q_*.036*np.sin(f)),(.024,.026,.020),nu=6,nv=5),'ink') for q_ in (1,-1)]
    for _ in range(14): a=r.uniform(0,PI); x,z=r.normal(0,.7),r.normal(.1,.4); m.add(tube([(x,.05,z),(x+.38*np.cos(a),.05,z+.38*np.sin(a))],[.030,.026],5),'bone',bias=r.uniform(-.9,.5))
if __name__=='__main__':
    P=dict(habit_heap=habit_heap,garden_plot=garden_plot,angel_down=angel_down,chalk_ring=chalk_ring,table_laid=table_laid,net_of_bells=net_of_bells,fallen_tree=fallen_tree,broken_cart=broken_cart,fallen_cross=fallen_cross,camp=camp,bell_shard=bell_shard,ox_bones=ox_bones,pilgrim_pack=pilgrim_pack,wall_stub=wall_stub,book_drift=book_drift,lectern_down=lectern_down,skull_heap=skull_heap,stave=stave,hoop=hoop,shelf_fall=shelf_fall,shelf_fall_b=lambda m:shelf_fall(m,2),loose_book=loose_book,loose_book_b=lambda m:loose_book(m,'sky'),barrel=barrel,wash_line=wash_line,beehive=beehive,great_oven=great_oven,house=lambda m:house(m,0),house_lit=lambda m:house(m,1),house_door=lambda m:house(m,2),chimney=chimney,shelf=shelf,shelf_b=lambda m:shelf(m,1),shelf_c=lambda m:shelf(m,2),shelf_side=shelf_side,shelf_end=shelf_end,shelf_low=shelf_low,writing_desk=writing_desk,book_pile=book_pile,book_press=book_press,great_globe=great_globe,master_desk=master_desk,lamp_hang=lamp_hang,oak_post=oak_post,candle_stand=candle_stand,
        vault_pillar=vault_pillar,vault_wall=vault_wall,vault_wall_b=lambda m:vault_wall(m,1),vault_wall_c=lambda m:vault_wall(m,2),vault_side=vault_side,vault_low=vault_low,rubble=rubble,bell_frame=bell_frame,scaffold=scaffold,rope_lift=rope_lift,far_wall=far_wall)
    for n,b in P.items(): weapon(n,b)
