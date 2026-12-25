"""The courts of act 1, made by hand: writes godot/pieces/act1.json. Run it with its whole path after any change."""
import json
P=[]
def rect(x0,z0,x1,z1): return {"poly":[[x0,z0],[x1,z0],[x1,z1],[x0,z1]]}
def poly(*p): return {"poly":[list(q) for q in p]}
def prop(mesh,x,z,r,yaw=0,to=None,mid=False):
    d={"mesh":mesh,"at":[x,z],"r":r}
    if yaw: d["yaw"]=yaw
    if to: d["to"]=to
    if mid: d["mid"]=True
    return d
def wall(*w): return {"wall":list(w)}
def lantern(x,z,yaw=0): return prop("lantern",x,z,.25,yaw)
def column(x,z): return prop("column",x,z,.45)
def brazier(x,z): return prop("brazier",x,z,.45)
def cart(x,z,yaw=0): return prop("cart",x,z,.6,yaw,[1.4,0])
def tomb(x,z,yaw=0): return prop("tomb",x,z,.6,yaw,[.9,0],True)
def grave(x,z,k=0,yaw=0): return prop(f"grave{k}",x,z,.4,yaw)
def coffin(x,z,yaw=0,open_=False): return prop("coffin_open" if open_ else "coffin",x,z,.45,yaw,[0,1],True)
def tree(x,z,b=False,yaw=0): return prop("tree_b" if b else "tree",x,z,.55,yaw)
def well(x,z): return prop("well",x,z,1.1)
def statue(x,z,b=False): return prop("statue_b" if b else "statue_a",x,z,.7)
def piece(key,tags,ground,walk,sockets,spots,props=(),block=(),floor="cobble",north="ruin",south="railing",rects=None,features=None,windows=(),lights=(),art=(),mirror=True):
    if rects is None:
        rects=[[min(p[0] for p in w["poly"]),min(p[1] for p in w["poly"]),max(p[0] for p in w["poly"]),max(p[1] for p in w["poly"])] for w in walk if "poly" in w]
    area={"walk":list(walk)}
    if block: area["block"]=list(block)
    if props: area["props"]=list(props)
    courts=[{"rect":r,"floor":floor,"north":north,"south":south} for r in rects]
    a={"courts":courts}
    if features: a["features"]=features
    if windows: a["windows"]=[{"x":x,"z":z,"n":n,"w":1.3,"h":4.4} for x,z,n in windows]
    if lights: a["lights"]=[{"candles":[x,z,n,.4]} for x,z,n in lights]
    if art: a["props"]=[list(p) for p in art]
    P.append({"key":key,"tags":tags,"ground":ground,"mirror":mirror,"sockets":[{"at":[x,z],"out":o,"width":w} for x,z,o,w in sockets],"spots":spots,"area":area,"art":a})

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
def place(key,tags,r,spots,props=(),masses=(),walls=(),ground=(),features=None,lights=(),art=(),mirror=True):
    """masses: (kind, polygon points); walls: low broken walls; ground: (kind, shape)"""
    area={}
    solid=[poly(*p) for _,p in masses]+[wall(*w) for w in walls]
    if solid: area["block"]=solid
    if props: area["props"]=list(props)
    a={}
    if masses: a["masses"]=[{"kind":k,"shape":poly(*p)} for k,p in masses]
    if ground: a["ground"]=[{"kind":k,"shape":s} for k,s in ground]
    if features: a["features"]=features
    if lights: a["lights"]=[{"candles":[x,z,n,.4]} for x,z,n in lights]
    if art: a["props"]=[list(p) for p in art]
    P.append({"key":key,"tags":tags,"ground":"open","mirror":mirror,"land":r,"spots":spots,"area":area,"art":a})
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
place("bell_oak",["lane","landmark"],16,{"fire":[-10,8],"fight":[[3,1,5]],"event":[[0,-4]],"find":[[-11,-6]]},
  props=[prop("tree",0,-8,1.3),prop("wayside_bell",0,-5.4,.6),cart(-9,2,30),lantern(6,7),tree(10,-9,True,40)],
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
lines=",\n".join(json.dumps(p) for p in P)
open(__file__.rsplit("/tools/",1)[0]+"/godot/pieces/act1.json","w").write("[\n"+lines+"\n]\n")
