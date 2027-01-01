"""What the solid ground of act 1's open places is made of: thorn, cypress, crypts with slate roofs, a digger's hut, gates in walls. North walls are bays of 2.25 m like everywhere."""
import numpy as np
from kit import *
from figures import weapon
A=np.array; PI=np.pi; BAY=2.25; box=cube
def arch_(h0,h1,w,n=9): return [(-w,0),(-w,h0)]+[(-w*np.cos(t)*1.0,h0+(h1-h0)*np.sin(t)**.85) for t in np.linspace(.12,PI-.12,n)]+[(w,h0),(w,0)]
def courses(m,r,x0,x1,y0,y1,z,q=.30,ramp='wall',skip=lambda x,y:False,d=.11):
    y=y0;k=0
    while y<y1-.02:
        h=min(q*r.uniform(.88,1.12),y1-y); x=x0-(k%2)*r.uniform(.12,.30)
        while x<x1-.02:
            w=r.uniform(.42,.78); a,c=max(x,x0),min(x+w,x1)
            if c-a>.05 and not skip((a+c)/2,y+h/2): m.add(box(((a+c)/2,y+h/2,z+r.uniform(-.015,.02)),((c-a)/2-.010,h/2-.010,d),bev=.10),ramp,bias=r.choice((-.5,-.2,.1,.1,.5)))
            x+=w
        y+=h;k+=1
def ivy(m,r,x,y,z,n,L,w=.8):
    for k in range(n):
        a=x+r.uniform(-w,w); P=[(a,y,z)]; [P.append((a+r.normal(0,.06),y-L*(i+1)/6,z+.02+.012*i)) for i in range(r.integers(2,7))]; m.add(tube(P,[.075]*(len(P)-1)+[.02],5,flat=.5),'moss',bias=r.uniform(-1.4,.3))
# --- crypt: ashlar, buttress at the left of every bay, blind windows
def crypt_wall(m,v=0):
    r=np.random.default_rng(300+v); m.add(box((0,1.3,-.16),(BAY/2,1.3,.06)),'wall',bias=-1.6); m.add(box((0,.16,.04),(BAY/2,.16,.22),bev=.12),'wall',bias=.6); hole=(lambda x,y: abs(x)<.42 and .72<y<(1.60 if abs(x)>.22 else 1.95)) if v!=1 else (lambda x,y:False)
    courses(m,r,-BAY/2,BAY/2,.32,2.42,0,skip=hole); m.add(box((0,2.52,.05),(BAY/2,.10,.24),bev=.2),'wall',bias=1.2); m.add(box((-BAY/2,1.10,.16),(.17,1.10,.22),bev=.12),'wall',bias=.4); m.add(slab([(-.17,0),(.17,0),(.17,.05),(-.17,.05)],.26,(-BAY/2,2.24,.12),(28,0,0)),'wall',bias=1.5,flat=True)
    if v!=1:
        o=[(x*.44,y) for x,y in arch_(.80,1.36,1.0)]; m.add(slab(o,.02,(0,.66,-.03)),'ink' if v==0 else 'fire',bias=1 if v==0 else -.4,flat=True); m.add(tube([(x*1.06,.66+y*1.02,.10) for x,y in o],[.05]*len(o),6),'wall',bias=1.3)
        for x in (-.15,.15): m.add(tube([(x,.68,.04),(x,1.86,.04)],[.022]*2,5),'iron',bias=1.2)
        for y in (1.0,1.35): m.add(tube([(-.42,y,.04),(.42,y,.04)],[.018]*2,5),'iron',bias=1.)
    if v==1: ivy(m,r,.2,2.5,.14,11,1.9)
