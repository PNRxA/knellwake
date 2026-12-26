#!/usr/bin/env python3
"""Numbers for the review. measure.py crawl <frames>  |  flash <frames>  |  still <frames>  |  reads <picture rendered with --reads>  |  colours <picture>
crawl: neighbouring frames of `tour --pan` are laid over each other at the best whole-pixel shift; what still differs crawls.
flash (on averages of 40 px squares, so that a scrolling floor does not count): a change counts where relative luminance moves by 10% or more while the darker state is below 0.8 (as in WCAG 2.3.1).
still: the same squares and the same tenth, but they count only if they differ from the same place in the world, too: the picture 1 (or 3) before is first moved by what the camera went.
Pictures of the running game, 16:9, one for each step. Where a number is missing another film begins: nothing is compared across it."""
import sys,glob
import numpy as np
from PIL import Image
def rgb(f): return np.asarray(Image.open(f).convert('RGB'))
def lum(a): a=a.astype(np.float32)/255; a=np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); return a@np.array([.2126,.7152,.0722],np.float32)
mode,p=sys.argv[1:3]; F=sorted(glob.glob(p+'/f??????.png')); N=[int(f[-10:-4]) for f in F]; new=[k>0 and N[k]!=N[k-1]+1 for k in range(len(F))]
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
        y=area(f); mean.append(y.mean())
        if new[k]: ref=y.copy(); sign[:]=0; share.append(0); continue
        d=y-ref; hit=(np.abs(d)>=.10)&(np.minimum(y,ref)<.8); sw[k]=hit&(np.sign(d)!=sign); sign=np.where(hit,np.sign(d),sign).astype(int); ref=np.where(hit,y,ref); share.append(hit.mean())
    n=30; c=np.cumsum(sw.astype(np.int16),0); per=(c[n:]-c[:-n]) if len(F)>n else c[-1:]; worst=max((q>6).mean() for q in per); m=np.array(mean)
    print(f'largest share changing by >=10% luminance between two pictures: {max(share)*100:.1f}% of the screen; share with more than 3 flashes in a second: {worst*100:.2f}%; mean luminance {m.min():.3f}..{m.max():.3f}, largest step {np.abs(np.diff(m))[~np.array(new[1:])].max():.4f}')
elif mode=='still':
    W=np.outer(np.hanning(230),np.hanning(560)); cut=lambda x:(x[60:290,40:600]-x[60:290,40:600].mean())*W; cells=lambda y:y.reshape(18,20,32,20).mean((1,3))
    def went(a,b): # by phase correlation, up to 45 of 640 pixels
        c=np.fft.fft2(cut(b))*np.conj(np.fft.fft2(cut(a))); c=np.fft.ifft2(c/(abs(c)+1e-9)).real; i,j=np.unravel_index(c.argmax(),c.shape)
        i,j=i-230 if i>115 else i,j-560 if j>280 else j; return (i,j) if max(abs(i),abs(j))<45 else (0,0)
    Y=[]; at=[(0,0)]; out={1:[],3:[]}
    for f,cut_ in zip(F,new):
        if cut_: Y=[]; at=[(0,0)]
        y=lum(np.asarray(Image.open(f).convert('RGB').resize((640,360),Image.BOX)))
        if Y: d=went(Y[-1],y); at.append((at[-1][0]+d[0],at[-1][1]+d[1]))
        Y=Y[-3:]+[y]
        for n in out:
            if len(Y)<=n: continue
            a=Y[-1-n]; i,j=at[-1][0]-at[-1-n][0],at[-1][1]-at[-1-n][1]; H,V=y.shape; m=np.full(y.shape,np.nan,np.float32)
            m[max(0,i):min(H,H+i),max(0,j):min(V,V+j)]=a[max(0,-i):min(H,H-i),max(0,-j):min(V,V-j)]
            q,r,u=cells(y),cells(m),cells(a); out[n].append(((abs(q-r)>=.1)&(abs(q-u)>=.1)&(np.minimum(q,r)<.8)).mean()*100)
    for n,v in out.items(): v=np.array(v); print(f'against {n} before: most {v.max():.1f}% of the screen, over 10% in {(v>10).sum()} of {len(v)} pictures')
