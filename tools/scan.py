"""scan.py SCANS OUT: packs Poly Haven's scans for the roadside, each set as OUT/NAME.bin (its models,
fewer triangles), NAME.webp (colour, and where there's leaf) and NAME_n.webp (normal x and y, roughness).

NAME.bin: how many models; for each how many corners and how many indices, its size (half width, lowest and
highest point), then corners of 16 bytes (place as 3 x i16 of the size, 2 bytes of its shade, normal as 3 x i8, 1 more of its shade, place in the
photograph as 2 x u16 of `FOLD` turns), then the indices as u16. The shade is red, green and blue, and all 0 where a model has none."""
import json,sys
import numpy as np
import ctypes
import meshoptimizer as mo
from meshoptimizer import simplifier
from PIL import Image
FOLD=4.0
# After their models come as many simple ones, for further off: a plant's has a quarter, a stone's a sixth.
# These are never looked at from near by, and have none.
ALWAYS=('barrel_03','old_tyre')
# The library doesn't say what its function takes.
_p,_z,_f=ctypes.c_void_p,ctypes.c_size_t,ctypes.c_float
simplifier.lib.meshopt_simplifyWithAttributes.argtypes=[_p,_p,_z,_p,_z,_z,_p,_z,_p,_z,_p,_z,_f,ctypes.c_uint,_p]
simplifier.lib.meshopt_simplifyWithAttributes.restype=_z
def mat(seed):
    """Instead of one model: many small ones, in a piece of turf."""
    return seed,('medium','small','seedling','dead')
# Set: (size of its pictures, [(part of the model's name, triangles)], leaves?)
SETS={
 'rock_moss_set_01':(1024,[('rock01',1500),('rock02',1500),('rock03',900),('rock04',1500),('rock05',1800),('rock06',1200)],False),
 'rock_09':(512,[('',1400)],False),
 'namaqualand_boulder_04':(512,[('',1600)],False),
 'dead_tree_trunk_02':(512,[('',1100)],False),
 'dead_tree_trunk':(512,[('',700)],False),
 'tree_stump_01':(512,[('',1000)],False),
 'dry_branches_medium_01':(512,[('_a',700),('_b',700),('_c',700)],False),
 'fern_02':(512,[('_a',480),('_b',480)],True),
 'shrub_03':(512,[('_a',520),('_b',520),('_c',420),('_d',420)],True),
 'grass_medium_01':(1024,[('tall_a',290),('tall_b',310),('tall_c',340),('mid_b',360),('large_a',520)],True),
 'barrel_03':(512,[('',900)],False),
 'old_tyre':(512,[('',1100)],False),
 'grass_bermuda_01':(512,[mat(1),mat(2),mat(3)],True),
}
def load(folder,name):
    g=json.load(open(f'{folder}/{name}.gltf'));b=np.fromfile(f"{folder}/{g['buffers'][0]['uri']}",'u1')
    def acc(i):
        a=g['accessors'][i];v=g['bufferViews'][a['bufferView']]
        t={5126:'f4',5125:'u4',5123:'u2',5121:'u1'}[a['componentType']];k={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}[a['type']]
        at=v.get('byteOffset',0)+a.get('byteOffset',0);return np.frombuffer(b[at:at+a['count']*k*np.dtype(t).itemsize].tobytes(),t).reshape(-1,k)
    for n in g['nodes']:
        if 'mesh' not in n: continue
        P,N,T,I=[],[],[],[];first=0
        for p in g['meshes'][n['mesh']]['primitives']:
            A=p['attributes'];x=acc(A['POSITION'])*np.array(n.get('scale',[1,1,1]),'f4');P.append(x);N.append(acc(A['NORMAL']));T.append(acc(A['TEXCOORD_0']));I.append(acc(p['indices']).ravel().astype('u4')+first);first+=len(x)
        yield n['name'],np.concatenate(P).astype('f4'),np.concatenate(N).astype('f4'),np.concatenate(T).astype('f4'),np.concatenate(I)
    uri=lambda part:next((f"{folder}/{i['uri']}" for i in g['images'] if part in i['uri']),None)
    load.pictures=[uri(p) for p in('_diff_','_nor_gl_','_rough_','_arm_')]
def fewer(P,N,T,I,most,leaves):
    I=np.ascontiguousarray(I)
    if len(I)//3<=most: return I
    out=np.zeros_like(I)
    if leaves:
        # Whole leaves go, and those left grow: thinning each one would only tear it.
        k=mo.simplify_with_attributes(out,I,P,np.hstack([N,T]).astype('f4'),np.array([.3,.3,.3,1,1],'f4'),target_index_count=most*3,target_error=.25,options=mo.SIMPLIFY_PRUNE)
    else: k=mo.simplify_with_attributes(out,I,P,np.hstack([N,T]).astype('f4'),np.array([.5,.5,.5,1,1],'f4'),target_index_count=most*3,target_error=.5)
    return out[:k]
def lighter(P,N,T,I,most,leaves):
    J=fewer(P,N,T,I,most,leaves)
    if len(J)//3<most*1.3: return J
    # Twigs and splinters don't melt together by the rules: from further off, nobody sees them broken.
    out=np.zeros_like(I);return out[:mo.simplify_sloppy(out,np.ascontiguousarray(I),P,target_index_count=most*3,target_error=.5)]
