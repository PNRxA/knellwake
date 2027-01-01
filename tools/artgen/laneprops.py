"""What stands by the Lych Lane: an overturned coach and its horse, wayside shrines, a bell on a post, an oak, milestones, gibbets."""
import numpy as np
from kit import *
from figures import weapon
from graveprops import courses, ivy
A=np.array; PI=np.pi; box=cube
def lay(m,k,R,at=(0,0,0),floor=0.):       # puts a finished model into another one, turned; nothing sinks into the ground
    for v,n,u,b,w,f in zip(k.V,k.N,k.U,k.B,k.W,k.F): q=v@R.T+A(at); q[:,1]=np.maximum(q[:,1],floor); m.V.append(q); m.N.append(n@R.T); m.U.append(u); m.B.append(b); m.W.append(w); m.F.append(f+m.n)
    m.n+=k.n
def wheel(m,c,R,ramp='wood',gone=(),spokes=10):
    c=A(c,float); P=lambda t,q=1.:c+(q*R*np.sin(t),q*R*np.cos(t),0); m.add(tube([P(t) for t in np.linspace(0,2*PI,25)],[.050]*25,6),ramp,bias=1.5); m.add(tube([P(t,1.07) for t in np.linspace(0,2*PI,25)],[.022]*25,5),'iron',bias=1.8)
    [m.add(tube([c,P(t)],[.034,.024],5),ramp,bias=1.) for i,t in enumerate(np.linspace(0,2*PI,spokes+1)[:-1]) if i not in gone]; m.add(tube([c+(0,0,-.11),c+(0,0,.11)],[.10,.10],8),'iron',bias=1.2)
def coach_up(m):          # upright, 3.4 m long, the horses in front at +x
    side=[(-1.18,.98),(-1.02,.62),(-.55,.46),(.55,.46),(1.00,.60),(1.16,.95),(1.10,1.96),(-1.10,1.96)]
    m.add(slab(side,.62,(0,0,0),bevel=.02),'capeb',bias=1.0,flat=True)
    for q in (1,-1):      # panels, a window with its blind, gilt lines, a door
        z=q*.64; m.add(slab([(x*.94,y*.985+.02) for x,y in side],.012,(0,0,z)),'cape',bias=.2,flat=True)
        for x in (-.76,.76): m.add(box((x,1.52,z+q*.02),(.21,.25,.015)),'ink',bias=2.); [m.add(box((x+a,1.52+b,z+q*.035),(c,d,.014)),'gold',bias=-.3) for a,b,c,d in ((0,.27,.24,.022),(0,-.27,.24,.022),(.23,0,.022,.27),(-.23,0,.022,.27))]
        m.add(tube([(-1.14,1.10,z+q*.03),(1.12,1.10,z+q*.03)],[.026]*2,5),'gold',bias=.1); m.add(tube([(-1.0,.72,z+q*.03),(-.5,.55,z+q*.03),(.5,.55,z+q*.03),(1.0,.70,z+q*.03)],[.022]*4,5),'gold',bias=-.6)
    m.add(box((0,1.20,-.66),(.36,.66,.012)),'ink',bias=.6)                                                                    # the door on the upper side stands open
    m.add(slab([(-.35,0),(.35,0),(.35,1.30),(-.35,1.30)],.03,(-.40,.56,-.98),(0,72,0)),'cape',bias=.9,flat=True); m.add(box((-.41,1.52,-1.02),(.02,.22,.20)),'ink',bias=2.)
    m.add(ell((0,1.98,0),(1.20,.17,.70),pw=3.4),'leather',bias=-.2); [m.add(tube([(x,2.08,-.55),(x,2.24,-.55),(x,2.24,.55),(x,2.08,.55)],[.020]*4,5),'iron',bias=1.8) for x in (-.95,-.3,.35,.95)]; [m.add(tube([(-.98,2.24,z),(.98,2.24,z)],[.020]*2,5),'iron',bias=1.8) for z in (.55,-.55)]
    m.add(box((-.45,2.28,.05),(.36,.17,.30),(0,8,0),bev=.12),'wicker',bias=-.6); m.add(tube([(-.45,2.10,.36),(-.45,2.47,.36),(-.45,2.47,-.27),(-.45,2.10,-.27)],[.022]*4,5),'leather',bias=1.6)
    m.add(box((1.42,1.42,0),(.26,.06,.50),(0,0,-6),bev=.2),'leather',bias=1.2); m.add(box((1.60,1.16,0),(.05,.28,.52),(0,0,-14)),'wood',bias=.6); m.add(box((1.35,1.12,0),(.20,.28,.42)),'wood',bias=-.4)
    m.add(box((0,.42,0),(1.42,.05,.10)),'wood',bias=.8); [m.add(tube([(x,.42,-.86),(x,.42,.86)],[.05]*2,6),'iron',bias=1.2) for x in (-1.02,1.18)]
    for z in (.84,-.84): wheel(m,(-1.02,.62,z),.60,gone=(2,3) if z<0 else ()); wheel(m,(1.18,.48,z),.44,spokes=8)
    m.add(tube([(1.10,1.78,-.74),(1.10,1.98,-.74)],[.085,.075],6),'fire',bias=.9); m.add(tube([(1.10,1.98,-.74),(1.10,2.10,-.74)],[.11,.02],6),'gold',bias=.2); m.add(box((1.10,1.74,-.74),(.10,.035,.10)),'gold',bias=.0)
