use collatz_substrate::{grammar::*,Outcome};
const LIMIT:u64=3_000_000;
const CAP:usize=10000;
#[derive(Default,Debug,Clone,Copy)]
struct Totals {n:u64,raw:u64,encoded:u64,raw_bits:u64,encoded_bits:u64,rle_bits:u64,block_bits:u64,short:u64,match_suffix:u64,terminal_macro:u64}
fn width(n:usize)->u64{(usize::BITS-(n-1).leading_zeros()).max(1) as u64}
fn measure(n:u128,w:&[u8],r:&[Rule],historical_marker:bool,l:&mut Ledger)->Result<(Totals,bool),Error>{
    let h=if historical_marker{terminal_inclusive(w,l)?}else{l.charge(2*w.len())?;w.to_vec()};
    let c=compress(&h,r,l)?;let x=expand(&c,r,l)?;
    l.charge(2*h.len())?;if x!=h{return Err(Error::RoundTrip)}
    // Verify exact macro arithmetic locally, including split terminal marker.
    let mut state=n;let mut left=w.len();
    for &t in &c{
        l.charge(1)?;
        let mut part=expand(&[t],r,l)?;
        if part.len()>left {
            if !historical_marker||part.len()!=left+1||part.last()!=Some(&1){return Err(Error::RoundTrip)}
            l.charge(1)?;part.pop();
        }
        left=left.checked_sub(part.len()).ok_or(Error::RoundTrip)?;
        let f=affine(&part,l)?;let y=direct(state,&part,l)?;
        if f.apply(state)?!=y{return Err(Error::RoundTrip)}
        state=y;
    }
    if left!=0||state!=1{return Err(Error::RoundTrip)}
    let mut rb=0u64;let mut j=0;
    // RLE: one parity bit and Elias gamma code for positive run length.
    while j<h.len(){let mut k=j+1;l.charge(1)?;while k<h.len(){l.charge(2)?;if h[k]!=h[j]{break}k+=1}
        rb+=1+2*((usize::BITS-1-(k-j).leading_zeros()) as u64)+1;j=k;
    }
    // Fixed windows of 4 bits, pad last block; no entropy coding.
    l.charge(h.len())?;
    let block_bits=4*h.len().div_ceil(4) as u64;
    let short=c.len()<3;l.charge(c.len().min(3))?;
    let suffix=c.ends_with(&[5,0,1]);let terminal_macro=historical_marker&&c.last()==Some(&11);
    Ok((Totals{n:1,raw:h.len() as u64,encoded:c.len() as u64,raw_bits:h.len() as u64,encoded_bits:c.len() as u64*width(r.len()+2),rle_bits:rb,block_bits,short:short as u64,match_suffix:suffix as u64,terminal_macro:terminal_macro as u64},suffix))
}
impl Totals{
    fn add(&mut self,x:Self){self.n+=x.n;self.raw+=x.raw;self.encoded+=x.encoded;self.raw_bits+=x.raw_bits;self.encoded_bits+=x.encoded_bits;self.rle_bits+=x.rle_bits;self.block_bits+=x.block_bits;self.short+=x.short;self.match_suffix+=x.match_suffix;self.terminal_macro+=x.terminal_macro;}
    fn json(&self)->String{format!("{{\"n\":{},\"raw\":{},\"encoded\":{},\"raw_bits\":{},\"encoded_bits\":{},\"rle_bits\":{},\"block_bits\":{},\"short\":{},\"match_suffix\":{},\"terminal_macro\":{}}}",self.n,self.raw,self.encoded,self.raw_bits,self.encoded_bits,self.rle_bits,self.block_bits,self.short,self.match_suffix,self.terminal_macro)}
}
fn main(){
 let mut l=Ledger::new(LIMIT);
 let rules:Vec<_>=(0..4).map(|i|historical(i).unwrap()).collect();
 let mut totals=[[[Totals::default();2];2];4];let mut count=[0u64;2];let mut censored=[0u64;2];let mut first_exceptions=Vec::new();let mut stop="range_complete";
 // Alternate training and held-out starts, never mix their statistics.
 'outer: for i in 0..10000u128{
    let (group,n)=if i<4000 {if i%2==0{(0,i/2+1)}else{(1,2001+i/2)}}else{(1,i+1)};
    let w=match trajectory(n,CAP,&mut l){Ok((w,Outcome::Reached))=>w,Ok((_w,_))=>{censored[group]+=1;continue},Err(Error::Budget)=>{stop="symbol_budget";break},Err(e)=>panic!("{e:?}")};
    let mut pending=[[Totals::default();2];4];let mut ex=false;
    for id in 0..4{for mode in 0..2{
        match measure(n,&w,&rules[id],mode==1,&mut l){
            Ok((t,suffix))=>{pending[id][mode]=t;if id==0&&mode==1&&!suffix&&t.short==0{ex=true}},
            Err(Error::Budget)=>{stop="symbol_budget";break 'outer},Err(e)=>panic!("n={n} id={id} mode={mode}: {e:?}")
        }
    }}
    for id in 0..4{for mode in 0..2{totals[id][group][mode].add(pending[id][mode]);}}
    count[group]+=1;if ex&&first_exceptions.len()<20{first_exceptions.push(n);}
 }
 let mut rows=Vec::new();
 for id in 0..4{let r=&rules[id];let dbits:u64=r.iter().map(|r|8+8*r.rhs.len() as u64).sum();for group in 0..2{for mode in 0..2{
    rows.push(format!("{{\"dictionary\":{id},\"group\":{group},\"terminal_inclusive\":{},\"dictionary_bits\":{dbits},\"metrics\":{}}}",mode==1,totals[id][group][mode].json()));
 }}}
 println!("C03_HISTORICAL {{\"limit\":{LIMIT},\"used\":{},\"stop\":\"{stop}\",\"complete\":{:?},\"nonreached\":{:?},\"first_nine_rule_suffix_exceptions\":{:?},\"rows\":[{}]}}",l.used,count,censored,first_exceptions,rows.join(","));
}
