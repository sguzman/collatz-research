//! C05 one-grid exploratory diagnostic; not a certified complex basin computation.
const SIDE:usize=128;
const CAP:usize=100;
const LARGE:f64=32.0;
const P:f64=std::f64::consts::PI;
#[derive(Clone,Copy,Debug)]
struct Z { re:f64, im:f64 }
impl Z {
    fn new(re:f64,im:f64)->Self{Self{re,im}}
    fn add(self,b:Self)->Self{Self::new(self.re+b.re,self.im+b.im)}
    fn mul(self,b:Self)->Self{Self::new(self.re*b.re-self.im*b.im,self.re*b.im+self.im*b.re)}
    fn scale(self,a:f64)->Self{Self::new(self.re*a,self.im*a)}
    fn norm(self)->f64{self.re.hypot(self.im)}
    fn finite(self)->bool{self.re.is_finite()&&self.im.is_finite()}
    fn conjugate(self)->Self{Self::new(self.re,-self.im)}
    fn distance(self,b:Self)->f64{self.add(b.scale(-1.0)).norm()}
}
fn f(z:Z)->Z {
    let a=P*z.re;let b=P*z.im;
    let cos=Z::new(a.cos()*b.cosh(),-a.sin()*b.sinh());
    z.scale(0.5).add(Z::new(1.,0.).add(cos.scale(-1.)).mul(Z::new(2.,0.).add(z.scale(5.))).scale(0.25))
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Kind{Zero,Cycle,Large,Nonfinite,Unresolved}
impl Kind{
    fn idx(self)->usize{match self{Self::Zero=>0,Self::Cycle=>1,Self::Large=>2,Self::Nonfinite=>3,Self::Unresolved=>4}}
    fn symbol(self)->char{['0','C','L','N','U'][self.idx()]}
}
fn classify(z:Z)->Option<Kind>{
    if !z.finite(){return Some(Kind::Nonfinite)}
    if z.norm()>LARGE{return Some(Kind::Large)}
    if z.norm()<=0.00005{return Some(Kind::Zero)}
    for (c,r) in [(1.,0.00005),(4.,0.000155),(2.,0.0000825)]{
        if z.distance(Z::new(c,0.))<=r{return Some(Kind::Cycle)}
    }None
}
fn orbit(mut z:Z,cap:usize)->(Kind,usize){
    assert!(cap<=CAP);
    for i in 0..=cap{
        if let Some(k)=classify(z){return(k,i)}
        if i==cap{return(Kind::Unresolved,i)}
        z=f(z);
    }unreachable!()
}
fn point(x:usize,y:usize)->Z{
    // rational cell centers; binary-exact coordinates.
    Z::new(-1.+6.*(x as f64+0.5)/SIDE as f64,-2.+4.*(y as f64+0.5)/SIDE as f64)
}
fn controls()->(usize,f64,usize,f64){
    let mut max_error=0.0f64;
    for n in 0..=32{
        let expected=if n%2==0{n as f64/2.}else{3.*n as f64+1.};
        max_error=max_error.max(f(Z::new(n as f64,0.)).distance(Z::new(expected,0.)));
    }
    assert!(max_error<=1e-10);
    let mut conjugate_error=0.0f64;
    let test=[Z::new(0.25,0.125),Z::new(1.25,0.5),Z::new(-0.75,1.),Z::new(4.25,0.25)];
    for z in test {conjugate_error=conjugate_error.max(f(z.conjugate()).distance(f(z).conjugate()));}
    assert!(conjugate_error<=1e-10);
    (33,max_error,8,conjugate_error)
}
fn main(){
    let (integer_checks,max_error,conjugate_evals,conjugate_error)=controls();
    let mut classes=[[Kind::Unresolved;SIDE];SIDE];
    let mut steps=[[0usize;SIDE];SIDE];
    let mut counts=[0usize;5];let mut step_counts=[0usize;5];
    for y in 0..SIDE{for x in 0..SIDE{
        let (k,n)=orbit(point(x,y),CAP);
        classes[y][x]=k;steps[y][x]=n;counts[k.idx()]+=1;step_counts[k.idx()]+=n;
    }}
    let mut class_mismatch=0;let mut step_mismatch=0;let mut max_step_difference=0;
    for y in 0..SIDE/2{for x in 0..SIDE{
        let other=SIDE-1-y;
        class_mismatch+=usize::from(classes[y][x]!=classes[other][x]);
        step_mismatch+=usize::from(steps[y][x]!=steps[other][x]);
        max_step_difference=max_step_difference.max(steps[y][x].abs_diff(steps[other][x]));
    }}
    let total:usize=step_counts.iter().sum();assert!(total<=SIDE*SIDE*CAP);
    assert_eq!(counts.iter().sum::<usize>(),SIDE*SIDE);
    println!("C05_SUMMARY {{\"side\":{SIDE},\"cap\":{CAP},\"rectangle\":[-1,5,-2,2],\"large_threshold\":{LARGE},\"classes\":[\"zero_disk\",\"cycle_disk\",\"large_threshold\",\"nonfinite\",\"unresolved\"],\"counts\":{counts:?},\"step_counts\":{step_counts:?},\"grid_steps\":{total},\"integer_checks\":{integer_checks},\"integer_max_abs_error\":{max_error},\"conjugate_evals\":{conjugate_evals},\"conjugate_max_abs_error\":{conjugate_error},\"mirror_pairs\":{},\"mirror_class_mismatch\":{class_mismatch},\"mirror_step_mismatch\":{step_mismatch},\"mirror_max_step_difference\":{max_step_difference}}}",SIDE*SIDE/2);
    for (y,row) in classes.iter().enumerate(){println!("C05_ROW {y:03} {}",row.iter().map(|k|k.symbol()).collect::<String>());}
    println!("C05_COMPLETE");
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn integer_and_conjugate(){controls();}
    #[test] fn disk_controls(){
        for (c,r,k) in [(0.,0.00005,Kind::Zero),(1.,0.00005,Kind::Cycle),(4.,0.000155,Kind::Cycle),(2.,0.0000825,Kind::Cycle)]{
            assert_eq!(orbit(Z::new(c,0.),CAP),(k,0));
            assert_eq!(orbit(Z::new(c,r/2.),CAP),(k,0));
        }
    }
    #[test] fn outcomes(){
        assert_eq!(orbit(Z::new(0.5,0.),0),(Kind::Unresolved,0));
        assert_eq!(orbit(Z::new(33.,0.),CAP),(Kind::Large,0));
        assert_eq!(orbit(Z::new(f64::NAN,0.),CAP),(Kind::Nonfinite,0));
    }
    #[test] fn geometry(){
        assert_eq!(point(0,0).distance(point(0,SIDE-1).conjugate()),0.);
        assert_eq!(point(SIDE-1,0).distance(point(SIDE-1,SIDE-1).conjugate()),0.);
    }
}
