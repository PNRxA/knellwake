"""The places of act 3, Saltmere: writes godot/pieces/act3.json. Run it with its whole path after any change."""
from kit import *

def fence(x,z,yaw=0): return prop("dune_fence",x,z,.12,yaw,[1,0],True)
def fences(x0,z0,x1,z1):
    """A line of them, two metres each."""
    n=round(((x1-x0)**2+(z1-z0)**2)**.5/2); yaw=0 if abs(z1-z0)<.1 else 90
    return [fence(round(x0+(x1-x0)*(i+.5)/n,2),round(z0+(z1-z0)*(i+.5)/n,2),yaw) for i in range(n)]
def drift(x,z,yaw=0): return prop("driftwood",x,z,.35,yaw,[1.1,0],True)
def wreck(x,z,yaw=0): return prop("boat_wreck",x,z,1.1,yaw,[2,0],True)
def post(x,z): return prop("mooring_post",x,z,.3)
def gate_post(x,z): return prop("gatepost",x,z,.35)
def lamp(x,z): return prop("lamp_post",x,z,.25)
def rack(x,z,yaw=0): return prop("eel_rack",x,z,.5,yaw,[1.2,0],True)
def nets(x,z,yaw=0): return prop("net_rack",x,z,.4,yaw,[1.2,0],True)
def marram(*p): return [["marram",x,z,(x*37+z*11)%360] for x,z in p]
def hill(*p): return ("rock",list(p))
SAND=lambda r:[("sand",{"circle":[0,0,r]})]
WET=lambda r:[("wet_sand",{"circle":[0,0,r]})]
def start(key,tags,ground,props=(),art=()):
    place(key,[*tags,"start"],14,{"start":[-4,1],"fire":[-5,-5],"exit":[[-10,1,1.4]],"fight":[[8,2,5]],"event":[[3,-3]],"find":[[4,9]]},
      props=[gate_post(-9.4,-1.8),gate_post(-9.4,3.8),lamp(-7,5.4),*props],
      walls=[(-11,-11,-11,-2.4,.9),(-11,4.4,-11,11,.9)],ground=ground,art=art)

# ---- The dunes ---------------------------------------------------------------------------------------------------
start("dune_gate",["dunes"],SAND(13),[prop("milestone_field",-2,6,.3),drift(5,-8,20)],marram((3,8),(6,6),(9,-7),(-3,-9)))
place("hollow",["dunes","open"],18,{"fire":[-12,9],"fight":[[1,1,8]],"event":[[0,0]],"find":[[11,-11]]},
  masses=[hill((-14,-12),(-6,-15),(-4,-10),(-11,-6)),hill((9,8),(15,5),(14,13),(7,14))],
  props=[drift(4,-9,-20),drift(-7,8,40)],ground=SAND(17),art=marram((-3,-8),(2,-11),(8,6),(-12,3),(12,-3)))
place("fence_pass",["dunes","lane"],20,{"fire":[-15,8],"fight":[[6,0,7],[-7,2,6]],"event":[[0,0]],"find":[[0,-14]]},
  props=fences(-14,-7,-4,-7)+fences(2,-7,12,-7)+fences(-10,8,-2,8)+fences(4,8,14,8)+[drift(0,-11,10)],
  ground=SAND(19),art=marram((-8,-10),(5,-10),(10,11),(-5,11),(0,12)))
place("fisher_yard",["dunes","yard"],19,{"fire":[-13,8],"fight":[[3,4,8]],"event":[[-4,-2],[0,2]],"find":[[13,-9]]},
  masses=[("building",[(-11,-14),(-3,-14),(-3,-8),(-11,-8)]),("building",[(6,-14),(12,-14),(12,-8),(6,-8)])],
  props=[nets(-6,0,10),nets(8,2,80),wreck(9,10,30),prop("fish_barrel",-1,-9,.45),prop("fish_barrel",0,-9.6,.45),rack(-10,3,90),lamp(3,-7)],
  ground=[("shingle",{"circle":[0,0,18]})],lights=[(-7,-7.6,4)])
place("creel_pass",["dunes","open"],18,{"fire":[12,9],"fight":[[0,1,8]],"event":[[0,0]],"find":[[-12,-9]]},
  masses=[hill((-15,3),(-8,6),(-9,13),(-15,11)),hill((5,-15),(13,-13),(11,-7),(5,-9))],
  props=[prop("creel_stack",-5,-8,.7),prop("creel_stack",7,4,.7),drift(-2,10,-15)],ground=SAND(17),art=marram((2,-6),(-10,1),(12,-4)))
