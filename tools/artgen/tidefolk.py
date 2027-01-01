"""Who one meets in the third act: the salt saint out of a church front, oarsmen without legs, the buoyman under his cask, the wrackman,
the Harbourmaster with keys for fingers, the Eel Father. Stiff parts, put together by view/beast/tide.rs. Origins are said at each part."""
import numpy as np
from kit import *
from figures import weapon
from beasts import band,patch,stalks
from saltfolk import cone,hair
from roadfolk import rope
from placeprops import lay
A=np.array; PI=np.pi; RNG=np.random.default_rng
def crystals(m,c,R,n,s0,s1,seed,ramp='chalk',hi=1.6):      # salt grows in cubes
    r=RNG(seed)
    for _ in range(n):
        a=r.uniform(0,2*PI); q=R*np.sqrt(r.uniform(.2,1)); s=r.uniform(s0,s1); m.add(cube((c[0]+q*np.sin(a),c[1]+s*.55,c[2]+q*np.cos(a)*.8),(s,s*r.uniform(.7,1.3),s),(r.uniform(-18,18),r.uniform(0,90),r.uniform(-18,18)),bev=.08),ramp,bias=r.uniform(-.2,hi))
# ---------------------------------------------------------------- Salt Saint: stands in what is left of a church front. Origin on the ground
def ss_body(m):
    m.add(cube((0,.13,0),(.62,.13,.46),bev=.08),'stone',bias=.8); m.add(cube((0,.31,0),(.50,.07,.38),bev=.08),'chalk',bias=.2)
    for q in (1,-1):                 # the niche: two shafts, a pointed arch, crockets
        m.add(tube([(q*.52,.36,-.24),(q*.52,1.62,-.24)],[.075,.070],8),'stone',bias=1.4); m.add(cube((q*.52,1.66,-.24),(.11,.055,.11),bev=.1),'chalk',bias=.5)
        P=[(q*.52,1.70,-.24),(q*.50,2.06,-.24),(q*.32,2.42,-.24),(0,2.72,-.24)]; m.add(tube(P,[.080,.080,.075,.060],8),'stone',bias=1.2); [m.add(ell((q*x,y,-.24),(.070,.075,.070),nu=7,nv=5),'chalk',bias=1.) for x,y in ((.60,1.94),(.52,2.22),(.34,2.54))]
    m.add(tube([(0,2.70,-.24),(0,2.88,-.24),(0,3.02,-.24)],[.06,.075,.01],7),'chalk',bias=.8); m.add(cube((0,1.30,-.34),(.46,.96,.05),bev=.05),'stone',bias=-1.4)
    cone(m,[(1.86,.13,.12,0),(1.60,.235,.175,.0),(1.20,.200,.165,.0),(.74,.245,.205,.02),(.37,.300,.260,.04)],'chalk',.6,n=20,tear=(0,0,0,0,0))
    for a in np.linspace(-1.25,1.25,8): m.add(tube([(.20*np.sin(a),1.50,.165*np.cos(a)),(.205*np.sin(a+.1),1.05,.175*np.cos(a)),(.30*np.sin(a),.38,.27*np.cos(a)+.03)],[.018,.030,.040],5),'chalk',bias=(-1.2,1.6)[int(a*9)%2])
    m.add(tube([(-.17,1.62,.12),(.0,1.40,.20),(.20,1.02,.17)],[.05,.075,.05],7,flat=.6),'chalk',bias=1.5); crystals(m,(0,.36,.10),.50,16,.035,.10,41); crystals(m,(0,.0,.12),.80,22,.03,.12,42)
    r=RNG(43); [m.add(ell((r.normal(0,.12),y,.20+.02*r.random()),(.05,.035,.03),nu=6,nv=4),'shell',bias=1.3) for y in np.linspace(.5,1.5,10)]      # crust down its breast
def ss_head(m):       # origin at the neck. No face: wind has taken it
    m.add(tube([(0,-.06,0),(0,.06,.01)],[.070,.062],8),'chalk',bias=.2); m.add(ell((0,.19,.015),(.108,.145,.118)),'chalk',bias=1.0); m.add(ell((0,.18,.092),(.070,.098,.040)),'chalk',bias=-.9); m.add(ell((0,.150,.118),(.040,.045,.016)),'stone',bias=-.2)
    m.add(tube([(0,.32,-.03),(-.11,.24,-.05),(-.15,.04,-.05),(-.17,-.10,-.02)],[.05,.055,.050,.03],7),'chalk',bias=.3); m.add(tube([(0,.32,-.03),(.11,.24,-.05),(.15,.04,-.05),(.17,-.10,-.02)],[.05,.055,.050,.03],7),'chalk',bias=.3)
    T=np.linspace(.45,5.3,22); m.add(tube([(.29*np.sin(t),.22+.29*np.cos(t),-.10) for t in T],[.028]*22,6),'shell',bias=1.); m.add(tube([(.235*np.sin(t),.22+.235*np.cos(t),-.10) for t in T],[.010]*22,4),'chalk',bias=-1.)      # a halo with a piece out of it
