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
def vault_pillar(m):      # thick and short: four round shafts in one, above them the first stones of the arch
    r=RNG(1200); m.add(box((0,.13,0),(.82,.13,.82),bev=.12),'wall',bias=.5); m.add(tube([(0,.24,0),(0,.36,0),(0,.46,0)],[.78,.76,.62],20),'wall',bias=1.2)
    for a in (PI/4,3*PI/4,5*PI/4,7*PI/4): m.add(tube([(.34*np.sin(a),.4,.34*np.cos(a)),(.34*np.sin(a),2.1,.34*np.cos(a))],[.27,.27],12),'wall',bias=.5)
    m.add(tube([(0,.4,0),(0,2.1,0)],[.44,.44],12),'wall',bias=-.8); [m.add(tube([(0,y,0),(0,y+.035,0)],[.625,.625],20),'wall',bias=-1.7) for y in (.98,1.54)]
    m.add(tube([(0,2.08,0),(0,2.18,0),(0,2.34,0)],[.62,.70,.82],20),'wall',bias=1.4); m.add(box((0,2.42,0),(.80,.09,.80),bev=.10),'wall',bias=1.8)
    m.add(box((0,2.66,0),(.60,.16,.60),bev=.10),'wall',bias=-1.2); m.add(box((0,2.96,0),(.56,.15,.56),bev=.10),'wall',bias=-2.6)      # what goes on above lies in the dark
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
if __name__=='__main__':
    P=dict(stave=stave,hoop=hoop,shelf_fall=shelf_fall,shelf_fall_b=lambda m:shelf_fall(m,2),loose_book=loose_book,loose_book_b=lambda m:loose_book(m,'capeb'),barrel=barrel,wash_line=wash_line,beehive=beehive,great_oven=great_oven,house=lambda m:house(m,0),house_lit=lambda m:house(m,1),house_door=lambda m:house(m,2),chimney=chimney,shelf=shelf,shelf_b=lambda m:shelf(m,1),shelf_c=lambda m:shelf(m,2),shelf_side=shelf_side,shelf_end=shelf_end,shelf_low=shelf_low,writing_desk=writing_desk,book_pile=book_pile,book_press=book_press,great_globe=great_globe,master_desk=master_desk,lamp_hang=lamp_hang,oak_post=oak_post,candle_stand=candle_stand,
        vault_pillar=vault_pillar,vault_wall=vault_wall,vault_wall_b=lambda m:vault_wall(m,1),vault_wall_c=lambda m:vault_wall(m,2),vault_side=vault_side,vault_low=vault_low,rubble=rubble,bell_frame=bell_frame,scaffold=scaffold,rope_lift=rope_lift,far_wall=far_wall)
    for n,b in P.items(): weapon(n,b)
