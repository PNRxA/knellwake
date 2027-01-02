"""What was left of the straight things of act 1: lamps and fires of iron, the anvil, the coach, the cart whose axle has gone, the lectern that somebody has pushed over, and the chests and pots one finds.
Made of the parts of loose.py, and by its rules: as large as what stood there before, flat faces with a shade of their own, seen from all sides, only in act 1. Lamps, fires, anvil, coach, cart and lectern get
their places by `loose.OLD`; chests and pots by `view/finds.rs`, as the game puts them. Act 2 keeps the old ones (props.py, homeprops.py, laneprops.py, placeprops.py). `python3 ironwork.py [name]` writes the meshes."""
import sys
import numpy as np
from kit import *
from oldhouses import RNG,noise,raw,cells,brick,unit,bowl
from loose import leans,solid,board,lathe,lid_,quad,string,knotted,straws,put_in,nails,wheel,spoon,rag_,folds,chips_,book
A=np.array; PI=np.pi
def rod(m,P,w,ramp='iron',b=1.6,n=4): m.add(tube(P,w if isinstance(w,list) else [w]*len(P),n),ramp,bias=b)
def pebbles(m,r,n,q,s=.085): [solid(m,A([(a*s*k,b*s*k*.8,c*s*k) for a,b,c in((1,0,.2),(-.2,0,1),(-1,0,-.1),(.3,0,-1),(.5,.9,.4),(-.5,.8,.5),(-.4,1.,-.5),(.5,.8,-.5))])+(q*np.cos(t),0,q*.9*np.sin(t)),[[0,1,5],[0,5,4],[1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,0,4],[3,4,7],[4,5,6],[4,6,7]],r.choice(('stone','wall','stone')),[-.1,0,-.5,-.4,-.7,-.6,-.2,-.1,.7,.9]) for t,k in zip(np.linspace(0,2*PI,n,endpoint=False)+r.uniform(0,.6,n),r.uniform(.75,1.2,n))]
# ---------------------------------------------------------------------------------------------------------------- lamps: the light is where it was, .40 to the side and 1.70 high (area.py)
def cage(m,c,turn,r,broken=True):       # four panes, one of them broken, a hat of sheet iron, a flame
    def f(m):
        brick(m,(0,-.170,0),(.125,.022,.125),(0,0,0),'iron',2.1); brick(m,(0,-.200,0),(.07,.014,.07),(0,0,0),'iron',1.2); brick(m,(0,.0,0),(.072,.135,.072),(0,0,0),'fire',2.1); brick(m,(0,-.05,0),(.078,.07,.078),(0,0,0),'fire',2.9)
        for i,(a,b) in enumerate(((1,1),(-1,1),(-1,-1),(1,-1))): rod(m,[(a*.108,-.16,b*.108),(a*.100,.145,b*.100)],.015,b=2.1 if b>0 else 1.2,n=3)
        rod(m,[(-.10,-.02,.108),(.10,-.035,.108)],.009,b=2.,n=3); rod(m,[(.0,-.16,.108),(-.01,.14,.104)],.008,b=2.,n=3)
        R=[(.15*np.cos(t),.135+(.02 if k==1 else 0),.15*np.sin(t)) for k,t in enumerate(np.linspace(0,2*PI,7)[:-1])]; solid(m,R+[(.02,.255,.0)]+[(0,.13,0)],[f for i in range(6) for f in([i,(i+1)%6,6],[i,(i+1)%6,7])],'iron',[v for i in range(6) for v in((2.6,1.5,1.,1.2,1.7,2.4)[i],.3) for _ in(0,)]); rod(m,[(.02,.25,0),(.0,.31,0)],.014,b=2.)
    put_in(m,f,c,turn)
def lantern(m,v=0):                      # 0: a pole that has been run into, mended with a splint. 1: two rods twisted into one, its foot wedged with stones. 2: hung from a crook that was made for sheep
    r=RNG(3100+v); c=A((.40,1.70,0)); pebbles(m,r,(5,6,5)[v],(.15,.16,.14)[v])
    if v==0:
        rod(m,[(0,-.04,0),(.035,.50,.01),(-.045,1.02,0),(.01,1.55,0),(.0,1.95,0)],[.046,.040,.038,.034,.030],b=1.8,n=5); rod(m,[(0,1.93,0),(.12,2.10,0),(.30,2.12,.0),(.40,2.05,0),(.40,2.0,0)],[.028,.026,.022,.018,.014],b=2.1); rod(m,[(.005,1.60,0),(.16,1.78,0),(.24,2.09,0)],.014,b=1.3,n=3)
        board(m,(-.01,.70,.035),(-.035,1.26,.035),.055,.030,(0,0,1),1.8,'wood',r); [knotted(m,(-.02,y,0),.055,r,'sack',.9,.011,6) for y in(.80,1.16)]
    if v==1:
        for s in(0,PI): rod(m,[(.030*np.cos(y*5+s),y,.030*np.sin(y*5+s)) for y in np.linspace(-.04,1.90,11)],.022,b=2.2-1.*(s>0),n=4)
        rod(m,[(.02,1.88,0),(-.07,2.02,0),(.03,2.14,0),(.24,2.11,0),(.40,2.02,0)],[.026,.022,.022,.019,.014],b=2.); [brick(m,(0,y,0),(.05,.026,.05),(0,r.uniform(0,60),r.uniform(-6,6)),'iron',2.3) for y in(.42,1.18,1.86)]; rod(m,[(.03,1.34,.02),(.12,1.33,.03),(.13,1.25,.03)],.012,b=1.5,n=3)
    if v==2:
        rod(m,[(0,-.04,0),(-.05,.62,.01),(.0,1.30,0),(-.03,1.80,0)],[.044,.040,.036,.033],b=1.7,n=5); rod(m,[(-.03,1.78,0),(-.01,2.02,0),(.16,2.14,0),(.34,2.08,0),(.42,1.99,0),(.36,1.96,0)],[.032,.030,.027,.022,.016,.008],b=2.1); brick(m,(-.045,.66,0),(.055,.035,.052),(0,20,4),'rust',1.9); brick(m,(-.005,1.34,0),(.052,.030,.050),(0,10,-5),'rust',1.6)
        m.add(tube([(-.14,1.12,.05),(-.13,1.09,.05),(-.12,1.035,.05)],[.105,.085,.045],7),'wood',bias=1.2); string(m,[(-.02,1.30,.04),(-.13,1.14,.04)],.009,'sack',.9)      # (a bowl on a string: whoever lights it is paid in soup)
    cage(m,c,(4,(10,-14,22)[v],(4,-5,3)[v]),r)
