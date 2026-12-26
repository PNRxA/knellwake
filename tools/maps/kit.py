"""What the pieces of all acts are made with (`act1.py`, `act2.py`)."""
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

def place(key,tags,r,spots,props=(),masses=(),walls=(),ground=(),features=None,lights=(),art=(),mirror=True):
    """masses: (kind, polygon points), `pond`: water that shots and eyes go over; walls: low broken walls; ground: (kind, shape)"""
    area={}
    wet=[poly(*p) for k,p in masses if k=="pond"]
    if wet: area["water"]=wet
    solid=[poly(*p) for k,p in masses if k!="pond"]+[wall(*w) for w in walls]
    if solid: area["block"]=solid
    if props: area["props"]=list(props)
    a={}
    if masses: a["masses"]=[{"kind":"water" if k=="pond" else k,"shape":poly(*p)} for k,p in masses]
    if ground: a["ground"]=[{"kind":k,"shape":s} for k,s in ground]
    if features: a["features"]=features
    if lights: a["lights"]=[{"candles":[x,z,n,.4]} for x,z,n in lights]
    if art: a["props"]=[list(p) for p in art]
    P.append({"key":key,"tags":tags,"ground":"open","mirror":mirror,"land":r,"spots":spots,"area":area,"art":a})

def save(act):
    lines=",\n".join(json.dumps(p) for p in P)
    open(__file__.rsplit("/tools/",1)[0]+f"/godot/pieces/{act}.json","w").write("[\n"+lines+"\n]\n")
