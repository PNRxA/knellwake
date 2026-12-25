"""Open maps by daylight, laid out with the map tool (`ground`, `paths`, `masses`, `hedges`; act 2): says it in the words of land.py, so that the game paints
it like Rowanfall (crates/client/src/view/painter/land.rs). A drove is a wide band of short grass, trodden in many narrow lines that cross each other."""
import zlib
import numpy as np
import land,openland
# low sun in the west, long shadows; nothing here is dark
DAY=dict(rowan_inn=dict(title='The Rowan Inn',moon=[-.74,.47,-.48],margin=[9,11,9,7],look=dict(moon_tint=[1.0,.86,.55],fog_color=[.90,.75,.50],shaft_color=[0,0,0]),fog=dict(inner=0.,outer=9.,amount=.7),weather=dict(straw=14)),
    drove_road=dict(moon=[-.74,.47,-.48],margin=[11,13,11,7],look=dict(moon_tint=[1.0,.86,.55],fog_color=[.90,.75,.50],shaft_color=[0,0,0]),fog=dict(inner=0.,outer=9.,amount=.7)))
BAY=2.25
def day(name,A):
    for k,v in DAY.get(name,{}).items(): A.setdefault(k,v)
    return name in DAY
def build(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz):
    if name=='rowan_inn': return inn(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz)
    r=np.random.default_rng(zlib.crc32(name.encode())+int(A.get('seed',0))); WX=W/land.PX; WZ=H/land.PZ; f=lambda x,z:float(at(sd,x,z)); n2=lambda *v:[round(float(x),2) for x in v]
    inside=lambda p,x,z:bool(inpoly(p,np.array([x]),np.array([z]))[0]); masses=[(m['kind'],np.array(shape(m['shape']),float)) for m in A.get('masses',[])]
    what=lambda x,z:next((k for k,p in masses if p[:,0].min()<=x<=p[:,0].max() and p[:,1].min()<=z<=p[:,1].max() and inside(p,x,z)),'rim')
    # ---------------------------------------------------------------- ways: the lines of a drove, and single ones
    droves=[(np.array(p['points'],float),p['width'],p['kind']) for p in A.get('paths',[])]; earth=[]; mud=[]; lines=[]
    for g in A.get('ground',[])[1:]:
        s=g['shape']
        if g['kind']=='drove' and 'wall' in s: x0,z0,x1,z1,w=s['wall']; droves.append((np.array([[x0,z0],[x1,z1]],float),w,'drove'))
        if g['kind'] in('mud','earth','cobble'):
            if 'circle' in s: (earth if g['kind']=='earth' else mud).append([s['circle'][:2],s['circle'][2]])
            elif g['kind']=='cobble': p=np.array(shape(s),float); A.setdefault('courts',[]).append(dict(rect=[*n2(*p.min(0)),*n2(*p.max(0))],floor='yard'))
            else:
                p=np.array(shape(s),float); (x0,z0),(x1,z1)=p.min(0),p.max(0); w=min(x1-x0,z1-z0); long=(x1-x0)>(z1-z0); lines.append((np.array([[x0+w/2-.1,(z0+z1)/2],[x1-w/2+.1,(z0+z1)/2]] if long else [[(x0+x1)/2,z0+w/2-.1],[(x0+x1)/2,z1-w/2+.1]]),w*1.05))
    bands=[]; tracks=[]
    for i,(P,w,kind) in enumerate(droves):
        t=np.concatenate([[0],np.cumsum(np.hypot(*np.diff(P,axis=0).T))]); u=np.arange(0,t[-1]+.6,.9); c=np.stack([np.interp(u,t,P[:,0]),np.interp(u,t,P[:,1])],1); d=np.gradient(c,axis=0); d/=np.hypot(*d.T)[:,None]+1e-9; m=np.stack([-d[:,1],d[:,0]],1)
        if kind!='drove': lines.append((c,w)); continue
        bands.append([np.round(c,2).tolist(),round(float(w)+1.2,2)]); n=max(2,int(round((w+1.)/1.9)))
        for j in range(n):       # cattle go one behind the other, and never quite where the last herd went
            o=(j-(n-1)/2)*1.9; off=o+.75*np.sin(u*.19+j*2.1+i)+.22*np.sin(u*.53+j*1.3); tracks.append([n2_(c+m*off[:,None]),round(float(r.uniform(.42,.85)),2)])
    A.setdefault('features',{})['paths']=[dict(via=n2_(c),w=round(w,2)) for c,w in lines]+[dict(via=[[x,z],[x+.4,z]],w=1.7*R) for (x,z),R in earth+mud]
    geo=dict(geo,patches=[dict(kind='stubble',shape=g['shape']) for g in A['ground'] if g['kind']=='stubble'],water=[dict(poly=m['shape']['poly']) for m in A.get('masses',[]) if m['kind']=='water'] or geo.get('water',[]))
    A['north']=A['south']=A['side']='none'; D=land.build(A,geo,name,out,walk,[],shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz); L=D['ground']['land']; L['droves']=bands; L['tracks']=tracks
    # ---------------------------------------------------------------- hedges, copses, the rim
    hedge=lambda xa,za,xb,zb,h:L['hedges'].append(n2(xa,za,xb,zb,h)); tuft=lambda x,z,n,sp,dry:L['tufts'].append(n2(x,z)+[int(n),round(float(sp),2),int(dry)])
    for h in A.get('hedges',[]):
        x0,z0,x1,z1,t=h['shape']['wall']; hedge(x0,z0,x1,z1,2.0); n=int(np.hypot(x1-x0,z1-z0)/4)
        for i in range(n):
            u=(i+r.random())/n; x,z=x0+(x1-x0)*u,z0+(z1-z0)*u; s=r.choice([-1,1]); e=np.array([z1-z0,x0-x1])/np.hypot(x1-x0,z1-z0)*1.35*s
            if f(x+e[0],z+e[1])>.3: put('cow_parsley',x+e[0],z+e[1],int(r.integers(360)),*[round(r.uniform(.85,1.08),2)]*3)
    trees=[(t[0],t[1]) for t in L['trees']]
    for j,z in enumerate(np.arange(Z0+1,Z0+WZ-1,1.55)):
        for x in np.arange(X0+1+(j%2)*.85,X0+WX-1,1.7):
            x_,z_=x+r.uniform(-.3,.3),z+r.uniform(-.25,.25); d=f(x_,z_)
            if not -4.8<d<-.55: continue
            k=what(x_,z_)
            if k in('building','water'): continue
            front=max(f(x_,z_-u) for u in(1.2,2.2,3.2))>0; a=r.uniform(-.5,.5); e=(.85*np.cos(a),.85*np.sin(a)); hedge(x_-e[0],z_-e[1],x_+e[0],z_+e[1],r.uniform(.75,.95) if front else r.uniform(1.15,1.5) if d>-1.3 else r.uniform(1.7,2.3))
            if d<-1.6 and not front and r.random()<.30 and all(np.hypot(x_-a_,z_-b_)>3.3 for a_,b_ in trees):
                trees.append((x_,z_)); s=r.uniform(.8,1.12); m='rowan_a' if r.random()<.7 else 'rowan_b'; put(m,x_,z_,int(r.integers(360)),*[round(s,2)]*3); L['trees'].append(n2(x_,z_,s)+[int(m=='rowan_a')])
    for k,p in masses:                       # no copse without a tree in it
        if k!='thicket' or any(inside(p,*t) for t in trees): continue
        g=[(f(x,z),x,z) for x in np.arange(p[:,0].min()+.5,p[:,0].max(),.7) for z in np.arange(p[:,1].min()+.5,p[:,1].max(),.7) if inside(p,x,z)]; _,x,z=min(g); put('rowan_a',x,z,20,.95,.95,.95); L['trees'].append(n2(x,z,.95)+[1]); trees.append((x,z))
    # ---------------------------------------------------------------- a cottage whose roof has gone: walls all round, a birch in the parlour
    for k,p in masses:
        if k!='building': continue
        q_=[]
        for a,b in zip(p,np.roll(p,-1,0)):       # along every edge, a little within
            L_=float(np.hypot(*(b-a)))
            if L_<.5: continue
            c=(a+b)/2; m=np.array([(b-a)[1],-(b-a)[0]])/L_; m=-m if inside(p,*(c+m*.4)) else m; c=c-m*.32; n=max(1,round(L_/BAY)); s=L_/n/BAY; t=(b-a)/L_
            if any(abs(c[0]-o[0])<1.3*(abs(t[0])<.5)+L_*.4*(abs(t[0])>.5) and abs(c[1]-o[1])<1.3*(abs(t[0])>.5)+L_*.4*(abs(t[0])<.5) and o[2]==(abs(t[0])>.5) for o in q_): continue      # (thin pieces have one wall, not two)
            q_.append((c[0],c[1],abs(t[0])>.5)); L['walls'].append(n2(*(a-m*.32),*(b-m*.32),1.5 if m[1]<.5 else .8))
            for i in range(n):
                x,z=a+(b-a)*(i+.5)/n-m*.32
                if abs(t[0])<.5: put('dry_side' if i%2 else 'dry_side_b',x,z,0,1.2,round(r.uniform(1.1,1.6),2),s,1.0)
                elif m[1]<0: put('dry_b' if i%2 else 'dry',x,z,0,s,round(r.uniform(1.4,1.9),2),1.2,1.7)
                else: put('dry_low_b' if i%2 else 'dry_low',x,z,0,s,round(r.uniform(1.,1.4),2),1.2)
        for q in p:                              # a corner stone wherever two walls meet
            m=q-p.mean(0); put('dry_post',q[0]-.3*np.sign(m[0]),q[1]+(.3 if m[1]<0 else .0),0,1.2,round(r.uniform(1.1,1.5),2),1.15)
        for x0,z0,x1,z1 in openland.rects(p):
            if x1-x0<3 or z1-z0<1.9: continue
            [tuft(r.uniform(x0+.8,x1-.8),r.uniform(z0+.8,z1-.6),6,.4,r.random()<.4) for _ in range(int((x1-x0)*(z1-z0)/2.2))]
        c=p.mean(0)
        if np.ptp(p[:,0])>3.5 and np.ptp(p[:,1])>3.5 and inside(p,*c): put('rowan_b',*c,40,.8,.8,.8); L['trees'].append(n2(*c,.8)+[0])
    # ---------------------------------------------------------------- what lies about, and what one remembers
    taken=[(p['at'][0],p['at'][1],p.get('r',.4)+.3) for p in geo.get('props',[])]; free=lambda x,z,m:all((x-a)**2+(z-b)**2>(m+c)**2 for a,b,c in taken)
    way=[np.array(p['at'],float) for p in A.get('pieces',[])][:6]; openland.wayside(name,A,geo,place,lights,f,free,taken,r,X0,Z0,WX,WZ,put,[p for p,w,k in droves if len(p)>2],way)
    for c,w in tracks[::2]:
        for i in range(6,len(c)-2,31):
            x,z=np.array(c[i])+r.normal(0,.5,2)
            if f(x,z)>.6: put('ribbon_lost' if r.random()<.2 else 'straw_blown',x,z,int(r.integers(-30,30)))
    print(len(tracks),'tracks',len(L['hedges']),'bushes',len(L['trees']),'trees'); return D