# ---------------------------------------------------------------------------------------------------------------- fires: what burns is at 1.08 (area.py)
def coals(m,r,y,q,n=11):
    for k,(a,t) in enumerate(zip(r.uniform(0,2*PI,n),r.random(n)**.5)): brick(m,(q*t*np.cos(a),y+r.uniform(0,.03),q*t*np.sin(a)),(.062,.036,.046),(r.uniform(-30,30),r.uniform(0,90),0),'ember' if k%5<3 else 'ink',r.uniform(-4.4,-1.8) if k%5<3 else 1.)
def brazier(m,v=0):                      # 0: a basket of hoops and flat bars, one of them has sprung. 1: a kettle that nobody needs for soup any more, in a ring on three legs
    r=RNG(3120+v); L=[(a+r.normal(0,.10)) for a in(1.05,3.15,5.24)]
    for a in L: rod(m,[(.33*np.cos(a),0,.33*np.sin(a)),(.17*np.cos(a),.32,.17*np.sin(a)),(.13*np.cos(a),.52,.13*np.sin(a)),(.24*np.cos(a),.74,.24*np.sin(a))],[.030,.026,.024,.022],b=2.1 if np.sin(a)>0 else 1.1); brick(m,(.34*np.cos(a),.014,.34*np.sin(a)),(.045,.014,.035),(0,-np.degrees(a),0),'iron',1.5)
    knotted(m,(0,.50,0),.145,r,'iron',1.8,.017,7)
    if v==0:
        lathe(m,[(.66,.10),(.70,.20),(.86,.275)],9,'ink',1.,r,wob=.02); n=11
        for i in range(n): a=2*PI*i/n; o=A((np.cos(a),0,np.sin(a))); s=.07 if i==2 else 0; board(m,o*.21+(0,.66,0),o*(.325+s)+(0,.985+r.uniform(-.02,.03)-s*.6,0),.062,.016,o,(2.2,1.5,1.9)[i%3] if o[2]>-.2 else .9,'iron',r)
        knotted(m,(0,.79,0),.285,r,'iron',2.2,.016,10); knotted(m,(0,.93,0),.325,r,'rust',1.9,.018,10,1.,.012); coals(m,r,.90,.24,14); [board(m,(x,.90,z),(x+dx,1.03,z+dz),.07,.055,(0,1,0),-.2,'char',r) for x,z,dx,dz in((-.20,.06,.34,-.10),(.12,-.16,-.16,.28))]
    else:
        lathe(m,[(.60,.07),(.64,.19),(.74,.285),(.86,.315),(.91,.300),(.955,.335)],9,'iron',1.3,r,wob=.02,shade=(-.5,0,.5,.9)); knotted(m,(0,.72,0),.300,r,'rust',1.7,.020,9); lid_(m,[(.29*np.cos(a),.90,.29*np.sin(a)) for a in np.linspace(0,2*PI,10)[:-1]],'ink',1.); coals(m,r,.915,.23,14)
        board(m,(-.24,.92,.09),(.18,1.05,-.05),.075,.055,(0,1,0),-.2,'char',r); [rod(m,[(s*.33,.90,0),(s*.385,.86,.02),(s*.37,.78,.03)],.014,b=2.,n=3) for s in(1,-1)]; quad(m,[(-.06,.70,.300),(.03,.68,.302),(.05,.76,.325),(-.05,.78,.322)],'rust',2.,(0,0,1))
    V=[(0,.004,0)]+[((.30+.07*np.sin(3*a+v))*np.cos(a),.003,(.26+.05*np.sin(2*a))*np.sin(a)) for a in np.linspace(0,2*PI,10)[:-1]]; raw(m,V,[[0,i+1,(i+1)%9+1] for i in range(9)],'char',-1.7,(0,1,0)); [brick(m,(x,.02,z),(.035,.018,.026),(0,a,0),'char',.9) for x,z,a in((.14,.16,20),(-.18,.10,60),(.04,-.19,0))]
