"""plant.py SPECIES: assets/plants/SPECIES.webp (left: four sprays; right: the plant from four sides) and .bin"""
import sys;sys.path.insert(0,sys.path[0])
from bake import *
import fast_simplification as fs
from scipy.spatial import cKDTree
from scipy.cluster.vq import kmeans2
from PIL import Image
S=dict(oak=('jacaranda_tree','',95,2200,1.0,.7),leafy=('tree_small_02','',70,1500,1.0,.62),
 pine=('pine_tree_01','_a_LOD0',120,1000,1.0,.9),pine2=('pine_tree_01','_c_LOD0',105,950,1.0,.9),
 shrub=('searsia_lucida','a_LOD0',26,500,1.0,.6),scrub=('wild_rooibos_bush','bush_a',16,200,1.0,.6))
name=sys.argv[1];src,part,K,TR,scale,_=S[name];out=sys.argv[2]
ms=[m for m in load(src) if part in m['node'] and 'dead' not in m['mat']['name']]
isleaf=lambda m:any(w in m['mat']['name'] for w in('leaves','twig'))
leaf=[(m['P'].astype('f4'),m['I'],m['UV'].astype('f4'),m['N'].astype('f4'),tex(src,m)) for m in ms if isleaf(m)]
wood=[(m['P'].astype('f4'),m['I'],m['UV'].astype('f4'),m['N'].astype('f4'),tex(src,m)) for m in ms if not isleaf(m)]
L=np.concatenate([p[0] for p in leaf]);sub=L[rng.integers(0,len(L),40000)]
allP=np.concatenate([p[0] for p in leaf+wood]);H=allP[:,1].max();rad=np.abs(allP[:,[0,2]]).max()
ctr=np.array([sub[:,0].mean(),np.percentile(sub[:,1],35),sub[:,2].mean()]);rr=np.array([np.percentile(np.abs(sub[:,i]-ctr[i]),97) for i in range(3)])
flat=np.array([1,1.7 if 'pine' in name else 1.3,1])
cen,lab=kmeans2(sub*flat,K,minit='++',seed=3);cen/=flat;tree=cKDTree(cen*flat)
def frame(c):
    o=np.array([c[0]-0,0,c[2]-0]);o/=np.linalg.norm(o)+1e-6;up=np.array([0,1.,0]);return np.array([o,up,np.cross(o,up)])
ext=[]
for i in range(K):
    q=(sub[lab==i]-cen[i])@frame(cen[i]).T
    ext.append(np.percentile(np.abs(q),96,axis=0)*1.12 if len(q)>5 else np.zeros(3))
