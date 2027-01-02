"""Area builder: godot/data/<name>.json (the ground, walls, gates and things the game walks around; metres, x right, z down the screen) and
godot/assets/areas/<name>.json (what only the eye sees: floors, wall styles, windows, candles, puddles) ->
godot/assets/gen/area/<name>/: area.json (module and prop transforms, lights, wicks, spawns, and the recipe from which the game paints the ground,
view/painter.rs). Format of the input: docs/STYLE.md, "Area description"."""
import os,sys,json
import numpy as np
from PIL import Image
from scipy import ndimage as nd
from kit import RAMP,HERE,D,dice
PX=46.; SP=.64; CP=.768375; YS=1.2; PZ=PX*SP; BAY=2.25
CRACKED=('grave_s0','grave_s1','grave_s2','grave_s3')
def lay_out(A,geo,name,place,lights,wicks,extra):
    """what breaks (`breaks` of a prop in the game's data) is no part of the scenery: the game puts it there, and takes it away. Comes last, so that nothing else moves"""
    if name=='lych_lane':        # a hedge is a hedge all through: no ruin in it
        W=[h['shape']['wall'] for h in A.get('hedges',[]) if h['kind']=='hedge']
        def within(x,z): return any(np.hypot(x0+(x1-x0)*u-x,z0+(z1-z0)*u-z)<.3 for x0,z0,x1,z1,_ in W for u in [np.clip(((x-x0)*(x1-x0)+(z-z0)*(z1-z0))/max((x1-x0)**2+(z1-z0)**2,1e-9),0,1)])
        place[:]=[p for p in place if not(p[0] in('ruin','ruin_b','sidewall','sidewall_b') and within(p[1],p[2]))]
        for p in place:          # and its walls are laid by hand, without mortar (oldhouses.py)
            if p[0] in('ruin','ruin_b'): p[0]='oh_wall' if p[0]=='ruin' else 'oh_wall_b'; p[5]=1; p[7]=.9
    if name=='almonry':          # the same here: either a hedge or a wall round a yard, and no wall of hewn stone anywhere
        from openland import of_stone; W=[h['shape']['wall'] for h in A.get('hedges',[]) if not of_stone(h)]
        place[:]=[p for p in place if not(p[0] in('ruin','ruin_b','sidewall','sidewall_b') and any(np.hypot(x0+(x1-x0)*u-p[1],z0+(z1-z0)*u-p[2])<.3 for x0,z0,x1,z1,_ in W for u in [np.clip(((p[1]-x0)*(x1-x0)+(p[2]-z0)*(z1-z0))/max((x1-x0)**2+(z1-z0)**2,1e-9),0,1)]))]
        for p in place:
            if p[0] in('ruin','ruin_b'): p[0]='oh_wall' if p[0]=='ruin' else 'oh_wall_b'; p[5]=1; p[7]=.9
            if p[0] in('sidewall','sidewall_b'): p[0]='oh_wall' if p[0]=='sidewall' else 'oh_wall_b'; p[3],p[4],p[5],p[6],p[7]=90,p[6],1,1,.9
    out=[]
    for i,q in enumerate(p for p in geo.get('props',[]) if p.get('breaks')):
        (x,z),yaw,s,mesh=q['at'],q.get('yaw',0),q.get('scale',1),q['mesh']; there=next((p for p in place if abs(p[1]-x)<2e-3 and abs(p[2]-z)<2e-3 and not mesh.startswith('br_')),None)
        if there: place.remove(there); mesh=there[0]
        if mesh in CRACKED and name!='graveyard': mesh='br_'+mesh
        if name=='scriptorium': import stacks; mesh=stacks.SWAP.get(mesh,mesh)      # (what has been put there for breaking is made by hand, too)
        if name=='graveyard': import graves; mesh=graves.breaking(q['mesh'],mesh)
        if name=='undercroft': import undercroft; mesh=undercroft.BREAKS.get(mesh,mesh)
        out.append([mesh,x,z,yaw,s,q['breaks']])
        if q['breaks']=='candles':
            if mesh.startswith('br_'): lights.append(dict(p=[x,1.0,round(z+.15,2)],r=2.2,s=2.4,k=1,cast=0,flick=1))
            for l in lights:
                if np.hypot(l['p'][0]-x,l['p'][2]-z)<.7: l['of']=i
        if q['breaks']=='oil': lights.append(dict(p=[x,.8,round(z+.12,2)],r=1.5,s=2.0,k=1,cast=0,flick=1,of=i))
    if not out: return
    # what is only strewn makes room for them (never what somebody has put there: that is why it is asked for by name)
    new=[(p[1],p[2]) for p in out if p[0].startswith('br_') and p[0][3:] not in CRACKED]; GO={'tuft','stones','gravelight','offering','ribbons','thorn_low','pilgrim_pack','camp','crock_broken','ox_bones','habit_heap','fallen_cross','broken_cart','chalk_ring','bowls_tied','skull_heap','book_drift','lectern_down','angel_down','wall_stub','garden_plot','fallen_tree','table_laid','sheaf_wet','bones','drum'}; BIG={'tuft':.45,'stones':.6,'gravelight':.4,'offering':.4,'ribbons':.7,'thorn_low':.3}
    if name=='high_table': GO|={'ht_scree','oh_bowls','oh_bowls_b','ht_napkin','cl_footing','cl_arch_down','gr_bones','ht_heap'}; BIG.update(ht_scree=.6,ht_heap=.9)      # (what they have become there: hightable.py)
    if name=='undercroft': GO|={'oh_bowls','oh_bowls_b','gr_bones','uc_heap','uc_skulls','uc_root','uc_root_b','uc_shards','uc_wax','uc_keystone'}; BIG.update(uc_heap=.9)      # (undercroft.py)
    hit=[p for p in place if p[0] in GO and any(np.hypot(p[1]-x,p[2]-z)<BIG.get(p[0],1.15) for x,z in new)]
    for p in hit:
        place.remove(p)
        if p[0] in('gravelight','camp','pilgrim_pack'): lights[:]=[l for l in lights if np.hypot(l['p'][0]-p[1],l['p'][2]-p[2])>.35]
    extra['breaks']=out; print(len(out),'things that break;',len(hit),'strewn things made room:',sorted({p[0] for p in hit}))