# ---------------------------------------------------------------------------------------------------------------- what is worked on
def anvil(m):                            # on a length of oak that has split and been hooped; the horn is worn, a cup is being mended on it
    r=RNG(3140); t=lathe(m,[(0,.262),(.06,.245),(.24,.232),(.42,.245)],9,'bark',.9,r,wob=.06,shade=(-.5,0,.5)); lid_(m,t,'wood',2.); string(m,[(-.10,.425,.10),(.02,.425,.02),(.19,.425,.07)],.008,'ink',1.); string(m,[(.10,.40,.238),(.12,.26,.235),(.10,.10,.243)],.008,'ink',1.)
    for y in(.12,.33): knotted(m,(0,y,0),.262,r,'iron',1.9,.016,9,1.,.01)
    m.fit=lambda v,_=None:(A(v,float)-(0,.44,0))@rot((1,-5,1.5)).T+(0,.44,0); S=[(-.20,.425,.125),(-.13,.50,.085),(-.085,.56,.070),(-.12,.625,.085),(-.27,.655,.105),(-.265,.765,.100)]; E=[(.20,.425,.125),(.14,.50,.085),(.10,.56,.070),(.17,.625,.085),(.285,.650,.108),(.280,.762,.104)]; V=[];F=[];B=[]
    for a,b in zip(S,E): V+=[(a[0],a[1],a[2]),(b[0],b[1],b[2]),(b[0],b[1],-b[2]),(a[0],a[1],-a[2])]
    for j in range(5):
        for i in range(4): a,b=4*j+i,4*j+(i+1)%4; F+=[[a,b,b+4],[a,b+4,a+4]]; B+=[((.9,1.5,.5,1.7,2.1)[j] if i==0 else (.9 if i==1 else .3 if i==2 else 1.2))]*2
    F+=[[20,21,22],[20,22,23]]; B+=[2.9,2.6]; solid(m,V,F,'iron',B,(0,.60,0),True); raw(m,[V[k] for k in(20,21,22,23)],[[0,1,2],[0,2,3]],'iron',[3.,2.7],(0,1,0))
    m.add(tube([(-.25,.712,0),(-.36,.715,0),(-.45,.735,0),(-.515,.765,0)],[.088,.066,.036,.006],6),'iron',bias=2.3); quad(m,[(.20,.768,-.03),(.235,.768,-.03),(.235,.768,.0),(.20,.768,.0)],'ink',1.,(0,1,0))
    lathe(m,[(.768,.030),(.785,.055),(.845,.070)],7,'bronze',1.9,r,(-.09,0,-.03),.06); rod(m,[(-.02,.78,.07),(.20,.785,.03)],[.013,.015],'wood',2.1); brick(m,(-.03,.795,.072),(.030,.032,.060),(0,10,0),'steel',-.1); m.fit=None
    spoon(m,(.16,.43,.13),.5,.14,2.2); chips_(m,4,r,.24,'rust',1.4)
# ---------------------------------------------------------------------------------------------------------------- the coach: it lies on its side, the roof towards us, the door up. It was on its way to the abbey, with somebody in it who had never gone without
SIDE=A([(-1.18,.98),(-1.02,.62),(-.55,.46),(.55,.46),(1.00,.60),(1.16,.95),(1.10,1.96),(-1.10,1.96)])
def cut(y0,y1,k=1.):                     # of the coach's side what lies between two heights
    P=[tuple(p) for p in SIDE*[k,1]]
    for lim,s in((y0,1),(y1,-1)):
        Q=[]
        for a,b in zip(P,P[1:]+P[:1]):
            i,o=s*(a[1]-lim)>=0,s*(b[1]-lim)>=0
            if i: Q.append(a)
            if i!=o: t=(lim-a[1])/(b[1]-a[1]); Q.append((a[0]+(b[0]-a[0])*t,lim))
        P=Q
    return P
