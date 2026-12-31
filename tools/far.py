"""The far picture of a plant is a picture of its near model, so nobody sees one become the other.
Eight sides, from the south on. Colour, and beside it how far each point is towards us, how open to
the sky, and whether it's wood."""
import numpy as np,cv2
SIDES=8
def card(a,cut=.42): return a>cut
def side(leaf,wood,atlas,yaw,wide,tall,w,h,ss=3):
    """leaf, wood: vertices (rows of ten, as in the .bin) and triangles. Metres `wide` to each side, `tall` from the ground up."""
    W,H=w*ss,h*ss;zb=np.full((H,W),-1e9,'f4');rgb=np.zeros((H,W,3),'f4');more=np.zeros((H,W,2),'f4')
    right=np.array([np.cos(yaw),0,-np.sin(yaw)]);to=np.array([np.sin(yaw),0,np.cos(yaw)]);ah,aw=atlas.shape[:2]
    for k,(V,I) in enumerate((leaf,wood)):
        V=np.asarray(V,'f8');I=np.asarray(I).reshape(-1,3)
        P=V[:,:3];x=(P@right/wide*.5+.5)*W;y=(1-P[:,1]/tall)*H;z=P@to
        for t in I:
            X,Y=x[t],y[t];x0,x1=max(int(X.min()),0),min(int(X.max())+1,W);y0,y1=max(int(Y.min()),0),min(int(Y.max())+1,H)
            d=(Y[1]-Y[2])*(X[0]-X[2])+(X[2]-X[1])*(Y[0]-Y[2])
            if x0>=x1 or y0>=y1 or abs(d)<1e-9: continue
            gy,gx=np.mgrid[y0:y1,x0:x1]+.5
            a=((Y[1]-Y[2])*(gx-X[2])+(X[2]-X[1])*(gy-Y[2]))/d;b=((Y[2]-Y[0])*(gx-X[2])+(X[0]-X[2])*(gy-Y[2]))/d;c=1-a-b
            zz=a*z[t[0]]+b*z[t[1]]+c*z[t[2]];ok=(a>=0)&(b>=0)&(c>=0)&(zz>zb[y0:y1,x0:x1])
            if not ok.any(): continue
            q=np.stack([a[ok],b[ok],c[ok]],1)@V[t]
            if k==0:
                s=atlas[np.clip((q[:,7]*ah).astype(int),0,ah-1),np.clip((q[:,6]*aw).astype(int),0,aw-1)];g=card(s[:,3])
                down,along=np.nonzero(ok);ok=np.zeros_like(ok);ok[down[g],along[g]]=True;col=s[g,:3];mo=np.stack([q[g,8],np.zeros(g.sum())],1);zq=(q[g,:3]@to)
            else: col=q[:,6:9]**(1/2.2);mo=np.stack([np.full(len(q),.75),np.ones(len(q))],1);zq=q[:,:3]@to
            zb[y0:y1,x0:x1][ok]=zq;rgb[y0:y1,x0:x1][ok]=col;more[y0:y1,x0:x1][ok]=mo
    a=(zb>-1e8).astype('f4');sm=lambda x:cv2.resize(x*(a if x.ndim==2 else a[...,None]),(w,h),interpolation=cv2.INTER_AREA)
    al=cv2.resize(a,(w,h),interpolation=cv2.INTER_AREA);n=np.maximum(al,1e-4)
    # averages are of light
    col=np.sqrt(sm(rgb**2)/n[...,None]);deep=np.clip(sm(np.where(a>0,zb,0)/wide)/n*.5+.5,0,1);mo=sm(more)/n[...,None]
    return np.dstack([col,al]),np.dstack([deep,mo,al])
def sheet(leaf,wood,atlas,wide,tall,bleed,rows=384):
    """The colours with their alpha, and what else the shader wants to know at half the size; then half the width of a picture in metres."""
    w=max(int(round(rows*2*wide/tall/16)),6)*16;edge=4;A=[];B=[]
    # an edge of its own, so that sides don't run into each other when small
    wide*=w/(w-2*edge)
    for j in range(SIDES):
        c,d=side(leaf,wood,atlas,j*2*np.pi/SIDES,wide,tall,w,rows)
        A.append(bleed(c));B.append(cv2.resize(bleed(d)[...,:3],(w//2,rows//2),interpolation=cv2.INTER_AREA))
    lay=lambda t:np.vstack([np.hstack(t[:4]),np.hstack(t[4:])])
    return lay(A),lay(B),wide