def finish(v,extra):
    """area.json: everything the client needs besides the pictures"""
    A,geo,name,out,X0,Z0,WX,WZ,W,H,MOON,place,lights,wicks,walk,runs=(v[k] for k in 'A geo name out X0 Z0 WX WZ W H MOON place lights wicks walk runs'.split())
    geo['props']=v.get('every') or geo.get('props',[]); lay_out(A,geo,name,place,lights,wicks,extra)
    for p in place+extra.get('breaks',[]):        # no two tables next to each other laid alike
        if p[0]=='trestle_table': p[0]=('trestle_table','table_alms','table_linen')[int(p[1]*.27+p[2]*.13)%3]
        if name=='almonry': p[0]=dict(table_alms='oh_bare',trestle_table='gh_table',bread_basket='gh_basket',bowls_tied='oh_bowls').get(p[0],p[0])      # nothing is left to be given out
    import loose; loose.put(name,place); loose.put(name,extra.get('breaks',[]))      # act 1: crates, carts and the like, made by hand
    desc=dict(name=name,title=A.get('title',name),rect=[float(X0),float(Z0),WX,WZ],moon=MOON,look=A.get('look',{}),weather=A.get('weather',{}),place=place,lights=lights,wicks=wicks,walk=[p.tolist() for p in walk],props=[[p['mesh'],*p['at'],p.get('yaw',0),p.get('scale',1)] for p in geo.get('props',[])],straw=[i for i,g in enumerate(geo.get('gates',[])) if g['key']=='straw_wall'],bank=next(([round((g['wall'][0]+g['wall'][2])/2,2),round(abs(g['wall'][2]-g['wall'][0])/2,2),g['wall'][1],3.2] for g in geo.get('gates',[]) if g['key']=='to_sea'),[0,0,0,0]),gates=[g['wall'] for g in geo.get('gates',[])],dry=extra.pop('dry',None) or [c['rect'] for c in A.get('courts',[]) if c.get('north')=='inn'],walls=[[*map(lambda v:round(float(v),3),(*a,*b))] for a,b,_ in runs],spawns=A.get('spawns',geo.get('spawns',[])),**extra)
    json.dump(desc,open(out+'area.json','w')); print(name,W,'x',H,'px',len(place),'modules',len(lights),'lights',len(wicks),'wicks',{f:os.path.getsize(out+f)//1024 for f in os.listdir(out)})
def build(path,given=None):
    A=given[0] if given else json.load(open(path)); name=os.path.splitext(os.path.basename(path))[0]; out=D+f'area/{name}/'; os.makedirs(out,exist_ok=True)
    geo=given[1] if given else A.get('geometry',{})
    if isinstance(geo,str): geo=json.load(open(os.path.join(os.path.dirname(path),geo)))
    if not geo or 'walk' not in geo: geo={**json.load(open(HERE+f'../../godot/data/{name}.json')),**geo}
    if A.get('plots'):        # built twice: what chance has strewn stays where it was before the plots (plots.py)
        import plots,copy; z=A.pop('plots'); was=plots.before(A,geo,z['before']); said=copy.deepcopy((A,geo)); both=[]
        for g in (was,(A,geo)): build(path,g); both.append(json.load(open(out+'area.json')))
        d=plots.merged(*both,*said,z['zones']); json.dump(d,open(out+'area.json','w')); print(name,len(d['place']),'modules',len(d['lights']),'lights',os.path.getsize(out+'area.json')//1024,'KB'); return
    if name=='root_cellar': A.update(title='The Root Cellar',margin=[5.,5.,5.,4.],moon=[-.42,.78,-.46],courts=[dict(id='cellar',rect=[0,0,26,11],floor='cobble',north='inn',south='inn',bays=['vault_wall','vault_wall_b','vault_wall','vault_wall_c']),dict(id='stair',rect=[10.6,10.9,15.4,16],floor='slab',north='none',south='none')],props=[['straw_blown',5,5.4,10],['straw_blown',20.4,4.4,-20],['apple_crates',22.6,8.4,12],['straw_blown',12.2,8.6,0],['basket',14.8,1.0],['sheaf',2.0,1.2,30]],wetness=.12)
    if name=='hollow_elm': A.update(title='The Hollow Elm',margin=[5.,5.,5.,4.],moon=[-.42,.78,-.46],courts=[dict(id='elm',rect=[.6,-.4,17.4,16.4],floor='garden'),dict(id='way',rect=[6.8,15.6,11.2,18.4],floor='garden')],features={},wetness=0.,indoors=True,masses=[],ground=[dict(kind='earth',shape=dict(poly=[[-2,-3],[20,-3],[20,20],[-2,20]]))],lights=[dict(candles=[9,1.9,9,.9]),dict(candles=[13.4,6.2,5,.3]),dict(candles=[3.6,8.4,5,.3]),dict(candles=[6.6,13.6,4,.25])],props=[['feather_heap',12.6,8.4,20],['feather_heap',5.6,4.0,120],['bone_charm',9,-.1,0]])
    every=geo.get('props',[]); geo['props']=[p for p in every if not p['mesh'].startswith('br_')]      # (put there for breaking: `lay_out`)
    import drove; daylight=drove.day(name,A)      # act 2: the map tool's words, painted like Rowanfall
    shape=lambda p:p if isinstance(p,list) else p['poly'] if 'poly' in p else [[p['circle'][0]+p['circle'][2]*np.sin(a),p['circle'][1]-p['circle'][2]*np.cos(a)] for a in np.linspace(0,2*np.pi,24,endpoint=False)]
    walk=[np.array(shape(p),float) for p in geo['walk']]; courts=A.get('courts',[]); MOON=A.get('moon',[-.42,.78,-.46]); rng=np.random.default_rng(dice(name))
    allp=np.concatenate(walk); m=A.get('margin',[7.5,8.,7.5,6.]); X0=np.floor(allp[:,0].min()-m[0]); Z0=np.floor(allp[:,1].min()-m[1]); X1=allp[:,0].max()+m[2]; Z1=allp[:,1].max()+m[3]
    W=int(np.ceil((X1-X0)*PX/2)*2); H=int(np.ceil((Z1-Z0)*PZ/2)*2); WX=W/PX; WZ=H/PZ; assert W<=16384 and H<=16384; wide=bool(A.get('ground') or A.get('land') or geo.get('tide'))      # open maps: the game paints the ground, no picture is made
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
    if daylight: extra=drove.build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz); return finish(locals(),extra)
    if A.get('land'):        # open country has its own edges, floor and plants
        import land; extra=land.build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz); return finish(locals(),extra)
    def bays(L): return max(1,int(round(L/BAY)))
    posts=set()
    if name=='hollow_elm':       # round, the inside of a tree
        for i in range(29):
            a=2*np.pi*(i+.5)/29; x,z=9+8.3*np.sin(a),8-8.2*np.cos(a)
            if z>13.6 and 6.6<x<11.4: continue
            m_=('elm_in_low' if np.cos(a)<-.25 else 'elm_in_b' if i%4==1 else 'elm_in'); put(m_,x,z,round(float(-np.degrees(a)),1),1,1,1,0 if m_=='elm_in_low' else 2.4)
            if m_=='elm_in_b': lights.append(dict(p=[round(9+7.7*np.sin(a),2),1.2,round(8-7.6*np.cos(a),2)],r=2.3,s=2.4,k=1,cast=0,flick=1))
        [put('elm_in_low',x,16.8,90) for x in(6.5,11.5)]
    import halls; room=halls.ROOMS.get(name)
    if room: halls.put_up(name,geo,runs,put,cluster)      # a room built by hand: crooked walls in long stretches, no bays
    for a,b,n in ([] if wide or room or name=='hollow_elm' else runs):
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
                elif st=='inn': put(cc.get('bays',['inn_wall'])[i%len(cc.get('bays',['inn_wall']))],x,z-.12,0,s,1,1,2.6)
                elif st=='ruin': put('ruin' if r.random()<.5 else 'ruin_b',x,z-.22,0,s,1 if not far else .8,1,1.6)
                if st=='glass' and (i%2==(k//2)%2 or k<3): lights.append(dict(p=[round(x,2),1.0,round(z+.9,2)],r=2.7,s=2.2,k=5,cast=1,flick=0))
                if st in('arcade','glass','ossuary') and i and (i+int(a[0]))%2==0 and not(st=='glass'): cluster(xa+w*i,z+.05,int(r.integers(4,7)),.34)
            if st in('arcade','glass'): put('pier_end',xb,z-.42)
        elif n[1]>.8:     # south
            xa,xb=sorted((a[0],b[0])); z=c[1]; st=cc.get('south','railing'); k=bays(xb-xa); w=(xb-xa)/k
            for i in range(k):
                kind='inn_rail' if st=='inn' else 'railing' if st=='railing' else ('parapet_b' if r.random()<.25 else 'parapet'); put(kind,xa+w*(i+.5),z+.28,0,w/BAY,1,1,0)
            if st!='inn': put('post',xb,z+.28)
        elif abs(n[0])>.8:
            za,zb=sorted((a[1],b[1])); x=c[0]+np.sign(n[0])*.28; k=bays(zb-za); w=(zb-za)/k
            if cc.get('north')=='inn': [put('inn_side',x-np.sign(n[0])*.14,za+w*(i+.5),0,1,1,w/BAY) for i in range(k)]; continue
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
        x0,z0,x1,z1,t=b['wall']; free_wall=None
        if wide: import openland; free_wall=openland.inner_wall(name,x0,z0,x1,z1,t); [put(*q) for q in free_wall or ()]
        L=np.hypot(x1-x0,z1-z0); k=bays(L); yaw=float(np.degrees(np.arctan2(-(z1-z0),x1-x0)))
        for i in range(k):
            u=(i+.5)/k; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u
            if free_wall: continue
            if abs(x1-x0)<.1: put('sidewall_b' if i%2 else 'sidewall',x,z,0,t/.5,1,L/k/BAY)
            else: put('ruin_b' if i%2 else 'ruin',x,z,round(yaw,2),L/k/BAY,.8,1,1.3)
    for g in geo.get('gates',[]):
        x0,z0,x1,z1,_=g['wall']
        if abs(x1-x0)>.1: put('pylon',min(x0,x1)-.1,z0,0,1,1,1,3.6); put('pylon',max(x0,x1)+.1,z0,0,1,1,1,3.6)
        else: put('post',x0,min(z0,z1)-.1,0,1.3,1.3,1.3); put('post',x0,max(z0,z1)+.1,0,1.3,1.3,1.3)
    HIGH={'pylon':3.6,'tree':4,'tree_b':4,'great_spit':2,'dry_cup':2,'statue_a':3,'statue_b':3,'well':2,'column':1.5}
    for p in geo.get('props',[]):
        k=p['mesh']; (x,z),yaw,s=p['at'],p.get('yaw',0),p.get('scale',1)
        put(k,x,z,yaw,s,s,s,HIGH.get(k,0))
        if k=='lantern': lights.append(dict(p=[round(x+(-.42 if yaw else .42),3),1.25,round(z+.1,3)],r=2.4,s=2.5,k=1,cast=1,flick=1))
        if k=='brazier': lights.append(dict(p=[x,1.1,z+.1],r=3.0,s=3.1,k=1,cast=1,flick=1,flame=[x,1.08,z]))
    # --- authored things
    for p in A.get('props',[]): k,x,z=p[:3]; yaw=p[3] if len(p)>3 else 0; s=p[4] if len(p)>4 else 1; put(k,x,z,yaw,s,s,s,p[5] if len(p)>5 else {'pylon':3.6,'tree':4,'tree_b':4,'great_spit':2,'dry_cup':2,'statue_a':3,'statue_b':3,'well':2}.get(k,0))
    unlit=[q['at'] for q in geo.get('props',[]) if q['mesh']=='wayside_shrine']
    for l in A.get('lights',[]):
        if 'candles' in l and any(np.hypot(l['candles'][0]-x,l['candles'][1]-z)<2 for x,z in unlit): continue
        if 'candles' in l: c=l['candles']; cluster(c[0],c[1],int(c[2]),c[3] if len(c)>3 else .35,c[4] if len(c)>4 else 0,l.get('line',False))
        elif 'lantern' in l:
            x,z,s=l['lantern']; put('lantern',x,z,0 if s>0 else 180); lights.append(dict(p=[round(x+.42*s,3),1.25,round(z+.1,3)],r=2.4,s=2.5,k=1,cast=1,flick=1))
        elif 'brazier' in l: x,z=l['brazier']; put('brazier',x,z); lights.append(dict(p=[x,1.1,z+.1],r=l.get('r',3.0),s=3.1,k=1,cast=1,flick=1,flame=[x,1.08,z]))
        else: lights.append({**dict(k=1,cast=0,flick=0),**l})
    if wide: import openland; return finish(locals(),openland.build(A,geo,name,walk,at,sd,X0,Z0,WX,WZ,place,lights,put,cluster))
    # the floor, moonlight and fog are painted in the game, from this (view/painter.rs)
    f=A.get('fog',{}); more={}
    if room:
        more=dict(homes=[list(b) for b in room['beams']]); courts=[dict(rect=list(r),floor=f) for r,f in room.get('floors',())]+courts
        halls.swap(name,place)
    return finish(locals(),dict(**more,ground=dict(seed=dice(name),courts=[dict(rect=c['rect'],floor=c.get('floor','slab')) for c in courts],features=A.get('features',{}),wetness=A.get('wetness',.05),**(dict(worn=halls.worn(name,geo)) if room else {}),windows=[dict(x=w['x'],z=w['z'],n=w.get('n',3),w=w.get('w',1.36),h=w.get('h',4.5)) for w in A.get('windows',[])],fog=dict(inner=f.get('inner',3.2),outer=f.get('outer',.2),amount=f.get('amount',1.)))))
if __name__=='__main__':
    S_=HERE+'../../godot/assets/areas/'
    for f in (sys.argv[1:] or sorted(os.listdir(S_))):
        if f.endswith('.json'): build(f if os.path.isabs(f) else S_+f)