def n2_(c): return [[round(float(x),2),round(float(z),2)] for x,z in c]

def inn(A,geo,name,out,walk,runs,shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz):
    """The Rowan Inn: a yard, a taproom and a barn that are open to the south, and a roof that is mended step by step (`grows`: from how many places on)"""
    r=np.random.default_rng(21); n2=lambda *v:[round(float(x),2) for x in v]; WX=W/land.PX; WZ=H/land.PZ; f=lambda x,z:float(at(sd,x,z))
    YARD,TAP,BARN=(0,12,38,30),(4,-5,22,8),(24,-4,38,9); A['courts']=[dict(rect=[9.5,12.4,31,24.6],floor='yard'),dict(rect=list(TAP),sun=.50)]; A['north']=A['south']=A['side']='none'
    A.setdefault('features',{})['paths']=[dict(via=[[-8,21],[0,21],[10,20],[13,16],[13,9]],w=1.6),dict(via=[[13,16],[20,23],[30,24],[38,24],[46,24]],w=1.8),dict(via=[[31,24],[31,9]],w=1.6)]
    D=land.build(A,geo,name,out,walk,[],shape,at,sd,ok,q,X,Z,S,X0,Z0,W,H,place,lights,wicks,put,inpoly,cx,cz); L=D['ground']['land']; L['feet']=[q for q in L['feet'] if not any(a<q[0]<c and b<q[1]<d for a,b,c,d in(TAP,BARN))]; L['floors']=[[*TAP,0],[11,8,15,12.2,0],[*BARN,1],[29,9,33,12.2,1]]
    hedge=lambda xa,za,xb,zb,h:L['hedges'].append(n2(xa,za,xb,zb,h)); shade=lambda xa,za,xb,zb,h:L['walls'].append(n2(xa,za,xb,zb,h))
    def row(ms,x0,x1,z,occl=0,**k): n=max(1,round((x1-x0)/BAY)); [put(ms[i%len(ms)],x0+(i+.5)*(x1-x0)/n,z,0,(x1-x0)/n/BAY,1,1,occl) for i in range(n)]
    def col(ms,x,z0,z1): n=max(1,round((z1-z0)/BAY)); [put(ms[i%len(ms)],x,z0+(i+.5)*(z1-z0)/n,0,1,1,(z1-z0)/n/BAY) for i in range(n)]
    row(['inn_shelf','inn_window_d','inn_wall','inn_wall','inn_wall','inn_window_d','inn_pegs','inn_window_d'],4,22,-5.12,2.6); col(['inn_side'],3.86,-5,8); col(['inn_side'],22.14,-5,8); row(['inn_rail'],4,11,8.28); row(['inn_rail'],15,22,8.28)
    row(['barn'],24,38,-4.2,3.4); col(['inn_side'],23.86,-4,9); col(['inn_side'],38.14,-4,9); row(['inn_rail'],24,29,9.28); row(['inn_rail'],33,38,9.28)
    shade(4,-5.1,22,-5.1,2.6); shade(24,-4.1,38,-4.1,3.2); shade(3.9,-5,3.9,8,.9); shade(23.9,-4,23.9,9,.9)
    for x0,x1 in ((0,11),(15,29),(33,38)): row(['dry_low','dry_low_b'],x0,x1,11.72); shade(x0,11.7,x1,11.7,.6)
    for x in (10.9,15.1,28.9,33.1): put('gatepost',x,11.75,0,.8,.75,.8)
    for x,g in ((-.26,(19.4,22.6)),(38.26,(22.4,25.6))): col(['dry_side','dry_side_b'],x,12,g[0]); col(['dry_side_b','dry_side'],x,g[1],30); [put('gatepost',x,z,0,1.1,1.1,1.1) for z in g]; shade(x,12,x,g[0],.85); shade(x,g[1],x,30,.85); put('dry_post',x,30.1); put('dry_post',x,11.9)
    row(['dry_low','dry_low_b'],0,38,30.24); shade(0,30.2,38,30.2,.6)
    for x in np.arange(.8,38,1.1):       # flowers between the house and the wall, a hedge behind everything
        for z in (9.6,10.7):
            if not(10.4<x<15.6 or 28.4<x<33.6) and r.random()<.75: L['tufts'].append(n2(x+r.uniform(-.3,.3),z+r.uniform(-.3,.3))+[int(r.integers(4,9)),.4,int(r.random()<.3)])
    [put('cow_parsley',x,z,int(r.integers(360))) for x,z in ((2.6,10.2),(8.2,9.9),(17.6,10.3),(26.4,10.6),(36.2,10.3))]; [put('flower_tub',x,z,0,.8,.8,.8) for x,z in ((3.0,9.3),(19.8,9.4))]
    hedge(-7,-7.6,43,-7.6,2.2); hedge(-6,-7,-6,18.5,1.6); hedge(-6,24,-6,33,1.6); hedge(44,-7,44,21,1.8); hedge(44,27,44,33,1.6); hedge(-6,33.4,44,33.4,.9)
    for x,z,s in ((-3.4,-3,1.05),(-3.2,5.5,.95),(41,1.5,1.),(41.2,12,.95),(-3.,28.5,.9),(1,-9.5,1.1),(12,-9.8,1.),(23,-9.4,1.1),(34,-9.6,1.)): m='rowan_a' if r.random()<.75 else 'rowan_b'; put(m,x,z,int(r.integers(360)),s,s,s); L['trees'].append(n2(x,z,s)+[int(m=='rowan_a')])
    for k in ([('stool',9.0,2.9),('stool',12.1,1.4),('stool',11.2,3.7),('stool',16.2,3.4),('stool',18.6,1.3),('stool',7.8,-1.8),('stool',7.8,.4),('rug',13.4,-1.6),('basket',19.0,-2.6),('basket',5.0,6.9),('herbs',18.4,-4.75),('bench',17.4,6.6),('straw_blown',30,1.4),('straw_blown',34.4,3.6),('straw_blown',26.6,5.4),('straw_blown',31.2,8.2),('straw_blown',8.2,15.6),('sheaf',36.8,7.8),('sheaf',36.0,8.3),('basket',25.2,8.1),('ribbon_lost',30.6,14.4)]): put(k[0],k[1],k[2],int(r.integers(-30,30)))
    lights+=[dict(p=[13,.9,-2.6],r=5.4,s=2.6,k=1,cast=0,flick=1),dict(p=[20.6,.8,-2.4],r=2.6,s=2.2,k=1,cast=0,flick=1)]
    # the roof: (mesh, x, z, yaw, from, to)
    G=[]; w=18/8
    for i in range(8):
        x=4+(i+.5)*w; old=i in(0,1,7); G.append(['roof_rafters',x,-5.1,0,0 if i in(2,6) else 1+i%2,99]) if not old else G.append(['roof_old',x,-5.1,0,0,6]); a=2+(i%3>0)+(i>4) if not old else 6; G.append(['roof_laths',x,-5.1,0,a if not old else 6,99]); G.append(['roof_thatch',x,-5.1,0,(4+(i>3)) if not old else 7-(i>1),99])
    for x,n in ((6.25,5),(19.75,6),(10.75,7),(15.25,7)): G.append(['garland',x,-4.72,0,n,99])      # along the wall: nothing hangs before those who walk there
    # and the yard fills with the roof: what stands in it is low, what is tall stands in the garden between house and wall
    for k,x,z,t,n,to in (('straw_blown',16.4,23.6,20,0,3),('straw_blown',26.2,18.4,-10,0,2),('fallen_cross_',0,0,0,0,0),('straw_blown',7.4,17.4,8,0,4),('straw_blown',30.4,26.6,40,0,3),
        ('flour_sacks',12.4,28.3,8,1,99),('apple_crates',12.2,26.4,-14,2,99),('basket',14.0,27.6,0,2,99),('wash_line',20.4,10.0,2,2,99),('basket',23.2,10.9,0,2,99),
        ('hopscotch',17.0,27.6,-24,4,99),('playthings',27.6,26.0,18,4,99),('pumpkins',18.6,12.35,0,5,99),('pumpkins',30.9,28.9,170,5,99),('apple_crates',35.6,27.9,30,5,99),('flour_sacks',28.0,14.6,-6,5,99),('cat_asleep',22.6,13.0,0,6,99),
        ('flower_tub',4.6,16.2,0,6,99),('flower_tub',37.0,18.8,0,6,99),('bunting',3.0,11.3,0,7,99),('bunting',7.6,11.3,0,7,99),('bunting',17.6,11.3,0,7,99),('bunting',22.2,11.3,0,7,99),('bunting',26.6,11.3,0,7,99),('sheaf',1.4,26.6,12,3,99),('sheaf',1.2,27.3,-9,3,99),('sheaf',1.9,27.8,30,3,99)):
        if to>n: G.append([k,x,z,t,n,to])
    for p_ in geo.get('props',[]):
        if p_['mesh']=='yard_table': G.append(['table_feast',*p_['at'],p_.get('yaw',0),3,99])
    put('flower_bed',24,28); [put('ribbon_lost',x,z,t) for x,z,t in ((3.6,24.2,20),(33.2,27.0,-30))]; [put('cow_parsley',x,z,int(r.integers(360))) for x,z in ((.9,13.6),(1.2,29.2),(6.4,29.3),(19.4,29.4),(29.4,29.4),(37.2,20.4),(37.3,29.4),(.8,18.4))]
    D['hens']=[[x,z,n] for x,z,n in ((15.0,22.6,1),(16.2,23.4,1),(14.2,24.0,1),(29.2,20.6,3),(30.3,21.4,3),(7.0,24.6,5),(8.1,25.2,5),(32.8,24.8,6))]
    G.append(['harvest_wreath',13,-4.35,0,7,99]); D['grows']=[[g[0],*n2(*g[1:4]),g[4],g[5]] for g in G]; return D
