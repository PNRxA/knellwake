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
if __name__=='__main__':
    P=dict(coach_wreck=coach_wreck,dead_horse=dead_horse,gibbet=gibbet,milestone=milestone,wayside_bell=wayside_bell,wayside_shrine=wayside_shrine,shrine_flames=shrine_flames,oak=oak)
    for n,b in P.items(): weapon(n,b)
