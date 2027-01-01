"""What the supper of the dead has left behind: the tables that were laid for them and are not any more, the spit of the great table, two of the
seven cups, and bowls that somebody has tied together so that nobody has to be asked."""
import numpy as np
from kit import *
from figures import weapon
from laneprops import lay
from oldhouses import bowl,timber
A=np.array; PI=np.pi; RNG=np.random.default_rng; box=cube
T_=np.linspace(0,2*PI,25)
def hoop(m,c,R,w,ramp,bias=0.,sq=1.,n=25): m.add(tube([A(c)+(R*np.sin(t),0,R*sq*np.cos(t)) for t in np.linspace(0,2*PI,n)],[w]*n,5),ramp,bias=bias)
def warm(m,s,over,b):        # a bowl like the warden's, without what is in it
    if over: m.add(tube([(0,0,0),(0,s*.10,0),(0,s*.50,0),(0,s*.68,0),(0,s*.74,0)],[s*1.02,s,s*.74,s*.42,s*.40],11),'wicker',bias=b); return
    m.add(tube([(0,0,0),(0,s*.24,0),(0,s*.70,0)],[s*.45,s*.80,s],11),'wicker',bias=b); hoop(m,(0,s*.70,0),s*.96,s*.10,'wicker',b+1.4,1.,12); m.add(ell((0,s*.73,s*.07),(s*.82,.006,s*.78),nu=11,nv=3),'bark',bias=-1.4)
def spoon(m,a,b,ramp='wood',bias=1.6,s=1.):       # from the end of its handle to its mouth
    a,b=A(a,float),A(b,float); d=(b-a)/np.linalg.norm(b-a); m.add(tube([a,b],[.014*s,.012*s],5),ramp,bias=bias); m.add(tube([b-d*.01,b+d*.05*s,b+d*.11*s,b+d*.15*s],[.014*s,.042*s,.040*s,.008*s],7,flat=.5,up=(0,1,0)),ramp,bias=bias+.4)
def wayside_table(m):     # a slab on two stones with a hollow in it: whoever passes may leave something. A stone behind it, a plate, a knife and a spoon cut into it
    r=RNG(621)
    for q in (1,-1): m.add(ell((q*.50,.26,.0),(.17,.33,.27),(0,q*7,q*3),pw=3.4,nu=12,nv=8),'wall',bias=.5+.2*q)
    m.add(box((0,.64,.02),(.84,.105,.43),(2,0,-1.5),bev=.5),'wall',bias=1.3); m.add(box((0,.535,.02),(.76,.03,.38),(2,0,-1.5)),'wall',bias=-.3)
    m.add(ell((.05,.738,.05),(.335,.022,.225),nu=18,nv=5),'ink',bias=1.); hoop(m,(.05,.745,.05),.345,.026,'wall',2.2,.68); m.add(ell((.05,.752,.06),(.20,.010,.12),nu=14,nv=4),'plumcloth',bias=-1.2)        # the last that was poured, dried to a stain
    m.add(slab([(-.36,-.05),(.36,-.05),(.37,1.22),(.25,1.50),(.02,1.58),(-.24,1.48),(-.36,1.20)],.10,(.02,0,-.50),(-4,0,2),bevel=.14),'wall',bias=.7,flat=True)
    z=-.385; m.add(tube([(.02+.155*np.sin(t),1.27+.155*np.cos(t),z) for t in np.linspace(0,2*PI,19)],[.020]*19,5),'ink',bias=1.); m.add(tube([(.02+.085*np.sin(t),1.27+.085*np.cos(t),z) for t in np.linspace(0,2*PI,13)],[.010]*13,4),'ink',bias=1.)
    [m.add(tube([(.02+q*.235,1.13,z),(.02+q*.235,1.42,z)],[.014,.014],4),'ink',bias=1.) for q in (1,-1)]; m.add(ell((.255,1.42,z),(.036,.055,.012),nu=8,nv=5),'ink',bias=1.)
    bowl(m,(-.57,.75,.12),.135,r,True); spoon(m,(.50,.765,-.06),(.60,.765,.20)); m.add(ell((.56,.77,-.14),(.075,.05,.06)),'must',bias=.9)          # a bowl upside down, a spoon, a heel of bread like a stone
    for k,(x,c) in enumerate(((-.62,'red'),(-.55,'linen'),(.60,'red'))): m.add(tube([(x,.60,.44),(x+.03,.43,.47),(x-.02,.22+.05*k,.46)],[.026,.034,.008],5,flat=.3),c,bias=.8)
    [m.add(ell(c,e,nu=8,nv=6),'moss',bias=b) for c,e,b in (((-.50,.03,.24),(.20,.08,.12),-.4),((.46,.02,.26),(.18,.07,.11),.2),((.16,1.57,-.50),(.17,.035,.11),.3),((-.70,.73,-.18),(.13,.03,.14),.3))]
