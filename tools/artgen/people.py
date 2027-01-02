"""Those one meets and who stay: Brother Osk, Tamsin Vane, Maud and her brother Wat, the ghost who counts spoons, the dead copyist, Penny the mule, the dog. The living are warm in colour and round in shape, so that nobody ever takes them for the dead."""
import numpy as np
from kit import *
from figures import Y,H0,A,leg,cloth,skirtw,hood,weapon
PI=np.pi; chest=lambda p:[('spine_03',1)]
torso=lambda p:skirtw(p) if p[1]<.99 else [('spine_01' if p[1]<1.15 else 'spine_03',1)]
def head(m,h,skin,b=.2,nose=(.017,.030,.150),brow=None,lips=None,wide=1.):
    m.add(ell(h+(0,-.005,0),(.116*wide,.146,.128)),skin,'Head',b); m.add(ell(h+(0,-.095,.045),(.080*wide,.055,.075)),skin,'Head',b); m.add(tube([(0,1.42,-.02),(0,1.60,.01)],[.075,.066],9),skin,'neck_01',b-1.2)
    m.add(tube([h+(0,.030,.120),h+(0,-.030,nose[2])],[nose[0]*.8,nose[1]],6),skin,'Head',b+.8)
    for q in (1,-1):
        m.add(ell(h+(q*.045,.010,.120),(.017,.017,.012)),'ink','Head'); m.add(ell(h+(q*.120*wide,-.015,-.005),(.022,.038,.028)),skin,'Head',b-.3)
        if brow: m.add(tube([h+(q*.022,.050,.128),h+(q*.050,.058,.122),h+(q*.078,.046,.104)],[.010,.013,.007],5),brow[0],'Head',brow[1])
    if lips: m.add(ell(h+(0,-.082,.116),(.030,.008,.012)),lips[0],'Head',lips[1])
def limb_arms(m,up,fo,hand,r=(.070,.062,.056),bias=0,roll=None,skin_b=.3):
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S; m.add(tube([(q*.15,Y,-.05),(q*.30,Y,-.062),(q*.47,Y,-.07)],[r[0],r[0],r[1]],9),up,'upperarm_'+S,bias); m.add(tube([(q*.45,Y,-.07),(q*.58,Y,-.068),(q*.74,Y,-.065)],[r[1],r[1]*.98,r[2]*.70],9),fo,'lowerarm_'+S,bias if fo==up else skin_b)
        if roll: m.add(tube([(q*.44,Y,-.07),(q*.50,Y,-.07)],[r[1]*1.35]*2,9),roll,'lowerarm_'+S,bias+.9)
        m.add(ell((q*.795,Y-.004,-.06),(.066,.036,.050)),hand,'hand_'+S,skin_b); m.add(tube([(q*.77,Y,-.02),(q*.81,Y-.01,.015)],[.022,.018],6),hand,'hand_'+S,skin_b+.3)
def osk():                # broad, short of breath, spectacles, a ring of white hair; little bottles all round his girdle
    m=Model('osk'); r=np.random.default_rng(700); leg(m,'leather','x','leather','leather',.075,.06,.072,bias=-.4,toe=.20); m.part='body'
    cloth(m,[(1.53,.085,.085,-.02),(1.44,.205,.145,-.035),(1.28,.225,.190,.005),(1.10,.240,.222,.030),(.98,.232,.208,.015),(.60,.262,.235,-.01),(.17,.300,.275,-.02)],'wicker',-1.5,n=28,tear=(0,.02,.01,.04,.0,.03),w=torso)
    for k in range(8): a=-2.7+.77*k; m.add(tube([(.232*np.sin(a),.97,.015+.208*np.cos(a)),(.268*np.sin(a),.60,-.01+.238*np.cos(a)),(.300*np.sin(a+.06),.22,-.02+.275*np.cos(a+.06))],[.006,.016,.020],5),'wicker','pelvis',-2.6 if k%2 else -.5,w=skirtw)
    m.add(slab([(-.085,1.40),(.085,1.40),(.115,.36),(-.115,.36)],.012,(0,0,.262),(-2,0,0)),'linen','spine_01',-.2,flat=True)
    m.add(tube([(.246*np.sin(t),1.02,.022+.218*np.cos(t)) for t in np.linspace(0,2*PI,21)],[.026]*21,6),'sack','pelvis',.8); m.add(tube([(.09,1.02,.25),(.11,.80,.27),(.10,.62,.27)],[.018,.018,.026],5),'sack','pelvis',1.)
    for i,(a,c) in enumerate(((-1.25,'glassb'),(-.85,'soul'),(.62,'red'),(1.0,'gold'),(1.4,'glassb'))): p=A([.262*np.sin(a),.93,.022+.236*np.cos(a)]); m.add(tube([p+(0,.085,0),p+(0,.045,0),p+(0,.02,0),p-(0,.05,0),p-(0,.058,0)],[.014,.016,.036,.040,.030],8),c,'pelvis',.9 if c!='soul' else -.6); m.add(ell(p+(0,.092,0),(.020,.016,.020)),'leather','pelvis',1.6)
    m.add(tube([(.17,1.47,.05),(.03,1.28,.215),(-.15,1.08,.21),(-.23,.98,.10)],[.024]*4,6),'leather','spine_03',1.3); m.add(box((-.285,.86,.03),(.070,.115,.125),(0,0,-6),bev=.25),'leather','pelvis',.9); m.add(box((-.300,.92,.03),(.066,.060,.130),(0,0,-6),bev=.25),'leather','pelvis',1.7)
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S; m.add(tube([(q*.15,Y,-.05),(q*.32,Y,-.06),(q*.47,Y,-.07)],[.088,.082,.084],9),'wicker','upperarm_'+S,-1.4); m.add(tube([(q*.45,Y,-.07),(q*.58,Y-.015,-.07),(q*.68,Y-.04,-.07)],[.084,.100,.112],9),'wicker','lowerarm_'+S,-1.6); m.add(tube([(q*.60,Y,-.066),(q*.75,Y,-.065)],[.046,.036],7),'skin','lowerarm_'+S,.1); m.add(ell((q*.795,Y,-.06),(.064,.040,.052)),'skin','hand_'+S,.3)
    m.part='head'; h=H0+(0,-.015,.045); head(m,h,'skin',.3,(.022,.036,.158),('wax',.2),wide=1.13)
    m.add(ell(h+(0,-.118,.050),(.104,.062,.080)),'skin','Head',.4)                                                             # a second chin
    for a in np.linspace(1.15,2*PI-1.15,11): m.add(ell(h+(.128*np.sin(a),.030+.012*np.sin(5*a),-.012+.122*np.cos(a)),(.046,.050,.046),nu=8,nv=6),'wax','Head',-.2+.5*(np.sin(9*a)>0))
    for q in (1,-1): m.add(ell(h+(q*.112,-.070,.040),(.022,.050,.032),nu=8,nv=6),'wax','Head',.1); m.add(tube([h+(q*.050+.036*np.sin(t),.006+.034*np.cos(t),.141) for t in np.linspace(0,2*PI,13)],[.007]*13,4),'iron','Head',2.2); m.add(tube([h+(q*.086,.010,.136),h+(q*.126,.014,.02)],[.006]*2,4),'iron','Head',1.4)
    m.add(tube([h+(-.014,.010,.146),h+(.014,.010,.146)],[.006]*2,4),'iron','Head',2.2); m.add(tube([h+(-.034,-.092,.127),h+(0,-.086,.136),h+(.034,-.092,.127)],[.006,.007,.006],4),'skin','Head',-2.2)
    m.add(tube([(.165*np.sin(t),1.505+.025*np.cos(t),-.035+.140*np.cos(t)) for t in np.linspace(.75,2*PI-.75,13)],[.030,.048,.060,.068,.074,.078,.080,.078,.074,.068,.060,.048,.030],7),'wicker','spine_03',-.9)      # the cowl lies on his shoulders
    m.save()
