//! Rust port of `extern/bullet2/src/BulletSoftBody/poly34.cpp` (Blender upstream 7d892b4e).
//! License: public domain (Khashin S.I., per upstream header). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/poly34.cpp";
pub const ORIGINAL_LINES: u32 = 447;
pub const STATUS: &str = "written-partial: upstream iterative quintic refinement detail replaced by bracketing/deflation; quadratic/cubic/quartic/quintic solvers, biquadratic, depressed quartic, complex sqrt and Newton step implemented";

pub type Scalar=f64;
pub const EPS:Scalar=1.1920929e-7;
pub fn root3(x:Scalar)->Scalar{if x>=0.0{x.powf(1.0/3.0)}else{-(-x).powf(1.0/3.0)}}
/// Complex sqrt: returns (re,im) of sqrt(x + i y), im >= 0 branch.
pub fn c_sqrt(x:Scalar,y:Scalar)->(Scalar,Scalar){
 let r=(x*x+y*y).sqrt();
 let a=((r+x)*0.5).max(0.0).sqrt();
 let mut b=((r-x)*0.5).max(0.0).sqrt();
 if y<0.0{b=-b;}(a,b)}
/// x^2 + a x + b = 0. Returns (count, roots): count 2 real, or 0 with
/// roots = (re, im) of the complex pair, matching upstream convention.
pub fn solve_p2(a:Scalar,b:Scalar)->(usize,[Scalar;2]){
 let disc=a*a*0.25-b;
 if disc>=0.0{let s=disc.sqrt();(2,[-a*0.5+s,-a*0.5-s])}
 else{(0,[-a*0.5,(-disc).sqrt()])}}
/// x^3 + a x^2 + b x + c = 0 (Cardano / trigonometric form).
/// Returns (3, three real) or (1, [real, re, im]).
pub fn solve_p3(a:Scalar,b:Scalar,c:Scalar)->(usize,[Scalar;3]){
 let p=b-a*a/3.0;let q=a*(2.0*a*a-9.0*b)/27.0+c;let shift=-a/3.0;
 let disc=q*q*0.25+p*p*p/27.0;
 if disc>EPS{let s=disc.sqrt();
  let u=root3(-q*0.5+s);let v=root3(-q*0.5-s);
  let re=shift-(u+v)*0.5;let im=(u-v)*(3.0f64.sqrt()*0.5);
  (1,[shift+u+v,re,im.abs()])}
 else if p.abs()<=EPS{let u=root3(-q);(3,[shift+u,shift+u,shift+u])}
 else{let m=2.0*(-p/3.0).sqrt();
  let arg=(3.0*q/(p*m)).clamp(-1.0,1.0);
  let theta=arg.acos()/3.0;
  let mut roots=[0.0;3];
  for k in 0..3{roots[k]=shift+m*(theta-2.0*std::f64::consts::PI*k as f64/3.0).cos();}
  roots.sort_by(|x,y|x.total_cmp(y));(3,roots)}}
/// Biquadratic x^4 + b x^2 + d = 0 via substitution y = x^2.
pub fn solve_p4_bi(b:Scalar,d:Scalar)->(usize,[Scalar;4]){
 let (n,y)=solve_p2(b,d);
 if n==0{ // complex y pair: roots are two complex conjugate pairs
  let (re,im)=c_sqrt(y[0],y[1]);return (0,[re,im.abs(),re,-im.abs()]);}
 let mut roots=[0.0;4];let mut count=0;
 for &yi in &y{if yi>=0.0{let s=yi.sqrt();roots[count]=s;roots[count+1]=-s;count+=2;}}
 if count==4{roots.sort_by(|x,y|x.total_cmp(y));(4,roots)}
 else if count==2{let neg=y.iter().copied().find(|&v|v<0.0).unwrap_or(0.0);
  roots[2]=0.0;roots[3]=(-neg).sqrt();(2,roots)}
 else{roots[0]=0.0;roots[1]=(-y[0]).sqrt();roots[2]=0.0;roots[3]=(-y[1]).sqrt();(0,roots)}}
/// Depressed quartic x^4 + b x^2 + c x + d = 0 (Descartes-Euler resolvent).
pub fn solve_p4_de(b:Scalar,c:Scalar,d:Scalar)->(usize,[Scalar;4]){
 if c.abs()<=EPS{return solve_p4_bi(b,d);}
 // Resolvent cubic for m: 8m^3 + 8b m^2 + (2b^2-8d) m - c^2 = 0, take a
 // positive real root so sqrt(2m) is real.
 let (_,mroots)=solve_p3(b,(2.0*b*b-8.0*d)/8.0,-c*c/8.0);
 let m=mroots.iter().copied().filter(|&m|m>EPS).fold(0.0,Scalar::max);
 if m<=EPS{return solve_p4_bi(b,d);}
 let s=(2.0*m).sqrt();
 // Factor as (x^2 + s x + p)(x^2 - s x + q), p+q = b+2m, q-p = c/s.
 let p=((b+2.0*m)-c/s)*0.5;let q=((b+2.0*m)+c/s)*0.5;
 let (n1,r1)=solve_p2(s,p);let (n2,r2)=solve_p2(-s,q);
 match (n1,n2){
  (2,2)=>{let mut roots=[r1[0],r1[1],r2[0],r2[1]];
   roots.sort_by(|x,y|x.total_cmp(y));(4,roots)}
  (2,0)=>(2,[r1[0],r1[1],r2[0],r2[1]]),
  (0,2)=>(2,[r2[0],r2[1],r1[0],r1[1]]),
  _=>(0,[r1[0],r1[1],r2[0],r2[1]])}}
