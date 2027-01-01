"""What a warden wears. Four skinned pieces cover the whole body, each its own region, so nothing lies under anything and nothing pokes through:
hood (head, neck, mantle; look 0 is the bare head), coat (trunk, skirt, shoulders, upper arms, thighs), gloves (forearms, hands), boots (shins, feet); and the weapon.
Number 0 is what one has who wears nothing there. Red cloth takes the player's own colour, everything 'gold' the trim of the rarity.
Tell them apart by the outline: tail of the hood, width of the shoulders, length of the coat, cuffs, tops of the boots, shape of the blade."""
import numpy as np
import kit
from kit import *
from figures import Y,H0,cloth,hood,leg,arm,weapon
A=np.array; Q=((1,'l'),(-1,'r'))
# Two bodies wear all of it: the first as it is written here, the second (files that end in w) through `woman`, which moves every point of the same parts.
# Same skeleton, same height, same reach; narrower shoulders, arms and waist, wider hips. Armour stays armour: nothing is shaped to a bust.
SECOND=False
def woman(v,bone):
    v=v.copy(); x,y,z=v[:,0].copy(),v[:,1].copy(),v[:,2].copy(); q=np.sign(x); at=lambda K: np.interp(y,[k[0] for k in K],[k[1] for k in K])
    if bone.startswith(('upperarm','lowerarm','hand')):
        k={'u':.80,'l':.82,'h':.86}[bone[0]]; v[:,1]=Y+(y-Y)*k; v[:,2]=-.062+(z+.062)*k
        if bone[0]=='u': v[:,0]=q*(np.abs(x)+.012-.10*np.clip(np.abs(x)-.24,0,.2)*(np.abs(y-Y)>.09))
    elif bone.startswith(('calf','foot','ball')):
        c=.105*q; k=at([(.0,.90),(.35,.93),(.6,.88)]); v[:,0]=c+(x-c)*k; v[:,2]=z*(k if bone[0]=='c' else .93)
    elif bone.startswith('thigh') and np.abs(x).min()>.01:
        c=.105*q; k=at([(.5,.90),(.75,1.04),(.95,1.14)]); v[:,0]=c*at([(.5,1.),(.95,1.10)])+(x-c)*k; v[:,2]=z*k
    elif bone=='Head': k=.93; v[:,0]=x*k; v[:,2]=.03+(z-.03)*k; v[:,1]=1.66+(y-1.66)*.96
    else:
        v[:,0]=x*at([(.3,1.02),(.6,1.10),(.84,1.20),(.95,1.15),(1.07,.80),(1.18,.80),(1.34,.86),(1.46,.84),(1.62,.90)]); v[:,2]=z*at([(.3,1.02),(.84,1.10),(.95,1.04),(1.07,.84),(1.34,.93),(1.62,.92)])
    return v
def Model(name):
    m=kit.Model(name+('w' if SECOND else '')); m.fit=woman if SECOND else None; return m
def plait(m,side,start,L,th=.062,out=1.,ramp='straw'):       # hair, only for the second body: out of the hood, over the shoulder, down the front
    if not SECOND: return
    P=[A(start,float)]; P+=[A([side*(.205-.045*t),1.49-L*t,(.150+.075*min(1,t*2.2))*out]) for t in np.linspace(0,1,6)]; W=lambda p:[('spine_03',1.)]
    for i in range(6):
        a,b=P[i],P[i+1]
        for h in (0,.5): c=a+(b-a)*(h+.25); r=th*(1.12-.10*i); m.add(ell(c,(r,r*.95,r*.85),(0,0,side*(28 if (2*i+int(2*h))%2 else -28))),ramp,'spine_03' if i else 'Head',[.6,-.7][int(2*h)])
    e=P[-1]; m.add(ell(e+(0,-.01,0),(th*.55,.022,th*.55)),'gold','spine_03',.6); m.add(tube([e,e+(0,-.05,.01),e+(0,-.12,.0)],[th*.45,th*.6,.004],6),ramp,'spine_03',.9)