def body(m,r):                           # upright, 3.4 m long, the horses in front at +x; only what one sees of it once it lies
    raw(m,[(x,y,z) for z in(-.60,.60) for x,y in SIDE],[f for i in range(8) for f in([i,(i+1)%8,8+(i+1)%8],[i,8+(i+1)%8,8+i])],'capeb',[b for i in range(8) for b in((.6,.2,0,.2,.6,1.2,0,.9)[i],)*2],None); raw(m,[(x,y,-.61) for x,y in SIDE],[[0,i,i+1] for i in range(1,7)],'ink',.8,(0,0,-1))
    Y=(.47,.70,.90,1.10,1.28,1.50,1.72,1.95)          # the upper side: boards under old red lacquer, two of them stove in, and where the door was
    for k,(a,b) in enumerate(zip(Y,Y[1:])):
        P=cut(a+.010,b-.010); x0,x1=min(p[0] for p in P),max(p[0] for p in P); c=(.5,.1,.9,.3,.7,1.1,.5)[k]
        for p,q in(((x0,-.37),(.37,x1)) if k>1 else ((x0,x1),)):
            if k in(4,5) and (p,q)!=(x0,-.37): q=x1; p=.98; 
            elif k in(4,5): q=-.98
            elif k==3 and p>0: p=.60
            z=-.645-.012*r.random(); t=r.normal(0,.010); raw(m,[(max(p,x0 if p<0 else p),a+.01+t,z),(q,a+.01-t,z),(q-(.03 if k==0 else 0),b-.01-t,z),(p+(.03 if k==0 else 0),b-.01+t,z)],[[0,1,2],[0,2,3]],'cape',[c,c+.3],(0,0,-1))
    for s in(-1,1):                      # windows, their blinds down; the blind of one has torn
        x=s*.67; quad(m,[(x-.30,1.29,-.640),(x+.30,1.29,-.640),(x+.30,1.71,-.640),(x-.30,1.71,-.640)],'ink',1.6,(0,0,-1)); P=A([[(x-.27+.18*i,1.69-(.13*j if s>0 else .10*j*(1+.5*(i%2))),-.650-.012*(i%2)) for i in range(4)] for j in range(4 if s>0 else 3)]); V,F,C=cells(P); raw(m,V,F,'plumcloth',[.4+.7*(i%2)-.2*j for j,i in C],(0,0,-1))
        for a,b in(((x-.31,1.28),(x+.31,1.29)),((x-.31,1.72),(x+.31,1.71)),((x-.31,1.28),(x-.30,1.72)),((x+.31,1.29),(x+.31,1.71))): board(m,(*a,-.665),(*b,-.665),.040,.020,(0,0,-1),.1,'gold',r)
    board(m,(-1.13,1.11,-.67),(-.40,1.10,-.67),.038,.018,(0,0,-1),.3,'gold',r); board(m,(.64,1.10,-.67),(1.12,1.12,-.67),.038,.018,(0,0,-1),.0,'gold',r,.05); board(m,(-.98,.70,-.67),(.94,.69,-.67),.032,.018,(0,0,-1),-.4,'gold',r)
    put_in(m,lambda m:([board(m,(x,.0,0),(x+r.normal(0,.008),1.30,0),.165,.030,(0,0,-1),b,'cape',r) for x,b in((-.265,.7),(-.09,1.1),(.085,.5),(.26,1.3))],[board(m,(-.34,y,-.03),(.34,y+.02,-.03),.055,.020,(0,0,-1),.2,'gold',r) for y in(.16,.62)],quad(m,[(-.24,.78,-.022),(.24,.78,-.022),(.24,1.18,-.022),(-.24,1.18,-.022)],'ink',1.6,(0,0,-1)),quad(m,[(-.24,.78,.022),(.24,.78,.022),(.24,1.18,.022),(-.24,1.18,.022)],'ink',1.6,(0,0,1))),(-.40,.56,-.98),(0,72,5))
    g=noise(3151,1.7); U=np.linspace(-1.20,1.20,10); W=np.linspace(-.70,.70,6); P=A([[(x+.02*g([x,j,1]),2.045+.10*(1-(z/.7)**2)*(1-(x/1.3)**4)+.022*g([x*2,z*3,0]),z) for x in U] for j,z in enumerate(W)]); gone={(1,6),(1,7),(2,7),(2,6),(3,7)}; V,F,C=cells(P,[[(j,i) not in gone for i in range(9)] for j in range(5)]); raw(m,V,F,'leather',[1.0+.55*g([i*1.3,j*1.7,2])+(.35 if (i+j)%2 else 0)-(.5 if j==4 else 0) for j,i in C],(0,1,0))
    quad(m,[(-1.1,1.98,-.64),(1.1,1.98,-.64),(1.1,1.98,.64),(-1.1,1.98,.64)],'ink',.7,(0,1,0)); [board(m,(x,2.00,-.64),(x+.01,2.02,.64),.065,.04,(0,1,0),1.5,'wood',r) for x in(.40,.62,.84)]      # its roof of hide has torn, and one sees the hoops
    [board(m,(-1.20,2.02,z),(1.20,2.02,z),.050,.05,(0,1,np.sign(z)),-1.3,'gold',r) for z in(.70,-.70)]; [board(m,(x,2.02,-.70),(x,2.02,.70),.050,.05,(np.sign(x),1,0),-1.5,'gold',r) for x in(1.20,-1.20)]
    for z in(.55,-.55): rod(m,[(-.98,2.10,z),(-.96,2.26,z),(-.2,2.24,z+.01),(.30,2.27,z),(.36,2.10,z)],.018,b=2.1,n=3)
    [rod(m,[(x,2.26,-.55),(x,2.25,.55)],.015,b=1.8,n=3) for x in(-.96,-.30)]
    put_in(m,lambda m:trunk(m,r),(-.60,2.14,.02),(0,6,0)); string(m,[(-.66,2.10,.42),(-.64,2.50,.33),(-.60,2.50,-.30),(-.58,2.12,-.42)],.018,'sack',1.1); string(m,[(-1.05,2.12,.08),(-.98,2.48,.05),(-.22,2.49,.02),(-.14,2.12,.0)],.018,'sack',1.1)
    board(m,(1.42,1.42,-.48),(1.42,1.42,.48),.46,.10,(.1,1,0),1.1,'leather',r); [board(m,(1.60,y,-.50),(1.62,y+.01,.50),.17,.035,(1,.2,0),b,'wood',r) for y,b in((1.00,.6),(1.19,1.1),(1.37,.8))]; board(m,(1.34,.95,-.44),(1.34,1.36,-.44),.34,.03,(0,0,-1),.9,'capeb',r); [board(m,(1.12,y,-.30),(1.45,y,-.30),.10,.05,(0,1,0),.7,'wood',r) for y in(.90,1.25)]
    board(m,(-1.40,.42,0),(1.50,.43,0),.16,.10,(0,0,-1),.8,'wood',r); [rod(m,[(x,y,-.88),(x,y,.55)],.045,b=1.4,n=5) for x,y in((-1.02,.62),(1.18,.48))]
    wheel(m,(-1.02,.62,-.84),.62,r,10,10,(2,3)); wheel(m,(1.18,.48,-.84),.46,r,9,8)
    lathe(m,[(1.74,.095),(1.77,.10),(1.79,.07)],6,'gold',.3,r,(1.10,0,-.76),.02); m.add(tube([(1.10,1.79,-.76),(1.10,1.97,-.76)],[.080,.072],6),'fire',bias=.9); lathe(m,[(1.97,.11),(2.03,.07),(2.11,.015)],6,'gold',.5,r,(1.10,0,-.76),.02)
