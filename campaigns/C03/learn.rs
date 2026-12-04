use collatz_substrate::{grammar::*,Outcome};
use std::collections::BTreeMap;
const LIMIT:u64=1_150_000;
const TRAIN:usize=64;
const TEST:usize=64;
const MAX_RULES:usize=8;
type Corpus=Vec<(u128,Word)>;
fn corpus(start:usize,count:usize,l:&mut Ledger)->Result<Corpus,Error>{
 let mut out=Vec::new();
 for n in start..start+count{let(w,o)=trajectory(n as u128,10000,l)?;
 if o!=Outcome::Reached{return Err(Error::Inadmissible)}
 // Executed-step convention, same for training and held-out.
 out.push((n as u128,w));}Ok(out)
}
fn bits(n:usize)->u64{(usize::BITS-(n-1).leading_zeros()).max(1) as u64}
fn learn(train:&Corpus,l:&mut Ledger)->Result<Vec<Rule>,Error>{
 let mut rules=Vec::new();let mut work=Vec::new();
 for (_,w) in train{l.charge(2*w.len())?;work.push(w.clone());}
 let mut lengths=vec![1usize,1];
 for k in 0..MAX_RULES{
   let mut freq=BTreeMap::<(u8,u8),usize>::new();
   for w in &work{for pair in w.windows(2){l.charge(2)?;*freq.entry((pair[0],pair[1])).or_default()+=1;}}
   let mut best=None;
   for (&(a,b),&overlap) in &freq{
      l.charge(2)?;
      if lengths[a as usize]+lengths[b as usize]>32||overlap<2{continue}
      let mut disjoint=0usize;
      for w in &work{let mut i=0;while i+1<w.len(){
         l.charge(2)?;if w[i]==a&&w[i+1]==b{disjoint+=1;i+=2}else{i+=1}
      }}
      // Rank actual disjoint savings, tie by lexicographic pair.
      if best.map_or(true,|(v,_,_)|disjoint>v){best=Some((disjoint,a,b))}
   }
   let Some((saving,a,b))=best else{break};
   let total:usize=work.iter().map(Vec::len).sum();
   let old=total as u64*bits(k+2);
   let new=(total-saving) as u64*bits(k+3)+24;
   if saving==0||new>=old{break}
   let r=Rule{symbol:(k+2) as u8,rhs:vec![a,b]};
   for w in &mut work{*w=replace(w,&r,l)?.0;}
   lengths.push(lengths[a as usize]+lengths[b as usize]);rules.push(r);
 }Ok(rules)
}
#[derive(Default)]
struct Tot{n:usize,raw:usize,tokens:usize,payload:u64}
fn eval(n:u128,w:&Word,r:&[Rule],l:&mut Ledger)->Result<Tot,Error>{
 let c=compress(w,r,l)?;let x=expand(&c,r,l)?;
 l.charge(2*w.len())?;if &x!=w{return Err(Error::RoundTrip)}
 let mut state=n;
 for &t in &c{l.charge(1)?;let part=expand(&[t],r,l)?;let f=affine(&part,l)?;let y=direct(state,&part,l)?;if f.apply(state)?!=y{return Err(Error::RoundTrip)}state=y;}
 if state!=1{return Err(Error::RoundTrip)}
 Ok(Tot{n:1,raw:w.len(),tokens:c.len(),payload:c.len() as u64*bits(r.len()+2)})
}
impl Tot{fn add(&mut self,x:Tot){self.n+=x.n;self.raw+=x.raw;self.tokens+=x.tokens;self.payload+=x.payload;}}
fn run(l:&mut Ledger)->Result<(),Error>{
 let train=corpus(1,TRAIN,l)?;
 let learned=learn(&train,l)?;
 let ab=historical(3)?;let nine=historical(0)?;let ten=historical(1)?;let abc=historical(2)?;
 let rules=[learned,ab,nine,ten,abc];
 // Frozen rules: only now obtain held-out trajectories.
 let test=corpus(2001,TEST,l)?;
 let mut totals:[[Tot;5];2]=std::array::from_fn(|_|std::array::from_fn(|_|Tot::default()));
 let mut stop="complete";
 'groups: for (group,data) in [&train,&test].into_iter().enumerate(){
   for (n,w) in data{
      let mut pending=Vec::new();
      for r in &rules{match eval(*n,w,r,l){Ok(t)=>pending.push(t),Err(Error::Budget)=>{stop="symbol_budget";break 'groups},Err(e)=>return Err(e)}}
      for (i,t) in pending.into_iter().enumerate(){totals[group][i].add(t);}
   }
 }
 let mut rows=Vec::new();
 for (g,ts) in totals.iter().enumerate(){for (i,t) in ts.iter().enumerate(){
 let db:u64=rules[i].iter().map(|r|8+8*r.rhs.len() as u64).sum();
 rows.push(format!("{{\"group\":{g},\"method\":{i},\"n\":{},\"raw_bits\":{},\"tokens\":{},\"payload_bits\":{},\"dictionary_bits\":{db}}}",t.n,t.raw,t.tokens,t.payload));
 }}
 let mut rr=Vec::new();
 for r in &rules[0]{rr.push(format!("{{\"symbol\":{},\"rhs\":{:?}}}",r.symbol,r.rhs));}
 println!("C03_LEARNED {{\"used\":{},\"limit\":{LIMIT},\"stop\":\"{stop}\",\"train_requested\":{TRAIN},\"test_requested\":{TEST},\"rules\":[{}],\"rows\":[{}]}}",l.used,rr.join(","),rows.join(","));
 Ok(())
}
fn main(){let mut l=Ledger::new(LIMIT);if let Err(e)=run(&mut l){println!("C03_LEARNED_STOP used={} error={e:?}",l.used);if e!=Error::Budget{std::process::exit(1)}}}
