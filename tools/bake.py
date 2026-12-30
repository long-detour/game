"""Turns Poly Haven's scanned trees into a few hundred triangles and photographs of their twigs."""
import sys,os,numpy as np,cv2,json
sys.path.insert(0,sys.path[0])
from gl import load
rng=np.random.default_rng(7)
def tex(n,m):
    # by the material's own image
    g=json.load(open(f'{n}/{n}.gltf'));t=m['mat']['pbrMetallicRoughness']['baseColorTexture']['index']
    return cv2.imread(f'{n}/'+g['images'][g['textures'][t]['source']]['uri'],-1)[...,::-1].astype('f4')/255 if not m['mat'].get('alphaMode') else np.dstack([cv2.imread(f'{n}/'+g['images'][g['textures'][t]['source']]['uri'])[...,::-1].astype('f4')/255]*1+[np.ones((1024,1024),'f4')])
def render(parts,R,c,hw,hh,res_w,res_h,ss=2,dens=5,shade=None):
    """parts: (P,I,UV,N,tex). Orthographic, looking along -z of R's frame. Returns rgba u1-ish floats."""
    W,H=res_w*ss,res_h*ss;px=2*hw/W
    zb=np.full(W*H,-1e9,'f4');rgb=np.zeros((W*H,3),'f4');nb=np.zeros((W*H,3),'f4')
    for P,I,UV,N,T in parts:
        Q=((P-c)@R.T).astype('f4');A,B,C=Q[I[:,0]],Q[I[:,1]],Q[I[:,2]]
        keep=(np.maximum(np.maximum(A[:,0],B[:,0]),C[:,0])>-hw)&(np.minimum(np.minimum(A[:,0],B[:,0]),C[:,0])<hw)&(np.maximum(np.maximum(A[:,1],B[:,1]),C[:,1])>-hh)&(np.minimum(np.minimum(A[:,1],B[:,1]),C[:,1])<hh)
        I=I[keep];A,B,C=A[keep],B[keep],C[keep]
        if len(I)==0: continue
        ar=np.linalg.norm(np.cross(B-A,C-A),axis=1)/2
        k=rng.poisson(ar/px**2*dens*.6)+1
        for lo in range(0,len(I),400000):
            t=np.repeat(np.arange(lo,min(len(I),lo+400000)),k[lo:lo+400000])
            u,v=rng.random(len(t),'f4'),rng.random(len(t),'f4');f=u+v>1;u[f]=1-u[f];v[f]=1-v[f];w=1-u-v
            p=A[t]*w[:,None]+B[t]*u[:,None]+C[t]*v[:,None]
            x=((p[:,0]+hw)/px).astype(int);y=((hh-p[:,1])/px).astype(int);ok=(x>=0)&(x<W)&(y>=0)&(y<H)
            t,u,v,w,z=t[ok],u[ok],v[ok],w[ok],p[ok,2];q=y[ok]*W+x[ok]
            uv=UV[I[t,0]]*w[:,None]+UV[I[t,1]]*u[:,None]+UV[I[t,2]]*v[:,None]
            hT,wT=T.shape[:2];cs=T[(uv[:,1]*hT).astype(int)%hT,(uv[:,0]*wT).astype(int)%wT,:3]
            if T.shape[2]==4:  # a photo on black: black is see-through
                g=cs.max(1)>.09;t,u,v,w,z,q,cs=t[g],u[g],v[g],w[g],z[g],q[g],cs[g]
            o=np.argsort(z,kind='stable');q,z,t,u,v,w,cs=q[o],z[o],t[o],u[o],v[o],w[o],cs[o]
            # last write wins, so nearest is kept
            last=np.full(W*H,-1,'i8');last[q]=np.arange(len(q));s=last[last>=0]
            s=s[z[s]>zb[q[s]]];q,t,u,v,w=q[s],t[s],u[s],v[s],w[s];zb[q]=z[s];rgb[q]=cs[s]
            n=(N[I[t,0]]*w[:,None]+N[I[t,1]]*u[:,None]+N[I[t,2]]*v[:,None])@R.T;n*=np.where(n[:,2:]<0,-1,1);nb[q]=n
    a=(zb>-1e8).astype('f4')
    if shade is not None:
        # Leaves deeper in than those around them get less light: `shade` metres in, about a third.
        A=a.reshape(H,W);Z=np.where(A>0,zb.reshape(H,W),0).astype('f4');k=np.zeros((H,W),'f4')
        for r,wt in((max(3,H//80),.45),(max(5,H//22),.55)):
            r=r|1;near=cv2.dilate(np.where(A>0,Z,-1e4).astype('f4'),np.ones((r,r),'u1'));near=cv2.blur(np.where(near<-1e3,Z,near),(r,r));k+=wt*np.clip((near-Z)/shade,0,1.6)
        rgb*=(np.exp(-1.05*k)*1.18).ravel()[:,None]
    def dn(x): return x.reshape(H,ss,W//ss//1,ss,-1) if 0 else cv2.resize(x.reshape(H,W,-1),(res_w,res_h),interpolation=cv2.INTER_AREA)
    al=dn(a);col=dn(rgb*a[:,None])/np.maximum(al,1e-4)[...,None]
    return np.dstack([col,al]),dn(zb.reshape(-1,1)*a[:,None])/np.maximum(al,1e-4)
def bleed(im,it=40):
    """Colour under the see-through parts, so edges have no halo in the mips."""
    a=im[...,3:];c=im[...,:3]*a;w=a.copy();out=c/np.maximum(w,1e-4);done=w[...,0]>.05
    for r in (3,7,15,31,63,127,255):
        cb=cv2.blur(c,(r,r));wb=cv2.blur(w,(r,r)).reshape(w.shape);f=(~done)&(wb[...,0]>1e-4);out[f]=(cb/np.maximum(wb,1e-5))[f];done|=f
    out[~done]=c.sum((0,1))/w.sum();return np.dstack([out,a[...,0]])
def save(p,im): cv2.imwrite(p,(np.clip(im[...,[2,1,0,3]] if im.shape[2]==4 else im[...,::-1],0,1)*255+.5).astype('u1'))
def look(yaw,pitch=0):
    c,s=np.cos(yaw),np.sin(yaw);Y=np.array([[c,0,-s],[0,1,0],[s,0,c]]);c,s=np.cos(pitch),np.sin(pitch)
    return np.array([[1,0,0],[0,c,-s],[0,s,c]])@Y
