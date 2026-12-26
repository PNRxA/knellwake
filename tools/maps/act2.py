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
  props=[scarecrow(-11,1,30),scarecrow(12,3,-40),hay(-7,-12),hay(-2,12)],
  ground=[("stubble",poly((-16,-15),(15,-16),(16,14),(-15,16)))])
place("shepherd",["drove","yard"],15,{"fire":[6,7],"fight":[[1,4,6]],"event":[[-3,-3]],"find":[[8,-7]]},
  props=[prop("shepherd_hut",-4,-6,1.0,10,[1,0],True),prop("salt_lick",4,-2,.35),prop("trough",7,2,.7,80),rowan(-10,3)]+hurdles(-1,-9,7,-9),
  ground=[("grass",{"circle":[0,0,14]})])
# ---- The orchards: rows of trees on a slope ----------------------------------------------------------
def apple(x,z): return prop("apple_tree_a" if (int(x)*7+int(z)*3)%5<3 else "apple_tree_b",x,z,.5,(int(x)*31+int(z)*17)%360)
def trees(xs,zs,skip=()): return [apple(x,z) for x in xs for z in zs if (x,z) not in skip]
def heap(x,z): return prop("apple_heap",x,z,.8)
def baskets(x,z): return prop("basket_stack",x,z,.4)
GRASS=[("orchard",{"circle":[0,0,18]})]
place("orchard_gate",["orchard","start"],14,{"start":[-4,1],"fire":[-5,-5],"exit":[[-10,1,1.4]],"fight":[[8,2,5]],"event":[[3,-3]],"find":[[4,9]]},
  props=[post(-9.4,-2.4),post(-9.4,4.4),field_gate(-8.6,5.4,60),prop("wheelbarrow",1,6,.5,30),baskets(-2,7.4),apple(4,-9),apple(10,-6),apple(9,9),lantern(-7,-1.6)],
  walls=[(-11,-11,-11,-3.4,.9),(-11,5.4,-11,11,.9)],
  ground=[("orchard",{"circle":[0,0,13]}),("mud",{"wall":[-10,1,12,1,4]})])
place("apple_rows",["orchard","open"],20,{"fire":[0,16],"fight":[[-2.5,2.5,8],[10,-8,6]],"event":[[0,0]],"find":[[-15,-14]]},
  props=trees([-15,-10,-5,0,5,10,15],[-12,-5,10,16],{(0,16),(-15,16),(15,16),(5,16),(-5,16)})+[prop("picker_ladder",5.4,-3.4,.5,20),heap(-13,3),baskets(13,3)],
  ground=GRASS)
place("high_ladder",["orchard","landmark"],16,{"fire":[-9,9],"fight":[[2,5,7]],"event":[[0,-3.4]],"find":[[10,-9]]},
  props=[prop("apple_tree_a",0,-6,1.0),prop("picker_ladder",1.8,-4.8,.5,-15),heap(-5,-3),heap(6,-4),baskets(3.8,-7),apple(-10,-8),apple(-12,2),apple(11,3)],
  ground=GRASS,lights=[(-1.4,-4.6,4)])
place("scarecrow_yard",["orchard","open"],18,{"fire":[12,10],"fight":[[0,1,8]],"event":[[0,0]],"find":[[-12,-11]]},
  props=[scarecrow(-9,-6,20),scarecrow(-3,-9,-10),scarecrow(5,-8,30),scarecrow(10,-2,60),scarecrow(9,7,120),scarecrow(-2,10,180),scarecrow(-11,5,240),heap(-7,11)],
  ground=[("orchard",{"circle":[0,0,18]}),("stubble",{"circle":[0,0,8]})])
place("press_yard",["orchard","yard"],18,{"fire":[-10,8],"fight":[[1,4,8],[10,-6,5]],"event":[[-3,1]],"find":[[4,-6]]},
  masses=[("building",[(-10,-12),(0,-12),(0,-7),(-10,-7)])],
  props=[prop("cider_press",-5,-3,1.0),prop("cask_stack",3.6,-10,.9),prop("cask_stack",-12.4,-3,.9),heap(6,-3),heap(8.4,-1),prop("trough",-10,2,.7,90),cart(9,9,150),lantern(1.4,-6.4)],
  ground=[("orchard",{"circle":[0,0,17]}),("mud",{"circle":[0,1,9]})],lights=[(-5,-6.6,5)])
place("windfall_slope",["orchard","open"],19,{"fire":[13,9],"fight":[[0,0,8]],"event":[[0,0]],"find":[[-13,10]]},
  props=trees([-14,-7,0,7,14],[-14,13],{(0,13)})+[heap(-11,-3),heap(11,-6),prop("smudge_pot",-4,5,.3),prop("smudge_pot",6,3,.3),prop("smudge_pot",1,-7,.3)],
  ground=GRASS)