def crypt_door(m):        # two bays wide: a porch with a pediment, a door that stands a hand open, light behind it
    r=np.random.default_rng(320); crypt_part=BAY; hole=lambda x,y: abs(x)<.98 and y<2.35-.55*abs(x)
    m.add(box((0,1.3,-.16),(BAY,1.3,.06)),'wall',bias=-1.6); courses(m,r,-BAY,BAY,.0,2.42,0,skip=hole)
    for q in (1,-1): m.add(tube([(q*1.30,.12,.42),(q*1.30,2.36,.42)],[.17,.14],10),'wall',bias=1.0); m.add(box((q*1.30,.10,.42),(.27,.10,.27),bev=.2),'wall',bias=.8); m.add(box((q*1.30,2.44,.42),(.25,.09,.25),bev=.2),'wall',bias=1.4)
    m.add(box((0,2.62,.30),(1.75,.11,.42),bev=.15),'wall',bias=1.1); m.add(slab([(-1.80,2.72),(1.80,2.72),(0,3.72)],.30,(0,0,.28),bevel=.05),'wall',bias=.5,flat=True); m.add(slab([(-1.40,2.80),(1.40,2.80),(0,3.52)],.02,(0,0,.60)),'wall',bias=-1.4,flat=True); m.add(tube([(.30*np.cos(t),3.08+.21*np.sin(t),.64) for t in np.linspace(0,2*PI,15)],[.045]*15,6),'wall',bias=1.5)
    for t in np.linspace(0,2*PI,7)[:-1]: m.add(tube([(0,3.08,.64),(.27*np.cos(t),3.08+.19*np.sin(t),.64)],[.03,.03],5),'wall',bias=1.2)
    m.add(tube([(0,3.72,.28),(0,4.30,.28)],[.05,.04],6),'iron',bias=1.8); m.add(tube([(-.20,4.06,.28),(.20,4.06,.28)],[.038]*2,6),'iron',bias=1.8)
    m.add(slab(arch_(1.45,2.28,.92),.02,(0,.0,-.06)),'fire',bias=-1.0,flat=True)            # light from within
    for q,y in ((-1,0),(1,24)): m.add(slab([(-.45,0),(.45,0),(.45,1.62 if q>0 else 2.12),(.05,2.02),(-.45,2.12 if q>0 else 1.62)],.05,(q*.50+(.12 if q>0 else 0),.03,.06+(.16 if q>0 else 0)),(0,-y*q,0)),'bronze',bias=-.2,flat=True); [m.add(tube([(q*.10+q*x,.5+.55*k,.12+(.16 if q>0 else 0)) for x in (.0,.75)],[.03]*2,5),'iron',bias=1.4) for k in range(3)]
    for k in range(3): m.add(box((0,.05+.0*k,.70+.30*k),(1.55+.18*k,.16-.05*k,.18),bev=.12),'wall',bias=1.0-.2*k)
def slates(m,ramp='slate',seed=0,gap=.06):      # roof of one bay: from the eave (z=0, y=0) up to the ridge (z=-1, y=1); stretched by whoever puts it there
    r=np.random.default_rng(340+seed); m.add((A([(-BAY/2,-.05,.02),(BAY/2,-.05,.02),(BAY/2,.95,-1),(-BAY/2,.95,-1)]),A([[0,1,2],[0,2,3]])),ramp,bias=-2.2); n=9
    for k in range(n):
        x=-BAY/2-(k%2)*.14
        while x<BAY/2-.03:
            w=r.uniform(.24,.33); a,c=max(x,-BAY/2),min(x+w,BAY/2)
            if r.random()>gap and c-a>.04:
                u0,u1=(k-.12)/n,(k+1.12)/n; dy=.018+r.uniform(0,.012); p=[(a+.008,u0+dy,-u0),(c-.008,u0+dy,-u0),(c-.008,u1,-u1),(a+.008,u1,-u1)]; m.add((A(p),A([[0,1,2],[0,2,3]])),ramp,bias=r.choice((-.7,-.1,.3,.9)),flat=True); m.add((A([(a+.008,u0+dy-.045,-u0+.002),(c-.008,u0+dy-.045,-u0+.002),(c-.008,u0+dy,-u0),(a+.008,u0+dy,-u0)]),A([[0,1,2],[0,2,3]])),ramp,bias=-2.4,flat=True)
            x+=w
    for _ in range(5): u=r.uniform(.05,.8); m.add(ell((r.uniform(-1,1),u+.03,-u),(r.uniform(.12,.3),.03,.07),(45,0,0)),'moss',bias=r.uniform(-1,.3))
