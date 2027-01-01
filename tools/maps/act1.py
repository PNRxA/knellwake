"""The courts of act 1, made by hand: writes godot/pieces/act1.json. Run it with its whole path after any change."""
import os,sys
from kit import *
# (what a house takes of the ground is known where it is modelled)
_kit=sys.modules.pop("kit"); sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),"../artgen")); import oldhouses; sys.modules["kit"]=_kit

# ---- The almonry: yards, kitchens, a wash house -------------------------------------------------
piece("gate_yard",["almonry","start"],"yard",
  [rect(-9,-7,9,7)],
  [(9,0,"east",5),(3,-7,"north",5),(-3,7,"south",5)],
  {"start":[-5,2],"fire":[-6,-3],"fight":[[3,0,7]],"exit":[[-7.8,4.8,1.3]],"find":[[6,5]]},
  props=[cart(-1,-4.6,8),lantern(-7.8,0),lantern(7.6,3.6,180),tree(6.4,-5.4,True,30)],
  features={"puddles":[[1,2,1.8,.6],[-4,-1,1.4,.5]]},windows=[(-3,-4,2),(4,-3.4,2)],lights=[(-6.6,-5.6,5),(7.6,5.6,5)],art=[["drum",5.4,5.8,20]])
piece("alms_yard",["almonry","yard"],"yard",
  [rect(-10,-8,10,8)],
  [(-10,1,"west",5),(10,-2,"east",5),(0,-8,"north",5),(2,8,"south",5)],
  {"fight":[[0,0,8.5]],"fire":[-7,5.4],"event":[[0,-2]],"find":[[7.6,6]]},
  props=[well(0,-1),cart(6,5.4,-14),lantern(-8.6,-4),lantern(8.8,2.6,180),tree(-7,-6,False,10)],
  block=[wall(-6,2.5,-3,2.5,.7)],
  features={"puddles":[[-4,-3,2,.6],[4,2,1.7,.6]]},windows=[(-5,-4.6,2),(5,-5,2)],lights=[(-8.6,6.6,5),(8.6,-6.6,5)],art=[["bones",-2,6.6]])
piece("wash_yard",["almonry","yard"],"open yard",
  [poly((-11,-6),(4,-6),(4,-9),(11,-9),(11,6),(8,9),(-8,9),(-11,6))],
  [(-11,0,"west",5),(11,-1,"east",5),(7.5,-9,"north",5),(0,9,"south",5)],
  {"fight":[[0,1,8.5]],"fire":[8,3.6],"event":[[-4,2]],"find":[[9,-7]]},
  props=[column(-5,-2),column(0,-2),column(5,-2),column(-5,4),column(5,4),lantern(-9.4,3.6)],
  features={"puddles":[[-2,1,2.6,.8],[3,6,1.6,.5],[8,-5,1.4,.5]]},windows=[(-6,-3.6,3),(8,-6,1)],lights=[(-9.6,-4.6,5),(9.6,4.6,4)],art=[["drum",-8.6,6.8,40]])
piece("kitchen",["almonry","room"],"kitchen",
  [rect(-9,-6,9,6)],
  [(-9,0,"west",4),(9,1,"east",4),(-4,-6,"north",4),(5,6,"south",4)],
  {"fight":[[0,0,7.5]],"fire":[-7,3.8],"event":[[6.4,-3.6]],"find":[[7.4,-4.6]]},
  props=[brazier(6.4,-4.8),brazier(3.6,-4.8),tomb(-1.5,-1),tomb(2.4,2),column(-6,-3)],
  floor="slab",north="arcade",south="parapet",
  windows=[(-6,-4,2),(1,-3,2)],lights=[(-7.6,-4.8,6),(7.6,4.8,5)],art=[["drum",-3.4,4.8,10],["drum",8,-2.6,80]])
piece("refectory_small",["almonry","room"],"hall",
  [rect(-12,-6,12,6)],
  [(-12,-1,"west",4),(12,-1,"east",4),(0,-6,"north",4),(-6,6,"south",4)],
  {"fight":[[0,0,8]],"fire":[10,3.6],"event":[[-9,3]],"find":[[-10.4,4.4]]},
  props=[tomb(-5.5,0),tomb(0,1.6),tomb(5.5,0),column(-8.6,-3.4),column(-2.8,-3.4),column(2.8,-3.4),column(8.6,-3.4)],
  floor="slab",north="glass",south="railing",
  windows=[(-6,-3,3),(4,-3,3)],lights=[(-10.6,-4.6,6),(10.6,-4.6,6)],art=[["bones",3,4.4]])
piece("cellar_steps",["almonry","small","quiet"],"yard",
  [rect(-6,-5,6,5)],
  [(-6,0,"west",4),(6,0,"east",4),(0,-5,"north",4),(0,5,"south",4)],
  {"fight":[[0,0,5]],"fire":[-3.6,2.8],"event":[[3.4,-2.6]],"find":[[3.6,3]]},
  props=[lantern(4.6,-3.4,180),coffin(-3.6,-2.8,70)],
  features={"puddles":[[1,1,1.5,.5]]},windows=[(-2,-3,2)],lights=[(-4.6,-3.8,6),(4.4,3.8,5)])
piece("bake_house",["almonry","end"],"kitchen",
  [rect(-10,-8,10,7)],
  [(-10,0,"west",5),(0,7,"south",5),(10,2,"east",5)],
  {"fight":[[0,-0.5,8]],"fire":[-7.6,4.4],"exit":[[0,-6.6,1.4]],"event":[[6,-5]],"find":[[8,5]]},
  props=[brazier(-4,-6.6),brazier(4,-6.6),brazier(-8.6,-6.6),brazier(8.6,-6.6),tomb(-3.6,1.6),tomb(3.6,1.6)],
  floor="slab",north="arcade",south="parapet",
  windows=[(-6,-4,2),(5,-4,2)],lights=[(-8.6,5.6,6),(8.6,5.6,6)],art=[["drum",8.6,-3,80],["drum",8.6,-1.8,85]])
piece("herb_garden",["almonry","side"],"garden",
  [rect(-6,-6,6,6)],
  [(-6,1,"west",4),(6,1,"east",4),(0,-6,"north",4),(0,6,"south",4)],
  {"fight":[[0,0,5.5]],"find":[[0,-3.6]]},
  props=[tree(-4,-4),statue(3.8,-4.4),grave(3.8,3.8,1,8),grave(-4,4,2,-8)],
  floor="garden",features={"roses":[[0,0,1.6]]},windows=[(1,-3.6,2)],lights=[(0,-5,6)])

# ---- The graveyard: places in a landscape, around (0, 0) -----------------------------------------
def rows(xs,zs,skip=()):
    return [grave(x,z,(i+j)%3,(-8,5,0,9)[(i*3+j)%4]) for i,x in enumerate(xs) for j,z in enumerate(zs) if (i,j) not in skip]

place("lych_gate",["graveyard","start"],13,{"start":[-5,1],"fire":[-4,-5],"exit":[[-9.6,1,1.4]],"fight":[[6,2,6]],"find":[[5,-7]]},
  props=[cart(1,-7,12),lantern(-8,-2.6),lantern(-8,4.4),tree(7,-8),tomb(5,7,10)],
  walls=[(-10,-9,-10,-2,.8),(-10,4,-10,10,.8),(-10,-9,-3,-10,.8)],
  ground=[("cobble",{"circle":[-5,1,6.5]}),("gravel",{"wall":[-10,1,12,1,4]})],lights=[(-8.6,-7,6),(-8.6,8,5)])
place("old_yew",["graveyard","open"],14,{"fire":[6,7],"fight":[[0,6,7],[7,-4,6]],"event":[[0,4]],"find":[[0,-7]]},
  props=[prop("tree",0,0,1.1),prop("tree_b",-3,-1.6,.6),prop("tree_b",2.8,-1.8,.6,50)]+[grave(round(9*__import__("math").cos(a/9*6.283),1),round(9*__import__("math").sin(a/9*6.283),1),a%3,a*17%30-15) for a in range(9) if a not in(2,6)],
  ground=[("earth",{"circle":[0,0,7]}),("grass",{"circle":[0,0,4]})],features={"roses":[[0,0,3]]},lights=[(0,2,7),(-3,2.4,4)])
place("poor_rows",["graveyard","open"],17,{"fire":[13,0],"fight":[[-7,0,7],[7,-8,6],[6,8,6]],"event":[[0,0]],"find":[[-13,9]]},
  props=rows([-12,-8,-4,4,8,12],[-11,-6,6,11],{(1,1),(4,2),(2,3)})+[coffin(0,-9,80),lantern(0,3)],
  ground=[("earth",{"wall":[-15,0,15,0,5]}),("mud",{"circle":[4,-8,3.5]})],art=[["bones",9,3.4],["bones",-6,-3]])
place("mausoleum",["graveyard","landmark"],18,{"fire":[-12,9],"fight":[[0,8,7],[11,4,6]],"event":[[0,2.6]],"find":[[0,-13],[12,-10]]},
  props=[column(-5,.8),column(5,.8),brazier(-2.6,1.4),brazier(2.6,1.4),statue(-9,4),statue(9,4,True),tomb(-11,-2,80),tomb(12,-3,95)],
  masses=[("building",[(-7,-9),(7,-9),(7,-1),(2,-1),(2,-3),(-2,-3),(-2,-1),(-7,-1)])],
  ground=[("flagstone",rect(-10,-1,10,7)),("gravel",{"wall":[0,6,0,17,4]})],lights=[(-3,.2,7),(3,.2,7)])
