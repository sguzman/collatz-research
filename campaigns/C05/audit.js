// Exact integer-domain finite agreement audit; no floating cosine or numerical grid.
// Run with any ECMAScript implementation supporting BigInt.
const T=n=>n%2n===0n?n/2n:3n*n+1n;
const sign=n=>n%2n===0n?1n:-1n;
const F=n=>{const a=2n+7n*n-(2n+5n*n)*sign(n);if(a%4n)throw Error("noninteger F");return a/4n;};
const H=n=>{const e=sign(n)>0n?1n:0n;const o=1n-e;return e*(n/2n)+o*(3n*n+1n);};
const A=n=>n===1n?1n:T(n);
const G=n=>n<=1n?0n:T(n);
const assert=(condition,label)=>{if(!condition)throw Error(label)};
let comparisons=0,absorption_checks=0;
for(let n=1n;n<=256n;n++){
  let t=n,f=n,h=n,a=n,g=n;let hit=t===1n,zero=false;
  for(let i=1;i<=3;i++){
    t=T(t);f=F(f);h=H(h);
    assert(t===f&&t===h,"agreement");comparisons+=2;
    a=A(a);g=G(g);
    zero=zero||hit;
    hit=hit||t===1n;
    assert(a===(hit?1n:t)&&g===(zero?0n:t),"absorbing convention");absorption_checks+=2;
  }
}
// Store exact numerator/denominator for non-integer outputs.
const reversed=n=>[2n+7n*n+(2n+5n*n)*sign(n),4n];
const malformed=n=>[(1n+sign(n))*(3n*n+1n)*2n+1n-sign(n),4n];
const divide_x=n=>[n*n+(1n+sign(n))*(5n*n+2n),2n*n];
const index_step=(n,a)=>[2n+7n*a-(2n+5n*a)*sign(n),4n];
const malformed_state=n=>[(1n+sign(n))*n-2n*sign(n)*(1n+3n*n),2n];
const failures=[
 ["R",2n,reversed(2n)],["Q",1n,malformed(1n)],
 ["divide_x",4n,divide_x(4n)],["time_index_at_0",3n,index_step(0n,3n)],
 ["malformed_state_selector",2n,malformed_state(2n)]];
for(const [name,n,[a,b]] of failures)assert(a!==b*T(n),name);
const result={starts:256,depth:3,exact_agreement_comparisons:comparisons,absorbing_convention_checks:absorption_checks,
counterexamples:failures.map(([name,n,[a,b]])=>({name,input:String(n),numerator:String(a),denominator:String(b),expected:String(T(n))}))};
if(typeof console!=="undefined")console.log(JSON.stringify(result));