def ridge(m): r=np.random.default_rng(3); [m.add(box((-BAY/2+BAY/6*(k+.5),.03,0),(BAY/12-.01,.08,.13),(0,0,r.uniform(-3,3)),bev=.3),'wall',bias=r.choice((.2,.8))) for k in range(6)]
def crypt_side(m): m.add(box((0,.5,-.5),(.16,.5,.5),bev=.05),'wall',bias=.4)
# --- hut: tarred boards
def hut_wall(m,v=0):
    r=np.random.default_rng(360+v); m.add(box((0,1.0,-.10),(BAY/2,1.0,.04)),'ink',bias=0); x=-BAY/2
    while x<BAY/2-.02:
        w=min(r.uniform(.15,.24),BAY/2-x)
        if not(v==1 and abs(x+w/2)<.44): m.add(box((x+w/2,1.0+r.uniform(-.03,.05),0),(w/2-.008,1.02,.035),(0,0,r.uniform(-.8,.8)),bev=.15),'wood',bias=r.choice((-.4,.2,.7)))
        elif v==1: m.add(box((x+w/2,.90,.03),(w/2-.006,.90,.03),bev=.15),'leather',bias=r.choice((-.2,.3))); m.add(box((x+w/2,1.93,0),(w/2,.12,.04)),'wood',bias=.6)
        x+=w
    for y in (.35,1.65): m.add(box((0,y,.055),(BAY/2 if v!=1 else .42,.05,.02)),'wood' if v!=1 else 'iron',bias=1.1)
    if v==0: m.add(box((.1,1.22,.05),(.30,.24,.02)),'fire',bias=-.6); [m.add(box((.1+a,1.22+b,.08),(c,d,.02)),'wood',bias=1.2) for a,b,c,d in ((0,0,.02,.26),(0,0,.32,.02),(0,.26,.36,.035),(0,-.26,.38,.04))]
    if v==1: m.add(ell((.30,.95,.08),(.035,.05,.035)),'iron',bias=2); m.add(tube([(.75,.0,.30),(.62,1.75,.08)],[.028,.026],6),'wood',bias=1.4); m.add(slab([(-.13,0),(.13,0),(.11,-.30),(0,-.36),(-.11,-.30)],.02,(.77,.30,.33),(14,0,-4)),'iron',bias=1.6,flat=True)
# --- thorn: a hill of canes nobody gets through, and the cypress that stands in it
def thorn(m,v=0,R=1.35,H=1.35):
    r=np.random.default_rng(380+v)
    for i in range(9 if H>1 else 5): a=2.4*i; q=R*.62*np.sqrt((i+.3)/9); h=H*(1-.42*(q/R)**2)*r.uniform(.72,1.); m.add(ell((q*np.sin(a),h*.40,q*np.cos(a)*.8),(R*r.uniform(.34,.50),h*.60,R*r.uniform(.30,.42)),(0,r.uniform(0,90),0),nu=9,nv=6),'moss',bias=r.uniform(-2.4,-1.5))
    for i in range(int(17*R*H)):
        a=r.uniform(0,2*PI); q=R*np.sqrt(r.random())*.8; p=A([q*np.sin(a),H*(.55-.35*(q/R)**2),q*np.cos(a)*.8]); b=a+r.normal(0,.9); d=A([np.sin(b),0,np.cos(b)*.8]); L=r.uniform(.5,1.1)*min(R,1.2); up=r.uniform(.25,.62)*H
        P=[p,p+d*L*.35+(0,up,0),p+d*L*.75+(0,up*.8,0),p+d*L*1.1+(0,-up*.15,0)]; m.add(tube(P,[.034,.030,.022,.004],4),['bark','moss','leather'][i%3],bias=[.9,.2,-.2][i%3])
        for k in (1,2): m.add(tube([P[k],P[k]+r.normal(0,.05,3)+(0,.07,0)],[.014,.002],3),'bark',bias=1.4)
        if i%3==0: m.add(ell(P[1]+r.normal(0,.06,3),(.10,.05,.08),(r.uniform(-30,30),0,20),nu=7,nv=5),'moss',bias=r.uniform(-.8,.7))
        if i%11==0: m.add(ell(P[2],(.030,.032,.030),nu=6,nv=5),'red',bias=-.6)
def cypress(m,v=0,H=4.6):
    r=np.random.default_rng(400+v); m.add(tube([(0,-.1,0),(0,.9,0)],[.13,.11],7),'bark',bias=.2); n=9
    for k in range(n):
        u=k/(n-1); y=.55+(H-.9)*u; R=(.62*(1-u)**.8+.10)*(1.0+.12*np.sin(k*2.2)); c=6 if k<6 else 4
        for i in range(c): a=2*PI*i/c+k*.7+r.uniform(-.2,.2); m.add(ell((R*.52*np.sin(a),y,R*.52*np.cos(a)),(R*.55,.42*(1-.35*u),R*.55),(r.uniform(-14,14),0,r.uniform(-14,14)),nu=7,nv=5),'moss',bias=r.uniform(-2.0,-.7))
        for i in range(3): a=r.uniform(0,2*PI); m.add(tube([(R*.8*np.sin(a),y,R*.8*np.cos(a)),(R*1.18*np.sin(a),y+.30,R*1.18*np.cos(a)),(R*1.10*np.sin(a),y+.62,R*1.10*np.cos(a))],[.07,.05,.005],5),'moss',bias=r.uniform(-1.4,.0))
    m.add(tube([(0,H-.5,0),(0,H+.15,0)],[.10,.005],6),'moss',bias=-.6)