def pack(P,N,T,I,C=None):
    used,I=np.unique(I,return_inverse=True);P,N,T=P[used],N[used],T[used]
    mid=(P.max(0)+P.min(0))/2;P=P-np.array([mid[0],0,mid[2]],'f4');half=np.abs(P).max()
    T=T-np.floor(T.min(0));assert len(P)<65536 and T.max()<FOLD,(len(P),T.max())
    v=np.zeros(len(P),[('p','<i2',4),('n','i1',4),('t','<u2',2)])
    v['p'][:,:3]=np.round(P/half*32767);v['n'][:,:3]=np.round(N/np.linalg.norm(N,axis=1,keepdims=True).clip(1e-6)*127);v['t']=np.round(T/FOLD*65535)
    if C is not None:
        b=v.view('u1').reshape(-1,16);b[:,[6,7,11]]=np.round(C[used].clip(0,1)*255)
    I=I.astype('<u2').ravel();return np.array([len(v),len(I)],'<u4').tobytes()+np.array([half,P[:,1].min(),P[:,1].max()],'<f4').tobytes()+v.tobytes()+I.tobytes()+b'\0'*(len(I)%2*2)
def alpha(folder,size,rgb):
    """The scans' leaves lie on black, or have their shape in a picture of its own."""
    import glob
    own=glob.glob(f'{folder}/textures/*alpha*')
    if own: return np.asarray(Image.open(own[0]).convert('L').resize((size,size),Image.LANCZOS),'f4')/255
    a=np.asarray(rgb.convert('RGB'),'f4').max(2)/255
    return np.clip((a-.05)/.06,0,1)
def bleed(c,a):
    """Colour under what's see-through, so that no black comes in from there in the smaller copies."""
    w=a[...,None].copy();c=c*w;out=c.copy();have=w.copy()
    for _ in range(9):
        h,l=c.shape[:2];pad=lambda x:np.pad(x,((0,h%2),(0,l%2),(0,0)),'edge')
        c,w=pad(c),pad(w);c=(c[::2,::2]+c[1::2,::2]+c[::2,1::2]+c[1::2,1::2]);w=(w[::2,::2]+w[1::2,::2]+w[::2,1::2]+w[1::2,1::2])
        k=out.shape[0]//c.shape[0];C=np.repeat(np.repeat(c,k,0),k,1);W=np.repeat(np.repeat(w,k,0),k,1);f=(have[...,0]<.5)&(W[...,0]>.05)
        out[f]=C[f]/W[f];have[f]=1
    solid=a>=.5;out[solid]=(out/np.maximum(a,.01)[...,None])[solid];return out
def turf(seed,kinds,models,wide=.62,many=32):
    r=np.random.default_rng(seed);small=[m for m in models if any(k in m[0] for k in kinds)];few=[m for m in small if 'seedling' in m[0]];small=[m for m in small if 'seedling' not in m[0]]
    Ps,Ns,Ts,Is=[],[],[],[];first=0
    for i in range(many):
        _,P,N,T,I=(few if i<1 else small)[r.integers(len(few if i<1 else small))];a=r.random()*6.283;c,s=np.cos(a),np.sin(a);R=np.array([[c,0,s],[0,1,0],[-s,0,c]],'f4')
        d=wide*np.sqrt((i+.5)/many);b=i*2.39996+r.random()*.6;mid=(P.max(0)+P.min(0))/2*np.array([1,0,1])
        Ps.append((P-mid)@R.T*(1.5+r.random()*.9)*(1.15-.4*d/wide)+np.array([np.cos(b)*d,0,np.sin(b)*d]));Ns.append(N@R.T);Ts.append(T);Is.append(I+first);first+=len(P)
    return 'turf',np.concatenate(Ps).astype('f4'),np.concatenate(Ns).astype('f4'),np.concatenate(Ts).astype('f4'),np.concatenate(Is)
def pictures(out,name,size,leaves,folder):
    diff,nor,rough,arm=load.pictures;im=Image.open(diff);small=lambda f:np.asarray(Image.open(f).convert('RGB').resize((size,size),Image.LANCZOS),'f4')/255
    c=small(diff)
    if leaves:
        a=alpha(folder,size,im.resize((size,size),Image.LANCZOS));c=np.dstack([bleed(c,a),a])
    Image.fromarray((np.clip(c,0,1)*255+.5).astype('u1')).save(f'{out}/{name}.webp',quality=78,alpha_quality=80,method=6,exact=True)
    n=small(nor);r=small(rough)[...,0] if rough else small(arm)[...,1]
    o=Image.fromarray((np.dstack([n[...,:2],r])*255+.5).astype('u1'));o.resize((size//2,)*2,Image.LANCZOS).save(f'{out}/{name}_n.webp',quality=80,method=6)
if __name__=='__main__':
    scans,out=sys.argv[1:3]
    for name,(size,wanted,leaves) in SETS.items():
        if len(sys.argv)>3 and name not in sys.argv[3:]: continue
        folder=f'{scans}/{name}';models=list(load(folder,name));body=b'';k=0;note=[]
        for part,most in wanted:
            if isinstance(part,int): found=[turf(part,most,models)];most=10**6
            else: found=[m for m in models if part in m[0]]
            if not found: print('  none with',part,[m[0] for m in models]);continue
            _,P,N,T,I=found[0];spare=[] if k==0 else spare
            # A stone sits in the ground, it doesn't stand on it.
            if ('rock' in name or 'boulder' in name) and P[:,1].min()>-.15*P[:,1].max(): P=P-np.array([0,.4*P[:,1].max(),0],'f4')
            J=fewer(P,N,T,I,most,leaves);body+=pack(P,N,T,J);k+=1;spare+=[pack(P,N,T,lighter(P,N,T,I,most//(4 if leaves else 6),leaves))] if name not in ALWAYS else [];note.append(f'{len(I)//3}>{len(J)//3}')
        body+=b''.join(spare);k+=len(spare)
        open(f'{out}/{name}.bin','wb').write(np.array([k],'<u4').tobytes()+body);pictures(out,name,size,leaves,folder);print(name,k,len(body)//1000,'kB',*note)
