//! Rust port of `extern/bullet2/src/BulletCollision/Gimpact/gim_bitset.h` (Blender upstream 7d892b4e).
//! License: GIMPACT tri-license LGPL/zlib/BSD (Francisco Leon Najera, 2006). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletCollision/Gimpact/gim_bitset.h";
pub const ORIGINAL_LINES: u32 = 117;
pub const STATUS: &str = "written";
/// gim_bitset: dynamic bit vector.
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct GimBitset{words:Vec<u64>,bits:usize}
impl GimBitset{pub fn new(bits:usize)->Self{
  Self{words:vec![0;(bits+63)/64],bits}}
 pub fn size(&self)->usize{self.bits}
 pub fn set(&mut self,i:usize){if i<self.bits{
  self.words[i/64]|=1u64<<(i%64);}}
 pub fn clear_bit(&mut self,i:usize){if i<self.bits{
  self.words[i/64]&=!(1u64<<(i%64));}}
 pub fn test(&self,i:usize)->bool{i<self.bits
  &&(self.words[i/64]>>(i%64))&1==1}
 pub fn set_all(&mut self){for w in &mut self.words{*w=u64::MAX;}
  self.mask_tail();}
 pub fn clear_all(&mut self){for w in &mut self.words{*w=0;}}
 fn mask_tail(&mut self){let rem=self.bits%64;
  if rem!=0{if let Some(last)=self.words.last_mut(){
   *last&=(1u64<<rem)-1;}}}
 pub fn count(&self)->usize{self.words.iter().map(|w|w.count_ones() as usize).sum()}
 pub fn any(&self)->bool{self.words.iter().any(|w|*w!=0)}
 pub fn none(&self)->bool{!self.any()}
 pub fn resize(&mut self,bits:usize){self.bits=bits;
  self.words.resize((bits+63)/64,0);self.mask_tail();}
 pub fn and_with(&mut self,other:&Self){
  for (a,b) in self.words.iter_mut().zip(other.words.iter()){*a&=*b;}}
 pub fn or_with(&mut self,other:&Self){
  for (a,b) in self.words.iter_mut().zip(other.words.iter()){*a|=*b;}}
 pub fn first_set(&self)->Option<usize>{(0..self.bits).find(|&i|self.test(i))}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn bits(){let mut b=GimBitset::new(130);b.set(0);b.set(129);
  assert!(b.test(129));assert_eq!(b.count(),2);
  b.set_all();assert_eq!(b.count(),130);}}