place("whale_bones",["dunes","landmark"],22,{"fire":[-16,10],"fight":[[0,5,8],[9,-6,6]],"event":[[0,0]],"find":[[15,-13]]},
  props=[prop("whale_rib",x,z,.4,y) for x,z,y in((-9,-5,0),(-6,-6,0),(-3,-6.6,0),(0,-7,0),(3,-6.6,0),(6,-6,0),(-9,3,180),(-3,4,180),(3,4,180))]+[prop("whale_skull",12,-1,1.5,90),drift(-13,-3,70)],
  ground=SAND(21),art=marram((-14,-10),(14,9),(2,14)))
place("beach",["dunes","open"],21,{"fire":[-15,-9],"fight":[[1,3,9]],"event":[[-6,-6],[4,6]],"find":[[14,-12]]},
  props=[prop("signal_basket",-6,-8,.5),wreck(11,-7,-20),post(10,9),post(14,9),drift(-10,7,15),nets(-13,-3,60)],
  ground=WET(20)+[("sand",{"circle":[-10,-8,12]})],features={"puddles":[[5,2,2.4,1.2],[-3,9,1.8,.9]]})
place("ship_side",["dunes","end"],17,{"fire":[-3,10],"fight":[[-6,0,6]],"exit":[[10.6,0,1.8]],"event":[[5,0]],"find":[[-9,-9]]},
  masses=[("building",[(12.4,-13),(16,-13),(16,13),(12.4,13)])],
  props=[post(9,-3.4),post(9,3.4),prop("anchor",4,-7,.7,30),lamp(7,6)],ground=WET(16),features={"puddles":[[-2,-5,2,1]]})
place("shell_bank",["dunes","side"],17,{"fire":[0,12],"fight":[[0,1,8]],"event":[[0,0]],"find":[[-11,-9]]},
  props=[prop("shell_heap",-7,-7,.8),prop("shell_heap",6,-8,.8),prop("shell_heap",9,5,.8),drift(-9,6,30)],ground=[("shingle",{"circle":[0,0,16]})])
place("lost_hut",["dunes","side"],16,{"fire":[9,8],"fight":[[2,3,7]],"event":[[-2,-3]],"find":[[-10,-8]]},
  masses=[("building",[(-9,-13),(0,-13),(0,-7),(-9,-7)])],props=[prop("fish_barrel",2,-9,.45),nets(8,-5,20)]+fences(-10,8,0,8),ground=SAND(15),art=marram((5,-10),(11,2)))

# ---- Saltmere: causeways, sandbanks, a quay -------------------------------------------------------------------------
start("landing",["salt"],[("cobble",{"circle":[0,0,12]})],[prop("tide_bell",3,-8,.5),rack(6,7,20)])
place("causeway_end",["salt","open"],18,{"fire":[-12,8],"fight":[[1,1,8]],"event":[[0,0]],"find":[[11,-10]]},
  props=[prop("stake_row",-6,-9,.3,0,[2,0],True),prop("stake_row",6,-9,.3,0,[2,0],True),post(11,5),post(11,-3),wreck(-8,9,15)],
  ground=[("cobble",{"wall":[-17,0,17,0,6]})]+WET(17)[:0])
place("old_saltern",["salt","yard"],20,{"fire":[-14,9],"fight":[[1,4,8]],"event":[[0,0]],"find":[[13,-11]]},
  masses=[("building",[(-10,-15),(8,-15),(8,-9),(-10,-9)])],
  props=[prop("salt_pan",-7,2,.9),prop("salt_pan",-7,6,.9),prop("salt_heap",9,-3,1.0),rack(12,6,90),lamp(-1,-8.4)],
  ground=[("shingle",{"circle":[0,0,19]})],lights=[(-1,-8,5)])
place("sandbank",["salt","open"],21,{"fire":[-15,9],"fight":[[0,3,9],[8,-8,6]],"event":[[2,-3],[10,2]],"find":[[-14,-12]]},
  props=[wreck(-8,-6,35),prop("spar",2,-5,.3,10,[2,0],True),drift(8,9,-30),post(-12,3)],ground=WET(20),features={"puddles":[[4,6,2.6,1.2],[-6,2,2,1]]})
