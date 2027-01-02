"""verge.py GLBS OUT [NAME...]: packs the plants beside the road, grown by webgpu-biome, as `tools/scan.py` packs scans.

GLBS has NAME_SEED_LEVEL.glb, as its `plantGlb(species, {seed, day}).file(level)` gives them; `docs/sources.md` says
which day. In OUT/NAME.bin come all plants of a kind as they look nearby, as many light ones for further off, and
a single very light one for where nobody can tell them apart. `tools/single.py` then takes the backs of the leaves out."""
import io,json,struct,sys
import numpy as np
from PIL import Image
from scan import fewer,pack
# Kind: how many different ones.
KINDS={'cowParsley':2,'fireweed':2,'lupin':2,'yarrow':1,'oxeyeDaisy':2,'goldenrod':1,'meadowsweet':1,'stingingNettle':1,'spearThistle':1,'broadDock':1,
 'bilberry':2,'bracken':2,'ladyFern':2,'foxglove':1,'heather':1}
# Triangles at the most: nearby, and further off.
MOST={1:850,2:170}
FAR=56
NUMBERS={5126:'f4',5125:'u4',5123:'u2',5121:'u1'};WIDE={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}
def read(file):
    b=open(file,'rb').read();long=struct.unpack('<I',b[12:16])[0];g=json.loads(b[20:20+long]);b=b[28+long:]
    def view(i): v=g['bufferViews'][i];at=v.get('byteOffset',0);return b[at:at+v['byteLength']]
    def numbers(i):
        a=g['accessors'][i];assert 'byteStride' not in g['bufferViews'][a['bufferView']]
        return np.frombuffer(view(a['bufferView']),NUMBERS[a['componentType']],a['count']*WIDE[a['type']],a.get('byteOffset',0)).reshape(-1,WIDE[a['type']])
    p=g['meshes'][0]['primitives'][0];at=p['attributes']
    mesh=[numbers(at[k]).astype('f4') for k in('POSITION','NORMAL','TEXCOORD_0')]+[numbers(p['indices']).ravel().astype('u4')]
    # How dark each corner is, at its foot and within: 0 to 1, in whole numbers.
    shade=numbers(at['COLOR_0']);shade=shade[:,:3]/(1 if shade.dtype.kind=='f' else np.iinfo(shade.dtype).max)
    return mesh,shade,{i['name'].split('_',1)[1]:Image.open(io.BytesIO(view(i['bufferView']))) for i in g['images']}
if __name__=='__main__':
    glbs,out=sys.argv[1:3]
    for name,many in KINDS.items():
        if sys.argv[3:] and name not in sys.argv[3:]: continue
        body=b'';note=[]
        for level in(1,2):
            for seed in range(1,many+1):
                mesh,shade,pictures=read(f'{glbs}/{name}_{seed}_{level}.glb');mesh[3]=fewer(*mesh,MOST[level],True);body+=pack(*mesh,shade);note.append(len(mesh[3])//3)
        mesh,shade,_=read(f'{glbs}/{name}_1_2.glb');mesh[3]=fewer(*mesh,FAR,True);body+=pack(*mesh,shade);note.append(len(mesh[3])//3)
        open(f'{out}/{name}.bin','wb').write(np.array([many*2+1],'<u4').tobytes()+body)
        color=pictures['color'].convert('RGBA')
        if color.width>512: color=color.resize((512,512*color.height//color.width),Image.LANCZOS)
        w,h=size=color.size
        color.save(f'{out}/{name}.webp',quality=62,alpha_quality=70,method=6,exact=True)
        n=np.asarray(pictures['normal'].convert('RGB').resize((w//2,h//2),Image.LANCZOS));r=np.asarray(pictures['occlusion_roughness'].convert('RGB').resize((w//2,h//2),Image.LANCZOS))
        Image.fromarray(np.dstack([n[...,:2],r[...,1]])).save(f'{out}/{name}_n.webp',quality=62,method=6)
        print(name,*note,size)
