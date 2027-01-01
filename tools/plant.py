"""plant.py SPECIES OUT [SCAN]: SPECIES.webp (four sprays), .bin (the model), -far.webp and -deep.webp (the model from all sides, see far.py).
With SCAN, also a picture there of the scanned plant beside the model."""
import sys;sys.path.insert(0,sys.path[0])
from bake import *
import fast_simplification as fs
import far,sprays
from scipy.spatial import cKDTree
from scipy.cluster.vq import kmeans2
from PIL import Image
S=dict(oak=('jacaranda_tree','',95,1500,1.0,.7),leafy=('tree_small_02','',70,1100,1.0,.62),
 pine=('pine_tree_01','_a_LOD0',190,560,1.0,.9),pine2=('pine_tree_01','_c_LOD0',165,560,1.0,.9),
 fir=('fir_sapling_medium','_b_LOD0',700,500,1.0,.9),fir2=('fir_sapling_medium','_a_LOD0',800,500,1.0,.9),
 shrub=('searsia_lucida','a_LOD0',26,500,1.0,.6),scrub=('wild_rooibos_bush','bush_a',16,200,1.0,.6))
name=sys.argv[1];src,part,K,TR,scale,_=S[name];out=sys.argv[2]
needles='pine' in name or 'fir' in name
ms=[m for m in load(src,part) if 'dead' not in m['mat']['name']]
isleaf=lambda m:any(w in m['mat']['name'] for w in('leaves','twig'))
leaf=[(m['P'].astype('f4'),m['I'],m['UV'].astype('f4'),m['N'].astype('f4'),tex(src,m)) for m in ms if isleaf(m)]
wood=[(m['P'].astype('f4'),m['I'],m['UV'].astype('f4'),m['N'].astype('f4'),tex(src,m)) for m in ms if not isleaf(m)]
L=np.concatenate([p[0] for p in leaf]);sub=L[rng.integers(0,len(L),40000)]
allP=np.concatenate([p[0] for p in leaf+wood]);H=allP[:,1].max();rad=np.abs(allP[:,[0,2]]).max()
ctr=np.array([0,np.percentile(sub[:,1],35),0]);rr=np.array([np.percentile(np.abs(sub[:,i]-ctr[i]),97) for i in range(3)]);rr[[0,2]]=rr[[0,2]].mean()
fir='fir' in name
flat=np.array([1,2.6 if fir else 1.7 if needles else 1.3,1])
cen,lab=kmeans2(sub*flat,24 if fir else K,minit='++',seed=3);cen/=flat;tree=cKDTree(cen*flat)
def frame(c):
    o=np.array([c[0]-0,0,c[2]-0]);o/=np.linalg.norm(o)+1e-6;up=np.array([0,1.,0]);return np.array([o,up,np.cross(o,up)])
ext=[]
for i in range(len(cen)):
    q=(sub[lab==i]-cen[i])@frame(cen[i]).T
    ext.append(np.percentile(np.abs(q),96,axis=0)*1.12 if len(q)>5 else np.zeros(3))