def fringe(m):            # hair at the hairline, under the brim of an open hood; the face stays free
    if SECOND: [m.add(tube([H0+(q*.004,.128,.078),H0+(q*.060,.105,.100),H0+(q*.106,.040,.078),H0+(q*.120,-.050,.040)],[.022,.028,.020,.008],6),'straw','Head',.3) for q in (1,-1)]
    else: m.add(tube([H0+(-.112,.030,.050),H0+(-.080,.095,.085),H0+(.0,.122,.095),H0+(.080,.095,.085),H0+(.112,.030,.050)],[.010,.024,.028,.022,.010],6),'straw','Head',.0)
def ring(m,c,rx,rz,ramp,bone,th=.016,bias=1.,n=13,tilt=0.): m.add(tube([(c[0]+rx*np.sin(t),c[1]+tilt*np.cos(t),c[2]+rz*np.cos(t)) for t in np.linspace(0,2*np.pi,n)],[th]*n,5),ramp,bone,bias)
def bracelet(m,q,x,r,ramp,bone,th=.016,bias=1.,z=-.067): m.add(tube([(q*x,Y+r*np.cos(t),z+r*np.sin(t)) for t in np.linspace(0,2*np.pi,11)],[th]*11,5),ramp,bone,bias)
# ---------------------------------------------------------------------------- hood
# 'skin' and 'straw' are replaced by the skin and hair of the player (view/outfit.rs)
def person(m):            # the face one sees under an open hood
    m.add(ell(H0+(0,-.005,.0),(.112,.145,.128)),'skin','Head',.2); m.add(tube([(0,1.40,-.02),(0,1.60,.0)],[.085,.075],9),'skin','neck_01',-1.2); m.add(tube([H0+(0,.03,.120),H0+(0,-.030,.150)],[.014,.024],6),'skin','Head',1.0)
    for q in (1,-1): m.add(ell(H0+(q*.046,.012,.118),(.022,.016,.014)),'ink','Head')
    if SECOND: m.add(ell(H0+(0,-.082,.112),(.026,.010,.014)),'red','Head',-.4)
    else:                 # a short beard
        m.add(ell(H0+(0,-.142,.066),(.066,.034,.052)),'straw','Head',-.7); m.add(tube([H0+(-.112,-.055,.030),H0+(-.098,-.110,.055),H0+(-.050,-.140,.092),H0+(.050,-.140,.092),H0+(.098,-.110,.055),H0+(.112,-.055,.030)],[.008,.014,.016,.016,.014,.008],6),'straw','Head',-.3)
def face(m): m.add(ell(H0+(0,-.005,.0),(.115,.145,.125)),'black','Head',-1); m.add(tube([(0,1.40,-.02),(0,1.60,.0)],[.085,.075],9),'black','neck_01',0)
def glint(m):
    for q in (1,-1): m.add(ell(H0+(q*.042,.012,.122),(.016,.011,.012)),'gold','Head',1.4)
def mantle(m,w=1.,low=1.30,tear=(0,.05,.01,.08),bias=.1): cloth(m,[(1.62,.10,.10,-.0),(1.52,.20*w,.17,-.01),(1.42,.265*w,.205,-.02),(low,.285*w,.225,-.03)],'red',bias,w=lambda p:[('spine_03',1)],bone='spine_03',tear=tear)
PI=np.pi
def hair():               # a full head of it, in locks that start at the crown; cut at the ears, or long down the back
    r=np.random.default_rng(610); T=H0+(.022,.150,-.030); out=[]
    n=17 if SECOND else 15
    for i in range(n):
        a=-PI+2*PI*(i+.5)/n; front=np.cos(a); x,z=np.sin(a),np.cos(a)
        if front>.80: end=[(.100*x+.030,.150,.100),(.090*np.sign(x or 1)+.03*x,.108,.128)]                                             # swept off the brow, to both sides of the parting
        elif front>.30: end=[(.128*x,.105,.100*z),(.140*x,.000 if not SECOND else -.030,.085*z)]
        elif SECOND: end=[(.140*x,.080,.150*z-.010),(.150*x,-.080,.165*z-.012),(.135*x,-.240,.175*z-.030),(.110*x,-.365+.03*np.cos(3*a),.150*z-.060)]
        else: end=[(.136*x,.070,.146*z-.006),(.142*x,-.040,.150*z-.006),(.118*x,-.120+.02*np.cos(5*a),.135*z-.006)]
        k=len(end); w=[.036]+[.050]*(k-1)+[.012]; j=r.uniform(-.006,.006,3); out.append(([T]+[H0+A(e)+j for e in end],w,(.7,-.5,.2,-.9)[i%4]))
    return out