P[-1]["area"]["flames"]=[[-4,5],[6,3],[1,-7]]
place("skeps",["orchard","yard"],15,{"fire":[7,7],"fight":[[1,3,6]],"event":[[0,-3]],"find":[[-9,-7]]},
  props=[prop("bee_skeps",-4,-6,.35,0,[.8,0],True),prop("bee_skeps",1,-7,.35,0,[.8,0],True),prop("bee_skeps",6,-6,.35,0,[.8,0],True),apple(-10,2),apple(11,0),baskets(-6,6)],
  ground=GRASS)
place("cellar",["orchard","side"],15,{"fire":[-7,7],"fight":[[1,5,6]],"exit":[[0,-3.4,1.4]],"event":[[0,2]],"find":[[8,-7]]},
  props=[prop("cellar_mound",0,-6.2,1.6),apple(-9,-6),apple(10,3),baskets(3.4,-4),prop("wheelbarrow",-4,-2,.5,-30)],
  masses=[("rock",[(-5,-11),(5,-11),(6,-7),(2.6,-6.4),(-2.6,-6.4),(-6,-7)])],
  ground=GRASS)
place("plank_bridge",["orchard","end"],17,{"fire":[-9,8],"fight":[[-1,1,8]],"exit":[[12.4,1,1.8]],"event":[[8,1],[-6,-6]],"find":[[-11,-9]]},
  props=[prop("bridge_post",9.6,-1.8,.2),prop("bridge_post",9.6,3.8,.2),pollard(7,-7),pollard(8,9),apple(-11,2),apple(-3,-11),heap(-2,11)],
  walls=[(12,-14,12,-2,.9),(12,4,12,13,.9)],
  ground=[("orchard",{"circle":[0,0,16]}),("planks",rect(8,-1.6,13,3.6)),("mud",{"wall":[-16,1,9,1,4]})])
# ---- The mill brook: water from north to south, and four ways over it -----------------------------------
def strip(r,gaps,x0=-4.5,x1=4.5):
    """Water down the middle of a place, from its upper to its lower edge, but for these gaps."""
    all=[]; z=-r
    for a,b in list(gaps)+[(r,r)]:
        if a-z>.5: all.append(("pond",[(x0+.4,z),(x1-.3,z),(x1+.3,(z+a)/2),(x1,a),(x0,a),(x0-.3,(z+a)/2)]))
        z=b
    return all
def reeds(*p): return [["reeds",x,z,(x*37+z*11)%360] for x,z in p]
place("brook_gate",["brook","start"],14,{"start":[-4,1],"fire":[-5,-5],"exit":[[-10,1,1.4]],"fight":[[8,2,5]],"event":[[3,-3]],"find":[[4,9]]},
  props=[prop("bridge_post",-9.4,-1.8,.2),prop("bridge_post",-9.4,3.8,.2),pollard(3,-9),pollard(-3,9),prop("washing_stone",7,-6,.5),lantern(-7,5)],
  walls=[(-11,-11,-11,-2.2,.9),(-11,4.2,-11,11,.9)],
  ground=[("grass",{"circle":[0,0,13]}),("planks",rect(-12,-1.6,-8,3.6)),("mud",{"wall":[-8,1,13,1,4]})])
place("reed_banks",["brook","open"],18,{"fire":[-10,9],"fight":[[-3,3,8],[9,9,5]],"event":[[0,0]],"find":[[12,-10]]},
  masses=[("pond",[(2,-12),(10,-13),(14,-6),(9,-2),(3,-4)]),("pond",[(-14,-9),(-8,-10),(-7,-5),(-12,-4)])],
  props=[pollard(0,-9),pollard(-13,0),prop("eel_basket",1,-3,.35),prop("eel_basket",8,1,.35),prop("punt",-10,-1.6,.6,20,[1,0],True)],
  ground=[("grass",{"circle":[0,0,17]}),("mud",{"circle":[2,-3,11]})],art=reeds((2,-12.6),(6,-13),(13.4,-8),(3,-3),(-14,-7),(-8,-4.6)))
place("upper_ford",["brook","cross"],18,{"fire":[-12,9],"fight":[[-10,0,6],[11,1,6]],"event":[[-7,0]],"find":[[12,-11]]},
  masses=strip(18,[(-3.5,3.5)]),
  props=[pollard(-7,-8),pollard(7.4,8),prop("washing_stone",-6.4,5,.5),prop("eel_basket",6.4,-5,.35)],
  ground=[("grass",{"circle":[0,0,17]}),("mud",{"wall":[-18,0,18,0,6]})],features={"puddles":[[-2,0,2.4,.9],[2,1,2.2,.8],[0,-2,2,.7]]},art=reeds((-5,-6),(5,-9),(-5,7),(5,12)))