ext=np.array(ext);cnt=np.bincount(lab,minlength=len(cen))
good=np.argsort(-cnt);pick=good[[1,len(cen)//8,len(cen)//5,len(cen)//4]]
# leave out some twigs whole, for sky between them
def thin(I):
    keep={'oak':.5,'leafy':.72,'pine':.6,'pine2':.6}.get(name,1.0);b=np.floor(I[:,0]/dict(oak=1500,leafy=260).get(name,5200)).astype(int);return rng.random(b.max()+1)[b]<keep
R=512;atlas=np.zeros((R*2,R*2,4),'f4')
# a fir's branches lie in layers: most of its cards do, too
top=1 if fir else 3
near=[] if fir else [tree.query(((p[0][p[1][:,0]]))*flat,workers=2)[1] for p in leaf]
for j,i in enumerate([] if fir else pick):
    F=frame(cen[i]);lp=[(p[0],p[1][(n==i)&(thin(p[1]))],*p[2:]) for p,n in zip(leaf,near)]
    fw=[p for p in wood if len(p[1])] if name in('shrub','scrub','leafy') else []
    # wood only near the cluster
    fw=[(p[0],p[1][np.linalg.norm((p[0][p[1][:,0]]-cen[i])/ext[i].max(),axis=1)<.8],*p[2:]) for p in fw]
    e=ext[i];im,_=render(lp+fw,F if j<top else np.array([F[0],F[2],-F[1]]),cen[i],e[0],(e[1] if j<top else e[2]),R-16,R-16,shade=e.max()*(.35 if needles else .28))
    # what's in it, as large as it goes: a card is as wide as its leaves
    e_=.008 if needles else .02;sx,sy=[np.cumsum(im[...,3].sum(k))/im[...,3].sum() for k in(0,1)];x0,x1=np.searchsorted(sx,[e_,1-e_]);y0,y1=np.searchsorted(sy,[e_,1-e_])
    im=np.dstack([im[...,:3]*im[...,3:],im[...,3]]);im=cv2.resize(im[y0:y1+1,x0:x1+1],(R-16,R-16),interpolation=cv2.INTER_AREA);im[...,:3]/=np.maximum(im[...,3:],1e-3)
    yy,xx=np.mgrid[-1:1:(R-16)*1j,-1:1:(R-16)*1j];nz=cv2.resize(rng.random((14,14),'f4'),(R-16,R-16),interpolation=cv2.INTER_CUBIC)*.6+cv2.resize(rng.random((45,45),'f4'),(R-16,R-16),interpolation=cv2.INTER_CUBIC)*.4
    # needles end by themselves; broad leaves would end in a straight line at the card's edge
    wide_,round_=(1.34,6) if needles else (1.12,3)
    im[...,3]*=np.clip((wide_-(np.abs(xx)**round_+np.abs(yy)**round_)**(1/round_)-nz*.42)*14,0,1)
    atlas[(j//2)*R+8:(j//2+1)*R-8,(j%2)*R+8:(j%2+1)*R-8]=im
for y in range(2):
    for x in range(2): atlas[y*R:(y+1)*R,x*R:(x+1)*R]=bleed(atlas[y*R:(y+1)*R,x*R:(x+1)*R])
if fir:
    tiles,wide_s=sprays.pictures(leaf[0][4],R-16)
    for j,t in enumerate(tiles): a=np.zeros((R,R,4),'f4');a[8:-8,8:-8]=t;atlas[(j//2)*R:(j//2+1)*R,(j%2)*R:(j%2+1)*R]=bleed(a)
# these two were scanned in a dry season
atlas[...,:3]*=dict(pine=[1.25,1.42,1.28],scrub=[1.03,1.30,1.35]).get(name,[1,1,1])
im=Image.fromarray((np.clip(atlas,0,1)*255+.5).astype('u1'))
im=im.resize((512,512) if name in('shrub','scrub') else (640,640),Image.LANCZOS)
im.save(f'{out}/{name}.webp',quality=66,alpha_quality=70,method=6,exact=True)
# leaf cards: for each cluster two that stand, across each other, and one that lies
V=[];I=[]
if fir:
    for j,corners in sprays.cards(sprays.stems(leaf[0][0],leaf[0][1],np.concatenate([p[0] for p in wood])),K,wide_s,rng):
        b=len(V)
        for p,u,v in corners:
            q=(p-ctr)/rr;n=q/(np.linalg.norm(q)+1e-6)*.8+np.array([0,.35,0]);n/=np.linalg.norm(n)
            d=min(np.linalg.norm(p[[0,2]])/max(rad*(1-p[1]/H)*1.05,.35),1.1);ao=np.clip(.22+.78*(d**1.5),.15,1)
            V.append([*p,*n,((j%2)+(8+u*(R-16))/R)/2,((j//2)+(8+v*(R-16))/R)/2,ao,.15+.85*np.clip(np.linalg.norm(p[[0,2]])/rad,0,1)*p[1]/H])
        for a,c in((0,1),(1,2)): I+=[b+a,b+c,b+c+3,b+a,b+c+3,b+a+3]
for i in range(0 if fir else K):
    if cnt[i]<len(sub)/K*.12: continue
    F=frame(cen[i]);e=ext[i]*1.05;turn=rng.uniform(0,np.pi)
    for k in range(3):
        if k<(1 if fir else 2):
            a=turn+k*np.pi/2+rng.normal(0,.2);ax=F[0]*np.cos(a)+F[2]*np.sin(a);lean=rng.normal(0,.2);ay=F[1]*np.cos(lean)+np.cross(ax,F[1])*np.sin(lean)
            ex=np.hypot(e[0]*np.cos(a),e[2]*np.sin(a));ey=e[1];j=int(rng.integers(0,top))
        else:
            ax=F[0];lean=(-1 if k==1 else 1)*rng.uniform(.12,.4) if fir else rng.choice([-1,1])*rng.uniform(.15,.45);ay=F[2]*np.cos(lean)+F[1]*np.sin(lean);ex,ey,j=e[0],e[2],int(rng.integers(top,4))
        b=len(V);flip=1 if k<2 or rng.random()<.5 else -1;over=1 if k==2 or rng.random()<.5 else -1
        for u,v in((0,0),(1,0),(1,1),(0,1)):
            p=cen[i]+ax*(u*2-1)*ex*over+ay*(1-v*2)*ey*flip
            q=(p-ctr)/rr;d=np.linalg.norm(q);n=q/(d+1e-6)*.8+np.array([0,.35,0]);n/=np.linalg.norm(n)
            # how open to the sky this is, and how far it sways: far.wesl works out the same
            if fir: d=min(np.linalg.norm(p[[0,2]])/max(rad*(1-p[1]/H)*1.05,.35),1.1)
            ao=np.clip(.28+.72*((d/1.15)**1.6)*(.75+.25*np.clip(q[1]+.4,0,1)),.2,1)
            V.append([*p,*n,((j%2)+(8+u*(R-16))/R)/2,((j//2)+(8+v*(R-16))/R)/2,ao,.15+.85*np.clip(np.linalg.norm(p[[0,2]])/rad,0,1)*p[1]/H])
        I+=[b,b+2,b+1,b,b+3,b+2]
# wood: the biggest pieces, simplified, coloured from the photograph
WV=[];WI=[]
import scipy.sparse as sp,scipy.sparse.csgraph as cg
tot=sum(len(p[1]) for p in wood)
for k,(P,T,UV,N,X) in enumerate(wood):
    q=np.round(P,4);_,inv=np.unique(q,axis=0,return_inverse=True);inv=inv.ravel();first=np.zeros(inv.max()+1,int);first[inv]=np.arange(len(P));t=inv[T];Pw=P[first]
    t=t[(t[:,0]!=t[:,1])&(t[:,1]!=t[:,2])&(t[:,0]!=t[:,2])]
    n,l=cg.connected_components(sp.coo_matrix((np.ones(len(t)*2),(np.r_[t[:,0],t[:,1]],np.r_[t[:,1],t[:,2]])),(len(Pw),)*2),directed=False)
    ar=np.linalg.norm(np.cross(Pw[t[:,1]]-Pw[t[:,0]],Pw[t[:,2]]-Pw[t[:,0]]),axis=1);A=np.bincount(l[t[:,0]],ar,n)
    o=np.argsort(-A);keep=o[:max(1,np.searchsorted(np.cumsum(A[o])/A.sum(),.72)+1)][:60];t=t[np.isin(l[t[:,0]],keep)]
    trunk='trunk' in [m for m in ms if not isleaf(m)][k]['mat']['name'] or len(wood)==1;want=int(TR*(.6 if trunk else .4)) if len(wood)>1 else TR
    vv,ff=fs.simplify(Pw.astype('f4'),t.astype('i4'),target_count=min(want,len(t)-1)) if len(t)>want else (Pw,t)
    if len(ff)>want*1.5:  # it's in shreds: weld it on a grid, finer to coarser, and try again
        for g in(.02,.035,.05,.07,.1):
            q=np.floor(Pw/g).astype(int);_,f1,inv2=np.unique(q,axis=0,return_index=True,return_inverse=True);t2=inv2.ravel()[t]
            t2=t2[(t2[:,0]!=t2[:,1])&(t2[:,1]!=t2[:,2])&(t2[:,0]!=t2[:,2])];t2=np.unique(np.sort(t2,1),axis=0,return_index=True)[1] if 0 else t2
            cnt2=np.bincount(inv2.ravel());pp=np.stack([np.bincount(inv2.ravel(),Pw[:,a])/cnt2 for a in range(3)],1)
            vv,ff=fs.simplify(pp.astype('f4'),t2.astype('i4'),target_count=want,agg=9)
            if len(ff)<want*1.5: break
    used=np.unique(ff);re=np.zeros(len(vv),int);re[used]=np.arange(len(used));vv=vv[used];ff=re[ff]
    near_=cKDTree(P).query(vv,k=12)[1];uv=UV[near_];h,w=X.shape[:2]
    col=(X[(uv[...,1]*h).astype(int)%h,(uv[...,0]*w).astype(int)%w,:3]**2.2).mean(1)
    fn=np.cross(vv[ff[:,1]]-vv[ff[:,0]],vv[ff[:,2]]-vv[ff[:,0]]);nn=np.zeros_like(vv)
    for a in range(3): np.add.at(nn,ff[:,a],fn)
    nn/=np.linalg.norm(nn,axis=1)[:,None]+1e-9;b=len(WV)
    for p,n,cc in zip(vv,nn,col): WV.append([*p,*n,cc[0],cc[1],cc[2],.12*p[1]/H])
    WI+=(ff+b).ravel().tolist()
if fir:
    # A young tree's trunk, for a tall one: thicker, most of all at the foot.
    for v in WV:
        r=np.hypot(v[0],v[2])
        if r<.22: k=1.45+1.1*np.exp(-v[1]/.35);v[0]*=k;v[2]*=k
if name=='pine':
    # Its crown is heavy, and an old one is tall: a thicker trunk, most of all at the foot.
    for v in WV:
        k=.08*min(max(1-v[1]/H,0),1);v[0]+=v[3]*k;v[2]+=v[5]*k
import struct
with open(f'{out}/{name}.bin','wb') as f:
    f.write(struct.pack('<7f',H,0,0,ctr[1],rr[0],rr[1],rad))
    for v,i in((V,I),(WV,WI)):
        f.write(struct.pack('<2I',len(v),len(i)));f.write(np.array(v,'<f4').tobytes());f.write(np.array(i,'<u2' if len(v)<65536 else '<u4').tobytes())
A,wide,tall=far.make(name,out,bleed)
print(name,'H',H,'rad',rad,'leaf tris',len(I)//3,'wood tris',len(WI)//3,os.path.getsize(f'{out}/{name}.webp')//1000,'KB',os.path.getsize(f'{out}/{name}.bin')//1000,'KB')
if len(sys.argv)>3:
    w=A.shape[1]//4;h=A.shape[0]//4;rows=[]
    u1=lambda a:Image.fromarray((np.clip(a,0,1)*255+.5).astype('u1'))
    for j in(0,3):
        s_,_=render(leaf+wood,look(j*np.pi/8),np.array([0,tall/2,0]),wide,tall/2,w,h,dens=4,shade=max(rad,H/2)*.10);m=A[j//4*h:(j//4+1)*h,j%4*w:(j%4+1)*w]
        print('covered, scan and model',s_[...,3].mean().round(3),m[...,3].mean().round(3),'colour',(s_[...,:3]*s_[...,3:]).sum((0,1))/s_[...,3].sum(),(m[...,:3]*m[...,3:]).sum((0,1))/m[...,3].sum())
        rows+=[s_,m]
    p=np.hstack(rows);p=p[...,:3]*p[...,3:]+np.array([.75,.8,.9])*(1-p[...,3:]);u1(p).save(sys.argv[3])
