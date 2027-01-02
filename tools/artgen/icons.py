"""Icons (20x20) of the skills, the bowl, the candle of the health bar, one item: tex/icons.kpng, icons.json."""
import json,numpy as np
from PIL import Image
from palette import P
from kit import D
Q=dict(H0='2a1a14',H1='4e2e1c',H2='7a4a28',H3='a56c3a',H4='d09a5c',L0='2f1a35',L1='613860',L2='9f6f8c',L3='fbf4e4')      # the bowl's wood, and what is in it
C=lambda n:tuple(int((P|Q)[n][i:i+2],16) for i in (0,2,4))+(255,)
Y,X=np.mgrid[0:20,0:20]; x=X+.5; y=Y+.5; I={}
def new(w=20,h=20): return np.zeros((h,w,4),np.uint8)
def paint(a,m,c): a[m]=C(c)
def outline(a,c='K0'):
    m=a[...,3]>0; q=np.pad(m,1); g=(q[:-2,1:-1]|q[2:,1:-1]|q[1:-1,:-2]|q[1:-1,2:])&~m; a[g]=C(c); return a
# crescent
a=new(); r=np.hypot(x-7,y-13); r2=np.hypot(x-5,y-14.5); m=(r<11.5)&(r2>9.4)&(x>4)&(y<17); paint(a,m,'R3'); paint(a,m&(r>9.6),'R5'); paint(a,m&(r>10.4),'A6'); s=np.abs((x-4)-(17-y))<1.1; s&=(x>4)&(x<13); paint(a,s,'M4'); paint(a,s&(x-4<17-y),'M5'); paint(a,(np.hypot(x-4,y-17)<1.7),'A3'); I['slash']=outline(a)
# green fire
a=new(); u=(x-10); t=(18-y)/16; w=6*np.sqrt(np.clip(t*3,0,1))*np.clip(1-t,0,1)**.7; c=1.6*np.sin(t*5); 
for k,n in ((1,'S1'),(.8,'S2'),(.58,'S3'),(.36,'S4'),(.18,'S5')): paint(a,(np.abs(u-c)<w*k)&(t>0)&(t<k*.4+.62),n)
I['bolt']=outline(a)
# rose window
a=new(); r=np.hypot(x-10,y-10); t=np.arctan2(y-10,x-10); paint(a,r<9.2,'S1'); paint(a,np.abs(r-8.4)<.8,'S4'); b=np.abs(((t/(2*np.pi)*8)%1)-.5); paint(a,(r>3.2)&(r<7)&(b<.30-.02*r),'S3'); paint(a,(r>4)&(r<6)&(b<.12),'S5'); paint(a,r<2.4,'S4'); paint(a,r<1.2,'WW'); I['nova']=outline(a)
# a boot and its wind
a=new(); paint(a,(x>8)&(x<14)&(y>3)&(y<14),'U2'); paint(a,(x>8)&(x<18)&(y>=12)&(y<16),'U3'); paint(a,(x>9)&(x<11)&(y>4)&(y<13),'U4'); paint(a,(x>8)&(x<18)&(y>=16)&(y<17),'K1'); paint(a,(x>7)&(x<15)&(y>3)&(y<5),'B3')
for yy,l in ((7,4),(10,6),(13,5)): paint(a,(np.abs(y-yy-.5)<.5)&(x<7)&(x>7-l),'M4')
I['roll']=outline(a)
# the warden's bowl, cut open: nine fillings, and two pictures of it running over
def bowl(f,over=-1,W=32,H=32):
    H_=lambda h:tuple(int(h[i:i+2],16) for i in (0,2,4))+(255,)
    yy,xx=np.mgrid[0:H,0:W]; X_=xx+.5-16; Y_=yy+.5; a=new(W,H); t=9.; b=26.
    half=lambda y,r:r*np.sqrt(np.clip(1-np.clip((y-t)/(b-t),0,1)**2.4,0,1)); m=(Y_>t)&(Y_<b)&(np.abs(X_)<half(Y_,14.5)); wood=[H_(h) for h in ('2a1a14','4e2e1c','7a4a28','a56c3a','d09a5c')]
    a[m]=wood[2]; a[m&(X_<-5)]=wood[3]; a[m&(X_>6)]=wood[1]; a[m&(((Y_+(.10*X_)**2)%5)<1.)]=wood[1]; a[(np.abs(X_)<6)&(Y_>=b-1)&(Y_<b+2)]=wood[1]; a[(np.abs(X_)<6)&(Y_>=b-1)&(Y_<b)]=wood[2]
    q=(Y_>t)&(Y_<b-2.6)&(np.abs(X_)<half(Y_+2.6,14.5)-2.2); a[q]=H_('120c1a'); top=b-2.6-(b-2.6-t-1.5)*f; l=q&(Y_>top)
    a[l]=H_('613860'); a[l&(Y_>top+4)]=H_('47284a'); a[l&(Y_>top+9)]=H_('2f1a35'); a[l&(((X_*3+Y_*5).astype(int)%17)==0)]=H_('9f6f8c')
    if f>0: a[l&(Y_<top+2)]=H_('c49aa6'); a[l&(Y_<top+1)]=H_('fbf4e4')
    rim=(Y_>=t-1)&(Y_<t+1)&(np.abs(X_)<15.5)&~((Y_>t)&q); a[rim]=wood[4]; a[rim&(X_>7)]=wood[3]
    if over>=0:
        h=(np.abs(X_)<12.5)&(Y_<t+1)&(Y_>t-1.2-2.6*np.sqrt(np.clip(1-(X_/12.5)**2,0,1))-.8*np.sin(X_*.8+over*3)); a[h]=H_('7e4f76'); g=np.pad(h,1); a[h&~g[:-2,1:-1]]=H_('fbf4e4')
        for x0,n in ((-11,7+3*over),(10,10-3*over)): s=(np.abs(X_-x0)<1.1)&(Y_>=t-2)&(Y_<t+n); a[s]=H_('9f6f8c'); a[s&(Y_>=t+n-2)]=H_('fbf4e4')
    return outline(a)
for k in range(9): I['bowl%d'%k]=bowl(k/8)
I['bowl_small']=bowl(1.)[::2,::2]
for k in range(2): I['bowl_over%d'%k]=bowl(1.13,k)
# candle: cap, body (stretched), flame frames
a=new(6,10); a[1:9,1:]=C('B4'); a[1:3,1:]=C('B5'); a[7:9,1:]=C('B2'); a[2:8,0]=C('B2'); I['wax_l']=a
a=new(1,10); a[1:9]=C('B4'); a[1:3]=C('B5'); a[7:9]=C('B2'); I['wax']=a
a=new(5,10); a[2:9,:3]=C('B4'); a[2:4,:2]=C('B5'); a[7:9,:3]=C('B2'); a[4:7,2:5]=C('A3'); a[5,3:5]=C('K1'); I['wax_r']=a
for k in range(4):
    a=new(14,14); yy,xx=np.mgrid[0:14,0:14]; t=(xx+.5)/12; c=7+1.3*np.sin(t*5+k*1.57)*t; w=3.6*np.clip(t*4,0,1)*np.clip(1-t,0,1)**.7
    for q,n in ((1,'A2'),(.72,'A3'),(.48,'A5'),(.24,'A6')): a[(np.abs(yy+.5-c)<w*q)&(t<.35+q*.65)]=C(n)
    I[f'flame{k}']=a