place("long_bridge",["brook","cross"],20,{"fire":[-14,9],"fight":[[-13,0,5],[13,-1,6],[0,0,4]],"event":[[-12,0]],"find":[[14,11]]},
  masses=[("pond",[(-9,-20),(8,-20),(10,-9),(10,-2.4),(-10,-2.4),(-10,-10)]),("pond",[(-10,2.4),(10,2.4),(10,10),(8,20),(-9,20),(-10,9)])],
  props=[prop("bridge_post",x,z,.2) for x in (-10,-5,0,5,10) for z in (-2.3,2.3)]+[prop("jug_heap",12,4,.4),pollard(-12,-8),pollard(13,-9)],
  ground=[("grass",{"circle":[0,0,19]}),("planks",rect(-11,-2.4,11,2.4)),("mud",{"wall":[-20,0,-11,0,5]}),("mud",{"wall":[11,0,20,0,5]})],art=reeds((-9,-12),(9,-14),(-9,12),(9,13)))
place("mill",["brook","cross","landmark"],22,{"fire":[15,13],"fight":[[10,6,9]],"event":[[10,-1.4],[15.4,5],[8,8]],"find":[[17,-12]]},
  masses=strip(22,[(3.6,9.6)])+[("building",[(5.4,-13),(17,-13),(17,-4),(5.4,-4)])],
  props=[prop("sluice",6.4,1,.4),prop("millstone",12.8,-2.6,.7),prop("flour_sacks",16,2.6,.6),prop("flour_sacks",17.4,3.8,.6),cart(12,11,200),prop("barrel",16.4,-2.8,.45),pollard(-8,-6),pollard(-9,13)],
  ground=[("grass",{"circle":[0,0,21]}),("cobble",{"circle":[11,3,8]}),("mud",{"wall":[-22,6.6,10,6.6,5]})],features={"puddles":[[-2,6,2.2,.9],[2,7.4,2.2,.8]]},lights=[(8,-3.6,6),(14,-3.6,6)],art=reeds((-5,-10),(-5,0),(-5,13),(5,15)))
place("weir",["brook","open"],16,{"fire":[8,8],"fight":[[0,2,7]],"event":[[0,0]],"find":[[-9,-9]]},
  masses=[("pond",[(-8,-12),(6,-13),(8,-7),(3,-5),(-6,-6)])],
  props=[prop("bridge_post",-7,-5,.2),prop("bridge_post",-2,-4.4,.2),prop("bridge_post",4,-4.2,.2),prop("washing_stone",8,-3,.5),rowan(-11,4),pollard(11,3)],
  ground=[("grass",{"circle":[0,0,15]}),("mud",{"circle":[0,-3,8]})],art=reeds((-8,-8),(8,-9)))
place("washing_place",["brook","yard"],16,{"fire":[-8,7],"fight":[[2,2,7]],"event":[[0,-3]],"find":[[10,-8]]},
  masses=[("pond",[(-5,-12),(5,-12),(6,-6),(-6,-6)])],
  props=[prop("washing_stone",-4,-4.6,.5),prop("washing_stone",0,-4.4,.5),prop("washing_stone",4,-4.6,.5),prop("wash_line",-9,-1,.3,80),prop("wash_line",9,2,.3,95),prop("basket_stack",6,-3,.4)],
  ground=[("grass",{"circle":[0,0,15]}),("mud",{"circle":[0,-4,6]})])
place("drunkards_ditch",["brook","side"],15,{"fire":[7,7],"fight":[[1,3,7]],"event":[[-4,-3]],"find":[[8,-8]]},
  walls=[(-13,-6,-6,-6,.9),(-2,-6,6,-6,.9)],
  props=[prop("jug_heap",-6,-3.6,.4),prop("jug_heap",3,-4,.4),prop("cask_stack",8,-2,.9),rowan(-10,5),hay(9,9)],
  ground=[("grass",{"circle":[0,0,14]}),("mud",{"wall":[-12,-3.6,7,-3.6,3]})],art=[["drum",-1,-4,40]])
place("village_foot",["brook","end"],17,{"fire":[-9,8],"fight":[[0,1,8]],"exit":[[12.4,1,1.8]],"event":[[7,4],[-6,-6]],"find":[[-11,-9]]},
  masses=[("building",[(2,-14),(11,-14),(11,-8),(2,-8)])],
  props=[post(12,-2),post(12,4),lantern(9,-5),prop("trough",6,8,.7,20),hay(-3,11),rowan(-12,3),cart(-4,-8,30)],
  walls=[(12,-8,12,-2.8,.9),(12,4.8,12,14,.9)],
  ground=[("grass",{"circle":[0,0,16]}),("cobble",{"circle":[10,1,6]}),("mud",{"wall":[-16,1,10,1,4]})],lights=[(5,-7.6,6)])
# ---- Rowanfall itself: a village green, and fields around it -------------------------------------------
def house(x0,z0,x1,z1): return ("building",[(x0,z0),(x1,z0),(x1,z1),(x0,z1)])
def door(x,z,yaw=0): return prop("cottage_door",x,z,.3,yaw)
def bench(x,z,yaw=0): return prop("bench",x,z,.3,yaw,[.8,0],True)
def casks(x,z,yaw=0): return prop("cask_stack",x,z,.9,yaw)
def stubble(*p):
    """On the ground and in the rules: it burns."""
    return ("stubble",poly(*p))
