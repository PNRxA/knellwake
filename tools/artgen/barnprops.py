"""The Tithe Barn (oak, hay, dust) and the Threshing Hill; and the bar of the toll gate, up."""
import numpy as np
from kit import *
from figures import A,weapon
from beasts import stalks,bird
from placeprops import ring,lay
from roadprops import bm,twig
from roadfolk import rope
import reeve
PI=np.pi; RNG=np.random.default_rng
def toll_bar(m):          # nobody has let it down since: the bar points at the sky, along +x
    reeve.toll_post(m); k=Model('k'); reeve.toll_arm(k); lay(m,k,rz(64),(0,1.02,0),floor=-9)
# ---------------------------------------------------------------- the barn
def barn_post(m):         # oak as thick as a man, four braces, pegs; 4.6 m up to the tie beam
    m.add(cube((0,.14,0),(.42,.16,.42),(0,8,0),bev=.2),'wall',bias=.6); m.add(cube((0,2.20,0),(.24,2.00,.24),bev=.12),'wood',bias=-.2); [m.add(cube((q*.245,2.3,0),(.006,1.95,.05)),'wood',bias=1.4) for q in (1,-1)]; m.add(cube((0,1.0,.245),(.12,.30,.006)),'wood',bias=1.2)
    for a in (0,180): t=np.radians(a); d=A((np.cos(t),0,np.sin(t))); m.add(tube([d*.18+(0,3.05,0),d*.60+(0,3.65,0),d*1.15+(0,4.20,0)],[.105,.110,.100],6),'wood',bias=.2 if a%180 else .8); m.add(tube([d*.24+(0,3.18,0),d*.34+(0,3.18,0)],[.030,.026],5),'wood',bias=2.)
    m.add(cube((0,4.36,0),(2.1,.19,.22),bev=.1),'wood',bias=.4); ring(m,(0,1.75,.27),.07,.016,'iron',1.4,11); rope(m,[(0,1.70,.30),(.05,1.35,.31),(.0,1.0,.30)],.022,'sack',b=.4,k=8); m.add(tube([(-.25,.55,.10),(-.28,.62,.24)],[.01,.01],4),'iron',bias=1.)
def hay_face(m,h,z,seed,w=1.0):   # hay that has been trodden down and cut: long layers that sag, and straws hanging out of every one of them
    r=RNG(seed); n=max(2,int(h/.20))
    for j in range(n):
        y=.10+(h-.12)*j/(n-1); xs=np.linspace(-w*1.02,w*1.02,9); m.add(tube([(x,y+r.normal(0,.016),z+r.uniform(-.03,.035)) for x in xs],[.135*r.uniform(.85,1.12) for _ in xs],6,flat=1.1),('must','stubble','straw')[(j*2+int(r.integers(2)))%3],bias=r.uniform(-1.3,-.3))
    for _ in range(int(70*h)): x,y=r.uniform(-w,w),r.uniform(.12,h); L=r.uniform(.12,.34); a=r.normal(0,.7); m.add(tube([(x,y,z+.10),(x+L*.5*np.cos(a),y-L*.25+L*.2*np.sin(a),z+.165),(x+L*np.cos(a),y-L*.62,z+.15)],[.013,.012,.004],4),'straw' if r.random()<.7 else 'must',bias=r.uniform(-.9,1.3))
def hay_wall(m):          # 2 m of it, man-high: along x
    m.add(cube((0,.90,0),(1.02,.90,.40),bev=.12),'must',bias=-1.2); hay_face(m,1.84,.40,2201); hay_face(m,1.84,-.44,2202); [m.add(tube([(q*.98,.10+.20*j,-.40),(q*.98,.10+.20*j,.40)],[.12,.12],6),('must','stubble','straw')[(j*2+(q>0))%3],bias=-.9+.12*(j%4)) for q in (1,-1) for j in range(int((1.84-.08)/.20))]; m.add(ell((0,1.82,0),(1.05,.15,.52),pw=3.),'stubble',bias=-.4); stalks(m,(-.4,1.90,0),.25,.62,.0,.20,26,seed=91,ramp='straw',th=.014,sq=.6,bias=-.4); stalks(m,(.5,1.90,0),.25,.60,.0,.18,24,seed=92,ramp='must',th=.014,sq=.6,bias=.6)
    r=RNG(2203); [m.add(tube([(x,.012,z),(x+.12*np.cos(a),.03,z+.10*np.sin(a)),(x+.24*np.cos(a),.012,z+.2*np.sin(a))],[.010,.012,.004],4),'straw',bias=r.uniform(-.6,.8)) for x,z,a in zip(r.uniform(-.95,.95,24),r.uniform(.55,.85,24),r.uniform(0,6.2,24))]