# --- the great table of Saint Ebb: three of it stand in the high court, as long as two men, and nothing is on them
W_,H_,D_=1.52,.86,.46
def seat(m,x,h,w=.36,z=-.84):        # a seat with a tall back; its point is cut like a flame
    [m.add(box((x+q*w,h/2,z),(.060,h/2,.065),bev=.12),'wood',bias=.9) for q in (1,-1)]; [m.add(ell((x+q*w,h+.06,z),(.085,.10,.085),nu=9,nv=6),'wood',bias=1.9) for q in (1,-1)]
    m.add(box((x,.95+(h-.95)/2,z-.01),(w-.03,(h-.95)/2,.030)),'wood',bias=-.2); [m.add(box((x+.5*w*q,.95+(h-.95)/2,z+.03),(.018,(h-1.05)/2,.012)),'wood',bias=.9) for q in (-1,0,1)]
    m.add(slab([(-w,0),(w,0),(w*.52,.20),(0,.52),(-w*.52,.20)],.040,(x,h-.03,z),bevel=.10),'wood',bias=1.2,flat=True); m.add(ell((x,h+.16,z+.045),(.075,.085,.014),nu=10,nv=6),'ink',bias=1.)
def trestle(m):
    r=RNG(1310)
    for x in (-1.06,1.06):        # two trestles of oak as thick as a thigh
        [timber(m,(x,-.02,q*.44),(x,H_-.10,q*.20),.17,.15,(1,0,0),.7,r=r,seg=1) for q in (1,-1)]; m.add(box((x,H_-.10,0),(.095,.060,D_-.04),bev=.1),'wood',bias=.9); m.add(box((x,.30,0),(.060,.055,.34)),'wood',bias=.2)
    timber(m,(-1.20,.33,0),(1.20,.33,0),.10,.08,(0,1,0),.4,r=r,seg=1)
    for k in range(4): timber(m,(-W_+r.uniform(-.04,.05),H_,-.345+.23*k),(W_+r.uniform(-.05,.04),H_+r.normal(0,.006),-.345+.23*k),.225,.075,(0,1,0),(1.1,.6,1.5,.9)[k],r=r,seg=2)
    seat(m,0,2.15,.42); seat(m,-1.0,1.72); seat(m,1.0,1.72)
    for k in range(7): x=-1.26+.42*k; m.add(ell((x,H_+.045,.17),(.125,.006,.085),nu=12,nv=3),'bark',bias=-.9)        # seven rings where plates stood, and one where the cup did
    m.add(ell((0,H_+.046,-.14),(.15,.007,.10),nu=12,nv=3),'bark',bias=-1.5); k=Model('k'); k.add(box((0,.015,0),(.20,.015,.13),(0,0,0),bev=.4),'linen',bias=1.9); k.add(box((.01,.036,.0),(.18,.010,.12),(0,6,0),bev=.4),'linen',bias=2.6); lay(m,k,rot((0,-9,0)),(1.08,H_+.04,-.10))           # the cloth, folded as they were taught to
