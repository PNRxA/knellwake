"""Figures on the UAL skeleton (T pose, 1.8 m). +x = the figure's left, +z = front. About 4.7 heads: long legs, small waist, big hands and weapons."""
import numpy as np
import kit
from kit import *
Y=1.441; H0=np.array([0,1.69,.03]); A=np.array
def seg(m,a,b,ra,rb,ramp,bone,bias=0,part=None): m.add(cap(a,b,ra,rb),ramp,bone,bias,part)
def leg(m,t,k,s,f,rt,rs,rf,toe=.24,bias=0,greave=None,knee=None):
    for q,S in ((1,'l'),(-1,'r')):
        m.part='leg'+S; x=.105*q
        m.add(tube([(x*.8,.95,0),(x,.78,.01),(x,.56,.0)],[rt,rt*.95,rt*.68],9),t,'thigh_'+S,bias)
        m.add(tube([(x,.55,.0),(x,.38,-.02),(x,.14,-.035)],[rs*.95,rs*1.05,rs*.62],9),s,'calf_'+S,bias)
        if greave: m.add(tube([(x,.52,.03),(x,.36,.03),(x,.14,-.01)],[rs*.95,rs*.98,rs*.75],8),greave,'calf_'+S,bias+.4)
        if knee: m.add(slab([(-.075,-.07),(0,-.12),(.075,-.07),(.06,.06),(0,.13),(-.06,.06)],.05,(x,.56,.075),bevel=.4),knee,'calf_'+S,bias+.6,flat=True)
        m.add(ell((x,.055,.02),(rf,.065,rf*1.7),pw=2.6),f,'foot_'+S,bias); m.add(tube([(x,.045,.06),(x,.035,.14),(x*1.05,.02,toe)],[rf*.92,rf*.7,.006],7,flat=.75),f,'ball_'+S,bias)
def arm(m,up,fo,ha,ru,rf,rh,bias=0,cuff=None):
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S
        m.add(tube([(q*.17,Y,-.05),(q*.30,Y,-.065),(q*.46,Y,-.07)],[ru,ru*1.05,ru*.78],9),up,'upperarm_'+S,bias)
        m.add(tube([(q*.46,Y,-.07),(q*.57,Y,-.068),(q*.73,Y,-.065)],[rf*.95,rf*1.12,rf*.7],9),fo,'lowerarm_'+S,bias)
        if cuff: m.add(tube([(q*.50,Y,-.07),(q*.60,Y,-.068),(q*.73,Y,-.065)],[rf*1.55,rf*1.25,rf*.95],8),cuff,'lowerarm_'+S,bias+.4)
        m.add(ell((q*.80,Y-.005,-.06),(rh*1.15,rh*.8,rh)),ha,'hand_'+S,bias+.2)
def claws(m,L,r,ramp,bias=0,z0=-.06):
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S
        for k,z in enumerate((-.055,-.018,.018,.055)):
            l=L*(1,.95,.85,1)[k]; m.add(tube([(q*.83,Y,z0+z),(q*(.83+l*.5),Y-.01,z0+z*1.7),(q*(.83+l),Y-l*.45,z0+z*2.0)],[r,r*.85,.003],6),ramp,'hand_'+S,bias)
def skirtw(p,top=.92,h=.55):
    u=np.clip((top-p[1])/h,0,1)*.8; l=np.clip(.5+p[0]*3.0,0,1); return [('pelvis',1-u),('thigh_l',u*l),('thigh_r',u*(1-l))]
def cloth(m,rings,ramp,bias=0,n=24,tear=(0,.12,.03,.2,.06,.15),w=skirtw,bone='pelvis',open_=None):
    V,F=skirt(rings,n,open_); 
    for i in range(n): V[(len(rings)-1)*n+i,1]+=tear[i%len(tear)]
    m.add((V,F),ramp,bone,bias,w=w)
def hood(m,c,r,ramp,bone='Head',bias=0,peak=.16,open_=(.20,-.30,.52),lip=None):
    """pointed hood with an opening in front; r = radii"""
    V,F=ell((0,0,0),(1,1,1),nu=22,nv=16,pw=2.1); V=V*A(r); t=np.clip(V[:,1]/r[1],0,1); b=np.clip(-V[:,2]/r[2],0,1); V[:,2]-=b*t*peak*1.6; V[:,1]+=np.clip(V[:,2]/r[2],0,1)*t*r[1]*.10-b*t*peak*.35
    ct=V[F].mean(1); keep=~((ct[:,2]>r[2]*open_[0])&(ct[:,1]<r[1]*open_[2])&(np.abs(ct[:,0])<r[0]*.70*np.clip(1.15-ct[:,1]/r[1]*.9,.3,1))); m.add((V+A(c),F[keep]),ramp,bone,bias)
    if lip:
        P=[(np.sin(a)*r[0]*.74,(.50*np.cos(a)-.18)*r[1]*1.25+.0,r[2]*(.62+.12*np.cos(a))) for a in np.linspace(-2.25,2.25,15)]; m.add(tube([A(p)+A(c) for p in P],[.022]*15,6),lip,bone,bias+.9)
def rib(m,y,rx,rz,z0,r,ramp='bone',bone='spine_03',bias=0,gap=.35):
    for q in (1,-1): m.add(tube([(q*rx*np.sin(t),y+.05*np.cos(t)-.02,z0+rz*np.cos(t)) for t in np.linspace(gap,2.8,9)],[r*.7]+[r]*7+[r*.6],6),ramp,bone,bias)