def sack(m,p,s=1.,lean=0,b=0.,tag=False): p=A(p,float); m.add(ell(p+(0,.30*s,0),(.23*s,.33*s,.19*s),(0,0,lean),pw=2.5,nu=12,nv=10),'sack',bias=b); q=p+rz(lean)@A((0,.62*s,0)); m.add(tube([q-(0,.05,0),q+(0,.03,0),q+(0,.11*s,0)],[.07*s,.045*s,.085*s],7),'sack',bias=b+.6); m.add(tube([q+(.052*s*np.sin(t),.02,.052*s*np.cos(t)) for t in np.linspace(0,2*PI,9)],[.012]*9,4),'red' if tag else 'wicker',bias=.6)
def sack_stack(m): [sack(m,(x,y,z),s,l,b,t) for x,y,z,s,l,b,t in ((-.52,0,-.12,1.,4,-.2,0),(0,0,-.18,1.05,-3,.3,1),(.52,0,-.10,1.,5,-.4,0),(-.28,0,.24,.95,-8,.5,0),(.27,0,.27,.95,7,.1,1),(-.25,.56,-.12,.95,8,.4,0),(.26,.57,-.10,.95,-6,-.1,0),(.0,.55,.12,.9,2,.7,0),(.03,1.08,-.06,.9,-5,.3,1))]
def grain_bin(m):         # a chest for the grain of nine farms, one side open where somebody has shovelled
    [m.add(cube((0,.16+.22*j,.52),(1.10,.105,.04),bev=.2),'wood',bias=(.8,.3,1.2,.6)[j]) for j in range(4)]; [m.add(cube((q*1.10,.50,0),(.05,.50,.55),bev=.1),'wood',bias=.6) for q in (1,-1)]; m.add(cube((0,.50,-.52),(1.10,.50,.04)),'wood',bias=-.2); [m.add(cube((x,.50,.575),(.05,.52,.03),bev=.1),'wood',bias=1.5) for x in (-1.0,0,1.0)]; m.add(ell((0,.62,0),(1.04,.24,.47),pw=2.3),'must',bias=.4); r=RNG(2203); [m.add(ell((r.uniform(-.9,.9),.80+r.uniform(-.08,.04),r.uniform(-.3,.35)),(.05,.022,.04),nu=6,nv=4),'gold',bias=r.uniform(-.4,1.4)) for _ in range(26)]
    m.add(tube([(.45,.80,.10),(.75,1.45,.30)],[.020,.022],5),'wood',bias=1.8); m.add(cube((.40,.76,.06),(.12,.10,.03),(30,20,0),bev=.2),'wood',bias=1.2); [m.add(ell((x,.02,.72),(.16,.03,.09),nu=8,nv=5),'straw',bias=.0) for x in (-.5,.3)]
def flail_rack(m):        # six flails, in order; one hook is empty
    [bm(m,(x,-.02,0),(x,1.75,-.12),.05,.6) for x in (-.85,.85)]; bm(m,(-.95,1.62,-.10),(.95,1.62,-.10),.045,1.2); bm(m,(-.90,.55,-.03),(.90,.55,-.03),.035,.4)
    for k in range(6):
        x=-.68+.27*k; m.add(tube([(x,1.62,-.05),(x,1.60,.05)],[.015,.012],4),'iron',bias=1.4)
        if k!=3: m.add(tube([(x,1.58,.06),(x+.02,.30,.14)],[.018,.018],5),'wood',bias=1.6); m.add(tube([(x,1.60,.07),(x+.05,1.50,.10)],[.012,.012],4),'leather',bias=.6); m.add(tube([(x+.05,1.48,.11),(x+.07,.92,.15)],[.026,.032],6),'wood',bias=.8)
