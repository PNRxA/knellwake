"""What stands on the flats of Saltmere: rotten wood, wet rope, black stone, things for catching."""
import numpy as np
from kit import *
from figures import weapon
A=np.array; PI=np.pi; BAY=2.25; box=cube
def drip(m,c,r,n,L,ramp='weed',seed=0,sq=1.):
    """weed that hangs down round a middle"""
    g=np.random.default_rng(seed)
    for i in range(n): a=2*PI*(i+g.uniform(-.4,.4))/n; p=A(c,float)+(r*np.sin(a),0,r*np.cos(a)*sq); l=L*g.uniform(.5,1.2); m.add(tube([p,p+(.03*np.sin(a),-l*.6,.03*np.cos(a)),p+(.01,-l,.02)],[.022,.026,.006],4),ramp,bias=g.choice([-.8,0,.7]))
def pile(m,x,z,h,r,seed,lean=(0,0),crust=True):
    """a post that has stood in the sea for a hundred years"""
    g=np.random.default_rng(seed); m.add(tube([(x,-.3,z),(x+lean[0]*.5,h*.5,z+lean[1]*.5),(x+lean[0],h,z+lean[1])],[r*1.05,r,r*.86],8),'wood',bias=.4); m.add(ell((x+lean[0],h,z+lean[1]),(r*.84,.03,r*.84)),'wood',bias=1.9)
    if crust: m.add(tube([(x,-.1,z),(x+lean[0]*.2,h*.22,z+lean[1]*.2),(x+lean[0]*.36,h*.40,z+lean[1]*.36)],[r*1.22,r*1.20,r*1.02],8),'weed',bias=-.6); [m.add(ell((x+lean[0]*u+r*1.05*np.sin(a),h*u,z+lean[1]*u+r*1.05*np.cos(a)),(.028,.026,.028)),'shell',bias=g.uniform(-1.2,.6)) for a,u in zip(g.uniform(-2,2,7),g.uniform(.1,.5,7))]
