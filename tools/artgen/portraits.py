"""Portraits of everybody who speaks in act 1, 96 x 96 pixels: godot/assets/gen/portrait/<who>.kpng, three pictures side by side: calm, eyes shut, speaking (the beasts keep their mouths shut: one is told about them).
Clothes and colours are those of the figures in people.py. They look to the right, to where their words stand; the light comes from the left."""
import sys,os
from faces import *
PI=np.pi; INK='0c0e1b'; WHITE='f6ecca'
def both(f): return [f(-1),f(1)]
def arc(n,a,b): return np.linspace(a,b,n)
def osk(t):     # broad, bald, a ring of white curls, spectacles, a second chin; short of breath, kind
    b=Bust((5,29,-4),(46,43)); own=(0,16,0)
    b.add('wicker',[ball((0,-62,-8),(47,30,27)),ball((0,-44,-9),(30,14,19))],8,-1.2,own=own)
    b.add('linen',[slab((0,-60,17),(11,30,4),(-14,0,0),2)],0,-.6,own=own)
    b.face=b.add('skin',[ball((0,7,-3),(20,20,22)),ball((0,-9,4),(19,16,15)),ball((-10.5,-11,9),(7.5,7,7.5)),ball((10.5,-11,9),(7.5,7,7.5)),ball((0,-21.5,11),(7,5.5,7)),ball((0,-29,2),(17,7,13)),rod((0,-24,-5),(0,-42,-9),14,16),
        rod((0,2,18.5),(0,-5,22.5),2.0,3.2),ball((0,-6.6,23.4),(4.6,4.0,4.2)),ball((-4.2,-7.6,20.5),(2.4,2.2,2.8)),ball((4.2,-7.6,20.5),(2.4,2.2,2.8)),rod((-12,7,15),(-3,5.5,18.5),2.4),rod((12,7,15),(3,5.5,18.5),2.4),ball((0,-16.8,18),(5.5,1.8,2.6))],2.8,.0,
        cut=[ball((-8,.5,21),(5.4,3.6,3.6)),ball((8,.5,21),(5.4,3.6,3.6))])
    b.add('skin',both(lambda q:less(ball((q*20.5,-2,-3),(3.4,7,5),(0,q*18,q*-6)),ball((q*23,-1.5,-1.5),(2,4,3)))),1,.3)
    b.add('wax',[ball((19.6*np.sin(a)*(1+.05*np.sin(7*a)),5+3*np.sin(5*a)+(-6 if i%2 else 1),-5+20.5*np.cos(a)),(5.6,5.8,5.6)) for i,a in enumerate(arc(17,1.25,2*PI-1.25))],1.6,-.7)
    b.add('wicker',[rope([(27*np.sin(a),-36-5.5*np.cos(a),-6+21*np.cos(a)) for a in arc(22,.35,2*PI-.35)],[4,5,6,7,7.5,8]+[8]*10+[8,7.5,7,6,5,4])],3,-.9,own=own)
    b.add('iron',[rope([(q*(8.6 if q<0 else 8.0)-1.6+(6.6 if q<0 else 6.0)*np.sin(a),1.6+6.0*np.cos(a),23.5-abs(np.sin(a))*.8) for a in arc(17,0,2*PI)],.6) for q in (-1,1)]+[rod((-3.6,2.4,23.5),(.4,2.4,23.5),.6),rod((-16.6,2,23),(-21,3,0),.55),rod((13.6,2,23),(21,3,0),.6)],0,2.)
    b.add('wood',[rope([(43,-60,-16),(41,10,-16),(39,24,-16),(33,30,-16),(27,27,-16)],[1.9,1.8,1.7,1.5,1.2])],1,1.4,own=(0,0,0)); b.add('bronze',[rod((27,25,-16),(27,20,-16),1.4,5.6),slab((27,5.4,-16),(6,1.6,6),(0,20,0),.8)],.5,1.5,own=(0,0,0)); b.add('fire',[slab((27,13,-16),(4.6,6.4,4.6),(0,20,0),1.5)],0,-1.6,own=(0,0,0))
    b.render()
    for y,w in ((14.5,9),(18,7)): b.stroke([(-w,y),(-w*.3,y+1),(w*.4,y+.6),(w,y-.4)],-1)
    for q in (-1,1): b.stroke([(q*6,-7),(q*9,-11),(q*9.6,-15)],-1.3); b.stroke([(q*11,-5.4),(q*7,-6),(q*4,-5)],-1)
    k=dict(k='3a1f22',l='7a4236',w='ecdcb4',i='3d6c8c',p=INK,c='ffffff',s='a9664c')
    near,far=(['        ','sl    ls',' kkkkkk ','  llll  '],['      ','l    l',' kkkk ','  ll  ']) if t=='shut' else ([' kkkkkk ','kwwiipck','lwwiippl',' lwwiwl ','  ssss  '],[' kkkk ','kwiipc','lwiipw',' lwil ','  ss  '])
    b.stamp((-8,1),near,k,dx=1); b.stamp((8.4,1),far,k,dx=0)
    for q in (-1,1): b.dab([(q*3.4,8.4),(q*7,10.4),(q*11,9.6),(q*14,7)],'f6ecca',1); b.stroke([(q*3.4,6.8),(q*8,7.8),(q*13,6)],-1)
    if t=='say': b.dab([(-6,-15),(-3,-14.6),(3,-14.6),(6,-15)],'3a1f22',2); b.dab([(-3,-16),(3,-16)],'8a2430')
    else: b.dab([(-7.4,-13.6),(-4,-15),(0,-15),(4,-15),(7.6,-13.4)],'7a4236')
    b.stroke([(-3,-17),(3,-17)],1); b.stroke([(-4,-19),(4,-19)],-1.2)
    return b
