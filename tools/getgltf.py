import json,sys,os,urllib.request as u
def get(url): return u.urlopen(u.Request(url,headers={'User-Agent':'road-refs/0.1'})).read()
for n in sys.argv[2:]:
    d=json.loads(get('https://api.polyhaven.com/files/'+n))
    g=d['gltf']['1k']['gltf'];tot=g['size']+sum(v['size'] for v in g['include'].values())
    print(n,tot//10**6,'MB',{k:v['size']//1000 for k,v in g['include'].items()} if sys.argv[1]=='ls' else '')
    if sys.argv[1]=='get':
        os.makedirs(n,exist_ok=True);open(f'{n}/{n}.gltf','wb').write(get(g['url']))
        for k,v in g['include'].items():
            assert '..' not in k and not k.startswith('/')
            os.makedirs(os.path.dirname(f'{n}/{k}') or '.',exist_ok=True);open(f'{n}/{k}','wb').write(get(v['url']))