# --- ways through walls
def lych(m):              # a roof on four posts over a way that runs left to right; 6 m from post to post in depth
    r=np.random.default_rng(420)
    for z in (-3.0,3.0):
        for x in (-.75,.75): m.add(box((x,1.15,z),(.10,1.15,.10),bev=.15),'wood',bias=.7); m.add(tube([(x,1.6,z-np.sign(z)*.05),(x,2.2,z-np.sign(z)*.75)],[.06,.05],6),'wood',bias=.4)
        m.add(box((0,.35,z),(.70,.06,.22),bev=.2),'wood',bias=1.)
    for x in (-.75,.75): m.add(box((x,2.34,0),(.10,.10,3.4),bev=.1),'wood',bias=.9)
    for q in (1,-1):
        for k in range(6):
            z=-3.6
            while z<3.55:
                w=min(r.uniform(.28,.42),3.6-z); u=k/6
                if -1.75-.22*((k*3+q)%4)<z<1.55+.2*((k*5+q)%4): z+=w; continue          # the middle has fallen in: one sees the way through
                a=A([(1.25*(1-u)),2.34+.95*u]); b=A([(1.25*(1-u-.19)),2.34+.95*(u+.19)]); p=[(q*a[0],a[1]+.05,z+.01),(q*a[0],a[1]+.05,z+w-.01),(q*b[0],b[1],z+w-.01),(q*b[0],b[1],z+.01)]; m.add((A(p),A([[0,1,2],[0,2,3]])),'slate',bias=r.choice((-.5,.1,.5)),flat=True); z+=w
    for z in (-1.5,-.75,0,.75,1.5): [m.add(tube([(q*1.22,2.36,z),(q*.04,3.26,z)],[.045,.04],5),'wood',bias=1.) for q in (1,-1) if (z,q)!=(.75,1)]
    [m.add(box((r.uniform(-1.1,1.1),.03,r.uniform(-1.8,1.8)),(.15,.02,.12),(0,r.uniform(0,90),0)),'slate',bias=r.uniform(.2,1.2)) for _ in range(11)]
    m.add(box((0,3.32,0),(.07,.06,3.65),bev=.2),'wood',bias=.9); m.add(slab([(-1.15,0),(1.15,0),(0,.88)],.05,(0,2.38,3.35)),'wood',bias=.2,flat=True); m.add(tube([(0,3.3,3.5),(0,3.85,3.5)],[.04,.03],5),'iron',bias=1.8); m.add(tube([(-.16,3.66,3.5),(.16,3.66,3.5)],[.03]*2,5),'iron',bias=1.8)
    m.add(tube([(0,2.45,2.4),(0,1.95,2.4)],[.012]*2,4),'iron',bias=1.4); m.add(box((0,1.78,2.4),(.09,.14,.09),bev=.4),'fire',bias=.6); m.add(ell((0,1.95,2.4),(.15,.06,.15)),'iron',bias=1.6)
