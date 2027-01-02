"""Open maps (`ground`, `paths`, `masses` in the looks): puts something on every hole in the ground and along the rim, and hands the rest to the painter in
the game (crates/client/src/view/painter.rs). Nothing solid stands further than 0.3 m outside of its hole."""
import heapq
import numpy as np
from kit import dice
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
# Places with walls instead of thorn: what stands to the north (bays, some of them rarer), low to the south, at the sides, and where it would hide too much
WALLED=dict(
 hollow_elm=dict(north=['elm_in'],south='elm_in_low',side='elm_in_low',low='elm_in_low',high=2.4),
 cloister=dict(north=['bay','bay_l','bay','bay_ivy','bay'],south='parapet',side='sidewall',low='ruin',high=3.0),
 scriptorium=dict(north=['shelf','shelf','shelf_b','shelf','shelf_c'],south='shelf_low',side='shelf_side',low='shelf_low',high=3.3,glass=5),
 undercroft=dict(north=['vault_wall','vault_wall','vault_wall_b','vault_wall','vault_wall_c'],south='vault_low',side='vault_side',low='vault_low',high=2.8),
 high_table=dict(north=['far_wall'],south='parapet',side='sidewall',low='ruin',high=3.4))
# what the same word means there: boards among the books, red tiles where one cooks
# More moon in the dark parts of the Almonry, but nowhere within 14 m of a pack: there a pale floor would flash with every stroke.
RENTS=[(173,151),(151,149),(189,119),(133,143),(181,101),(181,39),(117,149),(86,10),(165,135),(29,149),(7,55),(141,127),(149,8),(12,79),(165,95),(93,143),(125,101),(67,143),(61,119),(149,79),(61,45),(117,63),(125,7),(37,77),(77,63),(45,31),(117,31),(61,79),(76,23),(187,71),(157,39),(37,9),(29,47),(87,39),(37,126),(109,111),(51,63),(29,95),(13,39),(85,111)]
FLOOR=dict(scriptorium=dict(flagstone='plank'),almonry=dict(flagstone='tile'))
SWAP=dict(scriptorium=dict(column='oak_post',lantern='candle_stand'),undercroft=dict(column='vault_pillar'),almonry=dict(column='oak_post'))
def inner_wall(name,x0,z0,x1,z1,t):       # a wall that stands free on such a map: (mesh, x, z, yaw, sx, sy, sz, height) ...
    if name in('cloister','scriptorium','graveyard','high_table','undercroft'): import cloisters,stacks,graves,hightable,undercroft; return dict(cloister=cloisters,scriptorium=stacks,graveyard=graves,high_table=hightable,undercroft=undercroft)[name].standing(x0,z0,x1,z1,t)
    L=np.hypot(x1-x0,z1-z0); n=max(1,round(L/BAY)); yaw=float(np.degrees(np.arctan2(-(z1-z0),x1-x0))); yaw=(yaw+90)%180-90; up=abs(yaw)>58; out=[]
    if name=='almonry' and abs(yaw)<4 and round(z0,1) in(16,49,63.4,117):      # the north sides of pantry, kitchens, inner gate and hall
        return [(['oh_bay','oh_bay_d','oh_bay_c','oh_bay_b','oh_bay_d','oh_bay','oh_bay_b','oh_bay_c','oh_bay','oh_bay_b','oh_bay_d'][(i+int(x0))%11] if max(x0,x1)<150 else ['oh_bay_b','oh_bay_c','oh_bay_b','oh_bay_d'][(i+int(x0))%4],x0+(x1-x0)*(i+.5)/n,z0+.1,0,L/n/BAY,1,1,2.2) for i in range(n)]
    return None