def burns(*all): P[-1]["area"]["patches"]=[{"kind":"stubble","shape":poly(*p)} for p in all]
place("village_gate",["village","start"],14,{"start":[-4,1],"fire":[-5,-5],"exit":[[-10,1,1.4]],"fight":[[8,2,5]],"event":[[1,-3]],"find":[[4,9]]},
  props=[post(-9.4,-1.6),post(-9.4,3.6),prop("milestone_field",-7,5.6,.3),bench(2,-6),rowan(6,-9),rowan(-3,10,True),lantern(7,5)],
  walls=[(-11,-11,-11,-2.4,.9),(-11,4.4,-11,11,.9)],
  ground=[("grass",{"circle":[0,0,13]}),("cobble",{"wall":[-10,1,12,1,4]})])
place("green",["village","landmark"],27,{"fire":[-5,7],"fight":[[4,3,8],[-6,-4,6]],"event":[[0,1.6],[-15,-9.8],[15,-9.8],[-12.2,12],[12.2,13]],"find":[[0,-19],[0,21]]},
  masses=[house(-22,-20,-9,-12),house(9,-20,22,-12),house(-25,7,-14,17),house(14,8,25,18)],
  props=[prop("maypole",0,-1,.4),prop("village_oven",0,-13,1.1),prop("village_pump",6,9,.5),bench(-4,-6,20),bench(5,-5,-25),door(-15,-11.7),door(15,-11.7),door(-13.7,12,90),door(13.7,13,-90),lantern(-8,-10),lantern(8,-10),prop("trough",8.4,10.8,.6,30),prop("flower_tub",-12,-11,.35),prop("flower_tub",18,-11,.35)],
  ground=[("grass",{"circle":[0,0,26]}),("cobble",{"circle":[0,0,9]}),("cobble",{"wall":[-26,0,26,0,4]}),("cobble",{"wall":[0,-14,0,24,3.4]})],lights=[(-15,-11,5),(15,-11,5),(-13,12,5),(13,13,5)],mirror=False)
place("old_orchard",["village","open"],21,{"fire":[-15,9],"fight":[[2,4,8],[-3,-9,7]],"event":[[0,0]],"find":[[14,-14]]},
  props=[rowan(x,z,(x+z)%2==0) for x,z in((-14,-3),(-9,6),(-6,-3),(-1,9),(4,-2),(9,7),(13,0),(-12,-13),(6,-14),(16,-8))]+[scarecrow(-7,-10,20),scarecrow(1,-13,-15),scarecrow(8,-8,30),scarecrow(-2,-6,60),prop("rowan_dead",-13,13,.5),prop("stump",7,14,.5),cart(12,12,200)],
  walls=[(-17,-8,-10,-8,.8),(5,2,12,2,.8)],
  ground=[("grass",{"circle":[0,0,20]})])
place("stubble_fields",["village","open"],23,{"fire":[-18,3],"fight":[[0,0,9],[10,10,6]],"event":[[-14,-10],[2,16],[16,-9]],"find":[[17,14]]},
  props=[hay(-10,3),hay(3,-9),hay(13,2),hay(-6,14),scarecrow(-2,5,-15),scarecrow(8,-14,25),prop("rowan_dead",18,-15,.5),brazier(-14,-11.6),brazier(2,17.6),brazier(16,-10.6)],
  walls=[(-20,-15,-11,-17,.8),(9,17,18,15,.8)],
  ground=[stubble((-16,-7),(-4,-14),(1,-5),(-3,2),(-15,0)),stubble((4,-6),(15,-6),(17,8),(6,8)),stubble((-12,6),(1,5),(3,13),(-10,12))])
burns([(-16,-7),(-4,-14),(1,-5),(-3,2),(-15,0)],[(4,-6),(15,-6),(17,8),(6,8)],[(-12,6),(1,5),(3,13),(-10,12)])
place("cider_yard",["village","yard"],22,{"fire":[-15,10],"fight":[[3,3,9]],"event":[[0,0]],"find":[[15,-9]]},
  masses=[("building",[(-12,-18),(9,-18),(9,-11),(-12,-11)])],
  props=[prop("cider_press",-6,-4,1.5),casks(-15,-6),casks(14,-8,90),casks(13,12,30),prop("trough",2,10,.5,10,[1.2,0],True),cart(-9,14,35),lantern(4,-10)],
  walls=[(-5,6,2,6,.8),(9,-2,9,4,.8)],
  ground=[("mud",{"circle":[0,0,18]}),("cobble",{"circle":[-3,-3,8]})],lights=[(-4,-10.6,6),(5,-10.6,6)])
