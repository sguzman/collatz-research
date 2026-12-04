//! C04 experiment; all orbit transitions share one ledger.
mod core;
mod stats;
mod model;
mod controls;
mod report;
use collatz_substrate::{Map,Mode,Outcome};
use crate::{core::{Ledger,Path,PhaseStats,CAP,LIMIT,walk,check_reference,starts},
    stats::{Stopping,Words},model::{Counts,Models,Shared,OrbitMeans}};
#[derive(Default)]
struct Group { stopping:Stopping, counts:Counts, means:OrbitMeans }
impl Group {
    fn add(&mut self,p:&Path,c:&Counts,m:Option<&Models>){
        self.stopping.add(p); self.counts.merge(c);
        if let Some(m)=m{self.means.add(c,m);}
    }
}
struct Split {
    all:Group, bands:[Group;10], parity:[Group;2],
    phase:[PhaseStats;2], words:Words, reference_checks:usize,
}
impl Default for Split{
    fn default()->Self{Self{all:Group::default(),bands:std::array::from_fn(|_|Group::default()),
        parity:std::array::from_fn(|_|Group::default()),phase:std::array::from_fn(|_|PhaseStats::default()),words:Words::default(),reference_checks:0}}
}
fn run_split(test:bool,m:Option<&Models>,shared:&mut Shared,l:&mut Ledger)->Split{
    assert_eq!(test,m.is_some());
    let mut a=Split::default();
    for (index,n) in starts(test).enumerate(){
        let p=walk(Map::T,Mode::First,n,CAP,l);
        if index<16{
            check_reference(&p,Map::T,Mode::First,CAP,l);a.reference_checks+=1;
        }
        let mut c=Counts::default();c.path(&p);
        a.all.add(&p,&c,m);
        a.bands[((n-1)/10000)as usize].add(&p,&c,m);
        a.parity[(n&1)as usize].add(&p,&c,m);
        for e in p.states.windows(2){a.phase[(e[0]&1)as usize].add(e[0],e[1]);}
        a.words.add(&p,index);
        if test{shared.test_path(&p)}else{shared.train_path(&p)}
    }
    assert_eq!(a.all.stopping.requested,4000);
    assert_eq!(a.all.counts.first.iter().flatten().sum::<u64>(),a.all.stopping.observed_steps);
    assert_eq!(a.phase.iter().map(|p|p.n).sum::<u64>(),a.all.stopping.observed_steps);
    a
}
fn main(){
    let mut l=Ledger::new(LIMIT);
    let audit=core::PhaseAudit::run();
    report::emit("phase_audit",&report::audit(&audit));
    let mut fixtures=0;
    for n in [1,2,3,27,97,1024]{
        let p=walk(Map::T,Mode::First,n,CAP,&mut l);
        check_reference(&p,Map::T,Mode::First,CAP,&mut l);
        assert_eq!(p.outcome,Outcome::Reached);
        if n==27{assert_eq!(p.steps(),111);}
        fixtures+=1;
    }
    let fixture_steps=l.used;
    let residue=controls::residues(&mut l);
    report::emit("residue_controls",&report::residue(&residue));
    let before_signal=l.used;
    let signal=controls::signal(&mut l);
    let signal_steps=l.used-before_signal;
    report::emit("signal_g97",&report::signal(&signal));
    let mut shared=Shared::default();
    let before_train=l.used;
    let train=run_split(false,None,&mut shared,&mut l);
    let train_charged=l.used-before_train;
    let m=Models::fit(&train.all.counts);
    report::emit("models",&report::models(&m));
    report_split("train",&train,None);
    let before_test=l.used;
    let test=run_split(true,Some(&m),&mut shared,&mut l);
    let test_charged=l.used-before_test;
    report_split("test",&test,Some(&m));
    assert_eq!(shared.visits,test.all.stopping.observed_steps);
    assert_eq!(shared.novel.first.iter().flatten().sum::<u64>() as usize,shared.test.len()-shared.seen_train_unique as usize);
    assert_eq!(shared.novel.second.iter().flatten().flatten().sum::<u64>() as usize,shared.novel_context_count());
    report::emit("shared",&report::shared(&shared,&m));
    assert_eq!(l.used,fixture_steps+residue.transitions+signal_steps+train_charged+test_charged);
    report::emit("ledger",&format!("{{\"limit\":{},\"used\":{},\"fixture_transitions\":{},\"fixture_checks\":{},\"residue_transitions\":{},\"signal_transitions\":{},\"train_charged\":{},\"test_charged\":{},\"train_reference_checks\":{},\"test_reference_checks\":{},\"train_primary\":{},\"test_primary\":{}}}",l.limit,l.used,fixture_steps,fixtures,residue.transitions,signal_steps,train_charged,test_charged,train.reference_checks,test.reference_checks,train.all.stopping.observed_steps,test.all.stopping.observed_steps));
    println!("C04_COMPLETE");
}
fn report_split(name:&str,a:&Split,m:Option<&Models>){
    report::emit(&format!("{name}_all"),&report::group(&a.all,m,true));
    for (i,g) in a.bands.iter().enumerate(){report::emit(&format!("{name}_band_{i}"),&report::group(g,m,false));}
    for (i,g) in a.parity.iter().enumerate(){report::emit(&format!("{name}_parity_{i}"),&report::group(g,m,false));}
    report::emit(&format!("{name}_phase"),&format!("[{},{}]",report::phase(&a.phase[0]),report::phase(&a.phase[1])));
    report::emit(&format!("{name}_words"),&report::words(&a.words));
}