def coach_wreck(m):       # on its side, the roof towards us; one lamp still burns
    k=Model('k'); coach_up(k); lay(m,k,rot((81,0,0))@rot((0,0,3)),(0,.72,-1.15)); r=np.random.default_rng(601)
    m.add(tube([(1.45,.16,-.2),(2.15,.30,.15),(2.55,.10,.5)],[.055,.05,.045],6),'wood',bias=1.3); m.add(tube([(2.55,.10,.62),(2.9,.05,1.0)],[.045,.02],6),'wood',bias=1.8)      # the shaft has snapped
    wheel_=Model('w'); wheel(wheel_,(0,0,0),.44,gone=(1,),spokes=8); lay(m,wheel_,rot((78,20,0)),(-1.9,.12,1.45))
    m.add(box((.55,.17,1.55),(.36,.17,.24),(4,-24,3),bev=.14),'wicker',bias=-1.4); m.add(box((.35,.30,1.30),(.36,.03,.24),(-52,-24,0),bev=.14),'wicker',bias=-1.)
    for i,c in enumerate(('linen','red','sack','linen','plumcloth')): x,z=.5+r.uniform(-.7,.9),1.95+r.uniform(-.15,.55); a=r.uniform(0,6); m.add(ell((x,.035,z),(r.uniform(.18,.32),.045,r.uniform(.10,.18)),(0,a*57,0),nu=9,nv=6),c,bias=r.uniform(-.2,1.1)); m.add(ell((x+.13*np.sin(a),.07,z+.1*np.cos(a)),(.12,.05,.09),nu=7,nv=5),c,bias=r.uniform(.2,1.2))
    for _ in range(9): m.add(box((r.uniform(-1.9,1.9),.025,r.uniform(1.0,1.9)),(r.uniform(.06,.24),.02,.035),(0,r.uniform(0,180),0)),r.choice(['wood','cape']),bias=r.uniform(.4,1.6))