place("ferry_place",["salt","landmark"],20,{"fire":[-14,-8],"fight":[[-1,3,8]],"event":[[6,0]],"find":[[-13,10]]},
  props=[prop("ferry_post",9,-6,.4),prop("ferry_post",9,6,.4),wreck(10,0,90),post(-4,-9),rack(-8,-9,0),lamp(2,-10)],
  ground=WET(19)+[("cobble",{"wall":[-19,-6,4,-6,6]})])
place("quay",["salt","yard"],21,{"fire":[-15,9],"fight":[[2,3,9]],"event":[[0,0]],"find":[[15,-12]]},
  masses=[("building",[(-13,-16),(-2,-16),(-2,-9),(-13,-9)])],
  props=[prop("fish_barrel",1,-10,.45),prop("fish_barrel",2.2,-9.4,.45),nets(8,-9,0),post(14,-4),post(14,4),post(14,10),prop("creel_stack",-9,5,.7),lamp(-1,-7.6)],
  ground=[("cobble",{"circle":[0,0,20]})],lights=[(-7,-8.4,5)])
place("pan_gate",["salt","end"],17,{"fire":[-9,8],"fight":[[0,1,8]],"exit":[[12.4,1,1.8]],"event":[[7,4]],"find":[[-11,-9]]},
  props=[gate_post(12,-2),gate_post(12,4),prop("salt_heap",3,-10,1.0),lamp(9,8)],
  walls=[(12,-14,12,-2.8,.9),(12,4.8,12,14,.9)],ground=[("shingle",{"circle":[0,0,16]})])
place("false_light",["salt","side"],17,{"fire":[-10,8],"fight":[[0,3,7]],"event":[[2,-5]],"find":[[11,-8]]},
  props=[prop("false_lantern",2,-7,.4),wreck(-8,-5,60),prop("spoon_heap",6,-4,.5),drift(9,6,10)],ground=WET(16))
place("shoe_bank",["salt","side"],16,{"fire":[0,11],"fight":[[0,0,8]],"event":[[0,0]],"find":[[-10,-9]]},
  props=[post(-6,-6),post(7,5),drift(5,-8,15),drift(-8,6,-40)],ground=WET(15),features={"puddles":[[2,3,2,1]]})

# ---- The salt pans: square basins with low walls ----------------------------------------------------------------------
def rim(x0,z0,x1,z1,gaps):
    """Low walls round a basin, open in the middle of the sides in `gaps` (n e s w)."""
    w=[];mx,mz=(x0+x1)/2,(z0+z1)/2
    def side(a,b,name):
        (ax,az),(bx,bz)=a,b
        if name in gaps:
            if az==bz: w.extend([(ax,az,mx-2.4,az,.8),(mx+2.4,az,bx,az,.8)])
            else: w.extend([(ax,az,ax,mz-2.4,.8),(ax,mz+2.4,ax,bz,.8)])
        else: w.append((ax,az,bx,bz,.8))
    side((x0,z0),(x1,z0),"n"); side((x1,z0),(x1,z1),"e"); side((x0,z1),(x1,z1),"s"); side((x0,z0),(x0,z1),"w")
    return w
def heap(x,z): return prop("salt_heap",x,z,1.0)
SHINGLE=lambda r:[("shingle",{"circle":[0,0,r]})]
start("pans_gate",["pans"],SHINGLE(13),[heap(5,-8),prop("salt_rake",7,8,.3)])
place("white_pans",["pans","open"],21,{"fire":[-16,0],"fight":[[0,0,8],[8,8,6]],"event":[[0,0]],"find":[[0,-15]]},
  walls=rim(-13,-12,-1,-1,"es")+rim(3,-12,15,-1,"sw")+rim(-13,4,-1,15,"ne"),
  props=[heap(9,5),heap(14,11),prop("salt_rake",2,2,.3)],ground=[("salt",{"circle":[0,0,20]})])
place("rakers",["pans","yard"],19,{"fire":[-13,8],"fight":[[3,4,8]],"event":[[-4,-3]],"find":[[13,-9]]},
  masses=[("building",[(-11,-14),(-1,-14),(-1,-8),(-11,-8)])],props=[heap(6,-9),heap(9,-8),prop("salt_rake",2,-7,.3),cart(9,8,200),prop("salt_sacks",-4,-6.4,.7)],
  ground=SHINGLE(18),lights=[(-6,-7.6,4)])