place("angels",["graveyard","open"],15,{"fire":[0,11],"fight":[[0,0,7],[-8,7,5]],"event":[[0,-8]],"find":[[0,-11]]},
  props=[statue(-4,-8),statue(4,-8,True),statue(-4,-2,True),statue(4,-2),statue(-4,4),statue(4,4,True),grave(-10,-4,1),grave(-10,1,2),grave(10,-5,0),grave(10,0,2),tomb(0,-10.4)],
  ground=[("flagstone",{"wall":[0,-11,0,12,5]})],lights=[(0,-9,7)])
place("sunk_road",["graveyard","lane"],16,{"fire":[-13,0],"fight":[[0,0,6],[10,8,5],[-9,-8,5]],"event":[[4,0]],"find":[[12,-9]]},
  walls=[(-14,-4,-5,-4,.9),(0,-4,13,-4,.9),(-12,4,2,4,.9),(7,4,14,4,.9)],
  props=[cart(9,1.6,170),lantern(-3,-2.8),lantern(4.6,3,180),grave(-8,9,1),grave(-4,10,2),grave(5,-10,0),tree(-13,10,True)],
  ground=[("mud",{"wall":[-15,0,15,0,6]})],art=[["drum",-9,2.4,10]])
place("terrace",["graveyard","landmark"],17,{"fire":[0,3],"fight":[[0,-1,7],[0,13,5]],"event":[[0,-5]],"find":[[-7,-7],[8,-6]]},
  walls=[(-11,-9,11,-9,.9),(-11,-9,-11,-3,.9),(-11,3,-11,8,.9),(11,-9,11,1,.9),(11,7,11,8,.9),(-11,8,-3,8,.9),(3,8,11,8,.9)],
  props=[brazier(-3.6,7),brazier(3.6,7),tomb(-6,-4,5),tomb(6,-4,-5),tomb(-6,2),coffin(6,2,85,True),column(-9,-7),column(9,-7)],
  ground=[("flagstone",rect(-11,-9,11,8)),("gravel",{"wall":[0,8,0,17,5]})],lights=[(0,-8,8)])
place("digger_hut",["graveyard","yard"],15,{"fire":[2,5],"fight":[[4,4,6],[-9,8,5]],"event":[[2,2]],"find":[[-10,-9]]},
  masses=[("building",[(-9,-9),(0,-9),(0,-3),(-9,-3)])],
  props=[cart(7,-4,-20),coffin(4,-7,90),coffin(6.4,-7.4,84),coffin(5,8.6,20,True),lantern(1.2,-2.2),tree(10,8,True,30),grave(-3,10,0)],
  walls=[(-9,2,-9,9,.8)],ground=[("earth",{"circle":[2,2,9]}),("mud",{"circle":[7,8,4]})],art=[["drum",1.4,-6.4,80],["drum",1.4,-7.4,84]])
place("open_graves",["graveyard","open"],16,{"fire":[-12,-2],"fight":[[0,0,8],[9,-9,5]],"event":[[0,0]],"find":[[12,10]]},
  props=[coffin(-6,-6,0,True),coffin(0,-8,8,True),coffin(6,-5,-6,True),coffin(-7,5,4,True),coffin(1,7,-4,True),coffin(8,6,0,True),lantern(-2,-1),grave(-11,8,1),grave(12,-3,2),tree(-12,-10)],
  ground=[("mud",{"circle":[0,0,11]}),("earth",{"circle":[0,0,7]})],art=[["bones",3,1],["bones",-4,2,30],["bones",9,1,60]])
place("bier_green",["graveyard","open"],13,{"fire":[6,4],"fight":[[-3,3,6]],"event":[[0,0]],"find":[[-9,-6]]},
  props=[well(0,-3),tree(-8,-7,False,20),tree(8,-6,True,60),tomb(-6,6,-12),lantern(3,-1)],
  ground=[("grass",{"circle":[0,0,11]}),("cobble",{"circle":[0,-2,5]})],features={"puddles":[[3,2,1.6,.5]]})
place("lost_chapel",["graveyard","landmark"],18,{"fire":[0,11],"fight":[[0,0,7],[12,6,5]],"event":[[0,-6]],"find":[[0,-8],[-12,-8]]},
  masses=[("ruin",[(-9,-12),(9,-12),(9,-10),(-9,-10)])],
  walls=[(-8,-10,-8,-4,1),(-8,1,-8,6,1),(8,-10,8,-2,1),(8,3,8,6,1),(-8,6,-3,6,1),(3,6,8,6,1)],
  props=[column(-4.4,-5),column(4.4,-5),column(-4.4,1),column(4.4,1),tomb(0,-7),brazier(-6.4,-8.6),brazier(6.4,-8.6),grave(-13,3,0),grave(-12,7,1),grave(13,-4,2)],
  ground=[("flagstone",rect(-8,-10,8,6))],lights=[(-2,-7.6,7),(2,-7.6,7)],art=[["bones",2,3],["bones",-5,4]])
place("wall_gate",["graveyard","end"],14,{"fire":[-7,6],"fight":[[0,2,7]],"exit":[[0,-9,1.6]],"event":[[0,-3]],"find":[[9,7]]},
  walls=[(-13,-10,-3,-10,1.2),(3,-10,13,-10,1.2)],
  props=[statue(-4.6,-7.6),statue(4.6,-7.6,True),brazier(-7.6,-7),brazier(7.6,-7),tomb(-9,1,80),tomb(9,1,100)],
  ground=[("flagstone",{"circle":[0,-4,7]}),("gravel",{"wall":[0,-4,0,14,4.5]})],lights=[(-3,-9,6),(3,-9,6)])
place("vault",["graveyard","shut"],9,{"fire":[0,5],"fight":[[0,0,6]],"find":[[0,-5]],"event":[[0,-3]]},
  props=[coffin(-5,-3,10),coffin(-5,2,-6),coffin(5,-3,-8),coffin(5,2,6),brazier(-3,-6),brazier(3,-6)],
  ground=[("flagstone",{"circle":[0,0,9]})],lights=[(0,-6.6,8)])

# ---- The lych lane: a road uphill between fields ---------------------------------------------------
def shrine(x,z,yaw=0): return prop("wayside_shrine",x,z,.8,yaw)
place("coach",["lane","start"],14,{"start":[-3,7],"fight":[[2,-1,4]],"event":[[0,0]],"find":[[8,4]]},
  props=[prop("coach_wreck",-2,-1,1.3,14,[1.4,0],True),prop("dead_horse",4,-2.4,.7,-20),lantern(-6,2),grave(9,-8,1),tree(-10,-7,True),tree(10,8)],
  ground=[("mud",{"wall":[0,14,0,-14,7]}),("mud",{"circle":[2,-1,5]})],features={"puddles":[[-3,3,1.7,.6],[4,2,1.2,.4]]},art=[["drum",1.6,2.6,30],["bones",6,-5]])
place("road_shrine",["lane","shrine"],13,{"fire":[4,4],"fight":[[0,8,5]],"event":[[0,-2]],"find":[[-8,4]]},
  props=[shrine(0,-4.4),lantern(-6,3),prop("milestone",7,-3,.4),tree(-8,-6,False,20)],
  walls=[(-13,-8,-4,-8,.9),(4,-8,13,-8,.9)],
  ground=[("grass",{"circle":[0,0,11]}),("cobble",{"circle":[0,-2,4.5]}),("mud",{"wall":[-13,6,13,2,5]})],lights=[(0,-3.6,7)])
place("table_oak",["lane","landmark"],16,{"fire":[-10,8],"fight":[[3,1,5]],"event":[[0,-4]],"find":[[-11,-6]]},
  props=[prop("tree",0,-8,1.3),prop("wayside_table",0,-5.4,.6),cart(-9,2,30),lantern(6,7),tree(10,-9,True,40)],
  walls=[(-14,11,-3,12,.9),(6,12,14,10,.9)],
  ground=[("grass",{"circle":[0,0,15]}),("earth",{"circle":[0,-4,8]}),("mud",{"wall":[0,16,0,2,4.5]})])
place("ford",["lane","open"],15,{"fight":[[0,0,7]],"event":[[0,0]],"find":[[10,-8]]},
  walls=[(-13,-5,-4,-5,.9),(4,5,13,5,.9)],
  props=[cart(-7,3,-8),lantern(3,-4),lantern(-3,6),prop("tree_b",10,1,.6),tree(-11,8)],
  ground=[("mud",{"wall":[-15,0,15,0,8]}),("mud",{"wall":[0,-15,0,15,5]})],features={"puddles":[[-9,0,2.6,.8],[-3,1,2,.6],[3,-1,2.4,.7],[9,0,2.6,.8]]},art=[["drum",7,-3,70]])
place("farm",["lane","yard"],17,{"fire":[6,8],"fight":[[8,-6,5]],"event":[[-3,-2.4],[4,11]],"find":[[-11,-9]]},
  masses=[("building",[(-10,-10),(2,-10),(2,-4),(-10,-4)])],
  props=[prop("trough",7,2,.7,90),prop("haycock",11,-9,1.2),prop("haycock",12,-3,1.1),prop("gatepost",-3,12,.35),prop("gatepost",9,12,.35),cart(-9,4,-24),lantern(3.4,-3)],
  walls=[(-14,12,-3,12,.8),(9,12,14,12,.8),(-14,0,-14,12,.8)],
  ground=[("earth",{"circle":[0,2,11]}),("mud",{"wall":[4,16,2,-2,4]})],lights=[(-3,-3.8,7)],art=[["drum",1,-3,40],["bones",10,6]])
