"""single.py BIN...: takes the backs out of packed plants (`tools/verge.py`), in place.

Their generator gives each leaf a front and a back a hair apart, for programs that draw only one side. The game draws
both sides of every leaf, so each was placed and painted twice."""
import struct,sys
import numpy as np
# Metres between a front and its back, at the most.
APART=.005
def single(P,N,I):
    """The triangles of `I` without those that lie back to back with one that stays."""
    t=P[I];middle=t.mean(1);across=np.cross(t[:,1]-t[:,0],t[:,2]-t[:,0]);across/=np.linalg.norm(across,axis=1,keepdims=True).clip(1e-12)
    # Of two, the one that stays looks up; where neither does, the same way for all.
    good=(N[I].mean(1)*[.1,1,.03]).sum(1);gone=np.zeros(len(I),bool)
    for i in np.argsort(-good,kind='stable'):
        if gone[i]: continue
        near=np.flatnonzero(~gone&(np.linalg.norm(middle-middle[i],axis=1)<APART)&(across@across[i]<-.9))
        for j in near:
            if j!=i and np.linalg.norm(t[j][:,None]-t[i][None],axis=2).min(1).max()<APART: gone[j]=True;break
    return I[~gone]
if __name__=='__main__':
    for path in sys.argv[1:]:
        b=open(path,'rb').read();many,=struct.unpack_from('<I',b);at=4;out=b[:4];note=[]
        for _ in range(many):
            corners,indices=struct.unpack_from('<II',b,at);size=b[at+8:at+20];half,=struct.unpack('<f',size[:4]);at+=20
            v=np.frombuffer(b,'u1',corners*16,at).reshape(-1,16);at+=corners*16
            I=np.frombuffer(b,'<u2',indices,at).reshape(-1,3).astype(int);at+=(indices+indices%2)*2
            P=v[:,:6].copy().view('<i2')/32767*half;N=v[:,8:11].copy().view('i1')/127
            J=single(P,N,I);used,K=np.unique(J,return_inverse=True);K=K.astype('<u2').ravel();note.append(f'{len(I)}>{len(J)}')
            out+=struct.pack('<II',len(used),len(K))+size+v[used].tobytes()+K.tobytes()+b'\0'*(len(K)%2*2)
        open(path,'wb').write(out);print(path.split('/')[-1],*note,f'{len(b)}>{len(out)}')
