// C01-03 independent bounded audit; run with Node.js or a compatible JS runtime.
const N=10000,K=16;
const assert=(ok,msg)=>{if(!ok)throw Error(msg)};
const T=n=>n%2===0?n/2:3*n+1;
const S=n=>n%2===0?n/2:(3*n+1)/2;
function shortcut(w,k){let a=1,b=0,d=1;for(let j=0;j<k;j++){if((w>>j)&1){a*=3;b=3*b+d}d*=2}let inv=1;for(let m=2;m<d;m*=2)if((a*inv)%(2*m)!==1)inv+=m;return {a,b,d,r:(((-b*inv)%d)+d)%d}}
function standard(w,k){let a=1,b=0,d=1;for(let j=0;j<k;j++){if((w>>j)&1){a*=3;b=3*b+d}else d*=2}return {a,b,d}}
function pack(w,k){let v=0,m=0;for(let j=0;j<k;j++,m++){if((w>>j)&1){if(j+1<k&&((w>>(j+1))&1))return null;v|=1<<m;j++}}return shortcut(v,m)}
function count(r,d){let first=r||d;return first>N?0:1+Math.floor((N-first)/d)}
let result={starts:N,max_word_length:K,shortcut_words:0,standard_words:0,standard_admissible:0,standard_impossible:0,shortcut_unobserved:0,standard_unobserved:0,prefix_endpoint_checks:0,inverse_target_checks:0};
let tc=Array.from({length:K+1},(_,k)=>new Uint32Array(2**k)),sc=Array.from({length:K+1},(_,k)=>new Uint32Array(2**k));
for(let n=1;n<=N;n++){let x=n,y=n,u=0,v=0;for(let k=0;k<=K;k++){tc[k][u]++;sc[k][v]++;let q=standard(u,k),p=shortcut(v,k);assert(q.a*n+q.b===q.d*x,"T endpoint "+n+","+k);assert(p.a*n+p.b===p.d*y,"S endpoint "+n+","+k);result.prefix_endpoint_checks+=2;if(k<K){u|=(x%2)<<k;v|=(y%2)<<k;x=T(x);y=S(y)}}}
for(let k=0;k<=K;k++){let residues=new Set();for(let w=0;w<2**k;w++){let p=shortcut(w,k);assert(!residues.has(p.r),"duplicate S residue");residues.add(p.r);assert(sc[k][w]===count(p.r,p.d),"S count "+k+","+w);result.shortcut_words++;if(!sc[k][w])result.shortcut_unobserved++;let q=pack(w,k);result.standard_words++;if(q===null){assert(tc[k][w]===0,"OO observed");result.standard_impossible++}else{assert(tc[k][w]===count(q.r,q.d),"T count "+k+","+w);result.standard_admissible++;if(!tc[k][w])result.standard_unobserved++}}}
let ti=Array.from({length:N+1},()=>[]),si=Array.from({length:N+1},()=>[]);
// Predecessors may exceed start cap; compare only within approved start range.
for(let n=1;n<=N;n++){let t=T(n),s=S(n);if(t<=N)ti[t].push(n);if(s<=N)si[s].push(n)}
for(let y=1;y<=N;y++){let a=[2*y],b=[2*y];if(y%6===4)a.push((y-1)/3);if(y%3===2)b.push((2*y-1)/3);for(let [pred,actual] of [[a,ti[y]],[b,si[y]]]){assert(JSON.stringify(pred.filter(x=>x<=N).sort((x,y)=>x-y))===JSON.stringify(actual),"inverse "+y);result.inverse_target_checks++}}
for(let n of [1,2,3,27,1024]){let x=n,k=0;while(x!==1&&k<10000){x=T(x);k++}assert(x===1&&k==={1:0,2:1,3:7,27:111,1024:10}[n],"first hit "+n)}
result.first_hit_checks=5;result.status="pass";console.log(JSON.stringify(result,null,2));