place("saint_row",["pans","landmark"],22,{"fire":[0,15],"fight":[[0,3,9]],"event":[[0,0]],"find":[[16,-9]]},
  walls=[(-16,-8,-5,-8,.8),(5,-8,16,-8,.8),(-10,8,-4,8,.8),(4,8,10,8,.8)],
  props=[prop("saint_niche",x,-10,.6) for x in(-12,-6,6,12)]+[heap(-14,2),heap(14,3),prop("boundary_stone",0,-12,.35)],ground=[("salt",{"circle":[0,0,21]})])
place("still_pans",["pans","open"],21,{"fire":[16,4],"fight":[[-2,2,8],[7,-9,6]],"event":[[0,0]],"find":[[-15,-11]]},
  walls=rim(-12,-13,0,-3,"se")+rim(-12,4,2,15,"nw"),props=[heap(9,7),post(5,-3),rack(12,-8,20)],ground=[("salt",{"circle":[0,0,20]})],features={"puddles":[[-6,-8,3.4,2],[-5,9,3.8,2]]})
place("great_heap",["pans","landmark"],20,{"fire":[-14,9],"fight":[[0,6,8]],"event":[[0,-3]],"find":[[13,-11]]},
  masses=[("rock",[(-6,-13),(6,-13),(8,-7),(3,-4.6),(-4,-4.6),(-8,-8)])],props=[prop("ladder_lean",3.6,-3.8,.3),heap(-11,-3),heap(12,1),prop("salt_rake",-3,-3.4,.3)],ground=[("salt",{"circle":[0,0,19]})])
place("harbour_pans",["pans","landmark"],26,{"fire":[0,21],"fight":[[0,0,10]],"event":[[0,14]],"find":[[19,14],[-19,14]]},
  walls=rim(-17,-15,-3,-2,"nesw")+rim(3,-15,17,-2,"nesw")+rim(-17,3,-3,15,"nesw")+rim(3,3,17,15,"nesw"),
  props=[prop("sluice_wheel",-19.6,-8,.4,90),prop("sluice_wheel",19.6,-8,.4,270),prop("sluice_wheel",-19.6,9,.4,90),prop("sluice_wheel",19.6,9,.4,270),lamp(0,-17),prop("harbour_board",4,-18,.4)],
  ground=SHINGLE(25)+[("salt",rect(-17,-15,-3,-2)),("salt",rect(3,-15,17,-2)),("salt",rect(-17,3,-3,15)),("salt",rect(3,3,17,15))],mirror=False)
place("wreck_gate",["pans","end"],17,{"fire":[-9,8],"fight":[[0,1,8]],"exit":[[12.4,1,1.8]],"event":[[7,4]],"find":[[-11,-9]]},
  props=[gate_post(12,-2),gate_post(12,4),heap(4,-9),post(-6,-10),lamp(9,8)],
  walls=[(12,-14,12,-2.8,.9),(12,4.8,12,14,.9)],ground=SHINGLE(16))
place("dead_pan",["pans","side"],17,{"fire":[0,12],"fight":[[0,0,7]],"event":[[0,0]],"find":[[10,-10]]},
  walls=rim(-9,-8,9,7,"sw"),props=[heap(-12,4),prop("salt_rake",3,-3,.3)],ground=[("salt",{"circle":[0,0,16]})])

# ---- The wreck field: hulls to walk through ---------------------------------------------------------------------------
def rib(x,z,yaw=0): return prop("hull_rib",x,z,.4,yaw)
def hull(x0,x1,z,half=4.2,step=3):
    """Two rows of ribs with a way through between them."""
    n=int((x1-x0)/step); return [rib(x0+k*step,z-half,0) for k in range(n+1)]+[rib(x0+k*step,z+half,180) for k in range(n+1)]
def mast(x,z,yaw=0): return prop("mast_fallen",x,z,.4,yaw,[3,0],True)
def anchor(x,z,yaw=0): return prop("anchor",x,z,.7,yaw)
start("wreck_shore",["wrecks"],WET(13),[anchor(5,-8,20),drift(6,8,-10)])
place("long_hull",["wrecks","lane"],21,{"fire":[-15,10],"fight":[[1,0,7],[8,10,6]],"event":[[0,0]],"find":[[0,-14]]},
  props=hull(-12,12,0)+[mast(-3,10,15),prop("hull_plank",6,-9,.3,30,[1.5,0],True),prop("figurehead",15.4,0,.6,90)],ground=WET(20)+[("planks",rect(-13,-4,13,4))])
