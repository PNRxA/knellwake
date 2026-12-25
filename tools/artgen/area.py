"""Area builder: godot/data/<name>.json (the ground, walls, gates and things the game walks around; metres, x right, z down the screen) and
godot/assets/areas/<name>.json (what only the eye sees: floors, wall styles, windows, candles, puddles) ->
godot/assets/gen/area/<name>/: floor.kpng (R ramp, G level*32, B wetness), window.kpng (where the moon reaches the floor), air.kpng (RGB light shafts summed from
heights 0, 1.2, 2.4 m; A fog), area.json (module and prop transforms, lights, wicks, spawns). Format of the input: docs/STYLE.md, "Area description"."""
import os,sys,json,zlib
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from kit import RAMP,HERE,D
PX=46.; SP=.64; CP=.768375; YS=1.2; PZ=PX*SP; BAY=2.25
def finish(v,extra):
    """area.json: everything the client needs besides the pictures"""
    A,geo,name,out,X0,Z0,WX,WZ,W,H,MOON,place,lights,wicks,walk,runs=(v[k] for k in 'A geo name out X0 Z0 WX WZ W H MOON place lights wicks walk runs'.split())
    desc=dict(name=name,title=A.get('title',name),rect=[float(X0),float(Z0),WX,WZ],moon=MOON,look=A.get('look',{}),weather=A.get('weather',{}),place=place,lights=lights,wicks=wicks,walk=[p.tolist() for p in walk],props=[[p['mesh'],*p['at'],p.get('yaw',0),p.get('scale',1)] for p in geo.get('props',[])],gates=[g['wall'] for g in geo.get('gates',[])],walls=[[*map(lambda v:round(float(v),3),(*a,*b))] for a,b,_ in runs],spawns=A.get('spawns',geo.get('spawns',[])),**extra)
    json.dump(desc,open(out+'area.json','w')); print(name,W,'x',H,'px',len(place),'modules',len(lights),'lights',len(wicks),'wicks',{f:os.path.getsize(out+f)//1024 for f in os.listdir(out)})
def build(path):
    A=json.load(open(path)); name=os.path.splitext(os.path.basename(path))[0]; out=D+f'area/{name}/'; os.makedirs(out,exist_ok=True)
    geo=A.get('geometry',{})
    if isinstance(geo,str): geo=json.load(open(os.path.join(os.path.dirname(path),geo)))
    if not geo or 'walk' not in geo: geo={**json.load(open(HERE+f'../../godot/data/{name}.json')),**geo}
    shape=lambda p:p if isinstance(p,list) else p['poly'] if 'poly' in p else [[p['circle'][0]+p['circle'][2]*np.sin(a),p['circle'][1]-p['circle'][2]*np.cos(a)] for a in np.linspace(0,2*np.pi,24,endpoint=False)]
    walk=[np.array(shape(p),float) for p in geo['walk']]; courts=A.get('courts',[]); MOON=A.get('moon',[-.42,.78,-.46]); rng=np.random.default_rng(zlib.crc32(name.encode()))
    allp=np.concatenate(walk); m=A.get('margin',[7.5,8.,7.5,6.]); X0=np.floor(allp[:,0].min()-m[0]); Z0=np.floor(allp[:,1].min()-m[1]); X1=allp[:,0].max()+m[2]; Z1=allp[:,1].max()+m[3]
    W=int(np.ceil((X1-X0)*PX/2)*2); H=int(np.ceil((Z1-Z0)*PZ/2)*2); WX=W/PX; WZ=H/PZ; assert W<=16384 and H<=16384; wide=bool(A.get('ground'))      # open maps: the game paints the ground, no picture is made
    yy,xx=np.mgrid[0:1 if wide else H,0:1 if wide else W].astype(np.float32); X=X0+(xx+.5)/PX; Z=Z0+(yy+.5)/PZ
    # --- walkable ground as a mask of 0.1 m cells, and the distance to its edge (positive inside)
    q=.1; gx=int(WX/q)+1; gz=int(WZ/q)+1; cz,cx=np.mgrid[0:gz,0:gx]; cx=X0+(cx+.5)*q; cz=Z0+(cz+.5)*q
    def inpoly(p,x,z):
        r=np.zeros(np.shape(x),bool); n=len(p)
        for i in range(n):
            (ax,az),(bx,bz)=p[i],p[(i+1)%n]
            if az!=bz: r^=((az>z)!=(bz>z))&(x<(bx-ax)*(z-az)/(bz-az)+ax)
        return r
    ok=np.zeros((gz,gx),bool)
    for p in walk: ok|=inpoly(p,cx,cz)
    for b in geo.get('block',[]):
        if wide and 'poly' in b: ok&=~inpoly(np.array(b['poly'],float),cx,cz)
    sd=(nd.distance_transform_edt(ok)-nd.distance_transform_edt(~ok))*q
    def at(f,x,z): return f[np.clip(((np.asarray(z)-Z0)/q).astype(int),0,gz-1),np.clip(((np.asarray(x)-X0)/q).astype(int),0,gx-1)]
    S=None if wide else nd.zoom(sd,(H/gz,W/gx),order=1)[:H,:W].astype(np.float32)
    def court(x,z):
        for c in courts:
            a=c['rect']
            if a[0]-.6<=x<=a[2]+.6 and a[1]-.6<=z<=a[3]+.6: return c
        return {}
    # --- edges of the walkable ground -> wall modules
    place=[];lights=[];wicks=[]
    def put(k,x,z,yaw=0,sx=1,sy=1,sz=1,occl=0): place.append([k,round(float(x),3),round(float(z),3),yaw,round(float(sx),4),round(float(sy),4),round(float(sz),4),occl])
    def cluster(x,z,n,spread,raised=0,line=False,r=None):
        for i in range(n):
            a=2*np.pi*i/n+rng.random(); d=spread*(.45+.55*rng.random()); v=int(rng.integers(3)); px=x+np.cos(a)*d*1.3; pz=z+np.sin(a)*d*.75
            if line: px=x-.13*n+.27*i; pz=z+.05*(i%2)
            wicks.append([round(px,3),raised,round(pz,3),v,round(float(rng.random()),2)])
        lights.append(dict(p=[round(x,3),.55+raised,round(z+.25,3)],r=r or round(.95+.11*n,2),s=2.5,k=1,cast=0,flick=1))
    runs=[]
    for p in walk:
        area=sum(p[i][0]*p[(i+1)%len(p)][1]-p[(i+1)%len(p)][0]*p[i][1] for i in range(len(p)))
        for i in range(len(p)):
            a,b=p[i],p[(i+1)%len(p)]; L=np.hypot(*(b-a)); t=(b-a)/L; n=np.array([t[1],-t[0]])*(1 if area>0 else -1); k=max(2,int(L/.1)); u=(np.arange(k)+.5)/k; pts=a+u[:,None]*(b-a); free=at(sd,pts[:,0]+n[0]*.25,pts[:,1]+n[1]*.25)<0
            s=None
            for j in range(k+1):
                f=j<k and free[j]
                if f and s is None: s=j
                if not f and s is not None:
                    if (j-s)*L/k>.35: runs.append((a+(b-a)*s/k,a+(b-a)*j/k,n))
                    s=None
    if geo.get('tide'):      # the sea comes and goes over it
        import shore; extra=shore.build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz); return finish(locals(),extra)
    if A.get('land'):        # open country has its own edges, floor and plants
        import land; extra=land.build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz); return finish(locals(),extra)
    def bays(L): return max(1,int(round(L/BAY)))
    posts=set()
    for a,b,n in ([] if wide else runs):
        c=(a+b)/2; L=np.hypot(*(b-a)); cc=court(*(c-n*.5)); r=np.random.default_rng(int(abs(a[0]*13+a[1]*7+b[0]))+5)
        if n[1]<-.8:      # north
            xa,xb=sorted((a[0],b[0])); z=c[1]; far=at(sd,np.linspace(xa+.2,xb-.2,9),np.full(9,z-3.0)).max()>0 or at(sd,np.linspace(xa+.2,xb-.2,9),np.full(9,z-1.6)).max()>0
            st=cc.get('north','arcade'); st='ruin' if far and st!='parapet' else st; k=bays(xb-xa); w=(xb-xa)/k; brk=int(r.integers(1,k-2)) if k>=6 else -9
            for i in range(k):
                x=xa+w*(i+.5); s=w/BAY
                if st=='arcade':
                    v='bay_l' if i==brk else 'bay_r' if i==brk+1 else 'bay_ivy' if r.random()<.2 else 'bay'; put(v,x,z-.42,0,s,1,1,3.0); put('rear_skulls' if r.random()<.25 else 'rear',x,z-2.3,0,s)
                elif st=='glass': put('glass',x,z-.25,0,s,1,1,4.4) if (i%2==(k//2)%2 or k<3) else put('bay' if i!=brk else 'bay_ivy',x,z-.42,0,s,1,1,3.0); put('rear',x,z-2.3,0,s)
                elif st=='ossuary': put('ossuary' if i%2 else 'ossuary_b',x,z-.25,0,s,1,1,2.7)
                elif st=='ruin': put('ruin' if r.random()<.5 else 'ruin_b',x,z-.22,0,s,1 if not far else .8,1,1.6)
                if st=='glass' and (i%2==(k//2)%2 or k<3): lights.append(dict(p=[round(x,2),1.0,round(z+.9,2)],r=2.7,s=2.2,k=5,cast=1,flick=0))
                if st in('arcade','glass','ossuary') and i and (i+int(a[0]))%2==0 and not(st=='glass'): cluster(xa+w*i,z+.05,int(r.integers(4,7)),.34)
            if st in('arcade','glass'): put('pier_end',xb,z-.42)
        elif n[1]>.8:     # south
            xa,xb=sorted((a[0],b[0])); z=c[1]; st=cc.get('south','railing'); k=bays(xb-xa); w=(xb-xa)/k
            for i in range(k):
                kind='railing' if st=='railing' else ('parapet_b' if r.random()<.25 else 'parapet'); put(kind,xa+w*(i+.5),z+.28,0,w/BAY,1,1,0)
            put('post',xb,z+.28)
        elif abs(n[0])>.8:
            za,zb=sorted((a[1],b[1])); x=c[0]+np.sign(n[0])*.28; k=bays(zb-za); w=(zb-za)/k
            for i in range(k): put('sidewall' if r.random()<.6 else 'sidewall_b',x,za+w*(i+.5),0,1,1,w/BAY)
            put('post',x,zb)
            for i in range(1,k):
                if (i+int(x))%2==0: cluster(x-np.sign(n[0])*.62,za+w*i+.2,int(r.integers(3,6)),.26)
        else:             # slanted: a low wall that follows the edge
            k=bays(L); yaw=float(np.degrees(np.arctan2(-(b-a)[1],(b-a)[0])))
            for i in range(k): p=a+(b-a)*(i+.5)/k+n*.25; put('parapet',p[0],p[1],round(yaw,2),L/k/BAY)
    # --- walls within the ground, gate piers, things that stand in the way: from the game's own data
    for b in geo.get('block',[]):
        if 'wall' not in b: continue
        x0,z0,x1,z1,t=b['wall']; L=np.hypot(x1-x0,z1-z0); k=bays(L); yaw=float(np.degrees(np.arctan2(-(z1-z0),x1-x0)))
        for i in range(k):
            u=(i+.5)/k; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u
            if abs(x1-x0)<.1: put('sidewall_b' if i%2 else 'sidewall',x,z,0,t/.5,1,L/k/BAY)
            else: put('ruin_b' if i%2 else 'ruin',x,z,round(yaw,2),L/k/BAY,.8,1,1.3)
    for g in geo.get('gates',[]):
        x0,z0,x1,z1,_=g['wall']
        if abs(x1-x0)>.1: put('pylon',min(x0,x1)-.1,z0,0,1,1,1,3.6); put('pylon',max(x0,x1)+.1,z0,0,1,1,1,3.6)
        else: put('post',x0,min(z0,z1)-.1,0,1.3,1.3,1.3); put('post',x0,max(z0,z1)+.1,0,1.3,1.3,1.3)
    HIGH={'pylon':3.6,'tree':4,'tree_b':4,'greatbell':2,'statue_a':3,'statue_b':3,'well':2,'column':1.5}
    for p in geo.get('props',[]):
        k=p['mesh']; (x,z),yaw,s=p['at'],p.get('yaw',0),p.get('scale',1)
        put(k,x,z,yaw,s,s,s,HIGH.get(k,0))
        if k=='lantern': lights.append(dict(p=[round(x+(-.42 if yaw else .42),3),1.25,round(z+.1,3)],r=2.4,s=2.5,k=1,cast=1,flick=1))
        if k=='brazier': lights.append(dict(p=[x,1.1,z+.1],r=3.0,s=3.1,k=1,cast=1,flick=1,flame=[x,1.08,z]))
    # --- authored things
    for p in A.get('props',[]): k,x,z=p[:3]; yaw=p[3] if len(p)>3 else 0; s=p[4] if len(p)>4 else 1; put(k,x,z,yaw,s,s,s,p[5] if len(p)>5 else {'pylon':3.6,'tree':4,'tree_b':4,'greatbell':2,'statue_a':3,'statue_b':3,'well':2}.get(k,0))
    for l in A.get('lights',[]):
        if 'candles' in l: c=l['candles']; cluster(c[0],c[1],int(c[2]),c[3] if len(c)>3 else .35,c[4] if len(c)>4 else 0,l.get('line',False))
        elif 'lantern' in l:
            x,z,s=l['lantern']; put('lantern',x,z,0 if s>0 else 180); lights.append(dict(p=[round(x+.42*s,3),1.25,round(z+.1,3)],r=2.4,s=2.5,k=1,cast=1,flick=1))
        elif 'brazier' in l: x,z=l['brazier']; put('brazier',x,z); lights.append(dict(p=[x,1.1,z+.1],r=l.get('r',3.0),s=3.1,k=1,cast=1,flick=1,flame=[x,1.08,z]))
        else: lights.append({**dict(k=1,cast=0,flick=0),**l})
    if wide: import openland; return finish(locals(),openland.build(A,geo,name,walk,at,sd,X0,Z0,WX,WZ,place,lights,put,cluster))
    # --- floor
    def vn(sc,seed,oct=2):
        r=np.random.default_rng(seed); o=np.zeros((H,W),np.float32); a=1;t=0
        for k in range(oct):
            s=sc/2**k; g=r.random((int(H/s*1.5)+5,int(W/s)+5)).astype(np.float32); o+=a*nd.zoom(g,(s/1.5,s),order=3 if sc/2**k>12 else 1,mode='nearest')[int(s/1.5):int(s/1.5)+H,int(s):int(s)+W]; t+=a; a*=.5
        o/=t; return (o-o.mean())*1.0+.5
    def clean(m,k=3,n=2):
        for _ in range(n): m=nd.uniform_filter(m.astype(np.float32),k)>.5
        return m
    n1=vn(80,1,3);n2=vn(26,2,2);n3=vn(11,3,2);moss_=vn(46,9,2); ramp=np.full((H,W),RAMP['earth'],np.uint8); lev=np.full((H,W),.6,np.float32); wet=np.zeros((H,W),np.uint8)
    # ground beyond the walls: earth and rough grass, sinking into the dark with distance
    g=clean(n1*.6+n2*.4>.50); lev+=n3*1.2; ramp[g]=RAMP['moss']; lev[g]=np.where(np.roll(g,1,0),1.0,2.2)[g]+(n3[g]-.5)*1.2; lev-=np.clip((-S-2.5)/3.5,0,1)*2.0
    def rrect(x0,z0,x1,z1,rr=.07,j=.05):
        x0,z0,x1,z1=[(a-b)*c for a,b,c in ((x0,X0,PX),(z0,Z0,PZ),(x1,X0,PX),(z1,Z0,PZ))]; r=rr*PX; s=(slice(max(int(z0),0),max(min(int(z1)+1,H),0)),slice(max(int(x0),0),max(min(int(x1)+1,W),0)))
        if s[0].stop<=s[0].start or s[1].stop<=s[1].start: return None
        qx=np.abs(xx[s]+.5-(x0+x1)/2)-(x1-x0)/2+r; qz=np.abs(yy[s]+.5-(z0+z1)/2)-(z1-z0)/2+r*.64; return s,np.hypot(np.maximum(qx,0),np.maximum(qz,0)/.64)<=r+(n3[s]-.5)*j*PX
    def slabstone(sm,l0,seed,mo=0.,rim=1.,kind='stone'):
        if sm is None or sm[1].sum()<30: return
        b,M=sm; r=np.random.default_rng(seed); g=nd.gaussian_filter(r.random(M.shape),(2.2,5.0)); g=(g-g.mean())/(g.std()+1e-6); q=np.full(M.shape,l0); q[g>1.05]+=.8; q[g<-1.0]-=.8
        P=np.pad(M,1); tl=M&~(P[:-2,1:-1]&P[1:-1,:-2]); br=M&~(P[2:,1:-1]&P[1:-1,2:]); q[tl]=l0+1.35*rim; q[br]=l0-1.2*rim; lev[b][M]=q[M]; ramp[b][M]=RAMP[kind]; wet[b][M]=128
        if mo>0: mm=M&(moss_[b]+.15*(~nd.binary_erosion(M,iterations=3))>.78-mo*.3); ramp[b][mm]=RAMP['moss']; lev[b][mm]=np.where(np.roll(mm,1,0),l0,l0+.9)[mm]; wet[b][mm]=0
    def crack(sm,x,y,dx,n,seed):
        if sm is None: return
        b,M=sm; oy,ox=b[0].start,b[1].start; r=np.random.default_rng(seed)
        for _ in range(n):
            if not(oy<=y<b[0].stop-1 and ox<=x<b[1].stop-2) or not M[y-oy,x-ox]: break
            lev[y,x]=.2
            if M[y-oy,x+1-ox]: lev[y,x+1]=min(lev[y,x+1]+.9,5)
            y+=1; x+=int(np.sign(dx))*(r.random()<abs(dx))+int(r.integers(-1,2))*(r.random()<.35)
    def I(x): return int((x-X0)*PX)
    def J(z): return int((z-Z0)*PZ)
    def style(x,z): return court(x,z).get('floor','slab')
    r0=np.random.default_rng(12); k=0
    for kind in ('slab','cobble','garden','ledger'):
        z=Z0
        while z<Z0+WZ:
            h=r0.choice([.66,.78,.92]) if kind!='cobble' else r0.choice([.30,.36]); x=X0-r0.uniform(0,1.2)
            while x<X0+WX:
                w=r0.choice([.72,.95,1.2,1.5]) if kind!='cobble' else r0.choice([.34,.42,.55]); k+=1; mx,mz=x+w/2,z+h/2
                d=float(at(sd,mx,mz)); st=style(mx,mz); north=float(at(sd,mx,mz+2.2))>0
                if d>(-.75 if not north else -2.9)-.4*r0.random() and st==kind:
                    if kind in('slab','ledger'):
                        if r0.random()>.035:
                            s=rrect(x+.025,z+.03,x+w-.02,z+h-.03); slabstone(s,r0.choice([2.1,2.5,2.5,2.9,3.3]),k,.5 if r0.random()<.4 else .12)
                            if r0.random()<.24: crack(s,I(x+w*r0.uniform(.25,.75)),J(z+.05),r0.uniform(-.7,.7),60,k)
                    elif kind=='cobble':
                        if r0.random()>.10: slabstone(rrect(x+.015,z+.02,x+w-.015,z+h-.02,.11,.03),r0.choice([1.7,2.1,2.5,3.0]),k,.35 if r0.random()<.5 else 0,.9)
                    elif kind=='garden':
                        c=court(mx,mz)['rect']; ax,az=(c[0]+c[2])/2,(c[1]+c[3])/2; path=abs(mx-ax)<1.35 or abs(mz-az)<1.1 or np.hypot(mx-ax,(mz-az)*1.0)<2.9 or d<1.7
                        if path and r0.random()>.05: slabstone(rrect(x+.03,z+.03,x+w-.03,z+h-.03),r0.choice([2.3,2.7,3.1]),k,.45 if r0.random()<.4 else .1)
                x+=w
            z+=h
    # features
    def cutter(M,b):
        def cut(q,l=.7): q=q&M; L=lev[b]; L[q]=l; lt=np.roll(q,1,0)&~q&M; L[lt]=np.maximum(L[lt],4.5)
        return cut
    def ledger(cx_,cz_,w,h,seed):
        s=rrect(cx_-w/2,cz_-h/2,cx_+w/2,cz_+h/2,.05,.03)
        if s is None: return
        slabstone(s,3.3,seed,.1); b,M=s; cut=cutter(M,b); x,z=X[b],Z[b]; d=np.maximum(np.abs(x-cx_)-w/2,np.abs(z-cz_)-h/2); cut(np.abs(d+.10)<.012,.8); a=np.abs(x-cx_);q=z-cz_
        if seed%3==0: cut(((a<.035)&(np.abs(q)<h*.33))|((np.abs(q+h*.12)<.045)&(a<w*.24))|(np.abs(np.hypot(a,q+h*.12)-.17)<.022),.8)
        elif seed%3==1: cut((np.abs(np.hypot(a/.8,q+h*.18)-.20)<.022)|((a<.10)&(np.abs(q-h*.12)<.02))|((a<.16)&(np.abs(q-h*.20)<.02))|((np.abs(a-.075)<.03)&(np.abs(q+h*.19)<.035)),.8)      # a face and two lines
        else: cut(((a<.03)&(q>-h*.36)&(q<h*.30))|((np.abs(np.hypot(a,q-h*.30+.12)-.12)<.022))|((np.abs(q+h*.22)<.03)&(a<.14)),.8)      # a bell rope
        crack(s,I(cx_-w*.2),J(cz_-h/2+.05),.45,90,seed)
    def rose(cx_,cz_,R0):
        b=(slice(max(J(cz_-R0)-2,0),J(cz_+R0)+3),slice(max(I(cx_-R0)-2,0),I(cx_+R0)+3)); dx=(X[b]-cx_)/R0*2.15;dz=(Z[b]-cz_)/R0*2.15;rad=np.hypot(dx,dz);ang=np.arctan2(dz,dx); disc=rad<2.15; slabstone((b,disc),3.1,950,0,1); cut=cutter(disc,b); t=.62/PX*2.15/R0; N=8 if R0<3 else 12
        for k in range(N): q_=ang-(k+.5)*2*np.pi/N; q_=(q_+np.pi)%(2*np.pi)-np.pi; cut((np.abs(q_*rad)<t*1.3)&(rad>1.92))
        for r_ in (1.92,1.80,.52,.44): cut(np.abs(rad-r_)<t*1.15)
        a1=(ang+np.pi/N)%(2*np.pi/N)-np.pi/N; px_,pz_=rad*np.cos(a1),rad*np.sin(a1); f=8/N; tip=(1.66-px_); hw=np.where(px_<1.15,.10+.26*f*(px_-.52)/.63,(.10+.26*f)*np.sqrt(np.clip(tip/.51,0,1)))
        cut((np.abs(np.abs(pz_)-hw)<t*1.5)&(px_>.56)&(px_<1.66)); cut(np.abs(np.hypot(px_-1.12,pz_)-.17*f)<t*1.2); a2=ang%(2*np.pi/N)-np.pi/N; cut(np.abs(np.hypot(rad*np.cos(a2)-1.55,rad*np.sin(a2))-.13*f)<t*1.2)
        ins=(np.abs(pz_)<hw-.05)&(px_>.6)&(px_<1.6)&(np.hypot(px_-1.12,pz_)>.20*f)&disc; L=lev[b]; L[ins]=np.minimum(L[ins],2.2); crack((b,disc),I(cx_-R0*.42),J(cz_-R0*.79),.6,int(90*R0/2),77); crack((b,disc),I(cx_+R0*.5),J(cz_-R0*.3),-.3,int(70*R0/2),78)
    F=A.get('features',{})
    for i,l in enumerate(F.get('ledgers',[])): ledger(*l[:2],*(l[2:4] if len(l)>3 else (1.05,1.9)),900+i)
    for r_ in F.get('roses',[]): rose(*r_)
    # edges go under earth, grass in the joints; gardens are turf between their paths
    inside=S>-3.2; e=clean((n2*.6+n3*.4+np.clip((1.3-S)/3.6,0,1)*.42)>.90,5,2)&inside; ramp[e]=RAMP['earth']; lev[e]=np.where(n2>.55,2.2,1.4)[e]; wet[e]=0
    g=clean((moss_*.55+n3*.45+np.clip((2.0-S)/3.5,0,1)*.26)>.80,3,2)&inside; ramp[g]=RAMP['moss']; lev[g]=np.where(np.roll(g,1,0),1.8,3.0)[g]; wet[g]=0
    for c in courts:
        if c.get('floor')=='garden':
            a=c['rect']; b=(slice(J(a[1]-1),J(a[3]+1)),slice(I(a[0]-1),I(a[2]+1))); s=((ramp[b]==RAMP['earth'])|(ramp[b]==RAMP['moss'])&(wet[b]==0))&(S[b]>-.5-1.5*n2[b]); t_=clean(n2[b]+.35*n3[b]>.64,3,2); ramp[b][s]=RAMP['moss']; lev[b][s]=(np.where(t_,3.0,2.2)+np.where(t_&~np.roll(t_,1,0),1.1,0)+(n3[b]>.72)*.8)[s]
    for _ in range(int(WX*WZ*3.6)):
        y,x=rng.integers(6,H-5),rng.integers(4,W-8)
        if (lev[y,x]<1. or ramp[y,x]==RAMP['moss']) and S[y,x]>-3.5:
            for i,hh in enumerate(rng.integers(2,6,3)):
                for s in range(hh): u=(y-s,x+i*2+(s>2)); lev[u]=1.6+s*.7; ramp[u]=RAMP['moss']; wet[u]=0
    # standing water lies in the hollows
    wd=np.full((H,W),-9.,np.float32)
    P=list(F.get('puddles',[]))
    for _ in range(int(ok.sum()*q*q*A.get('wetness',.05))):
        i=rng.integers(ok.sum()); z_,x_=np.argwhere(ok)[i]*q; P.append([X0+x_,Z0+z_,rng.uniform(.7,1.7),rng.uniform(.35,.65)])
    for a,b_,rx,rz in P: s=(slice(max(J(b_-rz*2.2),0),max(J(b_+rz*2.2),1)),slice(max(I(a-rx*2.2),0),max(I(a+rx*2.2),1))); wd[s]=np.maximum(wd[s],1-np.hypot((X[s]-a)/rx,(Z[s]-b_)/rz))
    wd+=(n2-.5)*1.1+(n3-.5)*.35; wa=clean(wd>.18,5,3)&(S>-.3); ramp[wa]=RAMP['water']; lev[wa]=1.6; wet[wa]=255; ed=wa&~nd.binary_erosion(wa); lev[ed&~np.roll(wa,1,0)]=.4; lev[ed&~np.roll(wa,-1,0)]=3.6
    yx=np.argwhere(wa)
    for _ in range(int(len(yx)/2600)):
        y,x=yx[rng.integers(len(yx))]; r=rng.integers(3,9)
        if 8<y<H-8 and 12<x<W-12 and wa[y-3:y+4,x-6:x+7].all(): b=(slice(y-7,y+8),slice(x-10,x+11)); q_=np.abs(np.hypot(xx[b]-x,(yy[b]-y)/.64)-r)<.6; lev[b][q_&wa[b]]=3.4
    im=np.zeros((H,W,3),np.uint8); im[...,0]=ramp; im[...,1]=np.clip(lev,0,6.9)*32; im[...,2]=wet; Image.fromarray(im).save(out+'floor.kpng','PNG',optimize=True)
    # --- moonlight: lancets with tracery, laid along the floor by the slant of the light
    sx=MOON[0]/MOON[2]; go=np.zeros((H,W),bool)
    def lancet(x0,z0,w,h):
        b=(slice(max(J(z0),0),max(J(z0+h)+1,0)),slice(max(I(x0-w),0),max(I(x0+w+h*sx),0))); v=(Z[b]-z0)/h; u=(X[b]-x0-(Z[b]-z0)*sx)/(w/2); a=np.abs(u); sp=.58; top=np.where(v<sp,1.,np.sqrt(np.clip(1-(np.maximum(v-sp,0)/(1-sp))**1.55,0,1))); q=(a<top)&(v>0)&(v<1)
        mu=np.abs(u)<.055*2/w; bars=np.abs((v*5.5)%1-.5)>.465; hd=np.hypot(u,(v-.70)/(.5*w/h)); ring=np.abs(hd-.42)<.07; q&=~(mu&(v<.60)); q&=~ring; q&=~(bars&(v<.58)); q&=~((np.abs(a-np.clip((v-.45)/.16,0,1)*.5)<.05)&(v>.48)&(v<.62)); go[b]|=q
    for w in A.get('windows',[]):
        n=w.get('n',3); ww=w.get('w',1.36); h=w.get('h',4.5)
        for i in range(n): lancet(w['x']+(i-(n-1)/2)*ww*1.19,w['z'],ww,h*(1.1 if n%2 and i==n//2 else .92))
    go&=~(n3>.80); go=clean(go,3,1); Image.fromarray((go*255).astype(np.uint8)).save(out+'window.kpng','PNG',optimize=True)
    # --- air: shafts (what the resolve pass used to march 16 steps for) and fog
    G=go.astype(np.float32); G=nd.uniform_filter(G,2)[::2,::2]; hh,ww=G.shape; air=np.zeros((hh,ww,4),np.float32); dy=.30*SP/YS; mvx=-MOON[0]/MOON[1]; mvz=CP*YS/SP-MOON[2]/MOON[1]
    for c,y0 in enumerate((0.,1.2,2.4)):
        for i in range(1,17):
            y=y0+i*dy; w=np.clip((5.2-y)/4.6,0,1); w=w*w*(3-2*w); a=int(round(y*mvx*PX/2)); b=int(round(y*mvz*PZ/2)); s=np.zeros_like(G); s[:hh-b,:ww-a]=G[b:,a:]; air[...,c]+=s*w/16
    Sh=S[::2,::2]; f=A.get('fog',{}); lo,hi=f.get('inner',3.2),f.get('outer',.2); u=np.clip((lo-Sh)/(lo-hi),0,1); air[...,3]=u*u*(3-2*u)*f.get('amount',1.)
    Image.fromarray((np.clip(air,0,1)*255).astype(np.uint8)).save(out+'air.kpng','PNG',optimize=True)
    finish(locals(),dict(ground=dict(seed=zlib.crc32(name.encode()),courts=[dict(rect=c['rect'],floor=c.get('floor','slab')) for c in courts],features={k:v for k,v in F.items()},wetness=A.get('wetness',.05),windows=[dict(x=w['x'],z=w['z'],n=w.get('n',3),w=w.get('w',1.36),h=w.get('h',4.5)) for w in A.get('windows',[])],fog=dict(inner=lo,outer=hi,amount=f.get('amount',1.)))))
    if os.environ.get('PREVIEW_DIR'):
        ra=np.array(Image.open(D+'tex/ramps.kpng')); l=np.clip(np.where(go,lev+1.1,lev*.62),0,6.9); pv=ra[ramp,l.astype(int)+1]; pv[(np.abs(S)<.03)]=(255,0,0); Image.fromarray(pv).save(os.environ['PREVIEW_DIR']+f'/{name}.png')
if __name__=='__main__':
    S_=HERE+'../../godot/assets/areas/'
    for f in (sys.argv[1:] or sorted(os.listdir(S_))):
        if f.endswith('.json'): build(f if os.path.isabs(f) else S_+f)