def trunk(m,r,w=.37,h=.31,d=.29):        # somebody's linen, in a box of hide and laths
    brick(m,(0,h/2,0),(w,h/2,d),(0,0,0),'leather',1.1); [brick(m,(x,h/2,0),(.028,h/2+.012,d+.012),(0,0,0),'wicker',b) for x,b in((-.22,-.4),(.20,-.8))]; brick(m,(0,h*.70,0),(w+.010,.010,d+.010),(0,0,0),'ink',1.2); [brick(m,(x,h*.68,d+.016),(.032,.040,.010),(0,0,0),'gold',.2) for x in(-.09,.08)]
def coach(m):
    r=RNG(3150); m.fit=lambda v,_=None:np.maximum(A(v,float),(-9,.0,-9)); M=rot((81,0,3)); put_in(m,lambda m:body(m,r),(0,.72,-1.15),(81,0,3))
    board(m,(1.42,.16,-.22),(2.16,.30,.14),.10,.085,(0,1,0),1.3,'wood',r,.10); board(m,(2.12,.12,.16),(2.88,.05,.96),.085,.075,(0,1,0),1.7,'wood',r,.12); string(m,[(2.20,.20,.20),(2.05,.04,.52),(1.72,.03,.70)],.016,'leather',1.6)      # the shaft has snapped
    put_in(m,lambda m:wheel(m,(0,0,0),.46,r,9,8,(1,)),(-1.90,.08,1.42),(80,20,0))
    put_in(m,lambda m:brick(m,(0,.14,0),(.37,.14,.26),(0,0,0),'leather',.9),(.62,.0,1.66),(0,-24,0)); put_in(m,lambda m:quad(m,[(-.33,.285,-.22),(.33,.285,-.22),(.33,.285,.22),(-.33,.285,.22)],'ink',1.,(0,1,0)),(.62,.0,1.66),(0,-24,0)); put_in(m,lambda m:(board(m,(-.37,0,0),(.37,0,0),.50,.05,(0,1,.0),1.2,'leather',r),[board(m,(x,.032,-.25),(x,.032,.25),.05,.014,(0,1,0),-.4,'wicker',r) for x in(-.20,.20)]),(.50,.25,1.34),(-64,-24,0))
    for k,(x,z,w,d,c,b,a) in enumerate(((.66,1.68,.56,.42,'sack',-.6,10),(1.18,2.06,.60,.40,'plumcloth',.5,-30),(.10,2.10,.58,.42,'chalk',-1.7,24),(-.52,1.92,.50,.36,'cape',.5,-12),(.62,2.34,.52,.34,'sack',-1.2,48))): rag_(m,(x,.27 if k==0 else 0,z),w,d,.012,c,b,3160+k,a,6,5,.07)
    [board(m,(x,.02,z),(x+.34*np.cos(a),.04,z+.34*np.sin(a)),.08,.022,(0,1,0),b,c,r,.08) for x,z,a,b,c in((-1.25,1.05,.4,1.2,'wood'),(-.75,1.30,2.6,.6,'cape'),(1.55,1.35,1.1,1.5,'wood'),(-.15,1.28,.1,.8,'cape'))]; bowl(m,(-1.02,.0,1.62),.115,r,True); chips_(m,7,r,1.0)