place("toll_gate",["village","landmark"],21,{"fire":[-15,10],"fight":[[2,0,9]],"event":[[-8,3]],"find":[[8,-15]]},
  props=[prop("toll_booth",-4,-12,.9),prop("toll_bar",16.4,0,.25,90),post(16.4,-3),post(16.4,3),bench(-9,-11,10),lantern(-1,-11),lantern(14,5),prop("milestone_field",11,9,.3),casks(-13,-7,20)],
  walls=[(16.4,-14,16.4,-3.6,.9),(16.4,3.6,16.4,14,.9)],
  ground=[("grass",{"circle":[0,0,20]}),("cobble",{"wall":[-21,0,20,0,6]}),("cobble",{"circle":[2,0,8]})],lights=[(-3,-10.6,6)])
place("straw_barrier",["village","end"],20,{"fire":[-14,8],"fight":[[-6,1,8]],"exit":[[15,0,1.7]],"event":[[4.6,0],[-10,-10]],"find":[[-12,-13]]},
  masses=[("thicket",[(8,-15),(20,-15),(20,-4.2),(8,-4.2)]),("thicket",[(8,4.2),(20,4.2),(20,15),(8,15)]),("thicket",[(18.4,-5),(21.4,-5),(21.4,5),(18.4,5)])],
  props=[hay(4,-9),hay(4,10),rowan(-13,-6),prop("rowan_dead",-2,13,.5),scarecrow(1,-6,-20),scarecrow(1,7,20)],
  ground=[("grass",{"circle":[0,0,19]}),stubble((-2,-5),(7.4,-6),(7.4,6),(-2,5)),("mud",{"wall":[-20,0,18,0,4]})])
burns([(-2,-5),(7.4,-6),(7.4,6),(-2,5)])
place("church_yard",["village","side"],17,{"fire":[9,9],"fight":[[0,3,8]],"event":[[0,-6]],"find":[[-11,-10]]},
  props=[grave(x,z,(x+z)%3,(x*z)%13-6) for x in(-8,-4,4,8) for z in(-9,-4)]+[tomb(0,-9,90),tree(-11,3,True),statue(10,-1),bench(-6,9)],
  walls=[(-14,-13,14,-13,.9),(-14,-13,-14,-2,.9),(14,-13,14,-3,.9)],
  ground=[("grass",{"circle":[0,0,16]}),("cobble",{"wall":[0,-8,0,16,2.4]})])
place("far_ford",["village","open"],18,{"fire":[-11,9],"fight":[[-9,1,6],[10,0,6]],"event":[[0,0]],"find":[[13,-10]]},
  masses=strip(18,[(-10,-4),(4,10)]),
  props=[pollard(-7,-13),pollard(7,14),rowan(-13,4),prop("washing_stone",-6.6,-2,.5)],
  ground=[("grass",{"circle":[0,0,17]}),("mud",{"wall":[-17,-7,17,-7,4]}),("mud",{"wall":[-17,7,17,7,4]})],features={"puddles":[[-2,-7,2,.8],[2,7,2,.8]]},art=reeds((-5,0),(5,-1),(5,13)))

# ---- The rookery: a wood of dead elms --------------------------------------------------------------------
def elm(x,z,b=False): return prop("elm_b" if b else "elm_a",x,z,.7,(int(x)*41+int(z)*7)%360)
def fallen(x,z,yaw=0): return prop("elm_fallen",x,z,.5,yaw,[3,0],True)
def nest(x,z): return prop("nest_low",x,z,.6)
def arch(x,z): return [prop("root_arch",x,z,.4,0),prop("root_foot",x+3,z,.4)]
MOULD=lambda r:[("leaf_mould",{"circle":[0,0,r]})]
def feathers(*p): return [["feather_heap",x,z,(x*31+z*13)%360] for x,z in p]
place("wood_edge",["wood","start"],14,{"start":[-4,1],"fire":[-5,-5],"exit":[[-10,1,1.4]],"fight":[[8,2,5]],"event":[[3,-3]],"find":[[4,9]]},
  props=[post(-9.4,-1.8),post(-9.4,3.8),elm(3,-9),elm(-3,9,True),elm(9,8),prop("elm_stump",7,-6,.8)],
  walls=[(-11,-11,-11,-2.4,.9),(-11,4.4,-11,11,.9)],
  ground=MOULD(13)+[("mud",{"wall":[-10,1,13,1,4]})],art=feathers((2,5),(6,1)))
place("nest_ring",["wood","open"],18,{"fire":[-12,9],"fight":[[0,1,8]],"event":[[0,0]],"find":[[11,-11]]},
  props=[elm(-11,-7),elm(-2,-12,True),elm(9,-9),elm(13,3,True),elm(5,13),elm(-8,12,True),nest(-5,-6),nest(6,-4),nest(1,8)],
  ground=MOULD(17),art=feathers((-3,2),(4,3),(-8,-2),(0,-7)))
