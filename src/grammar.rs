//! Ordered grammar operations. Token IDs 0=even, 1=odd; other IDs local to a dictionary.
use crate::{reference,Budget,Map,Mode,Outcome};
pub type Token=u8;
pub type Word=Vec<Token>;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Rule {pub symbol:Token,pub rhs:Word}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error {Budget,InvalidRule,Overflow,Inadmissible,RoundTrip}
#[derive(Debug)]
pub struct Ledger {pub limit:u64,pub used:u64}
impl Ledger {
    pub fn new(limit:u64)->Self{Self{limit,used:0}}
    pub fn charge(&mut self,n:usize)->Result<(),Error>{
        let next=self.used.checked_add(n as u64).ok_or(Error::Budget)?;
        if next>self.limit{return Err(Error::Budget)}
        self.used=next;Ok(())
    }
}
pub fn historical(id:usize)->Result<Vec<Rule>,Error>{
    Ok(match id {
        0 => vec![Rule { symbol: 2, rhs: vec![0,1,0,1,0] },Rule { symbol: 3, rhs: vec![0,1,0] },Rule { symbol: 4, rhs: vec![2,1] },Rule { symbol: 5, rhs: vec![0,0] },Rule { symbol: 6, rhs: vec![3,3] },Rule { symbol: 7, rhs: vec![0,4] },Rule { symbol: 8, rhs: vec![0,2] },Rule { symbol: 9, rhs: vec![0,3] },Rule { symbol: 10, rhs: vec![0,6] }],
        1 => vec![Rule { symbol: 2, rhs: vec![0,1,0,1,0] },Rule { symbol: 3, rhs: vec![0,1,0] },Rule { symbol: 4, rhs: vec![2,1] },Rule { symbol: 5, rhs: vec![0,0] },Rule { symbol: 6, rhs: vec![3,3] },Rule { symbol: 7, rhs: vec![0,4] },Rule { symbol: 8, rhs: vec![0,2] },Rule { symbol: 9, rhs: vec![0,3] },Rule { symbol: 10, rhs: vec![0,6] },Rule { symbol: 11, rhs: vec![5,0,1] }],
        2 => vec![Rule { symbol: 2, rhs: vec![0,1,0,1,0] },Rule { symbol: 3, rhs: vec![0,1,0] },Rule { symbol: 4, rhs: vec![2,1] }],
        3 => vec![Rule { symbol: 2, rhs: vec![0,1,0] },Rule { symbol: 3, rhs: vec![2,1] }],
        _=>return Err(Error::InvalidRule)
    })
}
pub fn validate(rules:&[Rule],l:&mut Ledger)->Result<(),Error>{
    let mut known=[false;256];known[0]=true;known[1]=true;
    for r in rules{
        l.charge(1+r.rhs.len())?;
        if known[r.symbol as usize]||r.rhs.len()<2||r.rhs.iter().any(|&x|!known[x as usize]){return Err(Error::InvalidRule)}
        known[r.symbol as usize]=true;
    }Ok(())
}
/// One left-to-right nonoverlapping pass; matches are not recursively reapplied.
pub fn replace(word:&[Token],rule:&Rule,l:&mut Ledger)->Result<(Word,usize),Error>{
    if rule.rhs.len()<2{return Err(Error::InvalidRule)}
    let mut out=Vec::with_capacity(word.len());let mut i=0;let mut n=0;
    while i<word.len(){
        let mut matched=word.len()-i>=rule.rhs.len();
        if matched{for (j,&v) in rule.rhs.iter().enumerate(){l.charge(2)?;if word[i+j]!=v{matched=false;break}}}
        if matched{l.charge(1)?;out.push(rule.symbol);i+=rule.rhs.len();n+=1}
        else{l.charge(2)?;out.push(word[i]);i+=1}
    }Ok((out,n))
}
pub fn compress(word:&[Token],rules:&[Rule],l:&mut Ledger)->Result<Word,Error>{
    validate(rules,l)?;l.charge(2*word.len())?;let mut w=word.to_vec();
    for r in rules{w=replace(&w,r,l)?.0;}Ok(w)
}
/// Reverse rule order; charge every input read and output write.
pub fn expand(word:&[Token],rules:&[Rule],l:&mut Ledger)->Result<Word,Error>{
    validate(rules,l)?;l.charge(2*word.len())?;let mut w=word.to_vec();
    for r in rules.iter().rev(){let mut next=Vec::new();for v in w{l.charge(1)?;if v==r.symbol{l.charge(r.rhs.len())?;next.extend_from_slice(&r.rhs)}else{l.charge(1)?;next.push(v)}}w=next;}
    for &v in &w{l.charge(1)?;if v>1{return Err(Error::InvalidRule)}}Ok(w)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Affine{pub a:u128,pub b:u128,pub d:u128}
pub fn affine(word:&[Token],l:&mut Ledger)->Result<Affine,Error>{
    let mut f=Affine{a:1,b:0,d:1};
    for &x in word{l.charge(1)?;match x{
        0=>f.d=f.d.checked_mul(2).ok_or(Error::Overflow)?,
        1=>{f.a=f.a.checked_mul(3).ok_or(Error::Overflow)?;f.b=f.b.checked_mul(3).and_then(|v|v.checked_add(f.d)).ok_or(Error::Overflow)?},
        _=>return Err(Error::InvalidRule)
    }}Ok(f)
}
impl Affine{
    pub fn apply(self,n:u128)->Result<u128,Error>{
        let v=self.a.checked_mul(n).and_then(|v|v.checked_add(self.b)).ok_or(Error::Overflow)?;
        if v%self.d!=0{return Err(Error::Inadmissible)}Ok(v/self.d)
    }
}
pub fn direct(mut n:u128,word:&[Token],l:&mut Ledger)->Result<u128,Error>{
    for &x in word{l.charge(1)?;if n==0||n%2!=x as u128{return Err(Error::Inadmissible)}
        n=if x==0{n/2}else{n.checked_mul(3).and_then(|v|v.checked_add(1)).ok_or(Error::Overflow)?};
    }Ok(n)
}
/// Each executed transition charged once at trajectory production; terminal marker separate.
pub fn trajectory(n:u128,cap:usize,l:&mut Ledger)->Result<(Word,Outcome),Error>{
    let available=(l.limit-l.used).min(cap as u64);let mut b=Budget::new(available);
    let r=reference(Map::T,Mode::First,n,cap,&mut b);
    l.charge(r.steps())?;
    if r.outcome==Outcome::BudgetExhausted{return Err(Error::Budget)}
    Ok((r.parity,r.outcome))
}
pub fn terminal_inclusive(w:&[Token],l:&mut Ledger)->Result<Word,Error>{
    l.charge(2*w.len()+1)?;let mut out=w.to_vec();out.push(1);Ok(out)
}
/// Baseline encoded token count, with one token per run (value,length).
pub fn runs(w:&[Token],l:&mut Ledger)->Result<usize,Error>{
    let mut prev=None;let mut n=0;for &x in w{l.charge(1)?;if prev!=Some(x){n+=1;prev=Some(x)}}Ok(n)
}
/// Baseline count of consecutive fixed-width blocks, including a short final block.
pub fn blocks(w:&[Token],width:usize,l:&mut Ledger)->Result<usize,Error>{
    if width==0{return Err(Error::InvalidRule)}l.charge(w.len())?;Ok(w.len().div_ceil(width))
}
#[cfg(test)]
mod tests{
use super::*;
#[test] fn historical_labels(){
    let expected=[(9,10,8),(3,2,4),(27,38,8),(1,0,4),(9,14,16),(27,76,16),(9,20,16),(3,4,8),(9,28,32),(3,8,8)];
    let mut l=Ledger::new(100000);
    let r=historical(1).unwrap();
    for (i,rule) in r.iter().enumerate(){
        let w=expand(&[rule.symbol],&r,&mut l).unwrap();let f=affine(&w,&mut l).unwrap();
        assert_eq!((f.a,f.b,f.d),expected[i]);
        let mut found=false;
        for n in 1..=128{if let Ok(y)=direct(n,&w,&mut l){assert_eq!(f.apply(n).unwrap(),y);found=true;}}
        assert!(found);
    }
}
#[test] fn roundtrip_and_budget(){
    let mut l=Ledger::new(100000);
    for n in [1,2,3,27,1024]{
        let (w,o)=trajectory(n,1000,&mut l).unwrap();assert_eq!(o,Outcome::Reached);
        for id in 0..4{let r=historical(id).unwrap();let h=terminal_inclusive(&w,&mut l).unwrap();
            for input in [&w,&h]{let c=compress(input,&r,&mut l).unwrap();let x=expand(&c,&r,&mut l).unwrap();assert_eq!(&x,input);}
        }
    }
    let r=Rule{symbol:2,rhs:vec![0,0]};assert_eq!(replace(&[0,0,0],&r,&mut l).unwrap(),(vec![2,0],1));
    assert_eq!(compress(&[0,0],&[r],&mut Ledger::new(1)),Err(Error::Budget));
    assert_eq!(runs(&[0,0,1,0],&mut l).unwrap(),3);assert_eq!(blocks(&[0,0,1,0],3,&mut l).unwrap(),2);
}
}
