"""Stages for the look proposals of act 1: a copy of a built map in which one place is set anew. Only for pictures: walk, walls and collision stay as they were.
`python3 looks_act1.py` writes area/look_<..>/area.json and, for the fight, data/look_<..>.json. Then: scripts/render.sh tour <out> 1920x1080 --area=look_a1 --at=64,97"""
import json,os
import numpy as np
from kit import D
DATA=os.path.dirname(os.path.abspath(__file__))+'/../../godot/data/'
def lamp(x,y,z,r=2.6,s=2.4,cast=0,flick=1): return dict(p=[x,y,z],r=r,s=s,k=1,cast=cast,flick=flick)
def blob(x,z,rx,rz,seed,n=14,rag=.28):        # a patch with an edge nobody has built
    g=np.random.default_rng(seed); a=np.linspace(0,2*np.pi,n,endpoint=False); k=1+g.uniform(-rag,rag,n); return dict(poly=[[round(float(x+rx*q*np.cos(t)),2),round(float(z+rz*q*np.sin(t)),2)] for t,q in zip(a,k)])
def lane(kind,pts,w,seed):                    # trodden: broad here, narrow there
    g=np.random.default_rng(seed); out=[]
    for (ax,az),(bx,bz) in zip(pts,pts[1:]):
        n=max(1,round(np.hypot(bx-ax,bz-az)/.8)); out+=[dict(kind=kind,shape=dict(circle=[round(ax+(bx-ax)*i/n+g.normal(0,.10),2),round(az+(bz-az)*i/n+g.normal(0,.10),2),round(w/2*g.uniform(.78,1.2),2)])) for i in range(n)]
    return out
def stage(src,new,title,box,place,lights,ground,puddles,wicks=(),near=0):
    d=json.load(open(D+f'area/{src}/area.json')); x0,z0,x1,z1=box; out=lambda x,z:not(x0<x<x1 and z0<z<z1); d['name']=new; d['title']=title
    d['place']=[p for p in d['place'] if out(p[1],p[2])]+[[m,x,z,yaw,*(s if isinstance(s,(list,tuple)) else (s,s,s)),h] for m,x,z,yaw,s,h in place]
    d['roofs']=[r for r in d['roofs'] if out(r[1][0],r[1][2])]; d['lights']=[l for l in d['lights'] if out(l['p'][0],l['p'][2])]+lights; d['wicks']=[w for w in d['wicks'] if out(w[0],w[2])]+[list(w) for w in wicks]
    g=d['ground']; mid=lambda h:np.mean(np.array(h,float),0); g['holes']=[h for h in g['holes'] if not any(x0-1<p[0]<x1+1 and z0-1<p[1]<z1+1 for p in h)]; g['features']['puddles']=[p for p in g['features'].get('puddles',[]) if out(p[0],p[1])]+puddles
    g['ground']+=[dict(kind='earth',shape=dict(poly=[[x0,z0],[x1,z0],[x1,z1],[x0,z1]]))]+ground
    g['mounds']=[m for m in g.get('mounds',[]) if out(m[0],m[1])]
    os.makedirs(D+f'area/{new}',exist_ok=True); json.dump(d,open(D+f'area/{new}/area.json','w'))