def trestle_laid(m):      # what is on it when it has been laid: the same spot, over the bare one
    Y=H_+.085; m.add(box((0,Y,0),(W_-.12,.014,D_+.025),bev=.05),'wax',bias=.5); [m.add(box((0,Y-.17,q*(D_+.030)),(W_-.12,.17,.012),bev=.03),'wax',bias=-.5) for q in (1,-1)]; m.add(box((0,Y-.315,D_+.044),(W_-.12,.016,.006)),'red',bias=.6)
    for k in range(7):
        x=-1.26+.42*k; m.add(ell((x,Y+.022,.19),(.140,.016,.105),nu=12,nv=5),'gold',bias=-.2); m.add(ell((x,Y+.036,.19),(.090,.008,.066),nu=10,nv=4),'gold',bias=1.3); spoon(m,(x+.175,Y+.022,.27),(x+.175,Y+.022,.16),'steel',1.4,.8)
    for x in (-.78,.78): m.add(tube([(x,Y,-.20),(x,Y+.03,-.20),(x,Y+.05,-.20),(x,Y+.12,-.20)],[.10,.08,.025,.045],9),'bronze',bias=1.4); m.add(tube([(x,Y+.12,-.20),(x,Y+.38,-.20)],[.034,.030],7),'wax',bias=1.2); m.add(tube([(x,Y+.39,-.20),(x+.004,Y+.45,-.20),(x,Y+.55,-.20)],[.012,.034,.002],7),'fire',bias=2.4)
    m.add(tube([(0,Y+.01,-.14),(0,Y+.03,-.14),(0,Y+.10,-.14),(0,Y+.15,-.14),(0,Y+.26,-.14),(0,Y+.34,-.14)],[.11,.045,.035,.10,.150,.155],12),'gold',bias=1.); m.add(ell((0,Y+.342,-.14),(.132,.010,.132),nu=12,nv=4),'plumcloth',bias=.8)
    for x in (-.40,.42): m.add(ell((x,Y+.07,-.17),(.16,.075,.10),(0,12,0)),'wicker',bias=.9); [m.add(box((x-.05+.05*k,Y+.143,-.17),(.010,.005,.05),(0,20,0)),'wax',bias=.6) for k in (0,1,2)]
def great_spit(m):        # an ox could be turned on it. One end of the iron still lies in its fork, the other is on the floor, beside what was under it
    r=RNG(1320)
    for x,lean in ((-1.02,0),(.98,-7)):       # fire dogs, taller than a man
        k=Model('k'); k.add(tube([(0,0,0),(0,1.55,0),(0,1.98,0)],[.075,.062,.055],8),'iron',bias=1.4); [k.add(tube([(0,1.50,0),(q*.13,1.60,0),(q*.16,1.80,0)],[.045,.050,.034],6),'iron',bias=2.) for q in (1,-1)]; k.add(ell((0,2.05,0),(.095,.105,.095),nu=9,nv=6),'bronze',bias=1.6)
        [k.add(tube([(0,.34,0),(.0,.20,q*.24),(0,.02,q*.46)],[.055,.05,.045],6),'iron',bias=1.2) for q in (1,-1)]; [k.add(tube([(0,y,.04),(0,y+.02,.17),(0,y+.10,.19)],[.022,.022,.012],5),'iron',bias=2.2) for y in (.62,.98)]; lay(m,k,rz(lean),(x,0,-.52 if lean==0 else -.44),floor=-.02)
    a,b=A((-1.36,1.90,-.50)),A((1.30,.10,.52)); P=lambda u:a+(b-a)*u
    m.add(tube([P(0),P(.5),P(.94),P(1.02)],[.060,.060,.055,.006],8),'iron',bias=2.0); d=(b-a)/np.linalg.norm(b-a); [m.add(tube([P(u)-d*.05,P(u)+d*.05],[.095,.095],8),'bronze',bias=1.2) for u in (.07,.25,.80)]
    for u in (.36,.66): [m.add(tube([P(u),P(u)+(.06,.16,.10*q),P(u)+(.19,.20,.17*q)],[.030,.026,.005],5),'steel',bias=.8) for q in (1,-1)]        # the prongs
    m.add(tube([P(0),P(0)+(-.02,-.02,.30)],[.042,.040],6),'iron',bias=1.6); m.add(tube([P(0)+(-.02,-.02,.26),P(0)+(-.02,-.40,.27)],[.036,.045],6),'wood',bias=1.6)        # the handle that was never let go of: worn thin
    m.add(ell((.02,.02,.02),(1.05,.07,.60),nu=18,nv=5),'char',bias=.4); [m.add(ell((r.uniform(-.8,.8),.06,r.uniform(-.4,.42)),(r.uniform(.06,.14),.05,r.uniform(.05,.10)),(0,r.uniform(0,90),0),nu=7,nv=5),'dust' if i%3 else 'char',bias=r.uniform(-.6,1.)) for i in range(15)]
    [m.add(tube([(x0,.07,z0),(x1,.10,z1)],[.075,.065],7),'char',bias=b_) for x0,z0,x1,z1,b_ in ((-.72,.10,.02,-.22,1.1),(-.35,-.28,.42,.02,.6))]
    m.add(box((-.30,.075,.44),(.46,.030,.17),(0,8,0),bev=.3),'iron',bias=.6); m.add(ell((-.30,.108,.44),(.38,.010,.125),(0,8,0),nu=14,nv=4),'ink',bias=1.); hoop(m,(-.30,.118,.44),.41,.022,'iron',2.2,.34)           # the pan that caught what dripped
    m.add(tube([(-1.02,1.30,-.36),(-1.02,1.02,-.33)],[.012,.012],4),'iron',bias=1.8); m.add(ell((-1.02,.95,-.32),(.095,.085,.085),nu=10,nv=6),'bronze',bias=1.8)             # a ladle on its hook
