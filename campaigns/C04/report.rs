//! Compact, deterministic JSON lines. Numeric arrays use Rust Debug syntax,
//! which is JSON-compatible for finite numbers. Missing metrics are null.
use crate::{Group,core::{PhaseStats,PhaseAudit,WIDTHS},stats::{Stopping,Words,entropy,SURVIVAL},
    model::{Counts,Models,Score,OrbitMeans,Shared,score,LABELS,GEO},
    controls::{Residues,Signal}};
fn f(x:f64)->String{assert!(x.is_finite());x.to_string()}
fn opt(x:Option<f64>)->String{x.map(f).unwrap_or_else(||"null".into())}
fn ratio(x:f64,n:u64)->String{opt((n>0).then(||x/n as f64))}
fn usize_opt(x:Option<usize>)->String{x.map(|v|v.to_string()).unwrap_or_else(||"null".into())}
pub fn emit(section:&str,body:&str){println!("C04_RESULT {{\"section\":\"{section}\",\"data\":{body}}}");}
pub fn stopping(s:&Stopping,hist:bool)->String{
    let n=s.requested;
    let histogram=if hist{format!(",\"reached_histogram\":{:?}",s.histogram)}else{String::new()};
    format!("{{\"requested\":{n},\"outcomes\":{:?},\"observed_steps\":{},\"reached_steps\":{},\"reached_mean\":{},\"median\":{},\"p90\":{},\"p99\":{},\"survival_times\":{:?},\"survival_known_alive\":{:?},\"survival_unknown\":{:?},\"rmst_lower_sum\":{},\"rmst_upper_sum\":{},\"rmst_lower_mean\":{},\"rmst_upper_mean\":{}{histogram}}}",
        s.outcomes,s.observed_steps,s.reached_steps,ratio(s.reached_steps as f64,s.outcomes[0]),usize_opt(s.quantile(1,2)),usize_opt(s.quantile(9,10)),usize_opt(s.quantile(99,100)),SURVIVAL,s.alive,s.unknown,s.rmst_lower,s.rmst_upper,ratio(s.rmst_lower as f64,n),ratio(s.rmst_upper as f64,n))
}
pub fn counts(c:&Counts)->String{
    let n=c.valuation.iter().sum::<u64>();
    format!("{{\"first\":{:?},\"second\":{:?},\"valuation\":{:?},\"k_sum\":{},\"mean_k\":{},\"drift_sum\":{},\"mean_odd_only_log_drift\":{}}}",c.first,c.second,c.valuation,c.k_sum,ratio(c.k_sum as f64,n),f(c.drift_sum),ratio(c.drift_sum,n))
}
pub fn models(m:&Models)->String{
    format!("{{\"first_even\":{},\"second_even\":{:?},\"valuation\":{:?},\"geometric\":{:?}}}",f(m.first_even),m.second_even,m.valuation,GEO)
}
fn scores(s:&[Score;12])->String{
    let rows=LABELS.iter().zip(s.iter()).map(|(label,v)|format!("\"{label}\":{{\"n\":{},\"log_bits\":{},\"brier\":{}}}",v.n,opt(v.log_mean()),opt(v.brier_mean()))).collect::<Vec<_>>().join(",");
    format!("{{{rows}}}")
}
fn means(a:&OrbitMeans)->String{
    let rows=LABELS.iter().enumerate().map(|(i,label)|format!("\"{label}\":{{\"n\":{},\"log_bits\":{},\"brier\":{}}}",a.n[i],ratio(a.log_sum[i],a.n[i]),ratio(a.brier_sum[i],a.n[i]))).collect::<Vec<_>>().join(",");
    format!("{{{rows}}}")
}
pub fn group(g:&Group,m:Option<&Models>,hist:bool)->String{
    let extra=m.map(|m|format!(",\"scores\":{},\"per_start_scores\":{}",scores(&score(&g.counts,m)),means(&g.means))).unwrap_or_default();
    format!("{{\"stopping\":{},\"counts\":{}{extra}}}",stopping(&g.stopping,hist),counts(&g.counts))
}
pub fn phase(p:&PhaseStats)->String{
    format!("{{\"n\":{},\"signs_down_equal_up\":{:?},\"bucket_changes_minus1_0_1_2\":{:?},\"mean_lower_gap\":{},\"mean_upper_gap\":{},\"mean_displacement\":{},\"mean_log_growth\":{},\"max_identity_error\":{},\"rounded_one\":{}}}",p.n,p.signs,p.bucket,ratio(p.lower_sum,p.n),ratio(p.upper_sum,p.n),ratio(p.displacement_sum,p.n),ratio(p.growth_sum,p.n),f(p.max_identity_error),p.rounded_one)
}
pub fn audit(a:&PhaseAudit)->String{
    format!("{{\"fixtures\":{},\"naive_floor_errors\":{},\"rounded_one\":{},\"lost_lower\":{},\"lost_upper\":{},\"even_checks\":{}}}",a.fixtures,a.naive_floor_errors,a.rounded_one,a.lost_lower,a.lost_upper,a.even_checks)
}
pub fn words(w:&Words)->String{
    let mut rows=Vec::new();
    for i in 0..2{
        let b=&w.bigram[i];let n=b.counts.iter().sum::<u64>();
        let pooled=(0..4).map(|j|ratio(b.counts[j] as f64,n)).collect::<Vec<_>>().join(",");
        let orbit=(0..4).map(|j|ratio(b.normalized_sums[j],b.eligible_orbits)).collect::<Vec<_>>().join(",");
        let ws=w.windows[i].iter().zip(WIDTHS).map(|(w,width)|{
            let h=entropy(w.counts.values());
            format!("{{\"width\":{width},\"starts\":{},\"windows\":{},\"distinct\":{},\"entropy_bits\":{},\"entropy_per_symbol\":{}}}",w.starts,w.total,w.counts.len(),opt(h),opt(h.map(|h|h/width as f64)))
        }).collect::<Vec<_>>().join(",");
        let convention=if i==0{"executed"}else{"observed_states"};
        rows.push(format!("{{\"convention\":\"{convention}\",\"bigram_counts\":{:?},\"eligible_orbits\":{},\"pooled_frequencies\":[{pooled}],\"orbit_weighted_frequencies\":[{orbit}],\"windows\":[{ws}]}}",b.counts,b.eligible_orbits));
    }
    format!("[{}]",rows.join(","))
}
pub fn residue(r:&Residues)->String{
    format!("{{\"words\":{},\"prefix_distinct\":{:?},\"valuation\":{:?},\"transitions\":{}}}",r.words,r.prefix_distinct,r.valuation,r.transitions)
}
pub fn signal(s:&Signal)->String{
    let h=&s.haar;
    format!("{{\"states\":{},\"first_zero\":{},\"zeros\":{},\"distinct\":{},\"entropy_bits\":{},\"entropy_nats\":{},\"parity\":{:?},\"parity_entropy_bits\":{},\"inexact_casts\":{},\"padding\":{},\"haar\":{{\"input_energy\":{},\"detail_energy\":{:?},\"scaling_energy\":{},\"relative_error\":{}}}}}",s.states,usize_opt(s.first_zero),s.zeros,s.distinct,f(s.entropy_bits),f(s.entropy_nats),s.parity,f(s.parity_entropy_bits),s.inexact_casts,s.padding,f(h.input_energy),h.detail_energy,f(h.scaling_energy),f(h.relative_error))
}
pub fn shared(s:&Shared,m:&Models)->String{
    format!("{{\"train_unique\":{},\"test_unique\":{},\"test_visits\":{},\"seen_train_visits\":{},\"seen_train_unique\":{},\"seen_train_fraction\":{},\"novel_contexts\":{},\"novel_counts\":{},\"novel_scores\":{}}}",s.train.len(),s.test.len(),s.visits,s.seen_train_visits,s.seen_train_unique,ratio(s.seen_train_visits as f64,s.visits),s.novel_context_count(),counts(&s.novel),scores(&score(&s.novel,m)))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn missing_metrics(){assert_eq!(ratio(0.0,0),"null");assert_eq!(usize_opt(None),"null");assert_eq!(ratio(4.0,2),"2");}
}