def tamsin(t):  # wide shoulders, a square jaw, a red band round black hair; looks at everything as if it might be mended. The hammer on her shoulder
    b=Bust((2,31,5),(47,42)); own=(0,20,0)
    b.add('plumcloth',[ball((0,-58,-8),(50,22,20)),rod((0,-36,-8),(0,-50,-6),13,20),ball((-33,-54,-6),(17,17,16)),ball((33,-54,-6),(17,17,16))],5,.1,own=own)
    b.add('leather',[slab((0,-68,14),(17,22,6),(-10,0,0),3),rod((-13,-50,15),(-19,-34,-2),3),rod((13,-50,15),(19,-34,-2),3)],2,1.,own=own)
    b.face=b.add('skind',[ball((0,8,-3),(18.5,20,21)),ball((0,-7,4),(16.5,17,15)),ball((-10.5,-6,10),(5.5,4,6)),ball((10.5,-6,10),(5.5,4,6)),rod((-11,-19,3),(-3,-24,11),4),rod((11,-19,3),(3,-24,11),4),ball((0,-23,12),(5.4,4.4,5)),rod((0,-16,-6),(0,-42,-8),11,12.5),
        rod((0,4,17.5),(0,-1,20.8),1.8,2.4),rod((0,-1,20.8),(0,-6,22.4),2.2,2.5),ball((0,-7.2,21.6),(3.2,2.7,3.2)),ball((-3.4,-7.8,19.4),(2.1,1.9,2.4)),ball((3.4,-7.8,19.4),(2.1,1.9,2.4)),rod((-12,6.5,14),(-3,5,17.5),2.1),rod((12,6.5,14),(3,5,17.5),2.1),ball((0,-14.2,18.2),(5.6,1.7,2.4)),ball((0,-17.4,17.6),(5,2,2.6))],2.4,.6,
        cut=[ball((-7.8,.4,19.4),(5,3.2,3.4)),ball((7.8,.4,19.4),(5,3.2,3.4))])
    b.add('skind',both(lambda q:less(ball((q*18.6,-2,-3),(2.8,6.4,4.6),(0,q*18,q*-6)),ball((q*21,-1.5,-1.5),(1.8,3.8,2.8)))),1,.7)
    b.add('gold',[rope([(q*20.5+2.2*np.sin(a),-11.4+2.6*np.cos(a),-2) for a in arc(9,0,2*PI)],.8) for q in (-1,1)],0,1)
    b.add('black',[ball((0,12,-6),(21.5,20,22)),ball((3,26,6),(14,9,13))]+[rod((x,30,6),(x*1.3+2,z,17.5-abs(x)*.35),4.2,2.4) for x,z in ((-11,16),(-5,17.5),(1,16.5),(7,17.5),(12,15.5))]+[ball((-17,6,-8),(6,14,10)),ball((17,6,-8),(6,14,10)),ball((-4,6,-26),(12,12,8))],2,1.8,cut=[ball((0,-5,22),(17.5,23,20)),ball((0,-20,8),(30,16,18))])
    b.add('red',[rope([(21*np.sin(a),11.6+1.6*np.cos(a),-4.5+22.4*np.cos(a)) for a in arc(26,0,2*PI)],2.3),rod((-4,9,-27),(-18,2,-28),3.4,3),rod((-18,2,-28),(-24,-10,-26),3,1.4)],1,.1)
    b.add('black',[rope([(x,28,12),(x+3,18,19.5),(x*1.2+4.5,e,20.5-abs(x)*.25)],[4,3,.8]) for x,e in ((-9,7),(-2,9),(6,6.5))],1.4,2.4)
    b.add('wood',[rod((-37,-60,20),(-33,18,-16),2.2)],0,1.6,own=(0,0,0)); b.add('iron',[slab((-33,17,-16),(5.6,5.6,11),(0,66,-6),1.4)],0,1.8,own=(0,0,0))
    b.render()
    k=dict(k='1e1012',l='3c2019',w='ecdcb4',i='794732',p=INK,c='ffffff',s='5a3224')
    near,far=(['        ','l     ls',' kkkkkk ','  llll  '],['      ','l    l',' kkkk ','  ll  ']) if t=='shut' else (['lkkkkkl ','kkkkkkkk',' wwiipck','  lwiil ','   sss  '],['kkkkkl','kkkkkk','wiipck',' liil ','  ss  '])
    b.stamp((-7.8,.6),near,k,dx=0); b.stamp((8.2,.6),far,k)
    b.dab([(-3.2,4.6),(-7,6.6),(-12.6,5.6)],INK,1); b.dab([(3.2,5.6),(7,8.4),(12.6,6.4)],INK,1)
    b.stroke([(-5.6,-7),(-8,-11),(-8,-14)],-1)
    if t=='say': b.dab([(-5,-14.6),(5,-14)],'1e1012',2)
    else: b.dab([(-6,-15.8),(-2,-15.4),(2,-15.4),(6.6,-13.6)],'3c2019')
    b.dab([(-3.4,-14),(0,-14.4),(3.4,-13.6)],'6c2a28'); b.dab([(-3,-17.2),(3,-16.8)],'a84a3c'); b.stroke([(-3.6,-19.6),(3.6,-19.4)],-1.2)
    b.stroke([(-13,-7),(-9,-9)],-1.6,1); b.stroke([(-14,-9),(-11,-10)],-1.6)
    return b
def fist(c,s=1.,q=1,thumb=True):      # four fingers closed round something that stands upright, seen from their backs; the thumb lies across
    c=A(*c); f=[rod(c+A(-5*q,3.6-2.9*i,1)*s,c+A(1.5*q,4-2.9*i,4.4)*s,1.6*s,1.5*s) for i in range(4)]
    return f+[ball(c+A(-6*q,-1,-1)*s,(4.6*s,6*s,4*s))]+([rod(c+A(-6*q,3,2)*s,c+A(1*q,7.4,3.6)*s,1.7*s,1.4*s)] if thumb else [])