def hero():
    m=Model('hero')
    leg(m,'black','x','iron','iron',.092,.078,.078,bias=.3,greave='iron',knee='steel')
    m.part='body'
    m.add(tube([(0,.88,-.02),(0,1.05,-.012),(0,1.22,0),(0,1.40,-.01),(0,1.52,-.02)],[.15,.125,.165,.185,.08],12,flat=.78),'iron','spine_02',.5)
    m.add(ell((0,1.33,.035),(.185,.155,.135),pw=2.4),'iron','spine_03',.9)                                     # breastplate
    m.add(slab([(-.03,1.44),(.03,1.44),(.016,1.10),(-.016,1.10)],.02,(0,0,.165)),'steel','spine_03',1.6,flat=True)
    cloth(m,[(.98,.150,.125,-.01),(.80,.195,.165,-.01),(.58,.225,.20,-.01),(.40,.25,.22,-.01)],'red',-.2,open_=(62,298),tear=(0,.10,.02,.16))     # long coat, open in front
    cloth(m,[(.98,.10,.145),(.72,.085,.19),(.46,.07,.215)],'red',1.0,n=8,open_=(-55,55),tear=(.06,.03,0,.0,.0,.03,.06,.1))   # tabard
    for q in (1,-1):
        for y in (.20,.42,.60,.80): m.add(tube([(q*.105+.088*np.sin(t),y,-.01+.09*np.cos(t)) for t in np.linspace(0,6.28,11)],[.014]*11,5),'steel' if y in(.42,) else 'leather',('thigh_' if y>.55 else 'calf_')+('l' if q>0 else 'r'),1.2)
    m.add(tube([(0,1.42,-.12),(0,1.2,-.13),(0,1.0,-.12)],[.03,.03,.02],6),'steel','spine_03',.4); m.add(tube([(.16,1.45,.05),(.02,1.25,-.15),(-.14,1.02,-.06)],[.026]*3,6),'leather','spine_03',2.2)
    m.add(ell((0,.985,-.01),(.175,.05,.145),pw=2.6),'leather','pelvis',1.4); m.add(ell((0,.985,.13),(.05,.05,.03),pw=3),'gold','pelvis',.6)
    for q in (.11,-.12): m.add(box((q,.90,.135),(.042,.055,.035)),'leather','pelvis',1.8)
    arm(m,'iron','iron','iron',.066,.058,.075,.5,cuff='iron')
    for q,S in ((1,'l'),(-1,'r')):          # three-lame pauldrons with an upright haute-piece
        m.part='arm'+S
        for k in range(3): m.add(ell((q*(.215+.055*k),Y+.045-.028*k,-.055),(.115-.012*k,.10-.008*k,.135-.012*k),(0,0,-q*(14+13*k)),pw=2.3),'iron','upperarm_'+S,1.5-.4*k); m.add(tube([(q*(.215+.055*k)+q*.05,Y+.045-.028*k+.105*np.cos(t)-.01,-.055+.14*np.sin(t)) for t in np.linspace(-1.7,1.7,9)],[.016]*9,5),'steel','upperarm_'+S,.8)
        m.add(tube([(q*.20,Y+.11,-.02),(q*.25,Y+.20,-.04),(q*.33,Y+.29,-.07)],[.05,.036,.004],6),'steel','upperarm_'+S,.9)
    # hood, mantle of the cloak, dark face with a steel visor
    m.part='head'
    cloth(m,[(1.62,.10,.10,-.0),(1.52,.20,.17,-.01),(1.42,.265,.205,-.02),(1.30,.285,.225,-.03)],'red',.1,w=lambda p:[('spine_03',1)],bone='spine_03',tear=(0,.05,.01,.08))
    m.add(ell(H0+(0,-.005,.0),(.115,.145,.125)),'black','Head',-1)
    m.add(tube([H0+(0,.05,.10),H0+(0,-.05,.155),H0+(0,-.15,.11)],[.085,.075,.03],8,flat=.7),'steel','Head',-.1)     # lower face plate
    m.add(slab([(-.085,.0),(.085,.0),(.07,.032),(-.07,.032)],.01,H0+(0,.012,.150)),'ink','Head')
    hood(m,H0+(0,.015,-.02),(.180,.20,.205),'red',bias=.25,peak=.13,lip='gold')
    for q in (0,.45,-.45,.95,-.95): m.add(tube([H0+(np.sin(q)*.185*np.sin(t),.015+.205*np.cos(t)*np.cos(q*.4),-.02-.215*np.sin(t)*np.cos(q)) for t in np.linspace(-.35,1.9,9)],[.004,.012,.015,.016,.016,.015,.013,.010,.004],5),'gore' if q else 'capeb','Head',.6 if q else .2)
    m.save()