def hood_0():             # nobody has found a hood yet: the bare head, hair, the cloak round the shoulders with its hood thrown back
    m=Model('wear_hood_0'); m.part='head'; person(m); cloth(m,[(1.555,.120,.110,-.012),(1.50,.180,.155,-.01),(1.44,.215,.180,-.02),(1.40,.228,.190,-.03)],'red',.1,w=lambda p:[('spine_03',1)],bone='spine_03',tear=(0,.02,0,.03)); m.add(ell(H0+(0,.040,-.018),(.126,.128,.132)),'straw','Head',-.9)
    for q in (1,-1): m.add(ell(H0+(q*.114,-.018,.012),(.018,.032,.024)),'skin','Head',-.1)
    for P,w,b in hair(): m.add(tube(P,w,6),'straw','Head',b)
    m.add(tube([(.150*np.sin(t),1.535+.010*np.cos(t),-.030+.125*np.cos(t)) for t in np.linspace(.9,2*PI-.9,13)],[.022,.040,.052,.062,.070,.076,.078,.076,.070,.062,.052,.040,.022],7),'red','spine_03',-.2)
    plait(m,1,H0+(.118,-.10,.02),.42); m.save()
def hood_1():             # wool hood: wide and soft, a long tail that hangs down the back
    m=Model('wear_hood_1'); m.part='head'; person(m); fringe(m); plait(m,1,H0+(.150,-.13,.03),.54,.064,1.12); mantle(m,1.12,1.24,(0,.03,.0,.05)); hood(m,H0+(0,.010,-.045),(.200,.178,.200),'red',bias=.25,peak=.0,open_=(.05,-.30,.70)); E=[(np.sin(a),np.cos(a)) for a in np.linspace(-2.2,2.2,15)]
    m.add(tube([H0+(x*.166,.012+.142*y,.082+.030*y) for x,y in E],[.030+.006*(i%2) for i in range(15)],6),'leather','Head',-1.6); m.add(tube([H0+(x*.136,.010+.112*y,.116+.030*y) for x,y in E],[.010]*15,5),'bronze','Head',1.2)
    m.add(tube([H0+(-.02,.176,.03),H0+(.05,.160,-.09),H0+(.10,.115,-.17)],[.010,.013,.010],5),'gore','Head',.5); m.add(tube([H0+(-.17,.060,.02),H0+(-.10,.135,-.05),H0+(-.02,.150,-.14)],[.008,.012,.008],5),'gore','Head',.5)
    m.add(tube([H0+(.02,-.05,-.17),H0+(.07,-.05,-.30),H0+(.14,-.12,-.35),H0+(.19,-.27,-.33),H0+(.20,-.46,-.29)],[.115,.085,.064,.052,.032],8),'red','Head',-.1); m.add(ell(H0+(.20,-.51,-.29),(.052,.062,.052)),'gold','Head',.8)
    for k in range(5): a=-1.2+.6*k; m.add(tube([(.245*np.sin(a)*1.1,1.46,.20*np.cos(a)),(.30*np.sin(a)*1.1,1.28,.24*np.cos(a)-.02)],[.010,.010],4),'gore','spine_03',.8)
    m.save()
