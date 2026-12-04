//! Train-only conditional models and exact held-out sufficient statistics.
use std::collections::HashSet;
use crate::core::Path;
pub const GEO:[f64;8]=[0.5,0.25,0.125,0.0625,0.03125,0.015625,0.0078125,0.0078125];
#[derive(Clone,Copy,Debug,Default)]
pub struct Counts {
    pub first:[[u64;2];2],
    // previous source parity, current source parity, next state parity
    pub second:[[[u64;2];2];2],
    pub valuation:[u64;8],
    pub k_sum:u64,pub drift_sum:f64,
}
impl Counts {
    pub fn edge(&mut self,x:u128,y:u128,prev:Option<usize>,first:bool,second:bool){
        let a=(x&1) as usize;let z=(y&1) as usize;
        assert!(x>1&&y>0);assert!(a==0||z==0);
        if first {
            self.first[a][z]+=1;
            if a==1 {
                let k=y.trailing_zeros();assert!(k>=1);
                self.valuation[(k.min(8)-1)as usize]+=1;self.k_sum+=k as u64;
                self.drift_sum+=3.0f64.log2()+(1.0/(3.0*x as f64)).ln_1p()/std::f64::consts::LN_2-k as f64;
            }
        }
        if second {if let Some(p)=prev{assert!(p<=1);assert!(p==0||a==0);self.second[p][a][z]+=1;}}
    }
    pub fn path(&mut self,p:&Path){
        let mut prev=None;
        for edge in p.states.windows(2){self.edge(edge[0],edge[1],prev,true,true);prev=Some((edge[0]&1)as usize);}
    }
    pub fn merge(&mut self,other:&Self){
        for a in 0..2{for z in 0..2{self.first[a][z]+=other.first[a][z];for p in 0..2{self.second[p][a][z]+=other.second[p][a][z];}}}
        for k in 0..8{self.valuation[k]+=other.valuation[k];}
        self.k_sum+=other.k_sum;self.drift_sum+=other.drift_sum;
    }
}
fn smooth(row:[u64;2])->f64{(row[1]+1)as f64/(row[0]+row[1]+2)as f64}
#[derive(Debug,Clone,Copy)]
pub struct Models{pub first_even:f64,pub second_even:[f64;2],pub valuation:[f64;8]}
impl Models{
    pub fn fit(c:&Counts)->Self{
        let n=c.valuation.iter().sum::<u64>();
        Self{first_even:smooth(c.first[0]),second_even:[smooth(c.second[0][0]),smooth(c.second[1][0])],
             valuation:std::array::from_fn(|k|(c.valuation[k]+1)as f64/(n+8)as f64)}
    }
}
#[derive(Debug,Default,Clone,Copy)]
pub struct Score{pub n:u64,pub log_sum:f64,pub brier_sum:f64}
impl Score{
    fn binary(&mut self,row:[u64;2],p:f64){
        assert!((0.0..=1.0).contains(&p));
        for (z,&n) in row.iter().enumerate(){
            if n==0{continue}
            let q=if z==1{p}else{1.0-p};assert!(q>0.0);
            self.n+=n;self.log_sum-=n as f64*q.log2();
            self.brier_sum+=n as f64*(p-z as f64).powi(2);
        }
    }
    fn category(&mut self,counts:&[u64;8],p:&[f64;8]){
        assert!((p.iter().sum::<f64>()-1.0).abs()<1e-12);
        for (k,&n) in counts.iter().enumerate(){
            if n==0{continue}assert!(p[k]>0.0);
            self.n+=n;self.log_sum-=n as f64*p[k].log2();
            self.brier_sum+=n as f64*p.iter().enumerate().map(|(j,q)|(*q-(if j==k{1.0}else{0.0})).powi(2)).sum::<f64>();
        }
    }
    pub fn log_mean(&self)->Option<f64>{(self.n>0).then(||self.log_sum/self.n as f64)}
    pub fn brier_mean(&self)->Option<f64>{(self.n>0).then(||self.brier_sum/self.n as f64)}
}
// Score ordering is stable and shared by all aggregate and per-start reports.
pub const LABELS:[&str;12]=[
    "first_structural_all","first_fitted_all","first_structural_even","first_fitted_even",
    "second_structural_all","second_first_order_all","second_fitted_all",
    "second_structural_even","second_first_order_even","second_fitted_even",
    "valuation_geometric","valuation_fitted"];