def of_stone(h): x0,z0,x1,z1,_=h['shape']['wall']; return int(x0*3+z0*7+x1)%5>2      # the Almonry's yards: some have a wall of field stones round them, the others a hedge
def wayside(name,A,geo,place,lights,walkm,free,taken,r,X0,Z0,WX,WZ,put,ps,way):
    # no picture without something to remember: wherever a way shows only ground for a screen's width, something lies beside it
    SMALL={'tuft','stones','gravelight','offering','lamp_hang','parapet','parapet_b','vault_low','shelf_low','thorn_low','candle_stand','lantern','post'}
    if name in('drove_road','orchards','mill_brook','rowanfall','rookery','threshing_hill','tithe_barn'): SMALL|={'reeds','lilies','bridge_post','smudge_pot'}|{'vane_post','stump','milestone_field','straw_blown','ribbon_lost','cow_parsley','salt_lick','gatepost','dry_post'}
    SIZE=dict(eel_basket=.8,jug_heap=.8,pumpkins=.9,apple_crates=.9,playthings=1.0,flour_sacks=.8,hat=.4,thatch_pile=1.2,yoke_rack=1.0,salt_lick=.4,flower_tub=.5,feather_heap=.5,nest_low=.8,fallen_tree=2.6,camp=1.4,broken_cart=1.8,fallen_cross=1.3,pilgrim_pack=1.1,wall_stub=1.8,ox_bones=1.5,crock_broken=.9,habit_heap=1.6,garden_plot=1.4,angel_down=1.5,chalk_ring=1.3,table_laid=1.2,bowls_tied=1.2,book_drift=1.2,lectern_down=1.3,skull_heap=1.1)
    # what happened there; each of them twice at the most
    LIE=[(k_,SIZE[k_]) for k_ in dict(
        rowanfall='playthings apple_crates flour_sacks hat broken_cart pumpkins table_laid jug_heap pilgrim_pack',rookery='fallen_tree feather_heap camp hat ox_bones pilgrim_pack broken_cart nest_low wall_stub playthings',
        threshing_hill='broken_cart ox_bones hat pumpkins camp wall_stub flour_sacks pilgrim_pack table_laid fallen_tree',
        tithe_barn='flour_sacks hat playthings jug_heap apple_crates pilgrim_pack camp_cold table_laid pumpkins'.replace('camp_cold ',''),
        orchards='apple_crates hat broken_cart playthings camp fallen_tree table_laid pumpkins flour_sacks wall_stub pilgrim_pack ox_bones',mill_brook='eel_basket flour_sacks jug_heap camp fallen_tree playthings pilgrim_pack table_laid broken_cart wall_stub hat ox_bones',
        drove_road='broken_cart hat ox_bones camp fallen_tree apple_crates pilgrim_pack table_laid wall_stub playthings flour_sacks pumpkins',scriptorium='book_drift lectern_down chalk_ring pilgrim_pack habit_heap',undercroft='skull_heap chalk_ring crock_broken habit_heap bowls_tied pilgrim_pack angel_down',
        high_table='bowls_tied angel_down wall_stub crock_broken habit_heap camp chalk_ring broken_cart pilgrim_pack',cloister='habit_heap garden_plot angel_down table_laid fallen_tree chalk_ring bowls_tied wall_stub broken_cart camp fallen_cross pilgrim_pack crock_broken',
        almonry='table_laid garden_plot broken_cart pilgrim_pack fallen_tree wall_stub habit_heap camp fallen_cross bowls_tied ox_bones',graveyard='angel_down fallen_tree fallen_cross pilgrim_pack chalk_ring wall_stub camp broken_cart ox_bones crock_broken bowls_tied').get(name,'fallen_tree camp broken_cart fallen_cross pilgrim_pack wall_stub ox_bones crock_broken table_laid bowls_tied').split()]
    seen=[(q[1],q[2]) for q in place if q[0] not in SMALL and not q[0].startswith('grave_')]; lain=[]; stops=[]
    for a,b in zip(way,way[1:]): stops+=[a+(b-a)*u for u in np.arange(0,1,4/max(np.hypot(*(b-a)),4))]
    for P_ in ps: stops+=list(P_[::2])
    # and the way somebody really goes, from the start to the nearest place, from there to the next one, and so on
    ok1=np.array([[walkm(X0+i+.5,Z0+j+.5)>.6 for i in range(int(WX))] for j in range(int(WZ))])
    def walk_to(a,b):
        near_=lambda p:min((abs(p[0]-X0-.5-i)+abs(p[1]-Z0-.5-j),j,i) for j in range(ok1.shape[0]) for i in range(max(0,int(p[0]-X0)-9),min(ok1.shape[1],int(p[0]-X0)+10)) if ok1[j,i])[1:]
        s_,e_=near_(a),near_(b); dist={s_:0}; back={}; h=[(0,s_)]
        while h:
            c,u=heapq.heappop(h)
            if u==e_: break
            for dj,di in((-1,0),(1,0),(0,-1),(0,1),(-1,-1),(-1,1),(1,-1),(1,1)):
                v=(u[0]+dj,u[1]+di)
                if 0<=v[0]<ok1.shape[0] and 0<=v[1]<ok1.shape[1] and ok1[v]:
                    q_=c+np.hypot(dj,di)
                    if q_<dist.get(v,1e9): dist[v]=q_; back[v]=u; heapq.heappush(h,(q_,v))
        o=[e_]
        while o[-1] in back: o.append(back[o[-1]])
        return [np.array([X0+i+.5,Z0+j+.5]) for j,i in o[::-1]]
    todo=[np.array(p['at'],float) for p in A.get('pieces',[])]; now=np.array(geo.get('start',todo[0]),float)
    while todo: nx=min(range(len(todo)),key=lambda i:np.hypot(*(todo[i]-now))); stops=walk_to(now,todo[nx])[::4]+stops; now=todo.pop(nx)
    lanes=[(np.array(q,float),np.array(e,float),w['width']/2) for w in A.get('paths',[]) if w.get('width',9)<6 for q,e in zip(w['points'],w['points'][1:])]
    def trodden(x,z):        # metres to the edge of the next lane, negative on it
        o=9.
        for q,e,h in lanes: d=e-q; t=min(max(((x-q[0])*d[0]+(z-q[1])*d[1])/max(d@d,1e-9),0),1); o=min(o,np.hypot(*(q+d*t-(x,z)))-h)
        return o
    for c in stops:
        if any(abs(c[0]-x)<6.0 and -4.9<z-c[1]<4.4 for x,z in seen): continue
        if any(m_==13. and np.hypot(c[0]-x,c[1]-z)<m_ for x,z,m_ in taken): continue
        for _ in range(60):
            a,q=r.uniform(0,6.28),r.uniform(1.5,4.2); x,z=c[0]+q*np.cos(a),c[1]+q*np.sin(a)*.8; k,R_=next((o for o in LIE[len(lain)%len(LIE):]+LIE if (o[0] not in('table_laid','broken_cart') or _<22) and sum(l[0]==o[0] for l in lain)<2 and all(np.hypot(l[1]-x,l[2]-z)>42 for l in lain if l[0]==o[0])),(None,0))
            if k is None: continue
            if any(np.hypot(l[1]-x,l[2]-z)<10.5 for l in lain): continue
            if k in('table_laid','broken_cart'):       # nobody fights on a laid table: these stand with their back to a hedge or a wall, where one does not get behind them
                x=c[0]+r.uniform(-3.4,3.4); back=[z_ for z_ in np.arange(c[1]-.4,c[1]-5.4,-.2) if walkm(x,z_)<.62 and walkm(x,z_-.8)<.1]
                if not back or any(np.hypot(l[1]-x,l[2]-back[0])<10.5 for l in lain) or min(walkm(x+dx*R_*.8,back[0]) for dx in(-1,0,1))<.2 or not free(x,back[0],R_*.6): continue
                z=back[0]; turn=int(r.integers(-7,8))
                if k=='table_laid' and (trodden(x,z)<.7 or any('door' in q[0] and abs(q[1]-x)<3.2 and abs(q[2]-z)<2.5 for q in place)):       # nobody lays a table across a lane or before a church door: something small has been put down there
                    k,R_=dict(cloister='offering').get(name,'bread_basket'),.4
                    if any(l[0]==k for l in lain): break      # (one is enough)
                put(k,x,z,turn); lain.append((k,x,z,turn,R_)); seen.append((x,z)); taken.append((x,z,R_)); break
            if min(walkm(x+dx*R_,z+dz*R_*.6) for dx in(-1,0,1) for dz in(-1,0,1))<.35 or not free(x,z,R_*.75): continue
            turn=int(r.integers(-24,25))+180*int(r.integers(2)); put(k,x,z,turn); lain.append((k,x,z,turn,R_)); seen.append((x,z)); taken.append((x,z,R_))
            if k=='camp': lights.append(dict(p=[round(float(x),2),.4,round(float(z),2)],r=2.6,s=2.3,k=1,cast=0,flick=1))
            if k=='pilgrim_pack': lights.append(dict(p=[round(float(x),2),.4,round(float(z)+.2,2)],r=1.7,s=2.2,k=1,cast=0,flick=1))
            break
    print(len(lain),'things by the wayside',[(k,round(float(x)),round(float(z))) for k,x,z,*_ in lain])

