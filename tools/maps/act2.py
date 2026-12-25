"""The places of act 2, Rowanfall: writes godot/pieces/act2.json. Run it with its whole path after any change."""
from kit import *

def hurdle(x,z,yaw=0): return prop("hurdle",x,z,.12,yaw,[1,0],True)
def hurdles(x0,z0,x1,z1):
    """A line of them, two metres each."""
    n=round(((x1-x0)**2+(z1-z0)**2)**.5/2); yaw=0 if abs(z1-z0)<.1 else 90
    return [hurdle(round(x0+(x1-x0)*(i+.5)/n,2),round(z0+(z1-z0)*(i+.5)/n,2),yaw) for i in range(n)]
def rick(x,z): return prop("hay_rick",x,z,1.6)
def hay(x,z): return prop("haycock",x,z,1.1)
def rowan(x,z,b=False): return prop("rowan_b" if b else "rowan_a",x,z,.5)
def pollard(x,z): return prop("pollard",x,z,.55)
def scarecrow(x,z,yaw=0): return prop("scarecrow",x,z,.3,yaw)
def field_gate(x,z,yaw=0): return prop("field_gate",x,z,.2,yaw,[1.4,0],True)
def post(x,z): return prop("gatepost",x,z,.35)
def drove(*p,w=11): return ("drove",{"wall":[*p,w]})
def patch(*p): return ("stubble",poly(*p))

# ---- The drove road: a wide green way between hedges ----------------------------------------------
place("stile_hill",["drove","start"],14,{"start":[-4,2],"fire":[-6,-4],"exit":[[-10,2,1.4]],"fight":[[8,2,5]],"event":[[4,-3]],"find":[[3,9]]},
  props=[prop("stile",-9.4,-1.6,.5,90),post(-9.4,4.6),prop("milestone_field",-1,-5,.3),rowan(-3,-9),rowan(5,-9,True),field_gate(2.6,6.6,20),lantern(-7,5.4)],
  walls=[(-11,-11,-11,-2.6,.9),(-11,5.4,-11,11,.9)],
  ground=[("grass",{"circle":[0,0,13]}),drove(-10,2,13,2)])
place("drovers_pond",["drove","open"],17,{"fire":[-9,9],"fight":[[0,8,7],[-9,-4,5]],"event":[[-3,3],[4,10]],"find":[[12,-9]]},
  masses=[("pond",[(1,-9),(6,-10),(10,-7),(11,-2),(8,1),(3,1),(0,-3)])],
  props=[pollard(-2,-8),pollard(-1.6,-1),pollard(12.6,1),pollard(5,3.6),prop("trough",-7,3,.7,90),prop("salt_lick",-4,7,.35)],
  ground=[("grass",{"circle":[0,0,16]}),("mud",{"circle":[5,-3,8]}),drove(-16,8,16,8)])
place("hurdle_pens",["drove","yard"],18,{"fire":[0,12],"fight":[[8,6,7],[-7,8,5]],"event":[[-5,-5],[-12,4]],"find":[[7,-7]]},
  props=hurdles(-10,-10,0,-10)+hurdles(-10,-10,-10,0)+hurdles(-10,0,-4,0)+hurdles(0,-10,0,-4)+hurdles(3,-10,13,-10)+hurdles(13,-10,13,-2)+hurdles(3,-10,3,-4)+hurdles(7,-2,13,-2)+[prop("trough",-8,-8.4,.6),prop("yoke_rack",10,-8,.5),post(-14,2.4),post(-14,6.6),rowan(-14,-11)],
  ground=[("grass",{"circle":[0,0,17]}),("mud",rect(-10,-10,0,0)),("mud",rect(3,-10,13,-2)),drove(-17,6,17,6)])
place("crossways",["drove","landmark"],18,{"fire":[-10,9],"fight":[[3,-1,7]],"event":[[-2,3],[-12,3]],"find":[[11,11]]},
  props=[prop("signpost",-2,1,.25),prop("milestone_field",3,8,.3),rowan(-12,-9),rowan(13,-9,True),prop("cart",-9,-6,.6,30,[1.4,0])],
  ground=[("grass",{"circle":[0,0,17]}),drove(-17,2,17,2),("drove",{"wall":[1,-17,1,17,8]})])