place("fallen_giants",["wood","open"],20,{"fire":[13,10],"fight":[[-2,4,8],[8,-8,6]],"event":[[0,0]],"find":[[-14,-10]]},
  props=[fallen(-8,-4,25),fallen(4,-3,-30),fallen(-3,11,8),fallen(11,3,80),prop("elm_stump",-13,2,.8),prop("elm_stump",0,-13,.8),elm(14,-12,True),elm(-14,12)],
  ground=MOULD(19),art=feathers((2,3),(-10,6)))
place("root_hollow",["wood","open"],18,{"fire":[-12,8],"fight":[[1,2,8]],"event":[[0,-2]],"find":[[12,-9]]},
  props=arch(-7,-5)+arch(3,-8)+arch(6,5)+arch(-6,8)+[elm(-13,-8),elm(13,1,True),elm(0,14)],
  ground=[("roots",{"circle":[0,0,17]})],art=feathers((0,4),(9,-3)))
place("clearing",["wood","open"],19,{"fire":[-13,9],"fight":[[0,0,9]],"event":[[0,0]],"find":[[13,-11]]},
  props=[casks(-8,-8,20),cart(7,-9,170),prop("elm_stump",9,7,.8),prop("elm_stump",-10,3,.8),elm(-14,-12),elm(15,9,True),elm(3,16)],
  ground=[("grass",{"circle":[0,0,18]}),("mud",{"circle":[0,0,7]})])
place("feather_dell",["wood","open"],17,{"fire":[0,12],"fight":[[0,0,8]],"event":[[0,0]],"find":[[-11,-9]]},
  props=[elm(-9,-10,True),elm(8,-11),elm(12,4),elm(-13,4,True),nest(-6,6),nest(7,8)],
  ground=MOULD(16),art=feathers((0,0),(3,-2),(-4,1),(2,4),(-2,-5),(6,1),(-7,-1),(1,7)))
place("hollow_elm",["wood","side"],15,{"fire":[-7,8],"fight":[[1,5,6]],"exit":[[0,-2.6,1.4]],"event":[[0,2]],"find":[[9,-7]]},
  props=[prop("hollow_elm",0,-6,2.2),elm(-10,-6,True),elm(11,3),nest(6,-3)],
  ground=[("roots",{"circle":[0,-4,8]})]+MOULD(6),lights=[(0,-3.4,6)])
place("nest_hill",["wood","landmark"],24,{"fire":[-17,11],"fight":[[0,8,8]],"event":[[0,10],[14,9]],"find":[[17,-12],[-17,-10]]},
  props=[prop("nest_tree",0,0,1.8)]+[prop("root_spot",x,z,0) for x,z in((-6.5,-5),(6.5,-5),(-6.5,5.5),(6.5,5.5))]+[elm(-19,-3),elm(19,3,True),elm(-10,-18,True),elm(11,-18),nest(-12,8),nest(13,-8)],
  ground=[("roots",{"circle":[0,0,13]})]+MOULD(23)[:0],art=feathers((3,9),(-4,11),(10,2),(-10,-1)),mirror=False)
place("barn_view",["wood","end"],17,{"fire":[-9,8],"fight":[[0,1,8]],"exit":[[12.4,1,1.8]],"event":[[7,4]],"find":[[-11,-9]]},
  props=[post(12,-2),post(12,4),elm(-12,3),elm(-4,-12,True),hay(5,-9),hay(7,11),bench(8,-5,30)],
  walls=[(12,-14,12,-2.8,.9),(12,4.8,12,14,.9)],
  ground=[("grass",{"circle":[0,0,16]}),("mud",{"wall":[-16,1,12,1,4]})])

# ---- The tithe barn: one barn, in bays --------------------------------------------------------------------
def bpost(x,z): return prop("barn_post",x,z,.45)
def posts(xs,zs): return [bpost(x,z) for x in xs for z in zs]
def sacks(x,z,yaw=0): return prop("sack_stack",x,z,.8,yaw)
def bin_(x,z,yaw=0): return prop("grain_bin",x,z,.7,yaw,[1.6,0],True)
def flails(x,z,yaw=0): return prop("flail_rack",x,z,.4,yaw,[.8,0],True)
BOARDS=lambda r:[("boards",{"circle":[0,0,r]})]
place("barn_porch",["barn","start"],14,{"start":[-4,1],"fire":[-5,-5],"exit":[[-10,1,1.4]],"fight":[[8,2,5]],"event":[[1,-3]],"find":[[4,9]]},
  props=[prop("barn_door",-10.4,-2.6,.5,90),prop("barn_door",-10.4,4.6,.5,90),sacks(-3,-10),flails(5,-9),lantern(-7,5.6)]+posts((3,),(-5,7)),
  walls=[(-11,-11,-11,-3.4,.9),(-11,5.4,-11,11,.9)],
  ground=BOARDS(13))
