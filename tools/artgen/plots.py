"""Houses put between the places of a map that is done (`plots` of its recipe, docs/MAPS.md). What is strewn by chance hangs on everything that stands there, so one
house more would throw every tuft of the map anew. Therefore the map is built twice: as it was before the plots, and with them. What somebody has put there comes from the
second, what chance has strewn from the first; within the plots nothing is strewn but the thorn that grows on what is solid."""
import copy,json
import numpy as np
CHANCE=('thorn_','cypress','hedge','grave_s','tuft','stones','gravelight','ribbons','offering','fallen_','camp','broken_cart','pilgrim_pack','wall_stub','ox_bones','crock_broken','table_laid','bowls_tied','bread_basket','garden_plot','habit_heap','oh_bowls','gh_basket')          # by chance wherever they are, unless the map's own data name them
GROWN=('thorn_','cypress','tree','grave0','grave2','column','drum','ruin','sidewall')           # what the solid is made of: inside of a plot it comes from the new map
def before(A,geo,was):                  # takes back what the map tool has done: what it put down lies at the end of each list, what it took away says where it lay
    A,geo=copy.deepcopy(A),copy.deepcopy(geo)
    for name,of in (('area',geo),('art',A),('features',A.setdefault('features',{}))):
        for k,v in was[name].items():
            if k not in of: continue
            new=of[k]; n=v['many']-len(v['gone']); del new[n:]
            for i,x in sorted({g[0]:g[1] for g in v['gone']}.items()): new.insert(i,x)
        for k in list(of):
            if name!='art' and isinstance(of[k],list) and k not in was[name]: of[k]=[]
    if 'homes' not in was['art']: A.pop('homes',None)
    return A,geo
def merged(old,new,A,geo,zones):
    within=lambda x,z:any(np.hypot(x-a,z-b)<r for a,b,r in zones)
    named=[(p['mesh'],*p['at']) for p in geo.get('props',[])]+[(p[0],p[1],p[2]) for p in A.get('props',[])]
    at=lambda m,x,z:any(abs(x-a)<2e-3 and abs(z-b)<2e-3 for _,a,b in named)
    chance=lambda p:(p[0].startswith(CHANCE) or p[0].startswith(GROWN)) and not at(*p[:3])
    grown=lambda p:p[0].startswith(GROWN) and not p[0].startswith('hedge')
    walls=lambda p:p[0].startswith(('ruin','sidewall'))
    # thorn where there was a building before: all of it is new, however far from the houses in it
    def inside(q,x,z): return sum((az>z)!=(bz>z) and x<(bx-ax)*(z-az)/(bz-az)+ax for (ax,az),(bx,bz) in zip(q,q[1:]+q[:1]))%2==1
    wild=[q for m in A.get('masses',[]) if m['kind']=='thicket' for q in [m['shape']['poly']] if not any(p[0].startswith('thorn_') and inside(q,p[1],p[2]) for p in old['place'])]; anew=lambda p:within(p[1],p[2]) or any(inside(q,p[1],p[2]) for q in wild)
    lines=[h['shape']['wall'] for h in A.get('hedges',[])]; stays=lambda p:not p[0].startswith('hedge') or any(np.hypot(x0+(x1-x0)*u-p[1],z0+(z1-z0)*u-p[2])<.2 for x0,z0,x1,z1,_ in lines for u in [np.clip(((p[1]-x0)*(x1-x0)+(p[2]-z0)*(z1-z0))/max((x1-x0)**2+(z1-z0)**2,1e-9),0,1)])      # (a hedge that made room for a house is gone all along)
    there=[p for p in old['place'] if chance(p) and not walls(p) and not within(p[1],p[2]) and stays(p)]; lost=[p for p in old['place'] if chance(p) and within(p[1],p[2])]
    same={(p[1],p[2],p[0][:8]):p for p in old['place']}; kept=lambda p:same.get((p[1],p[2],p[0][:8]),p)      # (what stood there looks as it did)
    place=[kept(p) for p in new['place'] if not chance(p) or walls(p) or grown(p) and anew(p)]+there
    yards=[np.array(m['shape']['poly']) for m in A.get('masses',[]) if m['kind']=='home']      # nothing grows before a house so that one could not see it
    place=[p for p in place if not(grown(p) and not at(*p[:3]) and within(p[1],p[2]) and any(y[:,0].min()-.5<p[1]<y[:,0].max()+.5 and y[:,1].max()-1.5<p[2]<y[:,1].max()+1.7 for y in yards))]
    # what chance has put in the way (`clear` in the looks: looked at and named one by one), and what has come to lie inside a hedge or a stack
    W=[h['shape']['wall'] for h in A.get('hedges',[])]; stacks=[p['at'] for p in geo.get('props',[]) if p['mesh']=='haycock']
    def shut(x,z): return any(np.hypot(x0+(x1-x0)*u-x,z0+(z1-z0)*u-z)<.5 for x0,z0,x1,z1,_ in W for u in [np.clip(((x-x0)*(x1-x0)+(z-z0)*(z1-z0))/max((x1-x0)**2+(z1-z0)**2,1e-9),0,1)]) or any(np.hypot(x-a,z-b)<1.1 for a,b in stacks)
    away=[p for p in place if chance(p) and (p[0] in('tuft','stones') and shut(p[1],p[2]) or any(np.hypot(p[1]-a,p[2]-b)<.6 and not p[0].startswith(GROWN) for a,b in A.get('clear',[])))]; place=[p for p in place if p not in away]
    # a light belongs to what it stands on
    strewn=lambda d:[(p[1],p[2]) for p in d['place'] if chance(p)]; on=lambda l,s:any(np.hypot(l['p'][0]-a,l['p'][2]-b)<.35 for a,b in s) and l['r'] in(1.75,2.6,1.7)
    so,sn=strewn(old),strewn(new); lights=[l for l in new['lights'] if not on(l,sn)]+[l for l in old['lights'] if on(l,so) and not within(l['p'][0],l['p'][2])]
    d=dict(new); d['place'],d['lights']=place,lights; d['wicks']=[w for w in old['wicks'] if not within(w[0],w[2])]+[w for w in new['wicks'] if within(w[0],w[2])]
    d['crows']=[c for c in old['crows'] if not within(c[0],c[1])]; d['ground']=dict(new['ground'],windows=old['ground']['windows'])
    print('plots:',len(zones),'places anew;',len(there),'strewn things lie where they lay,',len(lost),'went,',len(away),'stood in the way')
    return d