def gate_arch(m):         # a pointed arch between two piers, 6 m wide, an iron basket for a fire in it, cold: the way out of the graveyard
    r=np.random.default_rng(430); o=[(-3.0*np.cos(t),2.7+1.75*np.sin(t)**.8) for t in np.linspace(.0,PI,19)]
    for k in range(18): (x0,y0),(x1,y1)=o[k],o[k+1]; c=A([(x0+x1)/2,(y0+y1)/2]); a=np.degrees(np.arctan2(y1-y0,x1-x0)); L=np.hypot(x1-x0,y1-y0)/2; m.add(box((c[0],c[1],0),(L-.012,.24,.30),(0,0,a),bev=.08),'wall',bias=r.choice((.0,.4,.8))); m.add(box((c[0]*1.03,c[1]+.30,0),(L-.01,.07,.38),(0,0,a),bev=.2),'wall',bias=1.4)
    for q in (1,-1): courses(m,r,q*3.0-.36,q*3.0+.36,0,2.75,.0,d=.36); m.add(box((q*3.0,.14,0),(.52,.14,.48),bev=.15),'wall',bias=.8); m.add(box((q*3.0,2.78,0),(.46,.09,.44),bev=.2),'wall',bias=1.4); [m.add(slab([(-.045,0),(0,-.05),(.045,0),(0,.17)],.015,(q*(2.45-.24*k),1.9+.10*k,.45+.16*k)),'iron',bias=2,flat=True) for k in range(5)]; [m.add(tube([(q*(2.45-.24*k),.05,.45+.16*k),(q*(2.45-.24*k),1.9+.10*k,.45+.16*k)],[.024]*2,5),'iron',bias=1.4) for k in range(5)]; [m.add(tube([(q*2.5,y,.42),(q*1.45,y,1.12)],[.022]*2,5),'iron',bias=1.2) for y in (.3,1.5)]
    m.add(tube([(0,4.42,0),(0,5.10,0)],[.06,.04],6),'iron',bias=1.8); m.add(tube([(-.24,4.86,0),(.24,4.86,0)],[.042]*2,6),'iron',bias=1.8); [m.add(tube([(0,4.28,0),(.25*np.sin(a),3.92,.25*np.cos(a))],[.014]*2,4),'iron',bias=2.) for a in (.5,2.6,4.7)]; m.add(tube([(0,3.48,0),(0,3.54,0),(0,3.70,0)],[.09,.19,.25],12),'iron',bias=.8); [m.add(tube([(.25*np.sin(a),3.66,.25*np.cos(a)),(.30*np.sin(a),3.98,.30*np.cos(a))],[.020,.006],4),'iron',bias=2.2) for a in np.arange(0,6.2,.785)]; m.add(ell((0,3.71,0),(.21,.05,.21)),'char',bias=.6)
def yew(m):               # as old as the wall: a trunk of many, a low dark crown that one can walk up to
    r=np.random.default_rng(440)
    for i in range(7): a=2*PI*i/7; m.add(tube([(.55*np.sin(a),-.1,.45*np.cos(a)),(.34*np.sin(a+.4),.9,.28*np.cos(a+.4)),(.55*np.sin(a+.9),2.0,.45*np.cos(a+.9)),(1.5*np.sin(a+1.1),2.9,1.2*np.cos(a+1.1))],[.26,.20,.16,.05],7),'bark',bias=r.choice((-.2,.4,.9)))
    for i in range(30): a=2.4*i; q=2.3*np.sqrt((i+.5)/30); h=3.0+.95*(1-(q/2.4)**2)+r.uniform(-.2,.2); m.add(ell((q*np.sin(a),h,q*np.cos(a)*.85),(r.uniform(.62,.9),r.uniform(.34,.5),r.uniform(.55,.8)),(r.uniform(-15,15),0,r.uniform(-15,15)),nu=11,nv=8),'moss',bias=r.uniform(-2.,-.5))
    for i in range(18): a=2.4*i; q=2.5*r.uniform(.8,1.1); p=A([q*np.sin(a),2.9+r.uniform(-.1,.5),q*np.cos(a)*.85]); m.add(tube([p,p+(.1*np.sin(a),-.35,.1*np.cos(a)),p+(.12*np.sin(a),-r.uniform(.6,1.1),.1*np.cos(a))],[.07,.05,.005],5),'moss',bias=r.uniform(-1.2,.2))
# --- low things one steps over
def mound(m,v=0):         # a grave without a stone: earth heaped up, a cross of two sticks fallen on it
    r=np.random.default_rng(460+v); m.add(ell((0,-.03,0),(.52,.22,1.0),(0,0,0),nu=13,nv=8),'earth',bias=.9); [m.add(ell((r.uniform(-.42,.42),r.uniform(.05,.15),r.uniform(-.85,.85)),(r.uniform(.07,.16),.05,r.uniform(.07,.14)),(0,r.uniform(0,90),0),nu=7,nv=5),'earth',bias=r.choice((-.6,.4,1.6))) for _ in range(12)]
    [m.add(ell((r.uniform(-.4,.4),.12,r.uniform(-.9,.9)),(.16,.06,.12),nu=7,nv=5),'moss',bias=r.uniform(-1,.4)) for _ in range(4)]
    if v==0: m.add(tube([(-.10,.21,-.62),(.12,.23,.30)],[.030,.026],5),'wood',bias=1.4); m.add(tube([(-.30,.23,-.22),(.24,.25,-.34)],[.026,.024],5),'wood',bias=.9)
    else: m.add(slab([(-.05,0),(.05,0),(.04,.62),(-.04,.62)],.03,(0,.05,-1.0),(-8,0,6)),'wood',bias=1.,flat=True); m.add(slab([(-.22,0),(.22,.02),(.22,.10),(-.22,.08)],.03,(.0,.42,-.98),(-8,0,6)),'wood',bias=1.4,flat=True)
