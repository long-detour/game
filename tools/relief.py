"""relief.py OUT [FIR SCAN]: from OUT/NAME.webp, NAME-n.webp: which way each leaf or needle looks (red: right,
green: up) and how much light comes through it (blue: little where many lie on each other).
A fir's come from its scan; for the others, what's brighter in the photograph lies higher."""
import sys,numpy as np,cv2
from PIL import Image
import sprays
out=sys.argv[1];scan=sys.argv[2] if len(sys.argv)>2 else None;S=512
def load(f): return np.asarray(Image.open(f).convert('RGB'),'f4')/255
for name in('pine','fir','birch','shrub','scrub'):
    if name=='fir' and not scan: continue
    im=np.asarray(Image.open(f'{out}/{name}.webp').convert('RGBA').resize((S,S),Image.LANCZOS),'f4')/255;a=np.clip(im[...,3]*1.6,0,1);n=np.zeros((S,S,2),'f4')
    if name=='fir':
        t=f'{scan}/textures/fir_sapling_medium_twigs_';R=S//2;edge=4
        for j,tile in enumerate(sprays.pictures(load(t+'diff_1k.jpg'),R-2*edge,load(t+'nor_gl_1k.jpg'))[0]):
            there=tile[...,3:]>.05;n[(j//2)*R+edge:(j//2+1)*R-edge,(j%2)*R+edge:(j%2+1)*R-edge]=np.where(there,tile[...,:2]*2-1,0)
    else:
        y=cv2.GaussianBlur(im[...,:3].mean(2)*a,(0,0),1.6)/np.maximum(cv2.GaussianBlur(a,(0,0),1.6),.05);y=y/max(y[a>.5].mean(),.01)
        n=np.dstack([-np.gradient(y,axis=1),np.gradient(y,axis=0)])*4.5
    n/=np.maximum(np.linalg.norm(n,axis=2,keepdims=True)/.95,1);n*=(a>.1)[...,None]
    thick=cv2.GaussianBlur(a,(0,0),S/64);through=np.clip(1.25-1.05*thick,.15,1)
    Image.fromarray((np.clip(np.dstack([n*.5+.5,through]),0,1)*255+.5).astype('u1')).save(f'{out}/{name}-n.webp',quality=82,method=6)
    print(name,'slant',np.abs(n[a>.5]).mean().round(2),'through',through[a>.5].mean().round(2))