# an item: a sword with a fork for a guard, 20x36
a=new(20,36); yy,xx=np.mgrid[0:36,0:20]; paint(a,(np.abs(xx-9.5)<2)&(yy>2)&(yy<24),'M3'); paint(a,(np.abs(xx-9)<1)&(yy>1)&(yy<24),'M5'); paint(a,(np.abs(xx-9.5)<1)&(yy>=0)&(yy<3),'M4'); paint(a,(np.abs(np.abs(xx-9.5)-5)<1)&(yy>=15)&(yy<25),'A3'); paint(a,(np.abs(xx-9.5)<6)&(yy>=23)&(yy<25),'A3'); paint(a,(np.abs(xx-9.5)<5)&(yy==23),'A5'); paint(a,(xx==4)&(yy>=15)&(yy<24),'A5'); paint(a,(np.abs(xx-9.5)<1)&(yy>=25)&(yy<31),'U3'); paint(a,np.hypot(xx-9.5,yy-32)<2.6,'A3'); paint(a,np.hypot(xx-8.8,yy-31.3)<1.2,'A5'); I['item']=outline(a)
# a mown ring
a=new(); r=np.hypot(x-10,(y-10)*1.25); t=np.arctan2(y-10,x-10); m=(r<9.4)&(r>5.6+1.2*np.sin(t)); paint(a,m,'R3'); paint(a,m&(r>7.4),'R5'); paint(a,m&(r>8.5),'A6'); paint(a,np.hypot(x-10,y-10)<1.6,'M5'); I['mow']=outline(a)
# the leap: a bow through the air that ends in a blade
a=new(); r=np.hypot(x-8,y-15); m=(np.abs(r-9.2)<1.3)&(y<14); paint(a,m,'R4'); paint(a,m&(r>9.6),'A6'); paint(a,(np.abs(x-16.6)<1.5)&(y>7)&(y<18.5-np.abs(x-16.6)),'M5'); paint(a,(np.abs(x-16.6)<3.2)&(np.abs(y-8)<1.1),'A3'); I['leap']=outline(a)
# places of the bag
a=new(); q=(x-y+20)/2; u=(x+y)/2; m=(np.abs(x+y-20)<2.4)&(x>6)&(y>1.5)&(x<18.5); paint(a,m,'M4'); paint(a,m&(x+y<20),'M5'); paint(a,(np.abs(x-y+7)<1.6)&(np.abs(x+y-20)<7),'A3'); paint(a,(np.abs(x+y-20)<1.4)&(x<6)&(x>2),'U3'); I['weapon']=outline(a)
a=new(); w=np.where(y<9,(y-1)*.78,7.2+.1*(y-9)); m=(y>1)&(y<18)&(np.abs(x-10-.25*(6-y).clip(0))<w); paint(a,m,'R3'); paint(a,m&(x<8.2),'R4'); paint(a,m&(y>15.4),'R2'); paint(a,np.hypot((x-10)*1.15,(y-10.5)*.9)<4.4,'K1'); paint(a,(np.hypot((x-10)*1.15,(y-10.5)*.9)<5.3)&(np.hypot((x-10)*1.15,(y-10.5)*.9)>=4.4)&m,'R5'); paint(a,(np.abs(x-10)<1.3)&(np.abs(y-16)<1.3),'A3'); I['hood']=outline(a)
a=new(); paint(a,(np.abs(x-10)<4+.22*(y-3))&(y>3)&(y<18),'U3'); paint(a,(np.abs(x-10)>4)&(np.abs(x-10)<8.2)&(y>3.4)&(y<11),'U2'); paint(a,(np.abs(x-10)<.8)&(y>4)&(y<18),'K1'); paint(a,(np.abs(x-10)<4.6)&(np.abs(y-11.5)<.9),'A3'); I['coat']=outline(a)
a=new(); paint(a,(np.abs(x-9)<4.4)&(y>7)&(y<17),'U3'); [paint(a,(np.abs(x-(5.6+2.3*k))<.95)&(y>2.6+abs(k-1.4))&(y<9),'U4') for k in range(4)]; paint(a,(np.abs((x-14.4)+(y-10)*.5)<1.5)&(y>7)&(y<13),'U4'); paint(a,(np.abs(x-9)<4.8)&(y>14.4)&(y<17.6),'A3'); I['gloves']=outline(a)
a=new(); [(paint(a,(x>o)&(x<o+5)&(y>3+d)&(y<13+d),'U2'),paint(a,(x>o)&(x<o+8.4)&(y>=11.5+d)&(y<15.5+d),'U3'),paint(a,(x>o)&(x<o+5)&(y>3+d)&(y<5+d),'B3')) for o,d in ((8.5,-1),(2.5,2))]; I['boots']=outline(a)
a=new(); r=np.hypot(x-10,y-8); paint(a,(np.abs(r-6.4)<.8)&(y<11),'M4'); paint(a,np.hypot((x-10)*1.1,y-14)<4,'A3'); paint(a,np.hypot((x-9)*1.1,y-13)<1.8,'A5'); paint(a,(np.abs(x-10)<.7)&(y>12)&(y<17),'K1'); I['charm']=outline(a)
# the nodes of the tree: one each, named after the keys in godot/data/growth.json
def disc(a,cx,cy,r,c): paint(a,np.hypot(x-cx,y-cy)<r,c)
def ring(a,cx,cy,r,w,c,m=True): paint(a,(np.abs(np.hypot(x-cx,y-cy)-r)<w)&m,c)
def line(a,x0,y0,x1,y1,w,c):
    dx,dy=x1-x0,y1-y0; t=np.clip(((x-x0)*dx+(y-y0)*dy)/(dx*dx+dy*dy),0,1); paint(a,np.hypot(x-x0-t*dx,y-y0-t*dy)<w,c)
def rays(a,cx,cy,r0,r1,n,w,c,o=0.):
    for i in range(n): g=2*np.pi*i/n+o; line(a,cx+r0*np.cos(g),cy+r0*np.sin(g),cx+r1*np.cos(g),cy+r1*np.sin(g),w,c)
def rose(a,cx,cy,r,q='R'):
    for i in range(5): g=2*np.pi*i/5-1.57; disc(a,cx+r*.55*np.cos(g),cy+r*.55*np.sin(g),r*.55,q+'3')
    disc(a,cx,cy,r*.55,q+'4'); disc(a,cx-r*.1,cy-r*.1,r*.25,q+'5')
def dish(a,cx,ry,w,h,wine=True):      # a wooden bowl from the side: the middle of its rim, half as wide as it is, and how deep
    t=(y-ry)/h; m=(t>0)&(t<1)&(np.abs(x-cx)<w*np.sqrt(np.clip(1-np.clip(t,0,1)**2.2,0,1))); paint(a,m,'H2'); paint(a,m&(x<cx-.25*w),'H3'); paint(a,m&(x>cx+.5*w),'H1'); paint(a,(np.abs(x-cx)<.42*w)&(y>ry+h-1)&(y<ry+h+.6),'H1')
    if wine: paint(a,(np.abs(x-cx)<w-1.2)&(y<ry+.1)&(y>ry-1.1),'L2')
    rim=(np.abs(x-cx)<w+.5)&(y>ry-.1)&(y<ry+1.1); paint(a,rim,'H4'); paint(a,rim&(x>cx+.5*w),'H3')
def goblet(a,cx,cy,s,q='A',wine='L1'):      # one of the seven: its middle, where foot and cup meet
    u=(cy-y)/(7*s); w=s*(1.6+4.1*np.sqrt(np.clip(u/.55,0,1))); m=(u>0)&(u<1)&(np.abs(x-cx)<w); f=(np.abs(x-cx)<1.05*s)&(y>=cy)&(y<cy+4*s)|(np.abs(x-cx)<4.2*s)&(y>=cy+3.6*s)&(y<cy+5.4*s); lo,mid,hi=(q+'2',q+'3',q+'5')
    paint(a,m|f,mid); paint(a,(m|f)&(x>cx+.45*w),lo); paint(a,m&(x<cx-.35*w)&(x>cx-.75*w),hi); paint(a,f&(y>cy+3.6*s)&(y<cy+4.6*s)&(x<cx),hi)
    top=(np.abs(x-cx)<5.9*s)&(y<cy-6.2*s)&(y>cy-8.4*s); paint(a,top,hi); paint(a,top&(np.abs(x-cx)<4.6*s)&(y<cy-7.*s),wine)
a=new(); goblet(a,10,11.6,1.02); I['cup']=outline(a)      # one of the seven that has been brought back: beside a warden in the list
def drop(a,cx,cy,c='L1',k=1.): paint(a,np.hypot(x-cx,y-cy)<1.35*k,c); paint(a,(np.abs(x-cx)<.75*k)&(y<cy)&(y>cy-2.8*k),c)
def sword(a,x0,y0,x1,y1,w=1.3):
    line(a,x0,y0,x1,y1,w,'M3'); dx,dy=(x1-x0),(y1-y0); l=np.hypot(dx,dy); n=(-dy/l,dx/l); line(a,x0+n[0]*.5,y0+n[1]*.5,x1+n[0]*.3,y1+n[1]*.3,.6,'M5'); line(a,x0-n[0]*3,y0-n[1]*3,x0+n[0]*3,y0+n[1]*3,.8,'A3'); line(a,x0,y0,x0-dx/l*3,y0-dy/l*3,.9,'U3')