def build(A,geo,name,walk,at,sd,X0,Z0,WX,WZ,place,lights,put,cluster):
    crows=[]
    # a shrine that has to be lit is dark: its candles come with the game
    lights[:]=[l for l in lights if not any(q['mesh']=='wayside_shrine' and np.hypot(l['p'][0]-q['at'][0],l['p'][2]-q['at'][1])<2 for q in geo.get('props',[]))]
    r=np.random.default_rng(dice(name)+int(A.get('seed',0))); roofs=[]; masses=A.get('masses',[])
    poly=lambda m:np.array(m['shape']['poly'],float)
    def inside(p,x,z):
        v=False
        for (ax,az),(bx,bz) in zip(p,np.roll(p,-1,0)):
            if (az>z)!=(bz>z) and x<(bx-ax)*(z-az)/(bz-az)+ax: v=not v
        return v
    solid=[(m['kind'],poly(m)) for m in masses]
    if name=='almonry': solid.sort(key=lambda q:q[0]!='home')      # (its houses stand in the thorn: none grows through their floors)
    def what(x,z):
        for k,p in solid:
            if p[:,0].min()<=x<=p[:,0].max() and p[:,1].min()<=z<=p[:,1].max() and inside(p,x,z): return k
        return 'rim'
    def building(x0,z0,x1,z1,style,door=False,lit=0):
        w,d=x1-x0,z1-z0; k=max(1,round(w/BAY)); s=w/k/BAY; f=z1-.16; h=2.62 if style=='crypt' else 2.92 if style=='house' else 2.02; rise=min(.34*d,1.7); roof='shingles' if style=='hut' else 'slates'; mid=k//2-1 if door and k>1 else -9; roof='shingles' if style=='house' else roof
        for i in range(k):
            x=x0+(i+.5)*w/k
            if style=='crypt':
                if i==mid: put('crypt_door',x0+(i+1)*w/k,f,0,s,1,1,3.2)
                elif i!=mid+1 or mid<0: put('crypt_lit' if (i+lit)%3==1 and lit else 'crypt_wall_b' if r.random()<.3 else 'crypt_wall',x,f,0,s,1,1,2.4)
            elif style=='house': put('house_door' if i==k//2 else 'house_lit' if i%2==0 else 'house',x,f,0,s,1,1,2.6); i%3==1 and roofs.append(['chimney',[round(x,3),round(h+rise*.55,3),round(z1-d*.30,3)],[1,1,1],3.2])
            else: put('hut_door' if i==k//2 else 'hut_wall' if i%2==0 else 'hut_plain',x,f,0,s,1,1,2.0)
            roofs.append([roof if r.random()<.7 or style=='hut' else 'slates_b',[round(x,3),h,round(z1+.12,3)],[round(s,3),round(rise,3),round(d/2+.12,3)],2.6]); roofs.append(['ridge',[round(x,3),round(h+rise*.96,3),round((z0+z1)/2,3)],[round(s,3),1,1],3.0])
        if style=='crypt': put('post',x0+.05,f+.05,0,1.2,1.9,1.2); put('post',x1-.05,f+.05,0,1.2,1.9,1.2)
    # places with a face of their own
    P={p['key']+('' if i==0 else str(i)):p for i,p in enumerate(A.get('pieces',[]))}; key=lambda k:[p for p in A.get('pieces',[]) if p['key']==k]
    near=lambda x,z,k,far:any(np.hypot(p['at'][0]-x,p['at'][1]-z)<far for p in key(k)); wins=[]
    walled=WALLED.get(name); indoors=bool(A.get('indoors')); stone=None
    if name=='cloister': import cloisters as stone      # arcades, walls and houses set by hand (cloisters.py)
    if name=='graveyard': import graves as stone        # field stones, leaning tombs, a broken crypt (graves.py)
    if name=='high_table': import hightable as stone    # great windows, long tables, ribs without a vault (hightable.py)
    if name=='undercroft': import undercroft as stone   # low arches with earth on them, casks, bones stacked like firewood (undercroft.py)
    for k,p in solid:
        if k=='building' and not indoors and not stone:
            all_=rects(p); front=max(all_,key=lambda a:(a[3],a[2]-a[0]))
            for a in all_:
                cx,cz=(a[0]+a[2])/2,a[3]; hut=any(near(cx,cz,k_,13) for k_ in('digger_hut','farm','charcoal')); building(*a,'hut' if hut else (walled or {}).get('building','crypt'),door=not hut and a is front and a[2]-a[0]>=4,lit=1 if near(cx,cz,'mausoleum',12) else 0)
                if near(cx,cz,'mausoleum',12): lights.append(dict(p=[round(cx-(a[2]-a[0])/max(1,round((a[2]-a[0])/BAY))*0,2),1.0,round(cz+1.0,2)],r=3.4,s=2.6,k=1,cast=1,flick=1))
    homes=[]; smoke=[]
    for name_,x,z,yaw,side in A.get('homes',stone.HOUSES if stone else []):      # crooked houses (oldhouses.py): walls and roof are parts of their own; smoke and light where somebody lives
        import oldhouses; h=oldhouses.home(name_); homes.append([name_,x,z,yaw,side])
        for q in h.smoke: X,Z=oldhouses.put((q[0],q[2]),x,z,yaw,side); smoke.append([X,round(float(q[1]),2),Z])
        for a,y,b,rr in h.lamps: X,Z=oldhouses.put((a,b),x,z,yaw,side); lights.append(dict(p=[X,y,Z],r=rr,s=2.3,k=1,cast=0,flick=1))
    for q in geo.get('rails',[]) if homes else []:      # their fences
        x0,z0,x1,z1,t=q['wall']; L=np.hypot(x1-x0,z1-z0); m=max(1,round(L/2.4)); yaw=round(float(np.degrees(np.arctan2(-(z1-z0),x1-x0))),1)
        for i in range(m): u=(i+.5)/m; put(['oh_fence','oh_fence_b','oh_fence_c'][int(r.integers(3))],x0+(x1-x0)*u,z0+(z1-z0)*u,yaw+(180 if abs(yaw)>90 else 0),round(L/m/2.4,3))
    for p in key('lost_chapel') if not stone else ():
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
    for p in place:                   # an oak where the game says a tree of that girth
        if p[0]=='tree' and any(q['mesh']=='tree' and q.get('r',0)>1 and abs(q['at'][0]-p[1])<.1 and abs(q['at'][1]-p[2])<.1 for q in geo.get('props',[])): p[0]='oak'; p[7]=4.5
    for p in place:                   # the same thing under a roof is made of something else
        q=SWAP.get(name,{}).get(p[0])
        if q: p[0]=q; p[7]={'oak_post':1.5,'vault_pillar':1.5}.get(q,0)
    for p in place:
        if p[0]=='haycock': p[0]='haycock_wet'
    for h in A.get('hedges',[]) if not walled else []:
        x0,z0,x1,z1,t=h['shape']['wall']; L=np.hypot(x1-x0,z1-z0); m=max(1,round(L/1.45)); yaw=round(float(np.degrees(np.arctan2(-(z1-z0),x1-x0))),1)
        for i in range(m): u=(i+.5)/m; q=['hedge' if r.random()<.6 else 'hedge_b',x0+(x1-x0)*u,z0+(z1-z0)*u,yaw+int(r.integers(2))*180,round(L/m/1.45,3),round(r.uniform(.72,1.22),2),round(r.uniform(.9,1.05),2),.9]; q[3]=round(q[3]+(q[6]-.975)*80,1); name=='almonry' and of_stone(h) or put(*q)      # (no piece as high as the next, none quite in line)
    if name=='almonry':              # along its edges, where they are straight for a while, somebody has laid field stones; the rest is thorn
        for q in walk:
            q=np.array(q['poly'] if isinstance(q,dict) else q,float); g_=np.random.default_rng(dice(name)+7)
            for a,b in zip(q,np.roll(q,-1,0)):
                L=np.hypot(*(b-a)); t=(b-a)/max(L,1e-6); c=(a+b)/2; m=np.array([t[1],-t[0]]); m=-m if float(at(sd,*(c+m*.5)))>0 else m; n_=max(1,round(L/BAY)); skip=g_.random(n_)
                for i in range(n_ if L>=5.5 else 0):
                    x,z=a+(b-a)*(i+.5)/n_+m*.12
                    if skip[i]<.28 or any(k=='home' and p[:,0].min()-1.3<x<p[:,0].max()+1.3 and p[:,1].min()-1.3<z<p[:,1].max()+1.3 for k,p in solid): continue
                    put('oh_wall' if skip[i]<.68 else 'oh_wall_b',x,z,round(float(np.degrees(np.arctan2(-t[1],t[0])))%180+(skip[i]-.64)*16,1),round(L/n_/BAY,3),1,1,.9)
    for p in key('hay_field'):       # left behind when it began to rain, or when something else began
        x,z=p['at']; q=-1 if p['mirrored'] else 1; put('oh_harrow',x+5.2*q,z+4.4,24*q,.8,.8,.8,.4); crows.append([round(x-3.5*q,2),round(z+3.0,2),7]); crows.append([round(x+2.5*q,2),round(z-6.0,2),5]); [put('sheaf_wet',x+a*q,z+b,int(r.integers(0,360))) for a,b in ((-5.5,-1.5),(-6.3,-.9),(6.4,-2.2))]
    for p in key('lych_foot'):
        x,z=p['at']; put('gatehouse_front',x,z-11,0,1,1,1,6.0); lights.append(dict(p=[x,3.0,round(z-9.6,2)],r=4.6,s=2.9,k=1,cast=1,flick=1)); [lights.append(dict(p=[x+q,1.6,z-8.6],r=3.4,s=2.2,k=1,cast=0,flick=1)) for q in (-2.6,2.6)]
    # everything else that is solid: thorn, with cypresses in it; a ruin has its walls along the edges and thorn within
    n=0; step=1.75
    for j,z in enumerate(np.arange(Z0+.5,Z0+WZ-.5,step*.86)):
        for x in np.arange(X0+.5+(j%2)*step/2,X0+WX-.5,step):
            x_,z_=x+r.uniform(-.32,.32),z+r.uniform(-.28,.28); d=float(at(sd,x_,z_))
            if not -5.6<d<-.42: continue
            k=what(x_,z_)
            if k in('building','home','water','graves') or walled and k!='thicket': continue
            if name=='almonry' and d<-2.1 and (int(round(x/step*2))*7+j*3)%10>2: continue      # (houses stand in it, and far more edge is in a picture than in the lane: behind the first two rows it is thin)
            if any(abs(x_-p['at'][0])<8.6 and -12.6<z_-p['at'][1]<-9.0 for p in key('lost_chapel')): continue
            south=float(at(sd,x_,z_-1.6))>0             # right in front of somebody who stands behind it: stay low
            if k=='ruin' and r.random()<.45:
                if d<-1.4 and r.random()<.35: put(['grave0','grave2','column','drum'][int(r.integers(4))],x_,z_,int(r.integers(-20,20)))
                continue
            low=d>-1.05 or south; m='thorn_low' if low else ['thorn_a','thorn_b','thorn_c'][int(r.integers(3))]; s=r.uniform(.85,1.12) if low else r.uniform(.82,1.08); put(m,x_,z_,int(r.integers(0,360)),round(s,2),round(s*r.uniform(.85,1.15),2),round(s,2),0 if low else 1.3); n+=1
            if d<-1.7 and not south and r.random()<.13: put('cypress' if r.random()<.6 else 'cypress_b',x_+.6,z_-.4,int(r.integers(0,360)),1,1,1,2.6)
            elif d<-1.7 and r.random()<.05: put('tree' if r.random()<.5 else 'tree_b',x_+.5,z_+.3,int(r.integers(0,360)),1,1,1,2.6)
    for k,p in solid:
        if k!='ruin' or stone or name=='scriptorium': continue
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
    if name in('graveyard','high_table','undercroft'): stone.lay(lambda x,z:at(sd,x,z),(X0,Z0,X0+WX,Z0+WZ),put,what,[e['door'] for e in geo.get('exits',[]) if e.get('door')]+[g['wall'] for g in geo.get('gates',[])]); wins+=stone.BEAMS
    elif stone: stone.lay(lambda x,z:at(sd,x,z),(X0,Z0,X0+WX,Z0+WZ),put,cluster,homes,[e['door'] for e in geo.get('exits',[]) if e.get('door')]+[g['wall'] for g in geo.get('gates',[])],[(c.get('north'),c['rect']) for c in A.get('courts',[])],[m['shape']['poly'] for m in masses if m['kind']=='water'],wins)
    elif name=='scriptorium': import stacks; stacks.lay(A,lambda x,z:at(sd,x,z),(X0,Z0,X0+WX,Z0+WZ),put,[e['door'] for e in geo.get('exits',[]) if e.get('door')],wins,lights)
    elif walled:                     # every edge of the free ground gets its wall
        free_=lambda x,z:float(at(sd,x,z))>0; edges=[]
        rings=[np.array(q['poly'] if isinstance(q,dict) else q,float) for q in walk]+[p for k,p in solid if k not in('water','thicket') and not(k=='building' and not indoors)]
        for q in rings if name!='hollow_elm' else []:      # (that one is round, area.py has done it)
            for a,b in zip(q,np.roll(q,-1,0)):
                L=np.hypot(*(b-a)); t=(b-a)/max(L,1e-6); c=(a+b)/2; m=np.array([t[1],-t[0]])
                if L<.5 or free_(*(c+m*.5))==free_(*(c-m*.5)): continue
                if free_(*(c+m*.5)): m=-m                       # points into the solid
                edges.append((a,b,m,L))
        for a,b,m,L in edges:
            n_=max(1,round(L/BAY)); s=L/n_/BAY
            for i in range(n_):
                x,z=a+(b-a)*(i+.5)/n_; rr=int(r.integers(1000))
                if m[1]<-.8:
                    thin=any(free_(x,z-q) for q in(1.3,2.2,3.1))
                    if thin: put(walled['low'],x,z-.22,0,s,.62 if walled['low']=='ruin' else 1,1,.9); continue
                    if walled.get('glass') and n_>=3 and i==n_//2 and rr%10<6: put('glass',x,z-.25,0,s,1,1,4.4); lights.append(dict(p=[round(x,2),1.0,round(z+.9,2)],r=2.7,s=2.2,k=5,cast=1,flick=0)); wins.append(dict(x=round(x-.3,2),z=round(z+1.4,2),n=2,w=1.15,h=4.8)); continue
                    here=next((c.get('north') for c in A.get('courts',[]) if c['rect'][0]-1<x<c['rect'][2]+1 and abs(z-c['rect'][1])<1.5),None)      # the old courts keep the walls they had
                    if here=='glass' and i%2: put('glass',x,z-.25,0,s,1,1,4.4); lights.append(dict(p=[round(x,2),1.0,round(z+.9,2)],r=2.7,s=2.2,k=5,cast=1,flick=0)); wins.append(dict(x=round(x-.3,2),z=round(z+1.4,2),n=2,w=1.15,h=4.8)); continue
                    if here=='ruin': put('ruin' if rr%2 else 'ruin_b',x,z-.1,0,s,1,1,1.3); continue
                    if here=='ossuary': put('ossuary' if i%2 else 'ossuary_b',x,z-.25,0,s,1,1,2.7); continue
                    if name=='cloister':
                        put(walled['north'][rr%len(walled['north'])],x,z-.42,0,s,1,1,3.0); free_(x,z-3.2) or put('rear_skulls' if rr%4==0 else 'rear',x,z-2.3,0,s)
                        if i and i%3==0: cluster(x-s*BAY/2,z+.05,int(r.integers(4,7)),.34)
                        continue
                    put(walled['north'][rr%len(walled['north'])],x,z-(.42 if name=='high_table' else .14),0,s,1,1,walled['high'])      # (its buttresses stand half a metre out)
                    if walled.get('roof'): roofs.append([walled['roof'],[round(x,3),2.92,round(z-.02,3)],[round(s,3),1.35,2.1],3.2]); roofs.append(['ridge',[round(x,3),4.22,round(z-2.1,3)],[round(s,3),1,1],3.4]); rr%4==0 and roofs.append(['chimney',[round(x,3),3.5,round(z-1.3,3)],[1,1,1],3.6])
                elif m[1]>.8: put(walled['south'],x,z+.24,0,s,1,1,0)
                else: put(walled['side'],x+np.sign(m[0])*.26,z,0,1,.62 if walled['side']=='shelf_side' else 1,s,.6)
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
    small=0; taken=[(q[1],q[2],.9) for q in place if q[0] in('grave0','grave1','grave2','tomb','statue_a','statue_b','tree','tree_b','yew','lantern','brazier','coffin','coffin_open','well','cart','column')]
    free=lambda x,z,m:all((x-a)**2+(z-b)**2>(m+c)**2 for a,b,c in taken)
    # burying places: rows, more or less crooked, each with a habit of its own
    KIND=[['grave_s0','grave_s1','grave_s2','grave_s3','grave_s0','grave_broken'],['grave_kerb','grave_kerb','grave_s2','grave_fence','grave_s1'],['grave_cross','grave_cross','grave_wire','grave_sunk','mound'],['grave_sunk','grave_broken','grave_s3','grave_s1','slab_down'],['grave_fresh','grave_cross','grave_fresh','mound_b']]
    plots=[]; mounds=[]
    theirs=[q for q in geo.get('props',[]) if q['mesh'].startswith('grave_')]      # the stones that are solid stand in the map; here come the mounds before them, and what is low
    for q in place:                   # no kerb and no railing round two stones that stand side by side
        if q[0] in('grave_kerb','grave_fence') and any(o['at']!=[q[1],q[2]] and np.hypot(o['at'][0]-q[1],o['at'][1]-q[2])<1.25 for o in theirs): q[0]='grave_s2'
    for k,p_ in solid if theirs else []:      # a plot so thick with stones that nobody gets through
        if k!='graves': continue
        for z in np.arange(p_[:,1].min()+.7,p_[:,1].max()-.2,1.75):
            for x in np.arange(p_[:,0].min()+.6,p_[:,0].max()-.3,1.12):
                x_,z_=x+r.normal(0,.10),z+r.normal(0,.12)
                if inside(p_,x_,z_) and float(at(sd,x_,z_))<-.45: m=['grave_s0','grave_s1','grave_cross','grave_s2','grave_wire','grave_s3','grave_kerb','grave_broken'][int(r.integers(8))]; put(m,x_,z_,round(float(r.normal(0,7)),1),1,round(float(r.uniform(.9,1.15)),2),1); r.random()<.7 and mounds.append([round(float(x_),2),round(float(z_)+.1,2),1.4,0,int(r.random()<.4)]); r.random()<.12 and cluster(x_-.25,z_+.3,2,.12,r=1.1)
    for q in theirs:
        x,z=q['at']; tw=q.get('yaw',0); soil=dict(grave_fresh=3,grave_cross=1,grave_wire=1,grave_kerb=4).get(q['mesh'],int(r.random()<.25)); mounds.append([round(x,2),round(z+.1,2),round(float(r.uniform(1.45,1.85)),2),tw,soil])
        if r.random()<.10: put('offering',x+r.uniform(-.2,.35),z+.36,int(r.integers(0,360)))
        if r.random()<.05: cluster(x-.25,z+.30,2,.12,r=1.1)
    for _ in range(int(WX*WZ/6) if A.get('graves',name=='graveyard') and not theirs else 0):
        x,z=X0+r.uniform(5,WX-5),Z0+r.uniform(5,WZ-5); w,d=r.uniform(2.6,6.2),r.uniform(1.8,4.6)
        if walkm(x,z)<1.2 or any(abs(x-a)<w+c+2.2 and abs(z-b)<d+e+2.0 for a,b,c,e in plots): continue
        plots.append((x,z,w,d)); kind=KIND[int(r.choice(5,p=[.32,.17,.24,.19,.08]))]; crook=r.uniform(.05,.42); turn=r.uniform(-9,9)
        for rz in np.arange(-d,d+.1,2.35):
            for rx in np.arange(-w,w+.1,1.42):
                if r.random()<.20: continue
                X,Z=x+rx+rz*np.tan(np.radians(turn))+r.normal(0,crook),z+rz+r.normal(0,crook*.7)
                if walkm(X,Z)<.45 or walkm(X,Z+1.6)<.35 or paved(X,Z+.8,.7) or not free(X,Z+.7,.75): continue
                m=kind[int(r.integers(len(kind)))]; k=r.uniform(.92,1.12); tw=round(float(turn*.6+r.normal(0,14*crook)),1); soil=dict(grave_sunk=2,grave_fresh=3,mound_b=3,grave_cross=1,grave_wire=1,grave_kerb=4).get(m,int(r.random()<.25)); mounds.append([round(float(X),2),round(float(Z)+.1,2),round(float(r.uniform(1.45,1.85)),2),tw,soil]); m in('mound','mound_b') or put(m,X,Z,tw,round(k,2),round(k*r.uniform(.88,1.1),2),round(k,2)); taken.append((X,Z+.7,.5)); small+=1
                if r.random()<.10: put('offering',X+r.uniform(-.2,.35),Z+.36,int(r.integers(0,360)))
                if r.random()<.05: cluster(X-.25,Z+.30,2,.12,r=1.1)
    # wild places between them: roots, stones, tufts
    for _ in range(int(WX*WZ/260)):
        gx,gz,R=X0+r.uniform(6,WX-6),Z0+r.uniform(6,WZ-6),r.uniform(2,5)
        for _ in range(0 if indoors else int(R*R*.40)):
            a,q=r.uniform(0,2*np.pi),R*np.sqrt(r.random()); x,z=gx+q*np.cos(a),gz+q*np.sin(a)*.8
            if walkm(x,z)<.5 or paved(x,z) or not free(x,z,.5): continue
            put(['tuft','tuft','tuft','stones'][int(r.integers(4))],x,z,int(r.integers(0,360)),round(r.uniform(.8,1.15),2),round(r.uniform(.8,1.15),2),round(r.uniform(.8,1.15),2)); small+=1
    # the way: small lights beside it, ribbons at the places, crows that sit ahead
    way=[np.array(p['at'],float) for p in A.get('pieces',[])][:6]; lit=0
    # the shortest route from place to place over the net of paths (their ends join where they come within 9 m)
    ps=[np.array(q['points'],float) for q in A.get('paths',[])]; ends=[(n,e) for n in range(len(ps)) for e in(0,-1)]; road=[]
    def route(a,b):
        cost={k:np.hypot(*(ps[k[0]][k[1]]-a)) for k in ends}; cost={k:(c if c<9 else 1e9) for k,c in cost.items()}; back={}; todo=set(ends)
        while todo:
            k=min(todo,key=cost.get); todo.discard(k); P_=ps[k[0]]
            for o in todo:
                step=np.hypot(*np.diff(P_,axis=0).T).sum() if o[0]==k[0] else np.hypot(*(ps[o[0]][o[1]]-P_[k[1]]))*1.5+.1
                if (o[0]==k[0] or step<13.6) and cost[k]+step<cost[o]: cost[o]=cost[k]+step; back[o]=k
        k=min((k for k in ends if np.hypot(*(ps[k[0]][k[1]]-b))<9),key=cost.get,default=None); out=[]
        while k in back: out+=[k[0]]*(back[k][0]==k[0]); k=back[k]
        return out[::-1]
    for a,b in zip(way,way[1:]): road+=[n for n in route(a,b) if n not in road]
    for n in road:
        for q in [A['paths'][n]]:
            P_=ps[n]
            t=np.concatenate([[0],np.cumsum(np.hypot(*np.diff(P_,axis=0).T))]); side=1
            for u in np.arange(4,t[-1]-2,6.6 if name=='graveyard' else 15.) if not indoors else ():
                k=min(max(int(np.searchsorted(t,u)),1),len(P_)-1); d=P_[k]-P_[k-1]; d=d/(np.hypot(*d)+1e-9); c=P_[k-1]+d*(u-t[k-1]); g=c+np.array([-d[1],d[0]])*side*(q['width']/2+.55); side=-side
                if walkm(*g)<.3 or not free(g[0],g[1],.25): continue
                put('gravelight',g[0],g[1],int(r.integers(0,360))); lights.append(dict(p=[round(float(g[0]),2),.45,round(float(g[1])+.12,2)],r=1.75,s=2.3,k=1,cast=0,flick=1)); lit+=1
                if r.random()<.22: crows.append([round(float(c[0]+d[0]*2),2),round(float(c[1]+d[1]*2),2),int(r.integers(4,9))])
    for x,z in way[1:5]:
        for q in ((x-5.5,z+4.6),(x+5.5,z+5.0)):
            if walkm(*q)>.6 and not paved(*q,.2) and free(q[0],q[1],1.1): put('ribbons',q[0],q[1],int(r.integers(-15,15)))
    taken+=[(h[1],h[2]-2,13.) for h in homes]      # (around houses everything has its place already)
    if name!='hollow_elm': wayside(name,A,geo,place,lights,walkm,free,taken,r,X0,Z0,WX,WZ,put,ps,way)
    # moonlight comes through rents in the clouds, in slanting bundles, and through what is left of the trees
    if name=='scriptorium':          # lamps on long chains, where nothing else gives light
        for _ in range(int(WX*WZ/14)):
            x,z=X0+r.uniform(3,WX-3),Z0+r.uniform(3,WZ-3)
            if walkm(x,z)<1.4 or any((x-l['p'][0])**2+((z-l['p'][2])*1.1)**2<7.9**2 for l in lights) or stacks.open_to_the_sky(x,z): continue
            put('lamp_hang',x,z,0,1,1,1,0); lights.append(dict(p=[round(x,2),1.7,round(z,2)],r=4.9,s=2.8,k=1,cast=1,flick=1))
    for q in place:                  # a candle on every desk
        if q[0]=='candle_stand': lights.append(dict(p=[q[1],1.1,round(q[2]+.15,2)],r=2.6,s=2.6,k=1,cast=0,flick=1))
        if q[0]=='writing_desk': lights.append(dict(p=[round(q[1]+.5,2),1.2,round(q[2]+.2,2)],r=2.0,s=2.5,k=1,cast=0,flick=1))
        if q[0]=='house_lit': lights.append(dict(p=[round(q[1],2),1.0,round(q[2]+1.0,2)],r=2.7,s=2.4,k=1,cast=0,flick=0))
        if q[0]=='great_oven': lights.append(dict(p=[q[1],.9,round(q[2]+1.3,2)],r=5.6,s=3.3,k=1,cast=1,flick=1))
        if q[0]=='master_desk': lights.append(dict(p=[q[1],1.6,round(q[2]+.9,2)],r=5.0,s=3.0,k=1,cast=1,flick=1))
    for _ in range(0 if indoors or name in('high_table','cloister') else int(WX*WZ/60)):
        x,z=X0+r.uniform(2,WX-2),Z0+r.uniform(0,WZ-6)
        if any((x-w['x'])**2+((z-w['z'])*1.2)**2<11.5**2 for w in wins): continue
        big=r.random()<(.75 if name=='high_table' else .35); wins.append(dict(x=round(x,2),z=round(z,2),n=int(r.integers(2,5)),w=round(r.uniform(2.0,3.2) if big else r.uniform(1.2,1.9),2),h=round(r.uniform(6,9.5) if big else r.uniform(3.6,6.2),2),kind='cloud'))
    if name=='almonry': wins+=[dict(x=x,z=z,n=3,w=2.7,h=7.2,kind='cloud') for x,z in RENTS]
    for q in place:
        if q[0] in('tree','tree_b') and walkm(q[1],q[2])>-3: wins.append(dict(x=round(q[1]+2.0,2),z=round(q[2]+.2,2),n=1,w=4.6,h=4.4,kind='leaves'))
    print(len(plots),'burying places',lit,'lights on the way',len(crows),'flocks',len(wins),'rents')
    print(small,'small',len(mounds),'mounds',len(place),'things',len(roofs),'roof pieces')
    if name=='high_table': f=A.setdefault('features',{}); f['roses']=[]; f['plates']=[[p['at'][0],round(p['at'][1]+dz,2),R_] for k_,dz,R_ in stone.PLATES for p in key(k_)]      # its floor is laid like a table: rounds of pale stone, a hollow for each of seven bowls at their rims
    if name=='cloister': A['ground']=A['ground']+[dict(kind='cobble' if c.get('floor')=='cobble' else 'flagstone',shape=dict(poly=[[x0-.6,z0-.6],[x1+.6,z0-.6],[x1+.6,z1+.6],[x0-.6,z1+.6]])) for c in A.get('courts',[]) if c.get('floor')!='garden' for x0,z0,x1,z1 in [c['rect']]]      # the courts keep the floors they had
    if name in('graveyard','high_table','undercroft'): A['ground']=stone.patched(A)
    pools=[m['shape']['poly'] for m in masses if m['kind']=='water']; A['ground']=A['ground']+[dict(kind='water',shape=dict(poly=p)) for p in pools]      # still water: it stops one, but it is ground to be painted
    g=dict(seed=int(A.get('seed',1)),features={k:v for k,v in A.get('features',{}).items()},wetness=A.get('wetness',.05),windows=wins,fog=dict(inner=1.0,outer=-1.8,amount=.9),ground=[dict(kind=FLOOR.get(name,{}).get(q['kind'],q['kind']),shape=q['shape']) for q in A['ground']],paths=A.get('paths',[]),holes=[b['poly'] for b in geo.get('block',[]) if 'poly' in b and b['poly'] not in pools],open=A.get('open',dict(high_table=.74,cloister=.34).get(name,0.)),flood=.44 if A.get('dark') else 0.,mounds=mounds,indoors=indoors)
    wild=not indoors or name=='scriptorium'
    if wild:                 # the night has its grass and flowers too (painter/wild.rs); in a town between walls there is less of it
        import json; from kit import D,RAMP; C=json.load(open(D+'sprites.json')); g['wild']=dict(cells={k:C[k] for k in 'rowan birch bush berry grass tall reed fern heather thistle flower leaf stub apple'.split()},dry=RAMP['wheat'],leaf=RAMP['must'],pale=RAMP['bone'],much=dict(almonry=.7,cloister=.8).get(name,1.),joints=dict(high_table=5.,graveyard=5.).get(name,1.),pages=C['page'] if name=='scriptorium' else [])
    if name=='almonry': g['pale']=1.      # its floors are paler than in the lane: most of its windows are dark
    if stone: stone.swap(place); stone.strew(A,walkm,place,put); [put(*q) for q in stone.LEFT]; g['worn']=stone.worn(A,geo); g['pale']=stone.FLOOR; g['open']=stone.MOON; g['seed']=getattr(stone,'CLOUDS',g['seed'])
    if name=='high_table': [cluster(x,z,n,.10,raised=y,r=r_) for x,z,y,n,r_ in stone.LIT]
    if name=='undercroft': homes+=[list(b) for b in stone.OVER]; stone.lights(place,cluster,lights.append); g['flood']=stone.FLOOD; A['look']=stone.LOOK
    if name=='scriptorium': stacks.swap(place); homes+=[list(b) for b in stacks.OVER]; stacks.rooms(A,geo,place,lights,put,cluster,wins,walkm); g.update(worn=stacks.worn(A,geo),shut=True); A['look']=stacks.LOOK; A['weather']=dict(rain=60)
    return dict(**(dict(palette='ramps_books',dry=stacks.dry((X0,Z0,WX,WZ))) if name=='scriptorium' else dict(palette='ramps_cellar') if name=='undercroft' else {}),ground=g,homes=homes,smoke=smoke,roofs=roofs,crows=crows,dark=bool(A.get('dark')),plants=wild)