place("threshing_floor",["barn","open"],20,{"fire":[-14,9],"fight":[[0,0,9],[9,-8,5]],"event":[[0,0]],"find":[[14,-10]]},
  props=posts((-12,12),(-11,11))+[flails(-4,-14),flails(4,-14),prop("winnow_fan",9,-13,.8),hay(-13,0),sacks(13,3),lantern(-9,-11),lantern(9,11)],
  ground=BOARDS(19)+[("chaff",{"circle":[0,0,9]})],lights=[(-8.4,-10.4,5),(8.4,10.4,5)])
place("sack_store",["barn","yard"],18,{"fire":[0,12],"fight":[[1,3,7]],"event":[[0,0]],"find":[[13,-8]]},
  props=[bin_(-9,-9),bin_(-3,-9),bin_(3,-9),bin_(9,-9),sacks(-10,2),sacks(-8.4,3.4),sacks(10,4),sacks(11,2.4),sacks(-2,-3)]+posts((-6,6),(-4,10)),
  ground=BOARDS(17),lights=[(-6,-7.4,4)])
place("ram_nave",["barn","lane"],21,{"fire":[-15,8],"fight":[[8,0,7],[-7,0,6]],"event":[[0,0]],"find":[[0,-14]]},
  props=posts((-15,-9,-3,3,9,15),(-6.4,6.4))+[cart(-12,-10,20),hay(7,-11),hay(-6,11),sacks(12,10)],
  ground=BOARDS(20)+[("chaff",{"wall":[-20,0,20,0,5]})],lights=[(-3,-5.4,5),(9,5.4,5)])
place("cider_bay",["barn","yard"],18,{"fire":[-12,8],"fight":[[1,1,8]],"event":[[0,0]],"find":[[13,-9]]},
  props=[prop("cider_press",0,-9,1.5),casks(-9,-8),casks(9,-7,90),casks(12,5,30),bench(-6,9),prop("trestle_table",3,9,.6,0,[1.2,0],True)]+posts((-12,12),(-2,)),
  ground=BOARDS(17),lights=[(0,-7,6)])
place("lofts",["barn","landmark"],22,{"fire":[0,15],"fight":[[0,3,9],[-3,-8,5]],"event":[[0,0]],"find":[[17,8]]},
  masses=[("building",[(-18,-6),(-11,-6),(-11,4),(-18,4)]),("building",[(11,-8),(18,-8),(18,2),(11,2)])],
  props=[prop("ladder_lean",-10.4,0,.3,90),prop("ladder_lean",10.4,-3,.3,270),bin_(0,-14),hay(-9,11),hay(9,11)]+posts((-6,6),(-10,8)),
  ground=BOARDS(21),lights=[(-10.4,2.6,5),(10.4,.6,5)],mirror=False)
place("tithe_room",["barn","landmark"],22,{"fire":[-15,9],"fight":[[-2,4,8]],"event":[[0,-6.6],[2,-9.6],[10,6]],"find":[[-14,-10]]},
  walls=[(-10,-15,10,-15,.9),(-10,-15,-10,-7,.9),(10,-15,10,-7,.9),(-10,-7,-2.4,-7,.9),(2.4,-7,10,-7,.9)],
  props=[prop("tithe_table",-5,-11.4,.7,0,[1.6,0],True),sacks(7,-12.6),brazier(12,-3),hay(15,2),hay(14,-7),lantern(-3.6,-5.8),lantern(3.6,-5.8)]+posts((-9,9),(10,)),
  ground=BOARDS(21)+[("chaff",{"circle":[9,1,7]})],lights=[(-3.6,-6,6),(3.6,-6,6)],mirror=False)
place("back_door",["barn","end"],15,{"fire":[-2,9],"fight":[[-4,0,6]],"exit":[[10.4,0,1.8]],"event":[[2,0]],"find":[[-8,-8]]},
  props=[prop("barn_door",11,-3.8,.5,90),prop("barn_door",11,3.8,.5,90),prop("trough",3,-9,.6),lantern(7,-5)],
  walls=[(11.4,-12,11.4,-4.4,.9),(11.4,4.4,11.4,12,.9)],
  ground=BOARDS(14))
place("winnowing",["barn","side"],16,{"fire":[-10,7],"fight":[[0,1,8]],"event":[[0,0]],"find":[[11,-8]]},
  props=[prop("winnow_fan",-6,-8,.8),prop("winnow_fan",6,-8,.8),sacks(-11,-2),hay(11,4),flails(0,-11)]+posts((-5,5),(6,)),
  ground=BOARDS(15)+[("chaff",{"circle":[0,0,8]})])
place("corn_bins",["barn","side"],17,{"fire":[0,11],"fight":[[0,3,7]],"event":[[0,0]],"find":[[0,-13]]},
  props=[bin_(-9,-3),bin_(-3,-3),bin_(5,-3),bin_(-6,-10),bin_(6,-10),bin_(11,-4,90),sacks(-11,7),sacks(11,7)],
  ground=BOARDS(16))

