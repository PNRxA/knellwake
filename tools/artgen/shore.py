"""Ground that the sea comes over (areas with "tide" in the game's data): groynes, quays and ruins along the edges, and the recipe from which the game paints
sand, stone and the level at which the water covers every place (crates/client/src/view/painter/shore.rs)."""
import zlib
import numpy as np
from scipy import ndimage as nd
from kit import RAMP
from area import BAY
def build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz):
    rng=np.random.default_rng(33); courts=A.get('courts',[])
    # ---------------------------------------------------------------- what is always dry, on the 0.1 m grid
    dry=ok.copy()
    for f in geo['flats']:
        m=inpoly(np.array(shape(f['shape']),float),cx,cz)
        for w in f.get('without',[]): m&=~inpoly(np.array(shape(w),float),cx,cz)
        dry&=~(m&(max(f['wade'],0)<=1))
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
    P=lambda p:np.round(np.array(shape(p),float),2).tolist(); of=lambda k:[c['rect'] for c in courts if c.get('floor')==k]; f=A.get('fog',{})
    SHORE=dict(tones={k:RAMP[k] for k in('sand','shell','weed','stone','wood')},flats=[dict(shape=P(f['shape']),without=[P(w) for w in f.get('without',[])],wade=f['wade'],deep=f['deep']) for f in geo['flats']],planks=of('planks'),mazes=of('chapel'),islands=[i for c in courts for i in c.get('islands',[])],patches=f.get('patches',.5))
    return dict(day=1.0,dawn=1.0,palette=A.get('palette','ramps_dawn'),tide=True,rafts=rafts,ground=dict(seed=zlib.crc32(name.encode()),shore=SHORE,fog=dict(inner=f.get('inner',1.),outer=-f.get('outer',6.),amount=f.get('amount',.7))))
