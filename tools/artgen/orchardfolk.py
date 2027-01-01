"""Whom one meets in the orchards and at the brook: windfalls with wasps in them, and the Topers, stuffed with straw and never quite upright."""
import numpy as np
from kit import *
from figures import A,weapon
from beasts import stalks,band
from placeprops import ring,lay
from roadfolk import rope
PI=np.pi; RNG=np.random.default_rng
# ---------------------------------------------------------------- windfall: an apple as big as a head, gone soft on one side. Origin = its middle; 0.34 in radius
def wf_apple(m):
    V,F=ell((0,0,0),(.33,.31,.33),nu=22,nv=16); V=np.array(V); r=np.hypot(V[:,0],V[:,2]); V[:,1]-=np.where(V[:,1]>0,1,-.7)*.13*np.exp(-(r/.12)**2); m.add((V,F),'apple',bias=-.9)
    m.add(ell((.10,-.05,-.12),(.27,.27,.25)),'must',bias=-1.4); [m.add(ell((.33*np.sin(a)*np.cos(b),.31*np.sin(b),.33*np.cos(a)*np.cos(b)),(.055,.050,.055)),'must',bias=-.4) for a,b in ((1.5,.3),(2.0,-.5),(-2.4,.2),(3.0,.6),(2.6,-.1))]
    m.add(tube([(.0,.17,.0),(.02,.30,-.01),(.07,.40,-.02)],[.026,.022,.030],6),'bark',bias=.8); m.add(tube([(.04,.33,-.01),(.17,.40,.05),(.28,.36,.09)],[.008,.060,.004],6,flat=.3),'moss',bias=.8)
    m.add(ell((.05,.04,.315),(.092,.086,.05)),'must',bias=.8); m.add(ell((.05,.04,.335),(.066,.062,.04)),'ink'); m.add(ell((.06,.045,.368),(.024,.024,.012)),'gold',bias=1.8)      # the wormhole; somebody looks out of it
    m.add(tube([(-.17,-.115,.265),(-.06,-.15,.300),(.07,-.14,.302),(.17,-.10,.27)],[.010,.020,.020,.010],6),'ink')      # a crack one could take for a mouth
    m.add(ell((-.11,.13,.262),(.055,.060,.030)),'wax',bias=.4)
def wf_baked(m):          # brown and wrinkled, with a skin of sugar
    V,F=ell((0,-.03,0),(.33,.26,.33),nu=26,nv=14); V=np.array(V); a=np.arctan2(V[:,0],V[:,2]); q=1-.075*np.abs(np.sin(a*5.5)); V[:,0]*=q; V[:,2]*=q; m.add((V,F),'must',bias=-.6); [m.add(tube([(.12*np.sin(a),.20,.12*np.cos(a)),(.29*np.sin(a),.10,.29*np.cos(a)),(.325*np.sin(a),-.06,.325*np.cos(a))],[.014,.018,.008],5),'leather',bias=1.2) for a in np.arange(.2,6.4,.57)]
    m.add(tube([(0,.16,0),(.03,.27,0)],[.022,.018],6),'char',bias=1.); m.add(ell((.05,.02,.31),(.06,.05,.03)),'ink',bias=.6); [m.add(ell((.2*np.sin(a),.20-.05*(a%2),.2*np.cos(a)),(.045,.018,.045)),'gold',bias=.2) for a in (.6,2.5,4.4)]
def wf_core(m): m.add(tube([(0,-.20,0),(0,-.10,0),(0,.02,0),(0,.14,0),(0,.20,0)],[.12,.07,.050,.075,.12],9),'wax',bias=-.4); [m.add(ell((.05*np.sin(a),.0,.05*np.cos(a)),(.014,.030,.014)),'ink',bias=1.) for a in (0,2.1,4.2)]; m.add(tube([(0,.20,0),(.03,.32,0)],[.018,.022],6),'bark',bias=.8)
# ---------------------------------------------------------------- Toper: a barrel of plaited straw in a waistcoat that has lost its buttons. Origin of the body at the hips, 0.70 above the floor
def tp_body(m,home=False):
    c,d=('must','char') if not home else ('straw','wicker'); m.add(ell((0,.34,.06),(.50,.52,.46),pw=2.2,nu=20,nv=15),c,bias=-1.2 if not home else -.8)
    for k in range(8): y=-.10+.118*k; q=np.sqrt(max(.10,1-((y-.34)/.56)**2)); rope(m,[(.50*q*np.sin(t),y,.06+.46*q*np.cos(t)) for t in np.linspace(0,2*PI,19)],.064,c if k%2 else d,b=(-1.4 if k%2 else .2) if not home else .2+.5*(k%2),k=19)
    V='plumcloth' if not home else 'moss'      # the waistcoat: open, because it has to be
    for q in (1,-1): P=[(q*(.52*s_)*np.sin(t),y,.06+.49*s_*np.cos(t)) for y,s_ in ((.02,.86),(.30,1.02),(.60,.90),(.80,.55)) for t in np.linspace(.62,2.75,8)]; F=[t for j in range(3) for i in range(7) for a in [j*8+i] for t in ([a,a+8,a+1],[a+1,a+8,a+9],[a,a+1,a+8],[a+1,a+9,a+8])]; m.add((A(P),A(F)),V,bias=.4)
    [m.add(ell((-.33+.02*k,.16+.20*k,.42+.02*k),(.030,.030,.018)),'gold',bias=1.) for k in range(3)]; rope(m,[(.47*np.sin(t),-.04,.05+.43*np.cos(t)) for t in np.linspace(0,2*PI,19)],.040,'sack',b=.4,k=22); m.add(tube([(.12,-.04,.47),(.16,-.20,.52),(.10,-.34,.50)],[.030,.036,.010],6),'sack',bias=.8); stalks(m,(0,0,.04),.40,.50,-.10,-.34,24,seed=71,ramp=c,th=.022,sq=.9,bias=-.6)
    m.add(ell((.10,.42,.50),(.10,.13,.03)),'must' if home else 'gore',bias=.2)      # wine down the front