def dry_cup(m):           # the cup of the cloister, of stone, for more than one could ever drink: cracked, dry to the ground
    k=Model('k'); k.add(tube([(0,-.05,0),(0,.12,0),(0,.20,0),(0,.34,0),(0,.50,0),(0,.58,0),(0,.68,0)],[.72,.70,.60,.30,.25,.37,.30],20),'statue',bias=.1)
    k.add(tube([(0,.66,0),(0,.76,0),(0,.98,0),(0,1.24,0),(0,1.52,0),(0,1.58,0)],[.32,.62,.92,1.06,1.10,1.08],26),'statue',bias=.4); hoop(k,(0,1.60,0),1.05,.064,'statue',1.5,1.,33)
    k.add(ell((0,1.60,0),(1.0,.012,1.0),nu=28,nv=4),'statue',bias=-2.6); k.add(ell((0,1.612,.10),(.93,.010,.86),nu=26,nv=4),'ink',bias=1.); k.add(ell((.05,1.622,.22),(.50,.006,.36),nu=16,nv=3),'plumcloth',bias=-2.2)           # so deep that one sees no floor; where the last of it dried
    for j in range(9): t=2*PI*j/9+.2; c,s=np.cos(t),np.sin(t); k.add(tube([(1.02*s,1.10,1.02*c),(1.10*s,1.22,1.10*c),(1.10*s,1.36,1.10*c)],[.05,.085,.03],6,flat=.5),'statue',bias=1.4)        # a wreath of hands, or of leaves
    hoop(k,(0,.155,0),.70,.045,'statue',1.3); k.add(tube([(.16,1.60,1.03),(.10,1.34,1.10),(.24,1.10,1.02),(.12,.90,.86),(.20,.74,.62)],[.06,.042,.036,.026,.006],5),'ink',bias=0.)
    lay(m,k,rz(-5)@rx(2),(0,.0,0),floor=-.08); r=RNG(1330)
    [m.add(ell((1.02*np.sin(a),.05,.95*np.cos(a)),(r.uniform(.10,.24),r.uniform(.05,.11),r.uniform(.10,.18)),(0,r.uniform(0,90),0),pw=3,nu=8,nv=6),'moss' if i%3==0 else 'statue',bias=r.uniform(-.5,.8)) for i,a in enumerate(r.uniform(-1.6,1.6,9))]; bowl(m,(-1.00,.02,.72),.15,r); bowl(m,(-.70,.02,.92),.13,r,True)