pub fn score(c:&Counts,m:&Models)->[Score;12]{
    let mut out=[Score::default();12];
    for a in 0..2{
        let p=if a==0{0.5}else{0.0};let q=if a==0{m.first_even}else{0.0};
        out[0].binary(c.first[a],p);out[1].binary(c.first[a],q);
        if a==0{out[2].binary(c.first[a],p);out[3].binary(c.first[a],q);}
        for prev in 0..2{
            let r=if a==0{m.second_even[prev]}else{0.0};
            for (i,v) in [p,q,r].into_iter().enumerate(){out[4+i].binary(c.second[prev][a],v);if a==0{out[7+i].binary(c.second[prev][a],v);}}
        }
    }
    out[10].category(&c.valuation,&GEO);out[11].category(&c.valuation,&m.valuation);
    for ids in [[0,1],[2,3],[4,5],[5,6],[7,8],[8,9],[10,11]]{assert_eq!(out[ids[0]].n,out[ids[1]].n);}
    out
}
#[derive(Debug,Default)]
pub struct OrbitMeans{pub n:[u64;12],pub log_sum:[f64;12],pub brier_sum:[f64;12]}
impl OrbitMeans{
    pub fn add(&mut self,c:&Counts,m:&Models){for (i,s) in score(c,m).iter().enumerate(){if let(Some(log),Some(brier))=(s.log_mean(),s.brier_mean()){self.n[i]+=1;self.log_sum[i]+=log;self.brier_sum[i]+=brier;}}}
}
#[derive(Debug,Default)]
pub struct Shared {
    pub train:HashSet<u128>,pub test:HashSet<u128>,novel_contexts:HashSet<(usize,u128)>,
    pub visits:u64,pub seen_train_visits:u64,pub seen_train_unique:u64,
    pub novel:Counts,
}
impl Shared{
    pub fn train_path(&mut self,p:&Path){self.train.extend(p.states[..p.steps()].iter().copied());}
    pub fn test_path(&mut self,p:&Path){
        let mut prev=None;
        for edge in p.states.windows(2){
            let x=edge[0];let y=edge[1];self.visits+=1;
            let seen=self.train.contains(&x);let first=self.test.insert(x);
            if seen{self.seen_train_visits+=1;self.seen_train_unique+=u64::from(first);}
            else{
                let second=prev.is_some_and(|v|self.novel_contexts.insert((v,x)));
                self.novel.edge(x,y,prev,first,second);
            }
            prev=Some((x&1)as usize);
        }
    }
    pub fn novel_context_count(&self)->usize{self.novel_contexts.len()}
}
#[cfg(test)]
mod tests{
    use super::*;use collatz_substrate::Outcome;
    fn path(s:&[u128])->Path{Path{states:s.to_vec(),outcome:Outcome::Reached}}
    #[test]fn scores_and_fit(){
        let mut c=Counts::default();c.path(&path(&[3,10,5,16,8,4,2,1]));
        assert_eq!(c.first,[[3,2],[2,0]]);
        assert_eq!(c.valuation,[1,0,0,1,0,0,0,0]);
        assert_eq!(c.k_sum,5);let m=Models::fit(&c);assert_eq!(m.first_even,3.0/7.0);
        let s=score(&c,&m);assert_eq!(s[0].n,7);assert_eq!(s[2].n,5);assert_eq!(s[4].n,6);
        assert_eq!(s[0].log_sum,5.0);assert_eq!(s[0].brier_sum,1.25);assert_eq!(s[10].n,2);
        assert!(score(&Counts::default(),&m)[0].log_mean().is_none());
    }
    #[test]fn shared_tails(){
        let mut a=Shared::default();a.train_path(&path(&[4,2,1]));
        a.test_path(&path(&[8,4,2,1]));a.test_path(&path(&[16,8,4,2,1]));
        assert_eq!(a.visits,7);assert_eq!(a.seen_train_visits,4);
        assert_eq!(a.test.len(),4);assert_eq!(a.seen_train_unique,2);
        assert_eq!(a.novel.first[0][0],2);assert_eq!(a.novel_context_count(),1);
    }
}