def slab_down(m):         # a headstone that has fallen on its face, grass over one corner
    m.add(slab([(-.36,-.55),(.36,-.55),(.36,.30),(.24,.52),(0,.62),(-.24,.52),(-.36,.30)],.07,(0,.08,0),(-86,0,4),bevel=.08),'wall',bias=.7,flat=True); r=np.random.default_rng(3); [m.add(ell((r.uniform(-.4,.1),.10,r.uniform(.2,.6)),(.18,.07,.13),nu=8,nv=5),'moss',bias=r.uniform(-1.,.4)) for _ in range(4)]
def roots(m):             # what a felled tree has left in the ground
    r=np.random.default_rng(5)
    for i in range(7): a=2*PI*i/7+r.uniform(-.3,.3); L=r.uniform(.7,1.3); d=A([np.sin(a),0,np.cos(a)]); e=A([d[2],0,-d[0]])*r.uniform(-.3,.3); m.add(tube([d*.10+(0,.12,0),d*L*.4+e+(0,.10,0),d*L*.75+e*1.6+(0,.05,0),d*L+e*.8+(0,-.06,0)],[.11,.075,.05,.01],6),'bark',bias=r.choice((.0,.6,1.2)))
    m.add(tube([(0,-.05,0),(0,.20,0),(0,.24,0)],[.24,.19,.15],9),'bark',bias=.2); m.add(ell((0,.24,0),(.15,.02,.15)),'wood',bias=1.8)
def stones_(m):
    r=np.random.default_rng(7); [m.add(box((r.uniform(-.6,.6),.06,r.uniform(-.45,.45)),(r.uniform(.09,.22),r.uniform(.05,.12),r.uniform(.08,.17)),(r.uniform(-15,15),r.uniform(0,90),r.uniform(-15,15)),bev=.3),'wall',bias=r.choice((-.3,.3,.8))) for _ in range(8)]; [m.add(ell((r.uniform(-.6,.6),.03,r.uniform(-.45,.45)),(.16,.05,.12),nu=7,nv=5),'moss',bias=r.uniform(-1.,.2)) for _ in range(5)]
# --- hundreds of small graves: knee high, so nobody is stopped by them. Origin at the head end, the grave lies towards +z
HEAD=[lambda w,h:[(-w,0),(w,0),(w,h*.68),(w*.72,h*.90),(0,h),(-w*.72,h*.90),(-w,h*.68)],lambda w,h:[(-w,0),(w,0),(w,h*.80),(w*1.12,h*.80),(0,h*1.12),(-w*1.12,h*.80),(-w,h*.80)],lambda w,h:[(-w,0),(w,0),(w,h*.96),(w*.5,h),(-w*.5,h*.86),(-w,h*.92)],lambda w,h:[(-w*.8,0),(w*.8,0),(w,h*.55),(w*.55,h*.80),(w*.3,h),(-w*.3,h),(-w*.55,h*.80),(-w,h*.55)]]
def headstone(m,v=0,h=.62,w=.24,lean=(-6,0,4),broken=False):
    r=np.random.default_rng(480+v); o=HEAD[v%4](w,h)
    if broken: o=[(-w,0),(w,0),(w,h*.42),(w*.35,h*.60),(-w*.2,h*.44),(-w,h*.66)]
    m.add(slab(o,.065,(0,-.05,0),lean,bevel=.10),'wall',bias=r.choice((.5,.8,1.1)),flat=True); q=.075
    if not broken:
        k=v%4
        if k==0: m.add(tube([(.10*np.cos(t)-.02,h*.66+.075*np.sin(t),q) for t in np.linspace(0,2*PI,11)],[.014]*11,4),'ink'); m.add(box((-.02,h*.38,q),(.012,.09,.008)),'ink')
        elif k==1: m.add(box((0,h*.52,q),(.014,.13,.008)),'ink'); m.add(box((0,h*.62,q),(.075,.014,.008)),'ink')
        else: [m.add(box((r.uniform(-.02,.02),h*(.70-.13*i),q),(w*r.uniform(.45,.68),.011,.008)),'ink') for i in range(3)]
    [m.add(ell((r.uniform(-w,w),h*r.uniform(.0,.1),.06),(.10,.05,.07),nu=7,nv=5),'moss',bias=r.uniform(-1.2,.3)) for _ in range(3)]; m.add(ell((r.uniform(-.1,.1),h*(.62 if broken else .93),0),(w*.55,.035,.075),nu=7,nv=5),'moss',bias=.2)
