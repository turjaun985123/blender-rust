//! Rust port of upstream Blender file `source/blender/blenlib/BLI_math_vector_mpq_types.hh` (commit 7d892b4e).
//! Matrices, where present, are column-major (`m[col][row]`) as upstream.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_math_vector_mpq_types.hh";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial";

// GMP `mpq_class` vectors represented by an exact i128 rational (bounded range).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mpq { pub num: i128, pub den: i128 }
fn gcd(mut a: u128, mut b: u128) -> u128 { while b != 0 { let t=a%b; a=b; b=t; } a.max(1) }
impl Mpq {
  pub fn new(num: i128, den: i128) -> Self { assert!(den!=0);
    let (mut n, mut d)=(num,den); if d<0 { n=-n; d=-d; }
    let g=gcd(n.unsigned_abs(), d as u128) as i128; Self{num:n/g, den:d/g} }
  pub fn from_int(v: i128) -> Self { Self{num:v, den:1} }
  pub fn to_f64(self) -> f64 { self.num as f64 / self.den as f64 }
  pub fn add(self,o:Self)->Self{Self::new(self.num*o.den+o.num*self.den,self.den*o.den)}
  pub fn sub(self,o:Self)->Self{Self::new(self.num*o.den-o.num*self.den,self.den*o.den)}
  pub fn mul(self,o:Self)->Self{Self::new(self.num*o.num,self.den*o.den)}
}
impl std::ops::Add for Mpq { type Output=Self; fn add(self,o:Self)->Self{self.add(o)} }
impl std::ops::Sub for Mpq { type Output=Self; fn sub(self,o:Self)->Self{self.sub(o)} }
impl std::ops::Mul for Mpq { type Output=Self; fn mul(self,o:Self)->Self{self.mul(o)} }
pub type Mpq2 = [Mpq; 2]; pub type Mpq3 = [Mpq; 3];
pub fn hash_mpq_class(value: &Mpq) -> u64 { // hash of the double value, as upstream
  let mut h = value.to_f64().to_bits(); h ^= h >> 33; h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
  h ^= h >> 33; h }
pub fn vector_hash_mpq2(v: &Mpq2) -> u64 { hash_mpq_class(&v[0]) ^ hash_mpq_class(&v[1]).wrapping_mul(33) }
pub fn vector_hash_mpq3(v: &Mpq3) -> u64 {
  hash_mpq_class(&v[0]) ^ hash_mpq_class(&v[1]).wrapping_mul(33)
    ^ hash_mpq_class(&v[2]).wrapping_mul(33*37) }
pub fn length_squared_mpq2(a:&Mpq2)->Mpq{ a[0]*a[0]+a[1]*a[1] }
pub fn length_squared_mpq3(a:&Mpq3)->Mpq{ a[0]*a[0]+a[1]*a[1]+a[2]*a[2] }
pub fn length_mpq2(a:&Mpq2)->Mpq{ Mpq::new((length_squared_mpq2(a).to_f64().sqrt()*1e9) as i128, 1_000_000_000) }
pub fn length_mpq3(a:&Mpq3)->Mpq{ Mpq::new((length_squared_mpq3(a).to_f64().sqrt()*1e9) as i128, 1_000_000_000) }
pub fn distance_squared_with_buffer(a:&Mpq3,b:&Mpq3,buffer:&mut Mpq3)->Mpq{
  *buffer=[a[0]-b[0],a[1]-b[1],a[2]-b[2]]; buffer[0]*buffer[0]+buffer[1]*buffer[1]+buffer[2]*buffer[2] }
pub fn dot_with_buffer(a:&Mpq3,b:&Mpq3,buffer:&mut Mpq3)->Mpq{
  *buffer=[a[0]*b[0],a[1]*b[1],a[2]*b[2]]; buffer[0]=buffer[0]+buffer[1]+buffer[2]; buffer[0] }
#[cfg(test)] mod tests { use super::*;
 #[test] fn mpq() { let a=[Mpq::from_int(3),Mpq::from_int(4)];
   assert_eq!(length_squared_mpq2(&a),Mpq::from_int(25)); } }
