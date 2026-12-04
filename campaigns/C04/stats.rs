//! C04 descriptive statistics; no orbit transitions performed here.
use std::collections::BTreeMap;
use collatz_substrate::Outcome;
use crate::core::{CAP,WIDTHS,Path};
pub const SURVIVAL:[usize;7]=[0,16,32,64,128,256,512];
pub fn outcome_index(o:Outcome)->usize{match o{Outcome::Reached=>0,Outcome::Censored=>1,Outcome::Overflow=>2,Outcome::BudgetExhausted=>3,Outcome::InvalidInput=>4,Outcome::FixedComplete=>5}}
pub fn entropy<'a>(counts:impl Iterator<Item=&'a u64>)->Option<f64>{
    let values:Vec<u64>=counts.copied().filter(|&n|n>0).collect();
    let n=values.iter().sum::<u64>();if n==0{return None}
    Some(values.iter().map(|&x|{let p=x as f64/n as f64;-p*p.log2()}).sum())
}
#[derive(Debug)]
pub struct Stopping{
    pub outcomes:[u64;6],pub requested:u64,pub alive:[u64;7],pub unknown:[u64;7],
    pub rmst_lower:u64,pub rmst_upper:u64,pub observed_steps:u64,pub reached_steps:u64,pub histogram:[u64;CAP+1]
}
impl Default for Stopping{
    fn default()->Self{Self{outcomes:[0;6],requested:0,alive:[0;7],unknown:[0;7],rmst_lower:0,rmst_upper:0,observed_steps:0,reached_steps:0,histogram:[0;CAP+1]}}
}
impl Stopping{
    pub fn add(&mut self,p:&Path){
        let len=p.steps();assert!(len<=CAP);self.requested+=1;self.outcomes[outcome_index(p.outcome)]+=1;
        self.observed_steps+=len as u64;
        let reached=p.outcome==Outcome::Reached;
        if reached{self.reached_steps+=len as u64;self.histogram[len]+=1;}
        // Incomplete valid paths ending away from 1 establish tau>len.
        let known_prefix=!reached && p.outcome!=Outcome::InvalidInput && p.outcome!=Outcome::FixedComplete && *p.states.last().unwrap()!=1;
        for (i,t) in SURVIVAL.into_iter().enumerate(){
            if reached {self.alive[i]+=u64::from(len>t)}
            else if known_prefix && len>=t {self.alive[i]+=1}
            else {self.unknown[i]+=1}
        }
        self.rmst_lower+=if reached{len}else if known_prefix{(len+1).min(CAP)}else{0} as u64;
        self.rmst_upper+=if reached{len}else{CAP} as u64;
    }
    pub fn quantile(&self,num:u64,den:u64)->Option<usize>{
        let n=self.outcomes[0];if n==0{return None}assert!(num>0&&num<=den);
        let rank=(n*num).div_ceil(den);let mut cumulative=0;
        for (i,&v) in self.histogram.iter().enumerate(){cumulative+=v;if cumulative>=rank{return Some(i)}}unreachable!()
    }
}
#[derive(Default,Debug)]
pub struct Bigram{pub counts:[u64;4],pub normalized_sums:[f64;4],pub eligible_orbits:u64}
impl Bigram{
    pub fn add(&mut self,w:&[u8]){
        let mut local=[0u64;4];
        for pair in w.windows(2){assert!(pair[0]<=1&&pair[1]<=1);local[(2*pair[0]+pair[1])as usize]+=1;}
        let n=local.iter().sum::<u64>();
        if n>0{self.eligible_orbits+=1;for i in 0..4{self.counts[i]+=local[i];self.normalized_sums[i]+=local[i] as f64/n as f64;}}
    }
}
#[derive(Debug,Default)]
pub struct Windows{pub counts:BTreeMap<u32,u64>,pub total:u64,pub starts:u64}
impl Windows{
    pub fn add(&mut self,w:&[u8],width:usize){
        assert!((1..=32).contains(&width));self.starts+=1;
        let mask=if width==32{u32::MAX}else{(1u32<<width)-1};let mut key=0;
        for (i,&v) in w.iter().enumerate(){assert!(v<=1);key=((key<<1)|v as u32)&mask;
            if i+1>=width{*self.counts.entry(key).or_default()+=1;self.total+=1;}
        }
    }
}
#[derive(Debug,Default)]
pub struct Words{pub bigram:[Bigram;2],pub windows:[[Windows;5];2]}
impl Words{
    pub fn add(&mut self,p:&Path,index:usize){
        // Historical convention appends terminal marker only if reached.
        // For incomplete paths, observed-state convention is a prefix, not historical completion.
        for convention in 0..2{
            let w=p.word(convention==1);
            self.bigram[convention].add(&w);
            for (i,width) in WIDTHS.into_iter().enumerate(){if width<=8||index<40{self.windows[convention][i].add(&w,width)}}
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn windows(){let mut w=Windows::default();w.add(&[0,1,0,1],2);assert_eq!(w.total,3);assert_eq!(w.counts.get(&1),Some(&2));assert_eq!(w.counts.get(&2),Some(&1));let mut w=Windows::default();w.add(&[1;32],32);assert_eq!(w.counts.get(&u32::MAX),Some(&1));}
    #[test]fn empty(){let mut b=Bigram::default();b.add(&[]);b.add(&[1]);assert_eq!(b.eligible_orbits,0);assert_eq!(entropy(b.counts.iter()),None);}
    #[test]fn survival(){let mut s=Stopping::default();s.add(&Path{states:vec![1],outcome:Outcome::Reached});s.add(&Path{states:vec![4,2,1],outcome:Outcome::Reached});s.add(&Path{states:vec![27,82],outcome:Outcome::Overflow});assert_eq!(s.alive[0],2);assert_eq!(s.unknown[1],1);assert_eq!(s.rmst_lower,4);assert_eq!(s.rmst_upper,514);assert_eq!(s.quantile(1,2),Some(0));}
}
