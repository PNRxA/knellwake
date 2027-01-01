"""Tiny modelling kit: solids with one ramp id per part, rigid or blended bone weights. Writes godot/assets/gen/mesh/<name>.kmsh."""
import numpy as np, json, os, zlib
HERE=os.path.dirname(os.path.abspath(__file__))+'/'
D=HERE+'../../godot/assets/gen/'
RAMP=json.load(open(D+'ramps.json'))
YS=1.2; EYE=np.array([0,.64,.768375]); MOON=np.array([-.42,.78,-.46])
# The dice of an area come from its name. One that got a new name keeps those it was made with, or everything in it would stand elsewhere.
def dice(name): return {'high_table':3041674567,'low_chapel':280495332}.get(name) or zlib.crc32(name.encode())
def rx(a): a=np.radians(a);c,s=np.cos(a),np.sin(a);return np.array([[1,0,0],[0,c,-s],[0,s,c]])
def ry(a): a=np.radians(a);c,s=np.cos(a),np.sin(a);return np.array([[c,0,s],[0,1,0],[-s,0,c]])
def rz(a): a=np.radians(a);c,s=np.cos(a),np.sin(a);return np.array([[c,-s,0],[s,c,0],[0,0,1]])
def rot(e): return ry(e[1])@rx(e[0])@rz(e[2])
def grid(nu,nv,wrap=True):
    f=[]
    for j in range(nv-1):
        for i in range(nu if wrap else nu-1):
            a=j*nu+i;b=j*nu+(i+1)%nu;f+=[[a,b,a+nu],[b,b+nu,a+nu]]
    return np.array(f)
def ell(c,r,e=(0,0,0),pw=2.0,nu=16,nv=11,cut=None):
    """(super)ellipsoid; pw>2 boxier"""
    th=np.linspace(0,2*np.pi,nu,endpoint=False); ph=np.linspace(-np.pi/2,np.pi/2,nv)
    if cut is not None: ph=np.linspace(np.arcsin(cut[0]),np.arcsin(cut[1]),nv)
    P,T=np.meshgrid(ph,th,indexing='ij'); d=np.stack([np.cos(P)*np.cos(T),np.sin(P),np.cos(P)*np.sin(T)],-1).reshape(-1,3)
    k=(np.abs(d)**pw).sum(1)**(-1/pw); v=d*k[:,None]*np.array(r)
    return v@rot(e).T+np.array(c),grid(nu,nv)
def tube(pts,rad,nu=8,flat=1.0,up=(0,0,1)):
    """round tube through points, radii per point (tapers to a tip with 0), flat = squash along `up`"""
    pts=np.array(pts,float); rad=np.array(rad,float)*np.ones(len(pts)); n=len(pts); V=[]
    for i in range(n):
        t=pts[min(i+1,n-1)]-pts[max(i-1,0)]; t/=np.linalg.norm(t)+1e-9; u=np.array(up,float); u-=t*(u@t)
        if np.linalg.norm(u)<1e-3: u=np.array([1.,0,0]); u-=t*(u@t)
        u/=np.linalg.norm(u); w=np.cross(t,u)
        for k in range(nu):
            a=2*np.pi*k/nu; V.append(pts[i]+rad[i]*(np.cos(a)*w+np.sin(a)*u*flat))
    V+= [pts[0],pts[-1]]; F=[list(x) for x in grid(nu,n)]
    for k in range(nu): F.append([n*nu,(k+1)%nu,k]); F.append([n*nu+1,(n-1)*nu+k,(n-1)*nu+(k+1)%nu])
    return np.array(V),np.array(F)
def cap(a,b,ra,rb,nu=10):
    a=np.array(a,float);b=np.array(b,float);t=(b-a)/(np.linalg.norm(b-a)+1e-9)
    s=[-1,-.7,0]; e=[0,.7,1]
    return tube([a+t*ra*k for k in s]+[b+t*rb*k for k in e],[ra*.05,ra*.71,ra,rb,rb*.71,rb*.05],nu)
def box(c,r,e=(0,0,0),bev=.18):
    v,f=ell((0,0,0),r,(0,0,0),pw=2/bev if bev<1 else 2,nu=16,nv=11); return v@rot(e).T+np.array(c),f
def cube(c,r,e=(0,0,0),bev=.18):
    """a cut stone with softened edges: 56 vertices (box() has 176); for everything that is built of many"""
    r=np.array(r,float); b=min(bev*.22,.12)*2; g=[-1,-1+b,1-b,1]; idx={};V=[];F=[]
    def vid(i,j,k):
        if (i,j,k) not in idx:
            p=np.array([g[i],g[j],g[k]]); n=sum(x in(0,3) for x in (i,j,k)); p=p*(1-(.16*b if n==2 else .32*b if n==3 else 0)); idx[(i,j,k)]=len(V); V.append(p*r)
        return idx[(i,j,k)]
    for ax in range(3):
        for s_ in (0,3):
            for u in range(3):
                for v in range(3):
                    q=[]
                    for du,dv in ((0,0),(1,0),(1,1),(0,1)): t=[0,0,0]; t[ax]=s_; t[(ax+1)%3]=u+du; t[(ax+2)%3]=v+dv; q.append(vid(*t))
                    if s_==0: q=q[::-1]
                    F+=[[q[0],q[1],q[2]],[q[0],q[2],q[3]]]
    return np.array(V)@rot(e).T+np.array(c),np.array(F)
