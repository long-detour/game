"""A fir's twigs: each one of the scan's becomes a folded card with a photographed spray of needles on
it, where and how it grew."""
import numpy as np,cv2
import scipy.sparse as sp,scipy.sparse.csgraph as cg
from scipy.spatial import cKDTree
# The four large sprays in the scan's photograph: its box, and where the stem begins, in parts of 500.
BOXES=[((95,18,213,158),153),((326,18,471,186),405),((152,198,323,390),242),((317,225,480,416),395)]
def pictures(photo,R,normals=None):
    """Four tiles of `R` pixels: the spray's foot in the middle below. And how wide each is for its height.
    With `normals`, those in place of the colours."""
    k=photo.shape[1]/500;tiles=[];wide=[]
    for (x0,y0,x1,y1),foot in BOXES:
        half=max(foot-x0,x1-foot);c=np.zeros((int((y1-y0)*k),int(2*half*k),3),'f4');at=int((half-(foot-x0))*k);cut=photo[int(y0*k):int(y1*k),int(x0*k):int(x1*k),:3]
        h=min(c.shape[0],cut.shape[0]);w=min(c.shape[1]-at,cut.shape[1]);c[:h,at:at+w]=cut[:h,:w]
        n=c.shape[0];c[int(n*.72):,:int(c.shape[1]*.28)]=0;c[int(n*.72):,int(c.shape[1]*.72):]=0;c[:,:3]=0;c[:,-3:]=0  # others' twigs
        a=np.clip((c.max(2)-.05)/.10,0,1)[...,None]
        if normals is not None: c[:h,at:at+w]=normals[int(y0*k):int(y1*k),int(x0*k):int(x1*k),:3][:h,:w]
        c=cv2.resize(np.dstack([c*a,a]),(R,R),interpolation=cv2.INTER_AREA if c.shape[0]>R else cv2.INTER_CUBIC)
        a=np.clip(c[...,3:],0,1);tiles.append(np.dstack([np.clip(c[...,:3]/np.maximum(a,1e-3),0,1),a]));wide.append(2*half/(y1-y0))
    return tiles,wide
def stems(P,I,branches):
    """Foot and tip of each twig, the longest first."""
    n,l=cg.connected_components(sp.coo_matrix((np.ones(len(I)*2),(np.r_[I[:,0],I[:,1]],np.r_[I[:,1],I[:,2]])),(len(P),)*2),directed=False)
    size=np.bincount(l[I[:,0]],minlength=n);o=np.argsort(l,kind='stable');b=np.searchsorted(l[o],np.arange(n+1));wood=cKDTree(branches);out=[]
    for i in np.where(size>20)[0]:
        q=P[o[b[i]:b[i+1]]];m=q.mean(0);ax=np.linalg.svd(q-m,full_matrices=False)[2][0];t=(q-m)@ax;ends=[q[t<np.percentile(t,8)].mean(0),q[t>np.percentile(t,92)].mean(0)]
        if wood.query(ends[1])[0]<wood.query(ends[0])[0]: ends=ends[::-1]
        out.append((*ends,np.linalg.norm(ends[1]-ends[0])))
    return sorted(out,key=lambda s:-s[2])
def cards(found,many,wide,rng,longer=1.95):
    """For each: its corners (left, foot and tip in the middle, right), and which picture. Folded along the
    stem, the needles' sides hanging."""
    step=len(found)/many;out=[]
    for k in range(many):
        foot,tip,long_=found[int(k*step)];ax=(tip-foot)/max(long_,1e-6);L=np.clip(long_*longer,.22,.75);foot=foot-ax*L*.12;tip=foot+ax*L
        right=np.cross(ax,[0,1.,0]);right/=np.linalg.norm(right)+1e-6;up=np.cross(right,ax);roll=rng.normal(0,.35);r=right*np.cos(roll)+up*np.sin(roll);u=np.cross(r,ax)
        j=int(rng.integers(0,4));w=L*wide[j]*.5*(1 if rng.random()<.5 else -1);hang=-u*abs(w)*.38*np.sign(u[1]+1e-6)
        out.append((j,[(foot-r*w+hang,0,1),(foot,.5,1),(foot+r*w+hang,1,1),(tip-r*w+hang,0,0),(tip,.5,0),(tip+r*w+hang,1,0)]))
    return out
