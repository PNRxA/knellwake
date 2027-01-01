"""The makings of Rowanfall that walk: every figure is a handful of stiff parts, each modelled round its own joint (limbs hang down along -y, +z is forward).
view/beast.rs puts them together and moves them; nothing here has a skeleton."""
import numpy as np
from kit import *
from figures import weapon
A=np.array; PI=np.pi
def basket(m,pts,ra,rb,up=(0,1,0),nu=18,ramp='wicker',step=.06,holes=0.,seed=0,bias=0.,lining='ink',ends=True):
    """wickerwork round a line: ribs along it, withies over and under. ra = half width, rb = half height at each point; holes = part of the weave that has come out"""
    pts=A(pts,float); g=np.random.default_rng(seed); t=np.concatenate([[0],np.cumsum(np.linalg.norm(np.diff(pts,axis=0),axis=1))]); n=max(3,int(t[-1]/step)); u=np.linspace(0,t[-1],n+1); P=np.stack([np.interp(u,t,pts[:,k]) for k in range(3)],1)
    ra,rb=np.interp(u,t,A(ra)*np.ones(len(t))),np.interp(u,t,A(rb)*np.ones(len(t))); V=[];up=A(up,float)
    for i in range(n+1):
        d=P[min(i+1,n)]-P[max(i-1,0)]; d/=np.linalg.norm(d); b=up-d*(up@d); b/=np.linalg.norm(b); a=np.cross(b,d); V.append([P[i]+ra[i]*np.cos(q)*a+rb[i]*np.sin(q)*b for q in np.linspace(0,2*PI,nu,endpoint=False)])
    V=A(V); G=({},{},{}); L=([],[],[]); hole=g.random((n,nu))<holes
    for i in range(n):
        c=(P[i]+P[i+1])/2
        for j in range(nu):
            if hole[i,j]: continue
            over=(i+j)%2; k=0 if over else (1 if i%5 else 2); q=A([V[i,j],V[i,(j+1)%nu],V[i+1,(j+1)%nu],V[i+1,j]]); o=q.mean(0)-c; o/=np.linalg.norm(o)+1e-9; q=q+o*(.022 if over else -.004); L[k].append(q)
    for k,b in ((0,.75),(1,-1.0),(2,-.2)):
        if L[k]: Q=A(L[k]).reshape(-1,3); f=[[4*i,4*i+1,4*i+2] for i in range(len(L[k]))]+[[4*i,4*i+2,4*i+3] for i in range(len(L[k]))]; out(m,Q,f,P,ramp,b+bias)
    if lining: m.add(tube(P[1:-1] if n>3 else P,np.minimum(ra,rb)[1:-1]*.86 if n>3 else np.minimum(ra,rb)*.8,10),lining,bias=.5)
    if ends:
        for i,s in ((0,1),(n,1)): m.add(tube([V[i,j%nu] for j in range(nu+1)],[.028]*(nu+1),5),ramp,bias=1.0+bias)
def out(m,V,F,P,ramp,bias):
    """add quads with their normals pointing away from the middle line"""
    V=A(V); F=A(F); c=V[F].mean(1); near=P[np.argmin(np.linalg.norm(c[:,None]-P[None],axis=2),axis=1)]; fn=np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]); s=(fn*(c-near)).sum(1)<0; F[s]=F[s][:,::-1]
    fn[s]*=-1; N=np.zeros_like(V); [np.add.at(N,F[:,k],fn) for k in range(3)]; N/=np.linalg.norm(N,axis=1,keepdims=True)+1e-9
    m.V.append(V); m.N.append(N); m.U.append(np.tile([RAMP[ramp],bias],(len(V),1))); m.B.append(np.zeros((len(V),4),int)); w=np.zeros((len(V),4)); w[:,0]=1; m.W.append(w); m.parts.append(['body','pelvis',m.n_i(),F.size]); m.F.append(F+m.n); m.n+=len(V)
def stalks(m,c,r0,r1,y0,y1,n,seed=0,ramp='straw',th=.02,sq=1.,bias=0.,bend=.05):
    """straws round a middle, from radius r0 at y0 to r1 at y1"""
    g=np.random.default_rng(seed); c=A(c,float)
    for i in range(n): a=2*PI*(i+g.uniform(-.4,.4))/n; q=g.uniform(.85,1.12); d=A([np.sin(a),0,np.cos(a)*sq]); m.add(tube([c+d*r0+(0,y0,0),c+d*(r0+r1)*.5+(0,(y0+y1)/2,0)+g.normal(0,bend*.3,3),c+d*r1*q+(0,y0+(y1-y0)*q,0)],[th*1.2,th*1.1,th*.3],4),ramp,bias=bias+g.choice([-1.4,-.5,.2,.9]))
def band(m,c,r,ramp='red',th=.03,sq=1.,bias=0.): m.add(tube([(c[0]+r*np.sin(t),c[1]+.012*np.sin(3*t),c[2]+r*np.cos(t)*sq) for t in np.linspace(0,2*PI,17)],[th]*17,5),ramp,bias=bias)
def patch(m,p,w,h,e,ramp,bias=.4): m.add(cube(p,(w,h,.012),e,bev=.1),ramp,bias=bias); [m.add(tube([A(p)+rot(e)@A([sx*w,sy*h*.6,.015]),A(p)+rot(e)@A([sx*w*1.35,sy*h*.6,.012])],[.010]*2,4),'ink',bias=3) for sx in (1,-1) for sy in (1,-1)]
# ------------------------------------------------------------------------------------------------ Stookling: a sheaf that got up. Origin between the feet
def st_body(m):
    m.add(tube([(0,.10,0),(0,.30,0),(0,.46,0),(0,.62,0),(0,.80,.02)],[.235,.185,.125,.165,.10],12),'must',bias=-1.8)
    stalks(m,(0,0,0),.13,.35,.44,.03,28,1,ramp='must',th=.028,bias=-1.3); stalks(m,(0,0,0),.12,.20,.46,.10,14,2,th=.024,bias=.5); stalks(m,(0,0,0),.11,.27,.46,.88,26,3,th=.026,bias=.3); stalks(m,(0,0,0),.06,.10,.6,1.0,9,4,th=.022,bias=.9)
    g=np.random.default_rng(5)
    for i in range(13): a=2*PI*i/13; r=.27+.05*(i%2); m.add(ell((np.sin(a)*r,.90+.03*(i%3),np.cos(a)*r),(.028,.070,.028),(np.degrees(np.cos(a))*1.1,0,-np.degrees(np.sin(a))*1.1)),'gold' if i%4 else 'straw',bias=g.uniform(-.3,.9))
    band(m,(0,.45,0),.150,'red',.036,bias=.8); m.add(tube([(.05,.45,.15),(.16,.36,.21),(.20,.26,.19)],[.03,.026,.006],5),'red',bias=.2); m.add(tube([(-.02,.45,.15),(-.10,.34,.23),(-.09,.24,.22)],[.03,.024,.006],5),'red',bias=.6)
    for s in (1,-1): m.add(ell((s*.066,.655,.146),(.050,.026,.035),(0,0,s*-24)),'ink')
    m.add(ell((0,.50,.150),(.022,.030,.03)),'ink')
    for s in (1,-1): m.add(tube([(s*.13,.50,.02),(s*.27,.43,.10),(s*.30,.33,.21)],[.04,.032,.026],6),'straw',bias=-.2); [m.add(tube([(s*.30,.33,.21),(s*(.30+.05*k),.25+.01*k,.27-.02*abs(k))],[.014,.004],4),'straw',bias=.8) for k in (-1,0,1)]
