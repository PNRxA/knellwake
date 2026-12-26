"""Draws the 512x512 sprite atlas (cells of 32 px): R = ramp (255 = the instance's), G = level*32, A = mask. Anchor = cell centre (16,16)."""
import numpy as np, json
from PIL import Image
from kit import RAMP, D
A=np.zeros((512,512,4),np.uint8); IDX={}; n=[0]
def put(name,lev,ramp=None):
    """lev: 32x32 float, <0 = empty; ramp: None or 32x32 ints (255 = instance ramp)"""
    i=n[0]; n[0]+=1; IDX.setdefault(name,[]).append(i); y,x=(i//16)*32,(i%16)*32
    A[y:y+32,x:x+32,0]=255 if ramp is None else ramp; A[y:y+32,x:x+32,1]=np.clip(lev,0,6.99)*32; A[y:y+32,x:x+32,3]=(lev>=0)*255
Y,X=np.mgrid[0:32,0:32]; cx=X+.5-16; cy=Y+.5-16           # cy down
E=lambda:np.full((32,32),-1.)
def art(name,rows,ox=None,oy=None,ramps={}):
    """ascii: digits = level, letters through `ramps` {char:(ramp,level)}; placed centred, bottom row at the anchor when oy='b'"""
    h=len(rows);w=max(map(len,rows)); l=E(); r=np.full((32,32),255); x0=16-w//2 if ox is None else ox; y0=(16-h) if oy=='b' else (16-h//2 if oy is None else oy)
    for j,row in enumerate(rows):
        for i,c in enumerate(row):
            if c in ' .': continue
            if c in ramps: r[y0+j,x0+i]=RAMP[ramps[c][0]]; l[y0+j,x0+i]=ramps[c][1]
            else: l[y0+j,x0+i]=int(c)
    put(name,l,r)
rng=np.random.default_rng(5)
def leafs(name,count,R,ln,wd,nleaf,tall=.8):
    for _ in range(count):
        l=E(); order=[]
        for k in range(nleaf):
            a=rng.uniform(0,2*np.pi); q=R*np.sqrt(rng.random()); order.append((q*np.sin(a)*tall,q*np.cos(a)))
        order.sort(reverse=True)          # lower leaves first, upper ones lie on top
        for y,x in order:
            t=rng.uniform(-.5,.5)+ (np.pi*.5 if rng.random()<.35 else 0)+np.arctan2(y+3,x)*.35; u=(cx-x)*np.cos(t)+(cy-y)*np.sin(t); v=-(cx-x)*np.sin(t)+(cy-y)*np.cos(t)
            m=(u/ln)**2+(v/wd)**2<1; base=2.6-(y*.10)-(x*.06)
            l[m]=base; hi=m&(cy-y-.4*(cx-x)*0<-.2); l[hi]=base+1.1; lo=m&~np.roll(m,-1,0); l[lo]=base-.9
        l[l>=0]=np.clip(l[l>=0],.6,5); put(name,l)
leafs('rowan',6,5.2,2.5,1.25,15); leafs('birch',6,4.8,1.6,1.3,17); leafs('bush',4,4.4,2.0,1.2,12)
# berries of the rowan: hanging bunches
art('berry',["  45 "," 4545","45344","3 43 "," 3 3 "],ramps={'5':('red',5.6),'4':('red',4.2),'3':('red',2.6)})
art('berry',[" 45 ","5445","4343"," 3  "],ramps={'5':('red',5.6),'4':('red',4.2),'3':('red',2.6)})
def blades(name,k,h,spread,lo=1.5,hi=4.6,ears=None,ramp=None):
    l=E(); r=np.full((32,32),255 if ramp is None else RAMP[ramp])
    for i in range(k):
        x0=rng.uniform(-spread*.35,spread*.35); hh=h*rng.uniform(.6,1); dx=(x0/spread*2.2+rng.uniform(-.5,.5))*spread*.55; c=rng.uniform(.0,1.)
        for s in range(int(hh)):
            u=s/hh; x=int(np.floor(16+x0+dx*u*u)); y=15-s
            if 0<=x<32 and y>=0: l[y,x]=lo+(hi-lo)*u*(.65+.35*c)+(-.6 if c<.35 else 0)
        if ears: 
            for s in range(ears[1]):
                y=15-int(hh)-s+1; xx=x+(s%2 if s>1 else 0)
                if 0<=y and 0<=xx<32: l[y,xx]=ears[2]+(s%2)*.9; r[y,xx]=RAMP[ears[0]]; 
    put(name,l,r)
for i in range(4): blades('grass',9,7,8,1.6,4.4)
for i in range(3): blades('tall',11,14,11,1.4,5.0,('wheat',4,4.5))
for i in range(3): blades('reed',7,20,9,1.2,4.4,('leather',4,3.4))
def fern(seed):
    l=E(); r=np.random.default_rng(seed)
    for a in (-72,-46,-20,8,34,62,80):
        L=11+r.uniform(-2,2); t=np.radians(a+r.uniform(-6,6)); 
        for s in np.linspace(0,1,26):
            x=np.sin(t)*L*s; y=-np.cos(t)*L*s*1.05+ (s*s)*5.0; w=2.6*(1-s)*min(1,s*5)
            for q in (-1,1):
                for k in range(int(w)+1):
                    px=int(16+x+np.cos(t)*q*k*.8); py=int(14+y+k*.6*(1 if q>0 else .4))
                    if 0<=px<32 and 0<=py<16: l[py,px]=max(l[py,px],1.6+2.6*s+(.9 if q<0 else -.4)-(k==int(w))*.8)
    put('fern',l)
for s in (1,2,3): fern(s)
def heather(seed):
    r=np.random.default_rng(seed); l=E(); rr=np.full((32,32),RAMP['moss'])
    for i in range(15):
        x=r.uniform(-7,7); h=r.uniform(5,11)*(1-abs(x)/14); 
        for s in range(int(h)):
            y=15-s; xx=int(16+x*(.6+.5*s/h)); 
            if s<h*.42: l[y,xx]=1.7+s*.15; 
            else: l[y,xx]=2.2+3.0*(s/h)+r.uniform(-.6,.6); rr[y,xx]=RAMP['heather']; 
            if s>h*.45 and s<h-1 and r.random()<.8: l[y,xx+1]=1.8+2.2*(s/h); rr[y,xx+1]=RAMP['heather']
    put('heather',l,rr)
for s in range(4): heather(s)
art('thistle',[" p Pp  ","pPpPQp ","pPQPPp "," GgGg  ","  gG  p","  g  pPp","g g  Gg ","gGg gg  "," gGgg g "," Ggg gG ","  gGgg  "," gGggg  ","  gG g  "],oy='b',ramps={'p':('heather',3),'P':('heather',4),'Q':('heather',5.4),'g':('grass',2),'G':('grass',4)})
art('mush',["  444  "," 45544 ","3455443","2333332","  665  ","  655  ","  54   "],oy='b',ramps={'4':('gold',3),'5':('gold',5),'3':('gold',2),'2':('gold',1),'6':('bone',5)})
art('flower',["  6 5","6 5 6"," 6 6 ","g g g"," ggg "],oy='b',ramps={'6':('bone',5),'5':('gold',5),'g':('grass',2)})
art('flower',[" 6  5 ","656   "," 6 65 ","g g 6 "," gg g "],oy='b',ramps={'6':('slate',5),'5':('slate',6),'g':('grass',2)})
# ------------------------------------------------------------------ effects
def flame(name,h,w,seed,frames):
    for f in range(frames):
        l=E(); ph=f/frames*2*np.pi; r=np.random.default_rng(seed)
        y=np.maximum(16-Y-.5,0)/h                          # 0 base .. 1 tip
        c=(np.sin(y*4.6-ph)*2.0+np.sin(y*8.5-ph*2+1)*.8)*y*1.5
        W=w*(np.clip(y*5+.35,0,1))*np.clip(1-y,0,1)**.8*(1+.22*np.sin(y*10-ph*2))
        d=1-np.abs(cx-c)/np.maximum(W,.01); m=(d>0)&(Y<16)&(y<1)
        # a tongue that tears off
        ty=.72+((f*.13)%.4); m2=(np.hypot(cx-c-1.5,(y-ty)*h*.55)<1.4+.3*w*.2)&(Y<16); 
        v=np.clip(d,0,1)*1.15*(1.25-y*.9); l[m]=np.select([v[m]>.80,v[m]>.55,v[m]>.33,v[m]>.15],[6.4,5.4,3.6,2.6],1.4); l[m2&~m]=2.6; put(name,l)
flame('flame',16,5.6,1,6); flame('flameS',9,3.2,2,6)
def puff(name,frames,R0,R1,seed):
    """cloud of 4 lobes shaded as one body: light top-left, one mid tone, a dark foot; torn open from below as it dies"""
    r=np.random.default_rng(seed); C=[(-.55,.15,.62),(.5,.2,.58),(.0,-.25,.78),(.05,.35,.6)]
    for f in range(frames):
        u=f/(frames-1); R=R0+(R1-R0)*np.sqrt(u); g=np.full((32,32),-9.)
        for a,b,s_ in C: g=np.maximum(g,1-np.hypot(cx-a*R*.8,cy-b*R*.6+u*2)/(R*s_*(1-.25*max(0,u-.5)*2)))
        m=g>0; l=E(); hx,hy=-.45,-.75; sh=(cx*hx+(cy+u*2)*hy)/R; l[m]=np.where(sh>.38,5.4,np.where(sh>-.32,4.3,3.0))[m]
        if f==0: N=np.zeros((32,32)); [N.__setitem__(slice(None),np.maximum(N,1-np.hypot(cx-r.uniform(-12,12),cy-r.uniform(-12,12))/r.uniform(1.5,3.))) for _ in range(26)]
        # it frays from its foot upwards into flakes; no round holes and no inner lines, or one sees faces in it
        l[m&(g+.5*(1-N)-.35*(cy+u*2)/R<1.75*max(0,u-.22))]=-1
        # and it is dust, not stone: only its core is dense, round that every other pixel, at the end every fourth
        two=((X+Y)%2).astype(bool); four=(X%2==0)&(Y%2==0)
        l[m&(g<.16+.62*u)&two]=-1; l[m&(g<-.35+1.0*u)&~four]=-1
        put(name,l)
puff('dust',6,3.5,9.5,3); puff('dustS',5,2,5,4)
def spk(name,rows): art(name,rows)
spk('dot1',["5"]); spk('dot2',["65","54"]); spk('dot3',[" 5 ","565"," 5 "])
for r_ in (["6"],[" 5 ","565"," 5 "],["  5  ","  6  ","56665","  6  ","  5  "],["   4   ","   5   ","   6   ","4566654","   6   ","   5   ","   4   "],["  4  ","     ","4   4","     ","  4  "]): spk('twinkle',r_)
for r_ in (["54 ","455"," 43"],["55","44"],["555 "," 443"],[" 5","55","43"," 3"]): spk('leaf',r_)
def star(f):
    l=E(); a=np.arctan2(cy,cx); d=np.hypot(cx,cy); r=np.random.default_rng(9); P=[(k*2*np.pi/9+r.uniform(-.25,.25),r.uniform(.62,1.)) for k in range(9)]
    R=[9,15.5,15,14][f]; I=[0,0,6.5,10.5][f]
    for t,s in P:
        da=np.abs((a-t+np.pi)%(2*np.pi)-np.pi); w=(1-d/(R*s))*[3.8,3.4,2.0,1.1][f]; m=(da*d<w)&(d>I); l[m]=np.maximum(l[m],np.where(da*d<w-1.1,6.4,4.3)[m])
    if f<2: q=[5,5.5][f]; l[d<q]=6.4
    put('hit',l)
for f in range(4): star(f)
def splash(f):
    l=E(); u=f/4; 
    for k in range(7):
        t=np.radians(-80+k*160/6); L=5+7*u; x=np.sin(t)*L; y=-np.cos(t)*L*1.1+u*u*10; m=np.hypot(cx-x,(cy-y))<1.7-1.0*u; l[m]=5; m=np.hypot(cx-x*.7,cy-y*.8)<1.2-.8*u; l[m]=4
    m=np.abs(np.hypot(cx,cy*2.2)-(4+9*u))<.8; l[m&(cy>-2)]=5-2*u; put('splash',l)
for f in range(5): splash(f)
def ripple(f):
    l=E(); q=[4,8,12][f]; m=np.abs(np.hypot(cx,cy*2.0)-q)<.9; m&=(np.sin(np.arctan2(cy,cx)*5+f)>-.4-.3*(2-f)); l[m]=5; put('ripple',l)
for f in range(3): ripple(f)
art('eyeL',["45","56"]); 
art('eye_h',["KK","KW","KK"],ramps={'K':('ink',2),'W':('white',6)})
art('foam',["44 4 55","  5 4 "]) ; art('foam',[" 5 44  ","44  5 5"]); art('foam',["5  44 4"," 44   5"])
art('glow2',[" 4 ","464"," 4 "])
art('shard',["6 ","56","45"," 4"]); art('shard',["665","44 "]); art('shard',["5","6","5"]); 
def splat(seed,R):
    """a pool with drops thrown to one side, seen at the slant of the camera"""
    r=np.random.default_rng(seed); g=np.full((32,32),-9.)
    for _ in range(6): a=r.uniform(0,6.28); q=r.uniform(0,.45)*R; g=np.maximum(g,1-np.hypot(cx-q*np.cos(a),(cy-q*np.sin(a)*.6)/.62)/(R*r.uniform(.35,.6)))
    for _ in range(11): a=r.normal(0,.55); q=r.uniform(.8,1.5)*R; e=r.uniform(.7,1.8); g=np.maximum(g,1-np.hypot((cx-q*np.cos(a))/1.6,(cy-q*np.sin(a)*.62))/e)
    l=E(); l[g>0]=2.0; l[(g>0)&~(np.roll(g,1,0)>0)]=3.3; put('splat',l)
for q in (4,5,6): splat(q,9)
# ------------------------------------------------------------------ open country (new cells go at the end)
def stub(seed):
    """cut stalks: short, upright, in a drill"""
    r=np.random.default_rng(seed); l=E()
    for k in range(9):
        x=4+k*3+r.integers(-1,2); h=r.integers(3,7)
        for s_ in range(h): l[15-s_,np.clip(x+(s_>3)*r.integers(-1,2),0,31)]=1.6+s_*.75
        l[15-h,np.clip(x,0,31)]=5.6
    put('stub',l)
for q in range(4): stub(40+q)
def wisp(seed):
    r=np.random.default_rng(seed); l=E()
    for _ in range(3):
        x,y,t=16+r.uniform(-4,4),16+r.uniform(-3,3),r.uniform(-.5,.5)
        for k in range(-5,6): yy=int(y+k*np.sin(t)+.04*k*k); xx=int(x+k*np.cos(t)); l[yy,xx]=4.4+.2*k*.5
    put('straw',l)
for q in range(3): wisp(60+q)
# rooks on the wing (instance ramp = the bird; eye and beak in bone), wings up, level, down, level
R1={'b':('bone',3),'e':('bone',6)}
art('rook',["33       33","343     343"," 344   443 "," 2344 4432 ","  23444432 ","   234432  ","    2333be ","    12222bb","   1122    ","  11       "],ramps=R1)
art('rook',["           ","           ","3333   3333","24444444442"," 2234443322","    3333be ","    22222bb","   1122    ","  11       ","           "],ramps=R1)
art('rook',["           ","           ","           ","    334    "," 23344433be","2334444422b","34432 2333 ","333    333 ","33      33 ","3        3 "],ramps=R1)
art('rook',["           ","           ","3333   3333","24444444442"," 2234443322","    3333be ","    22222bb","   1122    ","  11       ","           "],ramps=R1)
art('perch',["   33  ","  344be","  333bb"," 2443  ","24432  ","2332   "," 221   "," 1b b  "],oy='b',ramps=R1)
art('perch',["       ","   33  ","  344  "," 2433be","24443bb","2332   "," 221   "," 1b b  "],oy='b',ramps=R1)
art('apple',[" g  ","4a5 ","aaa "," 3  "],ramps={'a':('apple',4),'5':('apple',6),'4':('apple',5),'3':('apple',2),'g':('grass',2)})
art('apple',[" g ","45 ","34 "],ramps={'5':('apple',6),'4':('apple',4),'3':('apple',2),'g':('grass',2)})
def smoke(frames=7):
    """a billow as big as a cell: few flat shades, lit from below by what burns there; it frays into flakes from its edge inwards"""
    r=np.random.default_rng(71); C=[(-.42,.10,.50),(.40,.16,.48),(.02,-.30,.56),(-.18,-.12,.52),(.24,-.10,.50),(.0,.32,.44)]; N=np.zeros((32,32))
    for _ in range(26): a,b,q=r.uniform(-15,15),r.uniform(-15,15),r.uniform(2.,4.2); N=np.maximum(N,1-np.hypot(cx-a,cy-b)/q)
    for f in range(frames):
        u=f/(frames-1); R=8.5+6.5*np.sqrt(u); t=.5*u; g=np.full((32,32),-9.); top=np.zeros((32,32))
        for a,b,q in C:
            x,y=(a*np.cos(t)-b*np.sin(t))*R,(a*np.sin(t)+b*np.cos(t))*R; d=1-np.hypot(cx-x,cy-y)/(R*q); hi=d>g; g=np.where(hi,d,g); top=np.where(hi,(cy-y)/(R*q),top)
        m=g>0; l=E(); l[m]=np.where(top<-.30,2.3,np.where(top<.42,1.5,.9))[m]; l[m&(top>.62)&(g<.30)]=3.0+.6*(1-u)
        l[m&(g+.55*(1-N)<1.45*max(0,u-.25))]=-1; l[m&(g<.08+.50*u)&((X+Y)%2).astype(bool)]=-1; put('smoke',l)
smoke()
# loose leaves of a book on the floor: flat, one corner up, turned, crumpled
art('page',["   5555555  ","  53333355  "," 555555555  ","533333555   ","5555555554  "," 344444443  "],oy='b'); art('page',["  44555     "," 55333555   ","553335553355","5555533335  "," 344555555  ","   334443   "],oy='b'); art('page',["55555555555 "," 53333533335","  5555355555","  533335333 ","   34444444 "],oy='b'); art('page',["  555   "," 53355  ","5535345 ","4553554 "," 34443  "],oy='b')
Image.fromarray(A).save(D+'tex/atlas.kpng','PNG'); json.dump(IDX,open(D+'sprites.json','w')); print(n[0],'cells')
# used part of each cell, so that plants need not draw empty card
from PIL import Image as _I; import numpy as _n
_a=_n.array(_I.open(D+'tex/atlas.kpng').convert('RGBA'))[...,3]; _b=[]
for i in range(_a.shape[0]//32*(_a.shape[1]//32)):
    ys,xs=_n.nonzero(_a[i//16*32:i//16*32+32,i%16*32:i%16*32+32]>127); _b.append([int(xs.min()),int(ys.min()),int(xs.max())+1,int(ys.max())+1] if len(xs) else [0,0,0,0])
json.dump(_b[:128],open(D+'boxes.json','w'))
