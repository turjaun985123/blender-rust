//! Rust port of Bullet LinearMath `btRandom.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btRandom.h";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

/// GEN_rand/GEN_srand equivalent: MT19937 when the original defines
/// MT19937, libc rand otherwise. Here a self-contained MT19937.
pub const GEN_RAND_MAX:u32=u32::MAX;
pub struct GenRandom{mt:[u32;624],index:usize}
impl GenRandom{
 pub fn new(seed:u32)->Self{let mut g=Self{mt:[0;624],index:624};g.srand(seed);g}
 pub fn srand(&mut self,seed:u32){
  self.mt[0]=seed;
  for i in 1..624{
   self.mt[i]=1812433253u32.wrapping_mul(self.mt[i-1]^(self.mt[i-1]>>30))
     .wrapping_add(i as u32);}
  self.index=624;}
 fn generate(&mut self){
  for i in 0..624{
   let y=(self.mt[i]&0x8000_0000)|(self.mt[(i+1)%624]&0x7fff_ffff);
   self.mt[i]=self.mt[(i+397)%624]^(y>>1);
   if y%2==1{self.mt[i]^=0x9908_b0df;}}
  self.index=0;}
 pub fn rand(&mut self)->u32{
  if self.index>=624{self.generate();}
  let mut y=self.mt[self.index];self.index+=1;
  y^=y>>11;y^=(y<<7)&0x9d2c_5680;y^=(y<<15)&0xefc6_0000;y^=y>>18;y}
 pub fn rand_range(&mut self,lo:u32,hi:u32)->u32{
  if hi<=lo{return lo;}lo+self.rand()%(hi-lo)}
 pub fn rand_f32(&mut self)->f32{self.rand() as f32/GEN_RAND_MAX as f32}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn mt19937_known_sequence(){
  // reference MT19937 seed 5489 first outputs
  let mut g=GenRandom::new(5489);
  assert_eq!(g.rand(),3499211612);
  assert_eq!(g.rand(),581869302);
  let mut h=GenRandom::new(1);
  for _ in 0..100{let v=h.rand_f32();assert!((0.0..=1.0).contains(&v));}}}
