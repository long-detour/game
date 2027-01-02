import fs from 'fs';
const rows=fs.readFileSync('lines.txt','utf8').trim().split('\n').map(l=>l.split(' '));
const num=k=>rows.filter(r=>r[0]==k).map(r=>r.slice(1).map(Number));
const trees=rows.filter(r=>r[0]=='prop'&&/Pine|Broadleaf/.test(r[3])).map(r=>[+r[1],+r[2]]);
const find=(k,w)=>{const r=rows.find(r=>r[0]==k&&r[3]==w);return[+r[1],+r[2]]};
const side=JSON.parse(fs.readFileSync('side.json')).find(s=>s.most==0.07).way;
const soft=p=>{for(let n=0;n<4;n++){const o=[p[0]];for(let i=0;i<p.length-1;i++){const a=p[i],b=p[i+1];o.push(a.map((v,k)=>v*.75+b[k]*.25),a.map((v,k)=>v*.25+b[k]*.75))}o.push(p.at(-1));p=o}return p};
const places=[['Lighthouse',find('prop','Lighthouse')],['Café',find('prop','Cafe')],['Barn',find('row','Barn')]];
const data={road:num('road'),lap:num('lap'),side:soft(side),trees,places,miles:rows.filter(r=>r[0]=='mile').map(r=>[+r[1],+r[2],r.slice(3).join(' ')]),grid:fs.readFileSync('grid.bin').toString('base64')};
const html=`<!doctype html><meta charset=utf8><style>body{margin:0;background:#1d2a2b}canvas{display:block}</style><canvas id=c></canvas><script>
const D=${JSON.stringify(data)};
const q=new URLSearchParams(location.search),tall=q.has('tall');
const W=innerWidth,H=+(q.get('h')||innerHeight),c=document.getElementById('c');c.width=W;c.height=H;const g=c.getContext('2d');
const bin=Uint8Array.from(atob(D.grid),x=>x.charCodeAt(0)),G=new Float32Array(bin.buffer),GW=360,GH=622;
// World to screen: the road runs to the right, or upwards on a phone.
const k=+(q.get('k')||0.3),cx=+(q.get('x')||-700),cz=+(q.get('z')||-3010);
const to=tall?(x,z)=>[W/2+(x-cx)*k,H/2+(z-cz)*k]:(x,z)=>[W/2-(z-cz)*k,H/2+(x-cx)*k];
const back=tall?(X,Y)=>[(X-W/2)/k+cx,(Y-H/2)/k+cz]:(X,Y)=>[(Y-H/2)/k+cx,-(X-W/2)/k+cz];
const ht=(x,z,w=0)=>{const u=Math.min(GW-2,Math.max(0,(x+2400)/10)),v=Math.min(GH-2,Math.max(0,(100-z)/10)),i=u|0,j=v|0,a=u-i,b=v-j,f=(i,j)=>G[2*(j*GW+i)+w];return(f(i,j)*(1-a)+f(i+1,j)*a)*(1-b)+(f(i,j+1)*(1-a)+f(i+1,j+1)*a)*b};
// Woods: how many trees stand round there.
const TW=181,TH=311,T=new Float32Array(TW*TH);for(const[x,z]of D.trees){const i=Math.round((x+2400)/20),j=Math.round((100-z)/20);if(i>0&&j>0&&i<TW-1&&j<TH-1)for(const[a,b,w]of[[0,0,1],[1,0,.5],[-1,0,.5],[0,1,.5],[0,-1,.5]])T[(j+b)*TW+i+a]+=w}
const tr=(i,j)=>i<0||j<0||i>=TW||j>=TH?0:T[j*TW+i];const wood=(x,z)=>{const u=(x+2400)/20,v=(100-z)/20,i=Math.floor(u),j=Math.floor(v),a=u-i,b=v-j;return Math.min(1,((tr(i,j)*(1-a)+tr(i+1,j)*a)*(1-b)+(tr(i,j+1)*(1-a)+tr(i+1,j+1)*a)*b)/3)};
const im=g.createImageData(W,H),P=im.data;
for(let Y=0;Y<H;Y++)for(let X=0;X<W;X++){const[x,z]=back(X,Y),e=1/k,h=ht(x,z),hx=ht(x+12,z)-h,hz=ht(x,z+12)-h;
 let l=Math.max(.62,Math.min(1.16,.96+(hx*.6+hz*.5)*.035));const t=Math.min(1,Math.max(0,h/190));
 let col=[226-36*t,220-28*t,192-22*t];const w=wood(x,z)*.35;col=[col[0]*(1-w)+120*w,col[1]*(1-w)+150*w,col[2]*(1-w)+112*w];
 const n=Math.floor(h/10);if(n!=Math.floor(ht(x+e,z)/10)||n!=Math.floor(ht(x,z+e)/10))l*=n%5==0?.86:.94;
 if(ht(x,z,1)>.5){col=[134,172,184];l=1}
 const edge=Math.min(1,Math.hypot((X/W-.5)*1.25,(Y/H-.5)*1.25)**4*1.6);for(let i=0;i<3;i++)P[4*(Y*W+X)+i]=col[i]*l*(1-edge*.35);P[4*(Y*W+X)+3]=255}
g.putImageData(im,0,0);
const line=(p,w,col,dash=[])=>{g.beginPath();p.forEach((a,i)=>g[i?'lineTo':'moveTo'](...to(a[0],a[1])));g.lineWidth=w;g.strokeStyle=col;g.setLineDash(dash);g.lineCap=dash.length?'butt':'round';g.lineJoin='round';g.stroke();g.setLineDash([])};
const s=tall?1.25:1,ME=3900,been=D.road.filter(p=>p[3]<=ME),not=D.road.filter(p=>p[3]>=ME);
line(D.road,9*s,'#4a4f48');line(been,5.5*s,'#f6e3a1');line(not,5.5*s,'#b9b6a4');
line(D.side,7*s,'#4a4f48');line(D.side,4*s,'#b9b6a4');
const ring=[...D.lap,D.lap[0]];line(ring,8*s,'#3d4442');line(ring,3.5*s,'#fff');
const F='system-ui, sans-serif';g.textBaseline='middle';
const tag=(x,z,name,dx,dy,on,sub)=>{const[X,Y]=to(x,z);g.font='600 '+15*s+'px '+F;const w=Math.max(g.measureText(name).width,sub?(g.font='400 '+12*s+'px '+F,g.measureText(sub).width):0)+20*s,h=(sub?42:27)*s,L=dx<0?X+dx-w:X+dx,O=Y+dy-h/2;
 g.strokeStyle='#33403d';g.lineWidth=1.5;g.beginPath();g.moveTo(X,Y);g.lineTo(dx<0?L+w:L,Y+dy);g.stroke();
 g.fillStyle=on?'#e2622b':'#26302f';g.beginPath();g.roundRect(L,O,w,h,7*s);g.fill();g.fillStyle='#fff';g.font='600 '+15*s+'px '+F;g.fillText(name,L+10*s,O+14*s);if(sub){g.globalAlpha=.85;g.font='400 '+12*s+'px '+F;g.fillText(sub,L+10*s,O+30*s);g.globalAlpha=1}
 g.beginPath();g.arc(X,Y,6*s,0,7);g.fillStyle=on?'#e2622b':'#26302f';g.fill();g.lineWidth=2.5;g.strokeStyle='#fff';g.stroke()};
D.miles.forEach(([x,z,n],i)=>{const[X,Y]=to(x,z);g.fillStyle='#4a4f48';g.font='600 '+13*s+'px '+F;if(tall)g.fillText(n,X+16*s,Y-14*s);else g.fillText(n,X+8,Y+26)});
const off=tall?{Lighthouse:[30,-26],'Café':[-30,-30],Barn:[30,30]}:{Lighthouse:[24,62],'Café':[24,62],Barn:[24,-58]};
for(const[n,[x,z]]of D.places)tag(x,z,n,...off[n],false);
tag(D.lap[0][0],D.lap[0][1],'Race track',tall?24:34,tall?70:-58,true,'Press again to go there');
const me=D.road.find(p=>p[3]>=ME),nx=D.road.find(p=>p[3]>=ME+40),[X,Y]=to(me[0],me[1]),[X2,Y2]=to(nx[0],nx[1]);g.save();g.translate(X,Y);g.rotate(Math.atan2(Y2-Y,X2-X));g.beginPath();g.moveTo(17*s,0);g.lineTo(-11*s,-11*s);g.lineTo(-5*s,0);g.lineTo(-11*s,11*s);g.closePath();g.fillStyle='#1769c2';g.fill();g.lineWidth=3;g.strokeStyle='#fff';g.stroke();g.restore();
document.title='done';
</script>`;
fs.writeFileSync('map.html',html);