place("two_boats",["wrecks","open"],20,{"fire":[-14,-10],"fight":[[0,5,9]],"event":[[0,0]],"find":[[14,-11]]},
  props=[wreck(-8,-6,20),wreck(7,-7,-15),wreck(10,8,60),anchor(-11,6),drift(1,-10,5)],ground=WET(19),features={"puddles":[[3,3,2.6,1.4],[-5,8,2,1]]})
place("mast_wood",["wrecks","open"],20,{"fire":[13,10],"fight":[[-2,2,8],[8,-8,6]],"event":[[0,0]],"find":[[-13,-11]]},
  props=[mast(-9,-7,40),mast(6,-3,-25),mast(-5,9,80),mast(12,2,60),prop("mast_step",0,-9,.6),prop("mast_step",-12,2,.6)],ground=WET(19))
place("rigging",["wrecks","landmark"],21,{"fire":[-15,8],"fight":[[0,6,8]],"event":[[0,-3],[4,4]],"find":[[15,-9]]},
  masses=[("building",[(-10,-14),(10,-14),(12,-9),(8,-6.4),(-8,-6.4),(-12,-9)])],
  props=[prop("mast_step",-4,-4.6,.6),prop("mast_step",5,-4.6,.6),prop("fish_barrel",9,-4,.45),mast(-9,10,20),lamp(12,5)],ground=[("planks",{"circle":[0,-2,10]})])
place("lamp_head",["wrecks","landmark"],22,{"fire":[-16,9],"fight":[[0,4,9]],"event":[[0,-4],[-8,6],[8,6]],"find":[[16,-10]]},
  props=[prop("great_lamp",0,-7,1.2),prop("coal_heap",-6,-9,.8),prop("coal_heap",7,-9,.8),post(-11,-4),post(11,-4)],
  walls=[(-14,12,-5,14,.8),(5,14,14,12,.8)],ground=[("shingle",{"circle":[0,0,21]})],lights=[(0,-6,9)],mirror=False)
place("cargo",["wrecks","yard"],19,{"fire":[-12,9],"fight":[[2,3,8]],"event":[[0,-3]],"find":[[12,-10]]},
  props=[prop("cargo_bells",-5,-8,1.0),prop("fish_barrel",3,-9,.45),prop("fish_barrel",4.2,-8.6,.45),prop("cargo_crate",8,-6,.7),prop("cargo_crate",9,-4.4,.7),prop("cargo_crate",-10,-2,.7),drift(9,9,30)],ground=WET(18)+[("planks",{"circle":[2,-3,8]})])
place("village_gate_sea",["wrecks","end"],17,{"fire":[-9,8],"fight":[[0,1,8]],"exit":[[12.4,1,1.8]],"event":[[7,4]],"find":[[-11,-9]]},
  props=[gate_post(12,-2),gate_post(12,4),prop("street_lamp_wet",8,8,.25),wreck(-5,-9,10)],
  walls=[(12,-14,12,-2.8,.9),(12,4.8,12,14,.9)],ground=[("cobble",{"circle":[4,0,12]})])
place("cabin_wreck",["wrecks","side"],17,{"fire":[-10,8],"fight":[[0,5,7]],"exit":[[0,-3.2,1.4]],"event":[[0,2]],"find":[[11,-8]]},
  masses=[("building",[(-9,-14),(9,-14),(11,-8),(5,-5.4),(-5,-5.4),(-11,-8)])],props=[anchor(9,4,50),drift(-9,3,80)],ground=WET(16),lights=[(0,-4.4,6)])
place("lone_hull",["wrecks","side"],18,{"fire":[0,13],"fight":[[0,0,7]],"event":[[0,0]],"find":[[13,-9]]},
  props=hull(-9,9,0,4.4)+[mast(2,10,-10)],ground=WET(17)+[("planks",rect(-10,-4,10,4))])

# ---- The drowned village: streets at ebb -------------------------------------------------------------------------------
def dhouse(x0,z0,x1,z1): return ("building",[(x0,z0),(x1,z0),(x1,z1),(x0,z1)])
def slamp(x,z): return prop("street_lamp_wet",x,z,.25)
STREET=lambda r:[("cobble",{"circle":[0,0,r]})]
start("street_end",["drowned"],STREET(13),[slamp(4,-8),prop("boat_moored",7,8,.8,10,[1.4,0],True)])
place("market",["drowned","landmark"],24,{"fire":[-17,9],"fight":[[0,4,9],[-8,-4,6]],"event":[[0,0]],"find":[[17,-12]]},
  masses=[dhouse(-20,-18,-9,-10),dhouse(-3,-20,8,-12),dhouse(13,-6,21,4),dhouse(4,13,15,20)],
  props=[prop("village_pump",0,-3,.5),slamp(-6,-8),slamp(9,-9),slamp(9,9),prop("cargo_crate",-10,2,.7),prop("boat_moored",-9,12,.8,70,[1.4,0],True)],ground=STREET(23),lights=[(3,-11,5)])