def hood_2():             # visored: a steel beak and a crest that stands up like a gable
    m=Model('wear_hood_2'); m.part='head'; face(m); plait(m,1,H0+(.150,-.15,.02),.46,.058,1.06); mantle(m,1.0,1.30); m.add(tube([H0+(0,.06,.10),H0+(0,-.04,.185),H0+(0,-.16,.12)],[.105,.095,.035],8,flat=.8),'steel','Head',-.1); m.add(slab([(-.095,.0),(.095,.0),(.080,.034),(-.080,.034)],.012,H0+(0,.012,.180)),'ink','Head')
    hood(m,H0+(0,.015,-.02),(.180,.20,.205),'red',bias=.15,peak=.06); m.add(tube([H0+(-.185,-.03,.06),H0+(-.13,.13,.12),H0+(0,.19,.15),H0+(.13,.13,.12),H0+(.185,-.03,.06)],[.026,.032,.036,.032,.026],6),'gold','Head',.6)
    for k in range(6): t=-.35+.42*k; b=H0+(0,.015+.205*np.cos(t),-.02-.21*np.sin(t)); d=A([0,np.cos(t),-np.sin(t)]); L=[.13,.20,.22,.19,.14,.09][k]; m.add(tube([b-d*.03,b+d*L*.6,b+d*L],[.034,.026,.004],5),'steel','Head',.7)
    m.add(tube([H0+(0,.23,.05),H0+(0,.24,-.08),H0+(0,.15,-.20),H0+(0,-.02,-.25)],[.03]*4,6),'gold','Head',.2)
    for q,_ in Q: m.add(ell(H0+(q*.180,.0,.035),(.022,.05,.05)),'gold','Head',.8)
    m.save()
# ---------------------------------------------------------------------------- coat: trunk, upper arms, thighs
def trunk(m,ramp,bias=.5,k=1.): m.part='body'; m.add(tube([(0,.88,-.02),(0,1.05,-.012),(0,1.22,0),(0,1.40,-.01),(0,1.52,-.02)],[.15*k,.125*k,.165*k,.185*k,.08],12,flat=.78),ramp,'spine_02',bias)
def thighs(m,ramp,r=.092,bias=.3):
    for q,S in Q: m.part='leg'+S; x=.105*q; m.add(tube([(x*.8,.95,0),(x,.78,.01),(x,.53,.0)],[r,r*.95,r*.72],9),ramp,'thigh_'+S,bias)
def sleeves(m,ramp,r=.066,bias=.5):
    for q,S in Q: m.part='arm'+S; m.add(tube([(q*.17,Y,-.05),(q*.30,Y,-.065),(q*.475,Y,-.07)],[r,r*1.05,r*.80],9),ramp,'upperarm_'+S,bias)
def belt(m,pouches=True):
    m.part='body'; m.add(ell((0,.985,-.01),(.175,.05,.145),pw=2.6),'leather','pelvis',1.4); m.add(ell((0,.985,.13),(.05,.05,.03),pw=3),'gold','pelvis',.6)
    if pouches: [m.add(box((q,.90,.135),(.042,.055,.035)),'leather','pelvis',1.8) for q in (.11,-.12)]
def coat_0():             # a quilted jack to the hips
    m=Model('wear_coat_0'); trunk(m,'linen',1.5,1.02); thighs(m,'black'); sleeves(m,'linen',.068,1.4)
    for k in range(7): a=np.radians(-75+25*k); m.add(tube([(.150*np.sin(a),.93,.118*np.cos(a)),(.128*np.sin(a),1.06,.105*np.cos(a)),(.172*np.sin(a),1.24,.138*np.cos(a)),(.180*np.sin(a),1.38,.130*np.cos(a))],[.010]*4,4),'leather','spine_02',.6)
    cloth(m,[(.98,.155,.130,-.01),(.80,.195,.165,-.01)],'linen',1.1,open_=(20,340),tear=(0,.02,.0,.03)); m.add(tube([(.16,1.46,.05),(.02,1.25,.165),(-.14,1.02,.12)],[.022]*3,6),'red','spine_03',.3); belt(m,False); m.save()
