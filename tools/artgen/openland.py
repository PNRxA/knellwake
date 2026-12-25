"""Open maps (`ground`, `paths`, `masses` in the looks): puts something on every hole in the ground and along the rim, and hands the rest to the painter in
the game (crates/client/src/view/painter.rs). Nothing solid stands further than 0.3 m outside of its hole."""
import zlib
import numpy as np
BAY=2.25
def rects(p):             # a stepped outline as few upright boxes: bands between the heights where it changes
    p=np.array(p,float); zs=sorted(set(p[:,1])); out=[]
    for a,b in zip(zs,zs[1:]):
        z=(a+b)/2; xs=sorted((q[0]+(z-q[1])/(r[1]-q[1])*(r[0]-q[0])) for q,r in zip(p,np.roll(p,-1,0)) if (q[1]>z)!=(r[1]>z))
        for x0,x1 in zip(xs[::2],xs[1::2]):
            for o in out:
                if o[0]==x0 and o[2]==x1 and o[3]==a: o[3]=b; break
            else: out.append([x0,a,x1,b])
    return out
def build(A,geo,name,walk,at,sd,X0,Z0,WX,WZ,place,lights,put,cluster):
    r=np.random.default_rng(zlib.crc32(name.encode())+int(A.get('seed',0))); roofs=[]; masses=A.get('masses',[])
    poly=lambda m:np.array(m['shape']['poly'],float)
    def inside(p,x,z):
        v=False
        for (ax,az),(bx,bz) in zip(p,np.roll(p,-1,0)):
            if (az>z)!=(bz>z) and x<(bx-ax)*(z-az)/(bz-az)+ax: v=not v
        return v
    solid=[(m['kind'],poly(m)) for m in masses]
    def what(x,z):
        for k,p in solid:
            if p[:,0].min()<=x<=p[:,0].max() and p[:,1].min()<=z<=p[:,1].max() and inside(p,x,z): return k
        return 'rim'
    def building(x0,z0,x1,z1,style,door=False,lit=0):
        w,d=x1-x0,z1-z0; k=max(1,round(w/BAY)); s=w/k/BAY; f=z1-.16; h=2.62 if style=='crypt' else 2.02; rise=min(.34*d,1.7); roof='shingles' if style=='hut' else 'slates'; mid=k//2-1 if door and k>1 else -9
        for i in range(k):
            x=x0+(i+.5)*w/k
            if style=='crypt':
                if i==mid: put('crypt_door',x0+(i+1)*w/k,f,0,s,1,1,3.2)
                elif i!=mid+1 or mid<0: put('crypt_lit' if (i+lit)%3==1 and lit else 'crypt_wall_b' if r.random()<.3 else 'crypt_wall',x,f,0,s,1,1,2.4)
            else: put('hut_door' if i==k//2 else 'hut_wall' if i%2==0 else 'hut_plain',x,f,0,s,1,1,2.0)
            roofs.append([roof if r.random()<.7 or style=='hut' else 'slates_b',[round(x,3),h,round(z1+.12,3)],[round(s,3),round(rise,3),round(d/2+.12,3)],2.6]); roofs.append(['ridge',[round(x,3),round(h+rise*.96,3),round((z0+z1)/2,3)],[round(s,3),1,1],3.0])
        if style=='crypt': put('post',x0+.05,f+.05,0,1.2,1.9,1.2); put('post',x1-.05,f+.05,0,1.2,1.9,1.2)
    # places with a face of their own
    P={p['key']+('' if i==0 else str(i)):p for i,p in enumerate(A.get('pieces',[]))}; key=lambda k:[p for p in A.get('pieces',[]) if p['key']==k]
    near=lambda x,z,k,far:any(np.hypot(p['at'][0]-x,p['at'][1]-z)<far for p in key(k)); wins=[]
    for k,p in solid:
        if k=='building':
            all_=rects(p); front=max(all_,key=lambda a:(a[3],a[2]-a[0]))
            for a in all_:
                cx,cz=(a[0]+a[2])/2,a[3]; hut=near(cx,cz,'digger_hut',9); building(*a,'hut' if hut else 'crypt',door=not hut and a is front and a[2]-a[0]>=4,lit=1 if near(cx,cz,'mausoleum',12) else 0)
                if near(cx,cz,'mausoleum',12): lights.append(dict(p=[round(cx-(a[2]-a[0])/max(1,round((a[2]-a[0])/BAY))*0,2),1.0,round(cz+1.0,2)],r=3.4,s=2.6,k=1,cast=1,flick=1))
    for p in key('lost_chapel'):
        x,z=p['at']; n=7
        for i in range(n):
            X=x-8+16*(i+.5)/n; put('glass' if i in(1,3,5) else 'bay_ivy' if i==0 else 'bay_l' if i==6 else 'bay',X,z-10.1,0,16/n/BAY,1,1,4.4 if i in(1,3,5) else 3.0)
            if i in(1,3,5): lights.append(dict(p=[round(X,2),1.0,round(z-9.0,2)],r=2.9,s=2.4,k=5,cast=1,flick=0)); wins.append(dict(x=round(X-.4,2),z=round(z-7.6,2),n=2,w=1.3,h=4.6))
    for p in key('lych_gate'):
        s=1 if p['mirrored'] else -1; put('lych',p['at'][0]+10*s,p['at'][1]+1,0,1,1,1,2.6)
    for p in key('wall_gate'): put('gate_arch',p['at'][0],p['at'][1]-10,0,1,1,1,3.0); lights.append(dict(p=[p['at'][0],1.6,p['at'][1]-8.8],r=3.6,s=2.4,k=1,cast=1,flick=1))
    for p in key('old_yew'):          # (the game has a tree in its middle)
        for q in place:
            if q[0]=='tree' and abs(q[1]-p['at'][0])<.1 and abs(q[2]-p['at'][1])<.1: q[0]='yew'; q[7]=2.6
    # everything else that is solid: thorn, with cypresses in it; a ruin has its walls along the edges and thorn within
    n=0; step=1.75
    for j,z in enumerate(np.arange(Z0+.5,Z0+WZ-.5,step*.86)):
        for x in np.arange(X0+.5+(j%2)*step/2,X0+WX-.5,step):
            x_,z_=x+r.uniform(-.32,.32),z+r.uniform(-.28,.28); d=float(at(sd,x_,z_))
            if not -5.6<d<-.42: continue
            k=what(x_,z_)
            if k in('building','water','graves'): continue
            if any(abs(x_-p['at'][0])<8.6 and -12.6<z_-p['at'][1]<-9.0 for p in key('lost_chapel')): continue
            south=float(at(sd,x_,z_-1.6))>0             # right in front of somebody who stands behind it: stay low
            if k=='ruin' and r.random()<.45:
                if d<-1.4 and r.random()<.35: put(['grave0','grave2','column','drum'][int(r.integers(4))],x_,z_,int(r.integers(-20,20)))
                continue
            low=d>-1.05 or south; m='thorn_low' if low else ['thorn_a','thorn_b','thorn_c'][int(r.integers(3))]; s=r.uniform(.85,1.12) if low else r.uniform(.82,1.08); put(m,x_,z_,int(r.integers(0,360)),round(s,2),round(s*r.uniform(.85,1.15),2),round(s,2),0 if low else 1.3); n+=1
            if d<-1.7 and not south and r.random()<.13: put('cypress' if r.random()<.6 else 'cypress_b',x_+.6,z_-.4,int(r.integers(0,360)),1,1,1,2.6)
            elif d<-1.7 and r.random()<.05: put('tree' if r.random()<.5 else 'tree_b',x_+.5,z_+.3,int(r.integers(0,360)),1,1,1,2.6)
    for k,p in solid:
        if k!='ruin': continue
        for a in rects(p):
            w=a[2]-a[0]; m=max(1,round(w/BAY))
            for z,t in ((a[3]-.24,.7),(a[1]+.24,1.0)):
                for i in range(m):
                    x=a[0]+(i+.5)*w/m
                    if float(at(sd,x,z+(.7 if z>a[1]+1 else -.7)))>0 and r.random()<.8 and not any(abs(x-q['at'][0])<8.6 and -12.6<z-q['at'][1]<-9 for q in key('lost_chapel')): put('ruin' if r.random()<.5 else 'ruin_b',x,z,0,round(w/m/BAY,3),round(t*r.uniform(.6,1.),2),1,1.3)
            d=a[3]-a[1]; m=max(1,round(d/BAY))
            for x in (a[0]+.3,a[2]-.3):
                for i in range(m):
                    z=a[1]+(i+.5)*d/m
                    if float(at(sd,x+(.8 if x>a[0]+1 else -.8),z))>0 and r.random()<.75: put('sidewall' if r.random()<.5 else 'sidewall_b',x,z,0,1,1,round(d/m/BAY,3))
    for i,p in enumerate(A.get('ground',[])):      # lamps show the way
        pass
    walkm=lambda x,z:float(at(sd,x,z)); lay=[(q['kind'],q['shape']) for q in A['ground'][1:]]
    def paved(x,z,m=1.2):
        for k,q in lay:
            if 'circle' in q and np.hypot(x-q['circle'][0],z-q['circle'][1])<q['circle'][2]+m: return True
            if 'poly' in q:
                b=np.array(q['poly']); 
                if b[:,0].min()-m<x<b[:,0].max()+m and b[:,1].min()-m<z<b[:,1].max()+m: return True
            if 'wall' in q:
                x0,z0,x1,z1,t=q['wall']; e=np.array([x1-x0,z1-z0]); u=np.clip(np.dot([x-x0,z-z0],e)/max(e@e,1e-9),0,1)
                if np.hypot(x0+e[0]*u-x,z0+e[1]*u-z)<t/2+m: return True
        for q in A.get('paths',[]):
            P_=np.array(q['points']); d=np.hypot(P_[:,0]-x,P_[:,1]-z).min()
            if d<q['width']/2+2.6: return d<q['width']/2+.5
        return False
    groves=[(X0+r.uniform(6,WX-6),Z0+r.uniform(6,WZ-6),r.uniform(3,7)) for _ in range(int(WX*WZ/330))]; small=0      # they lie in groups, with nothing between
    for gx,gz,R in groves:
        kind=int(r.integers(3))
        for _ in range(int(R*R*.42)):
            a,q=r.uniform(0,2*np.pi),R*np.sqrt(r.random()); x,z=gx+q*np.cos(a),gz+q*np.sin(a)*.8
            if walkm(x,z)<.5 or paved(x,z): continue
            m=(['mound','mound_b','slab_down','tuft'],['tuft','tuft','slab_down','roots'],['roots','stones','tuft','mound'])[kind][int(r.integers(4))]; s=r.uniform(.8,1.15); put(m,x,z,int(r.integers(-25,25)) if m in('mound','mound_b','slab_down') else int(r.integers(0,360)),round(s,2),round(s,2),round(s,2)); small+=1
    print(small,'small',n,'thorns',len(place),'things',len(roofs),'roof pieces')
    g=dict(seed=int(A.get('seed',1)),features={k:v for k,v in A.get('features',{}).items()},wetness=A.get('wetness',.05),windows=wins,fog=dict(inner=1.0,outer=-1.8,amount=.9),ground=[dict(kind=q['kind'],shape=q['shape']) for q in A['ground']],paths=A.get('paths',[]),holes=[b['poly'] for b in geo.get('block',[]) if 'poly' in b],open=A.get('open',.46))
    return dict(ground=g,roofs=roofs)