def winnow_fan(m):        # a drum with four sails inside; the crank squeaks
    [bm(m,(x,-.02,z),(x,1.1,z*.7),.045,.6) for x in (-.62,.62) for z in (-.40,.40)]; m.add(tube([(-.36,.95,0),(.36,.95,0)],[.62,.62],18),'wood',bias=.4); [m.add(tube([(q*.37+.0,.95+.60*np.cos(t),.60*np.sin(t)) for t in np.linspace(0,2*PI,19)],[.035]*19,5),'iron',bias=1.) for q in (1,-1)]; m.add(tube([(.37,.95,0),(.375,.95,0)],[.42,.42],16),'ink'); [m.add(cube((.385,.95+.20*np.cos(a),.20*np.sin(a)),(.010,.20,.05),(np.degrees(a),0,0)),'wood',bias=1.4) for a in (.4,1.97,3.54,5.11)]
    m.add(tube([(.36,.95,0),(.55,.95,0),(.58,.72,.05),(.72,.70,.05)],[.025,.025,.022,.028],6),'iron',bias=1.4); m.add(cube((-.05,1.62,-.02),(.34,.16,.30),(0,0,0),bev=.1),'wood',bias=1.); m.add(ell((-.05,1.76,-.02),(.28,.07,.24)),'must',bias=.8); m.add(cube((0,.42,.62),(.34,.04,.22),(28,0,0)),'wood',bias=1.2); m.add(ell((0,.05,.95),(.42,.11,.30)),'straw',bias=-.2)
def tithe_table(m):       # long, black with hands; three ledgers, a tenth of everything
    [m.add(cube((0,.80,-.30+.20*k),(1.95,.04,.095),bev=.15),'wood',bias=(-.4,.2,-.1,.4)[k]) for k in range(4)]; [bm(m,(x,-.02,z),(x*.97,.78,z*.85),.055,.3) for x in (-1.7,1.7) for z in (-.32,.32)]; bm(m,(-1.6,.22,0),(1.6,.22,0),.04,.5)
    for x,t in ((-1.2,6),(-.1,-5),(1.05,9)): m.add(cube((x,.875,.0),(.30,.030,.21),(0,t,0),bev=.1),'leather',bias=.6); [m.add(cube((x+q*.145,.915,.0),(.14,.016,.19),(0,t,-q*4),bev=.05),'wax',bias=.7) for q in (1,-1)]; [m.add(cube((x+q*.145,.936,-.12+.05*j),(.10,.001,.004),(0,t,0)),'ink') for q in (1,-1) for j in range(5)]
    r=RNG(2205); m.add(tube([(.52,.84,.18),(.52,.90,.18)],[.05,.04],8),'ink',bias=1.6); m.add(tube([(.53,.90,.18),(.60,1.12,.10)],[.006,.020],4),'white',bias=.4); [m.add(tube([(x,.845+.022*j,z),(x,.862+.022*j,z)],[.045,.045],9),'gold',bias=r.uniform(-.2,1.4)) for x,z,h in ((-.62,.14,5),(-.52,.18,3),(-.66,.24,7),(1.55,-.10,6)) for j in range(h)]; m.add(tube([(1.66,.84,.16),(1.66,1.02,.16)],[.04,.034],7),'wax',bias=.6); m.add(tube([(1.66,1.02,.16),(1.665,1.09,.16),(1.66,1.16,.16)],[.012,.026,.002],7),'fire',bias=2.2)
def beam_fallen(m):       # came down from the roof, burnt through in the middle
    m.add(cube((-.75,.20,.0),(.85,.15,.16),(0,3,5),bev=.12),'char',bias=.4); m.add(cube((.85,.16,.06),(.75,.15,.16),(0,-7,-3),bev=.12),'char',bias=.9); r=RNG(2206); [m.add(ell((r.normal(.05,.18),.22+r.uniform(-.08,.08),r.normal(.03,.10)),(.07,.05,.06),nu=7,nv=5),'ember',bias=r.uniform(-.4,1.)) for _ in range(9)]; [m.add(tube([(x,.02,z),(x+.2,.03,z+.05)],[.03,.012],4),'char',bias=1.2) for x,z in ((-.9,.4),(.3,.45),(.9,-.3))]
