//! C04 checked trajectory and dyadic metric primitives.
//! No executable entrypoint: the campaign runner will own the single ledger.
use collatz_substrate::{Budget,Map,Mode,Outcome,reference};

pub const LIMIT:u64=10_000_000;
pub const CAP:usize=512;
pub const WIDTHS:[usize;5]=[2,4,8,16,32];

#[derive(Debug)]
pub struct Ledger { pub used:u64, pub limit:u64 }
impl Ledger {
    pub fn new(limit:u64)->Self { assert!(limit<=LIMIT); Self{used:0,limit} }
    pub fn remaining(&self)->u64 { self.limit-self.used }
    pub fn charge(&mut self,n:u64)->bool {
        if n>self.remaining(){return false}
        self.used+=n;true
    }
}
#[derive(Debug)]
pub struct Path { pub states:Vec<u128>, pub outcome:Outcome }
impl Path {
    pub fn steps(&self)->usize {self.states.len()-1}
    pub fn word(&self,terminal:bool)->Vec<u8>{
        let n=self.steps()+usize::from(terminal);
        self.states[..n].iter().map(|v|(v&1) as u8).collect()
    }
}
pub fn step(map:Map,n:u128)->Option<u128>{
    match map {
        Map::G if n<=1=>Some(0),
        Map::A if n==1=>Some(1),
        Map::T|Map::S|Map::A|Map::G if n&1==0=>Some(n/2),
        Map::T|Map::A|Map::G=>n.checked_mul(3)?.checked_add(1),
        Map::S=>Some(n.checked_mul(3)?.checked_add(1)?/2),
        Map::U=>None, // Not used in this campaign.
    }
}
pub fn walk(map:Map,mode:Mode,start:u128,cap:usize,l:&mut Ledger)->Path{
    let mut p=Path{states:vec![start],outcome:Outcome::InvalidInput};
    if map==Map::U || (start==0 && map!=Map::G){return p}
    let target=if map==Map::G{0}else{1};
    loop{
        let n=*p.states.last().unwrap();
        if mode==Mode::First && n==target{p.outcome=Outcome::Reached;break}
        if p.steps()==cap{p.outcome=if mode==Mode::Fixed{Outcome::FixedComplete}else{Outcome::Censored};break}
        if l.remaining()==0{p.outcome=Outcome::BudgetExhausted;break}
        let Some(y)=step(map,n) else {p.outcome=Outcome::Overflow;break};
        assert!(l.charge(1));
        p.states.push(y);
    }p
}
/// Independent reference replay. Charge actual executed reference transitions.
pub fn check_reference(p:&Path,map:Map,mode:Mode,cap:usize,l:&mut Ledger){
    let mut b=Budget::new(l.remaining());
    let r=reference(map,mode,p.states[0],cap,&mut b);
    assert!(l.charge(b.logical));assert_eq!(b.logical,b.physical);
    assert_eq!(r.outcome,p.outcome);
    assert_eq!(r.parity,p.word(false));
    assert_eq!(r.final_state,*p.states.last().unwrap());
}
pub fn starts(test:bool)->impl Iterator<Item=u128>{
    (0..100u128).flat_map(move |j|(1..=40u128).map(move |i|1000*j+i+if test{500}else{0}))
}
#[derive(Debug,Clone,Copy)]
pub struct Phase{pub k:u32,pub lower:u128,pub upper:u128,pub mantissa:u128,pub d:f64,pub phi:f64,pub upper_phi:f64}
pub fn phase(n:u128)->Phase{
    assert!(n>0);
    let k=127-n.leading_zeros();
    let b=1u128<<k;
    let lower=n-b;let upper=b-lower;
    let d=lower as f64/b as f64;
    let g=upper as f64/(2.0*b as f64);
    let upper_phi=-(-g).ln_1p()/std::f64::consts::LN_2;
    let phi=if lower<=b/2 { d.ln_1p()/std::f64::consts::LN_2 } else {1.0-upper_phi};
    Phase{k,lower,upper,mantissa:n<<(127-k),d,phi,upper_phi}
}
#[derive(Default,Debug)]
pub struct PhaseAudit {pub fixtures:u64,pub naive_floor_errors:u64,pub rounded_one:u64,pub lost_lower:u64,pub lost_upper:u64,pub even_checks:u64}
impl PhaseAudit{
    fn fixture(&mut self,n:u128){
        let p=phase(n);self.fixtures+=1;
        self.naive_floor_errors+=u64::from((n as f64).log2().floor() as u32!=p.k);
        self.rounded_one+=u64::from(p.phi==1.0);
        self.lost_lower+=u64::from(p.lower>0 && p.phi<=0.0);
        self.lost_upper+=u64::from(p.upper_phi<=0.0);
        assert_eq!(p.lower==0,n.is_power_of_two());
        assert!(p.phi.is_finite()&&p.upper_phi.is_finite());
        if n%2==0{let q=phase(n/2);self.even_checks+=1;
            assert_eq!(p.mantissa,q.mantissa);assert_eq!(p.k,q.k+1);
        }
    }
    pub fn run()->Self{
        let mut a=Self::default();
        for k in 1..=127{let b=1u128<<k;for n in [b-1,b,b+1]{a.fixture(n)}}
        a.fixture(u128::MAX);
        assert_eq!(a.lost_lower,0);assert_eq!(a.lost_upper,0);a
    }
}
#[derive(Default,Debug)]
pub struct PhaseStats{pub n:u64,pub signs:[u64;3],pub bucket:[u64;4],pub lower_sum:f64,pub upper_sum:f64,pub displacement_sum:f64,pub growth_sum:f64,pub max_identity_error:f64,pub rounded_one:u64}
impl PhaseStats {
    pub fn add(&mut self,x:u128,y:u128){
        let a=phase(x);let b=phase(y);
        let odd=x&1==1;let dk=b.k as i32-a.k as i32;
        if odd{assert!(dk==1||dk==2)}else{assert_eq!(dk,-1);assert_eq!(a.mantissa,b.mantissa);}
        assert!((-1..=2).contains(&dk));
        let sign=match b.mantissa.cmp(&a.mantissa){std::cmp::Ordering::Less=>0,std::cmp::Ordering::Equal=>1,std::cmp::Ordering::Greater=>2};
        self.n+=1;self.signs[sign]+=1;self.bucket[(dk+1)as usize]+=1;
        self.lower_sum+=a.lower as f64;self.upper_sum+=a.upper as f64;self.displacement_sum+=a.d;
        let growth=if odd {3.0f64.log2()+(1.0/(3.0*x as f64)).ln_1p()/std::f64::consts::LN_2}else{-1.0};
        self.growth_sum+=growth;
        let err=((b.phi-a.phi)-(growth-dk as f64)).abs();
        assert!(err<=1e-12);self.max_identity_error=self.max_identity_error.max(err);
        self.rounded_one+=u64::from(a.phi==1.0);
    }
}
/// Pure diagnostic: these fixtures make no orbit transitions.
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn boundary_precision(){let a=PhaseAudit::run();assert_eq!(a.fixtures,382);assert!(a.naive_floor_errors>0);assert!(a.rounded_one>0);}
    #[test]fn split(){let a:Vec<_>=starts(false).collect();let b:Vec<_>=starts(true).collect();assert_eq!(a.len(),4000);assert_eq!(b.len(),4000);assert_eq!(a[0],1);assert_eq!(b[0],501);assert_eq!(a[3999],99040);assert_eq!(b[3999],99540);assert!(a.iter().all(|x|b.binary_search(x).is_err()));}
    #[test]fn ledger_only(){let mut l=Ledger::new(3);assert!(l.charge(2));assert!(!l.charge(2));assert!(l.charge(1));assert_eq!(l.remaining(),0);}
}