def crock_broken(m):      # half of a great mixing bowl, and the other half in pieces
    V,F=tube([(0,-.03,0),(0,.05,0),(0,.20,0),(0,.36,0),(0,.44,0)],[.20,.33,.50,.58,.60],20); c=V[F].mean(1); a=np.arctan2(c[:,0],c[:,2]); edge=.30+.10*np.sin(a*5)+.06*np.sin(a*11+1); keep=(c[:,1]<np.where(np.abs(a-.5)<1.15,edge-.16,9))&(c[:,1]<.43); F=F[keep]
    m.add((V,F),'must',bias=.5); m.add((V*(.93,.98,.93)+(0,.03,0),F),'wax',bias=-.2); b=np.linspace(1.75,2*PI+.0-.75,20); m.add(tube([(.595*np.sin(t),.435,.595*np.cos(t)) for t in b],[.034]*20,5),'must',bias=1.7)
    m.add(tube([(.565*np.sin(t),.30,.565*np.cos(t)) for t in b],[.016]*20,4),'blueblack',bias=1.2); m.add(ell((-.02,.06,-.02),(.30,.03,.28),nu=12,nv=4),'plumcloth',bias=-.3); r=RNG(1440); m.add(tube([(-.10,.40,-.545),(-.05,.27,-.50),(-.14,.15,-.42),(-.06,.07,-.28)],[.012,.016,.013,.004],4),'ink'); m.add(tube([(-.05,.27,-.50),(.08,.20,-.47),(.13,.11,-.37)],[.012,.012,.003],4),'ink')
    for x,z,s,t in ((.52,.42,.19,20),(.22,.62,.15,80),(.72,.12,.12,140),(-.30,.60,.11,200),(.55,.72,.08,10)): m.add(slab([(-s,-s*.5),(-.2*s,-s*.8),(s,-s*.2),(s*.6,s*.7),(-s*.4,s*.6)],.020,(x,.045,z),(-74+r.uniform(-9,9),t,r.uniform(-9,9)),bevel=.1),'wax' if t%40 else 'must',bias=r.uniform(.0,1.),flat=True)
    [m.add(ell((x,.03,z),(.22,.07,.12),nu=8,nv=5),'moss',bias=b_) for x,z,b_ in ((-.42,.36,.2),(.48,-.22,-.2))]
def bowls_tied(m):        # bowls and their spoons in a net, thrown away, so that nobody has to lay for anybody. Low enough to step over
    r=RNG(1560); n=0
    for y,R,k in ((0,(.74,.40),7),(.10,(.30,.13),3)):
        for i in range(k):
            a=2*PI*i/k+.3+y*4; c=(R[0]*np.sin(a)+r.normal(0,.03),y+.02,R[1]*np.cos(a)+r.normal(0,.03)); s=r.uniform(.19,.23); q=Model('q'); warm(q,s,n%3==1,r.uniform(.2,1.3)); lay(m,q,rx(r.uniform(-18,30))@rz(r.uniform(-24,24)),c,floor=.0); n+=1
    spoon(m,(-.98,.06,.34),(-.52,.22,.40),s=1.3); spoon(m,(.92,.05,.40),(.58,.26,.30),s=1.3)
    dome=lambda u,a:(1.06*np.cos(u)*np.sin(a),.03+.34*np.sin(u)**.9,.64*np.cos(u)*np.cos(a))
    for i in range(7): a=2*PI*i/7+.2; m.add(tube([dome(u,a+.35*np.sin(u*2)) for u in np.linspace(.0,1.45,7)],[.013]*7,3),'sack',bias=.8)
    for u in (.02,.55): m.add(tube([dome(u,a) for a in np.linspace(0,2*PI,21)],[.013 if u>.1 else .024]*21,4),'sack',bias=.6)
    m.add(tube([(0,.35,0),(.05,.41,.03),(.12,.41,.08)],[.036,.028,.045],6),'sack',bias=1.4); m.add(tube([(.12,.40,.08),(.34,.33,.40),(.62,.05,.70)],[.018,.016,.022],5),'sack',bias=1.2)