def st_leg(m): m.add(tube([(0,.02,0),(0,-.10,.01),(0,-.19,0)],[.050,.040,.035],6),'must',bias=-1.2); band(m,(0,-.09,.005),.046,'sack',.014); m.add(ell((0,-.205,.035),(.055,.032,.085)),'straw',bias=.3)
# ------------------------------------------------------------------------------------------------ Hurdle Ram: hurdles set up like a tent on four posts. Origin = middle of the back, 0.95 above the floor
def weave_panel(m,o,ex,ey,w,h,seed=0,ramp='wicker'):
    """a hurdle in the plane of ex, ey"""
    o,ex,ey=A(o,float),A(ex,float),A(ey,float); ez=np.cross(ex,ey); n=max(3,int(w/.17)); rows=int(h/.062); g=np.random.default_rng(seed); P=lambda x,y,z:o+ex*x+ey*y+ez*z
    m.add((A([P(-w/2,0,-.01),P(w/2,0,-.01),P(w/2,h,-.01),P(-w/2,h,-.01),P(-w/2,0,.01),P(w/2,0,.01),P(w/2,h,.01),P(-w/2,h,.01)]),A([[0,1,2],[0,2,3],[4,5,6],[4,6,7]])),'ink',bias=1.)
    for i in range(n+1): x=-w/2+w*i/n; m.add(tube([P(x,-.10,0),P(x,h+.13+g.uniform(-.05,.09),0)],[.030,.022],5),ramp,bias=.9)
    for j in range(rows):
        y=(j+.5)*h/rows; e=.07+g.uniform(0,.06); xs=np.linspace(-w/2-e,w/2+e,2*n+1); m.add(tube([P(x,y,.030*(1 if (i//1+j)%2 else -1)) for i,x in enumerate(xs)],[.027]*len(xs),4),ramp,bias=[.4,-.6,.0,-.9][j%4]+g.uniform(-.2,.2))
def hr_body(m):
    for s in (1,-1): th=np.radians(26); weave_panel(m,(s*.40,-.42,0),(0,0,s),(-s*np.sin(th),np.cos(th),0),1.42,.76,seed=3+s)
    for z in (.74,-.74): m.add(tube([(.36,-.36,z*.96),(0,.40,z),(-.36,-.36,z*.96)],[.035,.045,.035],6),'wood',bias=.8)
    m.add(tube([(0,.36,.82),(.01,.41,0),(0,.35,-.84)],[.052,.058,.045],7),'wood',bias=1.1); [band(m,(0,.37,z),.075,'sack',.022,bias=.4) for z in (.70,.0,-.70)]
    g=np.random.default_rng(8)
    for _ in range(46): z=g.uniform(-.75,.72); s=g.choice([1,-1]); y=g.uniform(-.1,.44); x=s*(.40-(y+.42)*.44+.03); m.add(tube([(x*.8,y,z),(x+s*.07,y+.02,z-.06),(x+s*.12,y-.10,z-.13)],[.016,.018,.004],4),'straw' if g.random()<.7 else 'grass',bias=g.uniform(-.8,.8))
    m.add(ell((0,-.08,0),(.24,.30,.62)),'ink',bias=1)
def hr_head(m):          # origin at the neck, looks along +z
    basket(m,[(0,.0,-.18),(0,.02,.06),(0,-.04,.30),(0,-.12,.50)],[.21,.24,.19,.11],[.20,.26,.20,.12],nu=16,seed=2,step=.055); m.add(ell((0,.03,.23),(.23,.20,.10),(-28,0,0),pw=3),'wood',bias=.7); band(m,(0,-.10,.44),.135,'rust',.025)
    for s in (1,-1):
        P=[]; 
        for k in range(24): t=k/23; a=.5+t*5.6; r=.32*(1-t*.62); P.append((s*(.20+.24*t),.12+r*np.sin(a+.6),-.14+r*np.cos(a+.6)*1.0))
        m.add(tube(P,[.092*(1-.78*k/23) for k in range(24)],8),'wicker',bias=.3); [m.add(tube([A(P[k])+(0,0,0),A(P[k+1])],[.098*(1-.78*k/23)]*2,8),'wicker',bias=-1.4) for k in range(1,21,3)]
        m.add(ell((s*.150,.05,.31),(.04,.042,.05)),'ink'); m.add(ell((s*.160,.05,.335),(.020,.020,.028)),'ember',bias=.5); m.add(tube([(s*.2,.0,.0),(s*.34,-.06,.02),(s*.40,-.15,.03)],[.05,.045,.01],6),'sack',bias=-.3)
def hr_leg_u(m): m.add(tube([(0,.04,0),(0,-.22,.02),(0,-.42,0)],[.075,.062,.048],7),'wood',bias=.4); [band(m,(0,-.07-.07*k,.01),.075-.006*k,'wicker',.022,bias=[.6,-.5][k%2]) for k in range(4)]
def hr_leg_l(m): m.add(tube([(0,.02,0),(0,-.24,0),(0,-.42,0)],[.047,.034,.038],6),'wood',bias=.7); m.add(tube([(0,-.36,0),(0,-.46,.02)],[.055,.075],8),'iron',bias=1.6); band(m,(0,-.02,0),.05,'sack',.018)
def hr_tail(m): stalks(m,(0,0,0),.03,.09,.02,-.42,12,6,th=.018); band(m,(0,-.05,0),.045,'red',.018,bias=.5)
# ------------------------------------------------------------------------------------------------ Gleaner: a stork of a woman. Hips at the origin
def gl_torso(m):
    m.add(tube([(0,-.04,0),(0,.16,-.01),(0,.40,.02),(0,.60,.05),(0,.70,.06)],[.145,.105,.150,.165,.075],12),'plumcloth',bias=.2); m.add(tube([(0,.66,.05),(0,.80,.09)],[.052,.046],8),'sack',bias=-.4)
    V,F=skirt([(.18,.135,.12,0),(.0,.19,.165,0),(-.30,.27,.23,.0),(-.62,.34,.30,-.02)],26); [V.__setitem__((3*26+i,1),V[3*26+i,1]+[0,.10,.02,.16,.05][i%5]) for i in range(26)]; m.add((V,F),'plumcloth',bias=-.2)
    V,F=skirt([(.17,.145,.135,.01),(-.05,.195,.185,.01),(-.42,.27,.255,.01)],9,open_=(-52,52)); m.add((V,F),'linen',bias=1.8); patch(m,(.05,-.22,.235),.05,.06,(-10,12,8),'leafred'); patch(m,(-.09,-.08,.20),.04,.045,(-10,-20,-6),'sack',1.2)
    V,F=skirt([(.72,.08,.08,.05),(.64,.20,.165,.05),(.44,.255,.215,.04),(.34,.275,.235,.03)],22); [V.__setitem__((3*22+i,1),V[3*22+i,1]-[0,.07,.0,.11][i%4]) for i in range(22)]; m.add((V,F),'leafred',bias=-.9)
    stalks(m,(.0,.05,-.10),.05,.12,-.05,-.34,9,4,th=.02)
def gl_head(m):          # origin at the throat
    m.add(ell((0,.13,.03),(.095,.135,.11)),'sack',bias=-.3); m.add(tube([(0,.13,.12),(0,.09,.26),(0,.03,.36)],[.040,.030,.006],6),'wood',bias=1.8)     # a peg for a nose
    [m.add(ell((s*.045,.155,.118),(.025,.030,.02)),'ink') for s in (1,-1)]; m.add(tube([(-.045,.04,.115),(0,.03,.125),(.045,.045,.115)],[.011]*3,4),'ink')
    V,F=skirt([(.33,.03,.03,-.02),(.32,.105,.105,-.02),(.24,.155,.155,-.01),(.225,.16,.16,.0),(.20,.33,.31,.0),(.17,.42,.38,.0),(.185,.41,.37,.0)],28); [V.__setitem__((j*28+i,1),V[j*28+i,1]+[0,0,0,0,.02,.05,.05][j]*np.sin(2*PI*i/28*3+1)) for j in range(7) for i in range(28)]; V=V@rx(-24).T+(0,.03,-.05); m.add((V,F),'straw',bias=-.2); m.add((V*(.96,1,.96)+(0,-.022,0),F),'stubble',bias=-1.6)
    m.add(tube([(.165*np.sin(t),.255+.02-.41*.165*np.cos(t)*-1,-.15+.165*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.030]*17,5),'leafred',bias=-.2); m.add(tube([(-.15,.22,.05),(-.12,.02,.06),(0,-.04,.07),(.12,.02,.06),(.15,.22,.05)],[.018]*5,5),'leafred',bias=-.8)
def gl_leg_u(m): m.add(tube([(0,.03,0),(0,-.30,.01),(0,-.60,0)],[.072,.056,.046],8),'linen',bias=.6); [band(m,(0,-.14-.12*k,.005),.066-.004*k,'sack',.013,bias=.2) for k in range(4)]
def gl_leg_l(m):         # shin bound to a stilt that goes on far below the foot
    m.add(tube([(0,.03,0),(0,-.22,0),(0,-.38,.02)],[.047,.043,.034],7),'linen',bias=.6); m.add(ell((0,-.40,.06),(.045,.04,.10)),'leather',bias=.9); m.add(cube((0,-.455,.05),(.055,.02,.085)),'wood',bias=1.6); m.add(tube([(.0,.05,-.055),(.0,-.60,-.045),(0,-1.18,0)],[.030,.034,.028],6),'wood',bias=1.5); m.add(tube([(0,-1.08,0),(0,-1.20,0)],[.036,.042],7),'iron',bias=1.6); [band(m,(0,y,-.02),.064,'sack',.018,bias=.5) for y in (-.05,-.18,-.31)]
def gl_arm_u(m): m.add(tube([(0,.02,0),(0,-.25,0),(0,-.48,0)],[.062,.050,.040],7),'plumcloth',bias=.3)
def gl_arm_l(m): m.add(tube([(0,.02,0),(0,-.08,0),(0,-.24,0)],[.055,.062,.045],7),'plumcloth',bias=-.2); m.add(tube([(0,-.20,0),(0,-.48,0)],[.028,.024],6),'sack',bias=-.6); m.add(ell((0,-.53,.02),(.036,.055,.035)),'sack',bias=-.2); [m.add(tube([(.012*k,-.55,.03),(.022*k,-.63,.055),(.02*k,-.66,.02)],[.014,.012,.005],4),'sack',bias=.3) for k in (-1.5,-.5,.5,1.5)]
def gl_rake(m):          # grip at the origin, head at -y
    m.add(tube([(0,.95,0),(0,-.6,.0),(0,-2.10,0)],[.022,.026,.030],6),'wood',bias=1.3); m.add(cube((0,-2.12,0),(.44,.035,.035)),'wood',bias=1.0); [m.add(tube([(x,-2.12,0),(x*1.02,-2.14,.16),(x*1.03,-2.08,.29)],[.024,.020,.004],5),'iron',bias=2.6) for x in np.linspace(-.40,.40,8)]; [m.add(tube([(0,-1.75,0),(s*.25,-2.10,0)],[.016]*2,5),'wood',bias=.6) for s in (1,-1)]; band(m,(0,-1.75,0),.04,'red',.018,bias=.4)
# ------------------------------------------------------------------------------------------------ Pressman: an apple press that walks. Origin = middle of the cage, 1.0 above the floor
def pm_body(m):
    m.add(tube([(0,-.36,0),(0,.30,0)],[.41,.45],14),'ink',bias=2); g=np.random.default_rng(4)
    for k in range(120): a=g.uniform(0,2*PI); y=g.uniform(-.30,.30); r=.405+.04*(y+.36); m.add(ell((np.sin(a)*r,y,np.cos(a)*r),(.062,.058,.062),nu=8,nv=6),'apple',bias=g.uniform(-1.4,.8))
    for i in range(20): a=2*PI*i/20; r0,r1=.455,.50; e=(0,np.degrees(a),0); m.add(tube([(np.sin(a)*r0,-.40,np.cos(a)*r0),(np.sin(a)*(r1+.01),-.02,np.cos(a)*(r1+.01)),(np.sin(a)*r1,.36,np.cos(a)*r1)],[.030,.034,.030],5),'wood',bias=[.9,.2,1.4,.6][i%4])
    for y,r in ((-.29,.49),(.02,.535),(.27,.525)): band(m,(0,y,0),r,'iron',.034,bias=.3)
    m.add(tube([(0,-.36,0),(0,-.43,0),(0,-.47,0)],[.50,.54,.50],18),'wood',bias=.4); m.add(tube([(.0,-.42,.46),(0,-.46,.62),(0,-.51,.66)],[.07,.06,.05],7),'wood',bias=1.2); m.add(tube([(0,-.50,.655),(0,-.62,.67)],[.030,.012],5),'must',bias=1.4)
    for s in (1,-1): m.add(cube((s*.50,.28,-.05),(.075,.52,.085),(0,0,s*-2),bev=.1),'wood',bias=1.0); m.add(ell((s*.53,.38,-.03),(.17,.15,.17)),'leather',bias=.8)      # posts of the press are his shoulders
    m.add(cube((0,.82,-.05),(.66,.095,.12),(0,0,2),bev=.12),'wood',bias=1.3); [m.add(tube([(s*.5,.70,-.17),(s*.5,.93,-.17),(s*.5,.93,.07),(s*.5,.70,.07)],[.022]*4,5),'iron',bias=2) for s in (1,-1)]
    for s in (1,-1): m.add(tube([(s*.18,-.45,0),(s*.24,-.54,0)],[.17,.13],8),'leather',bias=.2)
def pm_screw(m):         # turns and sinks
    m.add(tube([(0,-.52,0),(0,.42,0)],[.062,.062],8),'wood',bias=.6); [m.add(tube([(.080*np.cos(t),-.45+.05*k+t*.008,.080*np.sin(t)) for t in np.linspace(0,2*PI,11)],[.020]*11,4),'wood',bias=1.8) for k in range(16)]; m.add(tube([(-.40,.40,0),(.40,.44,0)],[.034,.034],6),'iron',bias=.8); [m.add(ell((s*.40,.42+s*.02,0),(.055,.055,.055)),'iron',bias=1.0) for s in (1,-1)]; m.add(tube([(0,-.52,0),(0,-.57,0)],[.36,.36],16),'wood',bias=1.2)
def pm_head(m):          # sits low in front of the screw
    m.add(ell((0,.10,.02),(.175,.185,.165),pw=2.4),'sack',bias=.2); m.add(tube([(0,.27,.0),(.03,.36,-.03),(.08,.40,-.06)],[.10,.045,.07],8),'sack',bias=.6); band(m,(.02,.315,-.015),.065,'red',.022,bias=.4); [m.add(ell((s*.068,.135,.155),(.034,.030,.025),(0,0,s*-16)),'ink') for s in (1,-1)]
    m.add(tube([(0,.055,.14),(0,.035,.28)],[.036,.030],7),'wood',bias=1.7); m.add(tube([(0,.105,.24),(0,.02,.24)],[.018,.018],5),'iron',bias=2); m.add(ell((0,.005,.285),(.022,.04,.022)),'must',bias=1.6); V,F=skirt([(.0,.17,.17,0),(-.07,.23,.21,0),(-.14,.25,.23,0)],16); m.add((V,F),'sack',bias=-.4)
def pm_arm_u(m): m.add(tube([(0,.05,0),(0,-.10,0),(0,-.30,0),(0,-.36,0)],[.125,.150,.115,.09],9),'linen',bias=1.7); band(m,(0,-.33,0),.112,'linen',.035,bias=2.6)
def pm_arm_l(m): m.add(tube([(0,.03,0),(0,-.15,.01),(0,-.33,0)],[.088,.108,.078],8),'sack',bias=-.5); band(m,(0,-.29,0),.090,'leather',.030,bias=.8); m.add(ell((0,-.42,.01),(.105,.115,.10),pw=2.6),'sack',bias=-.1); [m.add(ell((.040*k,-.49,.055),(.024,.05,.045)),'sack',bias=.3) for k in (-1.5,-.5,.5,1.5)]; m.add(ell((.10,-.40,.05),(.035,.06,.035)),'sack',bias=.4)
def pm_leg_u(m): m.add(tube([(0,.06,0),(0,-.14,.02),(0,-.28,0)],[.150,.140,.10],9),'leather',bias=.6)
def pm_leg_l(m): m.add(tube([(0,.03,0),(0,-.12,0),(0,-.22,0)],[.10,.095,.08],8),'linen',bias=.8); m.add(ell((0,-.26,.07),(.105,.085,.19),pw=2.5),'wood',bias=1.5); m.add(tube([(0,-.25,.23),(0,-.19,.32)],[.06,.01],6),'wood',bias=1.9); band(m,(0,-.17,0),.095,'red',.02,bias=.2)
def pm_cask(m):          # standing on end, origin in the middle
    m.add(tube([(0,-.24,0),(0,-.12,0),(0,.0,0),(0,.12,0),(0,.24,0)],[.155,.195,.205,.195,.155],14),'wood',bias=1.0)
    for y,r in ((-.19,.182),(-.08,.207),(.08,.207),(.19,.182)): band(m,(0,y,0),r,'iron',.020,bias=.3)
    for s in (1,-1): m.add(tube([(0,s*.22,0),(0,s*.235,0)],[.13,.13],12),'wood',bias=.1)
    m.add(ell((0,0,.205),(.03,.03,.02)),'must',bias=1.5)
# ------------------------------------------------------------------------------------------------ Rookwife. Origin on the floor
def feathers(m,c,rings,ramp,seed,L=.26,w=.05,sq=1.,tilt=.20,gap=0.):
    """rows of feathers that overlap like slates; rings = (y, radius, number)"""
    g=np.random.default_rng(seed); c=A(c,float)
    for k,(y,r,n) in enumerate(rings):
        for i in range(n):
            a=2*PI*(i+.5*(k%2)+g.uniform(-.12,.12))/n; d=A([np.sin(a),0,np.cos(a)*sq])
            if np.cos(a)>1-gap*(1.6-y): continue
            l=L*g.uniform(.85,1.2); p=c+d*r+(0,y,0); m.add(tube([p,p+d*l*tilt+(0,-l*.55,0),p+d*l*(tilt*1.7+.05)+(0,-l,0)],[w*.55,w,w*.12],5,flat=.35,up=d),ramp,bias=g.choice([-.6,0,.3,1.4],p=[.3,.3,.3,.1]))
def rw_cloak(m):
    m.add(tube([(0,.10,.10),(0,.60,.16),(0,1.10,.13),(0,1.34,.08)],[.40,.30,.18,.11],12),'plumcloth',bias=.8); V,F=skirt([(1.42,.11,.12,.02),(1.30,.27,.24,.0),(1.02,.38,.33,-.03),(.60,.46,.42,-.05),(.22,.56,.52,-.06)],20,open_=(24,336)); m.add((V,F),'black',bias=.5)
    feathers(m,(0,0,-.03),[(.42,.51,24),(.60,.47,22),(.78,.43,20),(.94,.40,18),(1.08,.37,17),(1.20,.33,15),(1.30,.27,13)],'rook',3,L=.30,w=.062,sq=.92,gap=.16); feathers(m,(0,0,.0),[(1.40,.15,12),(1.45,.12,10)],'rook',5,L=.17,w=.045,tilt=.75)
def rw_body(m):          # what is left when the rooks are away: a wicker cage under a thin dress
    basket(m,[(0,.16,-.02),(0,.55,-.02),(0,.95,.0),(0,1.12,.01)],[.40,.30,.17,.13],[.38,.28,.15,.12],up=(0,0,1),nu=16,step=.10,holes=.30,seed=6,lining=None); m.add(tube([(0,1.0,0),(0,1.2,.0),(0,1.36,.02)],[.13,.16,.10],10),'plumcloth',bias=.6); m.add(tube([(0,.3,0),(0,1.1,0)],[.04,.05],6),'wood',bias=.2); stalks(m,(0,0,0),.17,.42,1.0,.10,15,3,ramp='plumcloth',th=.034)
def rw_head(m):          # origin at the throat: a long pale face, a shawl knotted under the chin, a beak-shaped brim
    m.add(ell((0,.15,.06),(.105,.155,.105),(-14,0,0)),'bone',bias=.6); m.add(ell((0,.045,.115),(.055,.05,.05)),'bone',bias=.4)
    for s in (1,-1): m.add(ell((s*.045,.185,.142),(.032,.040,.024),(-14,0,s*-10)),'ink'); m.add(ell((s*.046,.183,.165),(.011,.012,.010)),'gold',bias=1.5); m.add(tube([(s*.05,.10,.150),(s*.055,.03,.140)],[.010,.004],4),'ink')
    m.add(tube([(0,.17,.155),(0,.13,.21),(0,.10,.20)],[.018,.017,.010],5),'bone',bias=.9); m.add(tube([(-.030,.062,.160),(.030,.062,.160)],[.012]*2,4),'red',bias=-.4)
    V=[];n=19
    for (x,y,z) in ((.125,.135,-.10),(.180,.205,-.04),(.185,.215,.05),(.165,.200,.13)):
        for i in range(n): a=np.radians(-155+310*i/(n-1)); V.append((x*np.sin(a),.16+y*np.cos(a),z+.05*max(0,np.cos(a))))
    m.add((A(V),grid(n,4,False)),'plumcloth',bias=.4); m.add(ell((0,.18,-.07),(.155,.19,.13)),'plumcloth',bias=.0); m.add(tube([V[3*n+i] for i in range(n)],[.026]*n,5),'red',bias=.3); m.add(tube([(-.10,-.02,.13),(0,-.05,.18),(.10,-.02,.13)],[.05,.055,.05],7),'plumcloth',bias=.9)
    for s in (1,-1): m.add(tube([(s*.03,-.06,.19),(s*.07,-.16,.23),(s*.08,-.25,.25)],[.034,.032,.008],6),'plumcloth',bias=.8); m.add(tube([(s*.10,.05,.12),(s*.17,-.10,.18),(s*.15,-.30,.24),(s*.16,-.42,.24)],[.040,.040,.032,.006],6),'straw',bias=.6); band(m,(s*.15,-.31,.24),.040,'red',.016,bias=.4)
def rw_arm(m):           # a long sleeve that ends in feathers and a thin hand
    m.add(tube([(0,.03,0),(0,-.26,.0),(0,-.50,.0)],[.062,.055,.075],7),'blueblack',bias=.6); feathers(m,(0,-.14,0),[(0,.05,7),(-.13,.05,8),(-.26,.055,8)],'rook',9,L=.22,w=.045,tilt=.35); m.add(tube([(0,-.45,0),(0,-.62,.0)],[.034,.030],6),'bone',bias=-.8); m.add(ell((0,-.68,.015),(.044,.075,.034)),'bone',bias=-.3); m.add(tube([(0,-.72,.02),(0,-.80,.05)],[.028,.006],5),'bone',bias=0)
def bird(m,wings=True):
    m.add(ell((0,.0,-.02),(.085,.085,.17),(-14,0,0)),'rook',bias=.6); m.add(ell((0,.085,.145),(.062,.062,.070)),'rook',bias=1.0); m.add(tube([(0,.085,.19),(0,.070,.27),(0,.045,.32)],[.030,.020,.003],6),'bone',bias=-.9); m.add(slab([(-.05,0),(.05,0),(.085,-.20),(0,-.24),(-.085,-.20)],.012,(0,.01,-.16),(72,0,0)),'rook',bias=.1)
    [m.add(ell((s*.045,.10,.185),(.014,.014,.014)),'gold',bias=1.) for s in (1,-1)]
def rk_body(m): bird(m)
def rk_sit(m):           # folded wings, for the shoulders; a shade lighter than the coat, or nobody would see them
    m.add(ell((0,.02,-.03),(.105,.125,.19),(-26,0,0)),'blueblack',bias=.35); m.add(ell((0,.165,.115),(.080,.080,.088)),'blueblack',bias=.7); m.add(tube([(0,.165,.18),(0,.15,.28),(0,.115,.35)],[.040,.028,.004],6),'bone',bias=-.4); m.add(tube([(0,-.03,-.15),(0,-.12,-.36)],[.06,.045],6,flat=.4,up=(0,1,0)),'rook',bias=.4)
    [m.add(ell((s*.058,.185,.165),(.018,.018,.018)),'gold',bias=1.4) for s in (1,-1)]; [m.add(ell((s*.092,.01,-.07),(.034,.090,.19),(-24,s*8,0)),'rook',bias=-.3) for s in (1,-1)]; [m.add(tube([(s*.04,-.08,.0),(s*.04,-.15,.02)],[.014]*2,4),'bone',bias=-.8) for s in (1,-1)]
def rk_wing(m):          # hinge at the origin, spreads along +x
    m.add(slab([(0,.075),(.22,.105),(.27,.05),(.25,-.13),(.17,-.15),(.08,-.13),(0,-.10)],.012,e=(90,0,0)),'rook',bias=.6)
def rk_tip(m): m.add(slab([(0,.105),(.20,.055),(.36,-.05),(.30,-.075),(.33,-.115),(.22,-.10),(.23,-.16),(.12,-.12),(.10,-.17),(0,-.13)],.010,e=(90,0,0)),'rook',bias=.1)
# ------------------------------------------------------------------------------------------------ Tatterjack. Origin = where coat and pole meet, 1.0 above the floor
def tj_pole(m): m.add(tube([(0,.10,0),(.012,-.50,0),(0,-1.0,0)],[.042,.045,.032],7),'wood',bias=.8); m.add(tube([(0,-.88,0),(0,-1.02,0)],[.045,.02],6),'wood',bias=-.6); band(m,(0,-.35,0),.052,'sack',.018)
def tj_coat(m):
    m.add(tube([(0,-.06,0),(0,.16,0),(0,.36,0),(0,.47,0)],[.225,.190,.205,.09],12),'blueblack',bias=1.6); V,F=skirt([(.10,.20,.17,0),(-.12,.26,.215,0),(-.40,.33,.27,-.01)],24,open_=(14,346)); [V.__setitem__((2*24+i,1),V[2*24+i,1]+[0,.12,.03,.20,.06,.02][i%6]) for i in range(24)]; m.add((V,F),'blueblack',bias=1.2)
    m.add(tube([(0,.20,.10),(0,.0,.12),(0,-.24,.10)],[.10,.12,.05],8),'straw',bias=-.5); stalks(m,(0,0,.02),.12,.20,-.02,-.44,15,8,th=.020); stalks(m,(0,.42,0),.07,.17,.0,.09,14,9,th=.018,bias=.4)
    patch(m,(.13,.24,.165),.055,.06,(0,28,10),'leafred'); patch(m,(-.15,.06,.165),.06,.05,(0,-32,-8),'stubble',.6); patch(m,(-.12,.30,-.155),.06,.06,(0,205,6),'apple',0.); [m.add(ell((.055,y,.205),(.022,.022,.012)),'bone',bias=1) for y in (.05,.16,.27)]
    m.add(tube([(-.06,.45,.10),(-.10,.30,.185),(-.03,.17,.215)],[.04,.032,.010],6),'red',bias=.3); m.add(tube([(-.15,.43,.0),(-.08,.45,.12),(.08,.45,.12),(.15,.43,.0),(0,.44,-.14),(-.15,.43,0)],[.042]*6,6),'red',bias=.2)
def tj_head(m):          # a milk pail turned over, straw under the rim
    stalks(m,(0,.02,0),.10,.24,.06,-.07,18,3,th=.018,bias=.3); m.add(tube([(0,.02,0),(0,.04,0),(0,.40,0),(0,.41,0)],[.205,.215,.150,.150],16),'iron',bias=.3); m.add(tube([(0,.405,0),(0,.425,0)],[.135,.135],14),'iron',bias=1.2)
    band(m,(0,.04,0),.222,'iron',.024,bias=2.2); band(m,(0,.40,0),.150,'iron',.020,bias=2.2); band(m,(0,.27,0),.178,'rust',.014,bias=1.2)
    for s in (1,-1): m.add(cube((s*.080,.185,.168),(.040,.030,.030),(0,s*24,s*-16),bev=.1),'ink'); m.add(ell((s*.080,.183,.192),(.012,.012,.012)),'gold',bias=1.4)
    m.add(tube([(.03,.10,.192),(.075,.075,.185)],[.012]*2,4),'ink'); m.add(tube([(.215,.10,0),(.26,.16,.07),(.20,.02,.21),(0,-.06,.27),(-.20,.02,.21),(-.26,.16,.07),(-.215,.10,0)],[.013]*7,4),'iron',bias=2.6); m.add(ell((-.09,.31,.128),(.05,.045,.03),(0,-30,0)),'rust',bias=1.0); m.add(ell((.13,.06,.155),(.05,.04,.03),(0,40,0)),'rust',bias=.8)
def tj_arm(m):           # stiff: stick in a sleeve, straw for a hand. Hangs along -y
    m.add(tube([(0,.05,0),(0,-.20,0),(0,-.44,0)],[.095,.082,.105],8),'blueblack',bias=1.5); m.add(tube([(0,-.40,0),(0,-.62,0)],[.022,.018],5),'wood',bias=.9); stalks(m,(0,0,0),.05,.13,-.40,-.66,13,5,th=.018,bias=.3); band(m,(0,-.415,0),.080,'sack',.018,bias=.6); patch(m,(.0,-.16,.088),.05,.05,(0,0,9),'stubble',.4)
def tj_blade(m):         # the blade of an old hay knife lashed to the stick: broad, bowed, eaten by rust; origin at the wrist, lies along -y, cuts towards +z
    n=12; a=np.linspace(0,1.0,n); mid=[(-.10+.62*t*t,-.02-.98*t+.14*t*t) for t in a]; w=[.050+.075*np.sin(t*PI*.62)*(1-t**3) if t<.97 else .004 for t in a]; O=[(x+q,y+q*.3) for (x,y),q in zip(mid,w)]; I=[(x-q,y-q*.3) for (x,y),q in zip(mid,w)]
    for i in range(n-1): m.add(slab([O[i],O[i+1],I[i+1],I[i]],.014,e=(0,-90,0)),'rust' if i in(0,1,6) else 'iron',bias=1.0 if i%3 else .5,flat=True); m.add(slab([O[i],O[i+1],(O[i+1][0]-.03,O[i+1][1]),(O[i][0]-.03,O[i][1])],.018,e=(0,-90,0)),'steel',bias=-.3,flat=True)
    m.add(tube([(0,.10,0),(0,-.14,0)],[.040,.036],6),'sack',bias=.4)
def assemble(m,parts):
    """parts posed once, as one still mesh: (builder, rotation xyz degrees, place)"""
    for f,e,p in parts:
        k=Model('_'); k.skinned=False; f(k); R_=rot(e)
        for v,n,u,b,w,fc in zip(k.V,k.N,k.U,k.B,k.W,k.F): m.V.append(v@R_.T+A(p)); m.N.append(n@R_.T); m.U.append(u); m.B.append(b); m.W.append(w); m.F.append(fc+m.n)
        m.n+=k.n
JACK=[(tj_pole,(0,0,0),(0,1.0,0)),(tj_coat,(0,0,2),(0,1.0,0)),(tj_head,(4,0,-7),(.0,1.47,.02)),(tj_arm,(0,0,84),(.17,1.38,0)),(tj_arm,(0,0,-88),(-.17,1.36,0)),(tj_blade,(0,0,-86),(-.72,1.355,0))]     # the same numbers as in beast.rs
def scarecrow(m): assemble(m,JACK)
# ------------------------------------------------------------------------------------------------ Old Harrow. Built at full size, 2.3 m at the shoulder. Body origin 1.75 above the floor
def oh_body(m,lit=False):
    W='char' if lit else 'wicker'; b=.5 if lit else 0
    basket(m,[(0,.10,-1.18),(0,.13,-1.0),(0,.05,-.55),(0,.0,.0),(0,.08,.55),(0,.14,.92),(0,.16,1.08)],[.34,.52,.60,.62,.60,.50,.36],[.38,.58,.62,.66,.68,.60,.42],nu=28,ramp=W,step=.082,holes=.26 if lit else .10,seed=5,bias=b,lining=None)
    m.add(tube([(0,.08,-1.0),(0,.02,-.5),(0,-.02,.0),(0,.04,.5),(0,.10,.92)],[.30,.47,.50,.48,.30],14),'fire' if lit else 'ember',bias=.6 if lit else -1.6)
    for z,r in ((-1.02,.57),(-.62,.655),(-.2,.69),(.22,.70),(.62,.68),(.95,.56)): m.add(tube([(np.cos(t)*r*.93,.05+(z*z)*.07+np.sin(t)*r*1.02,z) for t in np.linspace(0,2*PI,25)],[.045]*25,6),W,bias=1.4+b)
    m.add(tube([(0,.62,-1.15),(0,.69,-.6),(0,.65,.0),(0,.74,.6),(0,.86,1.0)],[.06,.075,.075,.08,.06],7),'wood' if not lit else 'char',bias=1.0)
    g=np.random.default_rng(2)
    if not lit:
        for _ in range(70): z=g.uniform(-1.1,.95); a=g.uniform(.15,PI-.15); p=A([np.cos(a)*.63,.05+np.sin(a)*.69,z]); d=A([np.cos(a),np.sin(a)*.6,-.4]); m.add(tube([p,p+d*.09,p+d*.15+(0,-.10,-.05)],[.018,.022,.004],4),'straw',bias=g.uniform(-1,1))
        V,F=skirt([(.0,.0,.0,0)]*2,4)
        for s in (1,-1): m.add(cube((s*.60,.10,.02),(.03,.30,.36),(0,0,s*-6),bev=.1),'leather',bias=.6); [m.add(ell((s*.64,.10+dy,.02+dz),(.03,.04,.04)),'gold',bias=.6) for dy in (.22,-.22) for dz in (.28,-.28)]
        m.add(tube([(.62,.30,.02),(.36,.68,.02),(0,.78,.02),(-.36,.68,.02),(-.62,.30,.02)],[.055]*5,6),'leather',bias=1.0); m.add(tube([(.60,-.1,.05),(.40,-.55,.05),(0,-.70,.05),(-.40,-.55,.05),(-.60,-.1,.05)],[.04]*5,6),'leather',bias=.5)
def oh_neck(m,lit=False): # origin at the withers, goes up and forward along +y
    W='char' if lit else 'wicker'; basket(m,[(0,-.12,0),(0,.25,.0),(0,.70,.02),(0,1.05,.06)],[.36,.31,.25,.20],[.46,.42,.33,.25],up=(0,0,1),nu=20,ramp=W,step=.08,holes=.22 if lit else .06,seed=9,bias=.5 if lit else 0,lining=None); m.add(tube([(0,.0,0),(0,.5,.0),(0,.98,.04)],[.27,.24,.15],10),'fire' if lit else 'ember',bias=.4 if lit else -1.6)
    g=np.random.default_rng(1)
    for i in range(34):
        y=g.uniform(.05,1.2); s=g.choice([1,-1]); z=-.40+.14*y; r='char' if lit else 'straw'
        if lit and i%2: continue
        m.add(tube([(0,y,z),(s*.10,y+.05,z-.10),(s*.26,y-.12,z-.08),(s*.33,y-.38,z+.02)],[.04,.045,.032,.005],5),r,bias=g.uniform(-1.,1.)+(.5 if lit else 0))
def oh_collar(m):        # a padded horse collar with two iron horns
    P=[(np.sin(t)*.50,-.05-np.cos(t)*.66,.0) for t in np.linspace(0,2*PI,29)]; m.add(tube(P,[.13]*29,9),'leather',bias=.7); m.add(tube([A(p)*(1.02,1.02,1)+(0,0,.09) for p in P],[.05]*29,6),'red',bias=.2)
    for s in (1,-1): m.add(tube([(s*.42,-.35,.12),(s*.56,.1,.13),(s*.42,.55,.12),(s*.26,.80,.06),(s*.30,1.02,.0)],[.045,.055,.05,.045,.01],7),'iron',bias=2.2); [m.add(ell((s*.56,y,.16),(.05,.05,.04)),'gold',bias=.8) for y in (-.05,.22)]
def oh_head(m,lit=False): # origin at the poll, muzzle along +z and down
    W='char' if lit else 'wicker'; b=.6 if lit else 0
    basket(m,[(0,.06,-.20),(0,.05,.05),(0,-.03,.36),(0,-.12,.66),(0,-.17,.88)],[.20,.25,.20,.15,.16],[.24,.31,.25,.17,.17],nu=18,ramp=W,step=.07,seed=4,bias=.2+b,lining='ink')
    m.add(tube([(0,.28,.02),(0,.21,.36),(0,.06,.74),(0,-.02,.92)],[.07,.075,.065,.03],7,flat=.6),'wood' if not lit else 'char',bias=1.6); 
    m.add(tube([(0,-.24,-.02),(0,-.34,.30),(0,-.36,.66),(0,-.31,.80)],[.07,.085,.07,.03],7),W,bias=-.6+b); [m.add(tube([(x*.4,-.26,.52+.06*k),(x,-.27,.60+.06*k)],[.02,.012],4),'bone',bias=.5) for k in range(4) for x in (.10,-.10)]
    m.add(tube([(0,-.27,.30),(0,-.27,.72)],[.075,.06],7),'ember',bias=.6)
    for s in (1,-1):
        m.add(ell((s*.20,.08,.22),(.055,.080,.085)),'ink'); m.add(ell((s*.225,.08,.235),(.034,.050,.055)),'ember',bias=1.2)
        if not lit: m.add(cube((s*.285,.09,.12),(.018,.15,.13),(0,s*22,0),bev=.1),'leather',bias=.9); m.add(ell((s*.31,.09,.12),(.02,.045,.045)),'gold',bias=.6)
        m.add(tube([(s*.12,.24,-.10),(s*.19,.44,-.14),(s*.16,.62,-.10)],[.07,.085,.006],6),W,bias=.5+b); m.add(ell((s*.085,-.13,.96),(.035,.045,.03)),'ember',bias=.4)
    m.add(tube([(-.21,-.05,.60),(0,.09,.62),(.21,-.05,.60),(0,-.33,.58),(-.21,-.05,.60)],[.028]*5,5),'leather',bias=1.2)
    if not lit:
        for k in range(9): m.add(tube([(.0,.33,-.06),(.03*(k-4),.32,.10),(.045*(k-4),.12+.012*abs(k-4),.27)],[.035,.032,.004],5),'straw',bias=[-.6,.4,.9][k%3])
def oh_leg_u(m,lit=False,hind=False):
    W='char' if lit else 'wicker'; k=1.18 if hind else 1.0; L=.86; basket(m,[(0,.16,0),(0,-.10,.0),(0,-.45,.02),(0,-.82,0)],[.21*k,.22*k,.16,.12],[.27*k,.28*k,.19,.13],up=(0,0,1),nu=14,ramp=W,step=.075,holes=.12 if lit else .0,seed=3+hind,bias=.5 if lit else 0,lining='fire' if lit else 'ink'); m.add(ell((0,-L,0),(.14,.13,.15)),'wood' if not lit else 'char',bias=.9)
def oh_leg_l(m,lit=False):
    W='char' if lit else 'wicker'; basket(m,[(0,.02,0),(0,-.30,.0),(0,-.60,0)],[.115,.095,.115],[.125,.105,.12],up=(0,0,1),nu=12,ramp=W,step=.07,seed=7,bias=.3 if lit else 0,lining='fire' if lit else 'ink'); m.add(tube([(0,-.66,.0),(0,-.74,.03),(0,-.86,.06)],[.13,.17,.21],12),'iron',bias=1.7); m.add(tube([(0,-.85,.06),(0,-.89,.06)],[.225,.225],12),'iron',bias=2.6)
    stalks(m,(0,0,0),.11,.25,-.48,-.80,17,3,ramp='char' if lit else 'straw',th=.030)
def oh_tail(m,lit=False): stalks(m,(0,0,0),.05,.17,.05,-1.05,20,5,ramp='char' if lit else 'straw',th=.036,bias=.2,bend=.2); band(m,(0,-.12,0),.09,'red',.035,bias=.2)
def oh_harrow(m):        # what he drags: a frame of beams with iron teeth. Origin at the front beam, the frame lies towards -z
    for z in (0,-.62,-1.24): m.add(cube((0,.20,z),(.98-.02*z,.055,.065),(0,0,0),bev=.1),'wood',bias=.7)
    for x in (-.86,-.30,.30,.86): m.add(cube((x*(1+.0),.24,-.62),(.05,.05,.72),(0,0,0),bev=.1),'wood',bias=1.1)
    for z in (0,-.62,-1.24):
        for x in np.linspace(-.9,.9,7): m.add(tube([(x,.30,z),(x,.14,z),(x+.0,-.10,z+.10)],[.026,.036,.004],5),'iron',bias=2.6); m.add(ell((x,.27,z),(.04,.03,.04)),'iron',bias=1.6)
    for s in (1,-1): m.add(tube([(s*.86,.24,.02),(s*.80,.26,.14)],[.04,.04],6),'iron',bias=2)
    g=np.random.default_rng(3); [m.add(tube([(x,.10,z),(x+g.uniform(-.2,.2),.05,z-.2),(x+g.uniform(-.2,.2),.02,z-.35)],[.02,.024,.004],4),g.choice(['straw','grass','earth']),bias=g.uniform(-1,1)) for x,z in zip(g.uniform(-.8,.8,22),g.uniform(-1.3,-.1,22))]
def clod(m): v,f=ell((0,0,0),(.12,.085,.105),pw=2.4,nu=9,nv=6); g=np.random.default_rng(5); m.add((v*(1+g.normal(0,.07,(len(v),1))),f),'earth',bias=-.7); stalks(m,(0,.05,0),.015,.045,.0,.07,3,2,ramp='grass',th=.016,bias=-.8)      # dark and whole: a pale one with a gap in it is a skull
def oh_link(m): m.add(tube([(0,.0,0),(.045,-.07,0),(0,-.15,0),(-.045,-.07,0),(0,0,0)],[.018]*5,5),'iron',bias=2.4)
if __name__=='__main__':
    P=dict(st_body=st_body,st_leg=st_leg,hr_body=hr_body,hr_head=hr_head,hr_leg_u=hr_leg_u,hr_leg_l=hr_leg_l,hr_tail=hr_tail,gl_torso=gl_torso,gl_head=gl_head,gl_leg_u=gl_leg_u,gl_leg_l=gl_leg_l,gl_arm_u=gl_arm_u,gl_arm_l=gl_arm_l,gl_rake=gl_rake,
     pm_body=pm_body,pm_screw=pm_screw,pm_head=pm_head,pm_arm_u=pm_arm_u,pm_arm_l=pm_arm_l,pm_leg_u=pm_leg_u,pm_leg_l=pm_leg_l,pm_cask=pm_cask,rw_body=rw_body,rw_cloak=rw_cloak,rw_head=rw_head,rw_arm=rw_arm,rk_body=rk_body,rk_sit=rk_sit,rk_wing=rk_wing,rk_tip=rk_tip,
     tj_pole=tj_pole,tj_coat=tj_coat,tj_head=tj_head,tj_arm=tj_arm,tj_blade=tj_blade,scarecrow=scarecrow,oh_collar=oh_collar,oh_harrow=oh_harrow,oh_link=oh_link,clod=clod,oh_leg_f=oh_leg_u,oh_leg_h=lambda m:oh_leg_u(m,False,True),oh_leg_f_lit=lambda m:oh_leg_u(m,True),oh_leg_h_lit=lambda m:oh_leg_u(m,True,True))
    for n,f in dict(oh_body=oh_body,oh_neck=oh_neck,oh_head=oh_head,oh_leg_l=oh_leg_l,oh_tail=oh_tail).items(): P[n]=f; P[n+'_lit']=lambda m,f=f:f(m,True)
    import sys
    for n,f in P.items():
        if len(sys.argv)<2 or n.startswith(sys.argv[1]): weapon(n,f)