def slab(poly,th,c=(0,0,0),e=(0,0,0),bevel=.0):
    """polygon in x,y extruded along z (hard edges); bevel>0 makes a sharpened blade section"""
    poly=np.array(poly,float); n=len(poly); m=poly.mean(0); V=[];F=[]
    def tri(*p): b=len(V); V.extend(p); F.append([b,b+1,b+2])
    top=[np.array([*p,th]) for p in (m+(poly-m)*(1-bevel))]; bot=[np.array([*p,-th]) for p in (m+(poly-m)*(1-bevel))]; mid=[np.array([*p,0]) for p in poly]
    ct=np.array([*m,th]);cb=np.array([*m,-th])
    for i in range(n):
        j=(i+1)%n; tri(ct,top[i],top[j]); tri(cb,bot[j],bot[i])
        tri(top[i],mid[i],mid[j]);tri(top[i],mid[j],top[j]);tri(mid[i],bot[i],bot[j]);tri(mid[i],bot[j],mid[j])
    return np.array(V)@rot(e).T+np.array(c),np.array(F)
def skirt(rings,nu=20,open_=None):
    """rings = [(y, rx, rz, cz)], elliptical; open_ = (a0,a1) degrees range kept (0 = front +z)"""
    a=np.linspace(0,2*np.pi,nu,endpoint=False) if open_ is None else np.radians(np.linspace(open_[0],open_[1],nu))
    V=[[r[1]*np.sin(t),r[0],r[2]*np.cos(t)+(r[3] if len(r)>3 else 0)] for r in rings for t in a]
    return np.array(V,float),grid(nu,len(rings),open_ is None)
class Model:
    def __init__(s,name,leg=1.0,arm=1.0):
        s.name=name;s.V=[];s.N=[];s.U=[];s.B=[];s.W=[];s.F=[];s.parts=[];s.n=0;s.skinned=True
        R=json.load(open(HERE+'rest.json')); s.bones=[b for b in R if 'leaf' not in b and not any(q in b for q in ('index','middle','ring','pinky','thumb'))]
        s.part='body'; s.fit=None
    def add(s,shape,ramp,bone='pelvis',bias=0.,part=None,w=None,flat=False,M=None):
        v,f=shape; v=np.array(v,float)
        if M is not None: v=v@np.array(M[0]).T+np.array(M[1])
        if s.fit: v=s.fit(v,bone)
        if flat: v=v[f].reshape(-1,3); f=np.arange(len(v)).reshape(-1,3)
        fn=np.cross(v[f[:,1]]-v[f[:,0]],v[f[:,2]]-v[f[:,0]]); c=v.mean(0)
        n=np.zeros_like(v)
        for k in range(3): np.add.at(n,f[:,k],fn)
        n/=np.linalg.norm(n,axis=1,keepdims=True)+1e-9
        if ((v-c)*n).sum()<0: n=-n; f=f[:,::-1]
        s.V.append(v);s.N.append(n); s.U.append(np.tile([RAMP[ramp],bias],(len(v),1)))
        b=np.zeros((len(v),4),int);wt=np.zeros((len(v),4)); 
        if w is None: b[:,0]=s.bones.index(bone);wt[:,0]=1
        else:
            for i,p in enumerate(v):
                for k,(bn,ww) in enumerate(w(p)): b[i,k]=s.bones.index(bn);wt[i,k]=ww
        s.B.append(b);s.W.append(wt)
        s.parts.append([part or s.part,bone,s.n_i(),len(f)*3]); s.F.append(f+s.n); s.n+=len(v)
    def n_i(s): return int(sum(len(f) for f in s.F)*3)
    def save(s,cull=False):
        """KMSH1: json header, then quantised arrays (positions u16 in the box, normals i8, ramp u8, bias i8/16, bones and weights u8, indices u16/u32).
        cull: drop triangles that neither the fixed camera nor the moon can see (only for things that are never turned).
        cull='eye': only what the camera can see, turned by up to 14 degrees or mirrored (something else throws the shadow); equal corners are kept once. A number: the same, turned by so many degrees."""
        V=np.concatenate(s.V);N=np.concatenate(s.N);U=np.concatenate(s.U);B=np.concatenate(s.B);W=np.concatenate(s.W);F=np.concatenate(s.F).astype(np.int64); parts=s.parts
        if cull:
            Q=V*(1,YS,1); fn=np.cross(Q[F[:,1]]-Q[F[:,0]],Q[F[:,2]]-Q[F[:,0]]); s_=np.sign((fn*N[F].mean(1)).sum(1)); fn*=s_[:,None]; fn/=np.linalg.norm(fn,axis=1,keepdims=True)+1e-12
            F=F[(fn@EYE>.01)|((fn@MOON>.01) if cull is True else (fn@ry(14 if cull=='eye' else cull).T@EYE>.01)|(fn@ry(-14 if cull=='eye' else -cull).T@EYE>.01))]; F=F[(V[F][:,:,1].max(1)>-.02)]; parts=[]
        else: F=F[np.linalg.norm(np.cross(V[F[:,1]]-V[F[:,0]],V[F[:,2]]-V[F[:,0]]),axis=1)>1e-12] if not s.skinned else F
        used,inv=np.unique(F,return_inverse=True); 
        if len(used)<len(V): V,N,U,B,W=V[used],N[used],U[used],B[used],W[used]; F=inv.reshape(F.shape)
        if cull and cull is not True:
            _,one,inv=np.unique(np.round(np.concatenate([V*2000,N*60,U*16],1)).astype(int),axis=0,return_index=True,return_inverse=True); V,N,U,B,W=V[one],N[one],U[one],B[one],W[one]; F=inv.reshape(-1)[F]
        lo=V.min(0);hi=V.max(0);sc=np.maximum(hi-lo,1e-6); sk=s.skinned
        h=json.dumps(dict(nv=len(V),ni=int(F.size),lo=[round(float(x),5) for x in lo],size=[round(float(x),5) for x in sc],bones=s.bones if sk else [],parts=parts if sk else [])).encode(); h+=b' '*(-len(h)%4)
        with open(D+f'mesh/{s.name}.kmsh','wb') as o:
            o.write(b'KMSH'+np.array([len(h)],'<u4').tobytes()+h)
            o.write(np.round((V-lo)/sc*65535).astype('<u2').tobytes()); o.write(np.round(N*127).astype('i1').tobytes()); o.write(U[:,0].astype('u1').tobytes()); o.write(np.clip(np.round(U[:,1]*16),-127,127).astype('i1').tobytes())
            if sk:
                w=np.round(W/np.maximum(W.sum(1,keepdims=True),1e-9)*255).astype(int); w[:,0]+=255-w.sum(1); o.write(B.astype('u1').tobytes()); o.write(w.astype('u1').tobytes())
            o.write(F.astype('<u2' if len(V)<65536 else '<u4').tobytes())
        print(f'{s.name:14s}{len(V):7d} v{len(F):7d} t')