def broken_cart(m):                      # low enough to step over (area.rs asks). Its axle has gone. What lay on it has rolled off, and somebody has been through it: three empty sacks, a turnip with a bite in it
    r=RNG(3170); M=rz(-9); f=leans(3171,.0,0,0,0,.018); m.fit=lambda v,_=None:f(v)@M.T+(0,.225,0)
    for k,z in enumerate((-.36,-.12,.11,.35)): board(m,(-.96+r.normal(0,.03),0,z),(.93+r.normal(0,.05),0,z),.205,.040,(0,1,0),(-.5,1.5,.3,2.2)[k],'wood',r,(.0,.10,0,.07)[k])
    for z in(-.48,.48):
        s=np.sign(z); board(m,(-.95,.10,z),(.92 if z<0 else .30,.11,z*1.02),.13,.032,(0,0,s),1.5 if z>0 else .6,'wood',r,0 if z<0 else .14); [board(m,(x,.02,z*1.05),(x+r.normal(0,.03),.19+r.uniform(-.04,.04),z*1.08),.055,.045,(0,0,s),1.7 if z>0 else .8,'wood',r,.03) for x in(-.84,-.20,.44)]
    board(m,(-.95,.11,-.46),(-.95,.10,.46),.15,.030,(-1,0,0),1.1,'wood',r); m.fit=lambda v,_=None:np.maximum(f(v),(-9,.0,-9))
    put_in(m,lambda m:wheel(m,(0,0,0),.45,r,9,8,(4,)),(1.44,.07,.56),(82,0,0)); put_in(m,lambda m:wheel(m,(0,0,0),.45,r,9,8,()),(-.52,.26,.68),(-50,8,0)); board(m,(.10,.12,-.60),(.06,.09,.02),.085,.075,(0,1,0),.9,'wood',r,.10); board(m,(.30,.05,.58),(.62,.04,.98),.085,.075,(0,1,0),1.4,'wood',r,.12)
    board(m,(.84,.10,-.20),(1.90,.05,-.42),.075,.060,(0,1,0),1.1,'wood',r,0,.03); board(m,(.86,.10,.12),(1.62,.05,.06),.075,.060,(0,1,0),1.5,'wood',r,.14)
    put_in(m,lambda m:folds(m,[(0,.22),(.05,.24),(.12,.20,.2),(.17,.11,.5),(.19,.04,.7)],9,-1.2,r,deep=.16),(-1.36,.0,-.14),(0,20,0)); rag_(m,(-1.52,0,.34),.62,.46,.012,'sack',-1.5,3172,-28,6,5,.09); rag_(m,(-1.08,0,.72),.50,.38,.012,'sack',-.9,3173,34,5,5,.07); knotted(m,(-1.24,.03,.42),.05,r,'wicker',.4,.011,6)
    for x,z,s,b in((-1.72,.02,.062,.2),(-1.05,.30,.055,-.6),(-1.30,.90,.058,-.2)): lathe(m,[(0,s*.4),(s*.6,s*1.05),(s*1.3,s*.85),(s*1.7,s*.2)],6,'bone',b-.8,r,(x,0,z),.06); [board(m,(x,s*1.6,z),(x+.05*np.cos(a),s*1.6+.05,z+.05*np.sin(a)),.022,.006,(0,1,0),.2,'moss',r) for a in(1.,3.4)]      # turnips nobody has eaten yet
    bowl(m,(-.86,.0,.92),.105,r); chips_(m,6,r,.55)
def lectern(m):                          # pushed over, and the book with it; the ink has run, and whoever wrote went through it
    r=RNG(3180); g=noise(3181,1.6); T=np.linspace(0,2*PI,14)[:-1]; raw(m,[(.52,.006,.55)]+[(.52+(.50+.09*g([np.cos(a)*2,np.sin(a)*2,0]))*np.cos(a),.004,.55+(.24+.06*g([np.cos(a)*2,1,np.sin(a)*2]))*np.sin(a)) for a in T],[[0,i+1,(i+1)%13+1] for i in range(13)],'ink',.5,(0,1,0)); raw(m,[(.30,.009,.50),(.62,.009,.44),(.55,.009,.49)],[[0,1,2]],'glassb',.3,(0,1,0))
    m.fit=leans(3182,.0,0,2.,0,.016); f=m.fit; put=lambda a,b,w,t,up,c,ramp='wood',rag=0.: board(m,a,b,w,t,up,c,ramp,r,rag)
    R_=rot((0,12,-5)); q=lambda x,y,z:tuple(R_@A((x,y,z))+A((-.22,.15,.02)))      # its post lies on its side, turned and worn
    lathe_=[(-.86,.050),(-.70,.075),(-.62,.048),(-.30,.060),(.10,.046),(.18,.078),(.27,.050),(.50,.055)]; m.add(tube([q(x,0,0) for x,_ in lathe_],[w for _,w in lathe_],6),'wood',bias=1.3)
    put(q(-.84,-.14,-.30),q(-.84,.22,.18),.12,.07,(-1,0,0),1.0); put(q(-.84,.24,-.22),q(-.84,-.13,.26),.12,.07,(-1,0,0),1.6); [put(q(-.84,y,z),q(-.70,y*.3,z*.3),.05,.045,(0,1,0),1.8) for y,z in((.20,.17),(.18,-.20))]      # its foot, a cross, stands up in the air
    D=rot((0,12,0))@rot((0,0,58)); d=lambda x,y,z:tuple(D@A((x,y,z))+A((.46,.27,-.04)))      # the desk: three boards and a ledge, its back to us
    for k,z in enumerate((-.27,-.02,.23)): put(d(-.27,0,z),d(.27,0,z+.01),.235,.040,(0,1,0),(1.1,1.8,1.4)[k],'wood',.05 if k==2 else 0)
    put(d(-.27,.04,-.40),d(-.27,.04,.37),.085,.040,(-1,0,0),2.1); [put(d(-.24,-.035,z),d(.24,-.035,z),.060,.030,(0,-1,0),.7) for z in(-.24,.22)]
    m.fit=None; R=ry(24); c=A((.34,.0,.86)); at=lambda x,y,z:c+R@A((x,y,z))      # the book lies on its face... and has thought better of it
    raw(m,[at(x,.008,z) for x,z in((-.34,-.25),(.34,-.25),(.34,.25),(-.34,.25))],[[0,1,2],[0,2,3]],'plumcloth',.9,(0,1,0))
    for s in(-1,1): P=A([[at(s*u,.016+.085*np.sin(PI*min(1,u/.34+.10))*(1-.3*j),z) for u in(0,.09,.20,.315)] for j,z in enumerate((-.225,.225))]); V,F,C=cells(P); raw(m,V,F,'wax',[(.3,.0,-.5)[i]-(.4 if s<0 else 0) for j,i in C],(0,1,0)); raw(m,[P[1][0],P[1][1],P[1][2],P[1][3],at(s*.315,.008,.225),at(0,.008,.225)],[[0,1,5],[1,2,4],[1,4,5],[2,3,4]],'wax',-1.6,(0,0,1)); [raw(m,[at(s*(.05),.082-.014*k,-.15+.075*k),at(s*(.25-.05*(k%2)),.070-.010*k,-.15+.075*k),at(s*(.25-.05*(k%2)),.070-.010*k,-.13+.075*k),at(s*.05,.082-.014*k,-.13+.075*k)],[[0,1,2],[0,2,3]],'ink',1.4,(0,1,0)) for k in range(4)]
    string(m,[at(.33,.02,-.22),at(.48,.02,-.34),at(.42,.02,-.50),(.62,.06,.18)],.013,'iron',2.)      # (chained, as they all are)
    V=[];F=[];B=[]
    for k in range(13): x,z,a,s=r.uniform(-.55,1.18),r.uniform(.30,1.25),r.uniform(0,PI),r.uniform(.8,1.1); a_=A((np.cos(a),0,np.sin(a)))*.115*s; b_=A((-np.sin(a),0,np.cos(a)))*.082*s; p=A((x,.012+.002*k,z)); n=len(V); V+=[p-a_-b_,p+a_-b_,p+a_+b_+(0,.03*r.random(),0),p-a_+b_]; F+=[[n,n+1,n+2],[n,n+2,n+3]]; b=r.uniform(-1.3,.2); B+=[b,b-.3]
    raw(m,V,F,'wax',B,(0,1,0)); [quad(m,[A(V[4*k])*(1-u)+A(V[4*k+3])*u+(A(V[4*k+1])-V[4*k])*w+(0,.004,0) for u,w in((.3,.2),(.3,.8),(.38,.8),(.38,.2))],'ink',1.2,(0,1,0)) for k in range(0,13,2)]
    lathe(m,[(0,.050),(.05,.055),(.07,.028),(.09,.034)],6,'glassb',.6,r,(.82,0,.40),.04); raw(m,[(-.10,.014,1.14),(-.02,.016,1.17),(.16,.05,1.06),(-.01,.016,1.12)],[[0,1,2],[0,2,3]],'chalk',-.4,(0,1,0))
