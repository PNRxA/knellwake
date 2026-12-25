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

lines=",\n".join(json.dumps(p) for p in P)
open(__file__.rsplit("/tools/",1)[0]+"/godot/pieces/act1.json","w").write("[\n"+lines+"\n]\n")
