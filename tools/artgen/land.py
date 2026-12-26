"""Open country by daylight (areas with "land": true): puts walls, gates and trees along the edges and writes the recipe from which the game paints the
ground, the shade and every plant, one square at a time (crates/client/src/view/painter/land.rs)."""
import json,zlib
import numpy as np
from kit import RAMP,D
from area import PX,PZ,SP,CP,YS,BAY
CELLS=json.load(open(D+'sprites.json'))
def build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz):
    WX=W/PX; WZ=H/PZ; SUN=np.array(A.get('moon',[-.60,.56,-.57]),float); sx,sz=-SUN[0]/SUN[1],-SUN[2]/SUN[1]; rng=np.random.default_rng(21); courts=A.get('courts',[]); F=A.get('features',{})
    def court(x,z):
        for c in courts:
            a=c['rect']
            if a[0]-.6<=x<=a[2]+.6 and a[1]-.6<=z<=a[3]+.6: return c
        return {}
    polys=lambda k:[np.round(np.array(shape(p['shape']),float),2).tolist() for p in geo.get('patches',[]) if p['kind']==k]
    LAND=dict(cells={k:CELLS[k] for k in 'rowan birch bush berry grass tall reed fern heather thistle flower leaf stub apple'.split()},tones={k:RAMP[k] for k in 'grass earth stubble straw leafred leafgold red char stone water wood furrow chalk'.split()},stubble=polys('stubble'),
        water=[np.round(np.array(shape(p['poly'] if isinstance(p.get('poly'),dict) else p),float),2).tolist() for p in geo.get('water',[])],shallows=F.get('shallows',[]),fords=F.get('fords',[]),ways=[],yards=[],threshing=[],suns=[],trees=[],bare=[],hedges=[],walls=[],heaps=[],feet=[],swept=[],tufts=[])
    n2=lambda *v:[round(float(x),2) for x in v]
    tree=lambda kind,x,z,sc=1.:LAND['trees'].append(n2(x,z,sc)+[dict(rowan_a=1,apple_tree_a=2,apple_tree_b=2).get(kind,0)])
    hedge=lambda xa,za,xb,zb,h,seed:LAND['hedges'].append(n2(xa,za,xb,zb,h))
    wall_shade=lambda xa,za,xb,zb,h:LAND['walls'].append(n2(xa,za,xb,zb,h))
    tuft=lambda x,z,kind,n,sp_=.35,ramp='grass':LAND['tufts'].append(n2(x,z)+[int(n),round(float(sp_),2),int(ramp=='stubble')])
    # ---------------------------------------------------------------- edges of the ground
    sty=lambda c,k,d:c.get(k,A.get(k,d))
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
        if 'wall' not in b or name=='tithe_barn': continue
        x0,z0,x1,z1,t=b['wall']; L=np.hypot(x1-x0,z1-z0); k=max(1,int(round(L/BAY)))
        for i in range(k):
            u=(i+.5)/k; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u
            if abs(x1-x0)<.1: put('dry_side_b' if i%2 else 'dry_side',x,z,0,t/.5*.9,1,L/k/BAY)
            else: put('dry_b' if i%2 else 'dry',x,z,round(float(np.degrees(np.arctan2(-(z1-z0),x1-x0))),1),L/k/BAY,1,t/.5*.9)
        wall_shade(x0,z0,x1,z1,.95); tuft((x0+x1)/2,(z0+z1)/2+.45,'tall',int(L*2),L*.28)
        for x,z in ((x0,z0),(x1,z1)): put('dry_post',x,z)
    for g in geo.get('gates',[]):
        if name=='mill_brook': continue      # a ford under water has no posts
        x0,z0,x1,z1,_=g['wall']; put('gatepost',min(x0,x1)-.1,z0,0,1.1,1.1,1.1); put('gatepost',max(x0,x1)+.1,z0,0,1.1,1.1,1.1)
        if g['key']=='to_sea': LAND['ways'].append([[[(x0+x1)/2,z0+3],[(x0+x1)/2-.4,z0-2.5],[(x0+x1)/2+.6,z0-6],[(x0+x1)/2+.2,z0-13]],3.6])      # the road goes on
    swap=A.get('swap',{}); HIGH=dict(cellar_mound=1.3,rowan_a=2.6,rowan_b=2.6,rowan_dead=2.4,haycock=1.4,elm_a=2.6,elm_b=2.6,nest_tree=3.6,hollow_elm=3.,root_arch=2.4,maypole=2.6,barn_post=3.2,grain_bin=.9,village_oven=1.4,toll_booth=2.0,harrow_post=2.4,hay_rick=2.2,cider_press=2.6,cask_stack=1.6,barn=3.4,gatepost=1.8)
    solid=[(p['at'][0],p['at'][1],p.get('r',.5)) for p in geo.get('props',[])]
    for p in geo.get('props',[])+[dict(mesh=v[0],at=v[1:3],yaw=v[3] if len(v)>3 else 0,scale=v[4] if len(v)>4 else 1) for v in A.get('props',[])]:
        k=A.get('swap_at',{}).get('%g,%g'%tuple(p['at']),swap.get(p['mesh'],p['mesh'])); (x,z),yaw,s=p['at'],p.get('yaw',0),p.get('scale',1); put(k,x,z,yaw+(10.5 if int(z//2)%2 else -10.5)*(k=='hurdle' and abs(yaw)==90),s*(1.02 if k=='hurdle' and abs(yaw)==90 else 1),s,s,HIGH.get(k,0))      # (a row that leads away from us stands in zigzag: edge on nobody would see it)
        if k in('rowan_a','rowan_b','apple_tree_a','apple_tree_b'): tree(k,x,z,s)
        if k=='rowan_dead': LAND['bare'].append(n2(x,z))
        rr=dict(haycock=1.1,cider_press=1.5,cask_stack=1.0,wain=1.1,wreck=1.0).get(k)
        if rr: LAND['heaps'].append(n2(x,z,rr,2.6 if k=='cider_press' else 1.1))
        LAND['feet'].append(n2(x,z,p.get('r',.4)))
    # trees beyond the walls, only where they hide nobody: north of everything or far to the side
    for _ in range(0 if name=='tithe_barn' else 900):
        x,z=rng.uniform(X0+1,X0+WX-1),rng.uniform(Z0+3,Z0+WZ-1)
        d=at(sd,x,z); below=max(at(sd,x,z-u) for u in (1,2,3,4,5,6,7))
        if d<-2.2 and below<-1.2 and all(np.hypot(x-a_,z-b_)>3.4 for a_,b_,_ in solid):
            solid.append((x,z,.6)); k='rowan_a' if rng.random()<.45 else 'rowan_b'; s=rng.uniform(.85,1.1)
            if name=='rookery': put('elm_a' if k=='rowan_a' else 'elm_b',x,z,int(rng.integers(360)),s,s,s,0); continue
            put(k,x,z,int(rng.integers(360)),s,s,s,0); tree(k,x,z,s)
        if len(solid)>240: break
    # ---------------------------------------------------------------- what the ground is made of
    for p in F.get('paths',[]):       # they wander a little from gate to gate
        P=np.array(p['via'],float); t=np.concatenate([[0],np.cumsum(np.hypot(*np.diff(P,axis=0).T))]); u=np.arange(0,t[-1]+.7,.7); LAND['ways'].append([np.round(np.stack([np.interp(u,t,P[:,0])+.5*np.sin(u*.55),np.interp(u,t,P[:,1])+.4*np.sin(u*.43+1)],1),2).tolist(),p.get('w',1.5)])
    z_=lambda q_:float(np.interp(q_,[.03,.16,.31,.5,.69,.84,.93,.98],[-1.9,-1.,-.5,0,.5,1.,1.48,2.05]))
    for c in courts:
        a=c['rect']
        if c.get('floor') in('yard','threshing'): LAND['yards'].append(a)
        if c.get('floor')=='threshing': LAND['threshing'].append(n2((a[0]+a[2])/2,(a[1]+a[3])/2,c.get('r',min(a[2]-a[0],a[3]-a[1])*.40)))
        if 'sun' in c: LAND['suns'].append([*a,round(.5+.135*z_(c['sun']),3)])
    LAND['swept']=[n2(p[1],p[2]+.38) for p in place if p[0] in('dry','dry_b','dry_gap','hurdle','barn') and rng.random()<.45]
    f=A.get('fog',{}); print({k:len(v) for k,v in LAND.items()})
    return dict(day=1.0,plants=True,palette=A.get('palette','ramps_day'),ground=dict(seed=zlib.crc32(name.encode()),land=LAND,holes=[b['poly'] for b in geo.get('block',[]) if 'poly' in b],fog=dict(inner=f.get('inner',1.),outer=-f.get('outer',5.),amount=f.get('amount',.6))))