# The farm as it is now (recipe of the Lych Lane, `rebuilt`): crooked houses, each turned a little from the next, with gardens and fences between them.
# In metres of the map, since the farm lies there mirrored: (36, 106) is its middle.
def lay_farm():
    X=lambda x:round(36-x,2); Z=lambda z:round(z-106,2); homes=[]; block=[]; art=[]; rails=[]; props=[]; g=[]
    def home(name,x,z,yaw,side=1): homes.append([name,X(x),Z(z),-yaw,-side]); block.extend(poly(*q) for q in oldhouses.plan(name,X(x),Z(z),-yaw,-side))
    def fence(*p): rails.extend(wall(X(a[0]),Z(a[1]),X(b[0]),Z(b[1]),.30) for a,b in zip(p,p[1:]))
    def thing(mesh,x,z,r,yaw=0,to=None,mid=False): props.append(prop(mesh,X(x),Z(z),r,-yaw,to and [-to[0],to[1]],mid))
    def lies(mesh,x,z,yaw=0,s=1): art.append([mesh,X(x),Z(z),-yaw,s])
    def spot(kind,x,z,rx,rz,seed): g.append((kind,{"poly":[[X(a),Z(b)] for a,b in oldhouses.blob(x,z,rx,rz,seed)]}))
    def lane(kind,w,seed,*p): g.extend((kind,{"circle":[X(a),Z(b),q]}) for a,b,q in oldhouses.trodden(p,w,seed))
    home("oh_dwelling",40.9,99.9,5); home("oh_barn",21.4,96.8,-7); home("oh_cot",48.9,95.2,-9); home("oh_far",29.8,88.4,8); home("oh_byre",48.0,113.2,6)
    # the garden before the byre, the yard to the south, the paddock in the west
    fence((40.4,117.8),(45.0,118.4),(51.4,117.8),(51.9,114.0)); fence((25.6,118.2),(21.8,117.7),(21.3,113.2)); fence((40.2,117.6),(40.6,114.6))
    thing("gatepost",39.4,118.2,.3); thing("gatepost",26.6,118.2,.3); thing("oh_oven",36.2,97.6,.8,-8); thing("oh_supper",43.4,100.62,.5,4,[1.1,0],True); thing("oh_supper_b",37.3,111.4,.5,9,[1.3,0],True)
    thing("oh_trough",27.2,108.2,.42,-24,[.65,0],True); thing("cart",22.6,107.0,.6,18,[1.4,0]); thing("lantern",34.8,103.2,.25); thing("lantern",33.4,90.6,.25); thing("woodpile",51.9,94.4,.45,-9)
    thing("scarecrow",42.6,115.6,.3,12)
    for q in (("oh_beds",43.2,112.4,4),("oh_sacks",24.8,98.2,-7),("oh_sacks_b",50.6,114.3,30),("bones",24.8,112.4,0),("oh_steps",39.2,101.0,-14),("oh_steps",47.6,96.6,10),("tuft",18.6,97.9,0),("tuft",45.9,96.9,40),("tuft",27.6,88.9,0),("stones",37.0,103.0,20),("stones",46.2,117.2,80),("tuft",38.0,101.0,10),("tuft",44.0,114.9,70),("tuft",33.0,88.0,0)): lies(*q)
    spot("earth",36,108,11.5,8.2,1); spot("earth",29,100.5,7,5.5,2); spot("grass",24.0,111.5,3.6,2.4,3); spot("grass",38.0,113.8,2.6,1.7,4); spot("grass",45.6,107.6,3.0,1.3,5); spot("grass",36.6,101.2,1.3,1.6,6); spot("grass",25.4,102.6,2.2,1.3,7); spot("grass",30.2,107.2,2.0,1.0,8); spot("grass",44.0,103.6,1.7,.7,14)
    lane("mud",2.0,41,(52,104.2),(47,105.6),(42,106),(37.4,105.8),(33.6,103.6),(32.6,98.6),(33.6,94.6),(35.4,91.6),(36.2,86.6)); lane("mud",1.7,42,(35,105.4),(33.4,110),(32.6,114.6),(32.6,121)); lane("mud",1.4,43,(33.4,102),(28.6,100.2),(24.4,99.0),(20.4,98.2)); lane("mud",1.1,44,(43.4,106.4),(44.9,109.4),(45.2,112),(47.6,114.6)); lane("mud",1.1,45,(48.6,100.4),(48.8,97.4)); lane("mud",1.1,46,(34.8,92.2),(31.8,90.4),(30.6,89.4))
    spot("gravel",41.6,101.0,2.2,.5,9); spot("earth",36.2,99.2,1.0,.7,12); spot("grass",43.2,112.5,2.2,2.2,13); spot("earth",43.2,112.4,1.9,1.9,60)
    place("farm_now",["rebuilt"],17,{},props=props,ground=g,art=art,features={"puddles":[[X(34.2),Z(107.6),1.1,.38],[X(28.6),Z(103.6),.8,.3],[X(48.6),Z(103.8),.9,.3],[X(33.8),Z(116.4),.7,.3]]})
    p=P[-1]; p["art"]["lights"]=[{"candles":[X(43.5),Z(100.6),1,.1,.74]}]; p["area"]["block"]=block; p["area"]["rails"]=rails; p["art"]["homes"]=homes; p["art"]["masses"]=[{"kind":"home","shape":b} for b in block]
lay_farm()
# Houses between the places (recipe of the Lych Lane, `plots`; docs/MAPS.md): all in metres of the map, round `at`. The same kit as at the farm; the Almonry can use it as it is.
class Plot:
    def __init__(s,key,at): s.key,s.at=key,at; s.homes=[]; s.block=[]; s.art=[]; s.rails=[]; s.props=[]; s.g=[]; s.masses=[]; s.lights=[]; s.puddles=[]
    def to(s,x,z): return round(x-s.at[0],2),round(z-s.at[1],2)
    def home(s,name,x,z,yaw,side=1): X,Z=s.to(x,z); s.homes.append([name,X,Z,yaw,side]); s.block.extend(poly(*q) for q in oldhouses.plan(name,X,Z,yaw,side))
    def fence(s,*p): s.rails.extend(wall(*s.to(*a),*s.to(*b),.30) for a,b in zip(p,p[1:]))
    def wall(s,x0,z0,x1,z1): s.block.append(wall(*s.to(x0,z0),*s.to(x1,z1),.9))
    def thing(s,mesh,x,z,r,yaw=0,to=None,mid=False): s.props.append(prop(mesh,*s.to(x,z),r,yaw,to,mid))
    def lies(s,mesh,x,z,yaw=0,k=1): s.art.append([mesh,*s.to(x,z),yaw,k])
    def spot(s,kind,x,z,rx,rz,seed): s.g.append((kind,{"poly":[[*s.to(a,b)] for a,b in oldhouses.blob(x,z,rx,rz,seed)]}))
    def lane(s,kind,w,seed,*p): s.g.extend((kind,{"circle":[*s.to(a,b),q]}) for a,b,q in oldhouses.trodden(p,w,seed))
    def mass(s,kind,*p): P_=[s.to(*q) for q in p]; s.block.append(poly(*P_)); s.masses.append({"kind":kind,"shape":poly(*P_)})
    def candle(s,x,z,y=.74): s.lights.append({"candles":[*s.to(x,z),1,.1,y]})
    def done(s):
        place(s.key,["plot"],1,{},props=s.props,ground=s.g,art=s.art,features={"puddles":[[*s.to(x,z),a,b] for x,z,a,b in s.puddles]} if s.puddles else None,mirror=False); p=P[-1]
        if s.block: p["area"]["block"]=s.block
        if s.rails: p["area"]["rails"]=s.rails
        if s.homes: p["art"]["homes"]=s.homes
        if s.lights: p["art"]["lights"]=s.lights
        solid=s.masses+[{"kind":"home","shape":b} for b in s.block if "poly" in b and not any(m["shape"]==b for m in s.masses)]
        if solid: p["art"]["masses"]=solid
