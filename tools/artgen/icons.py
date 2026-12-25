"""Icons (20x20) of the skills, the bell of the Toll meter, the candle of the health bar, one item: tex/icons.kpng, icons.json."""
import json,numpy as np
from PIL import Image
from palette import P
from kit import D
C=lambda n:tuple(int(P[n][i:i+2],16) for i in (0,2,4))+(255,)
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
def bell(s=1.,W=20,H=20):
    yy,xx=np.mgrid[0:H,0:W]; X_=(xx+.5)/s; Y_=(yy+.5)/s; a=new(W,H); u=(Y_-4)/11; w=np.where(u<.75,2.4+3.0*np.clip(u,0,1)**.6*1.2,5.8+5*(u-.75)); m=(u>0)&(u<1)&(np.abs(X_-10)<w); paint(a,m,'A2'); paint(a,m&(X_<10-w*.15),'A3'); paint(a,m&(X_<10-w*.45)&(X_>10-w*.8),'A5'); paint(a,m&(X_>10+w*.55),'U3'); paint(a,m&(np.abs(u-.80)<.05),'A4'); paint(a,m&(u>.92),'A4'); paint(a,np.hypot(X_-10,Y_-16.2)<1.7,'M3'); paint(a,(np.abs(X_-10)<1.2)&(Y_>1.6)&(Y_<4.2),'U4'); return outline(a)
I['bell']=bell(); I['bigbell']=bell(1.6,32,30)
a=bell(1.6,32,30); g=a[...,:3]@np.array([.3,.59,.11]); cols=np.array([C(n) for n in ('K1','N0','N1','N2','N3')],np.uint8); q=np.clip((g/255*5).astype(int),0,4); b=cols[q]; b[...,3]=a[...,3]; I['bigbell_dark']=b
# candle: cap, body (stretched), flame frames
a=new(6,10); a[1:9,1:]=C('B4'); a[1:3,1:]=C('B5'); a[7:9,1:]=C('B2'); a[2:8,0]=C('B2'); I['wax_l']=a
a=new(1,10); a[1:9]=C('B4'); a[1:3]=C('B5'); a[7:9]=C('B2'); I['wax']=a
a=new(5,10); a[2:9,:3]=C('B4'); a[2:4,:2]=C('B5'); a[7:9,:3]=C('B2'); a[4:7,2:5]=C('A3'); a[5,3:5]=C('K1'); I['wax_r']=a
for k in range(4):
    a=new(14,14); yy,xx=np.mgrid[0:14,0:14]; t=(xx+.5)/12; c=7+1.3*np.sin(t*5+k*1.57)*t; w=3.6*np.clip(t*4,0,1)*np.clip(1-t,0,1)**.7
    for q,n in ((1,'A2'),(.72,'A3'),(.48,'A5'),(.24,'A6')): a[(np.abs(yy+.5-c)<w*q)&(t<.35+q*.65)]=C(n)
    I[f'flame{k}']=a
# an item: a sword with a bell for a pommel, 20x36
a=new(20,36); yy,xx=np.mgrid[0:36,0:20]; paint(a,(np.abs(xx-9.5)<2)&(yy>2)&(yy<24),'M3'); paint(a,(np.abs(xx-9)<1)&(yy>1)&(yy<24),'M5'); paint(a,(np.abs(xx-9.5)<1)&(yy>=0)&(yy<3),'M4'); paint(a,(np.abs(xx-9.5)<6)&(yy>=23)&(yy<25),'A3'); paint(a,(np.abs(xx-9.5)<5)&(yy==23),'A5'); paint(a,(np.abs(xx-9.5)<1)&(yy>=25)&(yy<30),'U3'); w=1.6+(yy-29)*.55; paint(a,(np.abs(xx-9.5)<w)&(yy>=30)&(yy<35),'A3'); paint(a,(np.abs(xx-8.3)<w*.4)&(yy>=30)&(yy<35),'A5'); I['item']=outline(a)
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
W=256; at=np.zeros((128,W,4),np.uint8); J={}; X0=1;Y0=1;h=0
for n,a in I.items():
    if X0+a.shape[1]+1>W: X0=1;Y0+=h+1;h=0
    at[Y0:Y0+a.shape[0],X0:X0+a.shape[1]]=a; J[n]=[X0,Y0,a.shape[1],a.shape[0]]; X0+=a.shape[1]+1; h=max(h,a.shape[0])
Image.fromarray(at).save(D+'tex/icons.kpng','PNG'); json.dump(J,open(D+'icons.json','w')); print(len(I),'icons',Y0+h)
