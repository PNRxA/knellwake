"""The doors that lead from map to map: piers, leaves that swing on their hinges, and the beam that lies across while a way is shut."""
from kit import *
from figures import weapon
from landprops import *
import numpy as np
RNG=np.random.default_rng
def way_pier(m,h=2.75):   # cut stone, a cap, a small roof on it: seen from far off and from every side
    r=RNG(2600); m.add(cube((0,.14,0),(.46,.14,.46),bev=.2),'wall',bias=.6); n=int(round((h-.28)/.29))
    for j in range(n): m.add(cube((r.uniform(-.015,.015),.42+.29*j,0),(.36,.138,.36),bev=.2),'wall',bias=r.choice((-.3,.1,.5)))
    t=.28+.29*n; m.add(cube((0,t+.07,0),(.47,.08,.47),bev=.25),'wall',bias=1.4); m.add(cube((0,t+.22,0),(.33,.09,.33),bev=.3),'wall',bias=1.0); m.add(cube((0,t+.37,0),(.17,.08,.17),bev=.4),'wall',bias=1.6)
def way_leaf(m,h=2.25):   # 2 m wide, hinge at the origin, along +x: planks, three bands of iron, a ring
    for i in range(7): m.add(cube((.145+.285*i,h/2+.04-.02*(i%2),0),(.138,h/2,.07),bev=.2),'wood',bias=(.7,1.5,.3,1.2,.6,1.7,.9)[i])
    for y in (.30,h*.52,h-.18): m.add(cube((.99,y,0),(.98,.055,.10),bev=.2),'iron',bias=1.6); [m.add(ell((x,y,.11),(.035,.035,.03)),'iron',bias=2.4) for x in (.25,.7,1.2,1.7)]
    m.add(tube([(1.78+.10*np.sin(t),h*.42+.10*np.cos(t),.12) for t in np.linspace(0,6.28,11)],[.022]*11,5),'gold',bias=.6); m.add(cube((1.0,h+.05,0),(1.0,.05,.13),bev=.2),'wood',bias=1.9)
def way_beam(m):          # across both leaves, 2 m to each side, with a chain and a lock as large as a loaf
    m.add(cube((0,1.15,.24),(1.95,.12,.09),bev=.2),'wood',bias=2.2); [m.add(cube((x,1.15,.24),(.07,.16,.13),bev=.2),'iron',bias=1.8) for x in (-1.5,-.5,.5,1.5)]
    for q in (1,-1): m.add(tube([(q*.95,1.62,.20),(q*.45,1.28,.36),(0,1.02,.40)],[.04]*3,6),'iron',bias=2.2)
    m.add(cube((0,.86,.42),(.17,.18,.07),bev=.3),'gold',bias=.4); m.add(ell((0,.84,.50),(.035,.06,.02)),'ink')
def way_lintel(m):        # over the leaves from pier to pier, stretched to fit: 1 m to each side
    m.add(cube((0,2.62,0),(1.0,.13,.20),bev=.15),'wood',bias=1.6); m.add(cube((0,2.80,0),(1.04,.05,.30),bev=.2),'wood',bias=2.2)
if __name__=='__main__':
    P=dict(way_pier=way_pier,way_pier_low=lambda m:way_pier(m,1.45),way_leaf=way_leaf,way_leaf_low=lambda m:way_leaf(m,1.15),way_beam=way_beam,way_lintel=way_lintel)
    for n,b in P.items(): weapon(n,b)