def lay_lane():
    # the first house after the coach: somebody still lives there, and lays the table every evening
    p=Plot("plot_first",(52,188)); p.home("oh_tall",51.6,187.6,-6)
    p.spot("earth",52.0,189.4,4.0,1.7,101); p.lane("mud",1.2,102,(53.0,188.5),(54.4,189.8),(56.2,190.8)); p.thing("oh_supper",50.2,190.3,.5,5,[1.1,0],True); p.candle(50.3,190.2)
    p.lies("oh_sacks_b",54.5,188.3,20); p.lies("oh_steps",52.9,188.2,-8); p.lies("tuft",49.3,188.3,10); p.lies("tuft",47.2,189.0,60); p.lies("stones",54.3,190.9,40); p.done()
    # the charcoal burner's: long, low, its kiln gone out
    p=Plot("plot_burner",(31,184)); p.home("oh_low",31.6,183.8,7); p.spot("earth",31.4,186.0,4.8,1.9,111); p.lane("mud",1.2,112,(32.6,184.6),(33.4,186.2),(34.6,187.6)); p.thing("woodpile",27.25,180.86,.45,8); p.lies("oh_sacks",28.9,185.5,12); p.lies("tuft",26.4,184.9,0); p.lies("tuft",35.5,184.6,50); p.lies("stones",27.2,186.9,30); p.done()
    # above the first shrine: nobody at home; the garden is dug over
    p=Plot("plot_shrine",(45,155)); p.home("oh_cot",45.6,155.4,6,-1); p.spot("earth",45.0,157.2,3.0,1.2,121); p.lane("mud",1.1,122,(44.6,156.4),(46.6,158.6),(49.0,160.8)); p.lies("oh_steps",44.4,156.3,8); p.lies("oh_beds",39.6,157.6,-5); p.spot("earth",39.6,157.6,2.2,2.3,123); p.fence((37.4,160.4),(36.9,155.2)); p.fence((37.4,160.4),(42.2,160.0)); p.lies("tuft",48.4,156.0,20); p.lies("tuft",41.8,156.2,70); p.done()
    # where thorn has taken a yard back, one house still has a light
    p=Plot("plot_thorn",(56,90)); p.mass("thicket",(38,78),(38,82),(40,82),(40,86),(42,86),(42,88),(52,88),(52,86),(54,86),(54,88),(56,88),(56,90),(58,90),(58,92),(62,92),(62,90),(64,90),(64,84),(62,84),(62,82),(54,82),(54,78),(52,78),(52,76),(50,76),(50,74),(46,74),(46,76),(40,76),(40,78)); p.home("oh_tall",59.4,91.1,5,-1)
    p.spot("earth",58.8,93.0,3.0,1.0,131); p.lane("mud",1.1,132,(58.4,93.2),(57.4,95.0),(56.0,96.4)); p.lies("oh_steps",58.5,92.5,10); p.lies("oh_sacks",62.0,93.2,-20); p.lies("tuft",56.4,92.6,0); p.done()
    # a byre by the well, its door barred
    p=Plot("plot_well",(95,76)); p.home("oh_byre",94.4,76.6,-6,-1); p.spot("earth",93.6,78.2,3.4,1.1,141); p.thing("oh_rack",97.95,77.0,.45,-12,[.75,0],True); p.lies("tuft",91.6,77.3,0); p.lies("tuft",97.0,77.6,80); p.lies("bones",97.6,79.4,30); p.done()
    # the barn of the hay field stands empty, and its floor is swept
    p=Plot("plot_barn",(129,86)); p.home("oh_barn",129.4,87.3,-7,-1); p.spot("earth",128.6,89.0,4.4,1.3,151); p.lies("oh_threshing",126.4,90.2,-10); p.lies("oh_sacks",134.2,89.4,15); p.lies("tuft",124.6,88.2,0); p.lies("tuft",134.0,88.6,40); p.done()
    # the first house that the silence has been in: its roof lies in it, and nobody has carried a stone away
    p=Plot("plot_hill",(113,37)); p.home("oh_fallen",113.4,38.0,-6); p.spot("earth",113.6,39.4,3.4,1.2,161); p.spot("grass",111.0,39.0,1.0,.5,162); p.fence((118.4,39.6),(121.0,41.4)); p.lies("oh_sacks_b",110.8,39.6,-30); p.lies("stones",116.9,39.4,10); p.lies("tuft",110.0,38.9,0); p.lies("tuft",117.4,38.7,60); p.done()
    # and by the last bend one that is half gone
    p=Plot("plot_bend",(100,29)); p.home("oh_torn",100.4,29.8,-8); p.spot("earth",100.8,31.3,3.0,1.1,171); p.lies("stones",103.8,30.0,70); p.lies("tuft",97.9,30.7,30); p.done()
    # the barn yard of the farm: a floor of clay, swept to the last grain, and a rack without a blade
    p=Plot("plot_barnyard",(23,101)); p.spot("mud",23.6,102.4,2.5,1.7,181); p.lies("oh_threshing",23.6,102.4,6); p.thing("oh_rack",16.9,100.6,.45,-10,[.75,0],True); p.lies("tuft",18.9,101.0,0); p.lies("stones",26.6,104.4,15); p.done()
lay_lane()

# The Almonry: single houses where its long rows were (recipe, `plots`). In its west somebody still lives, in the middle two have fallen in, and towards the cloister
# hardly one is whole. Hunger shows more than in the lane: this is where bread was given out. What a house takes of the map is checked by tools/maps/gaps.py.
def lay_almonry():
    def plot(key,at,*homes,**more):        # homes: name, x, z, yaw, side; round each some earth is trodden, and grass grows at its corners
        p=Plot("alms_"+key,at); [p.home(*h) for h in homes]
        for i,(n,x,z,yaw,*_) in enumerate(homes): k=sum(map(ord,key))+i*7; p.spot("earth",x,z+1.3,2.6+(k%5)*.3,1.0+(k%3)*.15,600+k); p.lies("tuft",x-2.6-(k%4)*.2,z+.75,k*37%360); k%3 and p.lies("stones",x+2.7,z+1.0,k*53%360)
        return p
    # --- the near half
    p=plot("west",(35,94),("oh_tall",35.3,94.4,5,-1)); p.lies("oh_steps",34.4,95.6,-6); p.lies("oh_sacks_b",38.7,95.0,25); p.done()
    p=plot("bend",(49,85),("oh_low",49.6,85.6,-5)); p.lies("oh_sacks",46.4,87.0,-15); p.lies("oh_bowls_b",50.6,87.3,8); p.done()
    p=plot("corner",(58,81),("oh_cot",57.9,82.2,7)); p.lies("oh_steps",58.9,83.4,10); p.done()
    p=plot("upper",(64,61),("oh_wide",64.4,60.7,-4,-1)); p.thing("oh_oven",60.15,61.0,.8,12); p.lies("oh_sacks_b",67.9,61.9,-20); p.done()
    p=plot("green",(47,57),("oh_far",47.0,57.4,6)); p.lies("oh_steps",48.2,58.6,-8); p.done()
    # where bread was given out: the hatch is open, the tray is empty, and the line of bowls still waits before it
    p=Plot("alms_hatch",(66,91)); p.home("oh_alms",65.8,91.55,-1.5); p.wall(57,91,61.5,91); p.wall(70.1,91,75,91); p.lies("oh_bowls",65.3,97.7,82); p.lies("oh_bowls_b",70.6,96.2,35); p.lies("oh_sacks",62.0,92.9,15); p.lies("tuft",70.6,92.0,40); p.done()
    # the long table of the poor, under the open sky: the first thing one sees beyond the gate
    p=Plot("alms_table",(34,124)); p.thing("oh_board",34.6,124.4,.5,-7,[2.5,0],True); p.spot("earth",34.6,124.8,3.9,1.5,651); p.lies("oh_bowls_b",30.6,122.9,-38); p.lies("oh_sacks_b",38.3,122.8,40); p.done()
    # two beside the road from the gate, so that one comes into a village
    p=plot("road",(33,104),("oh_far",33.0,104.6,-5)); p.lies("oh_steps",34.1,105.8,8); p.lies("oh_sacks_b",36.2,105.4,-25); p.done()
    p=plot("gate_row",(21,114),("oh_slim",21.5,114.5,4)); p.done()
    p=plot("lane",(73,82),("oh_slim",72.6,82.2,-6)); p.fence((75.6,82.0),(78.8,81.2)); p.fence((67.2,83.2),(70.0,82.6)); p.done()
    p=plot("south",(50,133),("oh_dwelling",50.2,133.2,5,-1)); p.fence((53.0,133.2),(59.8,133.6)); p.lies("oh_beds",57.3,131.4,3); p.spot("earth",57.3,131.4,2.1,2.1,652); p.lies("oh_steps",49.2,134.5,6); p.done()
    p=plot("pantry",(64,10),("oh_low",62.6,10.5,4,-1),("oh_tall",47.2,10.5,-5)); p.done()
    p=plot("orchard",(83,8),("oh_cot",83.6,8.6,-6,-1)); p.lies("oh_bowls_b",82.4,10.4,-10); p.done()
    p=plot("wash",(20,38),("oh_dwelling",19.6,38.5,-4)); p.lies("oh_sacks",16.2,40.0,10); p.lies("oh_steps",20.6,39.7,4); p.done()
    p=plot("stairs",(33,37),("oh_slim",32.6,37.0,7,-1)); p.done()
    # --- the middle: a hamlet in the thorn; the first two that have fallen in look east
    p=Plot("alms_middle",(104,92)); p.mass("thicket",(84,106),(84,110),(86,110),(86,112),(90,112),(90,114),(94,114),(94,112),(96,112),(96,110),(98,110),(98,106),(100,106),(100,102),(102,102),(102,100),(112,100),(112,96),(114,96),(114,90),(112,90),(112,86),(114,86),(114,84),(116,84),(116,80),(118,80),(118,76),(120,76),(120,74),(122,74),(122,70),(124,70),(124,68),(126,68),(126,58),(128,58),(128,54),(126,54),(126,52),(124,52),(124,54),(122,54),(122,58),(124,58),(124,60),(122,60),(122,62),(120,62),(120,64),(118,64),(118,66),(116,66),(116,68),(112,68),(112,70),(110,70),(110,72),(108,72),(108,76),(106,76),(106,80),(104,80),(104,82),(102,82),(102,84),(98,84),(98,86),(96,86),(96,92),(98,92),(98,96),(94,96),(94,98),(88,98),(88,100),(86,100),(86,106))
    p.home("oh_barn",104.6,93.4,5,-1); p.done()
    p=plot("crossing",(91,114),("oh_far",91.7,113.6,4,-1)); p.lies("oh_sacks_b",94.9,114.6,-30); p.done()
    p=plot("row",(106,100),("oh_wide",105.4,100.5,4)); p.lies("oh_steps",104.9,101.7,0); p.lies("oh_bowls_b",109.8,101.5,-6); p.done()
    p=plot("first",(112,86),("oh_fallen",112.3,86.3,-5)); p.lies("oh_sacks_b",115.9,87.0,30); p.done()
    p=plot("second",(123,71),("oh_torn",122.9,70.6,6,-1)); p.done()
    p=plot("kitchens",(105,41),("oh_slim",105.3,40.8,5)); p.done()
    p=plot("vale",(82,44),("oh_low",82.6,44.5,-5)); p.lies("oh_bowls_b",80.8,46.6,15); p.done()
    p=plot("top",(98,28),("oh_tall",98.2,28.6,6,-1)); p.lies("oh_steps",99.0,29.8,8); p.done()
    # --- the bakers' house, with the great oven before it: its fire is the last one that burns
    p=Plot("alms_bakers",(132,18)); p.mass("thicket",(125,15),(139,15),(139,20.2),(125,20.2)); p.home("oh_bake",131.6,20.85,1.5); p.lies("oh_sacks",138.9,21.9,-12); p.lies("tuft",126.0,21.3,0); p.done()
    # --- the far half
    p=Plot("alms_copse",(132,104)); p.mass("thicket",(122,104),(122,108),(124,108),(124,110),(128,110),(128,108),(130,108),(130,106),(132,106),(132,104),(136,104),(136,106),(140,106),(140,104),(142,104),(142,100),(140,100),(140,98),(128,98),(128,100),(126,100),(126,102),(124,102),(124,104)); p.home("oh_torn_b",126.0,110.4,-6); p.home("oh_fallen_b",137.6,106.4,5); p.spot("earth",126.4,111.6,2.8,1.0,661); p.spot("earth",137.4,107.8,3.3,1.0,662); p.lies("tuft",123.4,111.2,10); p.lies("stones",140.9,107.4,40); p.done()
    p=plot("brewers",(148,109),("oh_barn",148.4,111.9,-4)); p.thing("oh_oven",143.35,111.3,.8,-10); p.done()
    p=plot("garden",(150,73),("oh_shell",150.2,76.2,-5)); p.mass("thicket",(144,72),(144,74),(146,74),(146,76),(154,76),(154,70),(146,70),(146,72)); p.done()
    p=plot("north",(113,10),("oh_shell_b",113.0,10.4,4,-1)); p.done()
    p=plot("behind",(131,4),("oh_cot",130.6,4.7,5)); p.done()
    p=plot("field",(152,6),("oh_fallen",151.6,6.6,-5,-1)); p.done()
    p=plot("sleepers",(174,8),("oh_torn",174.6,8.5,-6)); p.done()
    p=plot("porters",(114,48),("oh_torn_b",113.9,48.2,5,-1)); p.done()
    p=plot("pans",(165,50),("oh_torn",164.9,50.4,-7,-1)); p.done()
    p=plot("gate",(171,46),("oh_fallen_b",171.2,46.2,6,-1)); p.done()
    p=plot("east",(183,28),("oh_shell",183.0,28.4,-4,-1)); p.done()
    p=plot("steps",(171,105),("oh_shell_b",172.0,106.2,-5)); p.done()
    p=plot("lastfield",(183,112),("oh_fallen",181.8,111.9,4)); p.done()
    p=plot("emptied",(147,135),("oh_torn",147.0,135.2,5)); p.lies("oh_sacks_b",150.6,136.2,-25); p.done()
    # the second table stands south of the hall; nobody has sat there this winter
    p=Plot("alms_table_b",(124,141)); p.thing("oh_board",124.6,141.2,.5,4,[2.5,0],True); p.spot("earth",124.6,141.5,3.9,1.6,671); p.lies("oh_bowls",124.2,143.7,3); p.lies("oh_sacks",129.4,140.6,20); p.done()