def candle(b,at,h,c='wax',own=(0,0,0),lit=True):
    x,y,z=at; b.add(c,[rod((x,y,z),(x,y+h,z),2.6,2.4),ball((x-1.8,y+h-3,z+1.4),(1.2,3.4,1.2))],.6,.6,own=own)
    if lit: b.add('fire',[ball((x,y+h+6,z),(2.5,4.4,2.4)),rod((x,y+h+7,z),(x+.8,y+h+13,z),1.6,.2)],2,2.4,own=own,gain=.4)
def maud(t):    # round and quick, a red kerchief, straw hair that gets out; candles on a string round her neck, wax on her cheek
    b=Bust((3,24,7),(48,47)); own=(0,14,0)
    b.add('heather',[ball((0,-58,-8),(45,28,26)),ball((0,-37,-8),(27,10,17))],7,.2,own=own)
    b.face=b.add('skin',[ball((0,6,-3),(18.5,18.5,20)),ball((0,-9,4),(19,14.5,14.5)),ball((-11,-8.5,10),(7.6,6.6,7)),ball((11,-8.5,10),(7.6,6.6,7)),ball((0,-19.4,11.5),(5.4,4.4,5.4)),ball((0,-24,3),(15,6,11.5)),rod((0,-18,-6),(0,-40,-8),12.5,14),
        rod((0,2,17.6),(0,-3.4,20.4),1.5,2.2),ball((0,-4.8,21.6),(3.4,3.0,3.4)),ball((-3,-5.8,19.2),(1.9,1.7,2.2)),ball((3,-5.8,19.2),(1.9,1.7,2.2)),rod((-11,6.4,14.4),(-3,5.4,17),1.8),rod((11,6.4,14.4),(3,5.4,17),1.8),ball((0,-13.2,17.6),(5.4,1.6,2.4)),ball((0,-16,17),(4.4,1.8,2.4))],2.4,.3,
        cut=[ball((-7.6,.6,19.6),(5,3.4,3.4)),ball((7.6,.6,19.6),(5,3.4,3.4))])
    b.add('straw',[rope([(x,17,16),(x*1.35,9,17.5-abs(x)*.25),(x*1.75,e,11-abs(x)*.2)],[1.5,1.8,.6]) for x,e in ((-11,-8),(-8.6,0),(-5.6,5),(8,3),(10.5,-4))]+[ball((-17,4,3),(4,9,8)),ball((17,4,3),(4,9,8))],1.2,-.6)
    b.add('red',[ball((0,13,-5),(21.5,17,22)),rope([(21*np.sin(a),9.5+3*np.cos(a),-4+22*np.cos(a)) for a in arc(24,0,2*PI)],2.2)],1.4,-.4,cut=[ball((0,-9,22),(18.5,20,21)),ball((0,-20,4),(34,24,34))])
    b.add('red',[rod((-2,2,-26),(-16,-8,-28),4.4,4.6),rod((-16,-8,-28),(-25,-27,-25),4.6,1.2),rod((-6,2,-27),(-24,-3,-28),4,3.6),rod((-24,-3,-28),(-34,-14,-26),3.6,.8)],1.4,-.4)
    b.add('leather',[rope([(-26,-31,8),(-17,-38,18),(-7,-41.4,22),(4,-41.4,22),(14,-38,19),(23,-31,10)],.8)],0,1,own=own)
    for x,y,z,L,c in ((-21.5,-34.5,14,11,'wax'),(-14.5,-39,20,13,'red'),(-7,-41.4,23,10,'wax'),(1,-41.8,24,14,'gold'),(8.6,-40,23,11,'wax'),(16.4,-36.5,20,13,'red')): b.add(c,[rod((x,y-2.4,z),(x*1.03,y-L,z+1.6),1.5,2.5),rod((x,y,z),(x,y-3,z),.6,.6)],.6,.7 if c!='gold' else 0,own=own)
    b.render()
    k=dict(k='3a1f22',l='7a4236',w='f6ecca',i='576a4d',p=INK,c='ffffff',s='a9664c')
    near,far=(['        ','l     ls',' kkkkkk ','  ssss  '],['      ','l    l',' kkkk ','  ss  ']) if t=='shut' else ([' kkkkkk ','kwwiipck','lwwiippk',' lwwiwl ','  ssss  '],[' kkkk ','kwiipc','lwiipw',' lwil ','  ss  '])
    b.stamp((-7.6,1),near,k); b.stamp((8,1),far,k)
    b.dab([(-3.4,6),(-7,8.4),(-12.4,7)],'7c4d2c',1); b.dab([(3.4,7),(7.6,10.2),(12,8)],'7c4d2c',1)
    for q in (-1,1): b.stroke([(q*4.6,-6),(q*7.4,-9.6),(q*7.8,-12.6)],-1)
    b.dab([(-11.5,-6),(-9,-6)],'dc7a68',2); b.dab([(-13,-5),(-8,-5)],'e08a74',0); b.dab([(11,-5.6),(12.6,-6)],'c2644f',2)
    if t=='say': b.dab([(-4.6,-13.4),(4.6,-13.4)],'3a1f22',2); b.dab([(-3.4,-12.8),(3.4,-12.8)],'f6ecca'); 
    else: b.dab([(-6.4,-12.6),(-3.4,-13.8),(3,-14.2),(6.4,-12.2)],'7a4236')
    b.dab([(-3.4,-15.8),(3.2,-15.6)],'c4604e'); b.stroke([(-3.4,-18),(3.4,-18)],-1)
    b.stamp((-12.6,-10.4),['cc ','ccs',' cs',' c '],dict(c='fbf4e4',s='dac79e'))
    return b