def coil(m,x,z,y0,r,n,ramp='sack'): [m.add(tube([(x+r*np.sin(t),y0+.055*k+.05*t/6.3,z+r*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.028]*13,5),ramp,bias=[.8,.1][k%2]) for k in range(n)]
def mooring_post(m): pile(m,0,0,1.25,.17,1,(.06,.02)); coil(m,.045,.015,.74,.20,3); m.add(tube([(.2,.74,.05),(.34,.40,.16),(.50,.03,.30),(.80,.02,.34)],[.026]*4,5),'sack',bias=.5)
def groyne(m,seed=0):     # one bay: five rotten posts and what is left of the planks
    g=np.random.default_rng(20+seed); hs=[.95,.62,1.05,.38,.80] if not seed else [.55,.98,.30,.86,.66]
    for i in range(5): pile(m,-BAY/2+BAY/5*(i+.5),0,hs[i]+g.uniform(-.06,.06),.105,30+i+seed*7,(g.uniform(-.05,.05),g.uniform(-.06,.06)))
    for k,y in enumerate((.20,.44)): x0=g.uniform(-1.1,-.7); x1=g.uniform(.3,1.1); m.add(box(((x0+x1)/2,y,.10),((x1-x0)/2,.075,.03),(0,0,g.uniform(-3,3)),bev=.1),'wood',bias=[-.2,.5][k])
    drip(m,(0,.42,.13),.05,3,.3,seed=seed); drip(m,(-.7,.30,.13),.05,3,.24,seed=seed+4)
def lamp_post(m):
    pile(m,0,0,2.0,.10,3,(.05,.0)); m.add(tube([(.05,1.86,0),(.22,2.12,0),(.46,2.10,0),(.52,1.98,0)],[.035,.034,.030,.022],6),'iron',bias=1.6); c=A([.52,1.72,0]); m.add(ell(c+(0,.19,0),(.17,.07,.17),pw=1.6),'iron',bias=1.8); m.add(box(c+(0,-.16,0),(.13,.025,.13),bev=.3),'iron',bias=1.6); m.add(box(c,(.085,.14,.085),bev=.4),'fire',bias=2.0)
    [m.add(tube([c+(a*.12,.15,b*.12),c+(a*.12,-.15,b*.12)],[.016]*2,4),'iron',bias=1.6) for a in (1,-1) for b in (1,-1)]; coil(m,.03,0,1.1,.115,2)
def tide_bowl(m):         # a bowl as wide as a wheel hangs low between two posts, for whoever comes by water: each flood fills it, each ebb has emptied it a little
    y=.98
    for q in (1,-1): pile(m,q*.52,0,2.05,.10,8+q,(-q*.10,0)); m.add(tube([(q*.24,2.02,0),(q*.34,1.52,.0),(q*.395,y,0)],[.019]*3,5),'sack',bias=1.)
    m.add(tube([(-.68,1.98,0),(0,2.06,0),(.68,1.98,0)],[.09,.085,.09],7),'wood',bias=1.2)
    m.add(tube([(0,y-.33,0),(0,y-.30,0),(0,y-.22,0),(0,y-.10,0),(0,y,0)],[.13,.21,.32,.39,.41],18),'wood',bias=1.9); m.add(tube([(.405*np.sin(t),y+.005,.405*np.cos(t)) for t in np.linspace(0,2*PI,23)],[.036]*23,5),'wood',bias=3.2)
    m.add(ell((0,y+.012,0),(.375,.014,.375),nu=20,nv=5),'drown',bias=.6); m.add(ell((.12,y+.024,-.12),(.15,.008,.09),nu=10,nv=4),'foam',bias=.6)
    m.add(tube([(-.06,y+.02,.10),(-.28,y+.17,.17),(-.47,y+.30,.23)],[.024,.020,.026],6),'wicker',bias=2.4); m.add(ell((.20,y+.03,.14),(.065,.030,.050)),'shell',bias=1.2); m.add(ell((.33,y+.045,-.02),(.045,.030,.040)),'shell',bias=.4); drip(m,(0,y-.10,0),.39,8,.24,seed=2)
def basketcage(m,c,rx,ry,L,ax='x',seed=0,ramp='wicker'):
    """an eel trap: hoops and withies, a dark throat"""
    c=A(c,float); P=(lambda u,a,s=1.:c+((u,ry*s*np.cos(a),rx*s*np.sin(a)) if ax=='x' else (rx*s*np.sin(a),u,ry*s*np.cos(a)) if ax=='y' else (rx*s*np.sin(a),ry*s*np.cos(a),u)))
    m.add(tube([P(-L/2,0,0.),P(L/2,0,0.)],[min(rx,ry)*.80]*2,9),'ink',bias=1.5)
    for k in range(5): u=-L/2+L*k/4; s=[.80,1.,1.05,1.,.72][k]; m.add(tube([P(u,t,s) for t in np.linspace(0,2*PI,13)],[.024]*13,4),ramp,bias=.9)
    for i in range(12): a=2*PI*i/12; m.add(tube([P(-L/2,a,.80),P(-L/4,a,1.),P(0,a,1.05),P(L/4,a,1.),P(L/2,a,.72)],[.019]*5,4),ramp,bias=[.3,-.5][i%2])
def eel_rack(m):          # poles with traps and split fish drying; its body reaches to x = 1.2 either way
    for q in (1,-1): pile(m,q*1.2,-.0,1.55,.075,40+q,(0,.0),False); m.add(tube([(q*1.2,0,.45),(q*1.2,1.5,0)],[.04,.035],6),'wood',bias=.4)
    m.add(tube([(-1.4,1.50,0),(1.4,1.46,0)],[.045,.045],6),'wood',bias=1.4); m.add(tube([(-1.3,.84,.10),(1.3,.88,.10)],[.032]*2,6),'wood',bias=1.)
    for k,x in enumerate((-.95,-.62,-.28,.10,.42)): m.add(slab([(-.05,0),(.05,0),(.085,-.28),(.03,-.52),(.08,-.62),(-.08,-.62),(-.03,-.52),(-.085,-.28)],.014,(x,1.46,.02),(0,[8,-12,5,14,-6][k],0)),'shell' if k%2 else 'drown',bias=[.0,1.4][k%2]-.4,flat=True)
    basketcage(m,(.88,1.10,.05),.17,.17,.62,'y',1); basketcage(m,(-.30,.30,.12),.21,.20,.8,'x',2); basketcage(m,(.62,.24,.18),.20,.19,.7,'x',3)
def salt_pan(m):          # a low round basin of clay, white with salt, and a heap in it
    m.add(tube([(0,.0,0),(0,.16,0),(0,.30,0),(0,.34,0)],[.94,.92,.84,.76],20),'stone',bias=1.2); m.add(tube([(0,.30,0),(0,.345,0)],[.76,.74],20),'shell',bias=-.2); m.add(tube([(.1,.30,-.05),(.1,.46,-.05),(.1,.66,-.05)],[.56,.34,.05],12),'shell',bias=.6); m.add(tube([(.84*np.sin(t),.33,.84*np.cos(t)) for t in np.linspace(0,2*PI,25)],[.055]*25,5),'stone',bias=2.6)
    m.add(tube([(-.75,.36,.45),(.35,.95,.05)],[.022,.022],5),'wood',bias=1.6); m.add(box((-.86,.33,.52),(.16,.02,.10),(0,40,20),bev=.1),'wood',bias=1.2)
def chapel_pillar(m):     # a bundle of shafts, broken off; the tide mark halfway up
    m.add(box((0,.14,0),(.66,.14,.66),bev=.12),'wall',bias=.8); m.add(tube([(0,.28,0),(0,.42,0)],[.56,.46],16),'wall',bias=1.2); g=np.random.default_rng(6)
    for k in range(9): y=.42+.30*k; m.add(tube([(0,y,0),(0,y+.285,0)],[.33,.33],12),'wall',bias=g.choice([-.4,0,.4]))
    for i in range(8): a=2*PI*(i+.5)/8; h=2.9-.55*(i%3)-.25*np.sin(i*2.); m.add(tube([(.37*np.sin(a),.36,.37*np.cos(a)),(.37*np.sin(a),h,.37*np.cos(a))],[.088,.088],7),'wall',bias=.9); m.add(tube([(.37*np.sin(a),.34,.37*np.cos(a)),(.37*np.sin(a),1.05,.37*np.cos(a))],[.098,.094],7),'weed',bias=-1.)
    m.add(ell((0,3.05,0),(.36,.22,.34),pw=3),'wall',bias=.6); [m.add(ell((.44*np.sin(a),y,.44*np.cos(a)),(.034,.030,.034)),'shell',bias=g.uniform(-1,.8)) for a,y in zip(g.uniform(-1.8,1.8,16),g.uniform(.4,1.2,16))]; drip(m,(0,1.15,0),.44,12,.34,seed=3)
def boat_wreck(m):        # a clinker boat on its side; ribs like fingers. Long axis x, 5 m
    L=2.5
    def hull(u,v): w=.95*(1-abs(u)**2.6); return A([L*u,.10+.95*(1-np.cos(v))*.62+.30*abs(u)**3,-.35+w*np.sin(v)])      # v from keel to gunwale
    for s,(v0,v1),b in ((1,(0,1.45),.2),(-1,(0,.95),.5)):
        n=6
        for k in range(n):
            a,c=v0+(v1-v0)*k/n,v0+(v1-v0)*(k+1)/n; U=np.linspace(-.98,.98,15)
            for i in range(14):
                if (s<0 and k>2 and 4<i<10) or (s>0 and k==4 and i in(9,10)): continue
                P=[hull(U[i],s*a),hull(U[i+1],s*a),hull(U[i+1],s*c)+(0,.0,.03*s),hull(U[i],s*c)+(0,.0,.03*s)]; V=A(P); m.add((V,A([[0,1,2],[0,2,3]])),'wood',bias=b+[.6,-.3][k%2],flat=True)
    for u in np.linspace(-.8,.8,9): m.add(tube([hull(u,v)+(0,.05,0) for v in np.linspace(-1.35,1.62,9)],[.045]*9,5),'wood',bias=1.6)
    m.add(tube([hull(u,0)+(0,-.02,0) for u in np.linspace(-1,1,11)],[.075]*11,6),'wood',bias=.2); m.add(tube([hull(-1,0),hull(-1,0)+(-.18,.75,.0),hull(-1,0)+(-.12,1.15,0)],[.08,.075,.05],6),'wood',bias=1.2); m.add(tube([(.3,.3,-.3),(.9,1.3,-1.1),(1.2,1.9,-1.55)],[.07,.06,.045],7),'wood',bias=1.); drip(m,(.2,.85,.52),.6,10,.4,seed=5,sq=.1); m.add(tube([(-1.2,.12,.8),(-.4,.03,1.05),(.5,.03,.95),(1.1,.03,1.2)],[.03]*4,5),'sack',bias=.6)
def raft(m):              # 8 x 5 m as the map has it: logs side by side, two cross beams, rope; its deck is y = 0.05
    g=np.random.default_rng(11); n=17
    for i in range(n): x=-4+8*(i+.5)/n; m.add(tube([(x,-.16,-2.5+g.uniform(-.14,.1)),(x+g.uniform(-.02,.02),-.16,0),(x,-.16,2.5+g.uniform(-.1,.14))],[.215,.225,.21],9,up=(0,1,0)),'wood',bias=g.choice([-.5,0,.4,.8])); m.add(ell((x,-.16,2.52),(.17,.17,.05)),'wood',bias=2.2)
    for z in (-1.8,1.8): m.add(tube([(-4.0,.07,z),(0,.08,z),(4.0,.07,z)],[.07,.075,.07],7),'wood',bias=1.4); [m.add(tube([(-4+8*(i+.5)/n-.1,.02,z+.12),(-4+8*(i+.5)/n,.15,z),(-4+8*(i+.5)/n+.1,.02,z-.12)],[.024]*3,4),'sack',bias=.8) for i in range(0,n,2)]
    for x in (-3.7,3.7): pile(m,x,-2.2,.75,.09,60+int(x),(0,0),False); coil(m,x,-2.2,.42,.11,2)
def quay_edge(m,seed=0):  # south edge of a causeway: a low kerb of dressed black stone; feet stay visible
    g=np.random.default_rng(70+seed); x=-BAY/2
    while x<BAY/2-.05: w=min(g.uniform(.42,.75),BAY/2-x); m.add(box((x+w/2,.07,0),(w/2-.012,.10+g.uniform(-.015,.02),.17),bev=.2),'stone',bias=g.choice([.2,.7,1.1])); x+=w
    if seed: drip(m,(g.uniform(-.7,.7),.12,.17),.10,4,.16,seed=seed)
def bollard(m): m.add(tube([(0,0,0),(0,.42,0),(0,.50,0),(0,.60,0)],[.15,.13,.19,.10],10),'iron',bias=1.0); coil(m,0,0,.16,.16,2)
def sign(m): pile(m,0,0,1.0,.06,5,(.04,0),False)
def shells(m): g=np.random.default_rng(2); [m.add(ell((g.normal(0,.22),.03,g.normal(0,.13)),(.05,.035,.045),(0,g.uniform(0,180),0)),'shell',bias=g.uniform(-1.4,.8)) for _ in range(12)]
def anchor(m,s=1.):       # lies along -y from its ring
    m.add(tube([(0,.0,0),(0,-1.7*s,0)],[.075*s,.085*s],7),'iron',bias=1.0); m.add(tube([(.16*s*np.sin(t),.14*s+.16*s*np.cos(t),0) for t in np.linspace(0,2*PI,13)],[.035*s]*13,5),'iron',bias=1.6); m.add(tube([(-.55*s,-.28*s,0),(.55*s,-.28*s,0)],[.06*s,.06*s],6),'wood',bias=1.)
    m.add(tube([(1.0*s*np.sin(t),-.82*s-.98*s*np.cos(t),0) for t in np.linspace(-1.25,1.25,15)],[.03*s]+[.085*s]*13+[.03*s],7),'iron',bias=.8)
    for q in (1,-1): p=A([q*1.0*s*np.sin(1.25),-.82*s-.98*s*np.cos(1.25),0]); m.add(slab([(0,.32*s),(.20*s,-.06*s),(0,-.16*s),(-.20*s,-.06*s)],.03*s,p+(-q*.02,.02,0),(0,90,q*18),bevel=.3),'iron',bias=2.0,flat=True)
    drip(m,(0,-.28*s,0),.3*s,7,.3,seed=9,sq=.2)
def gable(m,side=1):      # what stands of the west front: half a pointed wall with half a rose in it, nine metres wide; the high end is at x = +4.5 * side
    g=np.random.default_rng(17); H0,H1=1.6,7.2
    top=lambda x:H0+(H1-H0)*np.clip((x*side+4.5)/9,0,1)**1.15+.35*np.sin(x*2.7)
    y=0
    while y<H1:
        q=.34; x=-4.5+(int(y/q)%2)*.22
        while x<4.5:
            w=g.uniform(.45,.72); c=x+w/2; rr=np.hypot((c-side*4.7),(y+q/2-4.5))
            door=abs(c)<1.05 and y<2.0+1.2*(1-abs(c)/1.05)
            if y+q*.5<top(c) and not rr<1.75 and not door: m.add(box((c,y+q/2,0),(w/2-.010,q/2-.010,.30),bev=.16),'wall',bias=g.choice([-.5,-.1,.3,.6]))
            x+=w
        y+=q
    for r0,b in ((1.80,1.4),(1.30,.8)): m.add(tube([(side*4.7+r0*np.sin(t),4.5+r0*np.cos(t),.20) for t in (np.linspace(-PI,0,15) if side>0 else np.linspace(0,PI,15))],[.10]*15,6),'wall',bias=b)
    for k in range(5): t=(-PI+PI*(k+.5)/5)*(1 if side>0 else -1); m.add(tube([(side*4.7+.35*np.sin(t),4.5+.35*np.cos(t),.15),(side*4.7+1.75*np.sin(t),4.5+1.75*np.cos(t),.15)],[.055]*2,5),'wall',bias=1.)
    m.add(tube([(1.15*np.sin(t)*1.0,1.95+1.35*np.cos(t)**1.0 if abs(t)<1.57 else 1.95,.32) for t in np.linspace(-1.57,1.57,13)],[.10]*13,6),'wall',bias=1.5)
    for q in (1,-1): m.add(tube([(q*1.15,0,.32),(q*1.15,1.95,.32)],[.11]*2,7),'wall',bias=1.2)
    drip(m,(0,.8,.24),.10,3,.5,seed=2); [m.add(ell((x,g.uniform(.05,.7),.31),(g.uniform(.10,.3),g.uniform(.08,.2),.05)),'weed',bias=g.uniform(-1.6,-.6)) for x in np.linspace(-4.2,4.2,17)]
def beacon(m):            # a perch: a mast with a cage and a light, stands out in the water
    pile(m,0,0,4.4,.13,21,(.10,.0)); [m.add(tube([(x,-.2,z),(.05,2.0,0)],[.07,.05],6),'wood',bias=.6) for x,z in ((-.8,.3),(.8,.35),(0,-.8))]; m.add(tube([(.10,4.3,0),(.10,4.5,0)],[.30,.32],10),'iron',bias=1.4); [m.add(tube([(.10+.30*np.sin(a),4.5,.30*np.cos(a)),(.10+.24*np.sin(a),5.0,.24*np.cos(a)),(.10,5.25,0)],[.03]*3,5),'iron',bias=1.4) for a in np.arange(0,6.2,1.05)]; m.add(ell((.10,4.72,0),(.16,.20,.16)),'fire',bias=1.8); m.add(slab([(0,.25),(.75,.05),(.65,-.25),(0,-.2)],.02,(.12,3.6,0),(0,-14,0)),'red',bias=.4,flat=True)
def ropecoil(m): [coil(m,0,0,.03,.34-.07*k,1) for k in range(4)]; m.add(tube([(.36,.04,0),(.8,.03,.25),(1.2,.03,.1),(1.7,.03,.3)],[.028]*4,5),'sack',bias=.5)
def netheap(m):          # a wet net thrown down in folds, floats still on it
    g=np.random.default_rng(8)
    for (x,z,r,h) in ((-.18,0,.40,.26),(.22,.06,.36,.32),(.02,-.12,.34,.20)):
        m.add(tube([(x,.0,z),(x,h*.55,z),(x,h,z)],[r,r*.72,.05],12,flat=.75),'drown',bias=-.3)
        for i in range(13):
            a=2*PI*i/13
            for s in (1,-1): m.add(tube([(x+r*1.03*np.cos(a),.02,z+r*.77*np.sin(a)),(x+r*.76*np.cos(a+s*.35),h*.55,z+r*.56*np.sin(a+s*.35)),(x+.06*np.cos(a+s*.7),h+.01,z+.05*np.sin(a+s*.7))],[.013]*3,4),'sack',bias=g.choice([-.5,.3,.9]))
    for k in range(9): a=.7*k; m.add(ell((.56*np.cos(a)*(1+.1*np.sin(3*a)),.05,.38*np.sin(a)+.02),(.055,.045,.05)),'orange',bias=g.uniform(-1.,.2))
def plank(m): m.add(box((0,.05,0),(.95,.03,.12),(0,0,2),bev=.1),'wood',bias=1.); m.add(box((.1,.10,.10),(.7,.03,.11),(0,14,-3),bev=.1),'wood',bias=.3)
if __name__=='__main__':
    P=dict(mooring_post=mooring_post,lamp_post=lamp_post,tide_bowl=tide_bowl,eel_rack=eel_rack,salt_pan=salt_pan,chapel_pillar=chapel_pillar,boat_wreck=boat_wreck,raft=raft,bollard=bollard,shells=shells,ropecoil=ropecoil,netheap=netheap,plank=plank,beacon=beacon,gable_l=lambda m:gable(m,1),gable_r=lambda m:gable(m,-1),sea_anchor=anchor)
    for n,b in dict(groyne=groyne,groyne_b=lambda m:groyne(m,1),quay_edge=quay_edge,quay_edge_b=lambda m:quay_edge(m,1)).items(): weapon(n,b,False)
    for n,b in P.items(): weapon(n,b)