P[-1]["area"]["perches"]=[[4,-5],[8,1],[1,6]]
place("long_green",["drove","open"],21,{"fire":[0,15],"fight":[[0,0,8],[11,7,6]],"event":[[0,0],[-15,8]],"find":[[-13,-12]]},
  props=[rowan(-17,-6),rowan(17,8,True),hay(-9,-13),hay(8,-14),prop("stump",13,-8,.5),field_gate(-16,3,80)],
  ground=[("drove",{"circle":[0,0,20]})])
place("night_camp",["drove","yard"],16,{"fire":[-7,6],"fight":[[3,1,7]],"event":[[-4,-3]],"find":[[-9,-7]]},
  props=[prop("shepherd_hut",-5,-7,1.0,0,[1,0],True),prop("drovers_fire",0,-2,.45),prop("yoke_rack",7,-6,.5,20),prop("stump",-2.6,-.6,.4),prop("stump",2.6,-3,.4),prop("trough",9,3,.7,70)],
  ground=[("grass",{"circle":[0,0,15]}),("earth",{"circle":[0,-2,6]})])
place("toll_cottage",["drove","landmark"],18,{"fire":[9,10],"fight":[[0,7,7],[-10,3,5]],"event":[[-1,3],[8,5]],"find":[[4,-6]]},
  masses=[("building",[(-9,-11),(-5,-11),(-5,-4),(-9,-4)]),("building",[(-5,-11),(8,-11),(8,-9.4),(-5,-9.4)]),("building",[(6.4,-9.4),(8,-9.4),(8,-4),(6.4,-4)])],
  props=[post(-3,10.6),post(-3,3.4),prop("trestle_table",2,-7,.6,0,[1.2,0],True),prop("barrel",-3.6,-7.6,.45),rowan(12,-8)],
  walls=[(-3,11.4,-3,16,.9)],
  ground=[("earth",rect(-5,-9.4,6.4,-4)),("grass",{"circle":[0,6,12]}),drove(-17,7,17,7)])
place("inn_foot",["drove","end"],18,{"fire":[-10,9],"fight":[[0,2,9]],"exit":[[13,2,1.8]],"event":[[9,2],[6,-6]],"find":[[-12,-9]]},
  props=[prop("inn_sign",11,-2.4,.25,90),post(13,-1.4),post(13,5.4),field_gate(13.4,-3.4,90),prop("flower_tub",11.6,6.6,.35),rowan(4,-12),rowan(-6,13,True),hay(2,12)],
  walls=[(13,-14,13,-5.4,.9),(13,6.4,13,14,.9)],
  ground=[("grass",{"circle":[0,0,17]}),drove(-17,2,13,2),("cobble",{"circle":[11,2,5]})])
place("ricks",["drove","yard"],18,{"fire":[0,13],"fight":[[0,1,8]],"event":[[0,0]],"find":[[12,-9]]},
  props=[rick(-9,-7),rick(-3,-10),rick(5,-9),rick(-11,2),rick(10,-2),rick(8,8),rick(-7,10),prop("ladder_lean",-1.2,-8.6,.3),prop("cart",2,8,.6,160,[1.4,0])],
  ground=[("stubble",{"circle":[0,0,17]}),("earth",{"circle":[0,0,8]})])
place("bare_field",["drove","open"],18,{"fire":[10,10],"fight":[[-4,4,7]],"event":[[4,-6]],"find":[[-12,-10]]},
  props=[scarecrow(4,-8.4),scarecrow(-11,1,30),scarecrow(12,3,-40),hay(-7,-12),hay(-2,12)],
  ground=[("stubble",poly((-16,-15),(15,-16),(16,14),(-15,16)))])
place("shepherd",["drove","yard"],15,{"fire":[6,7],"fight":[[1,4,6]],"event":[[-3,-3]],"find":[[8,-7]]},
  props=[prop("shepherd_hut",-4,-6,1.0,10,[1,0],True),prop("salt_lick",4,-2,.35),prop("trough",7,2,.7,80),rowan(-10,3)]+hurdles(-1,-9,7,-9),
  ground=[("grass",{"circle":[0,0,14]})])
save("act2")