def wat(t):     # her brother: the same nose and hair on a long, bent man; what the tallow left of him. He holds the light, and his thumbs are bandaged
    b=Bust((9,27,10),(50,46)); own=(12,20,0)
    b.add('bone',[ball((-6,-54,-14),(44,30,26)),ball((-8,-34,-20),(30,16,18))],8,-1.3,own=own)
    b.add('bone',[rope([(27*np.sin(a),-35-5*np.cos(a),-8+20*np.cos(a)) for a in arc(22,.5,2*PI-.5)],[2.5,3.5,4.5,5.5,6.5,7]+[7.6]*10+[7,6.5,5.5,4.5,3.5,2.5])],2.6,-.7,own=own)
    b.face=b.add('shell',[ball((0,9,-4),(16.6,18.5,20)),ball((0,-9,3),(13.2,18,13.5)),ball((-9.4,-4.6,10),(4.6,3.2,5)),ball((9.4,-4.6,10),(4.6,3.2,5)),rod((-9,-19,2),(-2.4,-25,10),3),rod((9,-19,2),(2.4,-25,10),3),ball((0,-25,11.4),(4,3.6,4)),rod((0,-16,-6),(0,-42,-14),8.4,9.5),
        rod((0,4,16.4),(0,-3,20.4),1.4,2),ball((0,-6,21.8),(3,2.8,3.4)),ball((-2.8,-7,19),(1.7,1.6,2.2)),ball((2.8,-7,19),(1.7,1.6,2.2)),rod((-11,7,12.6),(-3,6.4,16.4),1.9),rod((11,7,12.6),(3,6.4,16.4),1.9),ball((0,-16,15.6),(4.6,1.4,2.2)),ball((0,-18.6,15.2),(3.8,1.5,2.2))],2.2,-1.,
        cut=[ball((-7,.8,18.4),(4.8,4.2,4)),ball((7,.8,18.4),(4.8,4.2,4)),ball((-14,-14,10),(5,7,6)),ball((14,-14,10),(5,7,6))])
    b.add('shell',both(lambda q:less(ball((q*16.6,-3,-3),(3,7,5),(0,q*22,q*-8)),ball((q*19,-2.5,-1.5),(1.8,4.2,3)))),1,-1)
    b.add('straw',[ball((0,15,-7),(18.6,15.5,19.5))]+[rope([(x,27,2),(x*1.2,19,14-abs(x)*.3),(x*1.45,e,16-abs(x)*.45)],[3.6,3.2,.8]) for x,e in ((-11,3),(-6,9),(-1,11),(5,8),(10,2))]+[rope([(q*15,12,-4),(q*19,0,-6),(q*(19+i),-13-2*i,-8-3*i)],[5,3.6,.8]) for q in (-1,1) for i in range(3)],1.2,-1.7,cut=[ball((0,-7,22),(15,20,19))])
    b.add('wax',[ball((-9,29,2),(8,4,8)),ball((-14,23,6),(3,7,3)),ball((-7,24,12),(2.4,6,2.4)),ball((-1,28,7),(6,3,6)),ball((-16,14,7),(1.8,4,1.8))],2,.2)       # a cap of old wax
    b.add('wood',[rope([(-52,-16,0),(-24,-15,-14),(20,-15,-22),(52,-18,-18)],1.5)],1,1.6,own=(0,0,0))      # the rod with his candles, as the figure carries it
    for x,L,c in ((-44,15,.3),(-37.5,21,.8),(-31,12,.1)): b.add('wax',[rod((x,-21,4),(x+.4,-21-L,6),1.7,2.4),rod((x,-16,2),(x,-21,4),.6,.6)],.5,c,own=(0,0,0))
    for x,z,H,lit in ((-9,0,7,1),(-3,4,4.4,0)):
        b.add('wax',[rod((x,30,z),(x,31+H,z),2.1,1.9)],.8,.5)
        if lit: b.add('fire',[ball((x,31+H+4,z),(1.9,3.4,1.9)),rod((x,31+H+5,z),(x+.5,31+H+9,z),1.2,.2)],1.4,2.4,gain=.4)
    b.add('shell',fist((33,-29,14),1.15,-1,False),1,-.6,own=(0,0,0)); b.add('bone',[rod((44,-52,6),(39,-34,10),9,6.4)],1,-1,own=(0,0,0))
    b.add('wax',[rod((38,-27,21),(33.6,-16,21),3.2,3.4)],1,-.1,own=(0,0,0)); candle(b,(29.4,-34,14),20)
    b.render()
    k=dict(k='3a2a38',l='6a5060',w='f0e2cc',i='8fa8a0',p=INK,c='ffffff',s='967a80')
    near,far=(['        ','l     ls',' kkkkkk ','  ssss  '],['      ','l    l',' kkkk ','  ss  ']) if t=='shut' else (['  kkkkk ',' kwiiclk','kwwippwl','lwwwiiwl',' lllll  ','  sss   '],[' kkkk ','kwiicl','kwippl','lwiiwl',' lll  '])
    b.stamp((-7,.8),near,k); b.stamp((7.6,.8),far,k)
    b.dab([(-2.6,8.8),(-6,8),(-11.4,4.6)],'7c4d2c',1); b.dab([(3,9),(6.6,8),(11,4.6)],'7c4d2c',1)
    for q in (-1,1): b.stroke([(q*4.4,-7),(q*6.8,-12),(q*7,-16)],-1); b.stroke([(q*10,-5),(q*7,-6),(q*4.4,-4)],-1)
    if t=='say': b.dab([(-3.6,-16.4),(3.6,-16.4)],'3a2a38',2)
    else: b.dab([(-5.6,-17.8),(-2,-16.8),(2,-16.8),(5.6,-17.6)],'6a5060')
    b.stroke([(-3,-21),(3,-21)],-1.4); b.stroke([(-8,15),(5,15.6)],-1); 
    return b
