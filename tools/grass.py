"""Four tufts of roadside grass, each many scanned ones together, dried by a summer."""
import sys;sys.path.insert(0,sys.path[0])
from bake import *
from PIL import Image
ms=[(n,m) for n in('grass_medium_02','grass_medium_01') for m in load(n) if n=='grass_medium_02' or 'tall' in m['node']]
R=512;at=np.zeros((R,R*4,4),'f4')
for j in range(4):
    parts=[]
    for i in range(46):
        n,m=ms[rng.integers(0,len(ms))];a=rng.random()*6.28;c,s=np.cos(a),np.sin(a);M=np.array([[c,0,s],[0,1,0],[-s,0,c]])
        tall=.42*(.55+.75*rng.random())/m['P'][:,1].max()*(1 if j<3 else .7);k=np.array([tall*.8,tall,tall*.8])
        parts.append(((m['P']*k@M.T+np.array([rng.normal(0,.17),0,rng.normal(0,.12)])).astype('f4'),m['I'],m['UV'].astype('f4'),(m['N']@M.T).astype('f4'),tex(n,m)))
    im,_=render(parts,np.eye(3),np.array([0,.29,0]),.5,.3,R-8,R-8,ss=3);c=im[...,:3]**2.2;l=c.mean(2,keepdims=True);y=np.linspace(0,1,R-8)[:,None,None]
    dry=l/l[im[...,3]>.3].mean()*np.array([.40,.29,.135]);t=np.clip(1.15-y*.75,0,1);im[...,:3]=np.clip((c*1.6*(1-t)+dry*t)*(1.08-.55*y**3),0,1)**(1/2.2);at[4:-4,j*R+4:(j+1)*R-4]=im
    at[:,j*R:(j+1)*R]=bleed(at[:,j*R:(j+1)*R])
Image.fromarray((np.clip(at,0,1)*255+.5).astype('u1')).resize((1536,384),Image.LANCZOS).save(sys.argv[1]+'/grass.webp',quality=75,alpha_quality=85,method=6,exact=True)
