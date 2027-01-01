"""What a warden drinks from: the flask of broth, in the left hand only while it is at the mouth."""
from figures import *
def flask(m):            # held by the neck, its belly away from the hand; +y is where one drinks. Larger than life, or nobody would see it
    m.add(ell((0,-.15,0),(.105,.115,.092)),'leafgold',bias=-.4); m.add(tube([(0,-.04,0),(0,.04,0),(0,.10,0),(0,.120,0)],[.060,.040,.040,.052],8),'leather',bias=2.2)
    m.add(tube([(.104*np.sin(t),-.15,.092*np.cos(t)) for t in np.linspace(0,2*np.pi,15)],[.014]*15,5),'leather',bias=1.2); m.add(tube([(0,.0,-.06),(0,.0,.06)],[.036,.036],6),'red',bias=.4)
if __name__=='__main__': weapon('flask',flask)