lay_almonry()
place("well_shrine",["lane","shrine"],16,{"fire":[6,5],"fight":[[0,6,6]],"event":[[0,-2]],"find":[[-10,-7]]},
  props=[shrine(0,-4.4),well(-6,1),tree(9,-7,False,60),tree(-10,7,True,10),tomb(8,-1,80),lantern(6,-6)],
  walls=[(-12,-9,-4,-9,.9),(4,-9,12,-9,.9)],
  ground=[("grass",{"circle":[0,0,14]}),("cobble",{"circle":[0,-1,5.5]})],features={"puddles":[[-6,3.4,1.6,.5]]},lights=[(0,-3.6,7)])
place("gallows",["lane","landmark"],17,{"fire":[-10,9],"fight":[[0,2,8]],"event":[[0,0]],"find":[[0,-10]]},
  props=[prop("gibbet",-4,-6,.5),prop("gibbet",4,-6,.5,180),prop("gibbet",0,-9,.5,90),grave(-9,-2,0),grave(-11,3,2),grave(9,-2,1),grave(11,3,0),prop("stump",7,7,.5)],
  ground=[("grass",{"circle":[0,0,16]}),("earth",{"circle":[0,-4,7]})],art=[["bones",-2,-4],["bones",5,-3,50]])
place("hill_shrine",["lane","shrine"],14,{"fire":[5,4],"fight":[[0,7,5]],"event":[[0,-2]],"find":[[9,-6]]},
  props=[shrine(0,-4.4),tree(-9,-5,True,80),prop("milestone",-6,-2,.4),lantern(6,-4)],
  walls=[(-11,-8,-3,-8,.9),(3,-8,11,-8,.9)],
  ground=[("grass",{"circle":[0,0,12]}),("cobble",{"circle":[0,-2,4.5]})],lights=[(0,-3.6,7)],art=[["bread_heel",1.2,-3.4],["grey_thread",-.8,-3.9]])
place("orchard",["lane","open"],16,{"fire":[0,10],"fight":[[0,0,7]],"event":[[0,0]],"find":[[11,9]]},
  props=[tree(x,z,(x+z)%2==0,(x*7+z*13)%90) for x in(-9,-3,3,9) for z in(-8,-1,6) if (x,z) not in((3,-1),(-3,6))]+[prop("cart",12,2,.6,90,[1.4,0])],
  ground=[("grass",{"circle":[0,0,16]})])
place("hay_field",["lane","open"],17,{"fire":[9,9],"fight":[[0,0,8]],"event":[[0,0]],"find":[[-12,-9]]},
  props=[prop("haycock",-8,-6,1.2),prop("haycock",7,-8,1.1),prop("haycock",10,3,1.2),prop("haycock",-9,6,1.1),prop("scarecrow",0,-4,.4)],
  ground=[("stubble",{"circle":[0,0,16]})])
place("charcoal",["lane","yard"],15,{"fire":[-6,7],"fight":[[4,2,6]],"event":[[0,0]],"find":[[8,-9]]},
  masses=[("building",[(-9,-9),(-1,-9),(-1,-3),(-9,-3)])],
  props=[prop("stump",5,-4,.5),prop("stump",8,-1,.5),brazier(0,2),coffin(9,7,80),cart(-8,1,60)],
  ground=[("earth",{"circle":[0,0,13]})],art=[["drum",1,-6,80],["drum",1.2,-4.8,84]])
place("lych_foot",["lane","end"],17,{"fire":[-9,9],"fight":[[0,1,9]],"exit":[[0,-10,1.8]],"event":[[0,-4]],"find":[[11,8]]},
  walls=[(-16,-11,-3.2,-11,1.3),(3.2,-11,16,-11,1.3)],
  props=[statue(-5,-8),statue(5,-8,True),brazier(-2.6,-8.6),brazier(2.6,-8.6),tomb(-10,-2,80),tomb(10,-2,100),tree(-13,6),cart(9,4,-160)],
  ground=[("flagstone",{"circle":[0,-7,7]}),("cobble",{"wall":[0,-7,0,16,6]})],lights=[(-3,-9.8,8),(3,-9.8,8)])

# ---- The almonry as a landscape: yards and kitchens under broken roofs -------------------------------
def table_(x,z,yaw=0): return prop("trestle_table",x,z,.6,yaw,[1.2,0],True)
def barrel(x,z): return prop("barrel",x,z,.45)
def line_(x,z,yaw=0): return prop("wash_line",x,z,.3,yaw)
place("outer_gate",["alms","start"],14,{"start":[-4,6],"fire":[-7,-2],"exit":[[-9.4,7,1.4]],"fight":[[6,-4,5]],"event":[[-5,-3]],"find":[[9,6]]},
  walls=[(-11,-8,3,-9,1),(-11,-8,-11,4,1),(-11,10,-11,12,1)],
  props=[cart(3,4,-14),lantern(-9,2),table_(-2,-6),barrel(1.6,-6.8),barrel(2.8,-6.2),tree(9,-8,True,20)],
  ground=[("cobble",{"circle":[-2,0,11]})],features={"puddles":[[2,0,1.8,.6]]},lights=[(-9,-7,6)])
place("bread_queue",["alms","open"],16,{"fire":[-11,7],"fight":[[2,2,7]],"event":[[0,-5]],"find":[[11,-8]]},
  walls=[(-9,-7,9,-7,.9),(-12,3,-4,3,.6),(4,8,12,8,.6)],
  props=[table_(-5,-4.6),table_(0,-4.6),table_(5,-4.6),barrel(9.4,-4),barrel(9,-2.8),lantern(-7,-1),lantern(8,4,180),well(-8,9)],
  ground=[("cobble",{"circle":[0,0,15]}),("mud",{"wall":[0,14,0,-3,5]})],lights=[(-3,-6.2,7),(4,-6.2,7)])
place("wash_green",["alms","open"],17,{"fire":[11,8],"fight":[[0,1,8]],"event":[[0,0]],"find":[[-12,-8]]},
  props=[line_(-8,-6),line_(-2,-7,8),line_(5,-5,-6),line_(-6,3,4),line_(2,5,-8),line_(9,2,10),prop("trough",0,-1.6,.7),prop("trough",-11,6,.7,90),lantern(12,-6)],
  ground=[("grass",{"circle":[0,0,16]}),("flagstone",{"circle":[0,-1,4]})],features={"puddles":[[2,-1,2.2,.8],[-10,4,1.6,.5]]})
