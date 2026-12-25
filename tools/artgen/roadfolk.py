"""Who one meets on the drove road: the Drover, his cattle of straw, the weathercock; and at the inn Jory and those who come back to it.
Stiff parts (view/beast/road.rs puts them together) for the made ones, skinned bodies for the living."""
import numpy as np
from kit import *
from figures import Y,H0,A,leg,cloth,skirtw,hood,weapon
from beasts import stalks,band,patch
from people import head,limb_arms,torso
from placeprops import ring,lay
PI=np.pi; RNG=np.random.default_rng
def rope(m,P,w,ramp,b=.4,twist=2.2,k=None):       # a plait of straw: lumps that lie over each other, slantwise to both sides
    P=[A(p,float) for p in P]; L=[np.linalg.norm(b_-a) for a,b_ in zip(P,P[1:])]; T=np.concatenate([[0],np.cumsum(L)]); n=k or max(3,int(T[-1]/(w*1.25)))
    f=lambda t:A([np.interp(t*T[-1],T,[p[i] for p in P]) for i in range(3)])
    for i in range(n):
        t=(i+.5)/n; c=f(t); d=f(min(1,t+.02))-f(max(0,t-.02)); d=d/(np.linalg.norm(d)+1e-9); s=A([d[2],0,-d[0]]); s=s/(np.linalg.norm(s)+1e-9) if np.linalg.norm(s)>1e-3 else A([1.,0,0]); q=1 if i%2 else -1; e=np.cross(d,s)
        a=c-d*w*.95+s*q*w*.42; z=c+d*w*.95-s*q*w*.42; m.add(tube([a,(a+z)/2+e*w*.18,z],[w*.40,w*.78,w*.34],7),ramp,bias=b+(.55 if i%2 else -.55))
