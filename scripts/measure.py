#!/usr/bin/env python3
"""Numbers for the review. measure.py crawl <frames>  |  flash <frames>  |  reads <picture rendered with --reads>  |  colours <picture>
crawl: neighbouring frames of `tour --pan` are laid over each other at the best whole-pixel shift; what still differs crawls.
flash (on averages of 40 px squares, so that a scrolling floor does not count): a change counts where relative luminance moves by 10% or more while the darker state is below 0.8 (as in WCAG 2.3.1)."""
import sys,glob
import numpy as np
from PIL import Image
def rgb(f): return np.asarray(Image.open(f).convert('RGB'))
def lum(a): a=a.astype(np.float32)/255; a=np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); return a@np.array([.2126,.7152,.0722],np.float32)
mode,p=sys.argv[1:3]; F=sorted(glob.glob(p+'/f??????.png'))
if mode=='reads':
    a=rgb(p)[:,:,0].astype(int); print(f'texture reads per low-resolution pixel: mean {a.mean():.1f}, median {np.median(a):.0f}, 95% {np.percentile(a,95):.0f}, most {a.max()}{"+" if a.max()>=254 else ""}')
elif mode=='colours': print('colours in the picture:',len(np.unique(rgb(p).reshape(-1,3),axis=0)))
elif mode=='crawl':
    out=[]
    for a,b in zip(F[:-1],F[1:]):
        A,B=rgb(a).astype(int),rgb(b).astype(int); m=24; H,W=A.shape[:2]; diff=lambda dx,dy,s:(np.abs(A[m:H-m:s,m:W-m:s]-B[m+dy:H-m+dy:s,m+dx:W-m+dx:s]).sum(2)>0).mean()
        _,dx,dy=min((diff(dx,dy,7),dx,dy) for dy in range(-8,9) for dx in range(-8,9)); out.append((diff(dx,dy,1)*100,dx,dy))
    d=np.array([o[0] for o in out]); print('pairs',len(d),'shifts',[o[1:] for o in out][:6],'differing pixels %%: median %.3f, worst %.3f'%(np.median(d),d.max())); print(np.round(d,2).tolist())
elif mode=='flash':
    def area(f): y=lum(rgb(f)); H,W=(y.shape[0]//40)*40,(y.shape[1]//40)*40; return y[:H,:W].reshape(H//40,40,W//40,40).mean((1,3))
    y=area(F[0]); ref=y.copy(); sign=np.zeros(y.shape,int); sw=np.zeros((len(F),)+y.shape,bool); mean=[y.mean()]; share=[0]
    for k,f in enumerate(F[1:],1):
        y=area(f); mean.append(y.mean()); d=y-ref; hit=(np.abs(d)>=.10)&(np.minimum(y,ref)<.8); sw[k]=hit&(np.sign(d)!=sign); sign=np.where(hit,np.sign(d),sign).astype(int); ref=np.where(hit,y,ref); share.append(hit.mean())
    n=30; c=np.cumsum(sw.astype(np.int16),0); per=(c[n:]-c[:-n]) if len(F)>n else c[-1:]; worst=max((q>6).mean() for q in per); m=np.array(mean)
    print(f'largest share changing by >=10% luminance between two pictures: {max(share)*100:.1f}% of the screen; share with more than 3 flashes in a second: {worst*100:.2f}%; mean luminance {m.min():.3f}..{m.max():.3f}, largest step {np.abs(np.diff(m)).max():.4f}')