place("kitchens",["alms","landmark"],18,{"fire":[-13,8],"fight":[[0,1,7],[11,8,5]],"event":[[6,-4.6]],"find":[[-7,-7]]},
  walls=[(-10,-9,10,-9,1.1),(-10,-9,-10,-2,1.1),(-10,4,-10,8,1.1),(10,-9,10,-1,1.1),(-10,8,-2,8,1),(4,8,10,8,1)],
  props=[brazier(-6,-7),brazier(-3,-7),table_(-5,-1),table_(4,2),table_(-4,4.6),barrel(8.4,-7.4),barrel(8.6,-6),column(-5,-4),column(3,-4)],
  ground=[("flagstone",rect(-10,-9,10,8))],lights=[(-4.4,-8,8),(5,-8,6)],art=[["drum",7,-7.6,60]])
place("oven_house",["alms","landmark"],17,{"fire":[-12,8],"fight":[[0,3,7]],"event":[[0,-3.4]],"find":[[11,-7]]},
  masses=[("building",[(-7,-13),(7,-13),(7,-7),(-7,-7)])],
  props=[prop("great_oven",0,-6.2,1.1),brazier(-5,-5.6),brazier(5,-5.6),table_(-8,1,80),barrel(8,-5),barrel(9,-4),cart(8,6,30),lantern(-4,8)],
  ground=[("flagstone",{"circle":[0,-2,8]}),("earth",{"circle":[0,4,9]})],lights=[(-2.4,-6.4,9),(2.4,-6.4,9)],art=[["drum",10,-2.6,80]])
place("pantry",["alms","yard"],14,{"fire":[5,8],"fight":[[-3,4,6]],"event":[[-4,-4]],"find":[[8,-6]]},
  walls=[(-9,-8,9,-8,1),(-9,-8,-9,1,1),(1,-8,1,-3,1)],
  props=[barrel(-7.4,-6.4),barrel(-6.2,-6.8),barrel(-7.6,-5),barrel(3,-6.6),barrel(4.4,-6.2),table_(6,-1,90),lantern(-1,-2)],
  ground=[("flagstone",rect(-9,-8,9,2))],lights=[(-3,-7,5)])
place("herb_beds",["alms","open"],15,{"fire":[0,10],"fight":[[0,0,7]],"event":[[0,-6]],"find":[[0,-10]]},
  walls=[(-9,-5,-3,-5,.5),(3,-5,9,-5,.5),(-9,5,-3,5,.5),(3,5,9,5,.5)],
  props=[statue(0,-7.6),tree(-11,-8),tree(11,8,True),well(-7,0),prop("beehive",8,-.6,.5),prop("beehive",9.4,.8,.5)],
  ground=[("garden",{"circle":[0,0,13]}),("gravel",{"wall":[0,-10,0,12,3]}),("gravel",{"wall":[-12,0,12,0,3]})],features={"roses":[[-6,-8,1.6],[6,8,1.6]]})
place("brew_yard",["alms","yard"],15,{"fire":[-8,8],"fight":[[3,3,6]],"event":[[0,0]],"find":[[9,-9]]},
  masses=[("building",[(-10,-10),(-1,-10),(-1,-4),(-10,-4)])],
  props=[barrel(1.6,-6),barrel(2.8,-6.4),barrel(2.2,-4.8),barrel(9,3),barrel(10,4),prop("cask_stack",7,-6,1.1),cart(-6,4,14),lantern(1,-2)],
  ground=[("cobble",{"circle":[0,0,13]})],features={"puddles":[[4,0,1.8,.6]]},art=[["drum",8,9,20]])
place("poor_hall",["alms","landmark"],18,{"fire":[0,12],"fight":[[0,0,8]],"event":[[0,-7]],"find":[[-9,-6]]},
  walls=[(-12,-9,12,-9,1.1),(-12,-9,-12,-3,1.1),(12,-9,12,-3,1.1),(-12,3,-12,8,1.1),(12,3,12,8,1.1),(-12,8,-4,8,1),(4,8,12,8,1)],
  props=[column(-7,-4),column(0,-4),column(7,-4),column(-7,4),column(7,4),table_(-3.6,0),table_(3.6,0),prop("pallet",-10,-6,.5,90,[.7,0],True),prop("pallet",10,-6,.5,90,[.7,0],True)],
  ground=[("flagstone",rect(-12,-9,12,8))],lights=[(-5,-8,7),(5,-8,7)],art=[["bones",-6,1]])
place("inner_gate",["alms","end"],16,{"fire":[-8,7],"fight":[[1,4,7]],"exit":[[0,-9.6,1.6]],"event":[[-3.4,-3.6]],"find":[[10,7]]},
  walls=[(-14,-10.6,-3,-10.6,1.3),(3,-10.6,14,-10.6,1.3)],
  props=[brazier(-5.4,-8.4),brazier(5.4,-8.4),prop("anvil",-5.4,-4.6,.5),cart(-9.4,-6,20),statue(7.6,-7.4,True),barrel(11,-6)],
  ground=[("cobble",{"wall":[0,-10,0,14,6]}),("flagstone",{"circle":[0,-7,6]})],lights=[(-3.4,-9.4,8),(3.4,-9.4,8)])

# ---- The cloister: the four courts that were there first, now one landmark in the middle ------------
def old_abbey():
    """Takes the courts of tools/maps/old, without the last one (which is the high court's), and puts
    buildings where there was nothing between them."""
    here=__file__.rsplit("/",1)[0]
    a=json.load(open(here+"/old/cloister.json")); looks=json.load(open(here+"/old/cloister_looks.json"))
    mx,mz=32,8
    inside=lambda x,z: z>-17.5
    m=lambda x,z:[round(x-mx,2),round(z-mz,2)]
    props=[dict(p,at=m(*p["at"])) for p in a["props"] if inside(*p["at"])]
    walls=[{"wall":m(*w["wall"][:2])+m(*w["wall"][2:4])+[w["wall"][4]]} for w in a["block"]]
    solid=[
      [(10,-13),(23,-13),(23,-4),(10,-4)],
      [(10,1.5),(23,1.5),(23,7),(26,10),(31,10),(31,17),(24,17),(24,22),(14,22),(14,9.5),(10,9.5)],
      [(37,10),(43,10),(46,7),(46,-3.5),(52,-3.5),(52,4),(59,4),(59,15),(50,15),(50,20),(44,20),(44,17),(37,17)],
      [(46,-17),(52,-17),(52,-8.5),(46,-8.5)],
      [(66,4),(74,4),(76,6),(76,15),(66,15)]]
    # (Low walls around the courts, with ways in from everywhere.)
    low=[(-11,-8,-4,-8),(2,-8,10,-8),(-11,-8,-11,-3),(-11,5,-11,9.5),(0,9.5,10,9.5),
      (23,-13,30,-13),(39,-13,46,-13),(24,25,24,31),(27,34,32,34),(38,34,41,34),(44,25,50,25),
      (50,30,58,30),(68,30,76,30),(76,24,76,30),(52,-17,59,-17),(67,-17,74,-17),(74,-17,74,-10),(74,-2,74,4)]
    off=lambda v,k:[round(v[0]-mx,2),round(v[1]-mz,2)]+list(v[2:])
    art={"masses":[{"kind":"building","shape":poly(*[m(*q) for q in p])} for p in solid]}
    art["courts"]=[dict(c,rect=m(*c["rect"][:2])+m(*c["rect"][2:])) for c in looks["courts"] if c.get("id")!="court"]
    art["windows"]=[dict(w,x=round(w["x"]-mx,2),z=round(w["z"]-mz,2)) for w in looks["windows"] if w["z"]>-17.5]
    art["props"]=[[p[0]]+off(p[1:],0) for p in looks["props"] if inside(p[1],p[2])]
    art["lights"]=[dict(l,candles=off(l["candles"],0)) for l in looks["lights"] if inside(*l["candles"][:2])]
    art["features"]={k:[off(v,0) for v in all if inside(v[0],v[1])] for k,all in looks["features"].items()}
    area={"block":walls+[poly(*[m(*q) for q in p]) for p in solid]+[wall(*m(x0,z0),*m(x1,z1),.9) for x0,z0,x1,z1 in low],"props":props}
    P.append({"key":"abbey","tags":["close","landmark"],"ground":"open","mirror":False,"land":46,
      # Lychyard, garth, ossuary, refectory, cellarer's walk.
      "spots":{"fire":m(34.5,7),"fight":[m(3,1)+[7],m(34,-3)+[8],m(34,25)+[7],m(63,22)+[8],m(63,-7)+[8]],
               "event":[m(69.4,-5),m(56,22),m(72,22),m(28,8),m(41,31),m(6,7)],"find":[m(25.5,29)]},
      "area":area,"art":art})
old_abbey()
place("grave_gate",["close","start"],14,{"start":[-3,5],"fire":[4,-5],"exit":[[-9.4,5,1.4]],"fight":[[7,2,5]],"event":[[0,0]],"find":[[8,8]]},
  walls=[(-11,-9,-11,2,1),(-11,8,-11,12,1),(-11,-9,2,-9,.9)],
  props=[tomb(-4,-5,8),lantern(-8,1.6),lantern(-8,8.4),grave(5,-8,1),grave(8,-7,2),tree(9,4,True)],
  ground=[("gravel",{"wall":[-10,5,13,2,4]}),("grass",{"circle":[0,0,12]})])