def dead_horse(m):        # lies on its side as if asleep, the harness still on; back to the north, legs towards us
    b='leather'; q=-.5
    m.add(ell((-.42,.30,-.08),(.50,.31,.42),(0,6,0),nu=18,nv=12),b,bias=q+.1); m.add(ell((.10,.29,-.05),(.56,.29,.40),nu=18,nv=12),b,bias=q); m.add(ell((.55,.28,-.10),(.40,.29,.38),(0,-8,0),nu=16,nv=11),b,bias=q+.1)
    m.add(tube([(.68,.26,-.20),(1.02,.22,-.34),(1.30,.17,-.34),(1.46,.15,-.26)],[.27,.21,.15,.12],11),b,bias=q+.05)
    m.add(tube([(1.38,.16,-.32),(1.52,.15,-.14),(1.63,.12,.10),(1.68,.10,.23)],[.15,.135,.095,.075],11),b,bias=q+.3); m.add(ell((1.69,.10,.26),(.085,.075,.075),nu=9,nv=7),'ink',bias=2.); m.add(tube([(1.44,.22,-.42),(1.50,.25,-.56)],[.05,.008],6),b,bias=q+.6); m.add(tube([(1.53,.275,-.13),(1.58,.262,-.05)],[.013]*2,4),'ink',bias=0)
    [m.add(tube([(.66+.075*i,.42-.018*i,-.40-.012*i),(.70+.075*i,.24,-.58),(.74+.075*i,.05,-.66+.02*(i%3))],[.06,.05,.015],5,flat=.5),'char',bias=[-.4,.6,.1][i%3]) for i in range(10)]
    def leg(a,k,h,f): m.add(tube([a,k],[.135,.075],8),b,bias=q+.1); m.add(tube([k,h],[.070,.050],8),b,bias=q+.2); m.add(tube([h,f],[.052,.055],7),'char',bias=.6); d=A(f)-A(h); d=d/np.linalg.norm(d); m.add(tube([A(f),A(f)+d*.09],[.065,.075],7),'ink',bias=2.2)
    leg((.62,.24,.16),(.80,.17,.62),(.62,.10,.94),(.55,.07,1.05)); leg((.52,.14,.18),(.42,.10,.70),(.52,.07,1.08),(.55,.06,1.20)); leg((-.62,.27,.20),(-.40,.18,.62),(-.66,.11,.98),(-.66,.07,1.10)); leg((-.72,.16,.18),(-.86,.10,.62),(-1.0,.07,1.02),(-1.02,.06,1.14))
    m.add(tube([(-.88,.32,-.10),(-1.12,.22,-.10),(-1.36,.09,.02),(-1.56,.03,.16)],[.05,.075,.08,.015],7),'char',bias=.1)
    t=np.linspace(-.3,PI+.3,13); m.add(tube([(.74+.02*np.cos(a),.27+.33*np.sin(a),-.12+.43*np.cos(a)) for a in t],[.050]*13,6),'wood',bias=1.6); m.add(tube([(.20,.27+.315*np.sin(a),-.05+.42*np.cos(a)) for a in t],[.030]*13,5),'red',bias=-.6); m.add(tube([(.70,.50,.18),(.2,.54,.14),(-.5,.52,.16),(-1.0,.30,.30),(-1.45,.04,.62)],[.022]*5,5),'red',bias=-.2); m.add(tube([(.72,.30,.32),(1.1,.06,.62),(1.5,.03,.92),(1.9,.03,.80)],[.020]*4,5),'red',bias=-.2); m.add(ell((.20,.60,-.04),(.05,.04,.05),nu=7,nv=5),'gold',bias=.8)
def gibbet(m):            # a post, an arm to +x, a cage of iron with somebody's coat in it
    r=np.random.default_rng(610); m.add(tube([(0,-.1,0),(.02,1.6,0),(-.02,3.35,0)],[.13,.115,.10],7),'wood',bias=1.0); m.add(tube([(-.32,3.12,0),(1.22,3.18,0)],[.085,.070],6),'wood',bias=1.2); m.add(tube([(.02,2.35,0),(.72,3.12,0)],[.058]*2,6),'wood',bias=.7)
    [m.add(ell((.24*np.sin(a),.05,.24*np.cos(a)),(.15,.11,.13),(0,a*40,0),pw=3,nu=8,nv=6),'wall',bias=r.uniform(.3,1.)) for a in np.linspace(0,5.5,7)]; [m.add(tube([(1.05,3.12-.10*i,0),(1.05,3.04-.10*i,0)],[.030,.030],5),'iron',bias=1.+(i%2)) for i in range(5)]
    c=lambda y,R,n=13:[(1.05+R*np.sin(t),y,R*np.cos(t)) for t in np.linspace(0,2*PI,n)]; P=[(2.62,.05),(2.48,.20),(2.05,.27),(1.45,.27),(1.20,.17)]
    for a in np.linspace(0,2*PI,9)[:-1]: m.add(tube([(1.05+R*np.sin(a),y,R*np.cos(a)) for y,R in P],[.017]*5,4),'iron',bias=1.9)
    [m.add(tube(c(y,R),[.020]*13,4),'iron',bias=2.1) for y,R in ((2.48,.20),(2.05,.275),(1.45,.275),(1.20,.17))]
    m.add(tube([(1.05,2.22,0),(1.03,1.90,.03),(1.08,1.52,.02),(1.02,1.30,.05)],[.09,.15,.17,.10],8),'shroud',bias=-.3); m.add(tube([(1.08,1.36,.12),(1.12,1.05,.16),(1.07,.82,.15)],[.07,.05,.01],5,flat=.4),'shroud',bias=.6); m.add(ell((1.05,2.30,.02),(.085,.10,.09)),'bone',bias=-.5); m.add(box((1.05,2.29,.10),(.05,.018,.01)),'ink',bias=0)
