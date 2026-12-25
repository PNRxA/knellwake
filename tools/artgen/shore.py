"""Ground that the sea comes over (areas with "tide" in the game's data): stone that stays dry, sand, and for every place the level at which the water covers it.
tide.kpng, half the size of the floor: R = level from which it is under water (0 always .. 250; 255 never), G = level from which it is deep (255 never), B = distance to stone, for foam.
ground.gdshader does the rest with one number: how high the water stands now."""
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from kit import RAMP,D
from area import PX,PZ,SP,CP,YS,BAY
def build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz):
    rng=np.random.default_rng(33); courts=A.get('courts',[]); WX=W/PX; WZ=H/PZ; F=A.get('features',{})
    def vn(sc,seed,oct=2,ay=1.5):
        r=np.random.default_rng(seed); o=np.zeros((H,W),np.float32); a=1;t=0
        for k in range(oct):
            s=sc/2**k; g=r.random((int(H/s*ay)+5,int(W/s)+5)).astype(np.float32); o+=a*nd.zoom(g,(s/ay,s),order=3 if s>12 else 1,mode='nearest')[int(s/ay):int(s/ay)+H,int(s):int(s)+W]; t+=a; a*=.5
        o/=t; return (o-o.mean())+.5
    up=lambda m:nd.zoom(m,(H/m.shape[0],W/m.shape[1]),order=1)[:H,:W].astype(np.float32)
    I=lambda x:int((x-X0)*PX); J=lambda z:int((z-Z0)*PZ); sel=lambda a:(slice(max(J(a[1]),0),max(J(a[3]),0)),slice(max(I(a[0]),0),max(I(a[2]),0)))
    # ---------------------------------------------------------------- water levels on the 0.1 m grid
    wade=np.full(ok.shape,9.,np.float32); deep=np.full(ok.shape,9.,np.float32)
    for f in geo['flats']:
        m=inpoly(np.array(shape(f['shape']),float),cx,cz)
        for w in f.get('without',[]): m&=~inpoly(np.array(shape(w),float),cx,cz)
        wade[m]=np.minimum(wade[m],max(f['wade'],0)); deep[m]=np.minimum(deep[m],f['deep'])
    wade[~ok]=0; deep[~ok]=0
    # what was a wall-less end of the land is the sea; behind masonry there is stone for a step
    dry=wade>1; dist=(nd.distance_transform_edt(~dry)*q).astype(np.float32); inner=(nd.distance_transform_edt(dry)*q).astype(np.float32)
    n1,n2,n3=vn(120,1,3),vn(34,2,2),vn(11,3,2); far=up(dist); inn=up(inner); wob=(n2-.5)*.55+(n3-.5)*.22; sand=(far-inn+wob*.6)>.02
    never=nd.gaussian_filter(up((wade==0).astype(np.float32)),14)>.5+(n2-.5)*.5        # channels that never fall dry, and the open sea
    wd=up(np.where(wade>1,.25,wade)); hollow=vn(210,5,2,1.9); run_=np.abs(vn(150,6,2,1.1)-.5)*2       # low ground: broad hollows, and runnels that wind through it
    low=np.clip((hollow-.28)/.5,0,1)*.55+np.clip(run_/.16,0,1)*.30+np.clip(1-far/5,0,1)*.25; cov=wd*(.10+.86*np.clip(low,0,1)); pools=(hollow<.30+(n3-.5)*.06)|((run_<.030+(n3-.5)*.02)&(n1<.56)); cov=np.where(pools,.0,np.maximum(cov,.02)); cov=np.where(never,0,cov)
    dp=nd.gaussian_filter(up(np.where(deep>1,1.6,np.where(wade>1,.75,deep))),10)+(n2-.5)*.10; dp=np.where(never&~pools|(up((~ok).astype(np.float32))>.5),np.minimum(dp,.0),dp)
    ti=np.zeros((H,W,3),np.uint8); ti[...,0]=np.where(sand,np.clip(cov*250,0,250),255); ti[...,1]=np.where(dp>1,255,np.clip(dp*250,0,250)); ti[...,2]=np.clip(far*40,0,255)
    # ---------------------------------------------------------------- the floor
    ramp=np.full((H,W),RAMP['sand'],np.uint8); wet=np.zeros((H,W),np.uint8)
    rip=np.sin(Z*PZ/3.3+np.sin(X*1.1+n1*9)*1.6+n2*5); lev=3.5+(n1-.5)*2.6+np.where(rip>.72,.9,np.where(rip<-.72,-.9,0))*(n2>.36); lev=np.floor(lev+.5); wetsand=pools; lev[wetsand]-=1
    for _ in range(int(WX*WZ*.55)):       # shells, worm casts, weed left by the last water
        y,x=rng.integers(4,H-6),rng.integers(4,W-14)
        if not sand[y,x]: continue
        k=rng.random()
        if k<.34: ramp[y,x:x+2]=RAMP['shell']; lev[y,x:x+2]=[5,4]; lev[y+1,x:x+2]=1.5
        elif k<.62: ramp[y:y+2,x:x+3]=RAMP['sand']; lev[y,x:x+3]=5; lev[y+1,x:x+3]=2; lev[y+2,x+1]=1.5
        else:
            px,py=float(x),float(y); a=rng.uniform(-.5,.5)
            for _ in range(rng.integers(6,22)):
                if 1<py<H-3 and 1<px<W-3 and sand[int(py),int(px)]: ramp[int(py),int(px)]=RAMP['weed']; lev[int(py),int(px)]=rng.choice([1.5,3,4]); ramp[int(py)+1,int(px)]=RAMP['weed']; lev[int(py)+1,int(px)]=1
                px+=np.cos(a); py+=np.sin(a)*.6; a+=rng.normal(0,.5)
    # wrack line: weed and foam-dried shells in a band along the foot of the stone
    wr=sand&(np.abs(far-.55-(n1-.5)*1.1)<.10+(n3-.5)*.22)&(n2>.44); ramp[wr]=RAMP['weed']; lev[wr]=np.where(n3>.55,3.6,1.8)[wr]
    # stone: great uneven slabs, black, joints full of water; worn planks on the quay
    fill=np.full((H,W),9.,np.float32); st=~sand; ramp[st]=RAMP['stone']; lev[st]=1.0; r2=np.random.default_rng(9)
    def slabs(b,zs,tone,wr_=(.8,1.9),hr=(.55,.95)):
        z=b[1]
        while z<b[3]:
            h=r2.uniform(*hr); x=b[0]-r2.uniform(0,1)
            while x<b[2]:
                w=r2.uniform(*wr_); y0,y1,x0,x1=J(z)+1,J(z+h)-1,I(x)+1,I(x+w)-1; x+=w
                if r2.random()<.055 and y1-y0>6 and x1-x0>8:       # a stone is gone: a pit where the sea stands
                    s=(slice(y0,y1),slice(x0,x1)); fill[s]=np.where(st[s],np.minimum(fill[s],.0),fill[s]); lev[s][st[s]]=.5; continue
                if y1-y0<6 or x1-x0<8 or y0<2 or x0<2 or y1>H-2 or x1>W-2: continue
                yy_,xx_=np.mgrid[0:y1-y0,0:x1-x0]; hh,ww=y1-y0,x1-x0; o=(np.abs((xx_+.5)/ww*2-1)**7+np.abs((yy_+.5)/hh*2-1)**7+(n3[y0:y1,x0:x1]-.5)*.7)<1; s=(slice(y0,y1),slice(x0,x1)); o&=st[s]
                l=tone+r2.choice([-.8,-.3,0,.4,.9]); lv=np.full((hh,ww),l,np.float32); lv[yy_<2]=l+1.6; lv[(xx_<2)]+=.8; lv[yy_>hh-3]=l-1.; cr=(n2[s]>.62)&(n3[s]>.5); lv[cr]-=.9; wetst=(n1[s]+n2[s]*.4<.70); ramp[s][o]=RAMP['stone']; lev[s][o]=lv[o]; wet[s][o&wetst]=128
                pud=o&(n2[s]<.27)&(n1[s]<.52); fill[s][pud]=np.minimum(fill[s][pud],(.02+np.clip((n2[s]-.10)/.17,0,1)*.9)[pud]); lv2=np.where(yy_%7<1,.4,.9); lev[s][pud]=lv2[pud]
            z+=h
    for p in walk: slabs([p[:,0].min()-1,p[:,1].min()-1,p[:,0].max()+1,p[:,1].max()+1],0,2.3)
    for c in courts:
        if c.get('floor')=='planks':
            b=c['rect']; z=b[1]-.5
            while z<b[3]+.5:
                h=.30; x=b[0]-r2.uniform(0,2)
                while x<b[2]+.5:
                    w=r2.uniform(1.6,3.2); y0,y1,x0,x1=J(z),J(z+h),I(x),I(x+w); x+=w; s=(slice(max(y0,0),y1),slice(max(x0,0),x1)); o=st[s]
                    if not o.size: continue
                    if r2.random()<.085: fill[s]=np.where(o,np.minimum(fill[s],.30),fill[s]); lev[s][o]=.5; ramp[s][o]=RAMP['stone']; continue
                    l=2.9+r2.choice([-.8,0,0,.7]); g_=np.floor(n3[s]*5)%2; lv=l+g_*.6; lv[0]=l+1.3; lv[-1]=.5; lv[:,:1]=.5; ramp[s][o]=RAMP['wood']; lev[s][o]=lv[o]; wet[s][o]=np.where(n2[s]<.42,128,0)[o]
                    for nx in (3,o.shape[1]-4):
                        if o.shape[1]>12 and o.shape[0]>5: lev[s][o.shape[0]//2,nx]=.3
                z+=h
        if c.get('floor')=='chapel':       # what is left of a tiled floor: a drowned labyrinth of pale stone
            a=c['rect']; mx,mz=(a[0]+a[2])/2,(a[1]+a[3])/2; b=sel(a); dx,dz=X[b]-mx,(Z[b]-mz); rad=np.hypot(dx,dz)+(n2[b]-.5)*.12; an=np.arctan2(dz,dx); ringk=np.floor(rad/.62); inr=(rad/.62)%1; gap=np.abs(((an/np.pi*2+ringk*1.37)%4)-2)<.18; o=st[b]&(rad<min(a[2]-a[0],a[3]-a[1])*.47)&(n1[b]*.5+n2[b]*.6+n3[b]*.25<.70); pale=o&(inr>.28)&~gap; seg=((an+np.pi)/(2*np.pi)*np.maximum(np.round(ringk*2*np.pi*.62/.75),3)+ringk*.37)%1<(.03/np.maximum(rad*2*np.pi/np.maximum(np.round(ringk*2*np.pi*.62/.75),3),.2)); fill[b][o]=9.; ramp[b][o]=RAMP['stone']; lev[b][o]=1.2; ramp[b][pale]=RAMP['shell']; lev[b][pale]=np.where(seg,.6,np.where(inr<.40,3.4,np.where(inr>.88,1.4,2.6))-(n2[b]>.6)*.8)[pale]
        if c.get('floor')=='basin':
            for cxx,czz,rr in c['islands']:
                b=sel([cxx-rr-1,czz-rr-1,cxx+rr+1,czz+rr+1]); rad=np.hypot(X[b]-cxx,Z[b]-czz)+(n2[b]-.5)*.25; an=np.arctan2(Z[b]-czz,X[b]-cxx); o=st[b]; ringk=np.floor(rad/.72); inr=(rad/.72)%1; seg=((an+np.pi)/(2*np.pi)*np.maximum(ringk*5,1)+ringk*.4)%1; l=np.where(inr<.10,.6,np.where(inr<.22,3.8,2.6))-(n1[b]>.55)*.6; l=np.where(seg<.045/np.maximum(rad,.4),.6,l); fill[b][o]=9.; ramp[b][o]=RAMP['stone']; lev[b][o]=l[o]; wet[b][o]=128; em=o&(np.abs(rad-1.05)<.09)|(o&(rad<.95)&(np.abs(np.sin(an*4))<.16)); ramp[b][em]=RAMP['shell']; lev[b][em]=3.
    # weed on the edge of the stone, and its foot in shade
    ed=st&(inn<.16+(n3-.5)*.36)&(n2>.47); ramp[ed]=RAMP['weed']; lev[ed]=np.where(n3>.64,3.0,np.where(n3>.45,2.0,1.0))[ed]
    for k in range(1,7): r_=np.roll(st,k,0)&sand; lev[r_]=np.minimum(lev[r_],.6+k*.35); ramp[r_]=np.where(k<5,RAMP['stone'],ramp)[r_]
    pd=st&(fill<2); ti[...,0]=np.where(pd,np.clip(fill*250,0,246),ti[...,0]); ti[...,1]=np.where(pd,254,ti[...,1])       # 254: only a puddle, nobody wades there
    im=np.zeros((H,W,3),np.uint8); im[...,0]=ramp; im[...,1]=np.clip(lev,0,6.9)*32; im[...,2]=wet; Image.fromarray(im).save(out+'floor.kpng','PNG',optimize=True); Image.fromarray(ti[::2,::2]).save(out+'tide.kpng','PNG',optimize=True)
    Image.fromarray(np.full((8,8),255,np.uint8)).save(out+'window.kpng','PNG')
    air=np.zeros((H//4,W//4,4),np.float32); Sh=S[::4,::4][:H//4,:W//4]; f=A.get('fog',{}); u=np.clip((f.get('inner',1.)-Sh)/(f.get('inner',1.)+f.get('outer',6.)),0,1); air[...,3]=np.clip(u*u*(3-2*u)*f.get('amount',.7)+(n1[::4,::4][:H//4,:W//4]-.5)*f.get('patches',.5),0,1); Image.fromarray((air*255).astype(np.uint8)).save(out+'air.kpng','PNG',optimize=True)
    # ---------------------------------------------------------------- edges and things
    def court(x,z):
        for c in courts:
            a=c['rect']
            if a[0]-.6<=x<=a[2]+.6 and a[1]-.6<=z<=a[3]+.6: return c
        return {}
    for e,(a,b,n) in enumerate(runs):
        c=(a+b)/2; cc=court(*(c-n*.5)); L=np.hypot(*(b-a)); k=max(1,int(round(L/BAY))); yaw=round(float(np.degrees(np.arctan2(-(b-a)[1],(b-a)[0]))),2); r=np.random.default_rng(e+3); key='north' if n[1]<-.8 else 'south' if n[1]>.8 else 'side'; stl=cc.get(key,A.get(key,'water'))
        if stl=='water':          # the flats end in the open sea: a broken line of groynes well outside
            for i in range(0,k,1):
                if r.random()<.62: p=a+(b-a)*(i+.5)/k+n*.55; put('groyne' if r.random()<.5 else 'groyne_b',p[0],p[1],yaw if key!='side' else 90,L/k/BAY)
        elif stl=='ruin':
            for i in range(k):
                p=a+(b-a)*(i+.5)/k+n*.24
                if key=='north': put('bay_ivy' if r.random()<.3 else 'bay',p[0],p[1]-.2,0,L/k/BAY,1,1,3.0) if (i+e)%5 in(1,2) and L>8 else put('ruin' if r.random()<.5 else 'ruin_b',p[0],p[1],0,L/k/BAY,1,1,1.6)
                elif key=='south': put('parapet_b',p[0],p[1],0,L/k/BAY)
                elif abs(n[0])>.8: put('sidewall' if r.random()<.5 else 'sidewall_b',p[0],p[1],0,1,1,L/k/BAY)
                else: put('ruin_b',p[0],p[1],yaw,L/k/BAY,.8,1,1.6)
        elif stl=='parapet':
            for i in range(k): p=a+(b-a)*(i+.5)/k+n*.26; put('parapet_b' if r.random()<.5 else 'parapet',p[0],p[1],yaw,L/k/BAY)
        elif stl=='quay':
            for i in range(k): p=a+(b-a)*(i+.5)/k+n*.2; put('quay_edge' if r.random()<.6 else 'quay_edge_b',p[0],p[1],yaw if key!='side' else 90,L/k/BAY)
    # a kerb along the south side of every causeway inside the flats, where stone meets sand
    lab=nd.binary_erosion(dry,iterations=1); south=dry&~np.roll(dry,-1,0); ys,xs=np.nonzero(south&ok); row={}
    for y,x in zip(ys,xs): row.setdefault(y,[]).append(x)
    for y,xx_ in row.items():
        xx_=np.array(sorted(xx_)); cut=np.split(xx_,np.nonzero(np.diff(xx_)>1)[0]+1)
        for s in cut:
            L=len(s)*q
            if L<1.6: continue
            k=max(1,int(round(L/BAY))); z=Z0+(y+1)*q
            for i in range(k): put('quay_edge' if rng.random()<.6 else 'quay_edge_b',X0+s[0]*q+L*(i+.5)/k,z-.10,0,L/k/BAY)
    for b in geo.get('block',[]):
        if 'wall' in b: x0,z0,x1,z1,t=b['wall']; L=np.hypot(x1-x0,z1-z0); k=max(1,int(round(L/BAY))); yaw=round(float(np.degrees(np.arctan2(-(z1-z0),x1-x0))),1); [put('groyne' if i%2 else 'groyne_b',x0+(x1-x0)*(i+.5)/k,z0+(z1-z0)*(i+.5)/k,yaw,L/k/BAY,1.05) for i in range(k)]
    HIGH=dict(chapel_pillar=2.9,tide_bell=1.9,lamp_post=0,eel_rack=1.4,boat_wreck=1.2)
    for p in geo.get('props',[])+[dict(mesh=v[0],at=v[1:3],yaw=v[3] if len(v)>3 else 0,scale=v[4] if len(v)>4 else 1) for v in A.get('props',[])]:
        k,(x,z),yaw,s=p['mesh'],p['at'],p.get('yaw',0),p.get('scale',1); put(k,x,z,yaw,s,s,s,HIGH.get(k,0))
        if k=='beacon': lights.append(dict(p=[round(x+.1,2),4.4,round(z+.2,2)],r=5.6,s=2.2,k=1,cast=0,flick=1))
        if k=='lamp_post': a=np.radians(yaw); lx,lz=x+.52*np.cos(a),z-.52*np.sin(a); lights.append(dict(p=[round(lx,2),1.7,round(lz+.1,2)],r=4.4,s=2.6,k=1,cast=1,flick=1,flame=None))
    rafts=[]
    for f in geo.get('rafts',[]): p=np.array(shape(f['shape']),float); lo,hi=p.min(0),p.max(0); rafts.append([*(float(v) for v in (lo+hi)/2),float(hi[0]-lo[0]),float(hi[1]-lo[1]),f['floats']])
    print('tide map, sand',round(float(sand.mean()),2)); return dict(day=1.0,dawn=1.0,palette=A.get('palette','ramps_dawn'),tide=True,rafts=rafts)
