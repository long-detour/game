"""relief.py OUT NAME...: from OUT/NAME.webp, NAME-n.webp: which way each leaf or needle looks (red: right,
green: up) and how much light comes through it (blue: little where many lie on each other).
What's brighter in the photograph lies higher."""
import sys,numpy as np,cv2
from PIL import Image
out=sys.argv[1];S=512;names=sys.argv[2:]
for name in names:
    im=np.asarray(Image.open(f'{out}/{name}.webp').convert('RGBA').resize((S,S),Image.LANCZOS),'f4')/255;a=np.clip(im[...,3]*1.6,0,1);n=np.zeros((S,S,2),'f4')
    y=cv2.GaussianBlur(im[...,:3].mean(2)*a,(0,0),1.6)/np.maximum(cv2.GaussianBlur(a,(0,0),1.6),.05);y=y/max(y[a>.5].mean(),.01)
    n=np.dstack([-np.gradient(y,axis=1),np.gradient(y,axis=0)])*4.5
    n/=np.maximum(np.linalg.norm(n,axis=2,keepdims=True)/.95,1);n*=(a>.1)[...,None]
    thick=cv2.GaussianBlur(a,(0,0),S/64);through=np.clip(1.25-1.05*thick,.15,1)
    Image.fromarray((np.clip(np.dstack([n*.5+.5,through]),0,1)*255+.5).astype('u1')).save(f'{out}/{name}-n.webp',quality=82,method=6)
    print(name,'slant',np.abs(n[a>.5]).mean().round(2),'through',through[a>.5].mean().round(2))
