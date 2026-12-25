"""Bakes the Universal Animation Library clips (Quaternius, CC0) to godot/assets/gen/clips.kanm: 30 frames/s, only the bones our figures use, i16 quaternions.
Format: 'KANM', u32 header length, json header, then per clip: frames*bones*4 i16 rotations, frames*3 f32 hip positions."""
import json,struct,os
import numpy as np
H=os.path.dirname(os.path.abspath(__file__))+'/'; SRC=H+'../../godot/assets/anim/'; OUT=H+'../../godot/assets/gen/'
SKIP=('A_TPose','Dance','Driving','Sitting','Swim','Pistol','TalkingPhone','ClimbUp','Farm_','Idle_Rail','Yes','PickUp','Interact')
CT={5126:('f4',4),5121:('u1',1),5123:('u2',2),5125:('u4',4)}
clips=[];blob=b'';bones=None
for f in ('UAL1_Standard.glb','UAL2_Standard.glb'):
    b=open(SRC+f,'rb').read(); n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); bin_=b[20+n+8:]; N=j['nodes']
    def acc(i):
        a=j['accessors'][i]; v=j['bufferViews'][a['bufferView']]; t,s=CT[a['componentType']]; k={'SCALAR':1,'VEC3':3,'VEC4':4}[a['type']]; assert v.get('byteStride',s*k)==s*k
        o=v.get('byteOffset',0)+a.get('byteOffset',0); return np.frombuffer(bin_,'<'+t,a['count']*k,o).reshape(-1,k).astype(float)
    par={c:i for i,x in enumerate(N) for c in x.get('children',[])}
    keep=[]
    def walk(i):
        nm=N[i]['name']
        if 'leaf' not in nm and not any(q in nm for q in('index','middle','ring','pinky','thumb')):
            keep.append(i); [walk(c) for c in N[i].get('children',[])]
    walk(next(i for i,x in enumerate(N) if x.get('name')=='root'))
    if bones is None: bones=[dict(name=N[i]['name'],parent=keep.index(par[i]) if par[i] in keep else -1,q=N[i].get('rotation',[0,0,0,1]),p=N[i].get('translation',[0,0,0])) for i in keep]
    else: assert [b_['name'] for b_ in bones]==[N[i]['name'] for i in keep]
    hip=next(i for i in keep if N[i]['name']=='pelvis')
    for a in j['animations']:
        nm=a['name']
        if any(s in nm for s in SKIP) or nm.replace('_Loop','') in [c['name'] for c in clips]: continue
        S=a['samplers']; L=max(j['accessors'][s['input']]['max'][0] for s in S); F=int(round(L*30))+1; T=np.arange(F)/30.
        R=np.zeros((F,len(keep),4)); R[:]=[N[i].get('rotation',[0,0,0,1]) for i in keep]; P=np.tile(N[hip].get('translation'),(F,1)).astype(float)
        for c in a['channels']:
            i=c['target']['node']
            if i not in keep: continue
            t=acc(S[c['sampler']]['input'])[:,0]; v=acc(S[c['sampler']]['output'])
            if c['target']['path']=='rotation':
                for k in range(1,len(v)):
                    if v[k]@v[k-1]<0: v[k]=-v[k]
                q=np.stack([np.interp(T,t,v[:,k]) for k in range(4)],1); R[:,keep.index(i)]=q/np.linalg.norm(q,axis=1,keepdims=True)
            elif c['target']['path']=='translation' and i==hip: P=np.stack([np.interp(T,t,v[:,k]) for k in range(3)],1)
        clips.append(dict(name=nm.replace('_Loop',''),frames=F,loop=nm.endswith('_Loop'),length=round(L,5),at=len(blob)))
        blob+=np.round(R*32767).astype('<i2').tobytes()+P.astype('<f4').tobytes()
h=json.dumps(dict(fps=30,bones=bones,clips=clips)).encode(); h+=b' '*(-len(h)%4)
open(OUT+'clips.kanm','wb').write(b'KANM'+struct.pack('<I',len(h))+h+blob); print(len(bones),'bones',len(clips),'clips',len(blob)//1024,'KB',[c['name'] for c in clips])