def second_cup(m):        # one of the seven, half in the threshing floor where Harrow stood: as long as an arm, straw round it, worn bright where hands have held it
    k=Model('k'); k.add(tube([(0,0,0),(0,.05,0),(0,.10,0),(0,.30,0),(0,.40,0),(0,.46,0),(0,.54,0)],[.34,.30,.10,.075,.135,.085,.10],16),'gold',bias=.5); k.add(tube([(0,.52,0),(0,.60,0),(0,.78,0),(0,1.02,0),(0,1.16,0)],[.10,.26,.40,.45,.47],20),'gold',bias=.9)
    hoop(k,(0,1.15,0),.455,.034,'gold',2.); hoop(k,(0,.03,0),.33,.030,'gold',1.8); hoop(k,(0,.86,0),.430,.020,'red',.6); [k.add(ell((.440*np.sin(t),.95,.440*np.cos(t)),(.030,.040,.030),nu=7,nv=5),'red' if i%2 else 'gold',bias=1.) for i,t in enumerate(np.arange(9)*2*PI/9)]
    k.add(ell((0,1.17,0),(.435,.012,.435),nu=18,nv=4),'gold',bias=-2.4); k.add(ell((-.05,1.18,0),(.37,.010,.39),nu=18,nv=4),'ink',bias=.5); k.add(ell((-.12,1.19,0),(.17,.006,.20),nu=12,nv=3),'plumcloth',bias=.2); lay(m,k,rz(58)@ry(20),(.46,.16,-.05),floor=-.04); r=RNG(2212)
    for _ in range(40): a=r.uniform(0,6.28); q=r.uniform(.25,.85); x,z=-.10+q*np.cos(a)*1.15,q*np.sin(a)*.8; b=a+r.normal(0,.9); m.add(tube([(x,.03,z),(x+.12*np.cos(b),.10,z+.12*np.sin(b)),(x+.26*np.cos(b),.02,z+.26*np.sin(b))],[.012,.014,.005],4),'straw' if r.random()<.7 else 'stubble',bias=r.uniform(-.6,1.2))
    [m.add(ell((-.15+r.normal(0,.35),.02,r.normal(0,.22)),(r.uniform(.08,.16),r.uniform(.04,.09),r.uniform(.06,.12)),nu=8,nv=5),'earth',bias=r.uniform(-.4,.9)) for _ in range(9)]
def kitchen_far(m):       # what one sees from the window: the abbot's kitchen in the rain, eight sides and one great chimney, and no smoke
    o=[(np.sin(PI/8+k*PI/4),np.cos(PI/8+k*PI/4)) for k in range(8)]
    def ring8(R0,y0,R1,y1,ramp,b):
        for k in range(8): (a,c),(d,e)=o[k],o[(k+1)%8]; m.add((A([(a*R0,y0,c*R0),(d*R0,y0,e*R0),(d*R1,y1,e*R1),(a*R1,y1,c*R1)]),A([[0,1,2],[0,2,3]])),ramp,bias=b+.5*(a+d)*-.5,flat=True)
    ring8(3.5,0,3.4,4.6,'blueblack',-1.3); ring8(3.75,4.6,1.25,8.6,'blueblack',-.6); ring8(1.25,8.6,1.15,10.4,'blueblack',-1.2); ring8(1.45,10.4,.2,12.3,'blueblack',-.5)
    [m.add(box((3.5*a,3.0,3.5*c),(.34,3.0,.34),(0,45,0),bev=.05),'blueblack',bias=-.9) for a,c in o if c>-.5]; [m.add(box((1.24*a,9.5,1.24*c),(.13,.62,.10)),'ink',bias=0) for a,c in ((0,1),(.7,.7),(-.7,.7))]
    for a in (-.9,0,.9): m.add(slab([(-.32,1.3),(.32,1.3),(.32,2.9),(0,3.5),(-.32,2.9)],.05,(3.25*np.sin(a),0,3.28*np.cos(a)),(0,np.degrees(a),0)),'ink',bias=0,flat=True)
    m.add(tube([(0,12.3,0),(0,13.0,0)],[.07,.05],5),'iron',bias=.4); m.add(box((3.9,1.6,-.6),(1.6,1.6,1.4),bev=.02),'blueblack',bias=-1.5); r=RNG(1350); [m.add(ell((-4.6+.62*i,.35,3.6+r.normal(0,.2)),(r.uniform(.5,.8),r.uniform(.6,1.2),.5),nu=9,nv=6),'moss',bias=-2.2) for i in range(16)]        # a hedge before it
if __name__=='__main__':
    for n,b in dict(wayside_table=wayside_table,trestle=trestle,trestle_laid=trestle_laid,great_spit=great_spit,dry_cup=dry_cup,crock_broken=crock_broken,bowls_tied=bowls_tied,second_cup=second_cup,kitchen_far=kitchen_far).items(): weapon(n,b)