# --- first place: the yard of the almonry, the warden at 64,97
W=lambda k,x,z,r,q,s:dict(kind=k,shape=blob(x,z,r,q,s))
def ground1(b):
    g=[W('grass',57.5,99.5,3.4,2.2,1),W('grass',71.5,99.6,3.2,1.8,2),W('grass',62.2,92.6,1.2,2.6,3),W('grass',72.8,95.6,1.4,1.2,4),W('grass',66.2,91.5,.9,2.2,5)]
    g+=[W('cobble',59.6,97.7,1.0,.45,11),W('gravel',59.2,98.7,1.2,.5,18),W('cobble',68.6,97.0,2.7,.9,12),W('gravel',66.2,100.6,1.5,.7,13),W('cobble',57.6,101.6,1.0,.5,14),W('cobble',64.6,93.2,1.1,1.5,15),W('cobble',71.6,101.2,1.3,.8,16)]
    g+=lane('mud',[(63.6,86.),(63.5,90.),(64.3,93.4),(63.9,96.),(65.2,98.4),(68.4,99.6),(72.5,99.2),(77,100.4)],1.75,21)+lane('mud',[(64.6,97.9),(62.4,100.2),(59.0,102.0),(55,103.6)],1.45,22)+[W('earth',62.0,97.7,.7,.45,23),W('earth',69.4,96.6,.6,.35,24)]
    if b: g+=[W('grass',61.2,99.4,1.5,.8,31),W('grass',69.6,98.2,1.8,.7,32),W('grass',65.9,95.8,.9,1.,33),W('earth',70.6,99.9,1.5,.9,34),W('gravel',61.6,97.2,1.6,.8,35),W('gravel',67.9,96.5,1.4,.7,36)]
    return g
P1=[[64.9,99.0,1.1,.42],[62.0,100.6,.8,.30],[63.6,92.4,.65,.34],[69.8,99.7,1.2,.36]]
def almonry():
    a=[('xa_gable',59.35,96.35,0,1,5.0),('xa_long',69.75,95.5,0,1,4.4),('xa_far',66.1,91.5,0,1,4.4),('chimney_smoke',62.35,95.6,0,1,3.45),('chimney_smoke',67.7,93.6,0,1,4.2),
       ('x_laundry',64.6,95.2,9,(1,.92,1),0),('x_steps',61.3,97.1,14,1,0),('x_steps',69.6,96.3,-20,1,0),('x_steps',67.4,100.6,-78,1.1,0),('x_oven',71.6,98.3,-14,.92,0),('cart',58.3,100.5,-16,.95,0),('barrel',66.75,95.9,0,.9,0),('basket',67.3,96.25,20,1,0),('woodpile',57.6,97.35,6,.8,0),('x_fence',60.1,102.6,-9,1,0),('x_fence_b',69.0,101.9,12,1,0),('lantern',66.4,97.6,0,1,0),('tuft',62.2,96.7,0,1,0),('tuft',67.0,99.0,0,1,0),('tuft',70.2,97.2,40,1,0),('stones',63.1,99.3,0,.8,0),('x_bell',63.3,93.3,6,.86,0)]
    la=[lamp(58.2,1.25,97.0,2.5,2.4),lamp(68.2,1.2,95.9,2.3,2.2),lamp(71.2,1.2,95.9,2.3,2.2),lamp(71.5,.9,99.3,2.2,2.6),lamp(66.8,1.25,97.7,2.7,2.5,1),lamp(65.4,1.2,90.6,2.4,2.2),lamp(59.6,2.8,97.4,2.0,1.6)]
    stage('almonry','look_a1','The Almonry',(50,84,79,109),a,la,ground1(0),P1)
    b=[('xb_gable',59.35,96.35,0,1,5.0),('xb_long',69.75,95.5,0,1,4.4),('xb_far',67.0,90.7,0,1,4.4),('chimney_smoke',68.4,91.6,0,1,4.0),
       ('grave_cross',70.5,97.9,-9,1,0),('grave_fresh',69.4,99.3,8,1,0),('grave_s1',68.1,98.7,-7,.95,0),('grave_cross',67.9,101.6,12,.9,0),('mound',72.9,101.3,4,1,0),('gravelight',69.0,98.5,0,1,0),('x_roots',57.4,99.5,8,1.1,0),('x_roots',66.4,94.0,60,.8,0),('x_rubble',66.3,92.2,20,.8,0),('cart',58.0,101.0,22,.95,0),('x_fence_b',61.4,102.7,-14,1,0),('lantern',66.4,97.6,0,1,0),('tuft',62.6,98.9,0,1,0),('tuft',67.2,98.8,0,1,0),('tuft',60.3,99.6,30,1,0),('stones',64.0,100.4,0,1,0),('x_bell',63.3,93.1,-9,.86,0),('ladder_lean',73.2,95.9,8,1,0)]
    lb=[lamp(58.0,1.2,97.0,2.5,2.4),lamp(69.0,.9,93.0,2.7,3.0,1),lamp(59.0,.9,93.2,2.4,2.8,1),lamp(71.6,1.2,95.8,2.0,2.0),lamp(66.8,1.25,97.7,2.7,2.5,1),lamp(69.0,.4,98.8,1.9,2.0)]
    stage('almonry','look_b1','The Almonry',(50,84,79,109),b,lb,ground1(1),P1+[[60.2,98.4,.8,.3]])