def ss_arm(m):        # origin at the shoulder, along +x, the palm to the front; mirrored for the other side
    m.add(tube([(0,.0,0),(.20,-.12,.03),(.40,-.10,.10)],[.085,.080,.062],9),'chalk',bias=.8); m.add(tube([(.40,-.10,.10),(.62,.03,.19)],[.058,.040],8),'chalk',bias=1.1); cone(k:=Model('k'),[(.02,.09,.075,0),(-.16,.115,.085,0),(-.46,.085,.045,0)],'chalk',-.3,n=12,tear=(0,.05,0,.09)); lay(m,k,ry(0),(.30,-.10,.06),floor=-9)
    m.add(ell((.67,.075,.215),(.040,.060,.022),(0,0,-25)),'chalk',bias=1.4); [m.add(tube([(.68+.022*i,.10-.006*i,.215),(.695+.034*i,.185-.022*i,.225)],[.012,.008],4),'chalk',bias=1.5) for i in range(-1,3)]
# ---------------------------------------------------------------- Oarsman: up to the waist a rower, below that a rag of sail and wet rope. Origin at the waist, .62 above the ground
def om_body(m):
    m.add(tube([(0,-.10,0),(0,.10,-.01),(0,.34,-.02),(0,.52,-.03)],[.165,.170,.215,.10],12,flat=.76),'blueblack',bias=-1.6); [m.add(tube([(1.02*w*np.sin(t),y,-.012+1.02*w*.76*np.cos(t)) for t in np.linspace(0,2*PI,21)],[.016]*21,5),'linen',bias=-.2) for y,w in ((.02,.170),(.13,.178),(.24,.198),(.35,.212))]      # a striped jersey
    cone(m,[(.0,.175,.140,0),(-.16,.205,.165,-.02),(-.34,.17,.135,-.06),(-.52,.09,.08,-.12)],'sack',-.4,n=16,tear=(0,.16,.03,.22,.07)); rope(m,[(.185*np.sin(t),-.02,.145*np.cos(t)) for t in np.linspace(0,2*PI,15)],.040,'must',b=.4); m.add(tube([(.10,-.03,.13),(.14,-.26,.16),(.11,-.48,.10)],[.020,.024,.010],5),'must',bias=.8)
    hair(m,(0,-.12,-.03),9,.42,.15,44,'weed',.020,1.); m.add(tube([(-.12,.50,.02),(-.02,.42,.15),(.10,.50,.02)],[.022,.030,.022],6),'rust',bias=.6)
