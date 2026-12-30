import json,sys,urllib.request as u
def get(url): return u.urlopen(u.Request(url,headers={'User-Agent':'road-refs/0.1'})).read()
for n in sys.argv[2:]:
    d=json.loads(get('https://api.polyhaven.com/files/'+n))
    for m in ('Diffuse','nor_gl','Rough','Displacement'):
        if m in d: open(f'T_{n}_{m}.jpg','wb').write(get(d[m][sys.argv[1]]['jpg']['url']))