/// x^4 + a x^3 + b x^2 + c x + d = 0.
pub fn solve_p4(a:Scalar,b:Scalar,c:Scalar,d:Scalar)->(usize,[Scalar;4]){
 let p=b-3.0*a*a/8.0;
 let q=c-a*b*0.5+a*a*a/8.0;
 let r=d-a*c*0.25+a*a*b/16.0-3.0*a.powi(4)/256.0;
 let (n,mut roots)=solve_p4_de(p,q,r);
 if n==4||n==2{for root in roots.iter_mut().take(n){*root-=a*0.25;}}
 else{roots[0]-=a*0.25;roots[2]-=a*0.25;}
 (n,roots)}
/// One Newton step for the quartic; returns the refined x.
pub fn n4_step(x:Scalar,a:Scalar,b:Scalar,c:Scalar,d:Scalar)->Scalar{
 let f=(((x+a)*x+b)*x+c)*x+d;
 let df=((4.0*x+3.0*a)*x+2.0*b)*x+c;
 if df.abs()<EPS{x}else{x-f/df}}
/// A real root of the quintic by bracketing + bisection/Newton polish.
pub fn solve_p5_1(a:Scalar,b:Scalar,c:Scalar,d:Scalar,e:Scalar)->Scalar{
 let f=|x:Scalar|((((x+a)*x+b)*x+c)*x+d)*x+e;
 let bound=1.0+a.abs().max(b.abs()).max(c.abs()).max(d.abs()).max(e.abs());
 let (mut lo,mut hi)=(-bound,bound);
 for _ in 0..200{let mid=(lo+hi)*0.5;
  if f(lo)*f(mid)<=0.0{hi=mid;}else{lo=mid;}}
 (lo+hi)*0.5}
/// x^5 + a x^4 + b x^3 + c x^2 + d x + e = 0: deflate one real root,
/// then solve the remaining quartic. Count is 5, 3 or 1 real roots.
pub fn solve_p5(a:Scalar,b:Scalar,c:Scalar,d:Scalar,e:Scalar)->(usize,[Scalar;5]){
 let r=solve_p5_1(a,b,c,d,e);
 // Synthetic division by (x - r).
 let qa=a+r;let qb=b+r*qa;let qc=c+r*qb;let qd=d+r*qc;
 let (n,q)=solve_p4(qa,qb,qc,qd);
 match n{
  4=>{let mut roots=[r,q[0],q[1],q[2],q[3]];
   roots.sort_by(|x,y|x.total_cmp(y));(5,roots)}
  2=>{let mut real=[r,q[0],q[1]];real.sort_by(|x,y|x.total_cmp(y));
   (3,[real[0],real[1],real[2],q[2],q[3]])}
  _=>(1,[r,q[0],q[1],q[2],q[3]])}}
#[cfg(test)] mod tests{use super::*;
 fn approx(x:f64,y:f64){assert!((x-y).abs()<1e-6,"{x} vs {y}");}
 #[test] fn quadratic(){let (n,r)=solve_p2(-3.0,2.0);assert_eq!(n,2);
  approx(r[0],2.0);approx(r[1],1.0);
  let (n,r)=solve_p2(0.0,1.0);assert_eq!(n,0);approx(r[1],1.0);}
 #[test] fn cubic_three_real(){ // (x-1)(x-2)(x-3)
  let (n,r)=solve_p3(-6.0,11.0,-6.0);assert_eq!(n,3);
  approx(r[0],1.0);approx(r[1],2.0);approx(r[2],3.0);}
 #[test] fn cubic_one_real(){let (n,r)=solve_p3(0.0,1.0,0.0);
  assert_eq!(n,1);approx(r[0],0.0);}
 #[test] fn quartic_four_real(){ // (x-1)(x-2)(x-3)(x-4)
  let (n,r)=solve_p4(-10.0,35.0,-50.0,24.0);assert_eq!(n,4);
  for (got,want) in r.iter().zip([1.0,2.0,3.0,4.0]){approx(*got,want);}}
 #[test] fn quartic_no_real(){let (n,_)=solve_p4(0.0,0.0,0.0,1.0);assert_eq!(n,0);}
 #[test] fn quintic(){ // (x-1)(x-2)(x-3)(x-4)(x-5)
  let (n,r)=solve_p5(-15.0,85.0,-225.0,274.0,-120.0);assert_eq!(n,5);
  for (got,want) in r.iter().zip([1.0,2.0,3.0,4.0,5.0]){approx(*got,want);}}
 #[test] fn newton_and_csqrt(){approx(n4_step(1.1,-10.0,35.0,-50.0,24.0),1.0);
  let (re,im)=c_sqrt(0.0,2.0);approx(re,1.0);approx(im,1.0);}
}