def thorn(a,cx,by,h,c='S3'): m=(np.abs(x-cx-(by-y)*.12)<1.7*(1-(by-y)/h))&(y<by)&(y>by-h); paint(a,m,c); paint(a,m&(x<cx),'S5')
def node(k,f): a=new(); f(a); I['n_'+k]=outline(a)
def f(a): sword(a,5,15,16,4,1.7); rays(a,14,12,2,5,6,.55,'A5'); disc(a,14,12,1.3,'A6')
node('ground_edge',f)
def f(a): [line(a,3+4*i,16,7+4*i,4,.9,'M5' if i<3 else 'S4') for i in range(4)]
node('fourth_stroke',f)
def f(a): [line(a,4+3.4*i,4,4+3.4*i,16,.9,'M4') for i in range(4)]; line(a,2.5,14.5,17.5,5.5,1.2,'R4'); disc(a,17,9,1.2,'R5'); disc(a,17.4,12,.9,'R4')
node('red_tally',f)
def f(a): ring(a,12.5,10,5.6,1.1,'A3'); ring(a,12.5,10,5.6,.5,'A5'); line(a,1.5,10,12,10,1.1,'S4'); line(a,12.5,10,9,6.8,1,'S5'); line(a,12.5,10,9,13.2,1,'S5')
node('step_inside',f)
def f(a): r=np.hypot(x-10,(y-10)*1.2); t=np.arctan2(y-10,x-10); [paint(a,(np.abs(r-q)<1.15)&(np.abs(t-o)>.55),c) for q,o,c in ((8.4,0,'R4'),(4.6,3.0,'A5'))]; disc(a,10,10,1.4,'M5')
node('second_swath',f)
def f(a): ring(a,6,15,5,1.,'R4',y<14); ring(a,14,13,4.6,1.,'A5',y<13); disc(a,1.8,15.6,1.4,'M4'); line(a,18.4,12,18.4,17.5,1.1,'M5')
node('long_stride',f)
def f(a): line(a,6,18,12.5,3,.9,'U3'); r=np.hypot(x-9,y-11); m=(np.hypot(x-10.5,y-8.8)<7.2)&(np.hypot(x-12.8,y-10.8)>6.4)&(y<13)&(x<13); paint(a,m,'M4'); paint(a,m&(np.hypot(x-10.5,y-8.8)>6.2),'M5'); line(a,14,14.5,18,14.5,.6,'A5'); line(a,13,17,18,17,.6,'A5')
node('reapers_measure',f)
def f(a): rays(a,10,9.5,5,9.6,8,.8,'A4',.39); disc(a,10,8.6,4.9,'B4'); paint(a,(np.abs(x-10)<3)&(y>11)&(y<15.6),'B4'); disc(a,8,9,1.4,'K1'); disc(a,12,9,1.4,'K1'); [line(a,q,13.4,q,15.4,.4,'K1') for q in (8.6,10.1,11.6)]
node('last_word',f)
def f(a): dish(a,12.6,13.6,6,4.6); sword(a,4,10.6,12.6,1.8,1.4); drop(a,15,9.6,'L2',1.25); drop(a,11,11,'L2',.9); paint(a,(np.abs(x-14.6)<.5)&(y>8)&(y<10),'L3')
node('wet_steel',f)
def f(a):
    for rx_,ry_,c,d in ((9.6,6.6,'L2','L3'),): e=np.hypot((x-10)/rx_,(y-12)/ry_); paint(a,(e<1)&(e>.76),c); paint(a,(e<1)&(e>.88),d)
    dish(a,10,8.6,4.6,5)