# --- second place: the farm on the Lych Lane, the warden at 39,105.4
def farm():
    g=[W('grass',34,106.9,3.4,1.0,1),W('grass',44.8,107.2,3.3,1.1,2),W('grass',39.6,101.4,1.7,1.6,3),W('grass',31,103,1.6,2.0,4),W('grass',48,104,1.5,1.5,5),W('grass',38,109.8,6.,1.2,6)]+lane('mud',[(26,107),(31,106.2),(35,105.2),(39,105.3),(43,106.0),(47,107.0),(52,106.2)],2.0,41)+lane('mud',[(39,105),(38.0,101.8),(38.9,98.4),(38,94)],1.4,42)+lane('mud',[(40,106),(39,109),(41,113)],1.3,43)
    g+=[W('gravel',36.3,104.9,1.3,.4,51),W('gravel',42.6,104.8,1.4,.6,52),W('cobble',40.9,107.6,1.2,.5,53),W('earth',36.0,104.5,.6,.3,54)]
    a=[('xa_long2',34.6,103.7,0,1,4.4),('xa_hut',43.6,104.0,0,1,4.4),('chimney_smoke',35.85,102.0,0,1,4.1),('x_oven',39.6,101.0,10,.95,0),('chimney_smoke',39.9,100.7,0,1,2.1),('tree',47.8,103.2,40,1,2.6),('x_steps',35.7,104.6,16,.9,0),('x_fence',31.6,108.4,-6,1,0),('x_fence_b',47.2,105.6,14,1,0),('x_fence_b',34.9,108.6,9,.9,0),('wheelbarrow',41.2,103.6,35,.95,0),('barrel',37.6,103.6,0,.9,0),('lantern',36.4,107.4,0,1,0),('woodpile',46.0,104.7,-10,.85,0),('grave_cross',44.6,108.0,-12,.9,0),('mound',44.8,108.7,4,.85,0),('gravelight',43.8,108.4,0,1,0),('tuft',40.6,104.0,0,1,0),('tuft',33.2,106.2,0,1,0),('stones',43.6,107.9,20,.9,0)]
    l=[lamp(33.0,1.2,104.5,2.4,2.3),lamp(42.6,1.2,104.8,2.4,2.3),lamp(43.6,2.6,105.0,1.9,1.5),lamp(39.6,.9,102.0,2.3,2.7),lamp(36.8,1.25,107.5,2.7,2.5,1),lamp(43.8,.4,108.6,1.5,1.8)]
    stage('lych_lane','look_a2','Lych Lane',(26,94,51,114),a,l,g,[[41.4,105.7,1.0,.36],[36.2,106.0,.7,.25],[43.9,106.9,.9,.3]])
    d=json.load(open(DATA+'lych_lane.json')); q=lambda foe,n,x,z,w:dict(foe=foe,n=n,at=[x,z],within=w); d['groups']=[dict(d['groups'][0],key='yard',zone=[42.0,106.4,7],waves=[[q('gaunt',4,42.6,107.4,3.2),q('mourner',1,44.0,107.4,.5),q('penitent',2,40.6,107.9,2.2),q('pallbearer',1,43.2,106.6,.4)]])]; json.dump(d,open(DATA+'look_a2.json','w'))
if __name__=='__main__': almonry(); farm()