def om_head(m):       # origin at the neck: drowned grey, a knitted cap, one lamp-pale eye
    m.add(tube([(0,-.04,0),(0,.05,.01)],[.062,.058],8),'drown',bias=.4); m.add(ell((0,.15,.02),(.100,.125,.112)),'drown',bias=1.0); m.add(ell((0,.085,.075),(.062,.045,.050)),'drown',bias=.2); m.add(tube([(0,.17,.12),(0,.13,.155),(0,.115,.13)],[.016,.022,.012],6),'drown',bias=1.4)
    m.add(ell((0,.215,-.015),(.115,.090,.125)),'rust',bias=-.4); m.add(tube([(.114*np.sin(t),.185,-.012+.124*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.026]*17,6),'rust',bias=.7); m.add(ell((0,.315,-.02),(.034,.034,.034)),'linen',bias=.2)
    for q in (1,-1): m.add(ell((q*.044,.150,.108),(.026,.024,.016)),'ink'); m.add(ell((q*.044,.148,.121),(.011,.011,.008)),'soul',bias=1.8 if q>0 else .4)
    m.add(tube([(-.075,.06,.09),(0,.02,.115),(.075,.06,.09)],[.024,.036,.024],6),'weed',bias=.4)
def om_arm_u(m): m.add(tube([(0,.02,0),(0,-.14,0),(0,-.29,0)],[.072,.066,.054],8),'blueblack',bias=-1.2); band(m,(0,-.24,0),.058,'linen',.014,bias=.0)
def om_arm_l(m): m.add(tube([(0,.02,0),(0,-.14,0),(0,-.27,0)],[.050,.050,.036],8),'drown',bias=1.); m.add(ell((0,-.32,.005),(.040,.056,.036)),'drown',bias=1.4); band(m,(0,-.05,0),.052,'blueblack',.022,bias=-.8)
def om_oar(m):        # 2.7 m; origin at the grip, the blade towards -y
    m.add(tube([(0,.62,0),(0,-1.30,0)],[.026,.024],7),'wood',bias=1.2); m.add(tube([(0,.62,0),(0,.36,0)],[.034,.030],7),'leather',bias=.6); m.add(tube([(0,-1.24,0),(0,-1.42,0),(0,-1.80,0),(0,-2.06,0)],[.026,.085,.105,.070],8,flat=.22,up=(0,0,1)),'wax',bias=.6); [m.add(tube([(-.095,y,.0),(0,y+.02,.026),(.095,y,.0)],[.016]*3,4),'red' if 0 else 'rust',bias=.4) for y in (-1.70,-1.78)]
# ---------------------------------------------------------------- Buoyman: hangs from a cask that floats. The cask's origin is its water line
def bo_cask(m):       # open above, and full: what is in it slops over. A bail over it for the dipper, a light on top
    R=lambda y:.40+.14*(1-(y/.46)**2); ys=np.linspace(-.46,.42,7); m.add(tube([(0,y,0) for y in ys],[R(y) for y in ys],18),'wood',bias=.9); [m.add(tube([(R(y)*1.006*np.sin(a),y,R(y)*1.006*np.cos(a)) for y in ys],[.010]*7,4),'ink',bias=.8) for a in np.linspace(0,2*PI,14,endpoint=False)]
    for y,w,c,b in ((-.37,.030,'iron',.8),(-.17,.026,'iron',.4),(.15,.026,'iron',1.),(.35,.032,'iron',1.6)): m.add(tube([(R(y)*1.01*np.sin(t),y,R(y)*1.01*np.cos(t)) for t in np.linspace(0,2*PI,25)],[w]*25,6),c,bias=b)
    m.add(ell((0,.425,0),(.375,.030,.375),nu=16,nv=5),'drown',bias=1.1); r=RNG(46); [m.add(ell((.30*np.sin(a),.445,.30*np.cos(a)),(r.uniform(.04,.08),.022,.05),nu=7,nv=4),'foam',bias=.8) for a in r.uniform(0,6.28,7)]; hair(m,(0,-.06,0),13,.34,.50,45,'weed',.026,1.)
    for q in (1,-1): m.add(tube([(q*.45,.28,0),(q*.44,.62,0),(q*.30,.98,0),(0,1.13,0)],[.030,.028,.026,.030],6),'iron',bias=1.)
    m.add(tube([(0,1.12,0),(0,1.30,0)],[.05,.06],7),'iron',bias=.6); m.add(ell((0,1.37,0),(.075,.085,.075)),'fire',bias=.4); [m.add(ell((.53*np.sin(a),r.uniform(-.2,.1),.53*np.cos(a)),(.05,.035,.04),nu=6,nv=4),'shell',bias=r.uniform(-.8,1.)) for a in r.uniform(0,6.28,11)]
def bo_dipper(m):     # hangs in the bail by its crook, and is never empty
    m.add(tube([(0,-.03,-.03),(0,.02,0),(0,-.02,.035),(0,-.20,.045),(0,-.46,.045)],[.014,.016,.016,.016,.018],6),'iron',bias=1.4); m.add(tube([(0,-.56,-.06),(0,-.55,-.06),(0,-.50,-.06),(0,-.42,-.06)],[.05,.10,.125,.13],12),'bronze',bias=1.); m.add(tube([(.13*np.sin(t),-.42,-.06+.13*np.cos(t)) for t in np.linspace(0,2*PI,15)],[.014]*15,5),'gold',bias=.8); m.add(ell((0,-.428,-.06),(.112,.010,.112),nu=12,nv=4),'drown',bias=1.6)
def bo_body(m):       # origin at the shoulders, hangs downwards: oilskin, a harness, a skirt of net
    m.add(tube([(0,.06,-.02),(0,-.10,-.01),(0,-.36,0),(0,-.58,0)],[.10,.225,.215,.185],12,flat=.80),'leafgold',bias=-0.7); cone(m,[(-.48,.20,.17,0),(-.72,.25,.21,0),(-.96,.27,.23,0)],'leafgold',-1.0,n=16,tear=(0,.04,.0,.07)); [m.add(tube([(q*.15,.04,-.02),(q*.10,-.25,.195),(-q*.12,-.52,.165)],[.026]*3,6),'leather',bias=.6) for q in (1,-1)]
    m.add(tube([(.205*np.sin(t),-.55,.165*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.030]*17,6),'leather',bias=.2); m.add(tube([(.05*np.sin(t),-.26+.05*np.cos(t),.205) for t in np.linspace(0,2*PI,11)],[.014]*11,5),'iron',bias=1.4); hair(m,(0,-.60,0),8,.45,.19,47,'weed',.020,1.)
def bo_head(m):       # a diver's helmet: one round window, a light behind it
    m.add(ell((0,.16,.0),(.175,.185,.180)),'bronze',bias=.2); m.add(tube([(.165*np.sin(t),.01,.165*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.036]*17,6),'bronze',bias=1.); m.add(ell((0,.165,.135),(.108,.108,.062)),'ink'); m.add(tube([(.108*np.sin(t),.165+.108*np.cos(t),.168) for t in np.linspace(0,2*PI,17)],[.022]*17,6),'gold',bias=.6); m.add(ell((0,.150,.188),(.052,.052,.020)),'soul',bias=.8)
    [m.add(tube([(x,.07,.195),(x,.26,.195)],[.010]*2,4),'bronze',bias=1.2) for x in (-.035,.035)]; [m.add(tube([(q*.165,.16,.0),(q*.215,.16,.0)],[.055,.048],9),'bronze',bias=.7) for q in (1,-1)]; m.add(tube([(0,.33,-.02),(0,.42,-.03)],[.030,.036],7),'bronze',bias=1.); m.add(ell((-.11,.28,.05),(.05,.03,.05),(0,0,30),nu=7,nv=5),'shell',bias=.8)
def bo_arm_u(m): m.add(tube([(0,.03,0),(0,-.16,0),(0,-.32,0)],[.085,.080,.068],8),'leafgold',bias=-0.6)
def bo_arm_l(m): m.add(tube([(0,.03,0),(0,-.14,0),(0,-.26,0)],[.070,.068,.060],8),'leafgold',bias=-0.3); band(m,(0,-.25,0),.060,'leather',.022,bias=.8); m.add(ell((0,-.33,.005),(.058,.072,.050)),'leather',bias=.4)
def bo_leg(m): m.add(tube([(0,.03,0),(0,-.24,.01),(0,-.46,0)],[.092,.078,.070],8),'leafgold',bias=-1.0); m.add(cube((0,-.55,.05),(.085,.085,.155),bev=.16),'iron',bias=.2); m.add(cube((0,-.62,.05),(.095,.026,.170),bev=.1),'iron',bias=1.4)      # soles of lead
def bo_weight(m): m.add(tube([(0,.10,0),(0,.02,0)],[.030,.060],7),'iron',bias=1.); m.add(ell((0,-.16,0),(.21,.20,.21),pw=3.),'iron',bias=.1); [m.add(tube([(.205*np.sin(t),y,.205*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.022]*17,5),'rust',bias=.6) for y in (-.08,-.24)]; m.add(ell((.09,-.10,.17),(.05,.035,.03),nu=6,nv=4),'shell',bias=1.)
# ---------------------------------------------------------------- Wrackman: what a storm leaves on the shore, and it has a hook. Origin on the ground
def bladders(m,P,seed,ramp='weed'): r=RNG(seed); [m.add(ell(A(p)+r.normal(0,.03,3),(.028,.036,.028),nu=6,nv=5),ramp,bias=r.uniform(.8,2.)) for p in P]
def wm_heap(m):
    m.add(ell((0,.42,-.05),(.70,.52,.62),pw=2.3,nu=18,nv=12),'weed',bias=-1.6); r=RNG(48)
    for i in range(64):   # ribbons that lie over it from the top to the ground
        a=r.uniform(0,2*PI); q=r.uniform(.05,.35); s=lambda f,y:(f*np.sin(a+.25*(1-y)),y,-.05+f*.9*np.cos(a+.25*(1-y))); b=r.uniform(-1.4,1.2); m.add(tube([s(q,.98),s(.52,.78+r.uniform(-.05,.05)),s(.73,.42),s(.80+r.uniform(0,.16),.03)],[.030,.058,.054,.016],5,flat=.35),('weed','weed','rust','moss')[i%4],bias=b-(.6 if i%4==2 else 0))
    bladders(m,[(.66*np.sin(a),y,-.05+.60*np.cos(a)) for a,y in zip(r.uniform(0,6.28,26),r.uniform(.3,.8,26))],49); [m.add(tube([(x,.36+.1*k,.58),(x+.30,.42+.1*k,.66)],[.028,.030],6),'wood',bias=1.4) for k,x in enumerate((-.42,.08))]; m.add(ell((.34,.50,.50),(.085,.060,.05),(0,30,20)),'shell',bias=1.); m.add(ell((-.30,.30,.58),(.06,.045,.04),(0,-20,0)),'shell',bias=.6)
    m.add(tube([(.30+.11*np.sin(t),.26+.11*np.cos(t),.60) for t in np.linspace(0,2*PI,15)],[.030]*15,6),'wax',bias=.4)      # a net float of cork
def wm_top(m):        # origin where it grows out of the heap, .80 up: a hump that is a head; two mussels, open, look out
    m.add(ell((0,.24,.02),(.36,.38,.33),nu=16,nv=11),'weed',bias=-1.4); r=RNG(50)
    for i in range(36): a=r.uniform(0,2*PI); q=r.uniform(.0,.14); L=r.uniform(.35,.75); m.add(tube([(q*np.sin(a),.62,q*np.cos(a)),(.30*np.sin(a),.48,.02+.28*np.cos(a)),(.42*np.sin(a),.16,.02+.38*np.cos(a)),(.40*np.sin(a),.20-L*.6,.02+.36*np.cos(a))],[.024,.046,.044,.010],5,flat=.35),('weed','moss','weed','rust')[i%4],bias=r.uniform(-1.2,1.3)-(.6 if i%4==3 else 0))
    for q in (1,-1): m.add(ell((q*.115,.30,.335),(.074,.052,.030),(0,q*12,q*-14)),'ink'); m.add(ell((q*.115,.297,.358),(.024,.024,.014)),'wax',bias=2.); m.add(tube([(q*.045,.335,.352),(q*.12,.372,.350),(q*.195,.325,.315)],[.012,.024,.008],5),'shell',bias=.6)
    bladders(m,[(.36*np.sin(a),y,.02+.33*np.cos(a)) for a,y in zip(r.uniform(-1.8,1.8,14),r.uniform(.05,.5,14))],51)
def wm_arm(m):        # .62 long, along -y: three ropes of weed twisted into one
    for k in range(3): m.add(tube([(.055*np.sin(k*2.1+u*5),-.62*u,.055*np.cos(k*2.1+u*5)) for u in np.linspace(0,1,9)],[.062,.064,.062,.060,.056,.052,.048,.044,.038],6),('weed','moss','weed')[k],bias=(-.8,.2,.9)[k])
    r=RNG(52); [m.add(tube([(r.uniform(-.04,.04),-u,r.uniform(-.04,.04)),(r.uniform(-.12,.12),-u-.14,r.uniform(-.1,.1)),(r.uniform(-.14,.14),-u-.30,r.uniform(-.1,.1))],[.018,.024,.006],5,flat=.4),'weed',bias=r.uniform(-1,1.4)) for u in r.uniform(.05,.55,8)]
def wm_hook(m):       # a boat hook; origin at the grip, the point towards -y
    m.add(tube([(0,.55,0),(0,-1.05,0)],[.026,.024],7),'wood',bias=1.6); m.add(tube([(0,-.98,0),(0,-1.18,0)],[.036,.030],7),'iron',bias=1.4); m.add(tube([(0,-1.16,0),(0,-1.42,0)],[.028,.003],6),'steel',bias=1.4); m.add(tube([(0,-1.10,0),(.10,-1.20,0),(.19,-1.14,0),(.20,-1.00,0),(.16,-.92,0)],[.026,.030,.028,.022,.004],7),'steel',bias=1.2); rope(m,[(.0,-.86,.02),(.0,-.96,.02)],.036,'must',b=.4,k=3)
# ---------------------------------------------------------------- the Harbourmaster: brass coat, braid, a hat like a ship; keys for fingers. Origin of the coat at the hips, 1.18 above the ground
def key(m,L,ramp='bronze',b=.8,s=1.):      # origin at the ring, the bit towards -y
    m.add(tube([(.045*s*np.sin(t),.045*s*np.cos(t),0) for t in np.linspace(0,2*PI,11)],[.014*s]*11,5),ramp,bias=b); m.add(tube([(0,-.04*s,0),(0,-L,0)],[.017*s,.015*s],6),ramp,bias=b); [m.add(cube((.045*s,-L+.03*s+.055*s*k,0),(.040*s,.018*s,.012*s),bev=.1),ramp,bias=b+.5) for k in (0,1)]
def hm_coat(m):
    m.add(tube([(0,-.08,0),(0,.16,.02),(0,.44,.01),(0,.68,-.02),(0,.80,-.03)],[.30,.33,.36,.33,.13],16,flat=.80),'gold',bias=-1.7); cone(m,[(.08,.33,.28,.0),(-.20,.41,.36,-.01),(-.55,.50,.45,-.03),(-.88,.56,.51,-.05)],'gold',-2.0,n=26,open_=(18,342),tear=(0,.0,.02,.0,.05)); cone(m,[(.05,.27,.23,0),(-.30,.33,.28,0),(-.72,.36,.31,0)],'blueblack',-1.8,n=16,tear=(0,0,0))
    for q in (1,-1):
        m.add(tube([(q*.07,.72,.21),(q*.10,.40,.31),(q*.11,.02,.29),(q*.14,-.42,.40),(q*.17,-.86,.47)],[.026,.030,.030,.032,.030],6,flat=.5),'gold',bias=.8); [m.add(ell((q*.17,y,.29-.10*max(0,y-.45)+.02),(.034,.034,.018)),'gold',bias=1.6) for y in (.60,.44,.28,.12)]
        m.add(ell((q*.36,.68,-.02),(.17,.065,.15)),'gold',bias=.6); [m.add(tube([(q*.36+.15*np.sin(a),.65,-.02+.14*np.cos(a)),(q*.36+.17*np.sin(a),.52,-.02+.16*np.cos(a))],[.016,.012],4),'gold',bias=.2+.9*(k%2)) for k,a in enumerate(np.linspace(0,2*PI,13)[:-1])]      # epaulettes
        m.add(cube((q*.36,-.18,.27),(.10,.045,.02),(0,q*40,0),bev=.1),'gold',bias=.2)
    m.add(tube([(.335*np.sin(t),.06,.275*np.cos(t)) for t in np.linspace(0,2*PI,23)],[.040]*23,6),'leather',bias=.4); m.add(cube((0,.06,.285),(.060,.055,.02),bev=.1),'gold',bias=1.4); m.add(tube([(-.06,.74,.18),(.02,.50,.33),(.10,.30,.335)],[.010]*3,4),'gold',bias=1.4); m.add(tube([(.10,.30,.34),(.10,.22,.35)],[.026,.022],7),'steel',bias=2.)      # the whistle on its cord
    [m.add(ell((x,y,z),(.05,.034,.03),nu=7,nv=5),'shell',bias=b) for x,y,z,b in ((.34,-.62,.36,1.),(-.40,-.74,.32,.4),(-.30,-.50,.36,1.2),(.46,-.80,.22,.6))]; hair(m,(0,-.70,-.03),12,.30,.50,53,'weed',.022,.8)
def hm_head(m):       # origin at the neck: a bicorne athwart, whiskers of weed, a brass nose; eyes like two lit portholes
    m.add(tube([(0,-.05,0),(0,.07,.01)],[.105,.095],9),'drown',bias=.2); m.add(ell((0,.20,.02),(.135,.155,.145)),'drown',bias=.9); m.add(tube([(0,.235,.14),(0,.19,.20),(0,.165,.165)],[.024,.036,.018],7),'bronze',bias=1.4)
    for q in (1,-1): m.add(ell((q*.062,.232,.132),(.040,.036,.022)),'ink'); m.add(ell((q*.062,.230,.150),(.019,.019,.010)),'fire',bias=1.); m.add(tube([(q*.02,.145,.165),(q*.12,.12,.13),(q*.21,.04,.10),(q*.25,-.08,.10)],[.034,.046,.034,.008],6),'weed',bias=.8); m.add(tube([(q*.025,.275,.150),(q*.10,.285,.125)],[.018,.010],5),'weed',bias=1.)
    m.add(ell((0,.06,.09),(.10,.10,.075)),'weed',bias=-.2); [m.add(tube([(x,.04,.13),(x*1.3,-.12,.15),(x*1.2,-.24,.13)],[.028,.026,.006],5),'weed',bias=b) for x,b in ((-.06,.9),(-.02,-.3),(.03,1.2),(.07,.2))]
    m.add(tube([(-.42,.36,.0),(-.30,.33,.0),(0,.36,.0),(.30,.33,.0),(.42,.36,.0)],[.02,.09,.165,.09,.02],10,flat=.95),'blueblack',bias=-1.7); m.add(slab([(-.44,-.02),(-.22,-.05),(0,-.03),(.22,-.05),(.44,-.02),(.26,.17),(0,.29),(-.26,.17)],.05,(0,.37,.10),e=(-12,0,0)),'blueblack',bias=-1.3); m.add(slab([(-.44,-.02),(-.22,-.05),(0,-.03),(.22,-.05),(.44,-.02),(.26,.15),(0,.25),(-.26,.15)],.05,(0,.37,-.10),e=(12,0,0)),'blueblack',bias=-1.9)
    m.add(tube([(-.44,.352,.135),(-.26,.535,.10),(0,.655,.075),(.26,.535,.10),(.44,.352,.135)],[.018]*5,5),'gold',bias=1.); m.add(ell((.0,.47,.145),(.055,.055,.02)),'gold',bias=1.4); m.add(tube([(.0,.42,.15),(.0,.52,.15)],[.012]*2,4),'ink')
def hm_arm_u(m): m.add(tube([(0,.03,0),(0,-.20,0),(0,-.42,0)],[.120,.112,.092],9),'gold',bias=-1.5)
def hm_arm_l(m): m.add(tube([(0,.03,0),(0,-.18,0),(0,-.32,0)],[.092,.098,.112],9),'gold',bias=-1.3); [band(m,(0,y,0),.110,'gold',.018,bias=1.) for y in (-.22,-.30)]; m.add(tube([(0,-.30,0),(0,-.38,0)],[.062,.052],8),'wax',bias=.4)
def hm_hand(m):       # origin at the wrist: a ring on which the fingers hang, five keys of different length
    m.add(ell((0,-.05,0),(.065,.060,.045)),'drown',bias=.6)
    for i,(x,L,a) in enumerate(((-.075,.24,-16),(-.038,.33,-6),(.0,.37,0),(.038,.32,7),(.080,.20,30))): k=Model('k'); key(k,L,('bronze','gold','steel','bronze','gold')[i],.9,.80); lay(m,k,rz(a),(x,-.09,.0),floor=-9)
def hm_ring(m):       # hangs at his belt: as big as a wheel, two dozen keys. Origin where it hangs
    R=.27; m.add(tube([(R*np.sin(t),-R+R*np.cos(t),0) for t in np.linspace(0,2*PI,27)],[.022]*27,6),'iron',bias=1.2)
    for i in range(11): t=PI+(-1.25+.25*i); k=Model('k'); key(k,.20+.09*((i*7)%4)/3,('bronze','gold','rust','steel')[i%4],.4+.5*(i%2),.85); lay(m,k,rz((i-5)*7)@ry(70*(i%2)),(R*np.sin(t),-R+R*np.cos(t)-.03,0),floor=-9)
def hm_leg(m): m.add(tube([(0,.0,0),(0,-.36,.01),(0,-.66,0)],[.125,.105,.092],9),'linen',bias=-.6); m.add(tube([(0,-.50,0),(0,-.72,0),(0,-1.02,.0)],[.120,.098,.090],9),'char',bias=.2); m.add(ell((0,-1.10,.07),(.095,.080,.180),pw=2.4),'char',bias=.6); m.add(cube((0,-1.08,.21),(.05,.040,.018),bev=.1),'gold',bias=1.2)
# ---------------------------------------------------------------- the Eel Father. Everything along +z, the back towards +y; the head's origin is where the neck begins
def ef_head(m):
    m.add(tube([(0,.0,-.25),(0,.04,.10),(0,.08,.50),(0,.06,.92),(0,.0,1.30),(0,-.04,1.46)],[.50,.52,.47,.36,.24,.10],14,flat=.86),'weed',bias=-1.9); m.add(tube([(0,-.12,.0),(0,-.10,.55),(0,-.10,1.05),(0,-.12,1.36)],[.40,.38,.26,.10],12,flat=.55),'shell',bias=-1.4)
    for q in (1,-1):
        m.add(ell((q*.315,.235,.74),(.075,.095,.10)),'ink'); m.add(ell((q*.350,.240,.76),(.045,.062,.062)),'wax',bias=1.9); m.add(ell((q*.386,.240,.775),(.012,.044,.018)),'ink'); m.add(tube([(q*.24,.36,.58),(q*.34,.345,.76),(q*.27,.28,.96)],[.04,.055,.02],6),'weed',bias=-.4)
        m.add(tube([(q*.10,.04,1.42),(q*.20,.10,1.58),(q*.26,.0,1.74)],[.028,.022,.004],5),'weed',bias=.4); [m.add(tube([(q*(.40-.10*i),.02,.02+.10*i-.35),(q*(.50-.06*i),-.10,-.22+.05*i)],[.02,.012],4),'drown',bias=.2) for i in range(3)]
        for i in range(9): z=.44+.105*i; w=.42-.030*i; m.add(tube([(q*w*.86,-.12,z),(q*w*.84,-.12-(.15 if i%3==1 else .095),z+.02)],[.024,.003],5),'bone',bias=1.6)
    m.add(tube([(0,.50,-.20),(0,.60,.10),(0,.50,.44)],[.02,.05,.01],5,flat=.2,up=(1,0,0)),'rust',bias=.2); r=RNG(54); [m.add(ell((r.uniform(-.3,.3),.42+r.uniform(0,.08),r.uniform(-.2,.5)),(.07,.035,.06),nu=7,nv=5),'shell',bias=r.uniform(-.6,1.)) for _ in range(9)]
    m.add(tube([(.30,.30,.10),(.44,.44,.02),(.40,.62,-.05)],[.022,.020,.018],5),'rust',bias=1.); m.add(tube([(.40+.07*np.sin(t),.66+.07*np.cos(t),-.05) for t in np.linspace(0,2*PI,11)],[.016]*11,5),'rust',bias=1.4)      # a harpoon somebody once had
def ef_jaw(m):        # origin at the hinge
    m.add(tube([(0,-.02,-.10),(0,-.06,.30),(0,-.05,.78),(0,.0,1.12)],[.34,.34,.24,.08],12,flat=.42),'weed',bias=-1.4); m.add(tube([(0,.05,.02),(0,.05,.45),(0,.05,.95)],[.26,.25,.10],10,flat=.22),'flesh',bias=-.6); [m.add(tube([(q*(.29-.027*i),.05,.20+.105*i),(q*(.28-.027*i),.05+(.15 if i%3==0 else .09),.21+.105*i)],[.022,.003],5),'bone',bias=1.4) for q in (1,-1) for i in range(8)]
    [m.add(tube([(x,-.16,.62),(x*1.5,-.34,.62),(x*1.4,-.46,.54)],[.022,.018,.004],5),'shell',bias=.2) for x in (-.12,.0,.12)]
def ef_seg(m):        # one of many, .62 long, radius one half; the view makes them smaller towards the tail
    m.add(tube([(0,0,-.36),(0,0,-.12),(0,0,.14),(0,0,.36)],[.49,.51,.51,.48],14,flat=.92),'weed',bias=-1.9); m.add(tube([(0,-.20,-.34),(0,-.22,0),(0,-.20,.34)],[.36,.37,.36],10,flat=.70),'shell',bias=-1.5); [m.add(tube([(.475*np.sin(t),.445*np.cos(t),z) for t in np.linspace(-1.9,1.9,13)],[.016]*13,4),'weed',bias=-.6) for z in (-.20,.02,.24)]
    m.add(slab([(-.32,0),(.30,0),(.36,.24),(.10,.33),(-.14,.24),(-.36,.30)],.02,(0,.44,0),e=(0,90,0)),'rust',bias=.0,flat=True); [m.add(tube([(0,.44,z),(0,.74,z-.05)],[.016,.008],4),'rust',bias=1.) for z in (-.2,.0,.2)]
    [m.add(ell((q*.47,.02,z),(.035,.05,.05)),'drown',bias=1.4) for q in (1,-1) for z in (-.14,.16)]
def ef_tail(m): m.add(tube([(0,0,.36),(0,0,-.2),(0,0,-.9)],[.46,.30,.02],12,flat=.5,up=(1,0,0)),'weed',bias=-1.7); m.add(slab([(.4,.12),(-.2,.46),(-.8,.44),(-1.15,.0),(-.8,-.40),(-.2,-.36),(.3,-.14)],.02,(0,0,0),e=(0,90,0)),'rust',bias=-.3,flat=True); [m.add(tube([(0,0,-.1*i),(0,.36*s,-.32-.16*i)],[.016,.006],4),'rust',bias=.8) for i in range(5) for s in (1,-1)]
def ef_wave(m):       # what one sees of him: his back just under the surface, a row of fins that cuts through it, foam before and behind; runs towards +z
    m.add(ell((0,-.02,-.55),(.50,.17,1.75),nu=18,nv=9),'weed',bias=-1.7); m.add(ell((0,.0,.55),(.44,.20,.62),nu=14,nv=8),'weed',bias=-1.2); r=RNG(55)
    for k in range(9): z=.45-.30*k; h=.46-.030*abs(k-2)*1.4; m.add(slab([(-.17,0),(.17,0),(.02,h),(-.12,h*.72)],.018,(0,.12,z),e=(0,90,0)),'rust',bias=.3-.12*(k%3),flat=True); m.add(tube([(0,.12,z),(0,.12+h*.95,z-.02)],[.016,.008],4),'rust',bias=1.)
    for q in (1,-1):
        for w,z0,L,b in ((.0,1.25,1.0,1.2),(.12,1.02,1.5,.2)):       # the bow wave, then a wake that opens
            P=[(q*(.04+w+.95*u**1.6),.05+.12*np.sin(PI*min(1,u*1.6+.25))*(1-u*.7),z0-1.9*L*u**1.3) for u in np.linspace(0,1,19)]
            for k,p in enumerate(P):      # torn foam, thick at the bow, single flakes at the end
                f=1-k/19
                for _ in range(4 if k<6 else 2 if k<13 else 1): m.add(ell(A(p)+(r.normal(0,.05+.05*(1-f)),r.uniform(.0,.05)*f,r.normal(0,.06+.08*(1-f))),(r.uniform(.05,.10)*(.35+.75*f),r.uniform(.025,.06)*(.4+.7*f),r.uniform(.05,.11)*(.35+.75*f)),(0,r.uniform(0,90),0),nu=7,nv=5),'foam',bias=b-1.+r.uniform(-.4,1.2))
    for _ in range(16): z=r.uniform(-2.2,.4); x=r.uniform(-.42,.42); m.add(tube([(x,.09,z),(x*1.05,.07,z-r.uniform(.15,.4))],[.014,.005],4,flat=.5),'foam',bias=r.uniform(-1.4,.2))
if __name__=='__main__':
    for n,b in {k:v for k,v in globals().items() if callable(v) and k[:3] in('ss_','om_','bo_','wm_','hm_','ef_')}.items(): weapon(n,b)
