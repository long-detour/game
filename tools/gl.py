import json,numpy as np,sys
CT={5120:'i1',5121:'u1',5122:'i2',5123:'u2',5125:'u4',5126:'f4'};NC={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4}
def load(n,part=''):
    g=json.load(open(f'{n}/{n}.gltf'));b=np.memmap(f'{n}/{g["buffers"][0]["uri"]}','u1','r')
    def acc(i):
        a=g['accessors'][i];v=g['bufferViews'][a['bufferView']];c=NC[a['type']];t=np.dtype(CT[a['componentType']])
        o=v.get('byteOffset',0)+a.get('byteOffset',0);return np.frombuffer(b[o:o+a['count']*c*t.itemsize].tobytes(),t).reshape(-1,c)
    out=[]
    for nd in g['nodes']:
        if 'mesh' not in nd or part not in nd['name']: continue
        for p in g['meshes'][nd['mesh']]['primitives']:
            A=p['attributes'];out.append(dict(node=nd['name'],T=np.array(nd.get('translation',[0,0,0])),nd={k:v for k,v in nd.items() if k in('rotation','scale')},mat=g['materials'][p['material']],P=acc(A['POSITION']),N=acc(A['NORMAL']),UV=acc(A['TEXCOORD_0']) if 'TEXCOORD_0' in A else np.zeros((g['accessors'][A['POSITION']]['count'],2),'f4'),I=acc(p['indices']).reshape(-1,3).astype('i8')))
    return out
if __name__=='__main__':
    for n in sys.argv[1:]:
        for m in load(n): print(n,m['node'],m['mat']['name'],m['mat'].get('alphaMode'),m['T'].round(2),m['nd'],len(m['P']),len(m['I']),m['P'].min(0).round(2),m['P'].max(0).round(2))