def ghost(t):   # laid the table for forty-eight: an old brother with a tonsure and a long lip, hardly there any more below the collar; counts a spoon
    b=Bust((7,30,-7),(44,42)); own=(0,16,0)
    b.add('bone',[ball((0,-60,-8),(36,30,22)),ball((0,-40,-9),(23,11,15))],7,-1.2,own=own)
    b.add('bone',[rope([(22*np.sin(a),-33-6*np.cos(a),-7+18*np.cos(a)) for a in arc(22,.45,2*PI-.45)],[2.5,3.5,4.5,5,5.5,6]+[6.4]*10+[6,5.5,5,4.5,3.5,2.5])],2.6,-.4,own=own)
    b.face=b.add('drown',[ball((0,9,-4),(17,20,20)),ball((0,-8,3),(14,17,14)),ball((-9.6,-5,9.6),(5,3.6,5.4)),ball((9.6,-5,9.6),(5,3.6,5.4)),ball((0,-25,10),(5.4,4.4,5.4)),rod((0,-16,-6),(0,-42,-8),8,9),
        rod((0,4,16.6),(0,-3,22.4),1.5,2.2),rod((0,-3,22.4),(0,-9,22.6),2.4,2.2),ball((-2.8,-8.6,19.4),(1.8,1.6,2.2)),ball((2.8,-8.6,19.4),(1.8,1.6,2.2)),rod((-11,7,12.8),(-3,6,16.6),2),rod((11,7,12.8),(3,6,16.6),2),ball((0,-14.4,16.4),(5.4,3,2.4)),ball((0,-19,15.4),(4,1.5,2.2))],2.4,.5,
        cut=[ball((-7.2,.6,18.6),(4.8,3.6,3.6)),ball((7.2,.6,18.6),(4.8,3.6,3.6))])
    b.add('drown',both(lambda q:less(ball((q*17,-3,-3),(3.4,8,5.6),(0,q*24,q*-8)),ball((q*19.6,-2.5,-1.5),(2,5,3.4)))),1,.6)
    b.add('dust',[ball((17.6*np.sin(a),9+1.6*np.sin(5*a)+(1.5 if i%2 else -1),-5+19*np.cos(a)),(3.8,4.6,3.8)) for i,a in enumerate(arc(21,.95,2*PI-.95))]+[ball((q*15,1,-5),(3.4,6,5)) for q in (-1,1)],1.6,.1)
    b.add('ice',[ball((33,14,16),(4.8,7,2),(0,-20,-8)),rod((32,8,16),(28.6,-22,18),1.5,1.3)],1,-.6,own=(0,0,0),cut=[ball((33,14.5,19),(3.4,5.2,2),(0,-20,-8))],kc=.6)
    b.add('drown',fist((35,-20,15),1.,-1),1,.4,own=(0,0,0)); b.add('bone',[rod((45,-52,6),(41,-27,11),10,7)],1,-1,own=(0,0,0))
    b.render()
    k=dict(k='1a2634',l='40606e',w='e4ece0',i='608690',p='1a2634',c='ffffff',s='608690')
    near,far=(['        ','l     ls',' kkkkkk ','  ssss  '],['      ','l    l',' kkkk ','  ss  ']) if t=='shut' else (['        ',' kkkkkk ','kwwippck',' lwwppl ','  ssss  '],['      ',' kkkk ','kwippl',' lwpl ','  ss  '])
    b.stamp((-7.2,1),near,k); b.stamp((7.8,1),far,k)
    b.dab([(-2.6,6.4),(-6,9.4),(-12.6,9),(-15,6)],'dfe4dc',1); b.dab([(3,7),(6.6,10),(12,8.6)],'dfe4dc',1)
    for q in (-1,1): b.stroke([(q*4.6,-9),(q*7.6,-14),(q*7.4,-19)],-1)
    for y,w in ((14.6,8),(18.4,6)): b.stroke([(-w,y),(0,y+.8),(w,y)],-1)
    if t=='say': b.dab([(-3,-18),(3,-18)],'1a2634',2)
    else: b.dab([(-5.4,-18.4),(0,-17.6),(5,-18.4)],'2a3e4e')
    b.stroke([(-3,-21.6),(3,-21.6)],-1.2); b.fade=80
    return b