def crag(seed,r,n=11,rough=.16,nu=26,nv=17):
    """cut stone: a ball planed down by random faces; returns verts, faces, face normals, radial function"""
    g=np.random.default_rng(seed); r=np.array(r,float); N_=g.normal(size=(n,3)); N_[:3]=[[0,1,.25],[-.8,.5,.6],[.5,.35,.9]]; N_/=np.linalg.norm(N_,axis=1,keepdims=True); h=g.uniform(1-rough*2.0,1-rough*.4,n)
    def rad(d): 
        q=d@N_.T; return np.minimum(1,np.where(q>.05,h/np.maximum(q,.05),9).min(-1))
    v,f=ell((0,0,0),(1,1,1),nu=nu,nv=nv); d=v/np.linalg.norm(v,axis=1,keepdims=True); v=d*rad(d)[:,None]*r
    return v,f,lambda d:(d/np.linalg.norm(d,axis=-1,keepdims=True))*rad(d/np.linalg.norm(d,axis=-1,keepdims=True))[...,None]*r
def add_crag(m,c,r,seed,bias=-.5,moss=.5,cracks=1,e=(0,0,0),rough=.16,lichen=.15,n=11):
    g=np.random.default_rng(seed+500); v,f,fn=crag(seed,r,n,rough); v=v@rot(e).T; ct=v[f].mean(1); nn=np.cross(v[f[:,1]]-v[f[:,0]],v[f[:,2]]-v[f[:,0]]); nn/=np.linalg.norm(nn,axis=1,keepdims=True)+1e-9; nn*=np.sign((nn*ct).sum(1))[:,None]
    s=min(r); w=g.normal(size=(4,3))*2.2/max(r); fld=np.sin(ct@w[0]+1)+np.sin(ct@w[1])+.6*np.sin(ct@w[2]*2.1); hi=(nn[:,1]*1.6+ct[:,1]/r[1]*.5+fld*.33); ms=hi>2.35-moss*1.5; lc=(~ms)&(np.sin(ct@w[3]*2.3+2)+.6*np.sin(ct@w[1]*3.1)>1.6-lichen*2.2)
    for k,(ra,b) in ((0,('stone',bias)),(1,('moss',bias*.4-.2)),(2,('lichen',bias-.2))):
        q=[(~ms)&(~lc),ms,lc][k]
        if q.any(): m.add((v+np.array(c)+(nn.mean(0)*0),f[q]),ra,bias=b,flat=True)
    for _ in range(cracks):
        a=g.uniform(-.7,.7); d=np.array([np.sin(a),.75,np.cos(a)]); P=[]
        for k in range(6): P.append((fn(d[None])[0]*1.005)@rot(e).T+np.array(c)); d=d+np.array([g.uniform(-.22,.22),-.26,0])
        m.add(tube(P,[.014,.02,.02,.018,.016,.008],5),'ink',bias=1)