def coat_1():             # road coat: down to the ankles, a cape over the shoulders, blanket roll
    m=Model('wear_coat_1'); trunk(m,'leather',1.2,1.03); thighs(m,'black'); sleeves(m,'leather',.076,1.4)
    cloth(m,[(1.02,.150,.130,-.01),(.80,.205,.180,-.01),(.52,.255,.235,-.02),(.26,.300,.290,-.03)],'leather',1.1,n=26,open_=(24,336),tear=(0,.05,.01,.08,.02))
    for q in (1,-1): cloth(m,[(1.00,.150,.150,-.0),(.52,.262,.245,-.01),(.30,.300,.300,-.02)],'gold',.4,n=2,open_=(q*22,q*30),tear=(.02,.02))
    for q,S in Q:         # shoulder cape in two halves, so that it lifts with the arms
        m.part='arm'+S; V,F=skirt([(.055,.07,.09,0),(.02,.16,.155,0),(-.09,.205,.19,0),(-.17,.215,.20,0)],16); [V.__setitem__((3*16+i,1),V[3*16+i,1]+[0,.03][i%2]) for i in range(16)]; m.add((V+A([q*.235,Y+.055,-.05]),F),'leather','upperarm_'+S,.5)
        m.add(tube([(q*.235+.215*np.sin(t),Y-.115,-.05+.20*np.cos(t)) for t in np.linspace(0,2*np.pi,17)],[.013]*17,4),'gold','upperarm_'+S,.4)
    m.part='body'; m.add(tube([(-.27,1.13,-.215),(0,1.15,-.225),(.27,1.13,-.215)],[.075,.080,.075],10),'sack','spine_02',.0); [m.add(tube([(x,1.145+.088*np.cos(t),-.222+.088*np.sin(t)) for t in np.linspace(0,2*np.pi,11)],[.014]*11,5),'red','spine_02',.6) for x in (.15,-.15)]
    for k in range(4): m.add(ell((.03,1.36-.10*k,.150-.012*k),(.018,.018,.014)),'gold','spine_03',.9)
    belt(m); m.save()
def coat_2():             # plated: breastplate, great pauldrons, tassets, a split red skirt to the knee
    m=Model('wear_coat_2'); trunk(m,'iron',.5); thighs(m,'iron',.098,.6); sleeves(m,'iron',.070)
    m.part='body'; m.add(ell((0,1.33,.035),(.195,.165,.145),pw=2.4),'iron','spine_03',.9); m.add(slab([(-.03,1.45),(.03,1.45),(.016,1.10),(-.016,1.10)],.02,(0,0,.178)),'gold','spine_03',.8,flat=True); m.add(tube([(-.15,1.46,.06),(-.08,1.41,.15),(0,1.39,.17),(.08,1.41,.15),(.15,1.46,.06)],[.020]*5,5),'gold','spine_03',.6)
    cloth(m,[(.98,.150,.125,-.01),(.80,.195,.165,-.01),(.56,.235,.21,-.01)],'red',-.2,open_=(62,298),tear=(0,.10,.02,.16)); cloth(m,[(.98,.10,.145),(.72,.085,.19),(.46,.07,.215)],'red',1.0,n=8,open_=(-55,55),tear=(.06,.03,0,.0,.0,.03,.06,.1))
    for q,S in Q:
        for k in range(3): m.add(ell((q*(.165+.012*k),.90-.075*k,.055),(.075,.058,.105),(0,q*20,q*-10),pw=2.6),'iron',['pelvis','thigh_'+S,'thigh_'+S][k],1.3-.4*k)
        m.part='arm'+S
        for k in range(3): m.add(ell((q*(.225+.065*k),Y+.055-.036*k,-.055),(.140-.014*k,.120-.010*k,.165-.014*k),(0,0,-q*(14+13*k)),pw=2.3),'iron','upperarm_'+S,1.5-.4*k); m.add(tube([(q*(.225+.065*k)+q*.06,Y+.055-.036*k+.125*np.cos(t)-.01,-.055+.168*np.sin(t)) for t in np.linspace(-1.7,1.7,9)],[.018]*9,5),'gold' if k==0 else 'steel','upperarm_'+S,.6)
        m.add(tube([(q*.21,Y+.13,-.02),(q*.27,Y+.25,-.04),(q*.37,Y+.37,-.07)],[.062,.044,.004],6),'steel','upperarm_'+S,.9); m.add(tube([(q*.30,Y+.12,-.12),(q*.38,Y+.21,-.15),(q*.47,Y+.27,-.18)],[.045,.030,.004],6),'steel','upperarm_'+S,.4); m.part='body'
    belt(m,False); m.save()