def milestone(m):         # how far it still is, and a hand that points
    m.add(slab([(-.24,-.05),(.24,-.05),(.25,.58),(.15,.76),(-.15,.76),(-.25,.58)],.13,(0,0,0),(-5,0,3),bevel=.10),'wall',bias=1.0,flat=True); [m.add(box((x,.46,.145),(.018,.10,.008)),'ink') for x in (-.09,0,.09)]; m.add(box((0,.57,.14),(.13,.012,.008)),'ink'); m.add(box((0,.35,.15),(.13,.012,.008)),'ink'); m.add(tube([(-.12,.22,.155),(.10,.22,.155)],[.016]*2,4),'ink'); [m.add(tube([(.12,.22,.155),(.05,.22+d,.155)],[.014]*2,4),'ink') for d in (.05,-.05)]
    [m.add(ell(c,e,nu=8,nv=6),'moss',bias=b) for c,e,b in (((-.2,.05,.12),(.16,.09,.10),-.6),((.18,.03,.12),(.14,.07,.10),.1),((-.02,.755,0),(.16,.035,.12),.2))]
def wayside_bell(m):      # a small bell under a small roof: whoever passes may ring
    m.add(tube([(0,-.1,0),(0,2.15,0)],[.095,.075],7),'wood',bias=1.); m.add(tube([(-.05,1.98,0),(.62,1.98,0)],[.055,.045],6),'wood',bias=1.3); m.add(tube([(0,1.50,0),(.38,1.94,0)],[.038]*2,5),'wood',bias=.8); [m.add(slab([(-.16,0),(.86,0),(.80,.02),(-.10,.02)],.21,(0,2.34,q*.17),(q*38,0,0)),'slate',bias=.8-.7*(q<0),flat=True) for q in (1,-1)]; m.add(box((.34,2.47,0),(.50,.035,.045)),'wood',bias=1.2)
    m.add(tube([(.42,1.93,0),(.42,1.86,0),(.42,1.80,0),(.42,1.66,0),(.42,1.52,0),(.42,1.46,0)],[.03,.09,.12,.145,.19,.225],16),'bronze',bias=2.); m.add(tube([(.42+.228*np.sin(t),1.465,.228*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.018]*17,4),'gold',bias=.2); m.add(ell((.42,1.41,0),(.045,.07,.045)),'iron',bias=1.4); m.add(tube([(.42,1.40,0),(.43,1.10,.03),(.41,.86,.02)],[.014,.016,.030],5),'sack',bias=1.2)
    r=np.random.default_rng(621); [m.add(ell((.22*np.sin(a),.05,.20*np.cos(a)),(.14,.10,.12),(0,a*40,0),pw=3,nu=8,nv=6),'wall',bias=r.uniform(.3,1.)) for a in np.linspace(0,5.4,6)]; [m.add(tube([(0,1.55-.2*i,.08),(.05,1.42-.2*i,.10),(-.02,1.25-.2*i,.09)],[.022,.030,.008],5,flat=.3),['red','linen'][i%2],bias=.6) for i in range(2)]
def wayside_shrine(m):    # a pillar of field stones with a niche and a roof; a small saint, cold candles
    r=np.random.default_rng(630); m.add(box((0,.12,.05),(.72,.12,.56),bev=.12),'wall',bias=.6); m.add(box((0,.28,.08),(.60,.08,.48),bev=.12),'wall',bias=1.1); hole=lambda x,y:abs(x)<.30 and 1.02<y<(1.98-.9*abs(x)); m.add(box((0,1.25,-.12),(.50,.95,.24)),'wall',bias=-.6); courses(m,r,-.54,.54,.34,2.18,.18,.23,skip=hole,d=.16)
    m.add(slab([(-.29,1.0),(.29,1.0),(.29,1.62),(.0,1.98),(-.29,1.62)],.02,(0,0,.10)),'ink',bias=1.6,flat=True); m.add(box((0,.98,.34),(.40,.055,.16),bev=.2),'wall',bias=1.6); m.add(tube([(-.33,1.02,.33),(-.33,1.62,.33),(0,2.04,.33),(.33,1.62,.33),(.33,1.02,.33)],[.045]*5,6),'wall',bias=1.6)
    m.add(tube([(0,1.04,.20),(0,1.30,.20),(0,1.50,.20),(0,1.58,.20)],[.11,.085,.075,.03],9),'statue',bias=.9); m.add(ell((0,1.64,.21),(.055,.068,.055)),'statue',bias=1.4); m.add(tube([(.09*np.cos(t),1.67+.09*np.sin(t),.17) for t in np.linspace(0,2*PI,13)],[.012]*13,4),'gold',bias=.6); m.add(ell((.0,1.40,.28),(.05,.055,.03)),'bronze',bias=1.6)
    for q in (1,-1): m.add(slab([(-.02,0),(.86,-.62),(.86,-.70),(-.02,-.10)] if q>0 else [(.02,0),(-.86,-.62),(-.86,-.70),(.02,-.10)],.44,(0,2.80,.06)),'slate',bias=.9 if q>0 else .4,flat=True)
    m.add(slab([(-.62,2.16),(.62,2.16),(0,2.66)],.03,(0,0,.34)),'wall',bias=.3,flat=True); m.add(tube([(0,2.74,.06),(0,3.12,.06)],[.035,.03],5),'iron',bias=1.8); m.add(tube([(-.13,2.99,.06),(.13,2.99,.06)],[.026]*2,5),'iron',bias=1.8)
    [m.add(tube([(x,1.03,.40),(x,1.03+h,.40)],[.036,.030],7),'wax',bias=b) for x,h,b in ((-.24,.15,-.3),(-.13,.08,.1),(.15,.11,-.2),(.25,.19,.1))]; [m.add(tube([(x,.36,.50),(x,.36+h,.50)],[.040,.034],7),'wax',bias=b) for x,h,b in ((-.42,.13,-.2),(-.30,.07,.2),(.38,.10,0))]; ivy(m,r,.42,2.1,.36,6,1.3,.16); [m.add(ell((x,.05,.55+.05*k),(.16,.07,.10),nu=7,nv=5),'moss',bias=-.4+.4*k) for k,x in enumerate((-.62,.55,.2))]
def shrine_flames(m):     # stands on the same spot once it is lit
    for x,y,z in ((-.24,1.18,.40),(-.13,1.11,.40),(.15,1.14,.40),(.25,1.22,.40),(-.42,.49,.50),(-.30,.43,.50),(.38,.46,.50)): m.add(tube([(x,y,z),(x,y+.04,z),(x+.008,y+.10,z),(x,y+.17,z)],[.010,.032,.024,.002],7),'fire',bias=2.4)
    m.add(slab([(-.26,1.02),(.26,1.02),(.26,1.60),(0,1.92),(-.26,1.60)],.01,(0,0,.135)),'fire',bias=-.4,flat=True)
def oak(m):               # alone in its field for four hundred years: a trunk like a tower, arms that go out flat, a few leaves left
    r=np.random.default_rng(640)
    for i in range(9): a=2*PI*i/9+.2; m.add(tube([(1.45*np.sin(a),-.12,1.25*np.cos(a)),(.80*np.sin(a),.22,.70*np.cos(a)),(.56*np.sin(a+.15),1.0,.50*np.cos(a+.15)),(.52*np.sin(a+.4),2.0,.46*np.cos(a+.4)),(.62*np.sin(a+.6),2.75,.52*np.cos(a+.6))],[.12,.26,.27,.24,.20],8),'bark',bias=r.choice((-.5,.0,.5)))
    m.add(tube([(0,0,0),(0,1.4,0),(0,2.9,0)],[.62,.55,.45],12),'bark',bias=-.8); tips=[]
    def limb(p,d,L,w,k):
        q=[A(p,float)]; d=A(d,float)
        for i in range(4): d=d+A([r.normal(0,.22),r.normal(.05,.16),r.normal(0,.22)]); d/=np.linalg.norm(d); q.append(q[-1]+d*L/4)
        m.add(tube(q,np.linspace(w,w*.45,5),7 if k else 8,up=(0,1,0)),'bark',bias=r.choice((-.3,.2,.6)))
        if k<2: [limb(q[2+(j%3)],d*.6+A([r.normal(0,.7),r.uniform(-.05,.55),r.normal(0,.6)]),L*r.uniform(.5,.66),w*.5,k+1) for j in range(3)]
        else: tips.extend(q[2:])
    for i in range(7): a=2*PI*i/7+.3; limb((.42*np.sin(a),2.5+.12*(i%3),.36*np.cos(a)),(np.sin(a),.30+.25*(i%2),.80*np.cos(a)),r.uniform(2.1,2.9),.23,0)
    for t in tips:            # withered leaves that will not let go: small, in loose bunches, each lying its own way
        if r.random()<.78:
            for _ in range(int(r.integers(3,8))):
                c=t+r.normal(0,(.17,.09,.15)); a,b=r.uniform(0,PI,2); u=.085*A([np.cos(a),.35*np.sin(b),np.sin(a)]); v=.052*A([-np.sin(a),.5*np.cos(b),np.cos(a)])
                m.add((A([c-u,c+v,c+u,c-v]),A([[0,1,2],[0,2,3]])),['leather','leafgold','leafred'][int(r.choice(3,p=[.66,.24,.10]))],bias=r.uniform(-1.5,.2) if r.random()<.8 else 1.,flat=True)
    m.add(ell((.10,1.45,.52),(.17,.30,.06)),'ink',bias=0); m.add(tube([(.10+.20*np.sin(t),1.45+.34*np.cos(t),.55) for t in np.linspace(0,2*PI,15)],[.055]*15,6),'bark',bias=.8); [m.add(ell((r.uniform(-.7,.7),r.uniform(.05,1.2),r.uniform(.42,.66)),(.18,.12,.06),nu=8,nv=5),'moss',bias=r.uniform(-1,.3)) for _ in range(9)]
def hedge(m,v=0):         # nobody has cut it for years; 1.7 m of it along x. It sags and bulges between its ends, which meet those of the next
    r=np.random.default_rng(660+v); sway=lambda x:(.17,-.15)[v]*np.cos(x/.85*PI/2)**2*(1 if v else 1+.9*x); tall=lambda x:1-(.26,.10)[v]*np.exp(-((x-(.30,-.45)[v])/.28)**2)+(.02,.16)[v]*np.exp(-((x-(-.4,.35)[v])/.25)**2)
    for i in range(9): x=-.78+.195*i; m.add(ell((x,(.46+r.uniform(-.05,.08))*tall(x),r.uniform(-.10,.10)+sway(x)),(r.uniform(.24,.33),r.uniform(.46,.60)*tall(x),r.uniform(.36,.46)*r.uniform(.8,1.05)),(0,r.uniform(0,60),0),nu=9,nv=7),'moss',bias=r.uniform(-1.9,-.9))
    for i in range(26): a=r.uniform(-1.2,1.2); x=r.uniform(-.85,.85); m.add(ell((x,(.62+.42*np.cos(a))*tall(x),.40*np.sin(a)+sway(x)),(r.uniform(.07,.14),r.uniform(.04,.08),r.uniform(.06,.11)),(r.uniform(-30,30),0,r.uniform(-30,30)),nu=7,nv=5),'moss',bias=r.uniform(-.9,.5))
    for i in range(7): x=r.uniform(-.8,.8); m.add(tube([(x,.85,r.uniform(-.1,.2)),(x+r.normal(0,.1),1.15,r.uniform(-.1,.2)),(x+r.normal(0,.2),1.15+r.uniform(.12,.35),r.uniform(-.1,.3))],[.022,.016,.003],4),'bark',bias=.9)
    [m.add(ell((r.uniform(-.8,.8),r.uniform(.45,.95),.40+r.uniform(-.05,.05)),(.026,.028,.026),nu=6,nv=5),'red',bias=-.2) for _ in range(6 if v else 2)]
def gatehouse_front(m):   # the goal of the whole road: an arch, a room over it, and light in its windows. 9 m wide, the way through goes to -z
    r=np.random.default_rng(670); o=[(-1.9*np.cos(t),2.2+1.5*np.sin(t)**.85) for t in np.linspace(0,PI,17)]
    hole=lambda x,y:abs(x)<1.95 and y<2.2+1.5*max(0,1-(x/1.95)**2)**.45
    m.add(box((0,2.0,-.75),(4.4,2.0,.10)),'ink',bias=1.6); courses(m,r,-4.5,4.5,0,3.95,.0,.34,skip=hole,d=.30)
    for k in range(16): (x0,y0),(x1,y1)=o[k],o[k+1]; a=np.degrees(np.arctan2(y1-y0,x1-x0)); L=np.hypot(x1-x0,y1-y0)/2; m.add(box(((x0+x1)/2,(y0+y1)/2,.10),(L-.01,.20,.34),(0,0,a),bev=.08),'wall',bias=r.choice((.6,1.,1.5)))
    for q in (1,-1): m.add(box((q*4.35,1.9,.22),(.42,1.9,.42),bev=.08),'wall',bias=.3); m.add(box((q*4.35,3.86,.22),(.52,.12,.52),bev=.2),'wall',bias=1.3); m.add(box((q*2.12,1.1,.12),(.20,1.1,.38),bev=.08),'wall',bias=.8); [m.add(slab([(-.045,0),(0,-.05),(.045,0),(0,.17)],.015,(q*(1.66-.20*k),1.95+.06*k,-.5)),'iron',bias=2,flat=True) for k in range(4)]; [m.add(tube([(q*(1.66-.20*k),.05,-.5),(q*(1.66-.20*k),1.95+.06*k,-.5)],[.026]*2,5),'iron',bias=1.4) for k in range(4)]
    m.add(box((0,4.08,.18),(4.65,.14,.55),bev=.12),'wood',bias=1.0); [m.add(box((x,3.98,.62),(.10,.10,.22),bev=.2),'wood',bias=1.5) for x in np.linspace(-4.2,4.2,10)]
    m.add(box((0,5.15,.24),(4.45,.98,.10)),'sack',bias=-1.2)
    for x in (-4.4,-2.9,-1.45,0.0,1.45,2.9,4.4): m.add(box((x,5.15,.36),(.10,1.0,.07),bev=.12),'wood',bias=.7)
    for y in (4.35,6.05): m.add(box((0,y,.38),(4.5,.10,.08),bev=.12),'wood',bias=1.1)
    for x,q in ((-3.65,1),(3.65,-1)): m.add(box((x,5.2,.35),(.07,1.02,.05),(0,0,q*38),bev=.1),'wood',bias=.4)
    for x in (-2.18,-.72,.72,2.18): m.add(box((x,5.22,.35),(.48,.52,.02)),'fire',bias=1.0 if abs(x)<1 else .3); [m.add(box((x+d,5.22,.39),(.022,.52,.02)),'wood',bias=.2) for d in (-.16,.16)]; [m.add(box((x,y,.39),(.48,.022,.02)),'wood',bias=.2) for y in (5.05,5.39)]; m.add(box((x,4.66,.50),(.60,.05,.14),bev=.2),'wood',bias=1.6)
    m.add(tube([(.55,4.72,.52),(.55,4.86,.52)],[.035,.03],7),'wax',bias=.8); m.add(ell((-.92,4.98,.40),(.17,.26,.03)),'ink',bias=1.2); m.add(ell((-.92,5.32,.40),(.10,.12,.03)),'ink',bias=1.2)      # somebody stands at the window
    n=11
    for k in range(n):
        x=-4.9-(k%2)*.2
        while x<4.9:
            w=r.uniform(.30,.44); a,c=max(x,-4.9),min(x+w,4.9); u0,u1=k/n,(k+1.15)/n
            if c-a>.05: m.add((A([(a+.01,6.02+1.75*u0,.92-1.75*u0),(c-.01,6.02+1.75*u0,.92-1.75*u0),(c-.01,6.0+1.75*u1,.92-1.75*u1),(a+.01,6.0+1.75*u1,.92-1.75*u1)]),A([[0,1,2],[0,2,3]])),'slate',bias=r.choice((-.5,.1,.5)),flat=True)
            x+=w
    m.add(box((0,7.78,-.86),(4.9,.09,.13),bev=.2),'wall',bias=1.2); m.add(box((3.2,7.7,-.4),(.36,.85,.34),bev=.06),'wall',bias=.4); m.add(box((3.2,8.56,-.4),(.44,.08,.42),bev=.2),'wall',bias=1.2)
    m.add(tube([(0,3.62,.55),(0,3.30,.55)],[.014]*2,4),'iron',bias=1.6); m.add(tube([(0,3.32,.55),(0,3.26,.55),(0,2.96,.55),(0,2.90,.55)],[.05,.13,.11,.12],8),'fire',bias=1.2); m.add(tube([(0,3.38,.55),(0,3.25,.55)],[.02,.17],8),'iron',bias=1.4)
    ivy(m,r,-3.9,4.0,.62,16,3.2,.7); ivy(m,r,3.7,3.6,.62,9,2.2,.5)
def bread_heel(m): m.add(ell((0,.045,0),(.10,.055,.075)),'must',bias=.8); m.add(ell((.07,.05,.0),(.035,.045,.060)),'wax',bias=-.4); [m.add(ell((x,.012,z),(.014,.010,.014),nu=6,nv=5),'must',bias=1.4) for x,z in ((.16,.05),(.13,-.06),(.20,-.01))]
def grey_thread(m): m.add(tube([(-.10,.70,.0),(-.02,.62,.05),(.03,.48,.04),(-.03,.36,.09),(.05,.22,.08),(.02,.08,.12)],[.012,.014,.012,.014,.012,.004],5),'shroud',bias=1.6); m.add(tube([(-.10,.70,0),(-.04,.71,.02),(.02,.66,.03)],[.034,.026,.010],5,flat=.4),'shroud',bias=.9)
def bell_far(m):          # what one sees from the window: a tower in the rain, the great bell in it
    m.add(box((0,3.2,0),(2.1,3.2,.6),bev=.02),'blueblack',bias=-1.0); [m.add(box((x,8.0,0),(.34,1.7,.6),bev=.04),'blueblack',bias=-.6) for x in (-1.75,1.75)]; m.add(box((0,6.45,0),(2.2,.14,.7)),'blueblack',bias=.2); m.add(slab([(-2.4,9.6),(2.4,9.6),(0,12.4)],.5,(0,0,0)),'blueblack',bias=-1.2,flat=True); m.add(tube([(0,9.5,0),(0,9.0,0),(0,8.6,0),(0,7.7,0),(0,7.2,0)],[.10,.55,.70,.85,1.15],18),'bronze',bias=-.6); m.add(tube([(0,12.4,0),(0,13.2,0)],[.06,.04],5),'iron',bias=.4)
# --- what lies about and is worth bending down for: warm metal and pale paper, so that it can be seen from ten metres
def chest_(m,open_):
    m.add(box((0,.24,0),(.44,.20,.27),bev=.08),'wood',bias=1.5); [m.add(box((x,.24,.0),(.035,.215,.285),bev=.1),'bronze',bias=1.6) for x in (-.36,.36)]; m.add(box((0,.05,0),(.46,.05,.29),bev=.1),'wood',bias=.6); k=Model('k')
    k.add(tube([(-.45,0,0),(.45,0,0)],[.275,.275],14,flat=.80),'wood',bias=1.9); [k.add(tube([(x-.035,0,0),(x+.035,0,0)],[.292,.292],14,flat=.80),'bronze',bias=1.8) for x in (-.36,.36)]; [k.V.__setitem__(i,np.maximum(v,[-9,-.01,-9])) for i,v in enumerate(k.V)]
    if open_: lay(m,k,rot((-72,0,0)),(0,.60,-.30)); m.add(box((0,.42,0),(.38,.012,.21)),'ink',bias=1.)
    else: lay(m,k,rot((0,0,0)),(0,.45,0)); m.add(box((0,.43,.285),(.075,.085,.03),bev=.2),'gold',bias=.6); m.add(ell((0,.42,.32),(.018,.028,.01)),'ink')
def find_pot(m): m.add(tube([(0,0,0),(0,.10,0),(0,.28,0),(0,.42,0),(0,.48,0),(0,.53,0)],[.13,.21,.25,.15,.12,.155],13),'wicker',bias=-.3); m.add(tube([(0,.535,0),(0,.54,0)],[.115,.10],11),'ink',bias=1.); m.add(tube([(.247*np.sin(t),.30+.012*np.sin(6*t),.247*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.016]*19,5),'red',bias=-.3); m.add(tube([(.14,.45,0),(.25,.42,0),(.24,.32,0)],[.022,.024,.02],6),'wicker',bias=.4)
def find_gold(m):
    r=np.random.default_rng(680); m.add(ell((0,.05,0),(.17,.10,.14)),'leather',bias=1.3); m.add(tube([(.12,.09,.05),(.19,.07,.08)],[.07,.075],8),'leather',bias=1.7); [m.add(tube([(x,.018,z),(x+r.uniform(-.008,.008),.036,z)],[.042,.042],9),'gold',bias=r.uniform(-.2,1.4)) for x,z in ((.25,.10),(.31,.03),(.22,.19),(.36,.15),(.30,.24),(.16,.22),(.42,.08))]
def find_note(m): m.add(slab([(-.15,-.20),(.15,-.19),(.14,.20),(-.14,.19)],.008,(0,.05,0),(-78,18,0)),'wax',bias=.8,flat=True); [m.add(box((-.02+.02*i,.075+.010*i,.09-.055*i),(.085-.012*(i%2),.004,.008),(0,18,0)),'ink') for i in range(4)]; m.add(ell((.10,.07,.12),(.035,.018,.03)),'red',bias=.4); m.add(ell((.17,.05,-.10),(.10,.06,.08)),'wall',bias=1.)
if __name__=='__main__':
    P=dict(coach_wreck=coach_wreck,dead_horse=dead_horse,gibbet=gibbet,milestone=milestone,wayside_bell=wayside_bell,wayside_shrine=wayside_shrine,shrine_flames=shrine_flames,oak=oak,hedge=hedge,hedge_b=lambda m:hedge(m,1),gatehouse_front=gatehouse_front,bread_heel=bread_heel,grey_thread=grey_thread,bell_far=bell_far,find_chest=lambda m:chest_(m,False),find_chest_open=lambda m:chest_(m,True),find_pot=find_pot,find_gold=find_gold,find_note=find_note)
    for n,b in P.items(): weapon(n,b)
