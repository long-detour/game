"""twigs: the thin boughs that a light model leaves out. A tree of webgpu-trees has leaves up to three metres above
its highest wood, and in an open crown they'd hang in the air. Every group of leaves without wood near it gets a
twig, from the nearest wood or the nearest twig before it, rather from below than from above. Only in the upper
crown, where there's sky behind them: further down the leaves hide where they hang."""
import numpy as np
REACH,WIDE,UPPER=.6,.7,.62  # metres from wood that need no twig; a group's radius; how high in the crown it begins
THICK,THIN=.055,.022  # metres, at the trunk and at the ends

def groups(centres):
    """Middles of leaves that are near each other, the densest first."""
    left=centres;out=[]
    while len(left):
        near=(np.linalg.norm(left[:,None]-left[None],axis=2)<WIDE).sum(1);c=left[near.argmax()]
        mine=np.linalg.norm(left-c,axis=1)<WIDE;out.append(left[mine].mean(0));left=left[~mine]
    return np.array(out)

def company(P):
    """Which leaves (four corners each) aren't alone: one spray by itself above the crown looks like a bird."""
    c=P.reshape(-1,4,3).mean(1);near=(np.linalg.norm(c[:,None]-c[None],axis=2)<1.2).sum(1)-1
    return (near>=3)|(c[:,1]<c[:,1].min()+np.ptp(c[:,1])*UPPER)

def ring(at,along):
    """Which way the three sides of a twig look that goes `along`."""
    u=np.cross(along,[0,1,0] if abs(along[1])<.9*np.linalg.norm(along) else [1,0,0]);u/=np.linalg.norm(u);v=np.cross(along,u)/np.linalg.norm(along)
    turn=np.arange(3)*2*np.pi/3;return np.cos(turn)[:,None]*u+np.sin(turn)[:,None]*v

def grow(P,Q):
    """Twigs for leaves P (four corners each) on wood Q: their points, which way each looks, and their triangles.
    What grows from one place on Q shares its corners, so the game takes it for one piece, and leaves it from afar."""
    ends=groups(P.reshape(-1,4,3).mean(1));low,top=P[:,1].min(),P[:,1].max();ends=ends[ends[:,1]>low+(top-low)*UPPER]
    wood=Q.astype('f8');foot=len(Q);size=np.full(foot,THICK);kids={}
    while len(ends):
        d=wood[None]-ends[:,None];D=np.linalg.norm(d,axis=2)*np.where(d[...,1]>0,1.8,1);near=D.min(1)
        ends,D,near=ends[near>REACH],D[near>REACH],near[near>REACH]
        if not len(ends): break
        k=near.argmin();frm=D[k].argmin();kids.setdefault(frm,[]).append(len(wood))
        wood=np.vstack([wood,ends[k]]);size=np.append(size,max(size[frm]*.72,THIN));ends=np.delete(ends,k,0)
    V,N,I=[],[],[]
    def corners(at,along,r): n=ring(at,along);V.extend(at+n*r);N.extend(n);return len(V)-3
    def up(node,start):
        for kid in kids.get(node,[]):
            end=corners(wood[kid],wood[kid]-wood[node],size[kid])
            for s in range(3): t=(s+1)%3;I.extend((start+s,start+t,end+s,start+t,end+t,end+s))
            up(kid,end)
    for node in [n for n in kids if n<foot]:
        kin=kids[node]
        for kid in kin: kids[node]=[kid];up(node,corners(wood[node],wood[kid]-wood[node],size[node]))
    return (np.array(V),np.array(N),np.array(I)) if V else None