# ---------------------------------------------------------------------------- gloves: forearm and hand
def forearms(m,ramp,r=.058,bias=.5):
    for q,S in Q: m.part='arm'+S; m.add(tube([(q*.45,Y,-.07),(q*.57,Y,-.068),(q*.745,Y,-.065)],[r*.95,r*1.12,r*.7],9),ramp,'lowerarm_'+S,bias)
def hands(m,ramp,r=.075,bias=.7):
    for q,S in Q: m.part='arm'+S; m.add(ell((q*.80,Y-.005,-.06),(r*1.15,r*.8,r)),ramp,'hand_'+S,bias)
def gloves_0():
    m=Model('wear_gloves_0'); forearms(m,'linen',.054,1.4); hands(m,'skin',.066,.1)
    for q,S in Q: [bracelet(m,q,x,.050-.004*k,'sack','lowerarm_'+S,.012,.9) for k,x in enumerate((.62,.67,.72))]
    m.save()
def gloves_1():           # wound with the rope of a hoist to the elbow, thick as a leg
    m=Model('wear_gloves_1'); forearms(m,'leather',.060); hands(m,'leather',.084,1.4)
    for q,S in Q:
        for k in range(8): bracelet(m,q,.47+.036*k,.088-.0035*k,'sack' if k%3 else 'gold','lowerarm_'+S,.024,[.9,-.2,.4][k%3])
        m.add(tube([(q*.72,Y-.07,-.02),(q*.71,Y-.17,.01),(q*.73,Y-.25,.0)],[.020,.018,.022],5),'sack','lowerarm_'+S,.6); m.add(ell((q*.80,Y+.045,-.05),(.055,.020,.050)),'gold','hand_'+S,.4)
    m.save()
def gloves_2():           # baker's gloves: two mitts quilted thick, scorched, the cuff turned back to the elbow
    m=Model('wear_gloves_2'); forearms(m,'linen',.060)
    for q,S in Q:
        m.part='arm'+S; m.add(ell((q*.805,Y-.005,-.06),(.120,.078,.098),nu=14,nv=10),'sack','hand_'+S,1.1); m.add(tube([(q*.74,Y+.0,.015),(q*.79,Y+.01,.060),(q*.85,Y+.01,.070)],[.040,.040,.018],7),'sack','hand_'+S,.7); [m.add(tube([(q*(.735+.05*k),Y+.085*np.sin(t),-.06+.104*np.cos(t)) for t in np.linspace(.25,PI-.25,9)],[.010]*9,4),'sack','hand_'+S,-1.) for k in range(4)]
        m.add(ell((q*.875,Y+.040,-.06),(.040,.034,.050)),'char','hand_'+S,1.6); m.add(tube([(q*.72,Y,-.066),(q*.64,Y,-.067),(q*.57,Y,-.068)],[.074,.094,.104],12),'sack','lowerarm_'+S,.7); m.add(tube([(q*.60,Y,-.068),(q*.52,Y,-.069),(q*.47,Y,-.070)],[.112,.122,.116],12),'red','lowerarm_'+S,.4); bracelet(m,q,.605,.116,'linen','lowerarm_'+S,.014,2.2); bracelet(m,q,.465,.118,'linen','lowerarm_'+S,.014,1.6)
        m.add(tube([(q*.48,Y-.11,-.07),(q*.47,Y-.17,-.05),(q*.50,Y-.20,-.05),(q*.52,Y-.15,-.07)],[.012]*4,4),'linen','lowerarm_'+S,1.6)
    m.save()
# ---------------------------------------------------------------------------- boots: shin and foot
def shins(m,ramp,r=.078,bias=.3):
    for q,S in Q: m.part='leg'+S; x=.105*q; m.add(tube([(x,.565,.0),(x,.38,-.02),(x,.12,-.035)],[r*.95,r*1.05,r*.64],9),ramp,'calf_'+S,bias)