node('wide_pour',f)
def f(a): line(a,2.5,5,11,11,1.3,'S4'); line(a,2.2,7.2,4.6,3.4,1.1,'S5'); ring(a,13,12.6,4.6,.8,'A4'); disc(a,13,12.6,1.6,'A6')
node('loaded_nail',f)
def f(a): dish(a,8.6,12,7,5.6); line(a,17.4,1.8,13,5.6,.8,'M4'); paint(a,(np.hypot(x-10.4,y-5.4)<3.1)&(y>5),'M3'); paint(a,(np.hypot(x-10.4,y-5.4)<3.1)&(y>5)&(x<10),'M5'); paint(a,(np.abs(x-10.4)<2.6)&(y>4)&(y<5.1),'L2'); paint(a,(np.abs(x-7.5)<.8)&(y>5)&(y<11.2),'L2'); paint(a,(np.abs(x-7.1)<.4)&(y>6)&(y<11.2),'L3')
node('second_helping',f)
def f(a): m=(np.abs(x-10)<7*np.sqrt(np.clip((18.5-y)/12,0,1)))&(y>2.5); paint(a,m,'M2'); paint(a,m&(x<10),'M3'); q=np.abs(y-9.5-2.2*np.sin(x*.95))<1.1; paint(a,m&q,'A5')
node('full_belly',f)
def f(a): dish(a,10,4.4,7.4,13.6); m=(np.abs(x-10)<4.6)&(y>7)&(y<14.6)&(np.hypot((x-10)/5.2,(y-6.6)/8.4)<1); paint(a,m,'L1'); paint(a,m&(y<8.1),'L3'); paint(a,m&(np.abs(y-11)<.6),'L3')
node('deep_bowl',f)
def f(a): m=(np.abs(x-10)<1+.72*np.abs(y-10))&(np.abs(y-10)<6.6); paint(a,m,'N3'); paint(a,m&(y>13),'A4'); paint(a,m&(y<10)&(y>6.4),'A5'); paint(a,(np.abs(x-10)<.6)&(y>9)&(y<15),'A5'); [paint(a,(np.abs(x-10)<6.4)&(np.abs(y-q)<1.1),'U3') for q in (2.8,17.2)]
node('quickening',f)
def f(a): rays(a,10,8,7.6,10.4,9,.7,'A4',-1.57); goblet(a,10,11.6,1.02); line(a,11.6,4.4,9.6,7,.55,'K1'); line(a,9.6,7,11.4,8,.55,'K1'); line(a,11.4,8,10,10.8,.55,'K1')
node('eighth_cup',f)
def f(a): paint(a,np.hypot((x-10)/9,(y-15.6)/2.8)<1,'S1'); [thorn(a,q,16.4+o,h) for q,o,h in ((4.4,0,8),(10,1,13),(15.4,0,9))]
node('thorn_bed',f)
def f(a): m=(np.abs(x-10)<5)&(y>7)&(y<18)|(np.hypot(x-10,y-7.4)<5); paint(a,m,'N3'); paint(a,m&(x<7.4),'N4' if 'N4' in P else 'N3'); line(a,10,17,10,11,.7,'S3'); rose(a,10,9,3.6)
node('grave_seed',f)
def f(a): [(line(a,3.5,16.5,q,r,1.1,'S3'),line(a,3.5,16,q,r-.4,.5,'S5')) for q,r in ((8.4,3),(14.2,6),(17,12))]; disc(a,3.8,16.4,1.8,'S2')
node('briar_nails',f)
def f(a): rose(a,6.6,7,4.4); rose(a,13.6,13.4,4.6)
node('second_bloom',f)
def f(a): paint(a,(np.abs(x-10)<4+.22*(y-3))&(y>3)&(y<18),'U3'); paint(a,(np.abs(x-10)>4)&(np.abs(x-10)<8.2)&(y>3.4)&(y<11),'U2'); [line(a,4,5+4*i,16,8.4+4*i,.7,'S4') for i in range(3)]; [disc(a,q,r,.9,'S5') for q,r in ((6,3.6),(15.6,6),(5,11),(14,14))]
node('bramble_coat',f)
def f(a): r=np.hypot(x-9,y-11); m=(r<9)&(np.hypot(x-6.6,y-13)>7.6)&(x>4); paint(a,m,'M4'); paint(a,m&(r>7.8),'M5'); rose(a,7.4,13,4.4)
node('red_harvest',f)
def f(a): u=(y-2)/15; m=(np.abs(x-10)<5.4*np.sqrt(np.clip(u,0,1))*np.sqrt(np.clip(1.25-u,0,1))*1.35)&(u>0)&(u<1.05); paint(a,m,'S3'); paint(a,m&(x<8.6)&(y>8),'S5'); paint(a,(np.abs(x-10.6)<.9)&(y>8.6)&(y<15.4)|(np.abs(y-12)<.9)&(np.abs(x-10.6)<3.3),'WW')
node('sap',f)
def f(a): ring(a,10,10,8.6,.8,'S4'); [rose(a,10+4.3*np.cos(g),10+4.3*np.sin(g),3.5) for g in (-1.57,.52,2.62)]; disc(a,10,10,1.3,'S5')
node('rose_garden',f)
# ---------------------------------------------------------------- things of their own: every relic and every charm has a picture ('t_' + its key in godot/data/loot.json)
def thing(k,f): a=new(); f(a); I['t_'+k]=outline(a)
def el(cx,cy,rx_,ry_): return np.hypot((x-cx)/rx_,(y-cy)/ry_)<1
def flame(a,cx,by,h,w=3.): t=np.clip((by-y)/h,0,1); c=cx+.9*np.sin(t*5+cx); [paint(a,(np.abs(x-c)<w*q*np.clip(t*4+.35,0,1)*np.clip(1-t,0,1)**.7)&(y<=by)&(t<.3+q*.7),n) for q,n in ((1,'A2'),(.72,'A3'),(.48,'A5'),(.22,'A6'))]
def f(a): goblet(a,10,11.8,.98,'M'); [line(a,10+p*6.4,8+q*5.4,10+p*9.,8+q*7.6,.65,'S4') for p,q in ((-1.02,-.95),(1.02,-.95),(-1.05,0),(1.05,0),(-1.02,.95),(1.02,.95))]; paint(a,(np.abs(y-9.4)<.55)&(np.abs(x-10)<4.4),'A4')
thing('first_cup',f)
def f(a): m=(np.abs(x-10)<4.2+.16*(y-4))&(y>4)&(y<16); paint(a,m,'M3'); paint(a,m&(x<8.6),'M4'); [paint(a,m&(np.hypot(((x+o)%2.6)-1.3,((y)%2.6)-1.3)<.72),'M2') for o in (0,)]; paint(a,el(10,4.6,4.3,1.6),'M5'); paint(a,(np.abs(x-10)<6.4)&(y>=15)&(y<17.4),'A3'); paint(a,(np.abs(x-9)<4)&(y>=15)&(y<16),'A5'); line(a,13.5,14,17.6,3,.55,'M5')
thing('widows_thimble',f)
def f(a): t=(y-2)/16; c=10+3.4*np.sin(t*2.4)-1.4; m=(np.abs(x-c)<4.4*(1-t)**.62)&(y>3)&(y<18); paint(a,m,'B4'); paint(a,m&(x<c-.4),'B5'); paint(a,m&(x>c+1.8),'B3'); paint(a,(np.abs(x-9.4)<5.2)&(y>2)&(y<5.6),'A3'); paint(a,(np.abs(x-8.4)<3.6)&(y>2)&(y<3.6),'A5'); ring(a,9.4,2.4,1.8,.6,'A4')
thing('ebbs_tooth',f)
def f(a): m=(np.hypot(x-7.2,y-8)<4.6)|(np.hypot(x-13,y-8)<4.6)|((np.abs(x-10.1)<8.6-(y-8)*.92)&(y>8)&(y<17.6)); paint(a,m,'K1'); paint(a,m&(x+y<15),'N1'); [line(a,*q,.75,c) for q,c in (((5,7,9,10),'A3'),((9,10,8,14),'A3'),((9,10,14,8),'A4'),((14,8,13,12),'A3'),((9,10,11,11),'A6'))]; disc(a,9,10,1.1,'A6')
thing('coal_heart',f)
def f(a): paint(a,(x>3.4)&(x<9)&(y>2)&(y<12.4),'U2'); paint(a,(x>3.4)&(x<16.4)&(y>=10.6)&(y<14.8),'U3'); paint(a,(x>3.4)&(x<16.4)&(y>=14.8)&(y<16.2),'K1'); paint(a,(x>2.8)&(x<9.6)&(y>1.6)&(y<3.8),'U4'); line(a,3.4,9.6,10,9.6,.8,'M4'); line(a,3.4,10,1.6,11.6,.7,'M4'); rays(a,2.8,14.4,0,3.,8,.7,'M5'); disc(a,2.8,14.4,1.1,'R4'); flame(a,13.4,18.8,5.4,2.2); flame(a,8.6,19,4,1.6)
thing('harrow_spurs',f)
def f(a): paint(a,el(10,10,8.6,5.6),'N1'); paint(a,el(10,10,7.4,4.2),'N2'); disc(a,10,10,3.7,'A3'); disc(a,9.6,9.6,2.9,'A5'); disc(a,10,10,1.7,'K1'); disc(a,9.1,8.9,.8,'WW'); [line(a,4+3*i,5.4-abs(i-2)*.2,2.6+3.4*i,2.2+abs(i-2)*.5,.8,'N2') for i in range(5)]
thing('rooks_eye',f)
def f(a): m=(np.abs(x-10)<3.4+.32*(y-3)+.8*np.sin(y*.9))&(y>2.6)&(y<17+1.4*np.sin(x*1.6)); paint(a,m,'B3'); paint(a,m&(x<9),'B4'); [line(a,p,6,p+q,17,.55,'B2') for p,q in ((8,-2),(11,.6),(13,2.4))]; paint(a,el(10,6.4,2.9,3.2),'K1'); paint(a,el(8.9,6.2,.6,.7)|el(11.2,6.2,.6,.7),'S5')
thing('borrowed_shroud',f)
def f(a): line(a,4,17,13,6,1.,'U3'); line(a,3.7,16.6,12.6,5.8,.4,'U4'); m=(np.abs((x-14.4)+(y-5))*.7<3.4)&(np.abs((x-14.4)-(y-5))*.7<3.6); paint(a,m,'M3'); paint(a,m&(x+y<19),'M5'); line(a,2.4,14.8,6,18.4,1.,'U3'); disc(a,14.6,14.8,3.3,'A3'); disc(a,14,14.2,2.2,'A5'); paint(a,(np.abs(x-14.6)<.5)&(np.abs(y-14.8)<1.6),'A2')
thing('gravediggers_due',f)
def f(a): line(a,8.6,17.2,17.6,8.2,1.2,'M2'); line(a,8.4,16.9,17.4,7.9,.4,'M4'); sword(a,5,14.2,14.6,3.2,1.6); [line(a,p,q,p+1.8,q+.5,.45,'A5') for p,q in ((15.6,3.4),(17,10.6))]; disc(a,16.6,5.6,.7,'A6')
thing('twice_ground_sword',f)
def f(a): paint(a,el(10,14.6,8.6,3.4),'N2'); paint(a,el(10,11.8,8.6,3.4)|((np.abs(x-10)<8.6)&(y>11.8)&(y<14.6)),'N3'); paint(a,el(10,11.6,7.2,2.5),'M3'); [line(a,10,11.6,10+7*np.cos(g),11.6+2.4*np.sin(g),.4,'N2') for g in np.linspace(0,5.5,8)]; paint(a,(np.abs(x-10.4)<2.7)&(y>2)&(y<9.4),'U2'); paint(a,(x>7.7)&(x<16)&(y>7)&(y<10.6),'U3'); paint(a,(np.abs(x-10.4)<3)&(y>1.6)&(y<3.6),'U4')
thing('millstone_soles',f)
def f(a): ring(a,10,4.4,3,.7,'M4'); paint(a,(np.abs(x-10)<4.6)&(y>5.4)&(y<7.4),'M4'); paint(a,(np.abs(x-10)<5.4)&(y>7)&(y<16),'S1'); disc(a,10,11.8,4.3,'S2'); disc(a,10,12.2,2.8,'S4'); disc(a,10,12.6,1.4,'S5'); [paint(a,(np.abs(x-q)<.55)&(y>7)&(y<16),'M3') for q in (4.8,8.2,11.8,15.2)]; paint(a,(np.abs(x-10)<6)&(y>=15.6)&(y<17.8),'M3'); paint(a,(np.abs(x-9)<4)&(y>=15.6)&(y<16.5),'M5')
thing('drowned_lantern',f)
def f(a): ring(a,10,11,6.8,1.,'U3'); [disc(a,10+6.8*np.cos(g),11+5.4*np.sin(g),1.5,c) for g,c in zip(np.linspace(0,5.7,11),('R4','S3','R5','S2','R4','S3','R4','S3','R5','S2','R4'))]; [line(a,10+6.8*np.cos(g),11+5.4*np.sin(g),10+9*np.cos(g),11+8.4*np.sin(g),.7,'S3') for g in (-2.4,-1.9,-1.2,-.7)]; [disc(a,q,3+abs(q-10)*.35,1.3,'R5') for q in (7,10,13)]
thing('rowan_crown',f)
def f(a): paint(a,(np.abs(x-10)<1.9)&(y>1.6)&(y<14)&(y>2.6+np.abs(x-10)*.8),'M3'); paint(a,(np.abs(x-9.4)<.7)&(y>2.4)&(y<14),'M5'); paint(a,(np.abs(x-10)<5)&(y>=13)&(y<14.8),'A3'); paint(a,(np.abs(x-9)<3.4)&(y>=13)&(y<13.8),'A5'); paint(a,(np.abs(x-10)<1)&(y>=14.8)&(y<18),'U3'); disc(a,10,18.2,1.3,'A4'); paint(a,(np.abs(x-10)<3.6)&(y>5)&(y<9.4),'R3'); paint(a,(np.abs(x-9)<2.4)&(y>5.6)&(y<6.8),'R5'); line(a,13.2,7.4,17.6,10.6,.95,'R4'); line(a,13.2,7.2,17.8,5.6,.8,'R3'); line(a,7.4,8.4,12.4,8.4,.4,'R2')
thing('blind_oath',f)
def f(a): disc(a,10,10,7.6,'A2'); disc(a,9.7,9.7,6.8,'A3'); ring(a,9.8,9.8,5.4,.5,'A5'); [paint(a,m_,'U3') for m_ in ((np.abs(x-9.8)<3.2-.25*(y-6).clip(0))&(y>6.4)&(y<9.6),(np.abs(x-9.8)<.7)&(y>9)&(y<12.6),(np.abs(x-9.8)<2.4)&(y>12)&(y<13.4))]; paint(a,(np.hypot(x-16.6,y-5)<2.6),'K0'); a[np.hypot(x-17,y-4.6)<2.2]=0
thing('last_penny',f)
def f(a): line(a,2.8,5.4,17.2,5.4,.85,'A4'); line(a,10,3,10,16.4,.95,'A3'); disc(a,10,3.2,1.5,'A5'); [(line(a,q,5.8,q-2.4,h,.3,'M4'),line(a,q,5.8,q+2.4,h,.3,'M4'),paint(a,el(q,h,3.1,2.5)&(y>h-.4),'A3'),paint(a,(np.abs(x-q)<3.1)&(np.abs(y-h)<.55),'A5')) for q,h in ((4,12.6),(16,9.8))]; paint(a,el(4,11.4,1.9,.9),'A6'); paint(a,(np.abs(x-10)<4.4)&(y>16)&(y<17.8),'A3'); paint(a,(np.abs(x-10)<2.4)&(y>14.8)&(y<16.2),'A4')
thing('reeves_scale',f)
def f(a): line(a,3.6,17.4,8,12.2,.75,'B4'); q=(x-8)*.72+(12.2-y)*.7; s=(x-8)*.7-(12.2-y)*.72; m=(q>-1)&(q<13)&(np.abs(s)<3.3*np.sqrt(np.clip((q+1)/6,0,1))*np.sqrt(np.clip((13.4-q)/7,0,1))); paint(a,m,'N1'); paint(a,m&(s<0),'N3'); paint(a,m&(np.abs(s)<.5),'B4'); paint(a,m&(np.abs((q*1.1+np.abs(s)*1.2)%3.2-1.6)<.38)&(np.abs(s)>.6),'K1'); disc(a,3.6,17.2,.9,'S5')
thing('rooks_quill',f)
def f(a): m=(np.abs(x-10)<3.+2.6*np.abs((y-10)/7.)**1.5)&(np.abs(y-10)<7); paint(a,m,'B4'); paint(a,m&(x<9),'B5'); paint(a,(np.abs(y-10)>5.3)&(np.abs(x-10)<5.8)&(np.abs(y-10)<7.6),'R3'); paint(a,(y<5)&(np.abs(x-8.4)<3)&(y>2.6),'R5'); paint(a,el(8.9,10,1.,1.8)|el(11.4,10.4,1.,1.8),'U2'); line(a,10,3.4,11.4,.8,.7,'U3'); disc(a,13.4,14.6,1.4,'S4'); disc(a,6.6,15.6,.9,'S5')
thing('windfall_core',f)
def f(a): disc(a,10,10,7.4,'U2'); disc(a,9.6,9.6,6.6,'U3'); ring(a,9.8,9.8,5.8,.6,'U4'); [disc(a,10+p,10+q,1.25,'K1') for p in (-2,2) for q in (-2,2)]; line(a,8,8,12,12,.7,'R4'); line(a,12,8,8,12,.7,'R5'); line(a,12,12,16.8,17.6,.5,'R4')
thing('jorys_button',f)
def f(a): paint(a,el(10,14.6,7.2,3.)|((np.abs(x-10)<7.2)&(y>9.6)&(y<14.6)),'M2'); paint(a,(x<7)&(np.abs(x-10)<7.2)&(y>9.6)&(y<15.4),'M4'); paint(a,el(10,9.6,7.2,2.6),'K1'); paint(a,el(10,9.9,5.6,1.7),'R4'); disc(a,9,9.6,1.5,'A3'); disc(a,12.4,10,1.1,'A5'); flame(a,10,9.6,7,2.6)
thing('ember_tin',f)
def f(a): line(a,10,10,10,18,.7,'M3'); line(a,4,15,16,15,.6,'M3'); m=el(9.4,8,4.6,3.2); paint(a,m,'R3'); paint(a,m&(y<7.6),'R4'); [line(a,5.8,7.4,2.6+1.3*i,1.8+.5*i,.8,c) for i,c in enumerate(('R3','A3','R4'))]; disc(a,13.6,4.6,2.1,'R4'); line(a,12.6,8,13.4,5,1.3,'R4'); paint(a,(np.abs(y-4.8)<.8-.3*(x-15.4))&(x>15.2)&(x<18),'A4'); [disc(a,12.6+q,2.2,.85,'R5') for q in (0,1.5)]; disc(a,14,4.2,.5,'K1')
thing('weathercock',f)
def f(a): paint(a,(np.abs(x-10)<7.4)&(np.abs(y-10.4)<6.6),'N2'); paint(a,(np.abs(x-10)<6)&(np.abs(y-10.4)<5.2),'N3'); [paint(a,(np.abs(x-q)<.8)&(np.abs(y-10.4)<3.8),c) for q,c in ((6,'A3'),(8.7,'A5'),(11.3,'A6'),(14,'A4'))]; paint(a,(np.abs(x-1.9)<.9)&((np.abs(y-6.6)<1.4)|(np.abs(y-14.2)<1.4)),'M3'); disc(a,16.8,10.4,1.3,'M5'); paint(a,(np.abs(x-10)<7.4)&(np.abs(y-4)<.6),'M3')
thing('stove_door',f)
def f(a): line(a,10,8,10,13,2.2,'A3'); line(a,9.4,8,9.4,13,.9,'A5'); line(a,3,8.6,17,8.6,1.2,'A3'); line(a,3.4,8.2,16,8.2,.45,'A5'); line(a,9.2,13,6.4,18,1.3,'A3'); line(a,10.8,13,13.8,18,1.3,'A4'); disc(a,10,4.4,2.9,'A3'); disc(a,9.2,3.8,1.6,'A5'); [line(a,*q,.6,'R4') for q in ((7.8,6.7,12.2,6.7),(8,11.6,12,11.6),(4.2,7.4,4.2,9.8),(15.8,7.4,15.8,9.8))]; disc(a,9,4.6,.5,'K1'); disc(a,11,4.6,.5,'K1')
thing('straw_man',f)
def f(a): m=(np.abs((y-9.4))<1.2+.42*(x-4))&(x>4)&(x<14.6); paint(a,m,'U3'); paint(a,m&(y<8),'U4'); [paint(a,m&(np.abs(x-q)<.45),'U2') for q in (6.4,8.8,11.2)]; line(a,14,4,18,2.6,1.,'U4'); line(a,14,14.6,18,16,1.,'U3'); line(a,1.4,9.4,4.6,9.4,.9,'M4'); [line(a,.8,q,2.6,q,.4,'M5') for q in (6.8,12)]; [disc(a,14.4,q,.7,'A5') for q in (5.2,9.4,13.6)]
thing('bellows_charm',f)
def f(a): m=el(9,13,6.8,5.4)|((np.abs(x-9)<4.4)&(y>6)&(y<12)); paint(a,m,'U3'); paint(a,m&(x<6.8),'U4'); line(a,5,7.4,13,7.4,.8,'R4'); paint(a,(np.abs(x-9)<4.8+.3*(6-y))&(y>3.6)&(y<6.6),'U2'); [line(a,*q,.5,c) for q,c in (((7,5,5,1),'A5'),((9,5,9.6,.8),'A6'),((11,5,13.6,1.6),'A5'),((13,10,18,8.4),'A5'),((14.4,14,18.6,14.4),'A4'),((15.6,17.6,19,17),'A6'))]
thing('bag_of_chaff',f)
def f(a): ring(a,10,3.6,2.6,.6,'U4'); m=(np.abs(x-10)<5.6-.16*(y-6))&(y>6)&(y<17.4); notch=(np.abs(x-13)+(y-6)*.9<3.3); m&=~notch; paint(a,m,'B2'); paint(a,m&(x<11.5),'B3'); paint(a,m&(x<8)&(x>5.6),'B4'); paint(a,m&(y<7.3),'B5'); paint(a,m&(np.abs(y-13)<.8),'R3'); line(a,12.4,9.6,11,11.8,.5,'K1'); paint(a,(np.abs(np.hypot(x-4,y-11)-2.2)<.7)&(x<4.8),'B3')
thing('cup_charm',f)
def f(a): paint(a,(np.abs(x-10)<3.4+.12*(y-6))&(y>6)&(y<17.6),'B3'); paint(a,(x<9.4)&(x>6.8)&(y>7)&(y<17.6),'B5'); disc(a,10,5,2.4,'B4'); ring(a,10,4.8,4.2,.5,'A5'); [disc(a,p,q,.9,'B4') for p,q in ((6.4,16.8),(13.8,15.4),(13.4,17.4))]; line(a,8.4,10.6,10,12.4,.7,'B2'); line(a,11.6,10.6,10,12.4,.7,'B2'); flame(a,10,3,3.4,1.2)
thing('tallow_charm',f)
def f(a): m=(np.abs(x-8.6)<4.4+.06*(y-4))&(y>4)&(y<17); paint(a,m,'A3'); paint(a,m&(x<7),'A4'); paint(a,m&(x>11.4),'A2'); paint(a,m&(y<12.6)&(np.hypot((x%2.4)-1.2,(y%2.4)-1.2)<.7),'U3'); paint(a,el(8.6,4.4,4.4,1.5),'A5'); paint(a,m&(y>15),'A5'); [paint(a,(np.abs(x-9)<5.6)&(np.abs(y-q-.22*(x-9))<.5),'R4') for q in (12.4,13.9)]; line(a,14,14.6,17.6,10,.5,'R4'); line(a,17.6,10,16,4.6,.5,'R4'); line(a,15.6,6.4,17,1.6,.5,'M5')        # brass, a red thread wound round it
thing('thimble_charm',f)
# what is worn, one for each base: nobody should have to read a name to tell mud boots from greaves
def f(a): line(a,6,15,14.6,5,1.5,'M2'); line(a,6,15,14.4,5,.6,'M4'); m=(np.abs((x-15)+(y-5.2))<4.6)&(np.abs((x-15)-(y-5.2)-1)<5)&(x+y>14.6); paint(a,m,'M3'); paint(a,m&((x-y)<8.6),'M5'); paint(a,m&(x-y>13),'M2'); line(a,3.6,12.6,8.4,17.4,.9,'U3'); line(a,5.4,15.6,2.6,18.4,1.2,'U3'); disc(a,2.8,18,1.3,'U4')
thing('sexton_blade',f)
def f(a): line(a,7,13,17,3,1.6,'M3'); line(a,6.7,12.6,16.7,2.6,.6,'M5'); [(line(a,7+p*3.1,13+p*3.1,11.6+p*3.1,8.4+p*3.1,.75,'A4'),line(a,10.4+p*3.1,9.6+p*3.1,11.6+p*3.1,8.4+p*3.1,.5,'A6')) for p in (-1,1)]; line(a,3.9,9.9,10.1,16.1,1.,'A3'); line(a,6.6,13.4,4,16,.95,'U3'); disc(a,3.4,16.6,1.6,'A3'); disc(a,3,16.2,.7,'A5')
thing('carver_sword',f)
def f(a): line(a,6,14,16.8,3,1.05,'N3'); line(a,5.6,13.6,16.4,2.6,.4,'N5'); [line(a,8+2.3*i,12-2.3*i,(9.2+2.3*i)+(1.9 if i%2 else -2.6),(10.8-2.3*i)+(1.1 if i%2 else -1.),.6,'N4') for i in range(4)]; line(a,4,11.6,8.6,16,.95,'R3'); line(a,5.8,14.2,3,17,.9,'U3'); disc(a,16.2,3.4,.8,'S4'); disc(a,8.8,9.6,.75,'R4'); disc(a,13.6,8,.75,'R5'); disc(a,2.8,17.4,1.2,'N4')
thing('thorn_brand',f)
def f(a): w=np.where(y<8,(y-1)*.92,6.6+.12*(y-8)); m=(y>1.4)&(y<17.8)&(np.abs(x-10-.3*(5-y).clip(0))<w); paint(a,m,'U3'); paint(a,m&(x<8),'U4'); [paint(a,m&(np.abs(((y+.35*np.abs(x-10))%2.8)-1.4)<.34),'U2') for _ in (0,)]; paint(a,np.hypot((x-10)*1.1,(y-10.4)*.9)<4.4,'K1'); r=np.hypot((x-10)*1.1,(y-10.4)*.9); paint(a,(r<5.4)&(r>=4.4)&m,'B3'); paint(a,m&(y>15.8),'B3')
thing('wool_hood',f)
def f(a): m=(np.hypot((x-10)*1.05,y-8.6)<6.9)|((np.abs(x-10)<6)&(y>8)&(y<16.4)); paint(a,m,'M3'); paint(a,m&(x<7.6),'M4'); paint(a,m&(x>13.6),'M2'); paint(a,(np.abs(x-10)<5)&(np.abs(y-9.2)<1.05),'K1'); paint(a,(np.abs(x-10)<.8)&(y>2.4)&(y<16.2),'A3'); [disc(a,p,q,.55,'K1') for p in (7.2,12.8) for q in (12.4,14.4)]; [line(a,10+q,2.8+abs(q)*.22,10+q*1.5,.4+abs(q)*.5,.6,'M5') for q in (-4,-1.8,1.8,4)]; paint(a,(np.abs(x-10)<6.8)&(y>=16)&(y<17.8),'R3')
thing('visored_hood',f)
def f(a): m=(np.abs(x-10)<4.2+.2*(y-3))&(y>2.6)&(y<18.4); paint(a,m,'U3'); paint(a,m&(x<8),'U4'); paint(a,(np.abs(x-10)>4)&(np.abs(x-10)<8)&(y>3.4)&(y<11.6),'U2'); paint(a,(x>2)&(x<6)&(y>3.4)&(y<11),'U3'); paint(a,(np.abs(x-10)<.6)&(y>4)&(y<18),'K1'); paint(a,(np.abs(x-10)<4.8)&(np.abs(y-11.4)<.9),'B2'); paint(a,(np.abs(x-10)<3.4-(y-2.6)*.7)&(y>2.4)&(y<6),'R4'); [disc(a,11.6,q,.55,'A4') for q in (7.4,9.4,13.8)]; paint(a,(np.abs(x-13)<1.4)&(np.abs(y-15)<1.2),'B3')
thing('road_coat',f)
def f(a): m=(np.abs(x-10)<5.4-.10*(y-3))&(y>3)&(y<13); paint(a,m,'M3'); paint(a,m&(x<8.6),'M4'); paint(a,m&(x<7),'M5'); paint(a,m&(np.abs(x-10)<.5),'M2'); [(disc(a,10+q*6,5.4,2.8,'M3'),disc(a,10+q*6-.6,4.7,1.5,'M5' if q<0 else 'M4')) for q in (-1,1)]; paint(a,(np.abs(x-10)<5.2)&(y>=12.4)&(y<14),'A3'); [paint(a,(np.abs(x-10)<5+.24*(y-13))&(np.abs(y-q)<1),c) for q,c in ((15,'M3'),(17,'M2'))]; paint(a,(np.abs(x-8.4)<2.4)&((np.abs(y-14.4)<.4)|(np.abs(y-16.4)<.4)),'M5'); paint(a,(np.abs(x-10)<2.4)&(y>2)&(y<3.8),'R3')
thing('plated_coat',f)
def f(a): paint(a,(np.abs(x-9)<4.2)&(y>7)&(y<17.6),'B3'); [paint(a,(np.abs(x-(5.8+2.2*k))<.9)&(y>2.8+abs(k-1.4))&(y<9),'B4') for k in range(4)]; paint(a,(np.abs((x-14.2)+(y-10)*.5)<1.4)&(y>7)&(y<13),'B4'); [paint(a,(np.abs(x-9)<4.6)&(np.abs(y-q-.2*(x-9)*.6)<.62),c) for q,c in ((9.4,'U3'),(11.4,'U4'),(13.4,'U3'),(15.4,'U4'))]; line(a,13.4,15.6,16.6,18,.6,'U4')
thing('rope_gloves',f)
def f(a): m=(np.hypot((x-9)/5,(y-6.8)/5)<1)|((np.abs(x-9)<5)&(y>6.8)&(y<14)); t=np.abs((x-15)+(y-9)*.45)<1.9; t&=(y>6.4)&(y<13.4); paint(a,m|t,'B4'); paint(a,m&(x<7),'B5'); paint(a,(m&(x>12))|(t&(x>15.4)),'B3'); line(a,13.4,8,13.2,12,.45,'B1'); [line(a,5+3*i,4.6+abs(i-1)*1.4,5+3*i,12.6,.3,'B3') for i in (0,1,2)]; paint(a,np.hypot((x-9.6)/2.2,(y-4.2)/1.3)<1,'U3'); c=(np.abs(x-9)<5.8)&(y>=13.2)&(y<17.8); paint(a,c,'R3'); paint(a,c&(y<14.6),'R5'); paint(a,c&(x>12.6)&(y>14.6),'R2')
thing('baker_gloves',f)
def f(a): [(paint(a,(x>o)&(x<o+5.2)&(y>3+d)&(y<13+d),'U2'),paint(a,(x>o)&(x<o+2)&(y>3+d)&(y<13+d),'U3'),paint(a,(x>o)&(x<o+8.6)&(y>=11.2+d)&(y<15.4+d),'U3'),paint(a,(x>o-.4)&(x<o+5.6)&(y>2.4+d)&(y<5+d),'U4'),paint(a,(x>o)&(x<o+8.8)&(y>=14+d+.8*np.sin(x*1.9))&(y<16.4+d),'B1'),paint(a,(x>o+2)&(x<o+5.2)&(np.abs(y-8.6-d)<.5),'B3')) for o,d in ((9,-1.4),(2,2))]
thing('mud_boots',f)
def f(a): [(paint(a,(x>o)&(x<o+5.2)&(y>3+d)&(y<13+d),'M3'),paint(a,(x>o+.4)&(x<o+2)&(y>3+d)&(y<13+d),'M5'),paint(a,(x>o)&(x<o+8.6)&(y>=11.4+d)&(y<15.6+d)&(x-o<4+1.4*(y-10.4-d)),'M3'),paint(a,(x>o+4.6)&(x<o+8.4)&(np.abs(y-12.9-d)<.45),'M5'),paint(a,(x>o)&(x<o+8.6)&(y>=15.2+d)&(y<16.2+d),'M2'),disc(a,o+2.6,4.2+d,2.6,'M4'),disc(a,o+2.1,3.7+d,1.1,'M5'),paint(a,(x>o)&(x<o+5.2)&(np.abs(y-10-d)<.6),'A3')) for o,d in ((9,-1.2),(2,2))]
thing('greaves',f)
# the five newer skills in the tree: two each, and two for whoever mixes old and new
def lid(a,cx,cy,h,c='U3',d='U2',e='U4'):
    u=(y-cy)/h; w=np.where(u<-.22,.30+.52*(u+.5)/.28*.5+.02,.56-.33*(u+.22)/.72)*h*.56; m=(np.abs(u)<.5)&(np.abs(x-cx)<w); paint(a,m,d); paint(a,m&(x<cx),c); paint(a,m&(np.abs(x-cx)>w-1.),e); return m
