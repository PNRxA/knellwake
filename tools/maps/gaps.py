"""Looks at the plots of a map before the map tool runs: python3 tools/maps/gaps.py almonry. act1.py calls it at its end.
Between two solid things there is room for everybody (1.6 m), or none at all; whoever stands, lies or is found somewhere keeps room; no house stands beside its twin.
It takes the map as it was written last, puts back what the plots have taken, and lays down the plots as the pieces are now. Only what the plots have made worse is named.
A map of rooms, or one without plots, is looked at against the one of the last commit: whatever somebody has moved by hand since. Is it a room built by hand (`ROOMS` in
tools/artgen/halls.py), no wall and no post of it may stand further in than where feet are stopped."""
import json,os,subprocess,sys
import numpy as np
from scipy import ndimage as nd
HERE=os.path.dirname(os.path.abspath(__file__)); G=HERE+"/../../godot/"; Q=.1; WIDE=1.6; TWICE=("graveyard","high_table","undercroft")      # (these are looked at from both sides)
def inside(p,x,z):
    r=np.zeros(np.shape(x),bool)
    for (ax,az),(bx,bz) in zip(p,p[1:]+p[:1]):
        if az!=bz: r^=((az>z)!=(bz>z))&(x<(bx-ax)*(z-az)/(bz-az)+ax)
    return r
def line(w,x,z): x0,z0,x1,z1,t=w; u=np.clip(((x-x0)*(x1-x0)+(z-z0)*(z1-z0))/max((x1-x0)**2+(z1-z0)**2,1e-9),0,1); return np.hypot(x0+(x1-x0)*u-x,z0+(z1-z0)*u-z)-t/2
def covers(s,x,z): return bool(inside(s["poly"],np.array(x),np.array(z))) if "poly" in s else line(s["wall"],x,z)<=0 if "wall" in s else np.hypot(x-s["circle"][0],z-s["circle"][1])<s["circle"][2]
def shift(s,x,z): return {"poly":[[a+x,b+z] for a,b in s["poly"]]} if "poly" in s else {"wall":[s["wall"][0]+x,s["wall"][1]+z,s["wall"][2]+x,s["wall"][3]+z,s["wall"][4]]}
def graves(d):                     # everything that stands there, houses and tombs, too: but for what is stepped over, and what hangs
    homes=[[f"{n}_w",x,z,yaw,side,1,1] for n,x,z,yaw,side in d["homes"]]
    return homes+[p for p in d["place"] if p[0].startswith(("gr_","cl_","ht_","uc_")) and not p[0].startswith(("ht_heap","gr_scrub","gr_spire","gr_fresh","gr_rail","gr_pit","gr_heap","cl_heap","cl_scree","cl_arch_down","cl_footing","cl_sandals","cl_bench","uc_heap","uc_skulls","uc_root","uc_shards","uc_wax","uc_keystone"))]