def feet(m,ramp,r=.078,toe=.24,bias=.3):
    for q,S in Q: x=.105*q; m.part='leg'+S; m.add(ell((x,.055,.02),(r,.065,r*1.7),pw=2.6),ramp,'foot_'+S,bias); m.add(tube([(x,.045,.06),(x,.035,.14),(x*1.05,.02,toe)],[r*.92,r*.7,.006],7,flat=.75),ramp,'ball_'+S,bias)
def boots_0():
    m=Model('wear_boots_0'); shins(m,'black',.074,.6); feet(m,'leather',.068,.20,.8)
    for q,S in Q: [ring(m,(q*.105,y,-.02),.074,.076,'linen','calf_'+S,.010,1.6,tilt=.02*(-1)**k) for k,y in enumerate((.20,.29,.38,.46))]
    m.save()
def boots_1():            # mud boots: wide tops turned down, heavy soles, caked to the ankle
    m=Model('wear_boots_1'); shins(m,'leather',.086,1.0); feet(m,'leather',.094,.22,1.2)
    for q,S in Q:
        x=q*.105; m.add(tube([(x,.42,-.015),(x,.50,-.01),(x,.585,.0),(x,.60,.0),(x,.53,.0),(x,.49,.0)],[.090,.112,.138,.150,.160,.150],12),'leather','calf_'+S,1.7); ring(m,(x,.49,.0),.155,.155,'gold','calf_'+S,.013,.5); m.add(ell((x,.030,.035),(.108,.036,.185),pw=3),'earth','foot_'+S,.2)
        m.add(tube([(x,.20,-.03),(x,.10,-.02)],[.075,.090],9),'earth','calf_'+S,.8); m.add(tube([(x-.09*q,.33,.03),(x+.02*q,.30,.085),(x+.095*q,.33,.03)],[.016]*3,5),'gold','calf_'+S,.6)
    m.save()
def boots_2():            # greaves: winged knees, a ridge down the shin, pointed shoes
    m=Model('wear_boots_2'); shins(m,'iron',.078); feet(m,'iron',.078,.33,.6)
    for q,S in Q:
        x=q*.105; m.add(tube([(x,.52,.035),(x,.36,.04),(x,.12,-.0)],[.080,.084,.062],8),'iron','calf_'+S,1.1); m.add(tube([(x,.50,.112),(x,.34,.122),(x,.14,.058)],[.016,.020,.012],5),'gold','calf_'+S,.6)
        m.add(slab([(-.090,-.07),(0,-.14),(.090,-.07),(.075,.07),(0,.17),(-.075,.07)],.06,(x,.565,.080),bevel=.4),'steel','calf_'+S,.6,flat=True); m.add(tube([(x+q*.05,.57,.03),(x+q*.15,.62,-.02),(x+q*.21,.70,-.07)],[.050,.032,.004],6),'steel','calf_'+S,.7); m.add(tube([(x,.10,-.07),(x,.09,-.15),(x,.12,-.19)],[.018,.014,.004],5),'gold','calf_'+S,.6)
    m.save()
# ---------------------------------------------------------------------------- blades: grip at the origin, blade along +y, edge along z. Their lengths stand in view/outfit.rs too
def grip_(m,guard,pommel=.055,low=-.24): m.add(cap((0,low,0),(0,.12,0),.026,.030),'leather',bias=1.2); m.add(tube(guard,[.004]+[.040]*(len(guard)-2)+[.004],7),'gold',bias=.2); m.add(ell((0,low-.05,0),(pommel*.9,pommel,pommel*.9)),'gold',bias=.6)
def blade_0(m):           # a plain short sword, 1.20
    m.add(slab([(-.050,.14),(.050,.14),(.050,1.02),(0,1.20),(-.050,1.02)],.020,e=(0,90,0),bevel=.45),'steel',bias=.2,flat=True); grip_(m,[(0,.14,-.17),(0,.14,0),(0,.14,.17)],.04,-.20)