place("fish_pond",["close","open"],17,{"fire":[-11,8],"fight":[[-6,9,6]],"event":[[8,8]],"find":[[12,-8]]},
  props=[lantern(-9,-3),lantern(9,4),tree(-12,-8,False,30),tree(12,9,True),prop("eel_rack",-10,3,.5),barrel(8,-9)],
  masses=[("water",[(-6,-7),(3,-8),(7,-4),(6,2),(-2,3),(-7,-1)])],
  ground=[("grass",{"circle":[0,0,16]}),("mud",{"circle":[0,-2,10]})])
place("infirmary",["close","yard"],17,{"fire":[9,9],"fight":[[3,4,7]],"event":[[-5,-6]],"find":[[11,-8]]},
  walls=[(-11,-10,8,-10,1.1),(-11,-10,-11,-1,1.1),(8,-10,8,-5,1.1),(-11,4,-11,8,1)],
  props=[prop("pallet",-9,-7.6,.5,0,[.7,0],True),prop("pallet",-1,-8.4,.5,90,[.7,0],True),prop("pallet",3,-8.4,.5,90,[.7,0],True),table_(-5,-2),brazier(6,-8.4),lantern(9,2),well(6,10),column(-6,3),column(2,-3)],
  ground=[("flagstone",rect(-11,-10,8,0)),("garden",{"circle":[3,7,7]})],lights=[(-4,-9,7)])
place("cellarers_yard",["close","yard"],16,{"fire":[-9,8],"fight":[[2,3,7]],"event":[[0,0]],"find":[[10,-8]]},
  masses=[("building",[(-11,-11),(1,-11),(1,-5),(-11,-5)])],
  props=[barrel(3,-7),barrel(4.2,-7.4),barrel(3.6,-5.8),prop("cask_stack",9,-3,1.1),cart(-4,3,-12),table_(8,7,20),lantern(-2,-3.4)],
  ground=[("cobble",{"circle":[0,0,14]})],art=[["drum",10,3,20]])
place("monks_orchard",["close","open"],17,{"fire":[10,10],"fight":[[0,0,8]],"event":[[0,0]],"find":[[-12,-9]]},
  props=[tree(x,z,(x*z)%2==0,(x*11+z*5)%90) for x in(-10,-4,4,10) for z in(-7,0,7) if (x,z) not in((4,0),(-4,7))]+[prop("beehive",-1,-9,.5),prop("beehive",1,-9.4,.5)],
  ground=[("grass",{"circle":[0,0,17]})])
place("monks_graves",["close","open"],15,{"fire":[0,10],"fight":[[0,0,7]],"event":[[0,-6]],"find":[[0,-10]]},
  props=rows([-9,-5,5,9],[-6,-1,5],{(0,2),(3,0)})+[statue(0,-8),tomb(0,4,4),lantern(-2.4,-5)],
  ground=[("grass",{"circle":[0,0,14]}),("gravel",{"wall":[0,-8,0,13,3]})],lights=[(0,-7,6)])
place("guest_house",["close","yard"],16,{"fire":[8,8],"fight":[[0,5,7]],"event":[[0,0]],"find":[[-10,8]]},
  masses=[("building",[(-10,-11),(6,-11),(6,-4),(-10,-4)])],
  props=[cart(9,-2,60),table_(-4,-1),barrel(8,-7),lantern(-7,-2),prop("trough",3,-2,.7),tree(-12,2,True)],
  ground=[("cobble",{"wall":[-10,0,12,0,6]}),("earth",{"circle":[0,5,9]})],lights=[(-2,-3.8,7)])
place("walled_cell",["close","shut"],9,{"fire":[0,5],"fight":[[0,0,5]],"find":[[0,-5]],"event":[[0,-3]]},
  props=[brazier(-4,-5),brazier(4,-5),coffin(-5,1,10),prop("pallet",5,1,.5,90,[.7,0],True)],
  ground=[("flagstone",{"circle":[0,0,9]})],lights=[(0,-6,8)])
place("book_stair",["close","end"],15,{"fire":[-7,6],"fight":[[1,4,7]],"exit":[[0,-9,1.6]],"event":[[0,-4]],"find":[[10,6]]},
  walls=[(-13,-10,-3,-10,1.3),(3,-10,13,-10,1.3),(-6,-10,-6,-5,1),(6,-10,6,-5,1)],
  props=[statue(-4,-7.4),statue(4,-7.4,True),brazier(-8,-7),brazier(8,-7),column(-8,1),column(8,1)],
  ground=[("flagstone",{"circle":[0,-4,8]}),("gravel",{"wall":[0,0,0,14,4]})],lights=[(-3,-9,8),(3,-9,8)])

# ---- The scriptorium: halls full of shelves ---------------------------------------------------------
def shelf(x0,z0,x1,z1): return (x0,z0,x1,z1,1.1)
def desk(x,z,yaw=0): return prop("writing_desk",x,z,.55,yaw,[.8,0],True)
def shelves(xs,z0,z1): return [shelf(x,z0,x,z1) for x in xs]
def shelf_art(ws): return [["book_shelf",round((a+c)/2,1),round((b+d)/2,1),90 if abs(c-a)<.1 else 0] for a,b,c,d,_ in ws]
place("book_door",["script","start"],14,{"start":[0,6],"fire":[-6,3],"exit":[[0,11,1.5]],"fight":[[0,-4,6]],"event":[[0,0]],"find":[[8,4]]},
  walls=[shelf(-10,-8,-10,2),shelf(10,-8,10,2)],props=[desk(-5,-3),desk(5,-3),lantern(-3,9),lantern(3,9,180),column(-6,-9),column(6,-9)],
  ground=[("flagstone",{"circle":[0,0,14]})],lights=[(-5,-3.6,5),(5,-3.6,5)])
place("long_shelves",["script","lane"],18,{"fire":[0,12],"fight":[[0,8,6],[6,-10,5]],"event":[[0,0]],"find":[[-12,-10]]},
  walls=shelves([-9.6,-5,0,5,9.6],-7,3),props=[lantern(-7,4.4),lantern(2.4,-8.4),desk(-12,8,90),desk(12,8,90)],
  ground=[("flagstone",{"circle":[0,0,18]})],lights=[(-2.4,-8,6),(7.4,4.6,6)])
place("copy_hall",["script","landmark"],18,{"fire":[13,8],"fight":[[0,2,8]],"event":[[0,-6]],"find":[[-13,-6]]},
  props=[desk(x,z) for x in(-8,-3,3,8) for z in(-4,1,6) if (x,z) not in((3,1),(-3,1))]+[column(-12,-10),column(-4,-11),column(4,-11),column(12,-10)],
  walls=[(-11,-13,11,-13,1.1)],ground=[("flagstone",rect(-13,-12,13,10))],lights=[(-8,-4.6,5),(3,-4.6,5),(8,5.4,5),(-3,5.4,5)])
place("map_room",["script","yard"],15,{"fire":[6,8],"fight":[[0,3,7]],"event":[[0,-5]],"find":[[9,-8]]},
  props=[prop("great_globe",0,-3,1.2),desk(-7,-6,30),desk(7,-6,-30),lantern(-6,4),lantern(9,2,180)],
  walls=[shelf(-10,-10,-2,-10),shelf(3,-10,10,-10)],ground=[("flagstone",{"circle":[0,0,13]})],lights=[(0,-9,8)])
place("bindery",["script","yard"],15,{"fire":[-7,8],"fight":[[1,4,7]],"event":[[0,-4]],"find":[[10,6]]},
  props=[table_(-5,-5),table_(3,-6),prop("book_press",8,-3,.7),barrel(-9,-7),barrel(-9.6,-5.6),lantern(0,-1),brazier(9.6,-7)],
  ground=[("flagstone",{"circle":[0,0,13]})],art=[["drum",7,-8,30]])
place("reading_garden",["script","open"],15,{"fire":[0,10],"fight":[[0,1,7]],"event":[[0,-6]],"find":[[0,-10]]},
  props=[well(0,-3),tree(-8,-6),tree(8,-6,True),statue(-8,6),statue(8,6,True),desk(-5,2,20)],
  ground=[("garden",{"circle":[0,0,13]}),("gravel",{"circle":[0,-2,4]})],features={"roses":[[-5,-8,1.6],[5,-8,1.6]]})
place("burnt_stacks",["script","open"],17,{"fire":[12,6],"fight":[[0,4,7],[-8,-8,5]],"event":[[0,0]],"find":[[10,-10]]},
  walls=[shelf(-10,-2,-4,-4),shelf(2,-6,8,-9),shelf(5,3,12,1),shelf(-12,7,-7,9)],props=[brazier(-1,-8),brazier(9,8),lantern(-6,2)],
  ground=[("ash",{"circle":[0,0,15]})],art=[["bones",1,1],["bones",-9,3,40]])
place("master_desk",["script","shutless"],15,{"fire":[7,6],"fight":[[0,4,7]],"event":[[0,-5]],"find":[[-9,5]]},
  walls=[shelf(-11,-10,-3,-10),shelf(3,-10,11,-10),shelf(-11,-10,-11,-2),shelf(11,-10,11,-2)],
  props=[prop("master_desk",0,-7.2,.9,0,[1,0],True),column(-6,-5),column(6,-5),lantern(-3.4,-7),lantern(3.4,-7,180)],
  ground=[("flagstone",{"circle":[0,-2,12]})],lights=[(-1.4,-7.4,9),(1.4,-7.4,9)])
place("crypt_stair",["script","end"],15,{"fire":[-7,6],"fight":[[1,4,7]],"exit":[[0,-9,1.6]],"event":[[0,-3]],"find":[[10,6]]},
  walls=[(-13,-10,-3,-10,1.3),(3,-10,13,-10,1.3)],props=[brazier(-5,-8),brazier(5,-8),coffin(-9,-4,80),coffin(9,-4,100,True),column(-6,0),column(6,0)],
  ground=[("flagstone",{"circle":[0,-2,12]})],lights=[(-3,-9,7),(3,-9,7)])