def unseen(name,room):             # the other way round: wherever feet are stopped, something has to stand there that shows it
    d=json.load(open(G+f"assets/gen/area/{name}/area.json")); geo=json.load(open(G+f"data/{name}.json")); tall={}; P=[]; bad=[]
    for m,x,z,yaw,sx,sy,sz,*_ in d["place"]+[[f"{n}_{k}",x,z,yaw,side,1,1] for n,x,z,yaw,side in d["homes"] for k in "wr"]:      # (a roof hides what lies behind it, 1.44 m for each metre of height: nobody sees an edge there)
        if m not in tall: b=open(G+f"assets/gen/mesh/{m}.kmsh","rb").read(); n=int.from_bytes(b[4:8],"little"); h=json.loads(b[8:8+n]); v=np.frombuffer(b,"<u2",h["nv"]*3,8+n).reshape(-1,3)/65535*h["size"]+h["lo"]; v=v[v[:,1]>.22]; v=np.concatenate([v-[0,0,1]*v[:,1:2]*1.44*k for k in(0,.25,.5,.75,1)]) if m.endswith("_r") else v; tall[m]=v[np.unique(np.round(v[:,[0,2]]/.25),axis=0,return_index=True)[1]] if len(v) else v
        v=tall[m]*[sx,sy,sz]; a=np.radians(yaw); len(v) and P.append(np.stack([x+np.cos(a)*v[:,0]+np.sin(a)*v[:,2],z-np.sin(a)*v[:,0]+np.cos(a)*v[:,2]],1))
    for b in d.get("breaks",[]): P.append(np.array([[b[1],b[2]]]))
    from scipy.spatial import cKDTree
    T=cKDTree(np.concatenate(P)); doors=[e["door"] for e in geo.get("exits",[]) if e.get("door")]+[g["wall"] for g in geo.get("gates",[])]
    for p in geo["props"]:
        if T.query(p["at"])[0]>p["r"]+.25: bad.append(f"{p['mesh']} at {p['at']} stops one, and nothing is seen there")
    S=[(a[0]+(b[0]-a[0])*u,a[1]+(b[1]-a[1])*u) for q in [w["poly"] for w in geo["walk"]]+[b["poly"] for b in geo["block"] if "poly" in b] for a,b in zip(q,q[1:]+q[:1]) for u in (np.arange(0,1,1/max(1,np.hypot(b[0]-a[0],b[1]-a[1]))))]+[(w[0]+(w[2]-w[0])*u,w[1]+(w[3]-w[1])*u) for w in [b["wall"] for b in geo["block"] if "wall" in b] for u in np.linspace(0,1,max(2,int(np.hypot(w[2]-w[0],w[3]-w[1]))))]
    for x,z in S:
        if max(room(x+i,z+j) for i in(-.6,0,.6) for j in(-.6,0,.6))<=0 or any(line(w,np.array(x),np.array(z))<1 for w in doors): continue
        if T.query([x,z])[0]>1.35: bad.append(f"the edge at {x:.1f}, {z:.1f} stops one, and nothing is seen within {T.query([x,z])[0]:.1f} m")
    return bad
def walls_within(name,room):       # what of a room built by hand stands where one can walk: its walls and posts, between a doorstep and the eaves
    R=json.loads(subprocess.run([sys.executable,"halls.py","--room",name],cwd=HERE+"/../artgen",capture_output=True,check=True).stdout); R=[(*r,1,1,1)[:7] if len(r)>3 else (*r,0,1,1,1) for r in R]; bad=[]      # (asked from outside: both folders have a `kit`)
    if name=="cloister": R=[p for p in json.load(open(G+f"assets/gen/area/{name}/area.json"))["place"] if p[0].startswith(("cl_arc","cl_wall","cl_low","cl_along","cl_bones","cl_free")) and "down" not in p[0]]      # (its walls are laid by cloisters.py)
    if name=="scriptorium": R=[p for p in json.load(open(G+f"assets/gen/area/{name}/area.json"))["place"] if p[0].startswith(("sc_books","sc_win","sc_notes","sc_door","sc_nook","sc_broken","sc_low","sc_side","sc_free","sc_char","sc_cups","sc_rack","sc_domino"))]      # (by stacks.py)
    if name in TWICE: R=graves(json.load(open(G+f"assets/gen/area/{name}/area.json")))
    for m,x,z,yaw,sx,sy,sz,*_ in R:
        if m.startswith(("tuft","stones","oh_")): continue      # (low, one steps over it)
        b=open(G+f"assets/gen/mesh/{m}.kmsh","rb").read(); n=int.from_bytes(b[4:8],"little"); h=json.loads(b[8:8+n]); v=np.frombuffer(b,"<u2",h["nv"]*3,8+n).reshape(-1,3)/65535*h["size"]+h["lo"]; a=np.radians(yaw); v=v*[sx,sy,sz]; v=v[(v[:,1]>.3)&(v[:,1]<1.2)]
        deep=max((room(x+np.cos(a)*p[0]+np.sin(a)*p[2],z-np.sin(a)*p[0]+np.cos(a)*p[2]) for p in v),default=0)
        if deep>.25: bad.append(f"{m} at {x}, {z} stands {deep:.2f} m within the ground")
    return bad