def blade_1(m):           # sexton's blade: a grave spade ground to an edge, 1.28: narrow neck, broad shoulders, straight foot
    m.add(cap((0,.10,0),(0,.62,0),.030,.030),'wood',bias=1.6); m.add(slab([(-.045,.50),(.045,.50),(.060,.62),(.165,.70),(.180,1.12),(.120,1.24),(0,1.28),(-.120,1.24),(-.180,1.12),(-.165,.70),(-.060,.62)],.024,e=(0,90,0),bevel=.35),'iron',bias=2.2,flat=True)
    m.add(slab([(-.150,1.14),(.150,1.14),(.115,1.235),(0,1.275),(-.115,1.235)],.027,e=(0,90,0)),'steel',bias=1.0,flat=True); m.add(slab([(-.016,.60),(.016,.60),(.012,1.05),(-.012,1.05)],.036,e=(0,90,0)),'gold',bias=.4,flat=True); grip_(m,[(0,.10,-.10),(0,.11,0),(0,.10,.10)],.05,-.30); m.add(tube([(0,-.36,-.11),(0,-.36,.11)],[.028,.028],6),'gold',bias=.6)
def blade_2(m):           # carver's sword: long and straight, a carving fork for a guard, its prongs along the blade, 1.52
    L=1.52; m.add(slab([(-.075,.17),(.075,.17),(.088,.30),(.070,L-.22),(0,L),(-.070,L-.22),(-.088,.30)],.026,e=(0,90,0),bevel=.45),'steel',bias=.8,flat=True); m.add(slab([(-.018,.2),(.018,.2),(.014,L*.6),(-.014,L*.6)],.032,e=(0,90,0)),'gold',bias=.2,flat=True)
    m.add(tube([(0,.50,-.19),(0,.34,-.205),(0,.20,-.18),(0,.14,-.09),(0,.13,0),(0,.14,.09),(0,.20,.18),(0,.34,.205),(0,.50,.19)],[.003,.022,.032,.038,.046,.038,.032,.022,.003],7),'gold',bias=.5); m.add(cap((0,-.24,0),(0,.12,0),.026,.030),'leather',bias=1.2); m.add(tube([(0,-.23,0),(0,-.26,0)],[.040,.040],8),'gold',bias=.2); m.add(ell((0,-.31,0),(.050,.065,.050)),'bone',bias=.4)
def blade_3(m):           # thorn brand: long, bowed like a bramble, barbs on its back, 1.74
    n=14; a=np.linspace(0,1,n); c=[(.10*np.sin(t*4.2)*(1-.3*t)-.02,.16+1.58*t) for t in a]; w=[.052*(1-t**3)+.004+.016*np.sin(t*9)**2 for t in a]
    for i in range(n-1): (x,y),(X,Y_)=c[i],c[i+1]; m.add(slab([(x-w[i],y),(x+w[i],y),(X+w[i+1],Y_),(X-w[i+1],Y_)],.022,e=(0,90,0),bevel=.35),'steel' if i%2 else 'iron',bias=[1.6,.6][i%2],flat=True)
    for i in (2,4,6,8,10): (x,y)=c[i]; s=1 if i%4 else -1; m.add(slab([(x+s*w[i]*.6,y-.05),(x+s*(w[i]+.155),y-.13),(x+s*w[i]*.6,y+.055)],.016,e=(0,90,0)),'steel',bias=.9,flat=True)
    m.add(tube([(0,.30,-.24),(0,.16,-.15),(0,.13,0),(0,.16,.15),(0,.30,.24)],[.004,.030,.040,.030,.004],7),'gold',bias=.2); m.add(tube([(0,.13,.10),(0,.02,.13),(0,-.10,.07)],[.018,.016,.004],5),'gold',bias=.4); m.add(cap((0,-.28,0),(0,.12,0),.026,.030),'red',bias=.2); m.add(ell((0,-.33,0),(.045,.065,.045)),'gold',bias=.8)
if __name__=='__main__':
    for SECOND in (False,True):
        for f in (hood_0,hood_1,hood_2,coat_0,coat_1,coat_2,gloves_0,gloves_1,gloves_2,boots_0,boots_1,boots_2): f()
    for i,b in enumerate((blade_0,blade_1,blade_2,blade_3)): weapon(f'blade_{i}',b)