place("mirror_square",["drowned","open"],21,{"fire":[-15,9],"fight":[[0,2,9]],"event":[[0,0]],"find":[[14,-12]]},
  masses=[dhouse(-16,-16,-6,-10),dhouse(5,-17,15,-10)],
  props=[statue(0,-9),slamp(-9,7),slamp(10,6),prop("chapel_bench",-12,2,.3,90,[.9,0],True)],ground=STREET(20),features={"puddles":[[0,3,5,3.4],[-9,-3,2,1.2]]})
place("alley",["drowned","lane"],20,{"fire":[-15,0],"fight":[[1,0,6],[9,8,6]],"event":[[0,0]],"find":[[0,-14]]},
  masses=[dhouse(-12,-12,-2,-4.6),dhouse(2,-12,12,-4.6),dhouse(-12,4.6,-3,12)],
  props=[slamp(0,-4),slamp(5,4),prop("cargo_crate",-1.4,6,.7),prop("plank_walk",6,10,.3,0,[2,0],True)],ground=STREET(19))
place("sluice_house",["drowned","landmark"],20,{"fire":[-14,9],"fight":[[0,5,8]],"event":[[0,-3]],"find":[[14,-10]]},
  masses=[dhouse(-7,-15,7,-7)],props=[prop("sluice_wheel",0,-5.6,.5),slamp(-9,-6),slamp(9,-6),prop("tide_bell",11,3,.5)],ground=[("shingle",{"circle":[0,0,19]})],lights=[(0,-6.2,6)])
place("church_wet",["drowned","landmark"],22,{"fire":[-16,10],"fight":[[0,3,9]],"event":[[0,-4]],"find":[[16,-9]]},
  walls=[(-11,-15,11,-15,.9),(-11,-15,-11,-4,.9),(11,-15,11,-4,.9)],
  props=[prop("chapel_pillar",x,z,.6) for x in(-7,7) for z in(-11,-5,2,8)]+[prop("chapel_bench",x,z,.3,0,[1,0],True) for x in(-3,3) for z in(-1,2)],ground=[("flagstone",{"circle":[0,0,21]})],lights=[(0,-13,7)])
place("quay_steps",["drowned","yard"],20,{"fire":[-14,-9],"fight":[[0,3,8]],"event":[[0,0]],"find":[[14,10]]},
  masses=[dhouse(-4,-17,9,-10)],props=[post(-10,6),post(-4,9),post(4,9),post(10,6),prop("boat_moored",13,-4,.8,80,[1.4,0],True),nets(-9,-6,20)],ground=STREET(19))
place("wall_gate",["drowned","end"],17,{"fire":[-9,8],"fight":[[0,1,8]],"exit":[[12.4,1,1.8]],"event":[[7,4]],"find":[[-11,-9]]},
  props=[gate_post(12,-2),gate_post(12,4),slamp(8,8),prop("wave_break",4,-10,.8)],
  walls=[(12,-14,12,-2.8,.9),(12,4.8,12,14,.9)],ground=[("shingle",{"circle":[0,0,16]})])
place("school_yard",["drowned","side"],18,{"fire":[-11,9],"fight":[[1,5,7]],"exit":[[0,-3.6,1.4]],"event":[[5,3]],"find":[[13,-7]]},
  masses=[dhouse(-9,-14,9,-5.6)],props=[prop("school_bell",4,-4.6,.3),slamp(-6,-4),prop("chapel_bench",10,2,.3,90,[.9,0],True)],ground=STREET(17),lights=[(0,-4.8,6)])
place("roof_row",["drowned","side"],18,{"fire":[0,13],"fight":[[0,2,8]],"event":[[0,0]],"find":[[-12,-9]]},
  masses=[dhouse(-14,-14,-5,-8),dhouse(3,-15,13,-8)],props=[prop("plank_walk",-1,-10,.3,0,[2,0],True),slamp(8,7)],ground=STREET(17))

