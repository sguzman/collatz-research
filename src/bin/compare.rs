use collatz_substrate::{reference,Budget,Engine,Map,Mode,Outcome};
const LIMIT:u64=9_900_000;
const CAP:usize=10_000;
const SEED:u64=0x6a09e667f3bcc909;
fn main(){
 let mut b=Budget::new(LIMIT);let mut e=Engine::default();
 let mut seed=SEED;let mut pairs=0u64;let mut contiguous=0u64;let mut sampled=0u64;
 let mut outcomes=[0u64;6];let mut per_map=[0u64;5];let mut per_mode=[0u64;2];
 let mut physical_ref=0u64;let mut physical_fast=0u64;
 // Reserve worst-case cost of both engines before a comparison, so neither is
 // artificially censored by the other's use of the shared aggregate budget.
 'outer: for i in 0..20000u64{
    let n=if i%2==0 {i/2+1} else {seed^=seed<<13;seed^=seed>>7;seed^=seed<<17;seed%100000+1};
    for (mi,m) in [Map::T,Map::S,Map::A,Map::G,Map::U].into_iter().enumerate(){
       if m==Map::U && n%2==0 {continue}
       for (oi,mode) in [Mode::First,Mode::Fixed].into_iter().enumerate(){
          let cap=if mode==Mode::First {CAP} else {16};
          if b.remaining<2*cap as u64 {break 'outer}
          let before=b.physical;let a=reference(m,mode,n as u128,cap,&mut b);physical_ref+=b.physical-before;
          let before=b.physical;let f=e.run(m,mode,n as u128,cap,&mut b);physical_fast+=b.physical-before;
          if a!=f {eprintln!("MISMATCH seed={SEED} i={i} n={n} map={m:?} mode={mode:?} cap={cap} reference={a:?} optimized={f:?}");std::process::exit(1)}
          outcomes[match a.outcome{Outcome::Reached=>0,Outcome::FixedComplete=>1,Outcome::Censored=>2,Outcome::Overflow=>3,Outcome::InvalidInput=>4,Outcome::BudgetExhausted=>5}]+=1;
          pairs+=1;per_map[mi]+=1;per_mode[oi]+=1;
       }
    }
    if i%2==0 {contiguous+=1}else{sampled+=1}
 }
 assert_eq!(b.physical,physical_ref+physical_fast);
 assert!(b.logical<=LIMIT);
 println!("C02_RESULT {{\"seed\":{},\"requested_contiguous\":10000,\"requested_seeded\":10000,\"fully_compared_contiguous\":{},\"fully_compared_seeded\":{},\"pairs\":{},\"logical_transitions\":{},\"physical_reference\":{},\"physical_optimized\":{},\"cache_hits\":{},\"outcomes_reached_fixed_censored_overflow_invalid_budget\":{:?},\"pairs_by_map_T_S_A_G_U\":{:?},\"pairs_by_mode_first_fixed\":{:?}}}",SEED,contiguous,sampled,pairs,b.logical,physical_ref,physical_fast,e.hits,outcomes,per_map,per_mode);
}