def barn_door(m):         # two wings, twice as high as a man; one stands ajar and has a smaller door in it. 4.4 m wide, along x
    for q in (1,-1):
        k=Model('k'); [k.add(cube((-q*(.20+.36*i),1.65,0),(.172,1.62,.05),bev=.1),'wood',bias=(.6,1.2,.2,.9,.5,1.1)[i]) for i in range(6)]; [k.add(cube((-q*1.10,y,.07),(1.05,.10,.035),bev=.1),'wood',bias=1.6) for y in (.42,1.65,2.90)]; k.add(tube([(-q*.15,.50,.075),(-q*2.05,1.58,.075)],[.075,.075],5,flat=.5),'wood',bias=1.4); [k.add(cube((-q*.36,y,.11),(.40,.045,.012)),'iron',bias=1.) for y in (.42,2.90)]
        lay(m,k,ry(-q*(16 if q>0 else 4)),(q*2.2,0,0),floor=-9)
    [m.add(cube((q*2.36,1.72,0),(.15,1.75,.17),bev=.1),'wood',bias=.2) for q in (1,-1)]; m.add(cube((0,3.52,0),(2.55,.16,.19),bev=.1),'wood',bias=.6); [m.add(cube((x,.03,.55),(.22,.045,.16),(0,x*20,0),bev=.2),'wall',bias=.8) for x in (-1.6,-.9,-.2,.5,1.2,1.8)]
def boards(m,slit=False):  # one bay of the outer wall, 2.25 x 3.4: a stone foot, upright boards, a rail; the light comes in between them
    m.add(cube((0,.28,-.02),(1.125,.28,.20),bev=.12),'wall',bias=.2); r=RNG(2220+slit)
    for i in range(7):
        x=-.96+.32*i
        if slit and i in(3,): m.add(cube((x,2.0,-.10),(.13,1.25,.02)),'fire',bias=1.2); continue
        m.add(cube((x,1.98,-.02),(.150,1.44,.045),bev=.1),'wood',bias=(.0,.7,-.4,.4,-.2,.9,.1)[i]-.3)
    [m.add(cube((0,y,.05),(1.125,.075,.05),bev=.1),'wood',bias=.5) for y in (.68,2.05,3.36)]; m.add(cube((-1.06,1.95,.06),(.09,1.5,.09),bev=.1),'wood',bias=.8); [m.add(ell((r.uniform(-.9,.9),.60,.16),(r.uniform(.10,.24),.05,.07),nu=7,nv=5),'straw',bias=r.uniform(-.8,.4)) for _ in range(5)]
def barn_in(m): boards(m)
def barn_slit(m): boards(m,True)
def hay_bank(m,h,seed):   # hay up to the roof, with a face that has been cut
    r=RNG(seed+50); m.add(cube((0,h/2-.02,-.12),(1.12,h/2-.02,.34),bev=.10),'must',bias=-1.4); hay_face(m,h,.22,seed,1.1); [m.add(tube([(q*1.06,.10+.20*j,-.42),(q*1.06,.10+.20*j,.18)],[.12,.12],6),('must','stubble','straw')[(j*2+(q>0))%3],bias=-.9+.12*(j%4)) for q in (1,-1) for j in range(int((h-.08)/.20))]; m.add(ell((0,h-.02,-.05),(1.14,.12,.42),pw=3.),'stubble',bias=-.5)
    stalks(m,(-.5,h+.04,.05),.25,.60,.0,.22,20,seed=seed,ramp='straw',th=.014,sq=.4,bias=-.6); stalks(m,(.5,h+.04,.05),.25,.60,.0,.20,20,seed=seed+1,ramp='must',th=.014,sq=.4,bias=.4)
    [m.add(tube([(x,.012,z),(x+.12*np.cos(a),.03,z+.10*np.sin(a)),(x+.24*np.cos(a),.012,z+.2*np.sin(a))],[.010,.012,.004],4),'straw',bias=r.uniform(-.6,.8)) for x,z,a in zip(r.uniform(-1,1,18),r.uniform(.42,.75,18),r.uniform(0,6.2,18))]