def osk_staff(m):         # carried over the shoulder: in the hand its -y is up
    k=Model('k'); staff(k)
    for v,n,u,b,w,f in zip(k.V,k.N,k.U,k.B,k.W,k.F): m.V.append(v*[1,-1,-1]); m.N.append(n*[1,-1,-1]); m.U.append(u); m.B.append(b); m.W.append(w); m.F.append(f+m.n)
    m.n+=k.n
def staff(m):             # a stick with a crook, a lantern in it
    m.add(tube([(0,-.42,0),(.01,-.2,.01),(-.01,.3,0),(0,.72,0),(.02,.92,.02),(.03,1.02,.10),(.03,1.00,.20),(.03,.93,.24)],[.024,.022,.022,.021,.021,.020,.018,.012],7),'wood',bias=1.5); c=A([.03,.76,.24]); m.add(tube([c+(0,.17,0),c+(0,.10,0)],[.008]*2,4),'iron',bias=1.6); m.add(tube([c+(0,.13,0),c+(0,.09,0),c+(0,.07,0)],[.015,.055,.075],8),'bronze',bias=1.8); m.add(tube([c+(0,.07,0),c+(0,-.07,0)],[.055,.055],8),'fire',bias=1.4); m.add(tube([c+(0,-.07,0),c+(0,-.10,0)],[.072,.066],8),'bronze',bias=1.4); [m.add(tube([c+(.062*np.sin(a),.07,.062*np.cos(a)),c+(.062*np.sin(a),-.07,.062*np.cos(a))],[.008]*2,4),'iron',bias=1.2) for a in np.linspace(.4,5.1,4)]