# ---- The undercroft: vaults, pillars, dark water ----------------------------------------------------
def pillars(xs,zs,skip=()): return [prop("vault_pillar",x,z,.8) for x in xs for z in zs if (x,z) not in skip]
place("foot_of_stair",["crypt","start"],14,{"start":[0,-5],"fire":[-6,-3],"exit":[[0,-10,1.5]],"fight":[[0,6,6]],"event":[[3,2]],"find":[[8,4]]},
  props=pillars([-7,7],[-8,1])+[lantern(-3,-8),lantern(3,-8,180),coffin(9,-3,85)],ground=[("flagstone",{"circle":[0,0,13]})],lights=[(-5,-8,6)])
place("nave_vault",["crypt","landmark"],19,{"fire":[-14,8],"fight":[[0,1,8]],"event":[[0,0]],"find":[[0,-14]]},
  props=pillars([-10,-4,4,10],[-8,8])+pillars([-13,13],[0])+[tomb(-6,0,90),tomb(6,0,90)],
  ground=[("flagstone",{"circle":[0,0,18]})],features={"puddles":[[-2,3,2.6,.8],[7,-3,2,.6]]},lights=[(-4,-9,6),(4,-9,6)])
place("sunk_vault",["crypt","open"],17,{"fire":[12,-6],"fight":[[-7,8,6],[9,6,5]],"event":[[-10,-8]],"find":[[11,-10]]},
  masses=[("water",[(-6,-6),(4,-8),(8,-2),(5,3),(-3,4),(-8,0)])],props=pillars([-11,11],[1])+[lantern(-10,4),coffin(-1,10,80)],
  ground=[("mud",{"circle":[0,0,15]})])
place("wine_cellar",["crypt","yard"],16,{"fire":[-9,8],"fight":[[1,3,7]],"event":[[0,-6]],"find":[[11,-9]]},
  props=[prop("cask_stack",-10,-7,1.1),prop("cask_stack",-5,-10,1.1),prop("cask_stack",6,-10,1.1),prop("cask_stack",11,-2,1.1),barrel(-2,-9),barrel(2,-9.6),table_(-6,1,70),lantern(0,-3)]+pillars([-11,10],[6]),
  ground=[("flagstone",{"circle":[0,0,14]})],features={"puddles":[[4,1,1.8,.6]]})
place("candle_vault",["crypt","yard"],15,{"fire":[7,8],"fight":[[0,4,6]],"event":[[0,-5]],"find":[[-9,-7]]},
  props=[brazier(-4,-7),brazier(4,-7),table_(0,-7.4),barrel(8,-5),barrel(9,-4)]+pillars([-9,9],[1]),
  ground=[("flagstone",{"circle":[0,0,13]})],lights=[(-2,-7,9),(0,-8.4,9),(2,-7,9),(-7,-5,6),(7,-5,6)])
place("tomb_rows",["crypt","open"],17,{"fire":[0,13],"fight":[[0,0,8]],"event":[[0,-8]],"find":[[13,3]]},
  props=[tomb(x,z,90) for x in(-10,-5,5,10) for z in(-6,0,6) if (x,z) not in((-5,0),(5,6))]+pillars([0],[-11]),
  ground=[("flagstone",{"circle":[0,0,16]})],art=[["bones",2,-4],["bones",-7,3]])
place("novice_cells",["crypt","yard"],15,{"fire":[8,6],"fight":[[0,4,6]],"event":[[-6,-6]],"find":[[8,-7]]},
  walls=[(-10,-10,10,-10,1),(-10,-10,-10,-3,1),(-3,-10,-3,-5,1),(4,-10,4,-5,1),(10,-10,10,-3,1)],
  props=[prop("pallet",-8,-8,.5,0,[.7,0],True),prop("pallet",0,-8,.5,0,[.7,0],True),lantern(1,-3)],ground=[("flagstone",{"circle":[0,0,13]})])
place("choir",["crypt","landmark"],19,{"fire":[13,9],"fight":[[0,-2,8]],"event":[[0,-10]],"find":[[-13,8]]},
  props=[prop("choir_stall",-9,-7,.7,90,[1.2,0],True),prop("choir_stall",-9,0,.7,90,[1.2,0],True),prop("choir_stall",9,-7,.7,-90,[1.2,0],True),prop("choir_stall",9,0,.7,-90,[1.2,0],True),brazier(-5,-13),brazier(5,-13)]+pillars([-14,14],[-10,4]),
  walls=[(-9,-15,9,-15,1.2)],ground=[("flagstone",{"circle":[0,-3,14]})],lights=[(-9,-9.4,8),(9,-9.4,8),(0,-14,9)])
place("kitchen_stair",["crypt","end"],15,{"fire":[-7,6],"fight":[[1,4,7]],"exit":[[0,-9,1.6],[10.6,-1,1.4]],"event":[[0,-3]],"find":[[-10,-5]]},
  walls=[(-13,-10,-3,-10,1.3),(3,-10,13,-10,1.3)],props=[brazier(-5,-8),brazier(5,-8),prop("rope_lift",11,2.4,.6)]+pillars([-7,6],[1]),
  ground=[("flagstone",{"circle":[0,-2,13]})],lights=[(-3,-9,8),(3,-9,8)])
# ---- The high court ---------------------------------------------------------------------------------
place("spit_foot",["tables","start"],14,{"start":[0,6],"fire":[-7,4],"exit":[[0,11,1.5]],"fight":[[0,-4,6]],"event":[[0,0]],"find":[[9,3]]},
  props=[column(-6,8),column(6,8),lantern(-3,8.6),lantern(3,8.6,180),statue(-9,-6),statue(9,-6,True)],ground=[("flagstone",{"circle":[0,2,13]})],features={"puddles":[[2,-2,2,.6]]})
def frame(key,extra=(),**k):
    place(key,["tables","frame"],16,{"fire":[8,9],"fight":[[0,4,7]],"event":[[0,-3]],"find":[[-11,-6]]},
      props=[prop("trestle",0,-6,1.2)]+list(extra),ground=[("flagstone",{"circle":[0,-3,10]})],lights=[(-3,-7,7),(3,-7,7)],**k)
frame("trestle_west",[statue(-8,2),grave(8,-4,1),grave(9,0,2),cart(-7,8,20)])
frame("trestle_mid",[column(-7,-1),column(7,-1),column(-7,6),column(7,6)],features={"puddles":[[0,1,2.4,.7]]})
frame("trestle_east",[tomb(8,1,80),tomb(-8,1,100),tree(10,-7,True)])
place("scaffold",["tables","yard"],15,{"fire":[0,10],"fight":[[0,3,7]],"event":[[0,0]],"find":[[10,-8]]},
  props=[prop("scaffold",-7,-6,1,0,[2,0],True),prop("scaffold",6,-7,1,0,[2,0],True),barrel(9,2),cart(-8,4,-30),lantern(0,-4)],ground=[("cobble",{"circle":[0,0,13]})])
place("scullery_yard",["tables","yard"],15,{"fire":[8,8],"fight":[[-1,3,7]],"event":[[-5,-6]],"find":[[9,-7]]},
  walls=[(-10,-9,2,-9,1),(-10,-9,-10,0,1)],props=[prop("pallet",-8,-7,.5,0,[.7,0],True),table_(-3,-5),lantern(0,-7),well(7,-1)],ground=[("cobble",{"circle":[0,0,13]})])
place("fallen_spit",["tables","landmark"],16,{"fire":[-9,8],"fight":[[3,5,7]],"event":[[0,-7]],"find":[[10,-8]]},
  props=[prop("great_spit",0,-2,1.35),column(-8,-6),column(8,-6),lantern(-4,3)],ground=[("flagstone",{"circle":[0,-2,8]}),("earth",{"circle":[0,0,13]})],art=[["bones",4,1]])
def old_court():
    here=__file__.rsplit("/",1)[0]
    a=json.load(open(here+"/old/cloister.json")); looks=json.load(open(here+"/old/cloister_looks.json"))
    mx,mz=63,-39
    m=lambda x,z:[round(x-mx,2),round(z-mz,2)]
    court=lambda x,z: z<-27
    off=lambda v:[round(v[0]-mx,2),round(v[1]-mz,2)]+list(v[2:])
    P.append({"key":"court","tags":["tables","shut"],"ground":"open","mirror":False,"land":17,
      "spots":{"fire":[0,12],"fight":[[0,0,11]],"exit":[m(63,-50)+[1.6]],"event":[[0,0]],"find":[[-11,8]]},
      "area":{"props":[dict(p,at=m(*p["at"])) for p in a["props"] if court(*p["at"]) and abs(p["at"][0]-mx)<12]},
      "art":{"courts":[dict(c,rect=m(*c["rect"][:2])+m(*c["rect"][2:])) for c in looks["courts"] if c.get("id")=="court"],
        "windows":[dict(w,x=round(w["x"]-mx,2),z=round(w["z"]-mz,2)) for w in looks["windows"] if court(0,w["z"])],
        "props":[[p[0]]+off(p[1:]) for p in looks["props"] if court(p[1],p[2])],
        "lights":[dict(l,candles=off(l["candles"])) for l in looks["lights"] if court(*l["candles"][:2])],
        "features":{k:[off(v) for v in al if court(v[0],v[1])] for k,al in looks["features"].items()}}})
old_court()
save("act1")
import gaps; [gaps.look(n) for n in("lych_lane","almonry","gatehouse")]