def hay_high(m): hay_bank(m,2.6,2230)
def hay_high_b(m): hay_bank(m,3.1,2232); bm(m,(.70,-.02,.62),(.52,2.9,.42),.030,1.4); bm(m,(.30,-.02,.62),(.24,2.9,.42),.030,1.4); [bm(m,(.29,.35+.36*k,.60-.025*k),(.68,.35+.36*k,.60-.025*k),.020,1.6) for k in range(7)]      # with a ladder
def hay_low(m): hay_bank(m,.82,2234); hay_face(m,.82,-.46,2235,1.1)      # seen from behind as often as from the front
def hay_side(m): k=Model('k'); hay_bank(k,2.0,2236); lay(m,k,ry(90),(-.10,0,0),floor=-9)
# ---------------------------------------------------------------- the hill
def boundary_stone(m): m.add(cube((0,.42,0),(.20,.46,.15),(0,6,3),bev=.4),'wall',bias=.8); m.add(tube([(-.05,.58,.165),(.05,.46,.165),(-.05,.34,.165),(.05,.24,.165)],[.014]*4,4),'ink',bias=1.); m.add(ell((.05,.84,.02),(.14,.05,.10)),'moss',bias=.8); stalks(m,(0,.0,.05),.18,.34,.0,.22,14,seed=95,ramp='grass',th=.014)
def harrow_post(m):       # oak, taller than two men; an iron cap to be struck; the old harrow's teeth are nailed round it. It stands loose and leans
    k=Model('k'); k.add(tube([(0,-.4,0),(0,1.4,0),(0,2.9,0)],[.21,.19,.17],10),'wood',bias=-.2); k.add(tube([(0,2.72,0),(0,2.95,0),(0,3.05,0)],[.20,.22,.16],10),'iron',bias=.8); [k.add(tube([(.20*np.sin(a),1.1+.42*j,.20*np.cos(a)),(.42*np.sin(a),1.0+.42*j,.42*np.cos(a))],[.035,.006],5),'iron',bias=1.4) for j in range(4) for a in np.arange(.3+.5*j,6.4+.5*j,1.57)]; [k.add(tube([(.195*np.sin(t),y,.195*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.022]*13,4),'red',bias=-.2) for y in (.55,.62)]; lay(m,k,rz(9)@rx(-5),(0,0,0),floor=-9); [m.add(ell((.38*np.sin(a),.03,.36*np.cos(a)),(.16,.08,.13),nu=8,nv=5),'earth',bias=.3+.8*(int(a*3)%2)) for a in np.arange(0,6.2,.8)]
def harrow_post_in(m):    # driven in: straight, half as high, the earth cracked round it
    m.add(tube([(0,-.4,0),(0,.5,0),(0,1.25,0)],[.21,.20,.18],10),'wood',bias=.1); m.add(tube([(0,1.08,0),(0,1.31,0),(0,1.40,0)],[.21,.23,.18],10),'iron',bias=1.4); [m.add(tube([(.20*np.sin(a),.62+.36*j,.20*np.cos(a)),(.42*np.sin(a),.52+.36*j,.42*np.cos(a))],[.035,.006],5),'iron',bias=1.4) for j in range(2) for a in np.arange(.3+.5*j,6.4+.5*j,1.57)]; [m.add(tube([(.24*np.sin(a),.02,.24*np.cos(a)),(.55*np.sin(a+.1),.02,.50*np.cos(a+.1)),(.95*np.sin(a-.1),.012,.85*np.cos(a-.1))],[.035,.028,.004],4,flat=.3),'ink',bias=.6) for a in np.arange(.2,6.2,.9)]; [m.add(ell((.34*np.sin(a),.02,.32*np.cos(a)),(.15,.07,.12),nu=8,nv=5),'earth',bias=.6) for a in np.arange(.5,6.2,.9)]
def plough_broken(m): [bm(m,a,b,w,q) for a,b,w,q in (((-1.1,.55,.0),(.9,.34,.0),.055,.8),((-1.1,.55,.0),(-1.75,.88,.18),.035,1.2),((-1.0,.52,-.04),(-1.62,.80,-.26),.035,1.),((.1,.42,.0),(.05,.0,.05),.05,.6))]; m.add(slab([(-.30,.22),(.10,.24),(.46,-.02),(.30,-.20),(-.20,-.10)],.03,(.25,.18,.10),(0,14,-18),bevel=.2),'iron',bias=.6); m.add(tube([(.75,.36,.0),(.80,.02,.0)],[.02,.012],5),'iron',bias=1.4); k=Model('k'); ring(k,(0,0,0),.30,.035,'wood',.8,17); [k.add(tube([(0,0,0),(.30*np.sin(a),0,.30*np.cos(a))],[.02,.018],4),'wood',bias=1.2) for a in np.arange(0,6.2,1.05)]; lay(m,k,rz(68)@rx(8),(1.15,.22,.25),floor=.0); [m.add(ell((x,.0,z),(.18,.07,.12),nu=8,nv=5),'earth',bias=.5) for x,z in ((.3,.25),(.0,.2),(.5,.05))]
def rook_one(m): bird(m)      # one of the nine; view/beast/road.rs sets them side by side
def rook_wall(m):         # two and a half courses of field stone, for the nine; low enough to step over
    r=RNG(2211)
    for c,(y,n) in enumerate(((.13,9),(.36,10),(.53,8))):
        w=2.15/n*2; [m.add(ell((-2.15+w*(i+.5)+r.uniform(-.03,.03),y,r.uniform(-.03,.03)),(w*.54,.14 if c<2 else .085,.25-.04*c),(0,r.uniform(-9,9),r.uniform(-5,5)),pw=3.2,nu=10,nv=7),'wall' if r.random()<.7 else 'stone',bias=r.uniform(-.5,1.1)) for i in range(n)]
def bell_clapper(m):      # the tongue of the great bell: 1.7 m of iron, half in the threshing floor, straw still round it; old writing, worn bright where it struck
    k=Model('k'); k.add(tube([(0,1.52,0),(0,1.20,0),(0,.60,0),(0,.34,0)],[.050,.062,.090,.120],10),'iron',bias=1.0); k.add(tube([(0,.40,0),(0,.24,0),(0,.06,0),(0,-.10,0)],[.120,.235,.250,.150],14),'iron',bias=1.3); k.add(tube([(0,-.08,0),(0,-.26,0)],[.105,.080],10),'iron',bias=.5)
    k.add(tube([(.13*np.sin(t),1.64+.13*np.cos(t),0) for t in np.linspace(0,2*np.pi,15)],[.042]*15,7),'iron',bias=1.6); [k.add(tube([(r_*np.sin(t),y,r_*np.cos(t)) for t in np.linspace(0,2*np.pi,17)],[.018]*17,5),'bronze',bias=1.4) for y,r_ in ((.70,.090),(.78,.086),(1.12,.068))]; k.add(ell((.17,.15,.10),(.10,.10,.12)),'steel',bias=1.6)
    lay(m,k,rz(58)@ry(20),(-.45,.30,0),floor=-9); r=RNG(2212)
    for _ in range(40): a=r.uniform(0,6.28); q=r.uniform(.25,.85); x,z=-.45+q*np.cos(a)*1.25,q*np.sin(a)*.7; b=a+r.normal(0,.9); m.add(tube([(x,.03,z),(x+.12*np.cos(b),.10,z+.12*np.sin(b)),(x+.26*np.cos(b),.02,z+.26*np.sin(b))],[.012,.014,.005],4),'straw' if r.random()<.7 else 'stubble',bias=r.uniform(-.6,1.2))
    [m.add(ell((-.45+r.normal(0,.35),.02,r.normal(0,.22)),(r.uniform(.08,.16),r.uniform(.04,.09),r.uniform(.06,.12)),nu=8,nv=5),'earth',bias=r.uniform(-.4,.9)) for _ in range(9)]
if __name__=='__main__':
    for n,b in {k:v for k,v in globals().items() if k in 'barn_in barn_slit hay_high hay_high_b hay_low hay_side toll_bar barn_post hay_wall sack_stack grain_bin flail_rack winnow_fan tithe_table beam_fallen barn_door boundary_stone harrow_post harrow_post_in plough_broken rook_one rook_wall bell_clapper'.split()}.items(): weapon(n,b)