# ---------------------------------------------------------------------------------------------------------------- what one finds
def chest(m,open_=False):                # of oak, a strap of bronze at each end and a lock that shines: known at a glance, as it was. Its lid is made of staves and does not sit quite straight
    r=RNG(3190); old=leans(3191,.03,0,0,0,.010); m.fit=old; w,d,h=.425,.265,.42
    brick(m,(0,h/2,0),(w-.035,h/2-.01,d-.035),(0,0,0),'ink',.8)
    for s in(1,-1):
        for y,q,b in((.105,.178,.3),(.305,.182,2.1)): board(m,(-w,y,s*d),(w,y+r.normal(0,.006),s*d),q,.030,(0,0,s),b if s>0 else b-1.,'wood',r)
        for y,q,b in((.105,.178,.1),(.305,.182,1.5)): board(m,(s*w,y,-d),(s*w,y+r.normal(0,.006),d),q,.030,(s,0,0),b,'wood',r)
        board(m,(s*.345,.01,d+.020),(s*.35,.425,d+.020),.075,.016,(0,0,1),3.1,'bronze',r); board(m,(s*.345,.01,-d-.020),(s*.35,.425,-d-.020),.075,.016,(0,0,-1),.9,'bronze',r)
        string(m,[(s*(w+.02),.32,-.09),(s*(w+.045),.22,-.05),(s*(w+.045),.215,.05),(s*(w+.02),.32,.09)],.013,'sack',1.1); [brick(m,(s*.38,.022,z),(.055,.022,.05),(0,r.uniform(-8,8),0),'wood',.5) for z in(-.21,.22)]
    def lid(m):
        n=6; T=np.linspace(0,PI,n+1); P=[(.292*np.cos(a),.238*np.sin(a)) for a in T]
        for i in range(n): (z0,y0),(z1,y1)=P[i],P[i+1]; c=A((0,(y0+y1)/2,(z0+z1)/2)); o=unit((0,np.sin((T[i]+T[i+1])/2),np.cos((T[i]+T[i+1])/2))); L=w+.020+r.uniform(-.008,.012); board(m,c-(L,0,0),c+(L,0,0),np.hypot(y1-y0,z1-z0)-.016,.026,o,(.8,2.6,1.7,2.9,1.2,.4)[i]+r.choice((-.2,.2)),'wood',r); [board(m,c+(x-.0375,0,0)+o*.021,c+(x+.0375,0,0)+o*.021,np.hypot(y1-y0,z1-z0)+.010,.014,o,(2.0,2.5,2.8,2.4,1.6,1.)[i],'bronze',r) for x in(-.348,.348)]
        for s in(1,-1): raw(m,[(s*(w+.004),0,0)]+[(s*(w+.004),y,z) for z,y in P],[[0,i,i+1] for i in range(1,n+1)],'wood',.6,(s,0,0))
        raw(m,[(x,y*.95,z*.95) for x in(-w,w) for z,y in P],[f for i in range(n) for f in([i,i+1,i+n+2],[i,i+n+2,i+n+1])],'ink',1.,None) if not open_ else None
        quad(m,[(-w,.004,-.27),(w,.004,-.27),(w,.004,.27),(-w,.004,.27)],'ink',1.,(0,-1,0))
        if open_: raw(m,[(x,y*.86,z*.86) for x in(-w+.03,w-.03) for z,y in P],[f for i in range(n) for f in([i,i+1,i+n+2],[i,i+n+2,i+n+1])],'bark',[b for i in range(n) for b in(.2+.3*(i%2),)*2],(0,-1,0))
        brick(m,(0,.0,.300),(.062,.050,.016),(0,0,4),'gold',1.2)
    if not open_: put_in(m,lid,(.004,.432,0),(0,1.2,1.6)); brick(m,(0,.365,d+.030),(.075,.072,.022),(0,0,-2),'gold',.7); brick(m,(0,.36,d+.054),(.013,.026,.004),(0,0,0),'ink',1.); [brick(m,(x,.365+y,d+.053),(.008,.008,.004),(0,0,0),'gold',2.) for x in(-.055,.055) for y in(-.05,.05)]
    else:
        put_in(m,lid,(0,.60,-.275),(-76,0,1.5)); brick(m,(0,.35,d+.030),(.072,.060,.020),(0,0,-9),'gold',.5); brick(m,(0,.35,d+.052),(.013,.024,.004),(0,0,0),'ink',1.); quad(m,[(-w+.03,.415,-d+.03),(w-.03,.415,-d+.03),(w-.03,.415,d-.03),(-w+.03,.415,d-.03)],'ink',.7,(0,1,0))
        [board(m,a,b,.030,.034,(0,1,0),2.2,'wood',r) for a,b in(((-w,.418,d-.01),(w,.418,d-.01)),((-w,.418,-d+.01),(w,.418,-d+.01)),((-w+.01,.418,-d),(-w+.01,.418,d)),((w-.01,.418,-d),(w-.01,.418,d)))]; rag_(m,(.20,.0,.14),.30,.34,.425,'plumcloth',.9,3192,12,5,5,.02); lathe(m,[(0,.055),(.014,.055)],7,'gold',.7,r,(-.28,.424,.10),.02,top=False); lid_(m,[(-.28+.055*np.cos(a),.440,.10+.055*np.sin(a)) for a in np.linspace(0,2*PI,8)[:-1]],'gold',1.6)      # one piece has been left