def grave_a(m,v): r=np.random.default_rng(490+v); headstone(m,v,[.66,.60,.70,.56][v%4],lean=[(-5,0,3),(-9,0,-5),(4,6,2),(-14,-4,7)][v%4])
def grave_kerb(m):        # a frame of stone, ivy inside
    r=np.random.default_rng(500); headstone(m,2,.58,.26,(-2,0,-2)); [m.add(box((x,.05,z),(a,.07,b),(0,0,r.uniform(-3,3)),bev=.2),'wall',bias=r.choice((.3,.8))) for x,z,a,b in ((-.38,.55,.06,.45),(.38,.50,.06,.40),(-.38,1.42,.06,.36),(.39,1.38,.06,.40),(0,1.80,.42,.06))]; [m.add(ell((r.uniform(-.28,.28),.07,r.uniform(.25,1.65)),(.10,.035,.09),nu=6,nv=5),'moss',bias=r.uniform(-.8,.7)) for _ in range(11)]
def grave_sunk(m):        # the ground has given way, the stone has gone after it
    r=np.random.default_rng(503); headstone(m,0,.44,.25,(-24,5,13))
def grave_broken(m): r=np.random.default_rng(506); headstone(m,1,.62,.25,(-3,0,-4),True); m.add(slab([(-.24,-.12),(.22,-.16),(.24,.16),(.0,.24),(-.22,.14)],.06,(.14,.06,.42),(-84,0,24),bevel=.1),'wall',bias=.9,flat=True)
def grave_cross(m,v=0):   # sticks and wire for whoever had nothing
    r=np.random.default_rng(510+v); M=rot([(-6,0,9),(5,0,-12)][v]); P=lambda q:M@A(q); ramp=['wood','iron'][v]; m.add(tube([P((0,-.05,0)),P((0,.82,0))],[.034,.028],5),ramp,bias=1.2); m.add(tube([P((-.21,.56,0)),P((.21,.60,0))],[.028,.026],5),ramp,bias=1.6)
    if v==1: m.add(tube([P((.12*np.cos(t),.58+.12*np.sin(t),0)) for t in np.linspace(0,2*PI,11)],[.014]*11,4),ramp,bias=1.4)
    else: m.add(tube([P((.09*np.cos(t),.48+.085*np.sin(t),.04)) for t in np.linspace(0,2*PI,11)],[.026]*11,5),'moss',bias=.6)
def grave_fence(m):       # a small iron fence round it, one side trodden down
    r=np.random.default_rng(515); headstone(m,3,.70,.23,(-3,0,0)); c=[(-.52,-.22),(.52,-.22),(.52,1.95),(-.52,1.95)]
    for (x0,z0),(x1,z1) in zip(c,c[1:]+c[:1]):
        L=np.hypot(x1-x0,z1-z0); n=max(2,int(L/.17)); down=z0>1 and z1>1
        for i in range(n+1): u=i/n; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u; flat=down and .3<u<.8; m.add(tube([(x,0,z),(x,.16 if flat else .42+(.10 if i in(0,n) else 0),z+(.22 if flat else 0))],[.013,.009],4),'iron',bias=1.7)
        for y in (.12,.33):
            if not(down and y>.2): m.add(tube([(x0,y,z0),(x1,y,z1)],[.011]*2,4),'iron',bias=1.3)
def grave_fresh(m):       # dug today: dark earth, a spade left in it, planks
    r=np.random.default_rng(520); m.add(tube([(.30,.12,1.1),(.52,1.02,.92)],[.022,.020],6),'wood',bias=1.8); m.add(tube([(.43,1.03,.92),(.62,1.0,.92)],[.022]*2,5),'wood',bias=1.8); m.add(slab([(-.09,0),(.09,0),(.08,-.20),(0,-.26),(-.08,-.20)],.015,(.30,.16,1.10),(10,0,-13)),'iron',bias=2.,flat=True); m.add(box((-.62,.04,.9),(.07,.02,.80),(0,5,0),bev=.2),'wood',bias=1.); m.add(box((-.72,.07,1.0),(.07,.02,.74),(0,-7,2),bev=.2),'wood',bias=.4); m.add(tube([(0,.0,.0),(.02,.60,-.04)],[.026,.022],5),'wood',bias=1.4); m.add(tube([(-.15,.42,-.02),(.17,.45,-.02)],[.022]*2,5),'wood',bias=1.7)