# ---- The sea wall: long and narrow, storm on one side, flats on the other ------------------------------------------------
def parapet(x0,x1,z):
    """Low stones along the edge, two metres each, with gaps where steps go down."""
    n=int((x1-x0)/2); return [prop("wall_parapet",x0+2*k+1,z,.35,0,[.65,0],True) for k in range(n) if (k%5)!=3]
def storm(x,z): return prop("storm_lamp",x,z,.25)
WALL=lambda r:[("wall_top",{"wall":[-r,0,r,0,15]})]
start("wall_start",["seawall"],WALL(13),[storm(4,-8),prop("wave_break",7,9,.8)])
place("wall_run",["seawall","open"],18,{"fire":[-11,5],"fight":[[1,0,7]],"event":[[0,0]],"find":[[10,-6]]},
  props=parapet(-15,15,-9)+parapet(-15,15,9)+[storm(-9,-6),storm(9,6),prop("sand_sacks",3,-6,.7),prop("sand_sacks",-5,6,.7)],ground=WALL(17))
place("wall_steps",["seawall","open"],19,{"fire":[-12,-5],"fight":[[0,2,8]],"event":[[0,0]],"find":[[11,9]]},
  props=parapet(-16,-5,-9)+parapet(5,16,-9)+[prop("wall_stairs",0,9,.4),storm(-8,5),storm(8,-6),wreck(9,8,20)],ground=WALL(18)+[("wet_sand",rect(-7,8,7,17))],features={"puddles":[[2,5,2.4,1]]})
place("wall_house",["seawall","yard"],19,{"fire":[-13,4],"fight":[[2,3,7]],"event":[[-4,-1]],"find":[[13,-5]]},
  masses=[("building",[(-9,-12),(1,-12),(1,-5),(-9,-5)])],props=[storm(4,-6),prop("stone_pile",7,-7,.9),prop("stone_pile",9,-6,.8),nets(-8,8,0),prop("fish_barrel",3,-9,.45)]+parapet(3,16,9),ground=WALL(18),lights=[(-4,-4.4,5)])
place("breach",["seawall","landmark"],24,{"fire":[-18,4],"fight":[[0,0,9]],"event":[[0,0],[9,3]],"find":[[18,6]]},
  props=[prop("wave_break",x,z,.8) for x,z in((-12,-12),(-5,-14),(4,-14),(12,-12),(-11,13),(11,13))]+[prop("stone_pile",-15,-8,.9),prop("stone_pile",15,9,.9),storm(-14,8),storm(14,-8)],
  ground=[("wall_top",{"circle":[0,0,22]})],features={"puddles":[[-6,-5,3,1.6],[5,6,3,1.6],[7,-6,2.4,1.4],[-7,6,2.4,1.4]]},mirror=False)
place("wall_tower",["seawall","end"],17,{"fire":[-8,8],"fight":[[-3,0,6]],"exit":[[12,0,1.8]],"event":[[5,0]],"find":[[-9,-9]]},
  props=[gate_post(11.6,-3),gate_post(11.6,3),storm(8,7),prop("chapel_bench",0,-9,.3,0,[1,0],True)],
  walls=[(11.6,-14,11.6,-3.6,.9),(11.6,3.6,11.6,14,.9)],ground=WALL(16))
place("low_flat",["seawall","side"],16,{"fire":[0,-10],"fight":[[0,0,7]],"event":[[0,0]],"find":[[-10,6]]},
  props=[wreck(-6,-6,40),post(6,-7),drift(6,7,-20)],ground=WET(15),features={"puddles":[[2,2,3,1.6]]})

# ---- The bell chapel: a crypt, a nave without a roof, a basin ---------------------------------------------------------------
def pil(x,z): return prop("chapel_pillar",x,z,.6)
def cpil(x,z): return prop("crypt_pillar",x,z,.55)
def pew(x,z,yaw=0): return prop("chapel_bench",x,z,.3,yaw,[1,0],True)
FLAG=lambda r:[("flagstone",{"circle":[0,0,r]})]
start("chapel_porch",["chapel"],FLAG(13),[prop("votive_ship",5,-9,.5),pew(6,8)])
place("nave_west",["chapel","open"],22,{"fire":[-16,9],"fight":[[0,2,9]],"event":[[0,0]],"find":[[16,-10]]},
  props=[pil(x,z) for x in(-12,-4,4,12) for z in(-8,8)]+[pew(x,z) for x in(-8,0,8) for z in(-2.4,3)][:4]+[prop("votive_ship",14,0,.5)],ground=FLAG(21),lights=[(0,-9,6)])