def look(name):
    load=lambda p:json.load(open(G+p)); recipe=load(f"recipes/{name}.json") if os.path.exists(G+f"recipes/{name}.json") else {}; plots=recipe.get("plots",[]); geo=load(f"data/{name}.json"); art=load(f"assets/areas/{name}.json"); pieces={p["key"]:p for p in load(f"pieces/{recipe['pieces']}.json")} if plots else {}; was=art.get("plots")
    def undo(now,k):           # (the same as `before` in tools/artgen/plots.py)
        o=list(now.get(k,[]))
        if was and k in was["before"]["area"]:
            v=was["before"]["area"][k]; o=o[:v["many"]-len(v["gone"])]
            for i,x in sorted({g[0]:g[1] for g in v["gone"]}.items()): o.insert(i,x)
        elif was: o=[]
        return o
    block,props,rails=(undo(geo,k) for k in("block","props","rails")); old=(block,props,rails); takes=[t for p in plots for t in p["takes"]]
    if not plots: last=json.loads(subprocess.run(["git","show",f"HEAD:./data/{name}.json"],cwd=G,capture_output=True,check=True).stdout); old=tuple(last.get(k,[]) for k in("block","props","rails"))
    block=[b for b in block if not any(covers(b,*t) for t in takes)]; props=[q for q in props if "breaks" in q or not any(np.hypot(q["at"][0]-t[0],q["at"][1]-t[1])<.5 for t in takes)]; rails=list(rails); homes=[]
    for p in plots:
        a=pieces[p["piece"]]; x,z=p["at"]; block=block+[shift(b,x,z) for b in a["area"].get("block",[])]; rails+=[shift(b,x,z) for b in a["area"].get("rails",[])]; props=props+[dict(q,at=[q["at"][0]+x,q["at"][1]+z]) for q in a["area"].get("props",[])]; homes+=[(h[0],h[1]+x,h[2]+z) for h in a["art"].get("homes",[])]
    W=np.concatenate([np.array(p["poly"]) for p in geo["walk"]]); X0,Z0=W.min(0)-1; n,m=((W.max(0)+1-[X0,Z0])/Q).astype(int); z_,x_=np.mgrid[0:m,0:n]; x_=X0+(x_+.5)*Q; z_=Z0+(z_+.5)*Q; ground=np.zeros((m,n),bool)
    for p in geo["walk"]: ground|=inside(p["poly"],x_,z_)
    def cut(f,corners,r,it):       # only where it lies
        a=np.array(corners,float); i0,j0=np.maximum(((a.min(0)-r-[X0,Z0])/Q).astype(int)-1,0); i1,j1=((a.max(0)+r-[X0,Z0])/Q).astype(int)+2; s=(slice(j0,j1),slice(i0,i1)); f[s]&=~it(x_[s],z_[s])
    def free(block,props,rails):
        f=ground.copy()
        for s in block+rails: cut(f,s["poly"],0,lambda x,z:inside(s["poly"],x,z)) if "poly" in s else cut(f,[s["wall"][:2],s["wall"][2:4]],s["wall"][4],lambda x,z:line(s["wall"],x,z)<0)
        for q in props:
            a=np.radians(q.get("yaw",0)); tx,tz=q.get("to") or (0,0); dx,dz=tx*np.cos(a)+tz*np.sin(a),-tx*np.sin(a)+tz*np.cos(a); x,z=q["at"]; s=1 if q.get("mid") else 0; w=[x-dx*s,z-dz*s,x+dx,z+dz,2*q["r"]]; cut(f,[w[:2],w[2:4]],q["r"],lambda x,z:line(w,x,z)<0)
        return f
    f0,f=free(*old),free(block,props,rails); bad=[]
    def narrow(f):                 # where two wide places are joined by something narrower than WIDE
        d=nd.distance_transform_edt(f)*Q; core=d>=WIDE/2-Q*.6; wide=nd.distance_transform_edt(~core)*Q<WIDE/2; rest,k=nd.label(f&~wide,np.ones((3,3))); out=[]
        for i,s in enumerate(nd.find_objects(rest)):
            s=tuple(slice(max(0,a.start-2),a.stop+2) for a in s); me=rest[s]==i+1
            if me.sum()<12: continue
            touch=nd.binary_dilation(me,np.ones((3,3)))&wide[s]; _,ways=nd.label(nd.binary_dilation(touch),np.ones((3,3))); z,x=np.nonzero(me)
            if ways>1: out.append((X0+(s[1].start+x.mean())*Q,Z0+(s[0].start+z.mean())*Q,2*d[s][me].max()))
        return out
    had=narrow(f0); bad+=[f"narrow, {w:.1f} m: {x:.1f}, {z:.1f}" for x,z,w in narrow(f) if not any(np.hypot(x-a,z-b)<.6 for a,b,_ in had)]
    d0,d=(nd.distance_transform_edt(g)*Q for g in(f0,f)); at=lambda d,x,z:float(d[min(m-1,max(0,int((z-Z0)/Q))),min(n-1,max(0,int((x-X0)/Q)))])
    need=[("find",*q["at"],1.0) for q in geo.get("finds",[])]+[("waystone",*q["at"],1.6) for q in geo.get("waypoints",[])]+[(q["who"],*q["at"],1.0) for q in geo.get("people",[])]+[("step "+e["key"],*q,1.6) for e in geo.get("events",[]) for q in e["points"]]+[("pack "+g["key"],*w["at"],w["within"]+.5) for g in geo.get("groups",[]) for q in g["waves"] for w in q]+[("rest of "+g["key"],*g["rest"],1.2) for g in geo.get("groups",[]) if g.get("rest")]
    for g in geo.get("groups",[]):
        w=g.get("walks",[]); need+=[("round of "+g["key"],a[0]+(b[0]-a[0])*u,a[1]+(b[1]-a[1])*u,1.2) for a,b in zip(w,w[1:]) for u in np.linspace(0,1,max(2,int(np.hypot(b[0]-a[0],b[1]-a[1]))))]
    for p in art.get("paths",[]):
        for a,b in zip(p["points"],p["points"][1:]): need.append(("way",(a[0]+b[0])/2,(a[1]+b[1])/2,min(1.4,p["width"]/2)))
    bad+=[f"{k} at {x:.1f}, {z:.1f} had {at(d0,x,z):.1f} m of room, has {at(d,x,z):.1f}" for k,x,z,r in need if at(d,x,z)<min(r,at(d0,x,z)-.15)]
    for q in props:            # what breaks stays: no house may stand on it
        if "breaks" in q:
            o=[b for b in block if covers(b,*q["at"])]
            if o and not any(covers(b,*q["at"]) for b in old[0]): bad.append(f"{q['mesh']} at {q['at']} is inside of a house")
    d1=nd.distance_transform_edt(f)*Q; parts,k=nd.label(d>.45); big=np.bincount(parts.ravel())[1:]; home=parts[min(m-1,int((geo["start"][1]-Z0)/Q)),int((geo["start"][0]-X0)/Q)]
    for i,s in enumerate(nd.find_objects(parts)):
        if i+1!=home and big[i]*Q*Q>.5 and (d0[s][parts[s]==i+1]>.45).any(): bad.append(f"cut off: {X0+(s[1].start+s[1].stop)/2*Q:.1f}, {Z0+(s[0].start+s[0].stop)/2*Q:.1f}, {big[i]*Q*Q:.0f} square metres")
    bad+=[f"twins: {a[0]} at {a[1]:.0f}, {a[2]:.0f} and {b[1]:.0f}, {b[2]:.0f}" for i,a in enumerate(homes) for b in homes[:i] if a[0]==b[0] and abs(a[1]-b[1])<24 and abs(a[2]-b[2])<20]
    f_=f.copy(); [cut(f_,[w[:2],w[2:4]],w[4],lambda x,z:line(w,x,z)<0) for w in [e["door"] for e in geo.get("exits",[]) if e.get("door")]]; d2=nd.distance_transform_edt(f_)*Q      # (a door to another map stops one, too: what stands in it is its frame)
    bad+=walls_within(name,lambda x,z:at(d2,x,z))
    if name in TWICE: bad+=unseen(name,lambda x,z:at(d1,x,z))
    print(f"{name}: {len(homes)} houses in {len(plots)} plots;",f"{len(bad)} faults" if bad else "every gap is wide enough, or shut"); [print("  ",b) for b in bad]; return not bad
if __name__=="__main__": sys.exit(0 if all([look(n) for n in sys.argv[1:] or ("lych_lane","almonry","gatehouse","cloister","scriptorium","graveyard","high_table","undercroft")]) else 1)