def f(a): lid(a,10,10,16.6); [line(a,10+s*.4,4,10+s*1.2,16.4,.4,'K1') for s in (-4,4)]; [disc(a,10+s*4.3,q,.95,'M5') for s in (-1,1) for q in (6.6,)]; [disc(a,10+s*2.6,15.6,.85,'M4') for s in (-1,1)]; paint(a,(np.abs(x-10)<.9)&(y>4.6)&(y<13.6),'M4'); paint(a,(np.abs(y-7.4)<.9)&(np.abs(x-10)<2.8),'M4')
node('good_oak',f)
def f(a): lid(a,7.4,11,15.); [line(a,13.4+p*1.6,8.6+q*1.6,13.4+p*5.,8.6+q*5.,.75,c) for p,q,c in ((1,-.15,'A6'),(.75,-.95,'A5'),(.75,.75,'A5'),(-.1,-1.25,'A4'))]; disc(a,12.9,8.8,1.6,'WW')
node('last_knock',f)
def f(a): disc(a,7.6,7.6,6.2,'N2'); [ring(a,7.6,7.6,q,.42,'M4') for q in (5.9,3.7)]; disc(a,7.6,7.6,1.7,'R4'); line(a,8,12.6,17.4,12.6,1.5,'N2'); line(a,8,11.6,17.4,11.6,.45,'M4'); paint(a,(x>2)&(x<18.4)&(y>15)&(y<18.4),'A3'); paint(a,(x>2)&(x<18.4)&(y>15)&(y<16),'A5'); [paint(a,(np.abs(x-4.5-3*i)<.5)&(y>16)&(y<18.4-(i%2)),'K1') for i in range(5)]
node('widows_yard',f)
def f(a): [(paint(a,np.abs(np.hypot((x-10-s*4.2)/4.,(y-6.2)/3.)-.84)<.26,'N2'),paint(a,np.abs(np.hypot((x-10-s*4.2)/4.,(y-6.2)/3.)-.98)<.11,'M4')) for s in (-1,1)]; disc(a,10,6.8,1.9,'R4'); line(a,9,8,5,17,1.3,'N2'); line(a,11,8,13.6,15.4,1.3,'N2'); paint(a,(np.abs(x-14)<1.6)&(y>11.4)&(y<14.2),'A5'); [line(a,14,15,q,18.4,.6,'A5') for q in (11.8,14,16.2)]
node('pulled_bow',f)
def f(a): c=6.4+.9*np.sin(x*.8); m=(x>1.6)&(x<18.4)&(y>c-3)&(y<c+8.6+.7*np.sin(x*1.3)); paint(a,m,'B4'); paint(a,m&(np.sin(x*.8)>.45),'B5'); paint(a,m&(np.sin(x*.8)<-.6),'B3'); paint(a,m&(np.abs(y-c-6.2)<.5),'R4'); [disc(a,q,3.8,1.2,'A4') for q in (3,10,17)]
node('wide_linen',f)
def f(a): [(line(a,cx,3.4,cx-s*3.,15.6,2.5,'B4'),line(a,cx-s*.9,3.6,cx-s*3.4,15.,.8,'B5'),line(a,cx+s*1.3,4.6,cx-s*1.4,15.6,.6,'B3'),disc(a,cx,3.6,2.,'B3')) for cx,s in ((6.2,-1),(13.8,1))]; drop(a,10,17.6,'L2',1.05); paint(a,(np.abs(x-9.7)<.4)&(y>15.6)&(y<17.6),'L3')
node('both_corners',f)
def f(a): dish(a,10,11.4,7.4,5.4); sword(a,5.6,11.6,1.8,2.4,1.1); line(a,10.4,11,10.4,6.8,1.5,'B4'); line(a,9.8,11,9.8,6.8,.5,'B5'); flame(a,10.4,7.,5.6,2.4); line(a,14.4,11,17.2,3.4,1.1,'U3'); disc(a,17.3,3.2,1.5,'M5')
node('mixed_company',f)
def f(a): [(paint(a,np.hypot((x-cx)/4.1,(y-cy)/2.9)<1,'M3'),paint(a,np.hypot((x-cx)/4.1,(y-cy+.5)/2.3)<1,'M5'),paint(a,np.hypot((x-cx)/2.5,(y-cy+.3)/1.3)<1,c)) for cx,cy,c in ((5.3,5.2,'R4'),(14.7,5.2,'S4'),(5.3,14.4,'A4'),(14.7,14.4,'L2'))]
node('four_courses',f)
def f(a): paint(a,(np.abs(x-10)<3.5)&(y>7)&(y<17.4),'B4'); paint(a,(x>6.5)&(x<8.8)&(y>7)&(y<17.4),'B5'); paint(a,(x>12)&(x<13.5)&(y>7)&(y<17.4),'B3'); [(paint(a,(np.abs(x-q)<.9)&(y>7)&(y<r),'B5'),disc(a,q,r,1.1,'B5')) for q,r in ((6.2,12.4),(13.6,10.6),(10.2,14.2))]; paint(a,np.hypot((x-10)/7.2,(y-17.4)/1.8)<1,'B3'); flame(a,10,7.6,6.6,3.)
node('tallow_to_spare',f)
def f(a): [(line(a,cx,16.6,cx,9.6,1.7,'B4'),line(a,cx-.7,16.6,cx-.7,9.6,.5,'B5'),paint(a,np.hypot((x-cx)/3.,(y-17.2)/1.2)<1,'U3'),flame(a,cx,9.,7.4,2.9)) for cx in (4.2,15.8)]; [disc(a,q,10.4+.9*np.sin((q-4)/12*3.1416)*2,.9,c) for q,c in ((7.4,'A5'),(10,'A6'),(12.6,'A5'))]
node('both_ends',f)
def f(a): [(paint(a,(np.abs(x-cx)<r)&(np.abs(y-cy)<r),'M4'),paint(a,(x-cx>-r)&(x-cx<r)&(y-cy>-r)&(y-cy<-r*.2),'M5'),paint(a,(x-cx>r*.35)&(x-cx<r)&(np.abs(y-cy)<r),'M3')) for cx,cy,r in ((6,13.4,3.3),(13.4,14.2,2.7),(10.6,7.4,2.8),(4.4,6.2,1.5),(16.2,6.8,1.6),(15,2.8,1.))]
node('coarse_salt',f)
def f(a): paint(a,np.hypot((x-6.2)/3.2,(y-13.)/5.)<1,'U3'); paint(a,np.hypot((x-5.4)/1.6,(y-11.6)/3.2)<1,'U4'); paint(a,np.hypot((x-6)/2.6,(y-17.6)/1.5)<1,'U2'); paint(a,np.hypot((x-13)/3.,(y-7.4)/4.6)<1,'U3'); paint(a,np.hypot((x-12.3)/1.4,(y-6.2)/2.9)<1,'U4'); paint(a,np.hypot((x-13)/2.4,(y-11.8)/1.4)<1,'U2'); [disc(a,q,r,.85,'M5') for q,r in ((11,15.4),(14.4,16.6),(17.4,14.2),(2.4,5.6),(5.2,3.4),(7.6,6.2),(17.6,3.2))]
node('sowers_walk',f)
# the flask of broth, 22x28: a round belly in a net of cord, a cork; `flask`: the broth in it, `flask_dark`: empty
# ---------------------------------------------------------------- the skills one can choose: a lid, a shroud, a candle, salt, a ribbon
a=new(); m=(np.abs(x-10)<np.where(y<7,2.6+.75*(y-2),6.6-.33*(y-7)))&(y>2)&(y<18.4); paint(a,m,'U2'); paint(a,m&(x<8.4),'U3'); paint(a,m&(np.abs(np.abs(x-10)-np.where(y<7,1.7+.75*(y-2),5.7-.33*(y-7)))<.55),'U4'); paint(a,(np.abs(x-10)<.95)&(y>5)&(y<14.6),'M4'); paint(a,(np.abs(y-8)<.95)&(np.abs(x-10)<3.1),'M4'); paint(a,(np.abs(x-9.6)<.4)&(y>5)&(y<14.6),'M5'); I['lid']=outline(a)
a=new(); c=10+2.2*np.sin(y*.62); w=np.clip(2.1+.42*(y-3),0,7.2); m=(np.abs(x-c)<w)&(y>2.4)&(y<17+1.0*np.sin(x*1.5)); paint(a,m,'B4'); paint(a,m&(x<c-.2*w),'B5'); paint(a,m&(np.abs(x-c-.35*w)<.55),'B2'); paint(a,m&(np.abs(x-c+.62*w)<.45),'B3'); paint(a,m&(x>c+.7*w),'B3'); paint(a,(np.hypot(x-c,(y-3.2)*1.2)<2.3),'B3'); paint(a,(np.hypot(x-c+.5,(y-2.9)*1.2)<1.1),'B5'); I['sheet']=outline(a)
a=new(); paint(a,(np.abs(x-10)<2.7)&(y>9)&(y<17.4),'B4'); paint(a,(x>7.3)&(x<9.2)&(y>9)&(y<17.4),'B5'); paint(a,(np.abs(x-12.1)<.7)&(y>9.6)&(y<13.5),'B3'); paint(a,(np.abs(x-8)<.8)&(y>9)&(y<12.2),'B5'); paint(a,(np.hypot((x-10)/5.6,(y-17.4)/1.7)<1),'U3'); paint(a,(np.hypot((x-10)/5.6,(y-17.0)/1.0)<1)&(np.abs(x-10)>2.6),'U4'); flame(a,10,9.6,8.2,4.); I['candle']=outline(a)
a=new(); m=(np.abs(x-10)<1.4+.92*(17.4-y).clip(0)*0+(y-9.5)*.95)&(y>9.5)&(y<17.8); paint(a,m,'M4'); paint(a,m&(x<10-(y-9.5)*.2),'M5'); paint(a,m&(x>10+(y-9.5)*.55),'M3'); [disc(a,q,r,z,'M5') for q,r,z in ((10,8.2,1.),(6.6,5.8,.9),(13.2,6.2,.9),(10.2,4.6,.8),(4,9,.8),(15.8,9.4,.8),(8,2.4,.7),(13,2.6,.7))]; I['salt']=outline(a)
a=new(); [(paint(a,(np.hypot((x-10-s*4.3)/4.2,(y-7.4-s*.0)/3.3)<1),'N2'),paint(a,(np.abs(np.hypot((x-10-s*4.3)/4.2,(y-7.4)/3.3)-.86)<.14),'M4'),paint(a,(np.hypot((x-10-s*4.6)/1.9,(y-7.4)/1.3)<1),'K1')) for s in (-1,1)]; [(line(a,10,8.6,10+s*4.6,17,1.55,'N2'),line(a,10+s*.9,8.8,10+s*5.5,16.8,.45,'M4')) for s in (-1,1)]; disc(a,10,7.8,2.1,'R4'); disc(a,9.4,7.2,.9,'R5'); I['ribbon']=outline(a)
def flask(full):
    H,W=28,22; yy,xx=np.mgrid[0:H,0:W]; X_=xx+.5; Y_=yy+.5; a=new(W,H); r=np.hypot(X_-11,Y_-17.4); neck=(np.abs(X_-11)<2.7)&(Y_>5)&(Y_<11); belly=r<8.9
    paint(a,neck|belly,'U2' if full else 'N0'); inside=r<7.4
    if full: paint(a,inside,'A3'); paint(a,inside&(np.hypot(X_-9,Y_-15)<4.6),'A4'); paint(a,np.hypot(X_-8,Y_-13.8)<2.,'A6'); [paint(a,np.hypot(X_-p,Y_-q)<1.1,'A5') for p,q in ((13.6,20.4),(10.4,22),(14.6,15.6))]
    else: paint(a,inside,'N1'); paint(a,np.hypot(X_-8,Y_-13.8)<1.6,'N3')
    c='U4' if full else 'N2'; paint(a,belly&(r>7.6)&(X_<11),c); paint(a,neck&(X_<10),c); paint(a,(np.abs(X_-11)<4)&(np.abs(Y_-10.2)<1),'R4' if full else 'N2'); paint(a,(np.abs(X_-11)<2)&(Y_>1.6)&(Y_<5.4),'M4' if full else 'N2'); paint(a,(np.abs(X_-10)<.9)&(Y_>1.6)&(Y_<5),'M5' if full else 'N3')
    return outline(a)
I['flask']=flask(True); I['flask_dark']=flask(False)
W=256; at=np.zeros((288,W,4),np.uint8); J={}; X0=1;Y0=1;h=0
for n,a in I.items():
    if X0+a.shape[1]+1>W: X0=1;Y0+=h+1;h=0
    at[Y0:Y0+a.shape[0],X0:X0+a.shape[1]]=a; J[n]=[X0,Y0,a.shape[1],a.shape[0]]; X0+=a.shape[1]+1; h=max(h,a.shape[0])
Image.fromarray(at).save(D+'tex/icons.kpng','PNG'); json.dump(J,open(D+'icons.json','w')); print(len(I),'icons',Y0+h)