place("nave_east",["chapel","landmark"],22,{"fire":[-16,9],"fight":[[0,3,9],[9,-6,6]],"event":[[0,-9]],"find":[[15,10]]},
  walls=[(-12,-14,-3,-14,.9),(3,-14,12,-14,.9)],props=[pil(-11,-6),pil(11,-6),pil(-11,6),pil(11,6),prop("altar_drowned",0,-10.6,.8,0,[1,0],True),pew(-6,8),pew(6,8)],ground=FLAG(21),lights=[(-2,-12,6),(2,-12,6)])
place("crypt_hall",["chapel","open"],20,{"fire":[-13,-9],"fight":[[0,0,8]],"event":[[0,0]],"find":[[13,-10]]},
  props=[cpil(x,z) for x in(-10,-4,4,10) for z in(-5,5)]+[tomb(-7,-12),tomb(7,-12)],ground=FLAG(19),features={"puddles":[[0,0,4,2.4],[-8,9,2,1]]},lights=[(0,-13,5)])
place("ossuary_wet",["chapel","yard"],19,{"fire":[-12,9],"fight":[[1,2,8]],"event":[[0,0]],"find":[[12,-10]]},
  walls=[(-13,-10,-4,-10,.9),(4,-10,13,-10,.9),(-13,-10,-13,-2,.9)],props=[cpil(-5,-4),cpil(6,-4),tomb(9,6,90),tomb(-8,5,90),prop("tide_bell",0,9,.5)],ground=FLAG(18),features={"puddles":[[3,3,3,1.8]]})
place("choir_wet",["chapel","yard"],19,{"fire":[13,8],"fight":[[-1,2,8]],"event":[[0,0]],"find":[[-13,-9]]},
  props=[pew(-8,z,90) for z in(-6,-2,2,6)]+[pew(8,z,90) for z in(-6,-2,2,6)]+[pil(-12,-9),pil(12,-9)],ground=FLAG(18),lights=[(0,-10,5)])
place("bell_shaft",["chapel","landmark"],21,{"fire":[-15,9],"fight":[[0,5,8]],"event":[[0,-2.6]],"find":[[15,-9]]},
  props=[prop("drowned_bell",0,-6.4,2.0),cpil(-9,-9),cpil(9,-9),cpil(-10,3),cpil(10,3)],ground=FLAG(20),lights=[(0,-9.6,8)],features={"puddles":[[0,-1,5,2.4]]},mirror=False)
place("basin",["chapel","end"],25,{"fire":[0,21],"fight":[[0,0,13]],"exit":[[0,-21,1.7]],"event":[[0,14]],"find":[[17,15]]},
  props=[prop("chapel_pillar",-15,3,.7),prop("chapel_pillar",15,3,.7),prop("chapel_pillar",0,-14.6,.7)],
  walls=[(-20,-14,-12,-21,1),(-12,-21,-3.6,-21,1),(3.6,-21,12,-21,1),(12,-21,20,-14,1),(20,-14,20,10,1),(-20,-14,-20,10,1),(-20,10,-13,17,1),(20,10,13,17,1)],
  ground=[("flagstone",{"circle":[0,0,24]})],mirror=False)
P[-1]["area"]["flats"]=[
  {"shape":{"circle":[0,-1,19]},"wade":.2,"deep":9,"without":[{"circle":[x,z,3]} for x in(-9,9) for z in(-9,7)]},
  {"shape":{"circle":[0,-1,17.5]},"wade":.65,"deep":.65,"without":[{"circle":[x,z,4.6]} for x in(-9,9) for z in(-9,7)]}]
place("votive_room",["chapel","side"],16,{"fire":[9,8],"fight":[[0,2,7]],"event":[[0,-3]],"find":[[-10,-8]]},
  props=[prop("votive_ship",x,-7,.5) for x in(-7,-2.4,2.4,7)]+[pew(-4,8),pew(4,8)],ground=FLAG(15),lights=[(0,-8,8)])
place("sexton_yard",["chapel","side"],17,{"fire":[0,12],"fight":[[0,1,8]],"event":[[0,0]],"find":[[11,-9]]},
  props=[grave(x,z,(x+z)%3,(x*z)%13-6) for x in(-8,-3,3,8) for z in(-9,-4)]+[statue(-11,4,True)],ground=[("shingle",{"circle":[0,0,16]})])
save("act3")