# ---------------------------------------------------------------- Drover: a coat of straw in three falls, a hat like a cartwheel, a goad twice his height
def dv_body(m):           # origin at the hips, 0.95 above the floor; a long coat, black with tar and rain, that stands off from any field
    m.add(tube([(0,-.10,0),(0,.20,-.01),(0,.46,-.01),(0,.60,-.02)],[.19,.19,.215,.10],12,flat=.82),'char',bias=.2); m.add(tube([(0,-.62,.01),(0,-.35,.0),(0,-.05,.0),(0,.12,0)],[.36,.31,.225,.20],14,flat=.80),'char',bias=-.2)
    for a in np.arange(.2,6.4,.52): m.add(tube([(.20*np.sin(a),.08,.165*np.cos(a)),(.31*np.sin(a),-.33,.25*np.cos(a)),(.385*np.sin(a),-.66,.31*np.cos(a))],[.020,.034,.020],5),'char',bias=1.3 if int(a*7)%3 else .5)
    stalks(m,(0,0,0),.34,.40,-.52,-.70,20,seed=3,ramp='must',th=.022,sq=.82,bias=-1.2); m.add(tube([(.215*np.sin(t),.10,.185*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.030]*19,6),'leather',bias=1.6); m.add(tube([(.10,.10,.18),(.13,-.18,.25)],[.018,.022],5),'leather',bias=1.8); m.add(tube([(-.16,.08,.14),(-.20,-.06,.21)],[.045,.055],8),'wicker',bias=.8)      # a horn cup
def dv_cape(m):           # wet straw over the shoulders, short; hangs a little late
    stalks(m,(0,0,-.01),.10,.38,.60,.16,30,seed=5,ramp='must',th=.030,sq=.80,bias=-.6); stalks(m,(0,0,-.01),.10,.30,.64,.34,22,seed=6,ramp='must',th=.026,sq=.80,bias=.5); rope(m,[(.17*np.sin(t),.585+.02*np.cos(t),-.01+.15*np.cos(t)) for t in np.linspace(0,2*PI,21)],.050,'straw',b=.6)
def dv_hat(m):            # origin on top of his head
    m.add(tube([(0,-.045,.0),(0,-.035,.0),(0,-.008,.0),(0,.0,.0)],[.02,.36,.345,.12],22),'leather',bias=.9); m.add(tube([(0,-.008,0),(0,.08,-.01),(0,.14,-.015),(0,.16,-.02)],[.165,.150,.110,.02],14),'leather',bias=.4); m.add(tube([(.168*np.sin(t),.015,.165*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.020]*17,5),'straw',bias=.6)
    for a in (.5,.75,1.0): m.add(ell((.18*np.sin(a),.045,.18*np.cos(a)),(.026,.026,.026),nu=7,nv=5),'apple',bias=.5)
    m.add(tube([(.12,.03,.13),(.20,.13,.08),(.24,.20,.02)],[.008,.007,.003],4),'moss',bias=1.); [m.add(ell((.19+.03*k,.13+.03*k,.08-.03*k),(.034,.012,.016),(0,40,30),nu=7,nv=5),'leafgold',bias=.8) for k in (-1,0,1)]
def dv_head(m):           # origin at the neck: a sack for a face, sewn up but for the mouth; two sparks behind it. The hat sits far back
    m.add(ell((0,.13,.02),(.128,.150,.130)),'sack',bias=.9); m.add(tube([(0,-.04,.0),(0,.04,.01)],[.09,.075],9),'sack',bias=-.6); m.add(ell((0,.055,.128),(.052,.030,.024)),'ink'); [m.add(tube([(x,.090,.142),(x+.006,.022,.140)],[.007]*2,4),'leather',bias=.6) for x in (-.040,-.013,.013,.040)]
    for q in (1,-1): m.add(ell((q*.052,.155,.124),(.034,.026,.022)),'ink'); m.add(ell((q*.052,.153,.143),(.013,.013,.008)),'fire',bias=1.6); m.add(tube([(q*.095,.195,.105),(q*.030,.183,.140)],[.012,.010],4),'must',bias=-.6)
    m.add(tube([(0,.275,.09),(0,.20,.148),(0,.10,.154)],[.007]*3,4),'must',bias=-.4)
    k=Model('k'); dv_hat(k); lay(m,k,rx(-34),(0,.235,-.045),floor=-9); stalks(m,(0,-.02,0),.08,.17,.05,-.12,14,seed=7,ramp='straw',th=.016,sq=.9,bias=.0)
def dv_leg(m): m.add(tube([(0,0,0),(0,-.42,.01),(0,-.72,-.01)],[.085,.075,.058],8),'char',bias=.2); [rope(m,[(-.06,-.50-.10*k,.05),(.06,-.53-.10*k,.05)],.022,'straw',b=.6,k=4) for k in range(3)]; m.add(ell((0,-.87,.045),(.066,.055,.135)),'leather',bias=.2); m.add(tube([(0,-.70,-.01),(0,-.86,0)],[.062,.070],8),'leather',bias=.6)
def dv_arm_u(m): m.add(tube([(0,.02,0),(0,-.18,0),(0,-.36,0)],[.085,.078,.066],8),'char',bias=.6); stalks(m,(0,0,0),.07,.12,.02,-.16,12,seed=8,ramp='must',th=.018,bias=-.2)
def dv_arm_l(m): m.add(tube([(0,.02,0),(0,-.16,0),(0,-.30,0)],[.066,.064,.054],8),'char',bias=.7); band(m,(0,-.27,0),.056,'straw',.018,bias=.8); m.add(ell((0,-.37,.005),(.048,.066,.040)),'sack',bias=.2); m.add(tube([(.03,-.35,.02),(.05,-.40,.045)],[.017,.014],5),'sack',bias=.4)
def dv_goad(m):           # 3.7 m, -y is the point; origin where the hand holds it
    m.add(tube([(0,1.35,0),(.02,.4,0),(-.01,-1.0,.01),(0,-2.25,0)],[.020,.026,.024,.016],7),'wood',bias=1.4); m.add(tube([(0,-2.22,0),(0,-2.36,0),(0,-2.46,0)],[.022,.018,.002],6),'iron',bias=2.2); band(m,(0,-2.22,0),.020,'red',.014,bias=.3); band(m,(0,-2.16,0),.020,'red',.012,bias=-.4); [m.add(tube([(0,-2.18,0),(.05*q,-2.05,.03),(.08*q,-1.88,.02)],[.010,.012,.004],4),'red',bias=b) for q,b in ((1,.2),(-1,-.5))]
    m.add(tube([(0,1.33,0),(0,1.40,0)],[.030,.022],7),'bronze',bias=1.)
# ---------------------------------------------------------------- Straw cattle: plaited, heavy, a little sad
def sb_body(m):           # origin on the floor under the middle; back 1.35 high, chest towards +z
    prof=lambda z:(.40+.06*np.cos((z-.15)*2.2),.36+.05*np.cos((z+.1)*2.)); m.add(ell((0,.90,-.02),(.38,.36,.84),pw=2.5,nu=18,nv=14),'char',bias=-0.3)
    for k in range(9):    # hoops of plait round the barrel
        z=-.74+.185*k; w,h=prof(z); s=np.sqrt(max(.12,1-(abs(z)/.92)**3)); rope(m,[(w*s*np.sin(t),.90+h*s*np.cos(t),z+.03*np.sin(2*t)) for t in np.linspace(0,2*PI,17)],.088,'must' if k%3 else 'char',b=-1.5+.5*(k%2),k=17)
    rope(m,[(0,1.24,-.86),(0,1.33,-.3),(0,1.31,.3),(0,1.34,.78)],.080,'char',b=1.2); stalks(m,(0,.62,.0),.10,.30,-.02,-.20,26,seed=11,ramp='must',th=.022,sq=2.2,bias=-.5)
    m.add(ell((0,1.10,.78),(.25,.27,.24)),'char',bias=0.0); [rope(m,[(q*.10,.78,.94),(q*.17,1.05,1.0),(q*.12,1.30,.86)],.085,'must',b=-1.8) for q in (1,-1)]; m.add(tube([(0,.60,.92),(0,.82,1.03)],[.10,.14],8),'char',bias=0.6)
    [m.add(ell((q*.30,.88,-.62),(.15,.26,.24)),'must',bias=-1.9) for q in (1,-1)]; [m.add(ell((q*.29,.92,.56),(.15,.25,.22)),'must',bias=-1.9) for q in (1,-1)]; [band(m,(0,.90,z),.385,'leather',.016,sq=1.,bias=.2) for z in ()]
def sb_head(m):           # origin where the neck begins, 1.18 high and 0.92 ahead
    m.add(tube([(0,.0,-.10),(0,.02,.10),(0,.0,.26)],[.20,.19,.15],10),'char',bias=0.0); rope(m,[(.19*np.sin(t),.01+.19*np.cos(t),.04) for t in np.linspace(0,2*PI,13)],.080,'must',b=-1.7,k=11); m.add(ell((0,.0,.40),(.155,.165,.22),pw=2.4),'must',bias=-2.1); m.add(ell((0,-.075,.60),(.120,.105,.115)),'char',bias=0.9); rope(m,[(0,.15,.24),(0,.14,.44),(0,.04,.62)],.060,'char',b=1.2)
    m.add(tube([(-.075,-.13,.685),(0,-.145,.705),(.075,-.13,.685)],[.008,.010,.008],4),'leather',bias=.4); [m.add(ell((q*.050,-.055,.700),(.020,.026,.012)),'ink') for q in (1,-1)]
    for q in (1,-1):
        m.add(ell((q*.140,.050,.42),(.026,.044,.046)),'ink'); m.add(ell((q*.158,.068,.43),(.010,.012,.012)),'white',bias=.5); m.add(tube([(q*.140,.110,.35),(q*.160,.108,.43),(q*.140,.070,.50)],[.014,.020,.010],5),'char',bias=0.9)      # heavy lids
        m.add(tube([(q*.14,.10,.22),(q*.30,.06,.20),(q*.40,-.05,.21)],[.050,.066,.010],7,flat=.45),'must',bias=-2.4)
        rope(m,[(q*.09,.16,.22),(q*.26,.24,.22),(q*.40,.36,.26),(q*.42,.52,.33)],.052,'wicker',b=.6,k=9); m.add(tube([(q*.42,.50,.32),(q*.40,.60,.36)],[.030,.004],6),'wicker',bias=1.4)
    stalks(m,(0,.16,.24),.03,.13,.0,.05,11,seed=12,ramp='straw',th=.018,bias=.6)
def sb_leg(m): m.add(tube([(0,.05,0),(0,-.30,.02),(0,-.50,-.01),(0,-.72,.0)],[.120,.100,.078,.088],9),'must',bias=-2.4); [rope(m,[(.105*(1-.18*k)*np.sin(t),-.18-.24*k,.105*(1-.18*k)*np.cos(t)) for t in np.linspace(0,2*PI,9)],.034,'char',b=1.0,k=8) for k in range(3)]; stalks(m,(0,-.64,0),.07,.125,.0,-.17,13,seed=13,ramp='straw',th=.026,bias=.2); m.add(tube([(0,-.72,0),(0,-.82,.01)],[.090,.100],8),'must',bias=0.3)
def sb_tail(m): rope(m,[(0,.0,0),(0,-.10,-.10),(0,-.45,-.13)],.044,'char',b=0.7); stalks(m,(0,-.44,-.13),.03,.08,.0,-.26,12,seed=14,ramp='must',th=.016,bias=.3)
# those of the inn: dry, gold, plaited by somebody who had time
def rc_body(m):           # origin on the floor under the middle; back 1.35 high, chest towards +z
    prof=lambda z:(.40+.06*np.cos((z-.15)*2.2),.36+.05*np.cos((z+.1)*2.)); m.add(ell((0,.90,-.02),(.38,.36,.84),pw=2.5,nu=18,nv=14),'stubble',bias=-1.3)
    for k in range(9):    # hoops of plait round the barrel
        z=-.74+.185*k; w,h=prof(z); s=np.sqrt(max(.12,1-(abs(z)/.92)**3)); rope(m,[(w*s*np.sin(t),.90+h*s*np.cos(t),z+.03*np.sin(2*t)) for t in np.linspace(0,2*PI,17)],.088,'straw' if k%3 else 'wicker',b=.1+.5*(k%2),k=17)
    rope(m,[(0,1.24,-.86),(0,1.33,-.3),(0,1.31,.3),(0,1.34,.78)],.080,'stubble',b=1.1); stalks(m,(0,.62,.0),.10,.30,-.02,-.20,26,seed=11,ramp='straw',th=.022,sq=2.2,bias=-.5)
    m.add(ell((0,1.10,.78),(.25,.27,.24)),'stubble',bias=-.8); [rope(m,[(q*.10,.78,.94),(q*.17,1.05,1.0),(q*.12,1.30,.86)],.085,'straw',b=.5) for q in (1,-1)]; m.add(tube([(0,.60,.92),(0,.82,1.03)],[.10,.14],8),'stubble',bias=.1)
    [m.add(ell((q*.30,.88,-.62),(.15,.26,.24)),'straw',bias=.4) for q in (1,-1)]; [m.add(ell((q*.29,.92,.56),(.15,.25,.22)),'straw',bias=.4) for q in (1,-1)]; [band(m,(0,.90,z),.385,'leather',.016,sq=1.,bias=.2) for z in ()]
def rc_head(m):           # origin where the neck begins, 1.18 high and 0.92 ahead
    m.add(tube([(0,.0,-.10),(0,.02,.10),(0,.0,.26)],[.20,.19,.15],10),'stubble',bias=-.8); rope(m,[(.19*np.sin(t),.01+.19*np.cos(t),.04) for t in np.linspace(0,2*PI,13)],.080,'straw',b=.6,k=11); m.add(ell((0,.0,.40),(.155,.165,.22),pw=2.4),'straw',bias=.1); m.add(ell((0,-.075,.60),(.120,.105,.115)),'stubble',bias=.7); rope(m,[(0,.15,.24),(0,.14,.44),(0,.04,.62)],.060,'stubble',b=1.2)
    m.add(tube([(-.075,-.13,.685),(0,-.145,.705),(.075,-.13,.685)],[.008,.010,.008],4),'leather',bias=.4); [m.add(ell((q*.050,-.055,.700),(.020,.026,.012)),'ink') for q in (1,-1)]
    for q in (1,-1):
        m.add(ell((q*.140,.050,.42),(.026,.044,.046)),'ink'); m.add(ell((q*.158,.068,.43),(.010,.012,.012)),'white',bias=.5); m.add(tube([(q*.140,.110,.35),(q*.160,.108,.43),(q*.140,.070,.50)],[.014,.020,.010],5),'stubble',bias=.6)      # heavy lids
        m.add(tube([(q*.14,.10,.22),(q*.30,.06,.20),(q*.40,-.05,.21)],[.050,.066,.010],7,flat=.45),'straw',bias=-.3)
        rope(m,[(q*.09,.16,.22),(q*.26,.24,.22),(q*.40,.36,.26),(q*.42,.52,.33)],.052,'wicker',b=.6,k=9); m.add(tube([(q*.42,.50,.32),(q*.40,.60,.36)],[.030,.004],6),'wicker',bias=1.4)
    stalks(m,(0,.16,.24),.03,.13,.0,.05,11,seed=12,ramp='stubble',th=.018,bias=.6)
def rc_leg(m): m.add(tube([(0,.05,0),(0,-.30,.02),(0,-.50,-.01),(0,-.72,.0)],[.120,.100,.078,.088],9),'straw',bias=-.2); [rope(m,[(.105*(1-.18*k)*np.sin(t),-.18-.24*k,.105*(1-.18*k)*np.cos(t)) for t in np.linspace(0,2*PI,9)],.034,'stubble',b=.8,k=8) for k in range(3)]; stalks(m,(0,-.64,0),.07,.125,.0,-.17,13,seed=13,ramp='stubble',th=.026,bias=.2); m.add(tube([(0,-.72,0),(0,-.82,.01)],[.090,.100],8),'must',bias=.6)
def rc_tail(m): rope(m,[(0,.0,0),(0,-.10,-.10),(0,-.45,-.13)],.044,'stubble',b=.4); stalks(m,(0,-.44,-.13),.03,.08,.0,-.26,12,seed=14,ramp='straw',th=.016,bias=.3)
def rc_ribbon(m):         # sits on the head: a bow one sees from every side, and a bell that is not cracked
    m.add(tube([(.215*np.sin(t),.01+.215*np.cos(t),.10) for t in np.linspace(0,2*PI,19)],[.034]*19,6),'red',bias=.8); m.add(tube([(.218*np.sin(t),.01+.218*np.cos(t),.135) for t in np.linspace(0,2*PI,19)],[.018]*19,5),'red',bias=1.8)
    for q in (1,-1): m.add(tube([(0,.24,.10),(q*.13,.36,.08),(q*.27,.35,.06),(q*.25,.23,.08),(0,.23,.10)],[.018,.052,.060,.046,.016],7,flat=.5),'red',bias=1.0+.5*q); m.add(tube([(0,.23,.08),(q*.12,.12,-.04),(q*.20,-.04,-.10)],[.022,.034,.020],6,flat=.4),'red',bias=.4)
    m.add(ell((0,.25,.10),(.050,.045,.045)),'red',bias=1.6); m.add(tube([(0,-.20,.14),(0,-.235,.14),(0,-.30,.14),(0,-.355,.14)],[.018,.055,.075,.105],12),'gold',bias=1.2); m.add(ell((0,-.365,.14),(.028,.034,.028)),'iron',bias=1.4); m.add(tube([(.10*np.sin(t),-.350,.14+.10*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.012]*13,4),'gold',bias=2.)
# ---------------------------------------------------------------- Weathercock: beaten iron, rust-red, as tall as a man when he stretches; turns on his pin
def plate(m,P,w,ramp,b=0.): m.add(tube(P,w,6,flat=.22),ramp,bias=b)
def wc_body(m):           # origin at the foot of the pin (the top of the post); beak towards +z
    m.add(tube([(0,-.05,0),(0,.62,0)],[.032,.026],7),'iron',bias=1.); m.add(tube([(0,.40,-.75),(0,.40,.80)],[.018]*2,5),'iron',bias=1.4); m.add(slab([(-.09,0),(.09,0),(0,.22)],.02,(0,.40,.78),e=(90,0,0)),'iron',bias=1.8,flat=True); m.add(slab([(-.10,-.12),(.10,-.12),(.03,.10),(-.03,.10)],.02,(0,.40,-.80),e=(90,0,0)),'iron',bias=.8,flat=True)
    m.add(ell((0,.86,.02),(.13,.28,.34),pw=2.2,nu=14,nv=10),'rust',bias=.4); m.add(ell((0,1.00,.24),(.115,.24,.17)),'rust',bias=.9); [m.add(tube([(q*.05,.66,.04),(q*.06,.50,.02),(q*.06,.42,.05)],[.045,.026,.022],6),'gold',bias=-.8) for q in (1,-1)]; [m.add(tube([(q*.06,.42,.03),(q*(.06+.05*k),.405,.16)],[.018,.006],4),'gold',bias=-.4) for q in (1,-1) for k in (-1,0,1)]
    for i in range(9): a=-.9+.22*i; m.add(ell((.125*np.sin(a*3),.78+.055*(i%4),.10+.05*(i%3)),(.018,.018,.018),nu=6,nv=5),'iron',bias=2.)      # rivets
    for i in range(6): y=.72+.07*i; [m.add(tube([(q*.115,y,.18-.08*i*.4),(q*.140,y-.04,.02-.03*i)],[.008,.010],4),'iron',bias=.2) for q in (1,-1)]
def wc_head(m):           # origin at the throat
    m.add(tube([(0,-.05,0),(0,.12,.02),(0,.22,.05)],[.105,.085,.095],9),'rust',bias=.7); m.add(ell((0,.27,.07),(.085,.090,.110)),'rust',bias=1.); m.add(tube([(0,.265,.16),(0,.255,.26),(0,.225,.31)],[.040,.026,.003],7),'gold',bias=.2); m.add(tube([(0,.235,.15),(0,.215,.23)],[.026,.004],6),'gold',bias=-.6); [m.add(ell((q*.074,.295,.11),(.016,.022,.022)),'wheat',bias=2.2) for q in (1,-1)]; [m.add(ell((q*.086,.297,.118),(.008,.012,.012)),'ink') for q in (1,-1)]
    for i,(z,h) in enumerate(((.15,.10),(.09,.15),(.03,.17),(-.03,.13))): m.add(tube([(0,.33,z),(0,.37+h*.6,z-.01),(0,.35+h,z-.04)],[.034,.036,.005],6,flat=.5),'red',bias=-.5+.2*i)
    [m.add(ell((q*.022,.16,.17),(.020,.062,.030)),'red',bias=-.6) for q in (1,-1)]
def wc_tail(m):           # origin at the rump: five sickles, cut from sheet
    for i,(a,L) in enumerate(((78,.62),(60,.74),(40,.78),(20,.70),(0,.56))):
        t=np.radians(a); d=A([0,np.sin(t),-np.cos(t)]); n_=A([0,-np.cos(t),-np.sin(t)]); m.add(tube([d*.02,d*L*.45-n_*.10,d*L*.85-n_*.06,d*L+n_*.12],[.03,.070,.060,.008],7,flat=.22,up=(1,0,0)),'rust' if i%2 else 'iron',bias=.5+.3*(i%3))
def wc_wing(m):           # origin at the shoulder, spreads along +x: three plates; mirrored by a turn for the other side
    for i,(z,L) in enumerate(((.10,.62),(.0,.70),(-.11,.60))): m.add(tube([(0,.02,z*.4),(L*.5,.05,z),(L*.92,.0,z*1.5),(L*1.05,-.04,z*1.9)],[.05,.085,.055,.004],7,flat=.22),'rust' if i!=1 else 'iron',bias=.4+.4*i)
    m.add(ell((.02,.02,0),(.10,.07,.13)),'rust',bias=1.)
def wc_feather(m): m.add(tube([(0,0,-.22),(0,0,0),(0,0,.24),(0,0,.34)],[.016,.052,.040,.002],7,flat=.25),'iron',bias=1.8); m.add(tube([(0,.012,-.30),(0,.012,.30)],[.012,.005],5),'steel',bias=1.8)
# ---------------------------------------------------------------- the living
def jory():               # ten years old, the innkeeper: an apron that goes round twice, sleeves rolled up, a ladle in the belt
    m=Model('jory'); leg(m,'must','x','leather','leather',.084,.074,.078,bias=1.2,toe=.24); m.part='body'
    m.add(tube([(0,.88,-.01),(0,1.05,-.01),(0,1.25,0),(0,1.42,-.015),(0,1.52,-.02)],[.158,.150,.165,.176,.085],12,flat=.82),'moss','spine_02',1.2); [m.add(tube([(q*.10,1.50,.03),(q*.03,1.44,.13)],[.030,.022],6),'wax','spine_03',1.2) for q in (1,-1)]
    cloth(m,[(1.38,.110,.166,.004),(1.20,.150,.160,.004),(1.02,.176,.166,.0),(.70,.215,.200,.0),(.30,.245,.225,.01)],'wax',1.0,n=16,open_=(-112,112),tear=(0,0,.01,.0,.01),w=torso); m.add(tube([(.176*np.sin(t),1.02,.0+.170*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.020]*19,5),'wax','pelvis',.0)
    for q in (1,-1): m.add(tube([(q*.10,1.37,.16),(q*.10,1.51,.02),(q*.02,1.36,-.15)],[.014]*3,5),'wax','spine_03',.4); m.add(tube([(0,1.02,-.175),(q*.09,.95,-.21),(q*.12,.80,-.20)],[.018,.030,.010],5,flat=.5),'wax','pelvis',.4)
    [m.add(ell((x,y,z),(.030,.020,.010),nu=7,nv=5),'must','pelvis',b) for x,y,z,b in ((.07,.84,.195,1.2),(-.05,.62,.215,.6),(.02,.95,.182,.8))]
    m.add(tube([(-.19,1.06,.05),(-.215,.80,.07),(-.22,.70,.07)],[.012,.012,.014],5),'wood','pelvis',1.8); m.add(ell((-.222,.64,.075),(.050,.036,.050)),'wood','pelvis',1.4); m.add(ell((-.222,.655,.075),(.038,.022,.038)),'must','pelvis',.0)
    limb_arms(m,'wax','skin','skin',(.074,.066,.050),.4,roll='wax',skin_b=.4)
    m.part='head'; h=H0+(0,.005,.03); head(m,h,'skin',.4,(.013,.022,.142),('wicker',.2),('red',-.2),wide=1.12); m.add(ell(h+(0,.0,.0),(.140,.158,.142)),'skin','Head',.3); [m.add(ell(h+(q*.052,.006,.136),(.022,.026,.012)),'ink','Head') for q in (1,-1)]; [m.add(ell(h+(q*.058,.016,.146),(.007,.008,.004)),'white','Head',1.) for q in (1,-1)]; [m.add(ell(h+(q*.072,-.045,.118),(.028,.018,.012)),'apple','Head',1.6) for q in (1,-1)]
    m.add(ell(h+(0,.055,-.025),(.152,.125,.148)),'leafred','Head',-.8); r=RNG(1600)
    for i in range(15): a=-PI+2*PI*(i+.5)/15; f=np.cos(a); L=.085 if f>.5 else .15; m.add(tube([h+(.05*np.sin(a),.175,.02+.05*f),h+(.135*np.sin(a),.125,.135*f-.01),h+(.158*np.sin(a)+r.normal(0,.01),.125-L,.158*f-.01)],[.040,.046,.008],6),'leafred','Head',(.6,-.5,.1)[i%3]-.4)
    m.add(tube([h+(.0,.17,-.02),h+(.03,.235,-.03),h+(.07,.25,-.01)],[.020,.016,.003],5),'leafred','Head',.6); m.save()
def villager(v):          # 0 an old woman in a shawl, 1 a broad man in a cap, 2 a young woman with a basket
    m=Model('villager_'+'abc'[v]); m.part='body'
    if v==1: leg(m,'sack','x','leather','leather',.094,.084,.084,bias=-.6,toe=.23)
    else: leg(m,'sack','x','leather','leather',.070,.060,.066,bias=-.8,toe=.18)
    if v==0:
        cloth(m,[(1.42,.150,.130,-.02),(1.20,.185,.165,.0),(1.02,.180,.165,.0),(.60,.245,.230,.0),(.10,.300,.285,.0)],'plumcloth',.3,n=26,tear=(0,0,0,.01,.03),w=torso); cloth(m,[(1.52,.090,.085,-.02),(1.42,.215,.165,-.02),(1.22,.250,.205,.0),(1.04,.215,.215,.02)],'wicker',.3,n=22,tear=(0,0,.02,.07),w=lambda p:[('spine_03',1)]); [m.add(tube([(.225*np.sin(t),1.24-.02*k,.0+.195*np.cos(t)) for t in np.linspace(-2.4,2.4,17)],[.010]*17,4),'red','spine_03',.2) for k in (0,2)]
        m.add(ell((0,1.33,.165),(.040,.034,.022)),'gold','spine_03',.8); limb_arms(m,'wicker','plumcloth','skin',(.078,.066,.052),.0)
    if v==1:
        m.add(tube([(0,.88,-.01),(0,1.02,.02),(0,1.18,.03),(0,1.40,-.01),(0,1.53,-.02)],[.205,.235,.240,.228,.095],14,flat=.86),'wax','spine_02',-.6); cloth(m,[(1.46,.170,.130,-.02),(1.25,.245,.215,.015),(1.05,.245,.225,.015),(.74,.250,.235,.01)],'moss',.7,n=20,open_=(-150,150),tear=(0,0,0,.02),w=torso); [m.add(tube([(q*.075,1.46,.12),(q*.10,1.2,.225),(q*.11,.95,.215)],[.016]*3,5),'leather','spine_02',1.) for q in (1,-1)]
        m.add(tube([(.236*np.sin(t),.98,.02+.215*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.026]*19,6),'leather','pelvis',1.); limb_arms(m,'moss','moss','skin',(.092,.082,.064),.7,roll='wax')
    if v==2:
        cloth(m,[(1.36,.130,.125,-.01),(1.20,.158,.145,.0),(1.02,.150,.140,.0),(.62,.230,.215,.0),(.14,.290,.270,.0)],'leafgold',.0,n=26,tear=(0,0,0,.01,.03),w=torso); m.add(tube([(0,1.02,0),(0,1.20,0),(0,1.40,-.01),(0,1.52,-.02)],[.146,.160,.165,.075],12,flat=.84),'wax','spine_02',.9); cloth(m,[(1.34,.150,.150,.0),(1.18,.166,.158,.0),(1.02,.158,.150,.0)],'must',.8,n=18,open_=(-150,150),tear=(0,0,.01),w=torso); cloth(m,[(1.01,.156,.150,.004),(.70,.210,.200,.004),(.34,.235,.222,.01)],'wax',1.1,n=10,open_=(-52,52),tear=(0,0,.01),w=torso)
        limb_arms(m,'wax','skin','skin',(.074,.062,.048),.8,roll='wax')

    m.part='head'; h=H0+(0,-.01,.03+.015*(v==0)); head(m,h,'skin',[.0,.2,.5][v],[(.016,.030,.160),(.022,.036,.156),(.013,.022,.146)][v],[('wax',.0),('leather',.4),('leather',.2)][v],None if v==1 else ('red',-.7),wide=[1.0,1.14,1.][v])
    if v==0:
        hood(m,h+(0,.015,-.03),(.150,.172,.160),'must',bias=.6,peak=.0,open_=(.05,-.30,.62)); [m.add(tube([h+(q*.02,.125,.075),h+(q*.075,.095,.088),h+(q*.105,.030,.070)],[.020,.022,.008],5),'wax','Head',.2) for q in (1,-1)]; m.add(tube([h+(-.03,-.17,.10),h+(.0,-.20,.12),h+(.05,-.27,.11)],[.024,.030,.006],5),'must','Head',1.2)
    if v==1:
        m.add(tube([h+(0,.085,-.01),h+(0,.13,-.015),h+(0,.175,-.02),h+(0,.185,-.02)],[.142,.165,.150,.02],16),'wicker','Head',-.2); m.add(ell(h+(0,.085,.125),(.095,.016,.065)),'wicker','Head',.6); m.add(ell(h+(0,-.105,.060),(.100,.070,.082)),'leather','Head',.9); m.add(tube([h+(-.06,-.055,.125),h+(0,-.045,.148),h+(.06,-.055,.125)],[.014,.024,.014],6),'leather','Head',1.3)
    if v==2:
        m.add(ell(h+(0,.045,-.030),(.132,.130,.132)),'char','Head',.6); [m.add(tube([h+(0,.165,-.02),h+(q*.09,.120,.075),h+(q*.128,.0,.045)],[.034,.040,.012],6),'char','Head',.8+.5*q) for q in (1,-1)]; m.add(ell(h+(0,.02,-.165),(.080,.085,.070)),'char','Head',1.2); m.add(tube([h+(.136*np.sin(t),.085,-.015+.136*np.cos(t)) for t in np.linspace(-2.6,2.6,15)],[.017]*15,5),'moss','Head',1.6)
    m.save()
def basket_arm(m):        # hangs from her forearm: eggs, bread, asters
    m.add(tube([(.17*np.sin(t),.0-.20+.20*np.cos(t),0) for t in np.linspace(-1.7,1.7,13)],[.013]*13,5),'wicker',bias=1.2); [m.add(tube([(.20*np.sin(t),-.40+.05*k,.15*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.028]*17,5),'wicker',bias=.3+.6*(k%2)) for k in range(5)]; m.add(ell((0,-.40,0),(.19,.03,.14)),'wicker',bias=-.6); m.add(ell((0,-.21,0),(.18,.03,.135)),'wax',bias=.8); m.add(ell((-.06,-.17,.02),(.10,.055,.065)),'must',bias=1.2); [m.add(ell((.06+.04*k,-.17,.05-.05*k),(.030,.038,.030),nu=7,nv=6),'wax',bias=.8) for k in range(3)]
def ladle(m): m.add(tube([(0,.25,0),(0,-.30,0)],[.013,.014],5),'wood',bias=1.8); m.add(ell((0,-.35,.02),(.055,.038,.055)),'wood',bias=1.2)
if __name__=='__main__':
    jory(); [villager(v) for v in range(3)]
    P={k:v for k,v in globals().items() if k[:3] in('dv_','sb_','rc_','wc_')}; P.pop('dv_hat'); P.update(basket_arm=basket_arm,ladle=ladle)
    for n,b in P.items(): weapon(n,b)