def tamsin():             # wide shoulders, bare arms, a leather apron full of burns; what is cracked hangs from her belt
    m=Model('tamsin'); r=np.random.default_rng(710); leg(m,'sack','x','leather','leather',.088,.080,.082,bias=-1.9,toe=.23)
    for q,S in ((1,'l'),(-1,'r')): m.part='leg'+S; m.add(tube([(q*.105,.50,-.012),(q*.105,.42,-.02)],[.098,.092],9),'leather','calf_'+S,1.4)
    m.part='body'; m.add(tube([(0,.90,-.02),(0,1.05,-.015),(0,1.22,0),(0,1.40,-.015),(0,1.52,-.02)],[.165,.142,.178,.200,.085],12,flat=.80),'plumcloth','spine_02',.1); m.add(ell((0,1.33,.050),(.180,.095,.110)),'plumcloth','spine_03',.3)
    m.add(tube([(0,1.31,.052),(0,1.20,.045)],[.155,.146],11,flat=.86,up=(0,0,1)),'leather','spine_03',.9)
    cloth(m,[(1.36,.120,.180,.0),(1.20,.150,.170,.0),(1.0,.172,.160,.0),(.78,.200,.185,.0),(.46,.215,.205,.01)],'leather',.8,n=12,open_=(-72,72),tear=(.03,0,.02,.0,.04,.01),w=torso)
    [m.add(ell((x,y,z),(.022,.026,.010),nu=7,nv=5),'char','spine_01' if y>1 else 'pelvis',.4) for x,y,z in ((.05,1.12,.172),(-.08,.90,.182),(.09,.70,.186),(-.03,.60,.205))]
    for q in (1,-1): m.add(tube([(q*.095,1.34,.17),(q*.115,1.49,.06),(q*.05,1.45,-.12),(-q*.10,1.10,-.14)],[.017]*4,5),'leather','spine_03',1.7)
    m.add(tube([(.182*np.sin(t),1.0,-.005+.176*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.024]*19,6),'leather','pelvis',2.); m.add(ell((0,1.0,.185),(.036,.032,.014),pw=3),'gold','pelvis',.8)
    m.add(tube([(.205,1.03,.02),(.215,.64,.05)],[.018,.020],6),'wood','pelvis',1.9); m.add(box((.205,1.06,.02),(.040,.042,.100),(0,10,0),bev=.2),'iron','pelvis',2.0)            # hammer
    for k,(a,c) in enumerate(((-1.0,'bronze'),(-1.45,'steel'),(-1.9,'gold'))): p=A([.200*np.sin(a),.90-.03*k,.19*np.cos(a)]); m.add(tube([p+(0,.09,0),p+(0,.05,0)],[.006]*2,4),'iron','pelvis',1.4); m.add(tube([p+(0,.055,0),p+(0,.03,0),p+(0,-.045,0),p+(0,-.055,0)],[.014,.034,.050,.056],9),c,'pelvis',1.2); m.add(tube([p+(.030,.0,.045),p+(.018,-.03,.052),p+(.028,-.055,.052)],[.005]*3,4),'ink','pelvis',0)
    limb_arms(m,'plumcloth','skind','skind',(.082,.074,.070),.2,roll='plumcloth',skin_b=.5)
    for q,S in ((1,'l'),(-1,'r')): m.part='arm'+S; m.add(tube([(q*.67,Y,-.066),(q*.74,Y,-.065)],[.056,.052],8),'leather','lowerarm_'+S,1.6)
    m.part='head'; h=H0+(0,-.01,.035); head(m,h,'skind',.5,(.015,.026,.150),('ink',1.),('red',-.6)); m.add(ell(h+(0,-.110,.062),(.060,.036,.056)),'skind','Head',.6)
    m.add(ell(h+(0,.055,-.030),(.136,.125,.130)),'black','Head',1.0); m.add(ell(h+(.02,.095,.055),(.118,.056,.070),(0,0,-8)),'black','Head',2.0); [m.add(tube([h+(x,.135,.075),h+(x*1.25+.02,.085,.128),h+(x*1.35+.02,.050,.128)],[.024,.022,.006],5),'black','Head',b+1.) for x,b in ((-.075,.6),(-.03,1.5),(.03,.9),(.075,1.7))]
    m.add(tube([h+(.142*np.sin(t),.062+.020*np.cos(t),-.022+.142*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.021]*19,6),'red','Head',.5); m.add(tube([h+(0,.05,-.165),h+(.05,-.03,-.21),h+(.04,-.12,-.20)],[.028,.026,.006],5,flat=.5),'red','Head',.8); m.add(ell(h+(0,.04,-.175),(.060,.058,.050)),'black','Head',1.6)
    m.add(tube([h+(-.060,-.030,.108),h+(-.045,-.062,.112)],[.008,.006],4),'leather','Head',.8); [m.add(ell(h+(q*.128,-.055,.0),(.012,.016,.012),nu=6,nv=5),'gold','Head',1.4) for q in (1,-1)]
    m.save()
# --- Penny: heavy head, long ears, everybody's things on her back. Front is +z, she stands on y=0
def pn_body(m):
    b='bark'; m.add(ell((0,1.02,-.10),(.265,.275,.56),nu=18,nv=13),b,bias=.6); m.add(ell((0,1.05,-.50),(.255,.255,.27),nu=16,nv=11),b,bias=.7); m.add(ell((0,1.02,.32),(.235,.265,.25),nu=16,nv=11),b,bias=.6); m.add(ell((0,.86,-.08),(.225,.16,.46),nu=14,nv=9),'sack',bias=-.6)
    m.add(ell((0,1.20,-.12),(.285,.13,.36),pw=2.8,nu=16,nv=9),'red',bias=.3); [m.add(tube([(.285*np.sin(t),1.13+.20*np.cos(t),z) for t in np.linspace(-1.5,1.5,11)],[.014]*11,5),'gold',bias=.6) for z in (.21,-.45)]
    for q in (1,-1): m.add(box((q*.385,1.00,-.12),(.115,.185,.25),(0,0,q*5),bev=.25),'wicker',bias=-.8); m.add(box((q*.392,1.17,-.12),(.125,.035,.262),(0,0,q*5),bev=.3),'leather',bias=1.2); [m.add(tube([(q*.505,1.18,z),(q*.505,.90,z)],[.016]*2,5),'leather',bias=1.8) for z in (-.24,.0)]
    m.add(tube([(-.33,1.42,-.10),(.33,1.42,-.10)],[.105,.105],10),'linen',bias=.7); [m.add(tube([(x,1.42+.112*np.cos(t),-.10+.112*np.sin(t)) for t in np.linspace(0,2*PI,13)],[.014]*13,5),'leather',bias=1.4) for x in (-.18,.18)]; m.add(tube([(.12,1.52,-.02),(.34,1.62,-.30)],[.020,.018],5),'wood',bias=1.6); m.add(ell((-.22,1.50,-.34),(.105,.085,.095)),'bronze',bias=1.3); m.add(tube([(-.22,1.58,-.34),(-.22,1.64,-.34)],[.03,.012],6),'bronze',bias=1.8)
    m.add(tube([(.285*np.sin(t),1.02-.275*np.cos(t),.02) for t in np.linspace(-1.9,1.9,13)],[.020]*13,5),'leather',bias=1.4)
def pn_head(m):           # turns at the withers (origin)
    b='bark'; m.add(tube([(0,-.10,-.08),(0,.10,.10),(0,.33,.26),(0,.46,.34)],[.205,.165,.125,.115],11),b,bias=.6); m.add(tube([(0,.50,.30),(0,.45,.46),(0,.33,.62),(0,.25,.72)],[.115,.112,.082,.078],11),b,bias=.7); m.add(ell((0,.250,.735),(.094,.086,.084)),'sack',bias=.8)
    for q in (1,-1):
        m.add(tube([(q*.055,.56,.30),(q*.115,.74,.26),(q*.130,.92,.24),(q*.125,1.0,.25)],[.030,.050,.036,.005],7,flat=.55),b,bias=.9); m.add(tube([(q*.065,.62,.315),(q*.115,.74,.30),(q*.128,.88,.275)],[.012,.026,.008],5,flat=.4),'sack',bias=.3); m.add(ell((q*.080,.515,.462),(.040,.044,.046)),'sack',bias=.9); m.add(ell((q*.088,.535,.482),(.027,.030,.030)),'ink'); m.add(ell((q*.082,.560,.496),(.010,.009,.009),nu=6,nv=5),'white'); m.add(tube([(q*.085,.515,.43),(q*.112,.505,.47)],[.012,.012],4),b,bias=-.8); m.add(ell((q*.040,.235,.806),(.014,.020,.012)),'ink')
        m.add(tube([(q*.108,.52,.36),(q*.108,.40,.46),(q*.092,.28,.62)],[.010]*3,5),'red',bias=.2)
    m.add(tube([(.092*np.sin(t),.305+.082*np.cos(t),.645+.02*np.cos(t)) for t in np.linspace(0,2*PI,13)],[.012]*13,5),'red',bias=.4); [m.add(tube([(0,.10+.075*i,-.06+.065*i),(.02*(-1)**i,.20+.075*i,-.10+.062*i)],[.034,.012],5,flat=.5),'char',bias=[.2,1.,.5][i%3]) for i in range(7)]; m.add(tube([(0,.60,.34),(.02,.60,.42),(-.01,.53,.49)],[.040,.034,.008],5),'char',bias=.9)
    m.add(tube([(.19*np.sin(t),.0-.13*np.cos(t),.06+.10*np.cos(t)) for t in np.linspace(-1.6,1.6,9)],[.012]*9,5),'leather',bias=1.6); m.add(tube([(0,-.12,.18),(0,-.16,.19),(0,-.21,.19)],[.016,.042,.055],9),'gold',bias=1.2)
def pn_leg(m,back=False):  # hangs from the hip (origin), 0.86 long
    b='bark'; m.add(tube([(0,.04,0),(0,-.20,.02 if not back else .05),(0,-.42,-.01 if not back else -.06)],[.115,.088,.056],9),b,bias=.4); m.add(tube([(0,-.42,-.01 if not back else -.06),(0,-.62,-.01),(0,-.77,0)],[.055,.040,.042],8),b,bias=.2); m.add(tube([(0,-.76,0),(0,-.86,.02)],[.050,.066],9),'char',bias=1.2)
def pn_tail(m): m.add(tube([(0,0,0),(0,-.12,-.07),(0,-.34,-.08)],[.028,.024,.026],6),'bark',bias=.4); m.add(tube([(0,-.32,-.08),(0,-.48,-.07),(0,-.66,-.05)],[.032,.052,.008],7),'char',bias=.6)
# --- the dog: thin, wire-haired, one ear up and one down
def dg_body(m):
    r=np.random.default_rng(730); b='wicker'; q0=-1.5; m.add(ell((0,.385,.13),(.110,.130,.150)),b,bias=q0); m.add(tube([(0,.40,.10),(0,.40,-.08),(0,.41,-.22)],[.118,.092,.098],10),b,bias=q0); m.add(ell((0,.34,.19),(.070,.095,.090)),'sack',bias=-.2); m.add(ell((.02,.455,-.10),(.080,.055,.12)),'char',bias=1.2)
    for i in range(34): a=r.uniform(-1.9,1.9); z=r.uniform(-.26,.20); P=A([.108*np.sin(a),.40+.108*np.cos(a),z]); m.add(tube([P,P+(.030*np.sin(a),.022*np.cos(a)-.012,-.05)],[.022,.003],4),b,bias=q0+r.choice((-.7,.3,1.1)))
def dg_head(m):           # turns at the neck (origin at .47 up, .20 forward)
    b='wicker'; q0=-1.4; m.add(tube([(0,-.09,-.06),(0,.0,.01),(0,.07,.05)],[.088,.080,.074],9),b,bias=q0); m.add(ell((0,.105,.085),(.092,.080,.092)),b,bias=q0+.2); m.add(tube([(0,.085,.13),(0,.068,.20),(0,.064,.245)],[.062,.050,.042],9),'sack',bias=-.1); m.add(ell((0,.090,.272),(.026,.020,.018)),'ink'); m.add(ell((.034,.13,.10),(.056,.052,.064)),'char',bias=1.1)
    for q in (1,-1):
        m.add(ell((q*.042,.128,.160),(.015,.016,.010)),'ink'); m.add(ell((q*.046,.136,.168),(.005,.005,.004),nu=6,nv=5),'white'); m.add(tube([(q*.022,.160,.150),(q*.055,.168,.150)],[.014,.010],5),'sack',bias=.5); [m.add(tube([(q*.030,.05,.22-.03*k),(q*(.045+.01*k),.005,.215-.03*k)],[.017,.003],4),'sack',bias=.4) for k in range(3)]
    m.add(tube([(.062,.155,.06),(.092,.205,.06),(.120,.215,.085),(.135,.180,.11)],[.036,.036,.028,.005],7,flat=.5),'char',bias=1.4); m.add(tube([(-.066,.150,.06),(-.108,.150,.075),(-.128,.085,.09),(-.122,.035,.095)],[.034,.036,.032,.006],7,flat=.5),b,bias=q0-.5); m.add(tube([(0,.035,.262),(.012,-.005,.268)],[.016,.012],5),'red',bias=.9)
def dg_leg(m): m.add(tube([(0,.03,0),(0,-.12,.012),(0,-.20,-.015)],[.054,.040,.028],7),'wicker',bias=-1.5); m.add(tube([(0,-.20,-.015),(0,-.31,0),(0,-.34,.025)],[.027,.022,.026],6),'sack',bias=-.6); m.add(ell((0,-.345,.022),(.025,.015,.036)),'sack',bias=-.2)
def dg_tail(m): m.add(tube([(0,0,0),(0,.07,-.10),(0,.17,-.15),(0,.25,-.13)],[.026,.026,.034,.004],6),'wicker',bias=-1.3); [m.add(tube([(0,.07+.05*i,-.11-.015*i),(0,.03+.05*i,-.15-.02*i)],[.014,.003],4),'sack',bias=.3) for i in range(4)]
def maud():                # round, quick, wax up to the elbows; unlit candles on a string round her neck, one lit in her hand for her brother
    m=Model('maud'); leg(m,'plumcloth','x','leather','leather',.075,.060,.070,bias=-.6,toe=.18); m.part='body'
    cloth(m,[(1.52,.085,.085,-.02),(1.43,.200,.140,-.035),(1.27,.215,.205,.02),(1.10,.180,.165,.0),(1.00,.215,.200,-.01),(.62,.285,.265,-.02),(.17,.335,.315,-.03)],'heather',-.2,n=28,tear=(0,.02,.01,.03),w=torso)
    for k in range(9): a=-2.7+.68*k; m.add(tube([(.215*np.sin(a),.98,-.01+.200*np.cos(a)),(.290*np.sin(a),.60,-.02+.268*np.cos(a)),(.336*np.sin(a),.22,-.03+.315*np.cos(a))],[.006,.018,.022],5),'heather','pelvis',-1.4 if k%2 else .8,w=skirtw)
    cloth(m,[(1.30,.13,.222,.01),(1.12,.155,.185,.0),(1.0,.175,.212,-.01),(.62,.215,.280,-.02),(.38,.230,.305,-.02)],'linen',2.0,n=12,open_=(-62,62),tear=(.02,0,.01,.0,.03),w=torso)
    [m.add(tube([(x,y,z),(x*1.05,y-.07,z+.012),(x*1.02,y-.13,z+.014)],[.012,.016,.022],5),'wax','pelvis',.6,w=skirtw) for x,y,z in ((.06,.90,.235),(-.08,.80,.252),(.11,.66,.268),(-.02,.60,.276))]
    m.add(tube([(.205*np.sin(t),1.04,-.005+.190*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.022]*19,6),'red','pelvis',.2)
    S=[(-.16,1.47,.03),(-.13,1.33,.17),(-.05,1.24,.225),(.05,1.24,.225),(.13,1.33,.17),(.16,1.47,.03)]; m.add(tube(S,[.010]*6,4),'leather','spine_03',1.6)
    for x,y,z,L,c in ((-.145,1.36,.150,.14,'wax'),(-.095,1.285,.205,.18,'red'),(-.035,1.245,.232,.13,'wax'),(.030,1.245,.232,.17,'gold'),(.092,1.285,.206,.12,'wax'),(.145,1.36,.150,.16,'red')): m.add(tube([(x,y,z),(x,y-.03,z+.008),(x,y-L,z+.012)],[.004,.018,.022],6),c,'spine_03',.5)
    limb_arms(m,'heather','skin','skin',(.074,.066,.058),-.1,roll='linen',skin_b=.3)
    m.part='head'; h=H0+(0,-.03,.04); head(m,h,'skin',.3,(.015,.027,.148),('leather',.6),('red',.1),wide=1.10); [m.add(ell(h+(q*.066,-.040,.096),(.030,.024,.020)),'skin','Head',1.2) for q in (1,-1)]
    m.add(ell(h+(0,.055,-.030),(.142,.122,.134)),'red','Head',-.5); m.add(tube([h+(.140*np.sin(t),.060+.015*np.cos(t),-.020+.146*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.020]*19,6),'red','Head',.5); m.add(tube([h+(.02,.04,-.155),h+(.07,-.05,-.20),h+(.05,-.17,-.19)],[.036,.040,.006],6,flat=.5),'red','Head',.2); [m.add(tube([h+(x,.080,.108),h+(x*1.35,.030,.120),h+(x*1.7,-.02,.095)],[.016,.018,.005],5),'straw','Head',-1.) for x in (-.060,.045,.070)]; m.add(ell(h+(-.045,-.045,.128),(.012,.010,.006)),'wax','Head',1.)
    m.save()
def maud_hand(m):
    k=Model('k'); maud_light(k)
    for v,n,u,b,w,f in zip(k.V,k.N,k.U,k.B,k.W,k.F): m.V.append(v*[1,-1,-1]); m.N.append(n*[1,-1,-1]); m.U.append(u); m.B.append(b); m.W.append(w); m.F.append(f+m.n)
    m.n+=k.n
def maud_light(m): m.add(tube([(0,.05,0),(0,.02,0)],[.075,.085],10),'bronze',bias=1.4); m.add(tube([(0,.04,0),(0,.22,0)],[.034,.030],8),'wax',bias=.6); m.add(tube([(0,.23,0),(.004,.29,0),(0,.37,0)],[.012,.030,.002],7),'fire',bias=2.4); m.add(tube([(.07,.03,0),(.12,.06,0),(.09,.0,0)],[.012]*3,5),'bronze',bias=1.8)
def grey_cloak():          # one never sees more: a cloak to the ground, a hat with a brim, a hand, a lantern. Taller than anybody
    m=Model('grey_cloak'); m.part='body'; r=np.random.default_rng(720); leg(m,'black','x','leather','leather',.06,.05,.06,bias=-.4)
    R=[(1.56,.10,.10,-.02),(1.47,.235,.165,-.04),(1.25,.265,.215,-.02),(1.0,.255,.225,-.01),(.55,.275,.255,-.02),(.10,.330,.310,-.05)]; cloth(m,R,'dust',-2.2,n=30,tear=(0,.05,.01,.09,.02,.06),w=torso)
    for k in range(12): a=-2.9+.52*k; m.add(tube([(1.01*w_*np.sin(a),y,z_+1.01*d_*np.cos(a)) for y,w_,d_,z_ in R[1:]],[.010,.014,.014,.018,.024],5),'dust','spine_01',(-3.4,-1.2,-2.8)[k%3],w=torso)
    cloth(m,[(1.60,.12,.12,-.01),(1.50,.27,.20,-.03),(1.30,.315,.255,-.03),(1.16,.325,.268,-.04)],'dust',-1.2,n=24,tear=(0,.05,.0,.03,.08),w=chest,bone='spine_03'); m.add(tube([(.05,1.50,.165),(.0,1.46,.20),(-.05,1.50,.165)],[.020,.026,.020],6),'steel','spine_03',.6)
    for q,S in ((1,'l'),(-1,'r')): m.part='arm'+S; m.add(tube([(q*.15,Y,-.05),(q*.32,Y,-.06),(q*.47,Y,-.07)],[.090,.080,.082],9),'dust','upperarm_'+S,-1.8); m.add(tube([(q*.45,Y,-.07),(q*.60,Y-.02,-.07),(q*.70,Y-.05,-.07)],[.082,.105,.118],9),'dust','lowerarm_'+S,-1.6); m.add(ell((q*.795,Y,-.06),(.064,.040,.050)),'leather','hand_'+S,-.4); m.add(tube([(q*.64,Y,-.066),(q*.75,Y,-.065)],[.046,.044],7),'leather','lowerarm_'+S,-.8)
    m.part='head'; h=H0+(0,.0,.03); m.add(ell(h+(0,-.01,-.005),(.112,.145,.122)),'black','Head',-1.); m.add(tube([h+(0,-.10,.02),h+(0,-.19,.03),h+(0,-.26,.0)],[.125,.150,.13],10),'dust','Head',-1.6); [m.add(ell(h+(q*.040,.008,.118),(.012,.008,.008)),'dust','Head',2.6) for q in (1,-1)]
    hood(m,h+(0,.03,-.03),(.205,.225,.225),'dust',bias=-1.7,peak=.02,open_=(.12,-.30,.58)); m.add(tube([h+(.172*np.sin(a),.02+.185*np.cos(a),.125+.03*np.cos(a)) for a in np.linspace(-2.3,2.3,15)],[.034]*15,6),'dust','Head',-1.0)
    m.add(tube([h+(0,.10,-.20),h+(.03,-.02,-.30),h+(.08,-.22,-.30),h+(.09,-.44,-.26)],[.10,.085,.060,.012],8),'dust','Head',-2.2)           # the hood ends in a long tail
    for k in range(5): a=-1.3+.65*k; p=A([.285*np.sin(a),1.17,-.02+.255*np.cos(a)]); m.add(tube([p,p-(0,.07,0),p-(0,.10,-.02),p-(0,.085,-.045),p-(0,.06,-.05)],[.010,.009,.010,.009,.004],5),'steel','spine_03',-.6)          # hooks along the cape, and nothing hangs on them
    m.save()
def grey_lamp(m): m.add(tube([(0,.0,0),(0,-.10,0)],[.010]*2,4),'iron',bias=1.6); c=A([0,-.24,0]); m.add(tube([c+(0,.15,0),c+(0,.10,0)],[.02,.085],8),'steel',bias=-.8); m.add(tube([c+(0,.10,0),c+(0,-.09,0)],[.062,.062],8),'ice',bias=.6); m.add(tube([c+(0,-.09,0),c+(0,-.12,0)],[.082,.075],8),'steel',bias=-1.); [m.add(tube([c+(.070*np.sin(a),.10,.070*np.cos(a)),c+(.070*np.sin(a),-.09,.070*np.cos(a))],[.009]*2,4),'iron',bias=1.2) for a in np.linspace(.4,5.1,4)]
# --- three who are dead and have stayed. Each of them is told apart by his outline alone: a yoke of candles, a fan of spoons, somebody on his knees
def wat():                 # Maud's brother, long and bent. Across his shoulders the rod on which a chandler lets his candles harden, and a cap of what has run down on him; his thumbs are bandaged
    m=Model('wat'); r=np.random.default_rng(740); leg(m,'bark','x','leather','leather',.058,.050,.066,bias=-.2,toe=.22); m.part='body'
    cloth(m,[(1.53,.080,.080,-.02),(1.43,.190,.130,-.045),(1.26,.180,.150,-.02),(1.06,.160,.145,-.01),(.97,.172,.155,-.01),(.62,.215,.195,-.02),(.30,.245,.225,-.03)],'bone',-1.5,n=24,tear=(0,.07,.02,.13,.05,.0,.09),w=torso)
    for k in range(7): a=-2.6+.86*k; m.add(tube([(.168*np.sin(a),.95,-.01+.150*np.cos(a)),(.220*np.sin(a),.60,-.02+.198*np.cos(a)),(.246*np.sin(a),.36,-.03+.226*np.cos(a))],[.006,.014,.016],5),'bone','pelvis',-2.8 if k%2 else -.6,w=skirtw)
    cloth(m,[(1.27,.100,.168,-.01),(1.06,.135,.160,-.0),(.94,.150,.172,-.0),(.60,.190,.212,-.01),(.44,.200,.222,-.01)],'leather',.3,n=10,open_=(-64,64),tear=(.02,0,.03,.0,.05),w=torso)
    [m.add(tube([(x,y,z),(x*1.04,y-.5*L,z+.012),(x*1.06,y-L,z+.018)],[.012,.016,.020],5),'wax','pelvis' if y<.98 else 'spine_01',.2,w=torso) for x,y,z,L in ((.07,.92,.185,.16),(-.05,.84,.190,.22),(.01,1.16,.165,.15),(-.10,1.10,.140,.12),(.12,.72,.200,.12))]      # tallow that has run down his apron
    m.add(tube([(.170*np.sin(t),.985,-.008+.158*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.020]*17,5),'sack','pelvis',.4); m.add(tube([(.06,.98,.16),(.08,.80,.19),(.07,.66,.20)],[.014,.014,.018],5),'sack','pelvis',.8)
    limb_arms(m,'bone','bone','shell',(.060,.052,.046),-1.3,skin_b=-.7)
    for q,S in ((1,'l'),(-1,'r')): m.part='arm'+S; m.add(tube([(q*.60,Y,-.066),(q*.71,Y-.01,-.066)],[.058,.074],8),'bone','lowerarm_'+S,-.5); m.add(tube([(q*.775,Y,-.015),(q*.815,Y+.004,.018),(q*.840,Y+.004,.030)],[.030,.034,.026],6),'wax','hand_'+S,.9)            # the thumbs: as thick as two
    m.part='body'; R=lambda x:A([x,1.545-.030*abs(x)**1.5+.02*x,-.085])                                    # the rod, and what hangs from it: no two dipped equally often
    m.add(tube([R(x) for x in (-.66,-.33,0,.33,.66)],[.018,.021,.022,.021,.017],6),'wood','spine_03',1.6); m.add(tube([R(-.10)+(0,.02,.01),R(-.02)+(0,-.05,.05),R(.07)+(0,.02,.01)],[.016]*3,5),'sack','spine_03',.9)
    for x,L,w in ((-.63,.25,.022),(-.55,.34,.027),(-.46,.30,.030),(-.375,.20,.020),(.33,.31,.026),(.42,.24,.030),(.505,.35,.027),(.60,.22,.022)): p=R(x); d=A([.02*np.sin(x*40),-.90,.40]); m.add(tube([p-d*.022,p+d*.05],[.006]*2,4),'sack','spine_03',.9); m.add(tube([p+d*.045,p+d*.075,p+d*(.05+L*.6),p+d*(.05+L)],[.006,w*.72,w,w*.80],6),'wax','spine_03',-.3 if int(abs(x)*100)%2 else .5)
    m.part='head'; h=H0+(0,-.020,.085); head(m,h,'shell',-.7,(.015,.027,.160),('straw',-2.2),('shell',-2.6),wide=.90); m.add(ell(h+(0,-.128,.040),(.050,.046,.056)),'shell','Head',-1.1); [m.add(ell(h+(q*.066,-.060,.086),(.026,.044,.024)),'shell','Head',-2.5) for q in (1,-1)]
    m.add(ell(h+(0,.050,-.040),(.120,.112,.122)),'straw','Head',-2.4); [m.add(tube([h+(q*.088,.070,.03+.02*k-.05*k),h+(q*(.124+.006*k),-.03,.01-.035*k),h+(q*(.118+.010*k),-.13-.035*(k%2),-.005-.035*k)],[.030,.030,.006],5,flat=.6),'straw','Head',(-1.6,-2.8,-2.1)[k]) for q in (1,-1) for k in range(3)]; [m.add(tube([h+(x,.120,.060),h+(x*1.3,.070,.120),h+(x*1.5,.028,.124)],[.022,.020,.005],5),'straw','Head',-1.5) for x in (-.050,.008,.055)]
    m.add(ell(h+(.005,.140,-.015),(.108,.042,.104),(0,0,4),nu=12,nv=6),'wax','Head',.3); [m.add(tube([h+(x,.150,z),h+(x*1.18,.095,z*1.22),h+(x*1.22,.095-L,z*1.25)],[.026,.022,.012],5),'wax','Head',.6) for x,z,L in ((-.070,.062,.05),(.030,.086,.02),(.095,.020,.08),(-.098,-.020,.07))]
    for x,z,H,lit in ((-.040,.010,.10,1),(.040,-.030,.15,1),(.012,.050,.055,0)):
        p=h+(x,.165,z); m.add(tube([p,p+(.004,H*.5,0),p+(0,H,0)],[.027,.021,.022],6),'wax','Head',.8)
        if lit: m.add(tube([p+(0,H+.005,0),p+(.004,H+.055,0),p+(0,H+.125,0)],[.010,.026,.002],6),'fire','Head',2.4)
    cowl_(m,'bone',-.7); m.save()
def cowl_(m,ramp,b,w=.155): m.add(tube([(w*np.sin(t),1.500+.022*np.cos(t),-.035+.128*np.cos(t)) for t in np.linspace(.75,2*PI-.75,11)],[.022,.038,.048,.056,.062,.064,.062,.056,.048,.038,.022],6),ramp,'spine_03',b)
def wat_light(m):          # (this, the spoons and the quill are held upright, however the hand turns: figure.rs). It has burnt down to his fingers more than once
    m.add(tube([(0,-.07,0),(0,.02,0),(0,.20,0)],[.030,.040,.034],7),'wax',bias=.6); m.add(ell((0,.035,0),(.066,.022,.060),nu=9,nv=4),'wax',bias=-.3); [m.add(tube([(x,.17,z),(x*1.2,.11,z*1.2),(x*1.2,.11-L,z*1.2)],[.010,.014,.016],5),'wax',bias=1.1) for x,z,L in ((.030,.016,.06),(-.022,.026,.09),(-.016,-.030,.05))]; m.add(tube([(0,.205,0),(.004,.265,0),(0,.36,0)],[.012,.032,.002],7),'fire',bias=2.4)
def spoon_(m,p,d,L,ramp,bias,bone=None,w=.024): p,d=A(p,float),A(d,float)/np.linalg.norm(d); k=dict(bone=bone) if bone else {}; m.add(tube([p,p+d*L*.66],[.007,.006],4),ramp,bias=bias,**k); m.add(ell(p+d*L*.82,(w,L*.19,w*.55),(0,0,-np.degrees(np.arctan2(d[0],d[1]))),nu=7,nv=5),ramp,bias=bias+.6,**k)
def ghost():               # he laid for forty-eight. What is left of him ends at the girdle: below it there is only habit, and less of that the further down (three pieces, the lower two half drawn: figure.rs)
    TEAR=lambda k,n:[(0,.05,.01,.09,.03)[i%5]*k for i in range(n)]; m=Model('ghost'); m.part='body'
    cloth(m,[(1.53,.085,.085,-.01),(1.44,.205,.140,-.045),(1.28,.205,.175,-.02),(1.10,.180,.165,-.0),(.98,.172,.158,.0),(.80,.190,.180,-.01)],'bone',-1.1,n=24,tear=TEAR(.4,24),w=torso); cowl_(m,'bone',-.2,.165)
    m.add(tube([(.180*np.sin(t),1.0+.01*np.cos(2*t),.0+.168*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.022]*19,6),'sack','pelvis',-.6)
    for k,a in enumerate(np.linspace(-2.4,2.4,11)): L=.19+.05*(k%3); m.add(tube([(.196*np.sin(a),.985,.182*np.cos(a)),(.206*np.sin(a),.985-L*.6,.192*np.cos(a))],[.006]*2,4),('wood','steel','bronze')[k%3],'pelvis',1.4); m.add(ell((.212*np.sin(a),.985-L*.82,.198*np.cos(a)),(.022,L*.20,.022),nu=7,nv=5),('wood','steel','bronze')[k%3],'pelvis',1.8)       # those he has found hang at his girdle
    limb_arms(m,'bone','drown','drown',(.066,.056,.044),-1.0,skin_b=.4)
    for q,S in ((1,'l'),(-1,'r')): m.part='arm'+S; m.add(tube([(q*.45,Y,-.07),(q*.56,Y-.012,-.07),(q*.645,Y-.045,-.07)],[.070,.092,.112],9),'bone','lowerarm_'+S,-.9); [m.add(tube([(q*.83,Y,-.06+z),(q*(.90+l),Y-.004,-.06+z*1.3)],[.014,.009],5),'drown','hand_'+S,.8) for z,l in ((-.034,.0),(-.010,.02),(.014,.01),(.036,-.02))]
    m.part='armr'; m.add(tube([(-.83,Y+.005,-.03),(-.96,Y+.012,-.020)],[.015,.009],5),'drown','hand_r',1.4)                                                            # the finger he counts with
    m.part='head'; h=H0+(0,-.005,.040); head(m,h,'drown',.3,(.016,.027,.168),('dust',1.4),wide=.94); m.add(ell(h+(0,-.118,.052),(.062,.046,.062)),'drown','Head',.2); m.add(ell(h+(0,.040,-.020),(.114,.118,.120)),'drown','Head',.9)       # a long lip, a bald head that shines
    for a in np.linspace(1.05,2*PI-1.05,13): m.add(ell(h+(.122*np.sin(a),.018+.012*np.sin(5*a),-.018+.126*np.cos(a)),(.036,.040,.036),nu=7,nv=5),'dust','Head',.0+.7*(np.sin(9*a)>0))
    [m.add(ell(h+(q*.122,-.012,.0),(.024,.052,.036)),'drown','Head',.9) for q in (1,-1)]; m.save()
    for name,R,tear in (('ghost_mid',[(.84,.186,.176,-.01),(.66,.205,.195,-.03),(.50,.205,.195,-.06)],1.),('ghost_low',[(.56,.204,.194,-.05),(.36,.180,.170,-.11),(.14,.120,.110,-.19)],2.4)):
        m=Model(name); m.part='body'; cloth(m,R,'bone',-1.1,n=20,tear=TEAR(tear,20),w=lambda p:[('pelvis',1)]); [m.add(tube([(1.01*w*np.sin(a),y,z+1.01*d*np.cos(a)) for y,w,d,z in R],[.008,.014,.012],5),'bone','pelvis',-2.4 if k%2 else -.2) for k,a in enumerate(np.linspace(-2.8,2.3,8))]; m.save()
def ghost_fan(m): m.add(ell((0,.0,0),(.040,.034,.034),nu=8,nv=5),'drown',bias=.6); [spoon_(m,(.012*i,.0,.004*(i%2)),(np.sin(.26*i),np.cos(.26*i),.06*(i%2)),.40+.02*(i%2),('wood','steel','wood','ice','steel','wood')[j],1.7,w=.034) for j,i in enumerate((-2.5,-1.5,-.5,.5,1.5,2.5))]
def dead_monk():           # thirty years a copyist. He is on his knees and has been for some time; what he wrote lies round him. He has no legs: under that habit nobody will ever look (figure.rs lets him down)
    m=Model('dead_monk'); r=np.random.default_rng(750); m.part='body'; b=-2.0; kn=lambda p:[('pelvis',1)] if p[1]<1.0 else [('spine_01' if p[1]<1.16 else 'spine_03',1)]
    cloth(m,[(1.53,.085,.085,-.02),(1.43,.200,.140,-.045),(1.26,.195,.160,-.02),(1.08,.180,.165,-.01),(.97,.200,.190,-.02),(.74,.250,.270,-.05),(.56,.300,.370,-.10),(.475,.350,.440,-.13)],'bone',b,n=26,tear=(0,.012,0,.016,.004),w=kn)
    for k in range(9): a=-2.75+.69*k; m.add(tube([(.196*np.sin(a),.96,-.02+.188*np.cos(a)),(.254*np.sin(a),.74,-.05+.274*np.cos(a)),(.352*np.sin(a),.485,-.13+.442*np.cos(a))],[.006,.018,.026],5),'bone','pelvis',b-1.2 if k%2 else b+1.1)
    [m.add(ell((q*.115,.525,-.545),(.050,.045,.085),(-38,0,0)),'mould','pelvis',.6) for q in (1,-1)]; [m.add(ell((q*.12,.52,.24),(.095,.060,.10)),'bone','pelvis',b+.9) for q in (1,-1)]                       # bare soles behind, his knees before
    m.add(tube([(.206*np.sin(t),.985,-.018+.196*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.020]*19,5),'sack','pelvis',-.2); m.add(tube([(.10,.98,.18),(.12,.80,.25),(.12,.62,.29)],[.014,.014,.022],5),'sack','pelvis',.4)
    m.add(tube([(-.20,.99,.10),(-.215,.90,.12),(-.20,.80,.13),(-.17,.76,.14)],[.040,.034,.020,.004],7),'char','pelvis',1.4); m.add(ell((-.20,.995,.10),(.032,.010,.032),nu=8,nv=3),'ink','pelvis')                                                # an ink horn
    for x,z,a,c in ((.46,.24,20,0),(-.44,.30,-35,1),(.30,.46,70,2),(-.58,-.10,10,0),(.60,-.20,-20,1),(-.20,.52,-8,2)):       # pages, on the floor, which is half a metre up for him
        M=ry(a); P=A([(-.085,0,-.115),(.085,.0,-.115),(.088,.0,.115),(-.085,.0,.115),(0,.012,0)])@M.T+(x,.475,z); m.add((P,A([[4,1,0],[4,2,1],[4,3,2],[4,0,3]])),'wax','pelvis',(-.4,-.9,.1)[c],flat=True); [m.add((A([(-.060,.018,t),(.030+.02*((i+c)%3),.018,t),(.030+.02*((i+c)%3),.018,t+.016),(-.060,.018,t+.016)])@M.T+(x,.475,z),A([[0,2,1],[0,3,2]])),'ink','pelvis',1.2,flat=True) for i,t in enumerate((-.075,-.030,.015,.060))]
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S; m.add(tube([(q*.15,Y,-.05),(q*.32,Y,-.06),(q*.47,Y,-.07)],[.080,.074,.076],9),'bone','upperarm_'+S,b+.1); m.add(tube([(q*.45,Y,-.07),(q*.58,Y-.02,-.07),(q*.68,Y-.07,-.07)],[.076,.108,.130],9),'bone','lowerarm_'+S,b+.3); m.add(tube([(q*.60,Y,-.066),(q*.75,Y,-.065)],[.034,.028],7),'mould','lowerarm_'+S,1.2)
        m.add(ell((q*.795,Y,-.06),(.058,.034,.046)),'mould','hand_'+S,1.4); [m.add(tube([(q*.83,Y,-.06+z),(q*.90,Y-.006,-.06+z*1.2)],[.015,.010],5),'ink' if z>-.02 else 'mould','hand_'+S,1.4) for z in (-.034,-.010,.014,.036)]                # ink on the fingers he wrote with
    m.part='head'; h=H0+(0,-.01,.030); m.add(ell(h+(0,-.01,-.02),(.100,.130,.105)),'ink','Head'); m.add(ell(h+(0,-.030,.040),(.072,.092,.066)),'mould','Head',.9); m.add(tube([h+(0,.010,.098),h+(0,-.040,.122)],[.012,.019],5),'mould','Head',1.8); [m.add(ell(h+(q*.034,-.004,.098),(.020,.015,.014)),'ink','Head') for q in (1,-1)]; m.add(ell(h+(0,-.082,.096),(.026,.013,.014)),'ink','Head')
    hood(m,h+(0,.03,-.03),(.190,.220,.215),'bone',bias=b+.5,peak=.08,open_=(.10,-.30,.56)); m.add(tube([h+(.140*np.sin(a),.0+.178*np.cos(a),.128+.03*np.cos(a)) for a in np.linspace(-2.4,2.4,15)],[.030]*15,6),'bone','Head',b+1.5)      # so deep that one sees hardly more than a nose
    m.add(tube([h+(0,.15,-.13),h+(.02,.16,-.25),h+(.05,.04,-.33),h+(.06,-.10,-.32)],[.120,.085,.056,.030],8),'bone','Head',b+.2); m.add(ell(h+(.06,-.13,-.315),(.040,.044,.040)),'bone','Head',b+1.4); [m.add(tube([h+(.19*np.sin(a)*np.sin(t),.03+.222*np.cos(t),-.03-.218*np.sin(t)*np.cos(a)) for t in np.linspace(.15,1.75,6)],[.006,.012,.014,.014,.012,.006],4),'bone','Head',b+c) for a,c in ((0,-1.),(.75,1.3),(-.75,1.3),(1.35,-.8),(-1.35,-.8))]; cowl_(m,'bone',b+.8,.18); m.save()
def monk_quill(m):         # long and white: one sees it before one sees him
    m.add(tube([(0,-.20,0),(0,-.02,0),(.01,.22,0),(.03,.50,0)],[.004,.009,.008,.004],5),'bone',bias=1.4); m.add(slab([(.0,.04),(.055,.14),(.075,.30),(.060,.44),(.032,.54),(.0,.46),(-.030,.32),(-.032,.16)],.008),'wax',bias=.5,flat=True); m.add(tube([(0,-.20,0),(0,-.14,0)],[.006,.010],5),'ink')
NOVICES=[('wax','red','wax','gold','moss',1.,0),('red','apple','red','red','grass',.94,0),('gold','straw','gold','wax','moss',1.08,1),('plumcloth','wax','heather','wax','grass',.97,2),('wax','wax','straw','wax','wicker',1.04,1),('red','gold','ice','wax','moss',.91,2)]      # flowers, leaves, how large the skull: as in portraits.py. 1: cracked, 2: cross
def nf_head(m,one=None):   # the same novice, at peace: the hood is down, somebody has made a wreath. one: of the six at home each has their own, and the head a little otherwise
    from choirfolk import skull
    *C,leaf,w,what=NOVICES[one] if one is not None else ('wax','red','wax','gold','moss',1.,0); e=(0,8,-3,11,5,-7)[one or 0]; skull(m,(0,.07,.03),.98*w,b=.9); m.add(tube([(.105*np.sin(t),.0-.02*np.cos(t),-.02+.10*np.cos(t)) for t in np.linspace(.7,2*PI-.7,13)],[.020,.03,.04,.05,.055,.06,.06,.06,.055,.05,.04,.03,.020],6),'sack',bias=-1.)
    y=lambda t:.145*w+.0022*e*np.sin(t); m.add(tube([(.118*w*np.sin(t),y(t)+.010*np.sin(5*t),.02+.128*w*np.cos(t)) for t in np.linspace(0,2*PI,21)],[.018 if one is None else .018+.006*np.sin(9*t) for t in np.linspace(0,2*PI,21)],5),leaf,bias=.8 if leaf!='wicker' else -.4); [m.add(ell((.128*w*np.sin(a),y(a)+.010,.02+.138*w*np.cos(a)),(.028,.024,.028),nu=7,nv=5),c,bias=.8) for a,c in zip(np.linspace(0,5.5,8),C*2)]
    if what==1: m.add(tube([(.03,.19*w,.10),(.045,.155*w,.128),(.030,.125*w,.138),(.050,.10*w,.132)],[.005]*4,4),'ink',bias=1.)
    if what==2: [m.add(tube([(q*.018,.100*w,.140*w),(q*.070,.128*w,.120*w)],[.011,.008],4),'bone',bias=-.3) for q in (1,-1)]
if __name__=='__main__':
    osk(); tamsin(); maud(); grey_cloak(); wat(); ghost(); dead_monk()
    for n,b in dict(osk_staff=osk_staff,maud_light=maud_light,maud_hand=maud_hand,grey_lamp=grey_lamp,wat_light=wat_light,ghost_fan=ghost_fan,monk_quill=monk_quill,nf_head=nf_head,**{f'nf_head_{i+1}':lambda m,i=i:nf_head(m,i) for i in range(6)},pn_body=pn_body,pn_head=pn_head,pn_leg=pn_leg,pn_leg_b=lambda m:pn_leg(m,True),pn_tail=pn_tail,dg_body=dg_body,dg_head=dg_head,dg_leg=dg_leg,dg_tail=dg_tail).items(): weapon(n,b)
