"""Open country (areas with "land": true): the floor, the edges and every plant. Called by area.py after it has read the ground.
Plants are drawn cards, not meshes: flora.bin, 12 bytes each (x z u16 over the area, y u16 over 8 m, cell u8, ramp u8, level i8/16, class*8 + sway, phase u8, sub*2 + mirror),
sorted by 6 m squares so that only what the picture shows is drawn. window.kpng holds where the sun reaches the ground: crowns, hedges and walls throw long soft-edged shade."""
import os,json
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from kit import RAMP,D
from area import PX,PZ,SP,CP,YS,BAY
CELLS=json.load(open(D+'sprites.json')); CHUNK=6.
def build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz):
    WX=W/PX; WZ=H/PZ; SUN=np.array(A.get('moon',[-.60,.56,-.57]),float); sx,sz=-SUN[0]/SUN[1],-SUN[2]/SUN[1]; rng=np.random.default_rng(21); courts=A.get('courts',[]); F=A.get('features',{}); OUT=[]; shade=[]     # (x,z,rx,rz)
    def court(x,z):
        for c in courts:
            a=c['rect']
            if a[0]-.6<=x<=a[2]+.6 and a[1]-.6<=z<=a[3]+.6: return c
        return {}
    waters=[np.array(shape(p['poly'] if isinstance(p.get('poly'),dict) else p),float) for p in geo.get('water',[])]; patches=[(p['kind'],np.array(shape(p['shape']),float)) for p in geo.get('patches',[])]
    wetm=np.zeros(ok.shape,bool)
    for p in waters: wetm|=inpoly(p,cx,cz)
    wd_=(nd.distance_transform_edt(wetm)-nd.distance_transform_edt(~wetm))*q if wetm.any() else np.full(ok.shape,-99.)
    stub=np.zeros(ok.shape,bool)
    for k,p in patches: stub|=inpoly(p,cx,cz) if k=='stubble' else False
    up=lambda m:nd.zoom(m,(H/m.shape[0],W/m.shape[1]),order=1)[:H,:W].astype(np.float32)
    # ---------------------------------------------------------------- cards
    Lc=np.array([-.62,.66,.42]); Lc/=np.linalg.norm(Lc); V=np.array([0,SP,CP]); C=lambda n:rng.choice(CELLS[n])
    def card(x,y,z,cell,ramp,lev,cls=0,sway=0,sub=0): OUT.append((x,y,z,cell,RAMP[ramp],lev,cls,sway,rng.random(),int(rng.random()<.5),sub))
    def fib(n): i=np.arange(n)+.5; ph=np.arccos(1-2*i/n); th=np.pi*(1+5**.5)*i; return np.stack([np.cos(th)*np.sin(ph),np.cos(ph),np.sin(th)*np.sin(ph)],1)
    def lobe(c,r,spr,ramp,sub,lift,sq=.8,sway=1,sp=.19):
        c=np.array(c,float); n=max(12,int(4*np.pi*r*r/(sp*sp)))
        for d in fib(n):
            if d@V<-.05: continue
            p=c+d*r*np.array([1,sq/YS*1.05,1])*(1+rng.normal(0,.05)); s=d@Lc
            if rng.random()<.8: card(*(c+d*r*.70*np.array([1,sq/YS,1])),C(spr),ramp,-2.4+lift*.3,2,0,sub)
            card(*p,C(spr),ramp,-1.0+3.0*s+lift*.8+rng.normal(0,.15),2,sway if rng.random()<.6 else 0,sub)
    def crown(kind,x,z,h,r,sub,sc=1.):
        row=kind=='rowan_a'; ramp='leafred' if row else 'leafgold'; cy=h+r*.45; n=15 if row else 13
        for k in range(n):
            a=k*2.399+rng.uniform(-.35,.35); w=r*(.95 if row else .84)*np.sqrt((k+.35)/n); y=cy+(1-(w/r)**2)*r*(.70 if row else .90)-r*.18+rng.uniform(-.13,.13)*r; px,pz=x+w*np.cos(a),z+w*np.sin(a)*.85; l=r*(rng.uniform(.27,.38) if row else rng.uniform(.30,.40))
            lift=(y-cy)/r*1.1-(px-x)/r*.8+rng.uniform(-.35,.35); lobe((px,y,pz),l,'rowan' if row else 'birch',ramp if rng.random()<.86 else 'grass',sub,lift,sq=.62 if row else .85)
            shade.append((px+sx*y,pz+sz*y,l*1.25,l*1.05))
            for _ in range(2): t=rng.uniform(-1.2,1.2); card(px+l*np.sin(t)*.9,y-l*rng.uniform(.2,.6),pz+l*np.cos(t)*1.05,C('berry' if row else 'apple'),'red',0,2,0,sub)
            for _ in range(5): t=rng.uniform(0,2*np.pi); card(px+np.cos(t)*l*1.12,y-l*.25,pz+np.sin(t)*l,C('bush'),ramp,lift-.6+rng.uniform(-.6,.5),2,1,sub)
        for u in np.linspace(.1,1,9): shade.append((x+sx*h*u,z+sz*h*u,.30,.26))
    nt=[0]
    def tree(kind,x,z,sc=1.):
        nt[0]+=1; r=(2.0 if kind=='rowan_a' else 1.85)*sc*rng.uniform(.94,1.06); crown(kind,x,z,1.95*sc,r,20+nt[0]%60)
    def hedge(xa,za,xb,zb,h,seed):
        L=np.hypot(xb-xa,zb-za); n=max(1,int(L/.62)); sub=90+seed%30
        for i in range(n):
            u=(i+.5)/n; x=xa+(xb-xa)*u; z=za+(zb-za)*u; kind,ramp=[('bush','grass'),('bush','leafred'),('rowan','leafgold'),('bush','grass')][int(rng.integers(4))]
            for j in range(2 if h>1 else 1): y=h*(.35+.42*j)+rng.uniform(-.08,.08); r=h*rng.uniform(.34,.46) if h>1 else h*.55; lobe((x+rng.uniform(-.15,.15),y,z+rng.uniform(-.12,.12)),r,kind,ramp,sub+i%3,rng.uniform(-.3,.3)+j*.5,sp=.21)
            shade.append((x+sx*h*.5,z+sz*h*.5,.5+h*.3,.35+h*.25)); shade.append((x+sx*h*.9,z+sz*h*.9,.40+h*.2,.30+h*.15))
            if rng.random()<.5: card(x+rng.uniform(-.4,.4),h*.6,z+h*.42,C('berry'),'red',0,2,0,sub)
    def tuft(x,z,kind,n,sp_=.35,ramp='grass',lv=0.,sway=2):
        for _ in range(n): card(x+rng.normal(0,sp_),0,z+rng.normal(0,sp_*.5),C(kind),ramp,lv+rng.uniform(-.6,.6),0,sway)
    # ---------------------------------------------------------------- edges of the ground
    sty=lambda c,k,d:c.get(k,A.get(k,d))
    def wall_shade(xa,za,xb,zb,h):
        n=max(1,int(np.hypot(xb-xa,zb-za)/.3))
        for i in range(n+1):
            u=i/n
            for f in (.25,.6,.95): shade.append((xa+(xb-xa)*u+sx*h*f,za+(zb-za)*u+sz*h*f,.24,.22))
    for e,(a,b,n) in enumerate(runs):
        c=(a+b)/2; cc=court(*(c-n*.5)); L=np.hypot(*(b-a)); k=max(1,int(round(L/BAY))); r=np.random.default_rng(int(abs(a[0]*13+a[1]*7+b[0]))+5)
        far=at(sd,*(c+n*1.6))>0 or at(sd,*(c+n*2.6))>0
        if abs(n[1])>.7:
            north=n[1]<0; st=sty(cc,'north' if north else 'south','dry' if north else 'dry_low'); xa,xb=sorted((a[0],b[0])); za=(a if a[0]<b[0] else b)[1]; zb=(b if a[0]<b[0] else a)[1]; w=(xb-xa)/k; off=-.24 if north else .24; tilt=round(float(np.degrees(np.arctan2(-(zb-za),xb-xa))),1); tl=L/(xb-xa)
            for i in range(k):
                x=xa+w*(i+.5); z=za+(zb-za)*(i+.5)/k+off; s=w/BAY*tl
                if st=='dry': put('dry_gap' if r.random()<.10 else 'dry_b' if r.random()<.5 else 'dry',x,z,tilt,s)
                elif st=='dry_low': put('dry_low_b' if r.random()<.5 else 'dry_low',x,z,tilt,s)
                elif st=='barn': put('barn_door' if i%4==1 else 'barn',x,z-.1,0,s,1,1,3.6)
                elif st=='hurdle': put('hurdle',x,z,tilt,s)
                elif st=='rope': put('rope',x,z,tilt,s); put('ropepost',xa+w*i,z)
            if st in('dry','dry_low','rope'): wall_shade(xa,za+off,xb,zb+off,dict(dry=1.0,dry_low=.6,rope=.4)[st])
            if st=='hedge': hedge(xa,za+off*2,xb,zb+off*2,1.35 if north else .62,e)
            if st=='barn': wall_shade(xa,za-.3,xb,zb-.3,2.6)
            if north and st=='dry' and not far:       # country goes on behind the wall
                for x in np.arange(xa+1,xb-1,1.0): tuft(x,za-.75,'tall',2,.3,'stubble' if r.random()<.5 else 'grass')
                if L>6: hedge(xa+.5,za-1.35,xb-.5,za-1.35,1.05,e) if r.random()<.45 else None
            if st in('dry','dry_low'): put('dry_post',xb,zb+off)
        else:
            s=np.sign(n[0]); za,zb=sorted((a[1],b[1])); xa=(a if a[1]<b[1] else b)[0]; xb=(b if a[1]<b[1] else a)[0]; st=sty(cc,'side','dry')
            for i in range(k):
                z=za+(zb-za)*(i+.5)/k; x=xa+(xb-xa)*(i+.5)/k+s*.26
                if abs(xb-xa)<.3 and st!='hedge': put('dry_side_b' if r.random()<.5 else 'dry_side',x,z,0,1,1,(zb-za)/k/BAY)
                elif st!='hedge': yaw=float(np.degrees(np.arctan2(-(zb-za),xb-xa))); put('dry_low',x,z,round(yaw,1),L/k/BAY)
            if st=='hedge': hedge(xa+s*.45,za,xb+s*.45,zb,1.0,e)
            else: wall_shade(xa+s*.26,za,xb+s*.26,zb,.85); put('dry_post',xb+s*.26,zb)
    for b in geo.get('block',[]):
        if 'wall' not in b: continue
        x0,z0,x1,z1,t=b['wall']; L=np.hypot(x1-x0,z1-z0); k=max(1,int(round(L/BAY)))
        for i in range(k):
            u=(i+.5)/k; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u
            if abs(x1-x0)<.1: put('dry_side_b' if i%2 else 'dry_side',x,z,0,t/.5*.9,1,L/k/BAY)
            else: put('dry_b' if i%2 else 'dry',x,z,round(float(np.degrees(np.arctan2(-(z1-z0),x1-x0))),1),L/k/BAY,1,t/.5*.9)
        wall_shade(x0,z0,x1,z1,.95); tuft((x0+x1)/2,(z0+z1)/2+.45,'tall',int(L*2),L*.28)
        for x,z in ((x0,z0),(x1,z1)): put('dry_post',x,z)
    for g in geo.get('gates',[]):
        x0,z0,x1,z1,_=g['wall']; put('gatepost',min(x0,x1)-.1,z0,0,1.1,1.1,1.1); put('gatepost',max(x0,x1)+.1,z0,0,1.1,1.1,1.1)
    swap=A.get('swap',{}); HIGH=dict(rowan_a=2.6,rowan_b=2.6,rowan_dead=2.4,haycock=1.4,cider_press=2.6,cask_stack=1.6,barn=3.4,gatepost=1.8)
    solid=[(p['at'][0],p['at'][1],p.get('r',.5)) for p in geo.get('props',[])]
    for p in geo.get('props',[])+[dict(mesh=v[0],at=v[1:3],yaw=v[3] if len(v)>3 else 0,scale=v[4] if len(v)>4 else 1) for v in A.get('props',[])]:
        k=A.get('swap_at',{}).get('%g,%g'%tuple(p['at']),swap.get(p['mesh'],p['mesh'])); (x,z),yaw,s=p['at'],p.get('yaw',0),p.get('scale',1); put(k,x,z,yaw,s,s,s,HIGH.get(k,0))
        if k in('rowan_a','rowan_b'): tree(k,x,z,s)
        if k=='rowan_dead': [card(x+rng.normal(0,.7),1.9+rng.uniform(-.3,.8),z+rng.normal(0,.5),C('leaf'),'leafred',.5,2,1,15) for _ in range(26)]
        rr=dict(haycock=1.1,cider_press=1.5,cask_stack=1.0,wain=1.1,wreck=1.0).get(k)
        if rr: [shade.append((x+sx*h_,z+sz*h_,rr*(1-.3*h_),rr*.8*(1-.3*h_))) for h_ in ((.2,.6,1.0) if k!='cider_press' else (.3,.8,1.3,1.8,2.3))]
        for _ in range(int(9*max(p.get('r',.4),.4))): t=rng.uniform(-.5,np.pi+.5); w=max(p.get('r',.4),.35)*1.05; card(x+w*np.cos(t)*1.05,0,z+w*.8*np.sin(t),C('grass'),'grass',rng.uniform(-1.3,.2),0,1)
    # trees beyond the walls, only where they hide nobody: north of everything or far to the side
    for _ in range(900):
        x,z=rng.uniform(X0+1,X0+WX-1),rng.uniform(Z0+3,Z0+WZ-1)
        d=at(sd,x,z); below=max(at(sd,x,z-u) for u in (1,2,3,4,5,6,7))
        if d<-2.2 and below<-1.2 and all(np.hypot(x-a_,z-b_)>3.4 for a_,b_,_ in solid):
            solid.append((x,z,.6)); k='rowan_a' if rng.random()<.45 else 'rowan_b'; s=rng.uniform(.85,1.1); put(k,x,z,int(rng.integers(360)),s,s,s,0); tree(k,x,z,s)
        if len(solid)>240: break
    # ---------------------------------------------------------------- floor
    def vn(sc,seed,oct=2):
        r=np.random.default_rng(seed); o=np.zeros((H,W),np.float32); a=1;t=0
        for k in range(oct):
            s=sc/2**k; g=r.random((int(H/s*1.5)+5,int(W/s)+5)).astype(np.float32); o+=a*nd.zoom(g,(s/1.5,s),order=3 if s>12 else 1,mode='nearest')[int(s/1.5):int(s/1.5)+H,int(s):int(s)+W]; t+=a; a*=.5
        o/=t; return (o-o.mean())+.5
    def clean(m,k=3,n=2):
        for _ in range(n): m=nd.uniform_filter(m.astype(np.float32),k)>.5
        return m
    I=lambda x:int((x-X0)*PX); J=lambda z:int((z-Z0)*PZ)
    n1,n2,n3=vn(90,1,3),vn(28,2,2),vn(11,3,2); ramp=np.full((H,W),RAMP['grass'],np.uint8); wet=np.zeros((H,W),np.uint8); lev=np.clip(np.floor(2.9+(n1-.5)*4.2+(n2-.5)*2.0+.5),1.6,4.6).astype(np.float32); base=lev.copy(); gm=np.ones((H,W),bool)
    # earth: paths wander from gate to gate, yards are trodden
    earth=np.zeros((H,W),bool)
    for p in F.get('paths',[]):
        P=np.array(p['via'],float); w=p.get('w',1.5); t=np.concatenate([[0],np.cumsum(np.hypot(*np.diff(P,axis=0).T))]); u=np.arange(0,t[-1],.35); px_=np.interp(u,t,P[:,0])+.5*np.sin(u*.55); pz_=np.interp(u,t,P[:,1])+.4*np.sin(u*.43+1)
        d=np.ones(ok.shape,bool); d[np.clip(((pz_-Z0)/q).astype(int),0,ok.shape[0]-1),np.clip(((px_-X0)/q).astype(int),0,ok.shape[1]-1)]=False; earth|=up(nd.distance_transform_edt(d)*q)<w*.5+(n2-.5)*1.3+(n3-.5)*.5
    sel=lambda a:(slice(max(J(a[1]),0),max(J(a[3]),0)),slice(max(I(a[0]),0),max(I(a[2]),0)))
    for c in courts:
        if c.get('floor') in('yard','threshing'): b=sel([c['rect'][0]-1,c['rect'][1]-1,c['rect'][2]+1,c['rect'][3]+1]); earth[b]|=(S[b]>.25+(n2[b]-.5)*1.6)
    earth=clean(earth,5,2); st=nd.gaussian_filter(up(stub.astype(np.float32)),9)>.5+(n2-.5)*.8+(n3-.5)*.5
    e=np.floor(3.1+(n1-.5)*2.6+(vn(20,21,2)>.58)*1.0-(vn(16,23,2)<.40)*1.0+.5); ramp[earth]=RAMP['earth']; lev[earth]=np.clip(e,1.4,5)[earth]
    # stubble: drills that follow the plough, bands of cut straw
    dr=(np.floor(Z*PZ/1.0)+np.floor((X+np.sin(Z*.35)*.25)*2.2))%7; stl=np.where(dr<1,1.6,np.where(dr<3,3.0,np.where(dr<5,3.8,2.6)))+(n1-.5)*2.0+(n3>.62)*.9; m=st&~earth; ramp[m]=RAMP['stubble']; lev[m]=np.clip(stl,1,5.6)[m]; soil=m&(n3<.33); ramp[soil]=RAMP['earth']; lev[soil]=2.0
    grass=~earth&~m
    ed=earth&~nd.binary_erosion(earth); ys,xs=np.nonzero(ed)            # the turf hangs over the path
    for i in rng.permutation(len(ys))[:len(ys)//3]:
        y,x=ys[i],xs[i]; u=y>3 and not earth[y-2,x]
        for k in range(rng.integers(2,5) if u else 1): yy_=y+k if u else y-k; earth[min(yy_,H-1),x:x+2]=False; ramp[min(yy_,H-1),x:x+2]=RAMP['grass']; lev[min(yy_,H-1),x:x+2]=2.4
    sh=np.zeros_like(earth); [sh.__ior__(np.roll(~earth,k,0)) for k in range(1,4)]; lev[earth&sh]=np.maximum(lev[earth&sh]-1.5,.6)
    T=[["3 3"," 2 "],["3  3","23 2"," 21 "],[" 3 ","32 "," 21"],["3   3","23 32"," 212 "],["3","2","1"],["33"],["3 3","121"]]; dens=vn(40,7,2)
    ys=rng.integers(3,H-6,int(W*H/70)); xs=rng.integers(3,W-7,len(ys)); keep=grass[ys,xs]&(dens[ys,xs]>.42)
    for y,x in zip(ys[keep],xs[keep]):
        b=lev[y,x]+(0 if rng.random()<.8 else -1)
        for dy,row in enumerate(T[rng.integers(len(T))]):
            for dx,c in enumerate(row):
                if c!=' ' and grass[y+dy,x+dx]: lev[y+dy,x+dx]=np.clip(b+int(c)-2,.6,5.8)
    for _ in range(int(earth.sum()/900)):       # pebbles
        y,x=rng.integers(3,H-4),rng.integers(3,W-8)
        if earth[y,x] and earth[y+2,x+4]: w=rng.integers(2,5); l=lev[y,x]; lev[y+1,x:x+w]=max(l-2,.3); lev[y,x:x+w]=min(l+1.3,6)
    for c in courts:
        if c.get('floor')=='yard':          # worn cobbles show through the mud
            b=sel(c['rect']); z=c['rect'][1]
            while z<c['rect'][3]:
                x=c['rect'][0]+rng.uniform(0,.3)
                while x<c['rect'][2]:
                    w=rng.uniform(.30,.66); y0,x0_=J(z+rng.uniform(-.05,.05)),I(x)
                    if 0<y0<H-14 and 0<x0_<W-24 and earth[y0+4,x0_+6] and n1[y0,x0_]+.4*(n2[y0,x0_]-.5)>.50:
                        ww,hh=int(w*PX)-2,int(rng.uniform(.34,.42)*PZ)-1; yy_,xx_=np.mgrid[0:hh,0:ww]; o=(np.abs((xx_+.5)/ww*2-1)**3.2+np.abs((yy_+.5)/hh*2-1)**3.2)<1; s=(slice(y0,y0+hh),slice(x0_,x0_+ww)); l=3.0+rng.choice([-.8,0,0,.7]); lv=np.where(yy_<2,l+1.3,np.where(yy_>hh-3,l-1.4,l)); ramp[s][o]=RAMP['stone']; lev[s][o]=lv[o]
                    x+=w
                z+=.41
        if c.get('floor')=='threshing':       # beaten floor inside a plait of straw, a sun laid in the middle, tracks of old fires
            a=c['rect']; mx,mz=(a[0]+a[2])/2,(a[1]+a[3])/2; R=c.get('r',min(a[2]-a[0],a[3]-a[1])*.40); b=sel([mx-R-2,mz-R-2,mx+R+2,mz+R+2]); dx,dz=X[b]-mx,Z[b]-mz; rad=np.hypot(dx,dz)+(n2[b]-.5)*.22; an=np.arctan2(dz,dx); lb,rb=lev[b],ramp[b]; N1,N2,N3=n1[b],n2[b],n3[b]
            disc=rad<R+.5; lb[disc]=(3.6+(N1-.5)*2.2-(((rad*.8+(N1-.5)*.9)%1.0<.12)&(N2>.52))*.9)[disc]; rb[disc]=RAMP['earth']
            for t in (.35,1.75,2.9,4.4,5.3):        # scorched furrows run in from the rim
                u=dx*np.cos(t)+dz*np.sin(t); w=-dx*np.sin(t)+dz*np.cos(t)+.5*np.sin(u*.5+t); q_=(u>3.6+t)&(u<R*.93)&(np.abs(w)<.72+(N2-.5)*.7); cut=np.abs(((w*2.6)%1)-.5)*2; k_=q_&((cut<.55)|(N3>.6)); rb[k_]=RAMP['char']; lb[k_]=np.where(cut<.3,1.0,np.where(N3>.55,3.4,2.3))[k_]
            ch=disc&(((N3>.62)&(rad>R*.70))|(N3>.80)); rb[ch]=RAMP['straw']; lb[ch]=(2.4+(N2-.5)*3)[ch]
            def plait(r0,w,n):
                v=(rad-r0)/w; q_=np.abs(v)<1; seg=((an+np.pi)/(2*np.pi)*n+np.abs(v)*.5)%1; l=np.where(seg<.16,.8,np.where(seg<.45,4.9,np.where(seg<.75,3.8,2.7)))-np.where(v>.55,1.2,0); q_&=N3<.86; rb[q_]=RAMP['straw']; lb[q_]=l[q_]; ed_=(np.abs(v)>=1)&(np.abs(v)<1.16); lb[ed_]=np.minimum(lb[ed_],1.0)
            plait(R-.3,.34,150); plait(R*.52,.20,90)
            for k in range(16):         # rays of the sun: long and short sheaves in turn
                t=2*np.pi*k/16; L=5.2 if k%2==0 else 3.6; u=dx*np.cos(t)+dz*np.sin(t); w=-dx*np.sin(t)+dz*np.cos(t); hw=.40*np.sin(np.clip((u-1.75)/(L-1.75),0,1)*np.pi)**.7+.03; q_=(u>1.75)&(u<L)&(np.abs(w)<hw)&(N3<.80); g_=np.floor(w*13+(N2-.5)*3)%4; rb[q_]=RAMP['straw' if k%2==0 else 'leafgold']; lb[q_]=np.select([g_<1,g_<2,g_<3],[2.0,4.8,3.6],3.0)[q_]; e_=(u>1.75)&(u<L)&(np.abs(w)>=hw)&(np.abs(w)<hw+.05); lb[e_]=np.minimum(lb[e_],1.2)
            plait(1.45,.22,40); q_=(rad<1.0)&(N3<.8); rb[q_]=RAMP['red']; lb[q_]=np.where(((an*3+rad*4)%1)<.3,2.0,np.where(rad<.45,4.6,3.4))[q_]
    # the brook: a stony bed that runs through, wider than the gameplay says by nothing
    shal=np.zeros(ok.shape,bool)
    for a in F.get('shallows',[]): shal|=(cx>=a[0])&(cx<=a[2])&(cz>=a[1])&(cz<=a[3])
    allw=wetm|shal; wd_=(nd.distance_transform_edt(allw)-nd.distance_transform_edt(~allw))*q if allw.any() else wd_; wd=up(wd_)+(n2-.5)*.9+(n3-.5)*.22; sh_=nd.gaussian_filter(up(shal.astype(float)),22)+(n2-.5)*.5; wa=wd>0; bank=(wd>-.75)&~wa; ramp[bank]=RAMP['earth']; lev[bank]=np.where(n3>.55,2.6,1.6)[bank]; ramp[wa]=RAMP['water']; fl=wd+(vn(34,51,2)-.5)*2.2; lev[wa]=np.where(sh_>.5,np.where(fl>1.6,3.6,np.where(fl>.6,4.2,4.8)),np.where(fl>1.9,1.7,np.where(fl>1.0,2.4,np.where(fl>.35,3.1,3.8))))[wa]; e_=wa&(wd<.10); lev[e_]=5.0; wet[wa]=255; top=np.roll(~wa,1,0)&wa; lev[np.roll(top,1,0)&wa]=.6; lev[top]=.4
    for _ in range(int(wa.sum()/520)):
        y,x=rng.integers(8,H-10),rng.integers(10,W-14)
        if -.6<wd[y,x]<.45 or (wa[y,x] and sh_[y,x]>.45 and rng.random()<.8): w,h=rng.integers(5,15),rng.integers(4,8); yy_,xx_=np.mgrid[0:h,0:w]; o=((xx_+.5)/w*2-1)**2+((yy_+.5)/h*2-1)**2<1; s=(slice(y,y+h),slice(x,x+w)); ramp[s][o]=RAMP['stone']; lev[s][o]=np.where(yy_<2,5,np.where(yy_>h-3,1.6,3.4))[o]; wet[s][o]=0
    # where one steps across: flat stones
    for a in F.get('fords',[]):
        for k in range(int(a[2]/.52)):
            x,z=a[0]+(k+.5)*.52-a[2]/2,a[1]+(.30 if k%2 else -.30)+rng.uniform(-.08,.08); w,h=int(rng.uniform(.62,.82)*PX),int(rng.uniform(.50,.62)*PZ); y0,x0_=J(z)-h//2,I(x)-w//2; yy_,xx_=np.mgrid[0:h+4,0:w]; o=(np.abs((xx_+.5)/w*2-1)**2.6+np.abs((yy_+.5)/h*2-1)**2.6)<1; o2=(np.abs((xx_+.5)/w*2-1)**2.6+np.abs((yy_-3.5)/h*2-1)**2.6)<1; s=(slice(y0,y0+h+4),slice(x0_,x0_+w)); q_=o2&~o; ramp[s][q_]=RAMP['stone']; lev[s][q_]=1.0; wet[s][o|o2]=0; ramp[s][o]=RAMP['stone']; lev[s][o]=np.where(yy_<2,5.6,np.where((xx_*3+yy_*7)%11<1.5,4.6,3.9))[o]
    gm0=ramp==RAMP['grass']
    # fallen leaves, thick under the crowns
    LP=[["55","4 "],["5 ","44"],["555"," 4 "],["5","4"],["54"],[" 5","54"]]
    def leaf(y,x,rp,b):
        if 1<y<H-4 and 1<x<W-5 and not wa[y,x]:
            for dy,row in enumerate(LP[rng.integers(6)]):
                for dx,c in enumerate(row):
                    if c!=' ': ramp[y+dy,x+dx]=RAMP[rp]; lev[y+dy,x+dx]=int(c)-1+b
    for k,x,z,yaw,s,*_ in [p for p in place if p[0] in('rowan_a','rowan_b')]:
        for _ in range(1100): a=rng.uniform(0,6.283); w=abs(rng.normal(0,1.05))*2; leaf(J(z+.3+w*np.sin(a)),I(x+w*np.cos(a)*1.2),'leafred' if k=='rowan_a' else 'leafgold',rng.integers(-1,2)-.5)
        for _ in range(7): a=rng.uniform(0,6.283); w=rng.uniform(.5,2.0); card(x+w*np.cos(a),0,z+w*np.sin(a)*.8,C('apple' if k=='rowan_b' else 'berry'),'red',0,0,0)
    def drift(x,z,rx,rz,rp,n):          # a heap of leaves: dense in the middle, ragged at the rim
        for _ in range(n): a=rng.uniform(0,6.283); w=np.sqrt(rng.random())*rng.uniform(.55,1.15); leaf(J(z+rz*w*np.sin(a)),I(x+rx*w*np.cos(a)),rp if rng.random()<.8 else 'straw',rng.integers(-2,2)*.8)
        for _ in range(int(n/30)): a=rng.uniform(0,6.283); w=np.sqrt(rng.random()); card(x+rx*w*np.cos(a),.02+.10*(1-w),z+rz*w*np.sin(a),C('leaf'),rp,rng.uniform(-1,1.2),0,1)
    for k,x,z,yaw,s_,*_ in [p for p in place if p[0] in('rowan_a','rowan_b')]:
        rp='leafred' if k=='rowan_a' else 'leafgold'
        for _ in range(4): a=rng.uniform(0,6.283); w=rng.uniform(.7,2.3); drift(x+w*np.cos(a),z+.2+w*.7*np.sin(a),rng.uniform(.5,1.1),rng.uniform(.25,.5),rp,int(rng.uniform(90,240)))
        for _ in range(16): a=rng.uniform(0,6.283); w=rng.uniform(.6,2.9); card(x+w*np.cos(a),0,z+.2+w*np.sin(a)*.75,C('apple'),'red',rng.uniform(-.6,.6),0,0)
    for k,x,z,yaw,sx_,*_ in [p for p in place if p[0] in('dry','dry_b','dry_gap','hurdle','barn')]:       # the wind has swept them against the walls
        if rng.random()<.45: drift(x+rng.uniform(-.7,.7),z+.38,rng.uniform(.4,1.0),rng.uniform(.12,.24),rng.choice(['leafred','leafgold']),int(rng.uniform(60,150)))
    for _ in range(int(WX*WZ/46)):       # islands of long grass
        x,z=rng.uniform(X0+2,X0+WX-2),rng.uniform(Z0+2,Z0+WZ-2)
        if gm0[J(z),I(x)] and S[J(z),I(x)]>-4: n=rng.integers(8,26); [card(x+rng.normal(0,.42),0,z+rng.normal(0,.26),C('tall' if rng.random()<.8 else 'thistle'),'stubble' if rng.random()<.35 else 'grass',rng.uniform(-.6,1.0),0,3) for _ in range(n)]
    lf=vn(46,31,2)
    for _ in range(int(WX*WZ*1.6)): y,x=rng.integers(2,H-5),rng.integers(2,W-6); leaf(y,x,rng.choice(['leafred','leafgold','leafgold','straw']),rng.integers(-1,1)) if lf[y,x]>.56 else None
    # ---------------------------------------------------------------- standing grass, stubble, flowers, reeds
    gr=(ramp==RAMP['grass']); near=S>-5; fld=vn(60,5,2)
    def many(n,ok_,fn):
        ys,xs=rng.integers(0,H,n),rng.integers(0,W,n); k=ok_(ys,xs); [fn(X0+(x+.5)/PX,Z0+(y+.5)/PZ,y,x) for y,x in zip(ys[k],xs[k])]
    many(int(WX*WZ*7),lambda y,x:gr[y,x]&near[y,x]&(fld[y,x]>.47),lambda x,z,i,j:card(x,0,z,C('grass'),'grass',lev[i,j]-2.7+rng.uniform(-.3,.8),0,1))
    many(int(WX*WZ*2.2),lambda y,x:gr[y,x]&near[y,x]&((fld[y,x]>.62)|(S[y,x]<.6)),lambda x,z,i,j:card(x,0,z,C('tall'),'grass',lev[i,j]-2.4+rng.uniform(-.4,.8),0,2))
    many(int(WX*WZ*9),lambda y,x:(ramp[y,x]==RAMP['stubble'])&near[y,x],lambda x,z,i,j:card(x,0,np.round(z/.36)*.36,C('stub'),'stubble',rng.uniform(-1.0,.7),0,0))
    many(int(WX*WZ*.7),lambda y,x:gr[y,x]&near[y,x]&(fld[y,x]<.42),lambda x,z,i,j:[card(x+rng.normal(0,.3),0,z+rng.normal(0,.2),C(rng.choice(['flower','heather','thistle'],p=[.6,.3,.1])),'grass' ,0,0,1) for _ in range(3)])
    many(int(WX*WZ*5),lambda y,x:(wd[y,x]>-.7)&(wd[y,x]<.02),lambda x,z,i,j:card(x,0,z,C('reed' if rng.random()<.6 else 'fern'),'grass',rng.uniform(-.8,.6),0,2))
    im=np.zeros((H,W,3),np.uint8); im[...,0]=ramp; im[...,1]=np.clip(lev,0,6.9)*32; im[...,2]=wet; Image.fromarray(im).save(out+'floor.kpng','PNG',optimize=True)
    # ---------------------------------------------------------------- sun and shade
    sun=np.full((H,W),-9.,np.float32)
    for x,z,rx,rz in shade:
        b=sel([x-rx*1.3,z-rz*1.3,x+rx*1.3,z+rz*1.3])
        if b[0].stop>b[0].start and b[1].stop>b[1].start: sun[b]=np.maximum(sun[b],1-np.hypot((X[b]-x)/rx,(Z[b]-z)/rz))
    big,mid=vn(150,81,2),vn(64,82,2)
    for c in courts:
        if 'sun' in c: b=sel([c['rect'][0]-3,c['rect'][1]-3,c['rect'][2]+3,c['rect'][3]+3]); f=nd.gaussian_filter(np.pad(np.ones((max(b[0].stop-b[0].start-120,1),max(b[1].stop-b[1].start-160,1)),np.float32),((60,60),(80,80)))[:sun[b].shape[0],:sun[b].shape[1]],24); q_=(big[b]*.55+mid[b]*.45); th=np.quantile(q_,c['sun']); sun[b]=np.maximum(sun[b],np.where(f>.5,(q_-th)*7,-9))
    fleck=np.maximum(vn(9,71,1)-.5,0)*2.2; lit=~clean(sun+(n3-.5)*.55-fleck*(sun<.75)*.9>.03,3,1); Image.fromarray((lit*255).astype(np.uint8)).save(out+'window.kpng','PNG',optimize=True)
    air=np.zeros((H//2,W//2,4),np.float32); Sh=S[::2,::2]; f=A.get('fog',{}); u=np.clip((f.get('inner',1.)-Sh)/(f.get('inner',1.)+f.get('outer',5.)),0,1); air[...,3]=u*u*(3-2*u)*f.get('amount',.6)
    Image.fromarray((np.clip(air,0,1)*255).astype(np.uint8)).save(out+'air.kpng','PNG',optimize=True)
    # ---------------------------------------------------------------- write the plants
    a=np.array([o for o in OUT if X0+.4<o[0]<X0+WX-.4 and Z0+.4<o[2]<Z0+WZ-.4],float); nx=int(np.ceil(WX/CHUNK)); key=((a[:,2]-Z0)//CHUNK).astype(int)*nx+((a[:,0]-X0)//CHUNK).astype(int); o=np.argsort(key,kind='stable'); a,key=a[o],key[o]
    R=np.zeros(len(a),dtype=[('x','<u2'),('z','<u2'),('y','<u2'),('cell','u1'),('ramp','u1'),('lev','i1'),('cs','u1'),('ph','u1'),('sm','u1')])
    R['x']=np.round((a[:,0]-X0)/WX*65535); R['z']=np.round((a[:,2]-Z0)/WZ*65535); R['y']=np.clip(np.round(a[:,1]/8*65535),0,65535); R['cell']=a[:,3]; R['ramp']=a[:,4]; R['lev']=np.clip(np.round(a[:,5]*16),-127,127); R['cs']=a[:,6]*8+a[:,7]; R['ph']=a[:,8]*255; R['sm']=a[:,10].astype(int)*2+a[:,9]
    open(out+'flora.bin','wb').write(R.tobytes()); ch=[]
    for k in np.unique(key): i=np.searchsorted(key,k); ch.append([round(float(X0+(k%nx)*CHUNK),3),round(float(Z0+(k//nx)*CHUNK),3),int(i),int(np.searchsorted(key,k,'right')-i)])
    print(len(a),'cards',len(ch),'chunks, trees',nt[0]); return dict(day=1.0,flora=ch,palette=A.get('palette','ramps_day'))
