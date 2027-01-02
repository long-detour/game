// A first line for the side road: the cheapest way over the land from the long road to behind the pits.
import fs from 'fs';
const W=360,H=622,S=10,X0=-2400,Z0=100;
const g=new Float32Array(fs.readFileSync('grid.bin').buffer.slice(0));
const h=(i,j)=>g[2*(j*W+i)], wet=(i,j)=>g[2*(j*W+i)+1]>0;
const rows=fs.readFileSync('lines.txt','utf8').split('\n').map(l=>l.split(' '));
const lap=rows.filter(r=>r[0]=='lap').map(r=>r.slice(1).map(Number)), road=rows.filter(r=>r[0]=='road').map(r=>r.slice(1).map(Number));
const LIFT=60; // start line, by raven
const at=(x,z)=>[Math.round((x-X0)/S),Math.round((Z0-z)/S)];
const d=new Float32Array(W*H).fill(1e9), r=new Float32Array(W*H).fill(1e9);
const mark=(f,pts,R)=>{for(const[x,z]of pts){const[a,b]=at(x,z),k=Math.ceil(R/S);for(let j=-k;j<=k;j++)for(let i=-k;i<=k;i++){const I=a+i,J=b+j;if(I<0||J<0||I>=W||J>=H)continue;f[J*W+I]=Math.min(f[J*W+I],Math.hypot(I*S+X0-x,Z0-J*S-z))}}};
mark(d,lap,200);mark(r,road,150);
const a=lap[0],b=lap[1],l=Math.hypot(b[0]-a[0],b[1]-a[1]),f=[(b[0]-a[0])/l,(b[1]-a[1])/l],right=[-f[1],f[0]];
const out=[];
for(const[name,sd]of[['pits (right)',1],['stand (left)',-1]])for(const most of[0.07,0.09]){
 const gx=a[0]+right[0]*130*sd,gz=a[1]+right[1]*130*sd,[gi,gj]=at(gx,gz),goal=gj*W+gi;
 // 16 directions, so bends are soft; cost: length, more for steep, more for turning.
 const D=[];for(let i=-3;i<=3;i++)for(let j=-3;j<=3;j++)if((i||j)&&gcd(Math.abs(i),Math.abs(j))==1&&Math.max(Math.abs(i),Math.abs(j))>=2)D.push([i,j,Math.hypot(i,j)*S,Math.atan2(j,i)]);
 const n=D.length,cost=new Map(),from=new Map(),q=heap();
 for(let k=0;k<n;k++){cost.set(goal*n+k,0);q.push(0,goal*n+k)}
 let end=-1;
 while(q.size()){const[c,s]=q.pop();if(c>cost.get(s))continue;const c0=Math.floor(s/n),k0=s%n,i0=c0%W,j0=(c0/W)|0;
  if(r[c0]<=8){end=s;break}
  for(let k=0;k<n;k++){const t=D[k];let da=Math.abs(t[3]-D[k0][3]);da=Math.min(da,2*Math.PI-da);if(da>0.75)continue;
   const i=i0+t[0],j=j0+t[1];if(i<1||j<1||i>=W-1||j>=H-1)continue;const c1=j*W+i;if(wet(i,j)||d[c1]<85)continue;
   const gr=Math.abs(h(i,j)-h(i0,j0))/t[2];
   const nc=c+t[2]*(1+Math.max(0,gr-most)*40+gr*2)+da*35+(r[c1]<60&&r[c1]>r[c0]?50:0);const s1=c1*n+k;
   if(nc<(cost.get(s1)??1e18)){cost.set(s1,nc);from.set(s1,s);q.push(nc,s1)}}}
 if(end<0){console.log(name,most,'no way');continue}
 const way=[];for(let s=end;s!==undefined;s=from.get(s)){const c=Math.floor(s/n);way.push([(c%W)*S+X0,Z0-((c/W)|0)*S,h(c%W,(c/W)|0)])}
 let len=0,steep=0,up=0;for(let i=1;i<way.length;i++){const e=Math.hypot(way[i][0]-way[i-1][0],way[i][1]-way[i-1][1]);len+=e;const y=way[i][2]-way[i-1][2];steep=Math.max(steep,Math.abs(y)/e);up+=Math.max(0,y)}
 const s0=road.reduce((m,p)=>Math.hypot(p[0]-way[0][0],p[1]-way[0][1])<m[0]?[Math.hypot(p[0]-way[0][0],p[1]-way[0][1]),p[3]]:m,[1e9,0])[1];
 console.log(name,most,`${len.toFixed(0)} m, leaves at s ${s0} (mile ${(s0/1609.344+1).toFixed(2)}), steepest ${(steep*100).toFixed(0)} %, from ${way[0][2].toFixed(0)} to ${way.at(-1)[2].toFixed(0)} m, climbs ${up.toFixed(0)}`);
 out.push({name,most,s0,len,way});
}
fs.writeFileSync('side.json',JSON.stringify(out));
function gcd(a,b){return b?gcd(b,a%b):a}
function heap(){const a=[];return{size:()=>a.length,push(c,s){a.push([c,s]);let i=a.length-1;while(i){const p=(i-1)>>1;if(a[p][0]<=a[i][0])break;[a[p],a[i]]=[a[i],a[p]];i=p}},pop(){const t=a[0],l=a.pop();if(a.length){a[0]=l;let i=0;for(;;){let m=i;for(const c of[2*i+1,2*i+2])if(c<a.length&&a[c][0]<a[m][0])m=c;if(m==i)break;[a[m],a[i]]=[a[i],a[m]];i=m}}return t}}}
