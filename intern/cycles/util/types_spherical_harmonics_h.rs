//! Rust conversion of upstream Blender file `intern/cycles/util/types_spherical_harmonics.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/types_spherical_harmonics.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 195;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Quantized spherical-harmonics coefficients (rest bands) as int8 triplets.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct PackedSphericalHarmonicsRest{
 pub coeffs:[[i8;3];Self::MAX_COEFFICIENTS]}
impl Default for PackedSphericalHarmonicsRest{
 fn default()->Self{Self{coeffs:[[0;3];Self::MAX_COEFFICIENTS]}}}
impl PackedSphericalHarmonicsRest{
 pub const MAX_DEGREES:i32=3;
 pub const MAX_COEFFICIENTS:usize=15;
 pub fn quantize(value:f32)->i8{
  let rescaled=((value+1.0)/2.0).clamp(0.0,1.0);
  (rescaled*255.0).round() as i32 as u8 as i8}
 pub fn dequantize(q:i8)->f32{(q as u8) as f32/255.0*2.0-1.0}
 pub fn set(&mut self,index:usize,rgb:[f32;3]){
  if index<Self::MAX_COEFFICIENTS{
   self.coeffs[index]=[Self::quantize(rgb[0]),Self::quantize(rgb[1]),Self::quantize(rgb[2])];}}
 pub fn get(&self,index:usize)->[f32;3]{
  let c=self.coeffs[index];
  [Self::dequantize(c[0]),Self::dequantize(c[1]),Self::dequantize(c[2])]}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){
 assert_eq!(PackedSphericalHarmonicsRest::MAX_COEFFICIENTS,15);
 let mut sh=PackedSphericalHarmonicsRest::default();
 sh.set(0,[0.0,0.5,-0.5]);let v=sh.get(0);
 assert!(v[0].abs()<0.01&&(v[1]-0.5).abs()<0.01);}}