# ---- The threshing hill: three terraces and his floor -------------------------------------------------------
def tw(*w): return (*w,1.0)
place("hill_foot",["hill","start"],16,{"start":[-6,1],"fire":[-7,-5],"exit":[[-12,1,1.4]],"fight":[[8,2,5]],"event":[[3,-4]],"find":[[4,10]]},
  props=[post(-11.4,-1.8),post(-11.4,3.8),prop("plough_broken",1,8,.9,30),hay(8,-9),rowan(-3,11,True),lantern(-3,5.4)],
  walls=[(-13,-12,-13,-2.4,.9),(-13,4.4,-13,12,.9)],
  ground=[("grass",{"circle":[0,0,15]}),("mud",{"wall":[-12,1,15,1,4]})])
place("terrace_low",["hill","open"],21,{"fire":[-15,9],"fight":[[3,4,8],[-5,-9,6]],"event":[[0,0]],"find":[[14,-13]]},
  props=[prop("haycock",-9,10,1.1),hay(12,9),prop("plough_broken",9,-9,.9,120),scarecrow(-11,3,30)],
  walls=[tw(-17,-4,-5,-4),tw(4,-4,17,-4)],
  ground=[("furrow",{"circle":[0,0,20]}),stubble((-13,-15),(-3,-16),(-3,-6),(-13,-6))])
burns([(-13,-15),(-3,-16),(-3,-6),(-13,-6)])
place("terrace_mid",["hill","open"],21,{"fire":[-15,9],"fight":[[0,5,8],[6,-10,6]],"event":[[0,0]],"find":[[-14,-13]]},
  props=[scarecrow(-8,8,10),scarecrow(9,9,-40),scarecrow(0,12,80),prop("rowan_dead",14,2,.5),field_gate(0,-4,0),hay(-12,-10)],
  walls=[tw(-17,-4,-10,-4),tw(-5,-4,-2.4,-4),tw(2.4,-4,8,-4),tw(13,-4,17,-4)],
  ground=[("furrow",{"circle":[0,0,20]})])
place("terrace_high",["hill","open"],21,{"fire":[-15,9],"fight":[[0,4,9]],"event":[[0,0]],"find":[[15,-12]]},
  props=[hay(-9,-9),hay(8,-11),prop("hay_rick",13,8,1.6),scarecrow(-11,6,20),prop("rowan_dead",3,-14,.5)],
  walls=[tw(-17,-3,-7,-6),tw(-1,-6.6,5,-6),tw(10,-4,17,-2)],
  ground=[("chalk",{"circle":[0,0,20]}),stubble((2,2),(12,0),(13,6),(4,8))])
burns([(2,2),(12,0),(13,6),(4,8)])
place("harrow_floor",["hill","end"],25,{"fire":[0,21],"fight":[[0,0,13]],"exit":[[0,-21.4,1.7]],"event":[[0,14],[-8,17]],"find":[[17,14]]},
  props=[hay(-10.5,-15),hay(10.5,-15),post(-3.4,-20.6),post(3.4,-20.6)],
  walls=[(-20,-14,-13,-20,1),(-13,-20,-3.8,-20.6,1),(3.8,-20.6,13,-20,1),(13,-20,20,-14,1),(20,-14,20,10,1),(-20,-14,-20,10,1),(-20,10,-13,17,1),(20,10,13,17,1)],
  ground=[("furrow",{"circle":[0,0,24]}),stubble((-17.5,-12),(-11.5,-12),(-11.5,8),(-17.5,8)),stubble((11.5,-12),(17.5,-12),(17.5,8),(11.5,8))],mirror=False)
burns([(-17.5,-12),(-11.5,-12),(-11.5,8),(-17.5,8)],[(11.5,-12),(17.5,-12),(17.5,8),(11.5,8)])
place("scarecrow_field",["hill","side"],19,{"fire":[-13,8],"fight":[[0,2,8]],"event":[[0,-3]],"find":[[13,-10]]},
  props=[scarecrow(x,z,(x*17+z*5)%90) for x,z in((-9,-7),(-3,-9),(4,-8),(10,-5),(-10,2),(11,5),(-5,11),(5,12))],
  ground=[("furrow",{"circle":[0,0,18]})])
place("dry_well",["hill","side"],16,{"fire":[-10,8],"fight":[[1,3,7]],"event":[[0,-4]],"find":[[10,-8]]},
  props=[prop("village_pump",0,-7,.5),prop("trough",3,-7,.6),prop("boundary_stone",-4,-5,.35),rowan(-9,-8),pollard(10,5)],
  ground=[("grass",{"circle":[0,0,15]}),("mud",{"circle":[0,-5,5]})])
place("last_rick",["hill","side"],17,{"fire":[10,9],"fight":[[0,4,7]],"event":[[0,-3]],"find":[[-11,-9]]},
  props=[rick(-5,-8),rick(1,-9),rick(7,-7),prop("boundary_stone",3,-4.4,.35),prop("ladder_lean",-3,-6,.3),cart(-9,5,20)],
  ground=[("stubble",{"circle":[0,0,16]}),("earth",{"circle":[0,0,7]})])
save("act2")
