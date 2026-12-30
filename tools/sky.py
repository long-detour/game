"""The sky photograph, its sun raised to SUN_ELEV and turned to SUN_AZ, and the light it gives things."""
import cv2,numpy as np,sys
from PIL import Image
src,out=sys.argv[1:3];SUN_ELEV=9.0;SUN_AZ=-35.0  # degrees right of -Z
a=cv2.imread(src,-1)[...,::-1];H,W,_=a.shape;l=a.max(2);y,x=np.unravel_index(l.argmax(),l.shape);e0=90-(y+.5)/H*180;a0=(x+.5)/W*360
print('sun',e0,a0)
def src_elev(e):  # inverse of the raise, by table
    s=np.linspace(0,90,4000);up=SUN_ELEV-e0;d=s+up*np.where(s<e0,s/e0,np.clip(1-(s-e0)/35,0,1)**1.5*(1));return np.interp(e,d,s)
def sample(az,el,img=a):  # degrees; az right of -Z
    u=((az-SUN_AZ+a0)%360)/360*img.shape[1];v=(90-src_elev(np.maximum(el,0.15)))/180*img.shape[0]
    return cv2.remap(img,(u-.5).astype('f4'),(v-.5).astype('f4'),cv2.INTER_LINEAR,borderMode=cv2.BORDER_WRAP)
def grade(c):
    # warm the low sky, away from this photograph's cool balance
    return c
w,h=4096,640;t=(np.arange(h)+.5)/h;el=90*(1-t)**1.4;az=(np.arange(w)+.5)/w*360-180
E,A=np.meshgrid(el,az,indexing='ij');im=sample(A,E)
v=im/(1+im);v=np.clip(v,0,.985);Image.fromarray((v**(1/2.2)*255+.5).astype('u1')).save(out+'/sky.webp',quality=88,method=6)
# cubes
small=cv2.resize(np.minimum(a,60),(512,256),interpolation=cv2.INTER_AREA)
sd=np.array([np.sin(np.radians(SUN_AZ))*np.cos(np.radians(SUN_ELEV)),np.sin(np.radians(SUN_ELEV)),-np.cos(np.radians(SUN_AZ))*np.cos(np.radians(SUN_ELEV))])
print('dir to sun',sd)
n=48;gy,gx=np.mgrid[0:n*2,0:n*4];az=(gx+.5)/(n*4)*360-180;el=90-(gy+.5)/(n*2)*180
rad=sample(az,el,small);hz=sample(az,np.full_like(el,3),small);g=np.array([.10,.085,.05])*(.5+.5*rad[:n].mean((0,1)))
gl=hz.mean(1,keepdims=True)*.12+g*1.2;f=np.clip(-el/6,0,1)[...,None];rad=np.where((el<0)[...,None],hz*(1-f)*.6+gl*f+0*rad,rad)
# the sun itself comes as a light, so leave its disc out
D=np.stack([np.sin(np.radians(az))*np.cos(np.radians(el)),np.sin(np.radians(el)),-np.cos(np.radians(az))*np.cos(np.radians(el))],-1).reshape(-1,3)
rad=np.minimum(rad,7).reshape(-1,3);w_=np.cos(np.radians(el)).ravel()
def faces(s):
    v,u=np.mgrid[0:s,0:s];u=(u+.5)/s*2-1;v=(v+.5)/s*2-1;o=np.ones_like(u)
    F=[(o,-v,-u),(-o,-v,u),(u,o,v),(u,-o,-v),(u,-v,o),(-u,-v,-o)];d=np.stack([np.stack(f,-1) for f in F]);d=d/np.linalg.norm(d,axis=-1,keepdims=True);d[...,2]*=-1;return d
def conv(s,power):
    d=faces(s).reshape(-1,3);r=np.zeros_like(d)
    for i in range(0,len(d),512):
        c=np.maximum(d[i:i+512]@D.T,0)
        k=(c if power is None else c**power)*w_;r[i:i+512]=(k@rad)/k.sum(1,keepdims=True)
    return r.reshape(6,s,s,3)
def raw(ims,p):
    # layer by layer, each with its mips
    with open(p,'wb') as f:
        for face in range(6):
            for m in ims: f.write(np.dstack([m[face],np.ones(m.shape[1:3])]).astype('<f2').tobytes())
d=conv(8,None);raw([d],out+'/sky_diffuse.bin')
sz=[64,32,16,8,4,2,1];ims=[]
for i,s in enumerate(sz):
    r=(i/(len(sz)-1));al=max(r*r,.02);ims.append(conv(s,min(2/al**2-2,1500)+1e-3))
raw(ims,out+'/sky_specular.bin')
print('up',d[2].mean((0,1)),'down',d[3].mean((0,1)),'toward -z',d[5].mean((0,1)),'back',d[4].mean((0,1)));print('fog: horizon by angle from the sun',[ (k,sample(np.array([[SUN_AZ+k]]),np.array([[2.5]]),small)[0,0].round(2)) for k in(0,15,30,60,90,135,180)])