def monk(t):    # thirty years a copyist, then dead: deep in his hood, sunken cheeks, a quill still in his fingers, ink where he bit them. He begs
    b=Bust((12,25,-9),(47,48)); own=(6,16,0)
    b.add('bone',[ball((0,-60,-10),(42,32,24)),ball((0,-36,-10),(25,12,16))],8,-1.9,own=own)
    b.face=b.add('mould',[ball((0,7,-4),(15.6,18,18)),ball((0,-9,2),(12,16,12.5)),ball((-9,-4,9.6),(4.4,2.8,4.6)),ball((9,-4,9.6),(4.4,2.8,4.6)),rod((-9,-18,1),(-2,-23.6,9),2.6),rod((9,-18,1),(2,-23.6,9),2.6),rod((0,-16,-6),(0,-42,-8),7.6,8.6),
        rod((0,4,15.4),(0,-2,19),1.3,1.7),ball((0,-5,19.6),(2.4,2.2,2.8)),ball((-2.3,-5.8,17.2),(1.4,1.3,2)),ball((2.3,-5.8,17.2),(1.4,1.3,2)),rod((-10.4,7.2,11.6),(-2.6,7,15.6),2.1),rod((10.4,7.2,11.6),(2.6,7,15.6),2.1),ball((0,-14.6,14),(4.8,3,2.4))],2.2,1.6,
        cut=[ball((-6.6,.8,17),(5,4.4,4.6)),ball((6.6,.8,17),(5,4.4,4.6)),ball((-12.6,-13,9),(5,7,6)),ball((12.6,-13,9),(5,7,6))])
    b.add('bone',[ball((0,5,-6),(23.5,25,25)),rod((0,16,-10),(-9,27,-20),17,9),rod((-9,27,-20),(-24,20,-24),9,5),rod((-24,20,-24),(-29,8,-24),5,3.2),ball((0,-12,-6),(23,22,21)),ball((0,-28,-8),(25,12,19))],7,-1.,cut=[ball((0,-1,20),(14.6,22,26)),ball((0,-22,18),(11,12,18))],kc=3)
    b.add('bone',[rope([(15.8*np.sin(a),0+20*np.cos(a),13.6+2.4*np.cos(a)-abs(np.sin(a))*3) for a in arc(24,-2.55,2.55)],2.)],1,.2)
    b.add('mould',fist((27,-31,18),1.05,-1),1,1.4,own=(0,0,0)); b.add('bone',[rod((40,-56,8),(35,-37,13),10,7)],1,-1.2,own=(0,0,0))
    b.add('wax',[lambda p: ball((37,4,14),(4.6,19,1.6),(0,-20,-12))(p)],0,.0,own=(0,0,0)); b.add('wood',[rod((24.6,-40,24),(33,-12,18),.9)],0,2,own=(0,0,0))
    b.render()
    k=dict(k='1a1418',l='42302a',w='d8c9aa',i='ac9262',p='1a1418',c='f6ecca',s='5a4433')
    near,far=(['        ','l     l ',' kkkkkk ','  llll  '],['      ','l    l',' kkkk ','  ll  ']) if t=='shut' else ([' lkkkkl ','lkkkkkkl','kkwiipkk',' kwiiwk ','  llll  '],[' lkkl ','lkkkkl','kwiipk',' kiwk ','  ll  '])
    b.stamp((-6.6,.6),near,k); b.stamp((7,.6),far,k)
    b.dab([(-2.4,9.6),(-6,8.4),(-10.6,5)],'2c2022'); b.dab([(2.6,9.6),(6,8.4),(10,5)],'2c2022')
    for q in (-1,1): b.stroke([(q*3.6,-6),(q*6,-11),(q*6,-15)],-1); 
    b.stroke([(-5,13),(0,12),(5,13)],-1); b.stroke([(-2,8),(-1.4,11)],-1); b.stroke([(2,8),(1.4,11)],-1)
    if t=='say': b.dab([(-3.6,-14.4),(3.6,-14.4)],'0d181d',3)
    else: b.dab([(-5.4,-15.8),(-2,-14.4),(2,-14.4),(5.4,-15.6)],'26091b',0); b.dab([(-3,-15.6),(3,-15.6)],'0d181d')
    b.stroke([(-2,-18.6),(2,-18.6)],-1)
    for y in (47,51,55): b.stroke([(84,y),(80,y+4)],-1,free=True)
    b.dab([(69,75),(72,74)],INK,2,free=True); b.dab([(70,82),(71,82)],INK,1,free=True)
    return b
NOVICES=[dict(turn=(4,26,-6),fl=('wax','red','wax','gold'),leaf='moss',w=1.,jaw=1.),dict(turn=(8,18,9),fl=('red','apple','red','red'),leaf='grass',w=.92,jaw=1.03,gap=1),
    dict(turn=(-4,34,3),fl=('gold','straw','gold','wax'),leaf='moss',w=1.09,jaw=.9,crack=1),dict(turn=(12,30,-13),fl=('plumcloth','wax','heather','wax'),leaf='grass',w=.96,jaw=1.,frown=1),
    dict(turn=(2,14,13),fl=('wax','wax','straw','wax'),leaf='wicker',w=1.04,jaw=1.06,crack=2),dict(turn=(6,38,5),fl=('red','gold','ice','wax'),leaf='moss',w=.9,jaw=.92,gap=2)]
def novice(i):  # the freed ones: small bare skulls in habits too large for them, each with a wreath of its own; no two hold their heads alike
    v=NOVICES[i]
    def f(t):
        b=Bust(v['turn'],(48,50)); own=(0,16,0); w=v['w']; j=v['jaw']; d=-4 if t=='say' else 0; r=np.random.default_rng(40+i)
        b.add('sack',[ball((0,-62,-8),(34,30,22)),ball((0,-42,-8),(22,10,15))],7,-1.,own=own)
        b.add('bone',[rod((0,-14,-6),(0,-42,-8),4.6,5)],1,-.8)
        b.face=b.add('bone',[ball((0,9,-4),(21*w,20,22)),ball((0,-4,8),(14.5*w,9,11)),rod((-14*w,-3,8),(-9*w,-6,13),3.2),rod((14*w,-3,8),(9*w,-6,13),3.2),rod((-12*w,3.8,14.4),(-3,7.4,18),2.),rod((12*w,3.8,14.4),(3,7.4,18),2.),ball((0,-10.4,13),(8*w,4.4,6))],3.2,.45,
            cut=[ball((-7.6*w,-.4,18.4),(5.6,5.4,8),(0,0,v.get('frown',0)*-14)),ball((7.6*w,-.4,18.4),(5.6,5.4,8),(0,0,v.get('frown',0)*14)),ball((-1.3,-7,20),(1.5,2.7,4),(0,0,-14)),ball((1.3,-7,20),(1.5,2.7,4),(0,0,14)),ball((-17*w,-9,10),(4,5,7)),ball((17*w,-9,10),(4,5,7))],kc=1.2)
        b.face=[b.face,b.add('bone',[rope([(-13.6*w,-6+d*.2,0),(-11.6*w,-15*j+d,5),(-5*w,-20*j+d,13),(5*w,-20*j+d,13),(11.6*w,-15*j+d,5),(13.6*w,-6+d*.2,0)],[2.6,3,3.4,3.4,3,2.6]),ball((0,-18*j+d,12),(6.4*w,3.6,4.6))],2.4,.1)]
        b.add('ink',[ball((0,-8,2),(11*w,8.6,9)),ball((-7.6*w,-.4,10.4),(6.4,6.2,5.2)),ball((7.6*w,-.4,10.4),(6.4,6.2,5.2)),ball((0,-7,13),(3,3,4))],0,0)
        b.add('sack',[rope([(24*np.sin(a),-33-5*np.cos(a),-7+19*np.cos(a)) for a in arc(22,.4,2*PI-.4)],[3,4,5,6,6.5,7]+[7.4]*10+[7,6.5,6,5,4,3])],2.6,-.4,own=own)
        b.add(v['leaf'],[rope([(22.4*w*np.sin(a),19+2*np.cos(a)+1.2*np.sin(5*a+i),-4+23*np.cos(a)) for a in arc(30,0,2*PI)],[2.6+.6*np.sin(9*a) for a in arc(30,0,2*PI)])]+[ball((24.5*w*np.sin(a),19+2*np.cos(a)+q*3.4,-4+25*np.cos(a)),(3.6,1.6,1.4),(0,0,q*40)) for a in arc(12,-1.6,1.9) for q in (1,-1)],.6,.5)
        for n,a in enumerate(arc(6,-1.35,1.5)+r.uniform(-.1,.1,6)):
            c=v['fl'][n%4]; P=A(24.6*w*np.sin(a),20+2*np.cos(a)+1.5*(-1)**n,-4+25.6*np.cos(a)); b.add(c,[ball(P+A(3*np.cos(g)*np.cos(a),3*np.sin(g),-3*np.cos(g)*np.sin(a)),(2.3,2.3,1.9)) for g in arc(6,0,2*PI)[:-1]],.5,.7); b.add('gold' if c!='gold' else 'leather',[ball(P*A(1.05,1,1.05),(1.6,1.6,1.6))],0,1)
        b.render()
        for n in range(-3,4):
            if v.get('gap')==1 and n==1 or v.get('gap')==2 and n==-2: b.dab([(n*2.3*w,-12.6),(n*2.3*w,-15)],INK,free=False)
            if n<3: b.dab([((n+.5)*2.3*w,-12.8),((n+.5)*2.3*w,-14.6)],'4d3f4b')
        if v.get('crack'): q=(-1,1)[v['crack']-1]; b.dab([(q*4,15),(q*6.6,11.6),(q*5.4,9.4),(q*8.4,7.4)],'7b685f')
        for q in (-1,1): b.stamp((q*7.6*w,-.6),['gg'] if t!='shut' else ['..'],dict(g='ad9778'),dx=2)          # what is left of a look
        return b
    return f