ext=np.array(ext);cnt=np.bincount(lab,minlength=K)
good=np.argsort(-cnt);pick=good[[1,K//8,K//5,K//4]]
# leave out some twigs whole, for sky between them
def thin(I):
    keep={'oak':.5,'leafy':.72,'pine':.42,'pine2':.42}.get(name,1.0);b=np.floor(I[:,0]/dict(oak=1500,leafy=260).get(name,5200)).astype(int);return rng.random(b.max()+1)[b]<keep
R=512;atlas=np.zeros((R*2,R*4,4),'f4')
near=[tree.query(((p[0][p[1][:,0]]))*flat,workers=2)[1] for p in leaf]
for j,i in enumerate(pick):
    F=frame(cen[i]);lp=[(p[0],p[1][(n==i)&(thin(p[1]))],*p[2:]) for p,n in zip(leaf,near)]
    fw=[p for p in wood if len(p[1])] if name in('shrub','scrub','leafy') else []
    # wood only near the cluster
    fw=[(p[0],p[1][np.linalg.norm((p[0][p[1][:,0]]-cen[i])/ext[i].max(),axis=1)<.8],*p[2:]) for p in fw]
    e=ext[i];im,_=render(lp+fw,F if j%2==0 else np.array([F[0],F[2],-F[1]]),cen[i],e[0],(e[1] if j%2==0 else e[2]),R-16,R-16,shade=e.max()*(.35 if 'pine' in name else .28))
    yy,xx=np.mgrid[-1:1:(R-16)*1j,-1:1:(R-16)*1j];nz=cv2.resize(rng.random((14,14),'f4'),(R-16,R-16),interpolation=cv2.INTER_CUBIC)*.6+cv2.resize(rng.random((45,45),'f4'),(R-16,R-16),interpolation=cv2.INTER_CUBIC)*.4
    im[...,3]*=np.clip((1.12-(np.abs(xx)**3+np.abs(yy)**3)**(1/3)-nz*.42)*14,0,1)
    atlas[(j//2)*R+8:(j//2+1)*R-8,(j%2)*R+8:(j%2+1)*R-8]=im
views=[]
hw=max(rad,H/2)*1.02;c=np.array([0,hw-.02*H,0])
for j in range(4):
    # darker inside: the sun and sky reach the outside
    im,_=render(leaf+wood,look(j*np.pi/2),c,hw,hw,R-8,R-8,dens=4,shade=hw*.10)
    atlas[(j//2)*R+4:(j//2+1)*R-4,(2+j%2)*R+4:(3+j%2)*R-4]=im
for y in range(2):
    for x in range(4): atlas[y*R:(y+1)*R,x*R:(x+1)*R]=bleed(atlas[y*R:(y+1)*R,x*R:(x+1)*R])
im=Image.fromarray((np.clip(atlas,0,1)*255+.5).astype('u1'))
im=im.resize((1024,512) if name in('shrub','scrub') else (1536,768),Image.LANCZOS)
im.save(f'{out}/{name}.webp',quality=72,alpha_quality=80,method=6,exact=True)
# leaf cards: a crossed pair for each cluster
V=[];I=[]
for i in range(K):
    if cnt[i]<len(sub)/K*.12: continue
    F=frame(cen[i]);e=ext[i]*(1.05 if 'pine' not in name else np.array([1.12,1.2,1.12]))
    for pair in range(2):
        j=int(rng.integers(0,2))*2+pair;ax,ay=F[0],(F[1] if pair==0 else F[2])
        tilt=rng.normal(0,.22) if 'pine' not in name else (rng.choice([-1,1])*rng.uniform(.15,.6));nrm=F[2] if pair==0 else F[1];ay=ay*np.cos(tilt)+nrm*np.sin(tilt)
        ey=e[1] if pair==0 else e[2];b=len(V);flip=1 if pair==0 or rng.random()<.5 else -1
        for u,v in((0,0),(1,0),(1,1),(0,1)):
            p=cen[i]+ax*(u*2-1)*e[0]+ay*(1-v*2)*ey*flip
            n=(p-ctr)/rr;d=np.linalg.norm(n);n=n/(d+1e-6);n=n*.8+np.array([0,.35,0]);n/=np.linalg.norm(n)
            # how open to the sky this is, and how far it sways
            ao=np.clip(.28+.72*(np.linalg.norm((p-ctr)/rr/1.15)**1.6)*(.75+.25*np.clip((p[1]-ctr[1])/rr[1]+.4,0,1)),.2,1)
            V.append([*p,*n,((j%2)+(8+u*(R-16))/R)/4,((j//2)+(8+v*(R-16))/R)/2,ao,.15+.85*np.clip(np.linalg.norm(p[[0,2]])/rad,0,1)*p[1]/H])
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
import struct
with open(f'{out}/{name}.bin','wb') as f:
    f.write(struct.pack('<7f',H,hw,*ctr,rad,0))
    for v,i in((V,I),(WV,WI)):
        f.write(struct.pack('<2I',len(v),len(i)));f.write(np.array(v,'<f4').tobytes());f.write(np.array(i,'<u2' if len(v)<65536 else '<u4').tobytes())
print(name,'H',H,'rad',rad,'leaf tris',len(I)//3,'wood tris',len(WI)//3,os.path.getsize(f'{out}/{name}.webp')//1000,'KB',os.path.getsize(f'{out}/{name}.bin')//1000,'KB')
