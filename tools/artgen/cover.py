"""Covers: a picture from the game itself (demo scenes cover_night, cover_rook, cover_barn, 1280x720) and the name in the game's own letters.
    python3 cover.py in.png out.png   -> 1920x1080, and out_wide.png 1200x630, out_square.png 1080x1080, out_launcher.png 960x540 (half the first), every pixel of the game a square of pixels
The first and the last keep the outer 8 % at the top and the bottom free of all that matters: launchers show them on cards of 2:1.
docs/cover.png is scripts/render.sh beasts <dir> 1280x720 --area=high_table --at=102,33 --who=cover_night --times=1.0
while the court is cleared round the boss and two laid tables stand beside him, which they don't in the game:
    python3 cover.py court godot/assets/gen/area/high_table/area.json    changes that file; take the picture, then `git checkout` it"""
import json,sys
import numpy as np
from PIL import Image
from kit import D
F=json.load(open(D+'font.json'))['title']; A=Image.open(D+'tex/font.kpng').convert('RGBA')
def word(s):                    # white letters on nothing
    w=sum(F['g'][c][5] for c in s)+4; o=np.zeros((F['line']+6,w),bool); x=2
    for c in s:
        X,Y,W,H,dx,adv=F['g'][c]; g=np.array(A.crop((X,Y,X+W,Y+H)))[...,3]>127; x0=x+dx; o[2:2+H,x0:x0+W]|=g[:o.shape[0]-2]; x+=adv
    ys,xs=np.nonzero(o); return o[ys.min():ys.max()+1,xs.min():xs.max()+1]
def grow(m,n):
    for _ in range(n): q=np.pad(m,1); m=q[1:-1,1:-1]|q[:-2,1:-1]|q[2:,1:-1]|q[1:-1,:-2]|q[1:-1,2:]
    return m
def put(im,x,y,m,top,low):      # gold from above, dark edge, a shadow below
    h,w=m.shape; p=6; M=np.pad(m,p); e=grow(M,2); s=np.roll(e,3,0)|e; Y0,X0=y-p,x-p
    a=np.array(im); r=a[Y0:Y0+h+2*p,X0:X0+w+2*p]; r[s]=(6,6,14); t=np.linspace(0,1,h+2*p)[:,None,None]; c=(np.array(top)*(1-t)+np.array(low)*t); c=np.round(c/255*9)/9*255; r[M]=np.broadcast_to(c,r.shape)[M]
    lit=M&~np.roll(M,1,0); r[lit]=(255,250,226); a[Y0:Y0+h+2*p,X0:X0+w+2*p]=r; return Image.fromarray(a)
def shade(im,band):             # the corners sink into the night, and so does what lies behind the name; in steps with a dither, as everywhere
    a=np.array(im).astype(float); h,w=a.shape[:2]; y,x=np.mgrid[0:h,0:w]; B=np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])/16
    d=np.clip(np.hypot((x-w/2)/(w*.62),(y-h*.56)/(h*.70))-.62,0,1)*1.1+np.clip(1-(y-band*.35)/(band*1.1),0,1)*.62; k=np.floor(np.clip(d,0,.86)*7+B[y%4,x%4])/7; return Image.fromarray((a*(1-k[...,None])+np.array((6,6,16))*k[...,None]).astype(np.uint8))
def cover(src,W,H,k,z,cx=.5,cy=.5,top=12):       # k: pixels of one game pixel; z: how large the letters are, top: how far down they begin, in game pixels
    im=Image.open(src).convert('RGB'); im=im.resize((im.width//2,im.height//2),0); w,h=-(-W//k),-(-H//k); x=int((im.width-w)*cx); y=int((im.height-h)*cy); im=im.crop((x,y,x+w,y+h)); m=np.kron(word('Knellwake'),np.ones((z,z),bool))
    im=shade(im,m.shape[0]+6+top); im=put(im,(w-m.shape[1])//2,top,m,(255,236,160),(232,120,44)); return im.resize((w*k,h*k),0).crop((0,0,W,H))
def half(im): return im.resize((im.width//2,im.height//2),Image.BOX)      # three pixels become one and a half: the letters stay whole, the picture is averaged
def court(path):                # for the cover only: nothing in the way, and two of the three tables laid and lit, as far from him as the picture goes
    d=json.load(open(path)); x0,z0=102,33; near=lambda p: isinstance(p[0],str) and abs(p[1]-x0)<8 and -7<p[2]-z0<6 and p[0].startswith(('br_','angel'))
    for k in ('place','props','breaks'): d[k]=[p for p in d[k] if not near(p)]
    for q in (-1,1):
        x,z=x0+4.75*q,z0-2.6; d['place']+=[[m,x,z,-12*q,1.,1.,1.,0] for m in ('trestle','trestle_laid')]; d['lights'].append({'p':[x,1.9,z+.5],'r':2.6,'s':1.6,'k':1})
    json.dump(d,open(path,'w'))
if __name__=='__main__':
    if sys.argv[1]=='court': sys.exit(court(sys.argv[2]))
    s,o=sys.argv[1:3]; cx=float(sys.argv[3]) if len(sys.argv)>3 else .5; b=o[:-4]
    cover(s,1920,1080,3,2,.5,.5,33).save(o); cover(s,1200,630,2,2,cx,.35).save(b+'_wide.png'); cover(s,1080,1080,3,2,cx,.5).save(b+'_square.png')
    half(cover(s,1920,1080,3,2,.5,.5,33)).save(b+'_launcher.png')