def penny(t):   # a mule who has seen the bags: long ears, pale muzzle and spectacles of pale hair, a red halter; everybody's things behind her
    b=Bust((26,42,3),(38,50)); own=(0,30,0)
    b.add('bark',[ball((-8,-54,-22),(22,30,22)),rod((0,4,-14),(-7,-46,-20),12,18)],6,.2,own=(0,42,0))
    b.add('red',[ball((-30,-44,-28),(22,20,18))],0,0,own=(0,0,0)); b.add('wicker',[slab((-42,-32,-26),(17,15,12),(0,20,8),4)],0,-.8,own=(0,0,0)); b.add('leather',[slab((-42,-22,-26),(18,5,13.4),(0,20,8),2.4),slab((-37,-33,-16),(2,13,3),(0,20,8),1)],0,1.2,own=(0,0,0))
    b.face=b.add('bark',[ball((0,6,-4),(14,14.5,15)),rod((0,4,2),(0,-4,24),12,8.6),rod((0,-4,24),(0,-9,37),8.6,8),ball((-10,-5,2),(5,10,10)),ball((10,-5,2),(5,10,10)),rod((-9.6,9,9),(-6,7.5,15),2.6),rod((9.6,9,9),(6,7.5,15),2.6)],4,.9,cut=[ball((-11.6,3.4,13),(3,3,3.4)),ball((11.6,3.4,13),(3,3,3.4))])
    b.face=[b.face,b.add('sack',[ball((0,-9.6,40),(8.9,8.6,8)),ball((-4.4,-9,44),(4,4,3.6)),ball((4.4,-9,44),(4,4,3.6)),ball((0,-15.4,38),(6.4,3.6,6))],2,.3)]
    b.add('bark',[f for q in (-1,1) for f in (rope([(q*8,17,-6),(q*13,26,-9),(q*(16+(q>0)*5),35,-9),(q*(16.6+(q>0)*10),41-(q>0)*4,-6)],[3.6,5.8,4.2,.8]),)],1,.7,cut=[rope([(q*9.6,19,-.4),(q*14.4,26,-2.6),(q*(17+(q>0)*5.4),34,-4)],[1.6,3.6,1]) for q in (-1,1)],kc=.8)
    b.add('char',[rope([(x*.6,21,-7),(x,17,8),(x*1.3+1.4,e,14.5)],[4,3.2,.8]) for x,e in ((-4,7),(0,4),(4,8))]+[ball((0,14-9*i,-17-1.6*i),(3,7,5)) for i in range(5)],1.6,.8)
    b.add('red',[rope([(9.9*np.sin(a),-5+9.4*np.cos(a),27+2*np.cos(a)) for a in arc(18,0,2*PI)],1.4)]+[rope([(q*10,-3,26),(q*13.6,-3,8),(q*13,8,-4)],1.3) for q in (-1,1)],0,.3); b.add('gold',[ball((q*10.8,-3,26),(2,2,2)) for q in (-1,1)],0,.6)
    b.render()
    k=dict(k=INK,l='2b2233',s='b69a74',h='d3bc92',i='4e2a1c',p='06060e',c='ffffff',b='524a52')
    near=['  hhhhhh ',' hbbbbbbh','hbbbbbbbk','skbbbbkks',' skkkkss ','  sssss  '] if t=='shut' else ['  hhhhhh ',' hbbbbbbh','hkkkkkkkk','kkiippcks',' skippks ','  sssss  ']
    b.stamp((-11.4,3.6),near,k,dx=0); b.stamp((10.6,4.4),['hh','kk','kk','ss'] if t!='shut' else ['hh','sk','ss'],k,dx=1)
    b.stamp((-4.6,-8.4),['kk ','kkk',' kk'],k); b.stamp((4.4,-8.4),['k','k'],k)
    b.dab([(-8,-11.4),(-6,-13.2),(0,-14),(5,-13)],'4a3533')
    for x,y in ((20,66),(26,74),(16,80),(24,86),(12,90)): b.stroke([(x,y),(x+3,y+4)],-1,free=True)
    return b
