"""The land's height round the lap, every 60 m, from EU-DEM (Copernicus) through opentopodata.org."""
import json,math,time,urllib.request,sys
LAT,LON=50.33557,6.94750   # where the line's 0,0 lies, to some tens of metres
X=range(-1260,781,60); N=range(-1560,841,60)   # east, north of it
pts=[(x,n) for n in N for x in X]; out=[]
for i in range(0,len(pts),100):
    loc='|'.join(f"{LAT+n/111200:.6f},{LON+x/(111320*math.cos(math.radians(LAT))):.6f}" for x,n in pts[i:i+100])
    req=urllib.request.Request('https://api.opentopodata.org/v1/eudem25m',data=json.dumps({'locations':loc,'interpolation':'cubic'}).encode(),headers={'Content-Type':'application/json','User-Agent':'heights/1'})
    r=json.load(urllib.request.urlopen(req,timeout=30)); out+=[p['elevation'] for p in r['results']]; time.sleep(1.1)
w=len(X); rows=[out[i:i+w] for i in range(0,len(out),w)]
with open(sys.argv[1],'w') as f:
    f.write('# x0 north0 step columns rows; then rows from south to north, metres above the sea\n')
    f.write(f'{X[0]} {N[0]} 60 {w} {len(rows)}\n')
    for r in rows: f.write(' '.join(f'{v:.1f}' for v in r)+'\n')
print(min(out),max(out),w,len(rows))
