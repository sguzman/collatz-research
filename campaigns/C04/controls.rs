//! Fixed residue controls and explicitly specified Haar signal diagnostic.
use std::collections::BTreeMap;
use collatz_substrate::{Map,Mode,Outcome};
use crate::{core::{walk,step,Ledger},stats::entropy};

#[derive(Debug)]
pub struct Residues{pub words:usize,pub prefix_distinct:[usize;12],pub valuation:[u64;8],pub transitions:u64}
pub fn residues(l:&mut Ledger)->Residues{
    let before=l.used;let mut counts=[0u16;4096];
    for n in 1..=4096{
        let p=walk(Map::S,Mode::Fixed,n,12,l);
        assert_eq!(p.outcome,Outcome::FixedComplete);
        let key=p.word(false).into_iter().fold(0usize,|a,b|(a<<1)|b as usize);
        counts[key]+=1;
    }
    assert!(counts.iter().all(|&n|n==1));
    let mut prefix_distinct=[0;12];
    for width in 1..=12{
        let size=1usize<<(12-width);
        for group in counts.chunks_exact(size){assert_eq!(group.iter().map(|&x|x as usize).sum::<usize>(),size);}
        prefix_distinct[width-1]=1usize<<width;
    }
    let mut valuation=[0u64;8];
    for n in (1..=255u128).step_by(2){
        assert!(l.remaining()>0);let y=step(Map::T,n).unwrap();assert!(l.charge(1));
        let k=y.trailing_zeros();assert!(k>=1);valuation[(k.min(8)-1)as usize]+=1;
    }
    assert_eq!(valuation,[64,32,16,8,4,2,1,1]);
    Residues{words:counts.len(),prefix_distinct,valuation,transitions:l.used-before}
}
#[derive(Debug)]
pub struct Haar{pub input_energy:f64,pub detail_energy:[f64;7],pub scaling_energy:f64,pub relative_error:f64}
pub fn haar(mut x:[f64;128])->Haar{
    let input_energy=x.iter().map(|v|v*v).sum::<f64>();
    let mut detail_energy=[0.;7];let mut len=128;
    for e in &mut detail_energy{
        let mut next=[0.;128];
        for i in 0..len/2{
            let a=x[2*i];let b=x[2*i+1];let s=std::f64::consts::FRAC_1_SQRT_2;
            next[i]=(a+b)*s;let d=(a-b)*s;*e+=d*d;
        }
        x=next;len/=2;
    }
    let scaling_energy=x[0]*x[0];
    let residual=(input_energy-(scaling_energy+detail_energy.iter().sum::<f64>())).abs()/input_energy.max(1.0);
    assert!(residual<=1e-10);
    Haar{input_energy,detail_energy,scaling_energy,relative_error:residual}
}
#[derive(Debug)]
pub struct Signal{
    pub states:usize,pub first_zero:Option<usize>,pub zeros:usize,pub distinct:usize,
    pub entropy_bits:f64,pub entropy_nats:f64,pub parity:[u64;2],pub parity_entropy_bits:f64,
    pub inexact_casts:usize,pub padding:usize,pub haar:Haar,
}
pub fn signal(l:&mut Ledger)->Signal{
    let p=walk(Map::G,Mode::Fixed,97,119,l);assert_eq!(p.outcome,Outcome::FixedComplete);assert_eq!(p.states.len(),120);
    let mut counts=BTreeMap::<u128,u64>::new();let mut parity=[0u64;2];let mut x=[0.;128];let mut inexact_casts=0;
    for (i,&n) in p.states.iter().enumerate(){
        *counts.entry(n).or_default()+=1;parity[(n&1)as usize]+=1;
        let f=n as f64;x[i]=f;
        // Exactness of binary64 integer representation, including u128::MAX.
        let bits=128-n.leading_zeros();
        if bits>53&&n.trailing_zeros()<bits-53{inexact_casts+=1;}
    }
    let h=entropy(counts.values()).unwrap();
    Signal{states:p.states.len(),first_zero:p.states.iter().position(|&v|v==0),
        zeros:p.states.iter().filter(|&&v|v==0).count(),distinct:counts.len(),entropy_bits:h,
        entropy_nats:h*std::f64::consts::LN_2,parity,parity_entropy_bits:entropy(parity.iter()).unwrap(),
        inexact_casts,padding:128-p.states.len(),haar:haar(x)}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn constant_haar(){let h=haar([2.0;128]);assert_eq!(h.input_energy,512.0);assert!(h.detail_energy.iter().all(|&x|x==0.0));assert!((h.scaling_energy-512.0).abs()<1e-10);}
    #[test]fn alternating_haar(){let h=haar(std::array::from_fn(|i|if i%2==0{1.0}else{-1.0}));assert!((h.detail_energy[0]-128.0).abs()<1e-10);assert_eq!(h.scaling_energy,0.0);}
}