def pot(m,v=0):                          # each with a red line round it, so that one knows them from the jars. 0: a round one with an ear, a cloth tied over it. 1: squat, two ears, a lid that does not belong to it. 2: a tall one, chipped
    r=RNG(3200+v); l=((.05,0),(0,.03),(-.06,.02))[v]; at=lambda y,q,a:(q*np.cos(a)+l[0]*y,y,q*np.sin(a)+l[1]*y)
    P=([(0,.13),(.05,.185),(.17,.238),(.29,.232),(.38,.160),(.44,.120)],[(0,.155),(.05,.215),(.15,.252),(.25,.235),(.33,.175),(.39,.185)],[(0,.115),(.06,.165),(.20,.205),(.34,.190),(.42,.125),(.47,.105),(.535,.140,None,.6)])[v]; t=lathe(m,P,9,'wicker',(-.9,-1.2,-.6)[v],r,wob=.03,lean=l,gone=[(5,2)] if v==2 else (),turn=.2); y=(.265,.215,.27)[v]; q=np.interp(y,[p[0] for p in P],[p[1] for p in P])
    U=np.linspace(0,2*PI,11); raw(m,[at(y+h+.012*np.sin(3*a),q+.012,a) for a in U for h in(-.022,.022)],[f for i in range(10) for f in([2*i,2*i+2,2*i+3],[2*i,2*i+3,2*i+1])],'red',[x for i in range(10) for x in((-.3,.2)[i%2],)*2],None); m.F[-1]=m.F[-1]
    if v==0: u=lathe(m,[(.415,.155),(.445,.135),(.475,.125),(.51,.085),(.535,.03)],8,'sack',-.9,r,wob=.08,lean=l); lid_(m,u,'sack',-.3); knotted(m,(l[0]*.44,.435,0),.138,r,'wicker',.6,.012,7); string(m,[at(.40,.15,.15),at(.41,.25,.15),at(.30,.262,.15),at(.24,.235,.15)],.019,'wicker',.2)
    if v==1: u=lathe(m,[(.385,.215),(.415,.200),(.450,.06),(.455,.045),(.50,.055)],8,'wood',1.3,r,(.02,0,0),.04,lean=(.10,.02)); lid_(m,u,'wood',2.); [string(m,[at(.34,.185,a),at(.33,.262,a),at(.22,.262,a),at(.20,.245,a)],.020,'wicker',.0) for a in(.1,PI-.1)]
    if v==2: lid_(m,t,'ink',1.,-.05); string(m,[at(.44,.125,2.9),at(.46,.215,2.9),at(.34,.235,2.9),at(.28,.20,2.9)],.018,'wicker',.3)
THINGS={**{f'lo_lantern_{"abc"[v]}':(lambda m,v=v:lantern(m,v)) for v in range(3)},'lo_brazier_a':brazier,'lo_brazier_b':lambda m:brazier(m,1),'lo_anvil':anvil,'lo_coach':coach,'lo_cart_down':broken_cart,'lo_lectern_down':lectern,
    'lo_chest':chest,'lo_chest_open':lambda m:chest(m,True),**{f'lo_pot_{"abc"[v]}':(lambda m,v=v:pot(m,v)) for v in range(3)}}
if __name__=='__main__':
    for n,b in THINGS.items():
        if len(sys.argv)>1 and sys.argv[1] not in n: continue
        m=Model(n); m.skinned=False; b(m); m.save(False)