def offering(m):          # what people have left: flowers in a jar, a loaf, a stub of a candle
    m.add(tube([(0,0,0),(0,.05,0),(0,.13,0),(0,.16,0)],[.05,.065,.05,.055],8),'glassb',bias=1.); [m.add(tube([(0,.13,0),(.05*np.sin(a),.24,.05*np.cos(a)),(.13*np.sin(a),.30,.13*np.cos(a))],[.009]*3,4),'moss',bias=.6) for a in np.linspace(0,5.4,6)]; [m.add(ell((.13*np.sin(a),.31,.13*np.cos(a)),(.035,.025,.035),nu=7,nv=5),['bone','red','bone'][i%3],bias=[.6,.2,1.2][i%3]) for i,a in enumerate(np.linspace(0,5.4,6))]
    m.add(ell((.26,.04,.10),(.09,.05,.06)),'leather',bias=1.4); m.add(tube([(-.22,0,.06),(-.22,.09,.06)],[.032,.028],7),'wax',bias=.2); m.add(tube([(-.17,0,.16),(-.17,.05,.16)],[.030,.028],7),'wax',bias=-.4)
def gravelight(m):        # a small lantern on a stone: it shows the way
    m.add(box((0,.06,0),(.13,.08,.11),(0,14,0),bev=.2),'wall',bias=.8); m.add(tube([(0,.13,0),(0,.16,0),(0,.32,0),(0,.35,0)],[.075,.062,.062,.045],8),'fire',bias=.6); [m.add(tube([(.07*np.sin(a),.14,.07*np.cos(a)),(.07*np.sin(a),.34,.07*np.cos(a))],[.011]*2,4),'iron',bias=1.4) for a in np.linspace(.4,5.1,4)]; m.add(tube([(0,.34,0),(0,.37,0),(0,.42,0)],[.085,.06,.012],8),'iron',bias=1.7)
def ribbons(m):           # a rope between two stakes, a strip of cloth for everybody who went this way
    r=np.random.default_rng(530); [m.add(tube([(x,-.05,0),(x+dx,1.5,.03)],[.045,.034],6),'wood',bias=1.) for x,dx in ((-1.1,-.06),(1.1,.09))]; f=lambda t:A([-1.16+2.35*t,1.42-.30*4*t*(1-t),.02]); m.add(tube([f(t) for t in np.linspace(0,1,9)],[.014]*9,4),'sack',bias=1.)
    for i in range(13): t=.06+.88*i/12; p=f(t); L=r.uniform(.28,.62); b=r.uniform(-.10,.16); m.add(tube([p,p+A([b*.4,-L*.5,.03]),p+A([b,-L,.05])],[.030,.040,.022],6,flat=.25),['red','linen','bone','capeb','linen'][i%5],bias=r.uniform(-.4,1.2))
if __name__=='__main__':
    P=dict(grave_s0=lambda m:grave_a(m,0),grave_s1=lambda m:grave_a(m,1),grave_s2=lambda m:grave_a(m,2),grave_s3=lambda m:grave_a(m,3),grave_kerb=grave_kerb,grave_sunk=grave_sunk,grave_broken=grave_broken,grave_cross=grave_cross,grave_wire=lambda m:grave_cross(m,1),grave_fence=grave_fence,grave_fresh=grave_fresh,offering=offering,gravelight=gravelight,ribbons=ribbons,
        mound=mound,mound_b=lambda m:mound(m,1),slab_down=slab_down,roots=roots,stones=stones_,crypt_wall=lambda m:crypt_wall(m,0),crypt_wall_b=lambda m:crypt_wall(m,1),crypt_lit=lambda m:crypt_wall(m,2),crypt_door=crypt_door,slates=slates,slates_b=lambda m:slates(m,seed=1,gap=.14),shingles=lambda m:slates(m,'wood',2,.03),ridge=ridge,hut_wall=lambda m:hut_wall(m,0),hut_plain=lambda m:hut_wall(m,2),hut_door=lambda m:hut_wall(m,1),
        thorn_a=lambda m:thorn(m,0),thorn_b=lambda m:thorn(m,1,1.2,1.6),thorn_c=lambda m:thorn(m,2,1.55,1.1),thorn_low=lambda m:thorn(m,3,.75,.60),cypress=cypress,cypress_b=lambda m:cypress(m,1,3.8),lych=lych,gate_arch=gate_arch,yew=yew)
    for n,b in P.items(): weapon(n,b)
