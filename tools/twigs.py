"""twigs: the thin boughs that a light model leaves out. A tree of webgpu-trees has leaves up to three metres above
its highest wood, and in an open crown they'd hang in the air. Every group of leaves without wood near it gets a
twig, from the nearest wood or the nearest twig before it, rather from below than from above. Only in the upper
crown, where there's sky behind them: further down the leaves hide where they hang."""
import numpy as np
REACH,WIDE,UPPER=.6,.7,.62  # metres from wood that need no twig; a group's radius; how high in the crown it begins
FULLER=2.8  # small sprays, for each that was in the upper crown
THICK,THIN=.055,.022  # metres, at the trunk and at the ends

def groups(centres):
    """Middles of leaves that are near each other, the densest first."""
    left=centres;out=[]
    while len(left):
        near=(np.linalg.norm(left[:,None]-left[None],axis=2)<WIDE).sum(1);c=left[near.argmax()]
        mine=np.linalg.norm(left-c,axis=1)<WIDE;out.append(left[mine].mean(0));left=left[~mine]
    return np.array(out)

def hung(P,N,T,I,joints):
    """The leaves anew. High up a tree of webgpu-trees has a few large sprays, and against the sky they're blades
    and points. In their place small ones hang all along the twigs, each a copy of one that hangs lower down,
    turned, and tilted to arch outward. Four corners each, as P, N, T and I."""
    dice=np.random.default_rng(7);at=I.reshape(-1,6)[:,[0,1,2,5]];C=P[at];mid=C.mean(1);low,top=P[:,1].min(),P[:,1].max()
    high=mid[:,1]>low+(top-low)*UPPER;tall=np.ptp(C[...,1],axis=1);wide=np.linalg.norm(np.ptp(C[...,[0,2]],axis=1),axis=1)
    model=np.flatnonzero(~high&(tall>wide*1.1)&(tall>np.median(tall[~high])));flat=high;keep=at[~flat];new=[]
    for n in range(int(high.sum()*FULLER)):
        k=dice.choice(model);a=dice.uniform(0,2*np.pi);c,s=np.cos(a),np.sin(a);turn=np.array([[c,0,s],[0,1,0],[-s,0,c]])
        tilt=dice.uniform(.35,1.25)*dice.choice([-1,1]);turn=np.array([[1,0,0],[0,np.cos(tilt),-np.sin(tilt)],[0,np.sin(tilt),np.cos(tilt)]])@turn
        size=dice.uniform(.38,.6);rim=C[k][C[k][:,1].argsort()[2:]].mean(0);V=(C[k]-rim)@turn.T*size
        a,b=joints[n%len(joints)];joint=b+(a-b)*(dice.uniform(0,.8) if n>=len(joints) else 0)+dice.normal(0,.24,3)*[1,.5,1];new.append((joint+[0,(.1+.12*np.cos(tilt))*tall[k]*size,0]+V,N[at[k]]@turn.T,T[at[k]]))
    P,N,T=[np.concatenate([old[keep].reshape(-1,old.shape[1])]+[x[q] for x in new]).astype('f4') for q,old in enumerate((P,N,T))]
    return P,N,T,(np.arange(len(P)//4)[:,None]*4+[0,1,2,0,2,3]).ravel().astype('u4')

def company(P,I):
    """The triangles without the sprays that are alone: one by itself above the crown looks like a bird."""
    while True:
        c=P[I.reshape(-1,6)[:,[0,1,2,5]]].mean(1);near=(np.linalg.norm(c[:,None]-c[None],axis=2)<1.2).sum(1)
        lone=(near<5)&(c[:,1]>c[:,1].max()-2)
        if not lone.any(): return I
        I=I.reshape(-1,6)[~lone].ravel()

def ring(at,along):
    """Which way the three sides of a twig look that goes `along`."""
    u=np.cross(along,[0,1,0] if abs(along[1])<.9*np.linalg.norm(along) else [1,0,0]);u/=np.linalg.norm(u);v=np.cross(along,u)/np.linalg.norm(along)
    turn=np.arange(3)*2*np.pi/3;return np.cos(turn)[:,None]*u+np.sin(turn)[:,None]*v

def grow(P,Q):
    """Twigs for leaves P (four corners each) on wood Q: their points, which way each looks, their
    triangles, and from where to where each goes.
    What grows from one place on Q shares its corners, so the game takes it for one piece, and leaves it from afar."""
    ends=groups(P.reshape(-1,4,3).mean(1));low,top=P[:,1].min(),P[:,1].max();ends=ends[ends[:,1]>low+(top-low)*UPPER]
    while True: # a twig that stands alone above the others would be a ball on a stick
        many=(np.linalg.norm(ends[:,None]-ends[None],axis=2)<1.7).sum(1)>4
        if many.all(): break
        ends=ends[many]
    wood=Q.astype('f8');foot=len(Q);size=np.full(foot,THICK);kids={};ways=[]
    while len(ends):
        d=wood[None]-ends[:,None];D=np.linalg.norm(d,axis=2)*np.where(d[...,1]>0,1.8,1);near=D.min(1)
        ends,D,near=ends[near>REACH],D[near>REACH],near[near>REACH]
        if not len(ends): break
        k=near.argmin();frm=D[k].argmin();kids.setdefault(frm,[]).append(len(wood));ways.append((wood[frm],ends[k]))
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
    return np.array(V),np.array(N),np.array(I),np.array(ways)
