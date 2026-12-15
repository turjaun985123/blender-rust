//! PCG32 pseudorandom number generator (Wenzel Jakob's tiny self-contained version).
//!
//! Port of upstream Blender file `extern/quadriflow/3rd/pcg32/pcg32/pcg32.h` (commit 7d892b4e).
//! Third-party licence: Apache License 2.0 (PCG by Melissa O'Neill; tiny C++ version by Wenzel Jakob).
//! Self-contained conversion: types are redeclared here rather than
//! imported from sibling modules, per the extern convention.

pub const ORIGINAL_PATH: &str = "extern/quadriflow/3rd/pcg32/pcg32/pcg32.h";
pub const ORIGINAL_LINES: u32 = 209;
pub const STATUS: &str = "written";
pub const PCG32_DEFAULT_STATE:u64=0x853c49e6748fea9b;
pub const PCG32_DEFAULT_STREAM:u64=0xda3e39cb94b95bdb;
pub const PCG32_MULT:u64=0x5851f42d4c957f2d;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Pcg32{pub state:u64,pub inc:u64}
impl Default for Pcg32{fn default()->Self{Self::new()}}
impl Pcg32{
 pub fn new()->Self{Self{state:PCG32_DEFAULT_STATE,inc:PCG32_DEFAULT_STREAM}}
 pub fn with_seed(initstate:u64,initseq:u64)->Self{
  let mut r=Self{state:0,inc:1};r.seed(initstate,initseq);r}
 pub fn seed(&mut self,initstate:u64,initseq:u64){
  self.state=0;self.inc=(initseq<<1)|1;
  self.next_uint();self.state=self.state.wrapping_add(initstate);
  self.next_uint();}
 pub fn next_uint(&mut self)->u32{
  let oldstate=self.state;
  self.state=oldstate.wrapping_mul(PCG32_MULT).wrapping_add(self.inc);
  let xorshifted=(((oldstate>>18)^oldstate)>>27) as u32;
  let rot=(oldstate>>59) as u32;
  xorshifted.rotate_right(rot)}
 /// Uniform in [0,bound), rejection-sampled to avoid modulo bias.
 pub fn next_uint_bounded(&mut self,bound:u32)->u32{
  let threshold=(!bound).wrapping_add(1)%bound;
  loop{let r=self.next_uint();if r>=threshold{return r%bound;}}}
 pub fn next_float(&mut self)->f32{ // [0,1)
  f32::from_bits((self.next_uint()>>9)|0x3f80_0000)-1.0}
 pub fn next_double(&mut self)->f64{ // [0,1), 32 mantissa bits filled
  f64::from_bits(((self.next_uint() as u64)<<20)|0x3ff0_0000_0000_0000)-1.0}
 /// Multi-step advance (jump-ahead / jump-back for negative delta).
 pub fn advance(&mut self,delta:i64){
  let mut cur_mult=PCG32_MULT;let mut cur_plus=self.inc;
  let mut acc_mult:u64=1;let mut acc_plus:u64=0;
  let mut delta=delta as u64;
  while delta>0{
   if delta&1==1{acc_mult=acc_mult.wrapping_mul(cur_mult);
    acc_plus=acc_plus.wrapping_mul(cur_mult).wrapping_add(cur_plus);}
   cur_plus=cur_mult.wrapping_add(1).wrapping_mul(cur_plus);
   cur_mult=cur_mult.wrapping_mul(cur_mult);
   delta/=2;}
  self.state=acc_mult.wrapping_mul(self.state).wrapping_add(acc_plus);}
 /// Fisher-Yates shuffle. Note: the original header's guard reads
 /// `if (begin <= end) return;`, which makes its shuffle a no-op for any
 /// valid range; this port implements the documented permutation.
 pub fn shuffle<T>(&mut self,items:&mut [T]){
  if items.len()<2{return;}
  for i in (1..items.len()).rev(){
   let j=self.next_uint_bounded((i+1) as u32) as usize;
   items.swap(i,j);}}
 /// Distance between two generators on the same stream (operator-).
 pub fn distance(&self,other:&Pcg32)->i64{
  assert_eq!(self.inc,other.inc);
  let mut cur_mult=PCG32_MULT;let mut cur_plus=self.inc;
  let mut cur_state=other.state;let mut the_bit:u64=1;let mut distance:u64=0;
  while self.state!=cur_state{
   if self.state&the_bit!=cur_state&the_bit{
    cur_state=cur_state.wrapping_mul(cur_mult).wrapping_add(cur_plus);
    distance|=the_bit;}
   the_bit<<=1;
   cur_plus=cur_mult.wrapping_add(1).wrapping_mul(cur_plus);
   cur_mult=cur_mult.wrapping_mul(cur_mult);}
  distance as i64}}
impl std::ops::Sub for Pcg32{type Output=i64;
 fn sub(self,other:Pcg32)->i64{self.distance(&other)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn pcg32(){
  // Reference sequence for seed(42, 54) from the PCG paper/demo.
  let mut r=Pcg32::with_seed(42,54);
  let seq:Vec<u32>=(0..6).map(|_|r.next_uint()).collect();
  assert_eq!(seq,vec![0xa15c02b7,0x7b47f409,0xba1d3330,
                      0x83d2f293,0xbfa4784b,0xcbed606e]);
  let mut a=Pcg32::new();let b=a.clone();a.advance(1000);
  assert_eq!(a-b,1000);a.advance(-1000);assert_eq!(a,b);
  let mut r=Pcg32::with_seed(1,1);
  for _ in 0..1000{assert!(r.next_uint_bounded(7)<7);
   let f=r.next_float();assert!((0.0..1.0).contains(&f));
   let d=r.next_double();assert!((0.0..1.0).contains(&d));}
  let mut v:Vec<i32>=(0..20).collect();r.shuffle(&mut v);
  let mut s=v.clone();s.sort();assert_eq!(s,(0..20).collect::<Vec<_>>());}}