def dog(t):     # thin, wire-haired, a dark patch over one eye, one ear up and one down; has decided about you
    b=Bust((10,30,-9),(47,47)); own=(0,24,0)
    b.add('wicker',[rod((0,-8,-8),(-4,-56,-10),13,17),ball((-6,-62,-10),(23,22,20))],5,-.9,own=own); b.add('sack',[ball((3,-46,8),(11,17,7)),ball((2,-34,8),(8,8,6))],3,-.2,own=own)
    b.face=b.add('wicker',[ball((0,5,-3),(18,16.4,18)),ball((-9,-3,6),(8,8,8)),ball((9,-3,6),(8,8,8)),rod((-9,8,11.6),(-3.4,8,14.6),2.6),rod((9,8,11.6),(3.4,8,14.6),2.6)],3.4,-.4,cut=[ball((-7.6,3.2,17),(3.6,3,3)),ball((7.6,3.2,17),(3.6,3,3))])
    b.face=[b.face,b.add('sack',[rod((0,-2,14),(0,-6,29),8.4,5.6),ball((-3.4,-7.6,27),(4.4,4,5)),ball((3.4,-7.6,27),(4.4,4,5)),rod((0,3,16),(0,-2,30),3,2.6)],2,.3)]
    b.add('sack',[rope([(q*(2+2.4*i),-10,24-3*i),(q*(2.6+2.4*i),-17+i,23-3.4*i)],[3,.4]) for q in (-1,1) for i in range(3)]+[ball((0,-13,20),(5,2.6,6))],1,-.2)
    b.add('char',[ball((8.6,6,8),(9,8.6,8.4))],0,1.,cut=[ball((7.6,3.2,17.6),(3.4,2.8,3))])
    b.add('char',[rope([(12,16,-3),(17,27,-4),(22,32,-1),(26,27,6)],[7,6,4.4,.8])],1,1.3); b.add('wicker',[rope([(-12,15,-3),(-21,16,-1),(-26,5,1),(-25,-8,3)],[6.4,6.4,6,1.2])],1,-1.3)
    b.add('ink',[ball((0,-2.8,33),(4,3.2,3))],0,2.4)
    b.add('red',[rope([(2,-13,27),(3.6,-19,29),(4,-21.6,28)],[2.6,3,2.6])],1,1)
    b.add('wicker',[rope([(x,20,2),(x*1.2+1,26+i%2*2,3)],[3,.5]) for i,x in enumerate((-7,-3,1,5))]+[rope([(-16-i,-6-7*i,-2),(-23-i,-13-8*i,-2)],[4.4,.5]) for i in range(4)],1.4,-.3)
    b.render()
    k=dict(k=INK,h='d3bc92',l='432728',i='8d5f3a',c='ffffff',o='6a4026')
    near,far=(['       ','l     l',' kkkkk '],['     ','l   l',' kkk ']) if t=='shut' else ([' kkkkk ','kkiikck','kkikkkk',' kkkkk ','  hh   '],[' kkk ','kikck','kkkkk',' kkk '])
    b.stamp((-7.4,3.4),near,k); b.stamp((8,3.4),far,k,dx=0)
    b.dab([(-5,9.8),(-10,9)],'d3bc92',1); b.dab([(5,10.6),(9.6,9.4)],'b69a74')
    b.stamp((-1.4,-1.4),['cc'],dict(c='5c6e88'),dx=3,dy=0)
    for p,q in (((-14,-2),(-16,-7)),((-11,-6),(-13,-11)),((-15,9),(-18,5)),((-6,14),(-8,11)),((0,15),(-1,11))): b.stroke([p,q],-1.2)
    for x,y in ((36,74),(41,80),(35,85),(42,90),(48,73),(57,82),(61,88),(56,91)): b.stroke([(x,y),(x-2,y+4)],-1.2,free=True)
    return b
WHO=dict(osk=osk,tamsin=tamsin,maud=maud,wat=wat,ghost=ghost,dead_monk=monk,penny=penny,dog=dog,**{f'novice_{i+1}':novice(i) for i in range(6)})
MOODS=('calm','shut','say')
def sheet(names,moods=('calm',),z=7,row=4):
    im=[np.concatenate([WHO[w](t).picture() for t in moods],1) for w in names]; h=-(-len(im)//row); o=np.zeros((h*N,row*im[0].shape[1],3),np.uint8)
    for i,a in enumerate(im): o[i//row*N:i//row*N+N,i%row*a.shape[1]:(i%row+1)*a.shape[1]]=a
    im=Image.fromarray(o); return im.resize((im.width*z,im.height*z),0)
def make(n): Image.fromarray(np.concatenate([WHO[n](t).picture() for t in MOODS],1)).save(D+f'portrait/{n}.kpng','PNG')
if __name__=='__main__':
    if len(sys.argv)>1: names=list(WHO) if sys.argv[1]=='all' else sys.argv[1].split(','); m=sys.argv[3].split(',') if len(sys.argv)>3 else ['calm']; sheet(names,m,int(sys.argv[4]) if len(sys.argv)>4 else 5,int(sys.argv[5]) if len(sys.argv)>5 else 4).save(sys.argv[2]); sys.exit()      # for looking: portraits.py <who,who|all> out.png [calm,shut,say] [size] [in a row]
    os.makedirs(D+'portrait',exist_ok=True)
    from multiprocessing import Pool
    with Pool(2) as p: p.map(make,WHO)
    print(len(WHO),'portraits')
