"""Jory's people, back in the clothes they wore on the day of the threshing: her mother with the twin of the ribbon, her father with
an empty tool loop; and a dead farmer who still wants to know what his field is worth."""
import numpy as np
from kit import *
from figures import H0,A,leg,cloth,weapon
from people import head,limb_arms,torso
PI=np.pi; RNG=np.random.default_rng
def eyes(m,h,w=.050,y=.008,z=.136): [m.add(ell(h+(q*w,y,z),(.020,.023,.012)),'ink','Head') for q in (1,-1)]; [m.add(ell(h+(q*(w+.005),y+.009,z+.010),(.006,.007,.004)),'white','Head',1.) for q in (1,-1)]
def straws(m,at,ramp='straw'):      # a stalk or two that nobody has brushed off
    for (p,a) in at: m.add(tube([p,A(p)+A([np.cos(a),np.sin(a),.2])*.07,A(p)+A([np.cos(a),np.sin(a)*.6,.3])*.13],[.008,.008,.003],4),ramp,'spine_03',1.)
def mum_pell():           # tall, sleeves up, skirt hitched on one side for work, a rake's blisters bound with linen
    m=Model('mum_pell'); leg(m,'sack','x','leather','leather',.074,.064,.070,bias=.2,toe=.20); m.part='body'
    m.add(tube([(0,1.02,0),(0,1.20,0),(0,1.40,-.01),(0,1.52,-.02)],[.146,.158,.168,.078],12,flat=.84),'wax','spine_02',.9); cloth(m,[(1.40,.150,.140,.0),(1.20,.168,.158,.0),(1.02,.160,.152,.0)],'moss',.7,n=18,open_=(-154,154),tear=(0,0,.01),w=torso)
    cloth(m,[(1.03,.160,.152,.0),(.72,.215,.205,.0),(.38,.262,.245,.0),(.20,.285,.262,.0)],'plumcloth',.2,n=24,tear=(0,0,.0,.03),w=torso); m.add(tube([(.15,1.00,.10),(.235,.80,.09),(.215,.66,.12),(.14,.72,.19)],[.034,.052,.050,.016],7,flat=.7),'plumcloth','pelvis',1.0)      # hitched up
    cloth(m,[(1.01,.164,.158,.004),(.74,.216,.206,.006),(.48,.240,.226,.010)],'must',.9,n=10,open_=(-46,46),tear=(0,0,.02),w=torso); m.add(tube([(.168*np.sin(t),1.02,.160*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.020]*19,5),'leather','pelvis',.8)
    limb_arms(m,'wax','skin','skin',(.074,.062,.050),.8,roll='wax',skin_b=.1); m.part='head'; h=H0+(0,.0,.03); head(m,h,'skin',.1,(.014,.026,.148),('leafred',-.4),('red',-.6),wide=1.0); eyes(m,h)
    m.add(ell(h+(0,.050,-.030),(.134,.124,.134)),'leafred','Head',-.8); [m.add(tube([h+(q*.01,.168,-.02),h+(q*.088,.118,.078),h+(q*.128,.01,.045)],[.034,.040,.010],6),'leafred','Head',-.2+.4*q) for q in (1,-1)]
    P=[h+(.06,.02,-.13),h+(.11,-.12,-.11),h+(.125,-.24,-.03),h+(.115,-.35,.05)]; [m.add(ell(P[i]+(P[i+1]-P[i])*f,(.036,.044,.036)),'leafred','Head',-.6+.7*((i*2+int(f*2))%2)) for i in range(3) for f in (0,.5)]      # one plait over the shoulder
    p=P[3]; [m.add(tube([p,p+(q*.055,.035,.02),p+(q*.105,.02,.02),p+(q*.05,-.012,.02)],[.012,.026,.022,.010],6,flat=.5),'red','Head',.9+.3*q) for q in (1,-1)]; [m.add(tube([p,p+(q*.03,-.07,.02),p+(q*.045,-.13,.015)],[.012,.018,.006],5,flat=.5),'red','Head',.4) for q in (1,-1)]; m.add(tube([p+(0,-.01,0),p+(0,-.075,.0)],[.026,.006],6),'leafred','Head',.2)
    straws(m,[((.10,1.40,.13),.8),((-.13,1.34,.12),2.2)]); m.save()
def dad_pell():           # broad, thin where the hay kept him; braces, a neckcloth, a loop at the belt with nothing in it
    m=Model('dad_pell'); leg(m,'must','x','leather','leather',.094,.080,.084,bias=-.4,toe=.24); m.part='body'
    m.add(tube([(0,.88,-.01),(0,1.03,-.005),(0,1.22,.0),(0,1.42,-.01),(0,1.54,-.02)],[.176,.172,.200,.216,.092],14,flat=.80),'wax','spine_02',.5); [m.add(tube([(q*.09,1.50,.06),(q*.105,1.28,.172),(q*.095,1.02,.160)],[.017]*3,5),'leather','spine_02',.6) for q in (1,-1)]; [m.add(tube([(q*.09,1.50,-.09),(q*.06,1.26,-.175),(q*.09,1.02,-.155)],[.017]*3,5),'leather','spine_02',.6) for q in (1,-1)]
    m.add(tube([(.182*np.sin(t),1.01,.152*np.cos(t)) for t in np.linspace(0,2*PI,19)],[.024]*19,6),'leather','pelvis',.4); m.add(box((0,1.01,.160),(.030,.026,.010)),'bronze','pelvis',1.6)
    m.add(tube([(.192+.052*np.sin(t),.930+.075*np.cos(t),.035) for t in np.linspace(0,2*PI,13)],[.013]*13,5),'leather','pelvis',1.6)      # the empty loop
    limb_arms(m,'wax','skin','skin',(.090,.078,.062),.4,roll='wax',skin_b=.0); m.add(tube([(.115*np.sin(t),1.515-.02*np.cos(t),-.01+.105*np.cos(t)) for t in np.linspace(0,2*PI,17)],[.030]*17,6),'moss','spine_03',1.); m.add(tube([(0,1.49,.10),(-.03,1.42,.14),(-.05,1.36,.15)],[.026,.030,.006],5,flat=.5),'moss','spine_03',.5)
    m.part='head'; h=H0+(0,.0,.03); head(m,h,'skin',.2,(.022,.034,.154),('leafred',-1.2),None,wide=1.10); eyes(m,h,.052); m.add(ell(h+(0,-.098,.062),(.094,.064,.080)),'leafred','Head',-1.0); m.add(tube([h+(-.055,-.052,.126),h+(0,-.044,.146),h+(.055,-.052,.126)],[.012,.022,.012],6),'leafred','Head',-.3)
    m.add(ell(h+(0,.062,-.035),(.138,.112,.132)),'leafred','Head',-1.2); r=RNG(1640)
    for i in range(11): a=-2.3+4.6*(i+.5)/11+PI*0; m.add(tube([h+(.05*np.sin(a),.165,-.02+.05*np.cos(a)),h+(.128*np.sin(a),.118,.115*np.cos(a)-.01),h+(.150*np.sin(a),.045+r.normal(0,.015),.125*np.cos(a)-.02)],[.036,.038,.007],6),'leafred','Head',(-.4,-1.3)[i%2])
    straws(m,[((-.12,1.46,.10),2.4),((.16,1.44,.08),.6),((.02,1.32,.17),1.2)]); [m.add(tube([h+(x,.17,.02),h+(x+.05,.20,.05),h+(x+.10,.19,.07)],[.008,.008,.003],4),'straw','Head',1.) for x in (-.06,.03)]; m.save()
def farmer_dead():        # his best coat, grown too wide for bones; polite: the hat is off, held in front with both hands
    m=Model('farmer_dead'); leg(m,'char','x','leather','leather',.060,.052,.062,bias=.4,toe=.25); m.part='body'
    m.add(tube([(0,.88,-.01),(0,1.02,-.01),(0,1.22,.0),(0,1.40,-.01),(0,1.52,-.02)],[.120,.110,.132,.156,.064],12,flat=.80),'wax','spine_02',.2); m.add(tube([(0,1.00,.0),(0,1.20,.012),(0,1.40,.008)],[.150,.156,.160],14,flat=.86),'leafgold','spine_02',-1.2); [m.add(ell((0,y,.148),(.014,.014,.010)),'bronze','spine_02',1.2) for y in (1.34,1.25,1.16,1.07)]
    cloth(m,[(1.48,.150,.120,-.02),(1.26,.210,.178,.005),(1.02,.200,.178,.0),(.70,.240,.225,.0),(.44,.262,.245,-.01)],'moss',-.6,n=22,open_=(26,334),tear=(0,.0,.01,.02,.05),w=torso); [m.add(slab([(-.05,-.045),(.05,-.045),(.05,.04),(-.05,.04)],.012,(q*.150,.86,.165),e=(0,q*38,0)),'moss','pelvis',.8,flat=True) for q in (1,-1)]
    m.add(tube([(.10*np.sin(t),1.50,-.01+.092*np.cos(t)) for t in np.linspace(0,2*PI,15)],[.024]*15,6),'wax','spine_03',1.); m.add(tube([(-.05,1.47,.10),(.0,1.455,.12),(.05,1.47,.10)],[.020,.026,.020],5),'char','spine_03',1.)
    limb_arms(m,'moss','moss','bone',(.062,.050,.040),-.3,roll='wax',skin_b=.3); m.part='head'; h=H0+(0,-.005,.02)
    m.add(ell(h+(0,.03,-.01),(.120,.132,.134)),'bone','Head',.5); m.add(ell(h+(0,-.080,.045),(.084,.060,.082)),'bone','Head',.2); [m.add(ell(h+(q*.049,.012,.110),(.031,.034,.020)),'ink','Head') for q in (1,-1)]; [m.add(ell(h+(q*.049,.004,.124),(.009,.009,.006)),'soul','Head',1.6) for q in (1,-1)]; m.add(slab([(-.013,-.02),(.013,-.02),(0,.022)],.012,h+(0,-.038,.124)),'ink','Head',flat=True); [m.add(box(h+(-.036+.018*i,-.084,.122),(.007,.013,.006)),'wax','Head',.6) for i in range(5)]
    for q in (1,-1): m.add(tube([h+(q*.115,.06,.03),h+(q*.135,-.02,.03),h+(q*.105,-.105,.055)],[.022,.032,.012],6),'must','Head',-.2)      # whiskers
    [m.add(tube([h+(x,.16,-.01),h+(x*1.5+.05,.172,.02),h+(x+.13,.115,.03)],[.016,.016,.004],5),'must','Head',.5) for x in (-.08,-.05,-.02)]; m.save()      # combed across
def farmer_hat(m): m.add(tube([(0,0,-.010),(0,0,.0),(0,0,.008)],[.06,.205,.195],18),'must',bias=-1.2); m.add(tube([(0,0,.0),(0,0,.09),(0,.0,.105)],[.120,.108,.02],14),'must',bias=-.6); m.add(tube([(.122*np.sin(t),.122*np.cos(t),.022) for t in np.linspace(0,2*PI,17)],[.013]*17,5),'char',bias=.8)      # brim across, crown forwards
if __name__=='__main__': mum_pell(); dad_pell(); farmer_dead(); weapon('farmer_hat',farmer_hat)
