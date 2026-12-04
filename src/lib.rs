use std::collections::HashMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Map { T, S, A, G, U }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { First, Fixed }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome { Reached, FixedComplete, Censored, Overflow, InvalidInput, BudgetExhausted }
#[derive(Debug, PartialEq, Eq)]
pub struct Orbit { pub map: Map, pub mode: Mode, pub start: u128, pub final_state: u128, pub cap: usize, pub outcome: Outcome, pub parity: Vec<u8> }
impl Orbit { pub fn steps(&self)->usize { self.parity.len() } pub fn terminal_parity(&self)->u8 { (self.final_state%2) as u8 } }
#[derive(Default, Debug)]
pub struct Budget { pub remaining: u64, pub logical: u64, pub physical: u64 }
impl Budget {
    pub fn new(n:u64)->Self { Self { remaining:n, ..Self::default() } }
    fn charge(&mut self,n:usize,physical:bool)->bool { let n=n as u64; if n>self.remaining {return false} self.remaining-=n; self.logical+=n; if physical {self.physical+=n;} true }
}
fn valid(m:Map,n:u128)->bool { (n>0 || m==Map::G) && (m!=Map::U || n%2==1) }
fn target(m:Map)->u128 { if m==Map::G {0} else {1} }
fn reference_step(m:Map,n:u128)->Option<u128>{
    match m {
        Map::A if n==1=>Some(1),
        Map::G if n<=1=>Some(0),
        Map::U=>{let mut y=n.checked_mul(3)?.checked_add(1)?;while y%2==0 {y/=2;}Some(y)},
        _ if n%2==0=>Some(n/2),
        Map::S=>Some(n.checked_mul(3)?.checked_add(1)?/2),
        _=>n.checked_mul(3)?.checked_add(1)
    }
}
fn fast_step(m:Map,n:u128)->Option<u128>{
    if m==Map::G && n<2 {return Some(0)}
    if m==Map::A && n==1 {return Some(n)}
    if n&1==0 {return Some(n>>1)}
    let y=n.checked_add(n)?.checked_add(n)?.checked_add(1)?;
    Some(match m {Map::S=>y>>1,Map::U=>y>>y.trailing_zeros(),_=>y})
}
fn initial(m:Map,mode:Mode,n:u128,cap:usize)->Orbit {Orbit{map:m,mode,start:n,final_state:n,cap,outcome:Outcome::InvalidInput,parity:Vec::new()}}
fn stop(r:&Orbit)->Option<Outcome>{
    if r.mode==Mode::First && r.final_state==target(r.map){Some(Outcome::Reached)}
    else if r.steps()==r.cap {Some(if r.mode==Mode::Fixed {Outcome::FixedComplete}else{Outcome::Censored})}
    else {None}
}
pub fn reference(m:Map,mode:Mode,n:u128,cap:usize,b:&mut Budget)->Orbit {
    let mut r=initial(m,mode,n,cap);if !valid(m,n){return r}
    loop {
        if let Some(o)=stop(&r){r.outcome=o;return r}
        if b.remaining==0 {r.outcome=Outcome::BudgetExhausted;return r}
        let Some(y)=reference_step(m,r.final_state) else {r.outcome=Outcome::Overflow;return r};
        b.charge(1,true);r.parity.push((r.final_state%2) as u8);r.final_state=y;
    }
}
#[derive(Default)]
pub struct Engine { cache:HashMap<(Map,u128),Vec<u8>>, bytes:usize, pub hits:u64 }
impl Engine {
    pub fn run(&mut self,m:Map,mode:Mode,n:u128,cap:usize,b:&mut Budget)->Orbit{
        let mut r=initial(m,mode,n,cap);if !valid(m,n){return r}
        let mut path=Vec::new();
        loop {
            if let Some(o)=stop(&r){r.outcome=o;break}
            if b.remaining==0 {r.outcome=Outcome::BudgetExhausted;break}
            if mode==Mode::First {
                if let Some(tail)=self.cache.get(&(m,r.final_state)) {
                    if tail.len()<=cap-r.steps() && tail.len() as u64<=b.remaining {
                        b.charge(tail.len(),false);r.parity.extend_from_slice(tail);r.final_state=target(m);self.hits+=1;r.outcome=Outcome::Reached;break
                    }
                }
            }
            let Some(y)=fast_step(m,r.final_state) else {r.outcome=Outcome::Overflow;break};
            if mode==Mode::First {path.push((r.final_state,r.steps()));}
            b.charge(1,true);r.parity.push((r.final_state&1) as u8);r.final_state=y;
        }
        if mode==Mode::First && r.outcome==Outcome::Reached {
            for (state,i) in path {let tail=&r.parity[i..];if self.cache.len()>=10000 || self.bytes+tail.len()>8*1024*1024 {break}if let std::collections::hash_map::Entry::Vacant(e)=self.cache.entry((m,state)){self.bytes+=tail.len();e.insert(tail.to_vec());}}
        }
        r
    }
}
#[cfg(test)]
mod tests{
use super::*;
#[test] fn edges(){
let mut e=Engine::default();let mut b=Budget::new(10000);
for m in [Map::T,Map::S,Map::A,Map::G,Map::U] {for mode in [Mode::First,Mode::Fixed]{for n in [0,1,2,3,27,1024,u128::MAX]{for cap in [0,1,3,128]{assert_eq!(reference(m,mode,n,cap,&mut b),e.run(m,mode,n,cap,&mut b));}}}}
}
#[test] fn known(){let mut b=Budget::new(1000);let mut e=Engine::default();
assert_eq!(e.run(Map::T,Mode::First,27,111,&mut b).steps(),111);
assert_eq!(e.run(Map::T,Mode::First,27,110,&mut b).outcome,Outcome::Censored);
assert_eq!(e.run(Map::T,Mode::Fixed,1,3,&mut b).parity,vec![1,0,0]);
assert_eq!(e.run(Map::G,Mode::First,1,1,&mut b).final_state,0);
assert_eq!(e.run(Map::T,Mode::First,u128::MAX,1,&mut b).outcome,Outcome::Overflow);
let mut small=Budget::new(1);assert_eq!(e.run(Map::T,Mode::First,27,111,&mut small).outcome,Outcome::BudgetExhausted);assert_eq!(small.logical,1);
}
}

pub mod grammar;