def tp_body_h(m): tp_body(m,True)
def tp_head(m,home=False):  # origin at the neck: a sack, red where the cheeks are, tied up with a kerchief; the grin was sewn on straight
    m.add(ell((0,.18,.03),(.215,.205,.205)),'sack',bias=.4); [m.add(ell((q*.12,.13,.165),(.070,.052,.050)),'apple',bias=.9) for q in (1,-1)]; m.add(ell((0,.17,.235),(.052,.050,.055)),'apple',bias=1.6)
    m.add(tube([(-.13,.085,.185),(-.06,.045,.222),(.06,.045,.222),(.13,.085,.185)],[.012,.026,.026,.012],6),'ink'); [m.add(tube([(x,.085,.21),(x+.005,.015,.215)],[.006]*2,4),'leather',bias=1.) for x in (-.09,-.03,.03,.09)]
    for q in (1,-1): m.add(ell((q*.082,.235,.190),(.036,.022,.022)),'ink'); m.add(ell((q*.082,.230,.208),(.010,.010,.008)),'fire' if not home else 'white',bias=1.); m.add(tube([(q*.13,.262,.170),(q*.08,.262,.206),(q*.04,.246,.212)],[.012,.016,.010],5),'sack',bias=1.2)
    m.add(tube([(0,.33,.01),(0,.345,0),(0,.36,0)],[.225,.235,.20],14),'leather' if not home else 'wicker',bias=.6); m.add(tube([(.02,.35,-.01),(.03,.44,-.03),(.06,.50,-.05)],[.175,.15,.05],12),'leather' if not home else 'wicker',bias=.2); band(m,(0,.0,.02),.15,'red',.034,bias=.4); m.add(tube([(.06,-.01,.17),(.12,-.12,.22),(.10,-.22,.21)],[.030,.050,.008],6,flat=.5),'red',bias=.8); stalks(m,(0,.30,-.02),.16,.26,.02,-.14,12,seed=72,ramp='straw',th=.016,bias=.2)
def tp_head_h(m): tp_head(m,True); m.add(tube([(.17,.40,.10),(.24,.52,.10),(.27,.62,.12)],[.010,.008,.006],4),'moss',bias=1.); [m.add(ell((.27+.055*np.cos(a),.64+.055*np.sin(a),.13),(.036,.036,.014),nu=8,nv=5),'wax',bias=1.2) for a in np.arange(0,6.2,1.05)]; m.add(ell((.27,.64,.145),(.030,.030,.016)),'gold',bias=1.2)
def tp_leg(m): m.add(tube([(0,.04,0),(0,-.22,.02),(0,-.44,.0),(0,-.56,.0)],[.165,.150,.115,.11],10),'must',bias=-1.); [rope(m,[(.150*(1-.12*k)*np.sin(t),-.12-.16*k,.150*(1-.12*k)*np.cos(t)) for t in np.linspace(0,2*PI,11)],.036,'char',b=.4,k=10) for k in range(3)]; m.add(ell((0,-.62,.07),(.115,.085,.20)),'leather',bias=.8); m.add(box((0,-.60,.17),(.06,.03,.03),bev=.3),'gold',bias=.6)
def tp_arm_u(m): m.add(tube([(0,.03,0),(0,-.16,0),(0,-.32,0)],[.120,.115,.095],9),'wax',bias=-.6); m.add(tube([(0,-.28,0),(0,-.34,0)],[.115,.110],9),'wax',bias=.4)
def tp_arm_l(m): rope(m,[(0,.0,0),(0,-.14,0),(0,-.27,0)],.080,'must',b=-.8,k=5); m.add(tube([(0,.02,0),(0,-.26,0)],[.075,.062],8),'must',bias=-1.2); m.add(ell((0,-.34,.01),(.075,.085,.065)),'sack',bias=.6); [m.add(tube([(x,-.38,.02),(x*1.2,-.45,.05)],[.024,.018],5),'sack',bias=.8) for x in (-.04,.0,.04)]
def tp_jug(m):            # as big as his head; hangs from one finger. Origin at the handle
    m.add(tube([(0,-.10,.16),(0,-.13,.16),(0,-.24,.16),(0,-.40,.16),(0,-.56,.16),(0,-.60,.16)],[.070,.062,.11,.215,.200,.14],14),'bronze',bias=.4); m.add(tube([(0,-.112,.16),(0,-.115,.16)],[.05,.05],8),'ink'); m.add(tube([(0,-.14,.09),(0,-.03,.03),(0,-.06,-.02),(0,-.30,-.02)],[.024]*4,6),'bronze',bias=1.2); ring(m,(0,-.44,.16),.216,.016,'gold',.2,19); m.add(tube([(.05,-.12,.24),(.07,-.26,.31),(.05,-.44,.37)],[.012,.016,.006],5),'gore',bias=.6)
if __name__=='__main__':
    for n,b in {k:v for k,v in globals().items() if callable(v) and k[:3] in('wf_','tp_')}.items(): weapon(n,b)
