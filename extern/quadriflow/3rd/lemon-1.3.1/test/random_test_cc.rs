//! Random generator smoke test: uniform in [0,1), gauss/gamma/poisson draws, reseeding.
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/lemon-1.3.1/test/random_test.cc` (commit 7d892b4e).
//! Third-party licence: LEMON (EGRES) permissive licence: use/modify/distribute with copyright notice; AS IS, no warranty.
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/lemon-1.3.1/test/random_test.cc";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written-partial: LEMON Random (Mersenne-Twister) exact output sequence omitted; seeded RNG with uniform/gauss/gamma/poisson distributions and seed-array API ported";
#[derive(Clone,Debug)]
pub struct Rnd{state:u64,spare:Option<f64>}
impl Rnd{
 pub fn new()->Self{Self{state:0x9e3779b97f4a7c15,spare:None}}
 pub fn seed(&mut self,s:u64){self.state=s^0x2545f4914f6cdd1d;self.spare=None;
  for _ in 0..8{self.next_u64();}}
 pub fn seed_array(&mut self,seeds:&[u64]){
  let mut h=0xcbf29ce484222325u64;
  for &s in seeds{h^=s;h=h.wrapping_mul(0x100000001b3);}
  self.seed(h);}
 pub fn next_u64(&mut self)->u64{ // xorshift64*
  let mut x=self.state;x^=x>>12;x^=x<<25;x^=x>>27;self.state=x;
  x.wrapping_mul(0x2545f4914f6cdd1d)}
 pub fn uniform(&mut self)->f64{ // [0,1)
  (self.next_u64()>>11) as f64/(1u64<<53) as f64}
 pub fn gauss(&mut self)->f64{ // Box-Muller, mean 0 var 1
  if let Some(v)=self.spare.take(){return v;}
  let (mut u,mut v)=(0.0,0.0);let mut s=0.0;
  while s>=1.0||s==0.0{u=2.0*self.uniform()-1.0;v=2.0*self.uniform()-1.0;
   s=u*u+v*v;}
  let m=(-2.0*s.ln()/s).sqrt();self.spare=Some(v*m);u*m}
 pub fn gamma(&mut self,k:f64)->f64{ // Marsaglia-Tsang, scale 1
  if k<1.0{let u=self.uniform().max(1e-12);
   return self.gamma(k+1.0)*u.powf(1.0/k);}
  let d=k-1.0/3.0;let c=1.0/(9.0*d).sqrt();
  loop{let x=self.gauss();let v=(1.0+c*x).powi(3);
   if v<=0.0{continue;}
   let u=self.uniform().max(1e-12);
   if u.ln()<0.5*x*x+d*(1.0-v+v.ln()){return d*v;}}}
 pub fn poisson(&mut self,lambda:f64)->i64{ // Knuth for small lambda
  let l=(-lambda).exp();let mut k=0i64;let mut p=1.0;
  loop{k+=1;p*=self.uniform();if p<=l{return k-1;}}}}
pub const SEED_ARRAY:[u64;2]=[1,2];
pub fn main()->i32{
 let mut rnd=Rnd::new();
 let a=rnd.uniform();
 if !(a<1.0&&a>=0.0){return 1;}
 let _=rnd.gauss();let _=rnd.gamma(3.45);let _=rnd.gamma(4.0);
 let _=rnd.gamma(4.0);let _=rnd.poisson(0.5);
 rnd.seed(100);let x=rnd.uniform();
 rnd.seed(100);
 if x!=rnd.uniform(){return 1;}
 rnd.seed_array(&SEED_ARRAY);
 let mean:f64=(0..10000).map(|_|rnd.uniform()).sum::<f64>()/10000.0;
 if (mean-0.5).abs()>0.02{return 1;}
 0}
#[cfg(test)]mod tests{use super::*;#[test]fn random(){assert_eq!(main(),0);}}