def fodder(v):
    m=Model({'a':'gaunt','b':'mourner','c':'penitent'}[v])
    if v=='a':        # gaunt: a starved corpse in an iron gibbet-cage helm, long arms
        leg(m,'rot','x','bone','bone',.062,.046,.052,bias=.1,toe=.22)
        m.part='body'; m.add(ell((0,.94,-.03),(.135,.095,.10),pw=2.4),'bone','pelvis',-.6); m.add(tube([(0,.95,-.03),(0,1.10,-.03),(0,1.22,-.04)],[.055,.045,.06],7),'rot','spine_01',-.3)
        m.add(ell((0,1.33,-.03),(.13,.15,.10)),'ink','spine_03'); m.add(ell((0,1.47,-.055),(.20,.065,.085),pw=2.3),'rot','spine_03',.3)
        for i,y in enumerate((1.18,1.27,1.36)): rib(m,y,.145+.015*i,.115,-.03,.022,bias=.2)
        cloth(m,[(.98,.15,.115,-.03),(.78,.175,.14,-.02),(.52,.20,.17,-.02)],'shroud',.6,n=18,tear=(0,.2,.05,.32,.1,.26))
        arm(m,'rot','bone','bone',.045,.040,.058,.1); claws(m,.20,.019,'bone',.4)
        m.part='head'; h=H0+(0,.0,.035)
        m.add(tube([(0,1.50,-.04),(0,1.58,.01)],[.05,.045],7),'rot','neck_01'); m.add(ell(h+(0,.02,-.01),(.125,.145,.14)),'bone','Head',.3); m.add(ell(h+(0,-.12,.06),(.075,.055,.075)),'bone','Head',.1)
        for q in (1,-1): m.add(ell(h+(q*.052,.005,.108),(.036,.038,.035)),'ink','Head')
        m.add(ell(h+(0,-.092,.125),(.055,.016,.02)),'ink','Head')
        for a in np.linspace(0,2*np.pi,8,endpoint=False): m.add(tube([h+(.05*np.sin(a),.27,.05*np.cos(a)),h+(.17*np.sin(a),.12,.18*np.cos(a)),h+(.175*np.sin(a),-.15,.185*np.cos(a))],[.015]*3,5),'rust','Head',.9)
        for y,r in ((.12,.172),(-.15,.18)): m.add(tube([h+(r*np.sin(t),y,r*1.05*np.cos(t)) for t in np.linspace(0,2*np.pi,17)],[.019]*17,5),'rust','Head',1.2)
        m.add(tube([h+(0,.25,0),h+(0,.36,0)],[.03,.02],6),'rust','Head',1.2)
    if v=='b':        # mourner: tall pointed shroud, empty face, sickle
        m.part='legl'; leg(m,'black','x','bone','bone',.05,.042,.05,bias=0)
        m.part='body'; cloth(m,[(1.52,.10,.09,-.03),(1.42,.225,.155,-.05),(1.22,.20,.16,-.03),(1.0,.18,.155,-.02),(.6,.235,.205,-.03),(.18,.29,.27,-.05)],'shroud',.6,n=26,tear=(0,.14,.04,.26,.07,.18),w=lambda p:skirtw(p) if p[1]<.99 else [('spine_01' if p[1]<1.15 else 'spine_03',1)])
        m.add(tube([(.14*np.sin(t),1.03+.02*np.cos(3*t),-.02+.17*np.cos(t)) for t in np.linspace(0,2*np.pi,17)],[.03]*17,6),'rust','pelvis',.4); m.add(tube([(.05,1.0,.16),(.07,.80,.19),(.06,.62,.21)],[.024,.02,.006],6),'rust','pelvis',.8)
        for q,S in ((1,'l'),(-1,'r')):
            m.part='arm'+S; m.add(tube([(q*.16,Y,-.05),(q*.32,Y,-.06),(q*.47,Y,-.07)],[.075,.075,.08],9),'shroud','upperarm_'+S,.5); m.add(tube([(q*.45,Y,-.07),(q*.58,Y-.02,-.07),(q*.66,Y-.05,-.07)],[.075,.105,.12],9),'shroud','lowerarm_'+S,.3)
            m.add(tube([(q*.62,Y,-.065),(q*.76,Y,-.065)],[.03,.028],6),'bone','lowerarm_'+S,.3); m.add(ell((q*.80,Y,-.06),(.055,.04,.05)),'bone','hand_'+S,.5)
        claws(m,.15,.017,'bone',.5)
        m.part='head'; h=H0+(0,-.01,.05); m.add(ell(h+(0,-.01,.0),(.12,.15,.12)),'ink','Head')
        m.add(ell(h+(0,-.05,.055),(.082,.105,.075)),'bone','Head',.6)
        for q in (1,-1): m.add(ell(h+(q*.036,-.025,.115),(.027,.034,.03)),'ink','Head')
        m.add(ell(h+(0,-.115,.112),(.03,.036,.03)),'ink','Head')
        for k in range(7): a=-1.5+.5*k; m.add(tube([h+(.13*np.sin(a),.15,.10*np.cos(a)-.02),h+(.24*np.sin(a),.34-.03*abs(k-3),.16*np.cos(a)-.04)],[.018,.003],5),'iron','Head',2.6)
        hood(m,h+(0,.02,-.02),(.165,.205,.195),'shroud',bias=.6,peak=.16)
    if v=='c':        # penitent: rusted plates over a corpse, a tall split helm, halberd
        leg(m,'rust','x','rust','rust',.072,.058,.062,bias=.1,knee='iron')
        m.part='body'; m.add(tube([(0,.90,-.03),(0,1.08,-.02),(0,1.26,-.01),(0,1.42,-.03),(0,1.52,-.04)],[.13,.10,.155,.17,.07],10,flat=.75),'rot','spine_02',-.2)
        m.add(ell((0,1.33,.01),(.18,.14,.13),pw=2.5),'rust','spine_03',.5); m.add(slab([(-.02,1.46),(.02,1.46),(.02,1.18),(-.02,1.18)],.02,(0,0,.145)),'ink','spine_03')
        m.add(slab([(-.09,1.385),(.09,1.385),(.09,1.355),(-.09,1.355)],.02,(0,0,.145)),'ink','spine_03')
        cloth(m,[(.98,.15,.12,-.02),(.78,.185,.155,-.02),(.44,.215,.19,-.02)],'earth',1.0,n=20,tear=(0,.12,.03,.24,.05,.16)); m.add(ell((0,.97,-.02),(.16,.04,.13)),'leather','pelvis',1.2)
        arm(m,'rot','rust','flesh',.052,.05,.064,.2)
        for q,S in ((1,'l'),(-1,'r')):
            m.part='arm'+S; m.add(ell((q*.22,Y+.04,-.05),(.11,.085,.12),(0,0,-q*16)),'rust','upperarm_'+S,.8)
            for k in range(3): m.add(tube([(q*(.18+.05*k),Y+.09,-.07+.05*k),(q*(.20+.07*k),Y+.21-.03*k,-.09+.07*k)],[.022,.003],5),'iron','upperarm_'+S,2.2)
        m.part='head'; h=H0+(0,0,.02); P=[(0,-.17,.03),(0,-.02,.02),(0,.12,.0),(0,.165,-.005),(0,.17,-.005)]
        m.add(tube([(0,1.50,-.04),(0,1.58,.0)],[.055,.05],7),'rot','neck_01'); m.add(tube([h+p for p in P],[.115,.140,.135,.10,.005],10),'rust','Head',.5)
        for q in (1,-1): m.add(slab([(q*.012,.0),(q*.085,.018),(q*.080,.045),(q*.012,.030)],.012,h+(0,0,.150)),'ink','Head')
        for k in range(4): m.add(ell(h+(0.0+.03*(k%2*2-1),-.05-.03*(k//2),.142),(.010,.010,.02)),'ink','Head')
        for k in range(6): a=k*np.pi/3+.5; m.add(tube([h+(.12*np.sin(a),.10,.12*np.cos(a)),h+(.24*np.sin(a),.20+.05*(k%2),.24*np.cos(a))],[.024,.003],5),'iron','Head',2.6)
        m.add(tube([h+(0,.10,.13),h+(0,-.14,.165)],[.018,.022],5),'iron','Head',2.4)
    m.save()

def brute():
    """the Bell-bearer: a giant sewn from many dead, a cracked church bell jammed over its head, the belly split into a mouth"""
    m=Model('wheelbearer'); r=np.random.default_rng(3)
    for q,S in ((1,'l'),(-1,'r')):
        m.part='leg'+S; x=.14*q
        m.add(tube([(x*.85,.95,-.02),(x,.76,.0),(x,.55,.0)],[.165,.17,.115],10),'flesh','thigh_'+S,-.6); m.add(tube([(x,.55,.0),(x,.36,-.03),(x,.13,-.035)],[.11,.125,.085],10),'flesh','calf_'+S,-.6)
        for y in (.44,.32,.20): m.add(tube([(x+.115*np.sin(t),y+.02*np.sin(2*t),-.02+.115*np.cos(t)) for t in np.linspace(0,6.28,11)],[.016]*11,5),'leather','calf_'+S,1.2)
        m.add(ell((x,.055,.03),(.10,.065,.16),pw=2.5),'flesh','foot_'+S,-.4)
        for k in (-1,0,1): m.add(tube([(x+.05*k,.05,.14),(x+.06*k,.04,.21),(x+.065*k,.0,.26)],[.04,.032,.004],6),'bone','ball_'+S,-.8)
    m.part='belly'
    m.add(ell((0,1.08,.03),(.33,.27,.27),pw=2.2),'flesh','spine_01',-.2)                                    # gut
    m.add(ell((0,1.09,.215),(.095,.22,.10)),'gore','spine_01',-1.2); m.add(ell((0,1.09,.265),(.052,.17,.065)),'ember','spine_01',-1.4)      # the mouth in it
    for q in (1,-1):
        for k in range(6): y=1.27-.07*k; w=.095*np.sqrt(max(.1,1-((y-1.09)/.24)**2)); m.add(tube([(q*(w+.035),y,.265),(q*w*.75,y-.012,.325),(q*.012,y-.03,.335)],[.030,.022,.003],5),'bone','spine_01',.7)
    m.add(ell((0,.86,-.01),(.235,.12,.19)),'flesh','pelvis',-.8); cloth(m,[(.93,.255,.225,0),(.72,.27,.25,0),(.42,.30,.27,0)],'leather',.9,n=22,tear=(0,.14,.03,.24,.08,.18))
    m.add(tube([(.275*np.sin(t),.90+.02*np.sin(t*5),.245*np.cos(t)) for t in np.linspace(0,6.28,25)],[.032]*25,6),'iron','pelvis',2.2)
    for q in (-.16,.02,.18): m.add(ell((q,.80,.245),(.052,.06,.05)),'bone','pelvis',.2); [m.add(ell((q+s*.02,.80,.292),(.013,.015,.012)),'ink','pelvis') for s in (1,-1)]
    m.part='chest'
    m.add(ell((0,1.40,-.06),(.40,.205,.235),pw=2.3),'flesh','spine_03',.2); m.add(ell((0,1.49,-.17),(.29,.19,.20)),'flesh','spine_03',.0)       # yoke and hump
    for q in (1,-1): m.add(ell((q*.15,1.36,.10),(.155,.10,.11),(0,0,-q*12)),'flesh','spine_03',.5)
    for P in ([(-.34,1.42,.10),(-.12,1.47,.17),(.10,1.38,.19),(.33,1.28,.12)],[(.05,1.62,-.18),(.18,1.55,-.12),(.30,1.42,-.05)]):   # stitched seams
        m.add(tube(P,[.012]*len(P),5),'gore','spine_03',.2)
        for a,b in zip(P[:-1],P[1:]):
            for u in (.2,.6): c=A(a)*(1-u)+A(b)*u; m.add(tube([c+(-.01,.04,.012),c+(.01,-.04,.012)],[.010,.010],5),'black','spine_03',1)
    # broken ribs and vertebrae through the hump
    for k in range(6): y=1.60-.02*k*k*.6; z=-.12-.055*k; m.add(ell((0,y+.03,z-.03),(.05,.045,.04)),'bone','spine_03',-.4); m.add(tube([(0,y,z),(0,y+.12,z-.07)],[.034,.004],5),'bone','spine_03',-.2)
    for P in ([(-.30,1.48,-.20),(-.50,1.40,-.10),(-.56,1.18,.06)],[(.30,1.48,-.20),(.52,1.36,-.08),(.50,1.12,.08)]):
        m.add(tube(P,[.036,.028,.022],6),'flesh','spine_03',-.4)
        for k in (-1,0,1): m.add(tube([P[-1],A(P[-1])+(k*.04,.06,.01),A(P[-1])+(k*.05,.11,.05)],[.017,.014,.003],5),'flesh','spine_03',.0)
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S; g=1.0 if S=='l' else 1.22
        m.add(tube([(q*.18,Y+.02,-.06),(q*.30,Y,-.065),(q*.47,Y,-.07)],[.15*g,.15*g,.10*g],10),'flesh','upperarm_'+S,.1); m.add(tube([(q*.45,Y,-.07),(q*.58,Y,-.068),(q*.75,Y,-.065)],[.10*g,.135*g,.09*g],10),'flesh','lowerarm_'+S,.1)
        for k in (.55,.63,.71): m.add(tube([(q*k,Y+.13*g*np.cos(t),-.068+.13*g*np.sin(t)) for t in np.linspace(0,6.28,13)],[.018]*13,5),'iron','lowerarm_'+S,2.0)
        m.add(ell((q*.82,Y,-.06),(.105*g,.08*g,.10*g)),'flesh','hand_'+S,.4)
    claws(m,.20,.034,'bone',-.2)
    m.part='armr'; m.add(ell((-.25,Y+.07,-.05),(.19,.14,.20),(0,0,16)),'iron','upperarm_r',2.0)
    for k in range(5): a=-1.1+.55*k; m.add(tube([(-.27,Y+.15,-.05+.10*np.sin(a)),(-.30-.03*k%2,Y+.36,-.05+.24*np.sin(a))],[.034,.003],5),'iron','upperarm_r',2.6)
    # iron hooks on the hump that hold the wheel when it rests on the back
    for q in (1,-1): m.add(tube([(q*.16,1.60,-.22),(q*.20,1.74,-.34),(q*.20,1.84,-.36),(q*.20,1.88,-.28)],[.034,.030,.026,.006],6),'iron','spine_03',2.2)
    # head: a dead man's face, sunken, under an iron helm that split when they broke him; wire binds the jaw shut and chains it to the wheel
    m.part='skull'; h=A([0,1.665,.135])
    m.add(tube([(0,1.45,-.02),(0,1.57,.07)],[.14,.10],8),'flesh','neck_01',.1)
    m.add(ell(h+(0,-.005,.02),(.122,.165,.135),pw=2.2),'bone','Head',-.7); m.add(ell(h+(0,.115,-.03),(.112,.085,.135)),'bone','Head',-2.2)
    m.add(tube([h+(-.105,.035,.115),h+(-.05,.052,.150),h+(0,.040,.158),h+(.05,.052,.150),h+(.105,.035,.115)],[.022,.028,.022,.028,.022],6),'bone','Head',-.1)     # brow
    for q in (1,-1):
        m.add(ell(h+(q*.053,.004,.140),(.037,.032,.032)),'ink','Head'); m.add(ell(h+(q*.050,.002,.166),(.011,.010,.010)),'ember','Head',.6)      # deep sockets, a coal in each
        m.add(ell(h+(q*.084,-.078,.112),(.024,.052,.036),(0,0,q*10)),'black','Head',-.4); m.add(ell(h+(q*.094,-.026,.108),(.030,.022,.034)),'bone','Head',.0)           # hollow cheek, cheekbone
    m.add(slab([(-.018,-.052),(.018,-.052),(.0,-.008)],.008,h+(0,0,.160)),'ink','Head',flat=True)                                                # no nose left
    m.add(ell(h+(0,-.150,.062),(.056,.048,.074),pw=3),'bone','Head',-.9); m.add(ell(h+(0,-.094,.120),(.062,.024,.034)),'ink','Head')
    for k in range(6):      # two rows of plain teeth, clenched, one gone
        x=-.045+.018*k
        if k!=4: m.add(box(h+(x,-.083,.157-.012*abs(k-2.5)/2.5),(.0078,.011,.007)),'bone','Head',1.0)
        m.add(box(h+(x,-.107,.150-.012*abs(k-2.5)/2.5),(.0078,.010,.007)),'bone','Head',.4)
    for a,b in ((-.07,-.13),(-.13,-.07)): m.add(tube([h+(-.088,a,.110),h+(-.03,a*.62+b*.38,.166),h+(.03,a*.38+b*.62,.166),h+(.088,b,.110)],[.008]*4,5),'iron','Head',2.6)     # wire, crossed over the mouth
    m.add(tube([h+(.136*np.sin(t),-.015+.180*np.cos(t),.055) for t in np.linspace(0,6.283,21)],[.010]*21,5),'iron','Head',1.6)                      # over the crown, under the chin
    for q in (1,-1):         # the two halves of the helm, sprung apart
        V,F=ell((0,0,0),(.168,.175,.175),nu=22,nv=14); ct=V[F].mean(1); F=F[(ct[:,1]>.02)&(ct[:,0]*q>.0)]; T=rot((0,0,-q*11)); m.add((V@T.T+h+(q*.018,.030,-.02),F),'iron','Head',1.0)
        E=[T@A([q*.172*np.sin(t),.022,.178*np.cos(t)])+h+(q*.018,.030,-.02) for t in np.linspace(.0,3.1,11)]; m.add(tube(E,[.017]*11,6),'steel','Head',-.2)
        E=[T@A([0,.180*np.sin(t),.180*np.cos(t)])+h+(q*.018,.030,-.02) for t in np.linspace(.12,2.9,9)]; m.add(tube(E,[.013]*9,5),'steel','Head',-.4)
        for t in (.5,1.1,1.8): m.add(ell(T@A([q*.175*np.sin(t),.055,.180*np.cos(t)])+h+(q*.018,.030,-.02),(.014,.014,.014)),'steel','Head',.4)
        P=[h+(q*.115,-.105,.075),h+(q*.20,-.17,.03),h+(q*.27,-.16,-.10),h+(q*.24,-.02,-.30)]       # chain from the jaw back to the hooks that carry the wheel
        for (u,v) in zip(P[:-1],P[1:]):
            for f in (.15,.5,.85): m.add(ell(u*(1-f)+v*f,(.026,.019,.024)),'iron','spine_03' if f>.4 or u is not P[0] else 'Head',2.4)
    m.save()
def wheel(m,lit=False):
    """the breaking wheel it was tied to. Axis along z, centre at the origin; lit = second phase, the rim burns"""
    W=lambda x,y,z=0:A([x,y,z]); R_=.82
    for r_,q,b in ((R_,.062,1.2),(R_-.105,.042,.6)): m.add(tube([W(r_*np.sin(t),r_*np.cos(t)) for t in np.linspace(0,2*np.pi,37)],[q]*37,7),'wood',bias=b)
    m.add(tube([W((R_+.055)*np.sin(t),(R_+.055)*np.cos(t)) for t in np.linspace(0,2*np.pi,37)],[.034]*37,6),'ember' if lit else 'iron',bias=.8 if lit else 2.0)
    for k in range(10):
        t=k*np.pi/5; m.add(tube([W(.12*np.sin(t),.12*np.cos(t)),W(R_*np.sin(t),R_*np.cos(t))],[.042,.034],7),'wood',bias=.9)
        m.add(tube([W(R_*np.sin(t+.31),R_*np.cos(t+.31)),W((R_+.25)*np.sin(t+.31),(R_+.25)*np.cos(t+.31))],[.050,.003],6),'ember' if lit else 'steel',bias=-.2 if lit else .2)
        m.add(ell(W(R_*np.sin(t),R_*np.cos(t),.03),(.055,.055,.055)),'iron',bias=2.0)
    m.add(tube([(0,0,-.13),(0,0,.13)],[.13,.13],12),'iron',bias=1.4); m.add(tube([(0,0,.10),(0,0,.17)],[.075,.05],10),'steel',bias=.6)
    for t in (-1.9,.62,2.2):                                    # skulls hung on the rim
        p=W(R_*np.sin(t),R_*np.cos(t),.12); m.add(ell(p,(.095,.105,.10)),'bone',bias=.1); [m.add(ell(p+(s_*.038,-.005,.083),(.030,.034,.028)),'ember' if lit else 'ink') for s_ in (1,-1)]; m.add(ell(p+(0,-.085,.03),(.055,.04,.055)),'bone',bias=-.5)
    for t in (.95,3.5,4.6): m.add(tube([W((R_-.05)*np.sin(t),(R_-.05)*np.cos(t),.06),W((R_-.16)*np.sin(t+.2),(R_-.16)*np.cos(t+.2),.10),W((R_-.30)*np.sin(t+.1),(R_-.30)*np.cos(t+.1),.06)],[.03,.024,.012],5),'leather',bias=1.6)

def pallbearer():
    """shield: a broad undertaker under a wide hat, a coffin lid on the left arm, a grave-digger's maul"""
    m=Model('pallbearer')
    leg(m,'black','black','leather','leather',.095,.082,.075,bias=.6)
    m.part='body'
    m.add(tube([(0,.88,-.03),(0,1.05,-.02),(0,1.24,-.02),(0,1.42,-.05),(0,1.53,-.05)],[.19,.20,.24,.25,.10],12,flat=.8),'slate','spine_02',.2)
    cloth(m,[(1.02,.20,.17,-.02),(.78,.24,.20,-.02),(.46,.27,.24,-.03),(.30,.29,.26,-.03)],'slate',.0,n=24,tear=(0,.10,.02,.17,.05,.12),open_=(28,332))
    for y in (1.36,1.24,1.12): m.add(ell((.05,y,.185-.02*abs(y-1.24)*4),(.022,.022,.018)),'bronze','spine_03',1.6)
    m.add(tube([(.21*np.sin(t),1.0,-.02+.185*np.cos(t)) for t in np.linspace(0,6.28,17)],[.034]*17,6),'leather','pelvis',2.0); m.add(tube([(-.17,.98,.12),(-.19,.80,.15),(-.17,.66,.16)],[.022,.018,.018],5),'iron','pelvis',2.4)
    m.add(tube([(-.22,1.50,.02),(0,1.32,-.23),(.20,1.08,-.18)],[.035]*3,6),'wood','spine_03',1.2)
    for q in (1,-1): m.part='armr'; m.part='arm'+('l' if q>0 else 'r'); m.add(ell((q*.21,Y+.05,-.05),(.13,.10,.14),(0,0,-q*12)),'black','upperarm_'+('l' if q>0 else 'r'),1.0)
    arm(m,'slate','slate','leather',.088,.075,.078,.4,cuff='leather')
    m.part='head'; h=H0+(0,-.03,.05)
    m.add(tube([(0,1.48,-.05),(0,1.58,.02)],[.085,.075],8),'black','neck_01',.6); m.add(ell(h,(.115,.145,.125)),'bone','Head',.2)
    for q in (1,-1): m.add(ell(h+(q*.045,.0,.098),(.030,.026,.03)),'ink','Head')
    m.add(tube([h+(-.12,-.05,.05),h+(-.06,-.085,.125),h+(.06,-.085,.125),h+(.12,-.05,.05)],[.035,.045,.045,.035],6),'black','Head',1.4)        # cloth tied over the mouth
    m.add(tube([h+(0,.085,-.005),h+(0,.115,-.01)],[.33,.30],22,flat=1.0,up=(0,0,1)),'black','Head',1.9); m.add(tube([h+(0,.11,-.01),h+(0,.30,-.03),h+(0,.33,-.03)],[.155,.135,.11],14),'black','Head',2.3); m.add(tube([h+(.158*np.sin(t),.145,-.012+.158*np.cos(t)) for t in np.linspace(0,6.28,15)],[.018]*15,5),'bone','Head',-1.2)
    m.save()
def lid(m):          # coffin lid: held in front of the forearm, long axis y, face towards +z
    P=[(-.20,-.78),(.20,-.78),(.34,.42),(.17,.80),(-.17,.80),(-.34,.42)]
    m.add(slab(P,.045,bevel=.06),'wood',bias=1.1,flat=True); Q=[(x*.80,y*.88) for x,y in P]
    m.add(tube([(x,y,.05) for x,y in Q+Q[:1]],[.022]*7,5),'wood',bias=2.6)
    m.add(slab([(-.045,-.52),(.045,-.52),(.045,.55),(-.045,.55)],.02,(0,0,.06),bevel=.1),'bronze',bias=1.2,flat=True); m.add(slab([(-.19,.20),(.19,.20),(.19,.29),(-.19,.29)],.02,(0,0,.062),bevel=.1),'bronze',bias=1.4,flat=True)
    for x,y in ((-.17,-.70),(.17,-.70),(-.28,.40),(.28,.40),(-.13,.72),(.13,.72)): m.add(ell((x,y,.055),(.028,.028,.022)),'iron',bias=3)
def maul(m):
    m.add(cap((0,-.35,0),(0,.62,0),.026,.028),'wood',bias=1.6); m.add(box((0,.70,0),(.10,.10,.20),bev=.2),'iron',bias=1.6); [m.add(tube([(0,.70,z),(0,.70,z*1.12)],[.125,.125],8),'iron',bias=2.6) for z in (-.17,.17)]

CANDLES=[]
def candler():
    """shooter: a thin sexton grown into a candle rack; wax runs down its shoulders"""
    m=Model('candler'); r=np.random.default_rng(8)
    leg(m,'linen','x','bone','bone',.05,.040,.050,bias=-1.2)
    m.part='body'; cloth(m,[(1.50,.09,.09,-.03),(1.40,.20,.14,-.05),(1.20,.165,.14,-.03),(1.0,.15,.135,-.02),(.6,.21,.19,-.03),(.22,.27,.25,-.04)],'linen',.3,n=26,tear=(0,.10,.03,.20,.05,.13),w=lambda p:skirtw(p) if p[1]<.99 else [('spine_01' if p[1]<1.15 else 'spine_03',1)])
    m.add(slab([(-.07,1.36),(.07,1.36),(.10,.52),(0,.44),(-.10,.52)],.012,(0,0,.155)),'rust','spine_01',-.4,flat=True)
    m.add(tube([(.155*np.sin(t),1.02,-.02+.15*np.cos(t)) for t in np.linspace(0,6.28,17)],[.022]*17,5),'leather','pelvis',1.6)
    for k in range(9):       # folds that hang from the girdle, wax that ran down and set at the hem
        a=-2.6+.65*k; m.add(tube([(.155*np.sin(a),1.0,-.02+.14*np.cos(a)),(.212*np.sin(a),.62,-.03+.20*np.cos(a)),(.272*np.sin(a+.08),.30,-.04+.255*np.cos(a+.08))],[.010,.026,.030],5),'linen','pelvis',-1.5 if k%2 else 1.2,w=skirtw)
        b=a+.3; h0=.30+.10*((k*3)%4)/3; m.add(tube([(.262*np.sin(b),h0+.16,-.04+.245*np.cos(b)),(.275*np.sin(b),h0,-.04+.262*np.cos(b)),(.282*np.sin(b),h0-.07,-.04+.27*np.cos(b))],[.010,.022,.028],5),'wax','pelvis',-1.8,w=skirtw)
    for q,S in ((1,'l'),(-1,'r')):
        m.part='arm'+S; m.add(tube([(q*.16,Y,-.05),(q*.32,Y,-.06),(q*.47,Y,-.07)],[.065,.062,.065],9),'linen','upperarm_'+S,.3); m.add(tube([(q*.45,Y,-.07),(q*.58,Y-.02,-.07),(q*.68,Y-.05,-.07)],[.065,.09,.105],9),'linen','lowerarm_'+S,.1)
        m.add(tube([(q*.62,Y,-.065),(q*.76,Y,-.065)],[.03,.028],6),'bone','lowerarm_'+S,.0); m.add(ell((q*.80,Y,-.06),(.055,.04,.05)),'bone','hand_'+S,.2)
        m.add(ell((q*.19,Y+.07,-.05),(.09,.045,.09)),'wax','upperarm_'+S,-1.6)
        for k in range(4): x=q*(.12+.055*k); z=-.05+.07*np.sin(k*2.1); m.add(tube([(x,Y+.06,z+.10),(x*1.04,Y-.04-.05*(k%3),z+.13)],[.022,.006],5),'wax','upperarm_'+S,.8)
    claws(m,.12,.014,'bone',.3)
    m.part='head'; h=H0+(0,-.01,.05); m.add(ell(h+(0,0,0),(.10,.135,.115)),'bone','Head',-.3); m.add(slab([(-.10,-.01),(.10,-.01),(.10,.045),(-.10,.045)],.03,h+(0,.01,.10)),'rust','Head',-.8)       # blindfold
    m.add(ell(h+(0,-.085,.10),(.035,.02,.02)),'ink','Head'); hood(m,h+(0,.0,-.03),(.15,.18,.17),'linen',bias=.6,peak=.02)
    m.add(tube([h+(.23*np.sin(t),.20,.21*np.cos(t)) for t in np.linspace(0,2*np.pi,21)],[.018]*21,5),'iron','Head',2.6)
    for k in range(3): t=k*np.pi/3; m.add(tube([h+(.23*np.sin(t),.20,.21*np.cos(t)),h+(0,.22,0),h+(-.23*np.sin(t),.20,-.21*np.cos(t))],[.014]*3,5),'iron','Head',2.2)
    CANDLES.clear()
    for k in range(6): t=k*np.pi/3+.3; q=.10+.05*(k*2%3); p=h+(.23*np.sin(t),.20,.21*np.cos(t)); m.add(tube([p,p+(0,q,0)],[.032,.028],6),'wax','Head',.6); CANDLES.append([round(float(x),3) for x in p+(0,q,0)])
    p=h+(0,.21,0); m.add(tube([p,p+(0,.26,0)],[.042,.036],7),'wax','Head',.8); CANDLES.append([round(float(x),3) for x in p+(0,.26,0)])
    m.save()
def snuffer(m):      # long pole with a burning cage
    m.add(cap((0,-.80,0),(0,.90,0),.022,.022),'iron',bias=2.4); m.add(tube([(0,.90,0),(0,1.02,.06),(0,1.04,.16),(0,.96,.20)],[.022,.02,.02,.016],6),'iron',bias=2.6)
    c=A([0,.80,.20]); m.add(ell(c,(.045,.06,.045)),'fire',bias=2.0); [m.add(tube([c+(.02*np.sin(a),.13,.02*np.cos(a)),c+(.085*np.sin(a),.0,.085*np.cos(a)),c+(.03*np.sin(a),-.12,.03*np.cos(a))],[.014]*3,4),'iron',bias=2.2) for a in np.linspace(0,2*np.pi,6,endpoint=False)]
def bell(m):         # the warden's hand bell: grip at the origin, mouth down (-y)
    m.add(cap((0,-.07,0),(0,.07,0),.022,.026),'leather',bias=1.6); m.add(tube([(0,-.09,0),(0,-.13,0),(0,-.20,0),(0,-.27,0),(0,-.30,0)],[.03,.075,.095,.13,.145],12),'gold',bias=.4); m.add(tube([(.145*np.sin(t),-.30,.145*np.cos(t)) for t in np.linspace(0,6.28,15)],[.016]*15,5),'gold',bias=1.4); m.add(ell((0,-.31,0),(.04,.04,.04)),'iron',bias=1)
def bowl(m,full=False):  # the sin-eater's bowl: turned wood, the middle at the origin, open to +y; and what is in it
    m.add(tube([(0,-.115,0),(0,-.10,0),(0,-.085,0),(0,-.03,0),(0,.04,0),(0,.085,0),(0,.095,0),(0,.085,0),(0,.02,0),(0,-.06,0)],[.05,.085,.115,.175,.205,.215,.205,.185,.15,.06],14),'wicker',bias=.6)
    m.add(tube([(.21*np.sin(t),.088,.21*np.cos(t)) for t in np.linspace(0,2*np.pi,17)],[.016]*17,5),'wheat',bias=.4)
    if full: m.add(ell((0,.075,0),(.185,.03,.185)),'plumcloth',bias=.9); m.add(tube([(.165*np.sin(t),.092,.165*np.cos(t)) for t in np.linspace(0,2*np.pi,15)],[.012]*15,4),'shell',bias=1.6)
def feast_table(m):  # 1.1 m of a long table laid for the dead, along x
    m.add(cube((0,.74,0),(.55,.035,.40),bev=.01),'wax',bias=.5); m.add(cube((0,.60,.39),(.55,.13,.012),bev=.004),'wax',bias=.4); m.add(cube((0,.60,-.39),(.55,.13,.012),bev=.004),'wax',bias=.2)
    for x in (-.42,-.14,.14,.42): m.add(slab([(-.13,0),(.13,0),(0,-.16)],.02,(x,.48,.39)),'gold',bias=.2,flat=True)
    for x in (-.40,.40): m.add(cap((x,0,0),(x,.70,0),.05,.06,7),'wax',bias=-.4)
    m.add(tube([(-.26,.775,.14),(-.26,.79,.14),(-.26,.80,.14)],[.02,.12,.13],9),'gold',bias=.6); m.add(tube([(.26,.775,-.14),(.26,.79,-.14),(.26,.80,-.14)],[.02,.12,.13],9),'gold',bias=.6)
    m.add(cap((0,.77,0),(0,.96,0),.03,.026,6),'wax',bias=1.2); m.add(ell((0,1.02,0),(.028,.06,.028)),'fire',bias=2.)
def feast_arm(m):    # who sat there: a sleeve, a hand, a cup held up; the hand at the origin
    m.add(tube([(0,-.62,.10),(0,-.34,.05),(0,-.08,0)],[.14,.09,.05],8),'wax',bias=.2); m.add(ell((0,0,0),(.055,.065,.055)),'shell',bias=.8)
    m.add(tube([(0,.03,0),(0,.05,0),(0,.10,0),(0,.13,0),(0,.20,0),(0,.29,0)],[.075,.03,.025,.08,.105,.11],9),'gold',bias=1.)
def weapon(name,build,cull=False): m=Model(name); m.skinned=False; build(m); m.save(cull)
def sword(m):        # grip at the origin, blade along +y, edge along z
    L=1.52; m.add(slab([(-.075,.17),(.075,.17),(.088,.30),(.070,L-.22),(0,L),(-.070,L-.22),(-.088,.30)],.026,e=(0,90,0),bevel=.45),'steel',bias=.8,flat=True)
    m.add(slab([(-.018,.2),(.018,.2),(.014,L*.6),(-.014,L*.6)],.032,e=(0,90,0)),'iron',bias=.8,flat=True)
    m.add(tube([(0,.22,-.27),(0,.15,-.12),(0,.14,0),(0,.15,.12),(0,.22,.27)],[.004,.035,.045,.035,.004],7),'gold',bias=.2); m.add(cap((0,-.24,0),(0,.12,0),.026,.030),'leather',bias=1.2); m.add(ell((0,-.29,0),(.05,.055,.05)),'gold',bias=.6)
def cleaver(m):      # an executioner's slab of iron with a chain
    m.add(cap((0,-.42,0),(0,.35,0),.045,.05),'leather',bias=.8)
    m.add(slab([(-.10,.30),(.16,.28),(.34,.42),(.38,1.10),(.30,1.42),(.10,1.30),(-.06,1.36),(-.12,.9)],.045,e=(0,-90,0),bevel=.28),'iron',bias=1.3,flat=True)
    m.add(slab([(.25,.44),(.345,.46),(.38,1.10),(.30,1.40),(.25,1.1)],.018,e=(0,-90,0)),'steel',bias=.6,flat=True)
    for y in (.55,.80,1.05): m.add(ell((0,y,0),(.055,.03,.03)),'rust',bias=1.4)
    m.add(tube([(0,.34,-.12),(0,.34,.18)],[.05,.05],7),'rust',bias=1)
def sickle(m):
    m.add(cap((0,-.5,0),(0,.62,0),.024,.024),'leather',bias=1.4); a=np.linspace(0,2.3,12); O=[(-.36+.42*np.cos(t),.58+.34*np.sin(t)) for t in a]; I=[(-.36+.33*np.cos(t)-.02*t,.55+.27*np.sin(t)) for t in a[::-1]]
    Q=np.array(O+I); n=len(O)
    for i in range(n-1): m.add(slab([Q[i],Q[i+1],Q[2*n-2-i],Q[2*n-1-i]],.015,e=(0,90,0)),'steel',bias=-.2,flat=True)
def fclub(m): m.add(cap((0,-.18,0),(0,.62,0),.026,.03),'leather',bias=1.2); [m.add(tube([(0,.46+.07*k,0),(.13*np.sin(k*1.7),.50+.07*k,.13*np.cos(k*1.7))],[.024,.003],5),'iron',bias=2.6) for k in range(5)]; m.add(cap((0,.42,0),(0,.76,0),.055,.05),'iron',bias=1.8)
def halberd(m):
    m.add(cap((0,-.75,0),(0,.95,0),.024,.024),'leather',bias=1.4); m.add(slab([(.02,.56),(.10,.58),(.30,.48),(.33,.72),(.28,.92),(.10,.80),(.02,.82)],.02,e=(0,-90,0),bevel=.3),'steel',bias=-.4,flat=True)
    m.add(slab([(-.03,.9),(.03,.9),(.045,1.05),(0,1.35),(-.045,1.05)],.018,e=(0,90,0),bevel=.4),'steel',bias=.2,flat=True); m.add(tube([(0,.70,0),(0,.70,-.12),(0,.62,-.22)],[.03,.03,.003],5),'steel',bias=-.2)
def bonep(m): m.add(cap((0,-.12,0),(0,.12,0),.026,.026),'bone',bias=.3); [m.add(ell((s*.025,y,0),(.036,)*3),'bone',bias=.5) for s in (1,-1) for y in (.13,-.13)]
def skullp(m): m.add(ell((0,0,0),(.11,.12,.125)),'bone',bias=.4); m.add(ell((0,-.10,.05),(.07,.05,.07)),'bone',bias=.1); [m.add(ell((s*.045,-.005,.10),(.032,.035,.03)),'ink') for s in (1,-1)]
def rock(m): v,f=ell((0,0,0),(.13,.10,.12),pw=3,nu=8,nv=6); r=np.random.default_rng(5); v=v+r.normal(0,.014,v.shape); m.add((v,f),'stone',bias=.8,flat=True)
def blade(m):        # a lancet of light that stands up from the floor
    m.add(slab([(-.10,0),(.10,0),(.15,.35),(.10,1.75),(0,2.35),(-.10,1.75),(-.15,.35)],.05,bevel=.6),'soul',bias=1.2,flat=True); m.add(slab([(-.02,.2),(.02,.2),(.012,1.9),(-.012,1.9)],.07),'soul',bias=2.4,flat=True)
    m.add(slab([(-.34,.40),(0,.30),(.34,.40),(.36,.50),(0,.42),(-.36,.50)],.05,bevel=.2),'soul',bias=.2,flat=True)
def angel(m):
    """the Vigil: a hooded, winged reaper of cold light, sword point down; origin at the floor"""
    S='soul'; V,F=skirt([(2.35,.18,.16,0),(2.05,.44,.27,0),(1.6,.34,.26,.02),(1.1,.38,.30,.02),(.5,.55,.42,.0),(.0,.72,.55,-.05)],28)
    for i in range(28): V[5*28+i,1]+=[0,.30,.08,.5,.15,.38][i%6]
    m.add((V,F),S,bias=-1.4)
    for i in range(9): a=-1.2+.3*i; m.add(tube([(np.sin(a)*.33,1.55,np.cos(a)*.27),(np.sin(a)*.42,.9,np.cos(a)*.34),(np.sin(a)*.62,.25,np.cos(a)*.47)],[.02,.035,.005],5),S,bias=.4)
    h=A([0,2.62,.10]); T=rot((-34,0,0)); O=A([0,0,0]); q_=dict(M=(T,h)); old=m.add
    m.add=lambda *a,**k: old(*a,**{**k,**q_})
    m.add(ell((0,-.02,.0),(.20,.25,.18)),'ink'); m.add(ell((0,.0,.10),(.135,.15,.11)),S,bias=1.9); m.add(ell((0,-.15,.13),(.085,.085,.075)),S,bias=1.2)
    for q in (1,-1): m.add(ell((q*.056,-.01,.195),(.046,.052,.05)),'ink'); m.add(tube([(q*.02,.075,.21),(q*.11,.06,.18)],[.018,.012],5),S,bias=2.6)
    m.add(ell((0,-.075,.215),(.018,.032,.03)),'ink'); m.add(ell((0,-.150,.200),(.058,.014,.03)),'ink')
    hood(m,(0,.02,-.03),(.27,.32,.29),S,'pelvis',bias=-.6,peak=.12); m.add(tube([(.235*np.sin(a),.02+.30*np.cos(a)-.03,.10+.02*np.cos(a)) for a in np.linspace(-2.5,2.5,19)],[.028]*19,6),S,bias=1.6)
    m.add=old
    for i,y in enumerate((1.98,1.86,1.74)):
        for q in (1,-1): m.add(tube([(q*.03,y,.30),(q*.17,y+.03,.31),(q*.33,y+.10,.16)],[.022,.026,.010],5),S,bias=1.9)
    for k in range(9): a=-1.35+.3375*k; m.add(tube([h+(np.sin(a)*.42,.12+np.cos(a)*.42,-.12),h+(np.sin(a)*(.58+.10*(k%2==0)),.12+np.cos(a)*(.58+.12*(k%2==0)),-.12)],[.026,.004],5),S,bias=2.4)
    m.add(tube([h+(np.sin(a)*.42,.12+np.cos(a)*.42,-.12) for a in np.linspace(-1.5,1.5,17)],[.022]*17,5),S,bias=2.4)
    for q in (1,-1):       # arms to the hilt, wings of long blades
        m.add(tube([(q*.36,2.10,.0),(q*.46,1.72,.22),(q*.10,1.62,.52)],[.13,.13,.12],8),S,bias=-.6); m.add(ell((q*.05,1.62,.56),(.08,.07,.07)),S,bias=2.0)
        root=A([q*.20,2.05,-.22]); wrist=A([q*1.25,3.05,-.45]); tip=A([q*1.9,3.0,-.5])
        m.add(tube([root,A([q*.75,2.75,-.38]),wrist,tip],[.09,.10,.075,.02],7),S,bias=1.4)
        for k in range(11):
            u=k/10; b=root+(wrist-root)*min(1,u*1.35)+(tip-wrist)*max(0,(u*1.35-1)/.35); L=.75+1.25*np.sin(u*2.2+.35); d=A([q*(.12+.62*u**1.4),-1+.35*u**2,-.02]); d/=np.linalg.norm(d); n=A([d[1],-d[0],0]); w=.085
            P=[b+n*w*.6,b+d*L*.55+n*w,b+d*L,b+d*L*.6-n*w,b-n*w*.6]; m.add((A([p+(0,0,-.03*(k%2)) for p in P]),A([[0,1,4],[1,3,4],[1,2,3]])),S,bias=[-.9,.2][k%2],flat=True)
            m.add(tube([b,b+d*L*.92],[.016,.004],4),S,bias=1.9)
    m.add(slab([(-.085,1.45),(.085,1.45),(.075,.25),(0,-.10),(-.075,.25)],.03,(0,0,.60),bevel=.5),S,bias=1.9,flat=True); m.add(slab([(-.36,1.52),(0,1.44),(.36,1.52),(.34,1.60),(0,1.54),(-.34,1.60)],.05,(0,0,.60)),S,bias=1.2,flat=True); m.add(cap((0,1.55,.60),(0,1.90,.60),.035,.035),S,bias=.6); m.add(ell((0,1.95,.60),(.06,.06,.06)),S,bias=2)
if __name__=='__main__':
    [fodder(v) for v in 'abc']; brute(); pallbearer(); candler(); json.dump(CANDLES,open(D+'candler_wicks.json','w'))
    for n,b in dict(wheel=wheel,wheel_lit=lambda m:wheel(m,True),lid=lid,maul=maul,snuffer=snuffer,bell=bell,bowl=bowl,bowl_full=lambda m:bowl(m,True),feast_table=feast_table,feast_arm=feast_arm,sickle=sickle,fclub=fclub,halberd=halberd,bone=bonep,skull=skullp,rock=rock,blade=blade,angel=angel).items(): weapon(n,b)
