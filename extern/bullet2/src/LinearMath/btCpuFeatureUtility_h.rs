//! Rust port of Bullet LinearMath `btCpuFeatureUtility.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btCpuFeatureUtility.h";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

/// CPU feature bits mirroring btCpuFeatureUtility's flags.
pub mod feature{
 pub const SSE:u32=1;pub const SSE2:u32=2;pub const SSE3:u32=4;
 pub const SSE41:u32=8;pub const SSE42:u32=16;pub const AVX:u32=32;
 pub const AVX2:u32=64;pub const FMA:u32=128;pub const NEON:u32=256;
}
pub struct BtCpuFeatureUtility;
impl BtCpuFeatureUtility{
 /// Runtime detection where std supports it, compile-time elsewhere.
 pub fn detect_cpu_features()->u32{
  let mut f=0u32;
  #[cfg(target_arch="x86_64")]
  {
   if std::is_x86_feature_detected!("sse"){f|=feature::SSE;}
   if std::is_x86_feature_detected!("sse2"){f|=feature::SSE2;}
   if std::is_x86_feature_detected!("sse3"){f|=feature::SSE3;}
   if std::is_x86_feature_detected!("sse4.1"){f|=feature::SSE41;}
   if std::is_x86_feature_detected!("sse4.2"){f|=feature::SSE42;}
   if std::is_x86_feature_detected!("avx"){f|=feature::AVX;}
   if std::is_x86_feature_detected!("avx2"){f|=feature::AVX2;}
   if std::is_x86_feature_detected!("fma"){f|=feature::FMA;}
  }
  #[cfg(target_arch="aarch64")]
  { if std::arch::is_aarch64_feature_detected!("neon"){f|=feature::NEON;} }
  f
 }
 pub fn has(features:u32,flag:u32)->bool{features&flag!=0}
 /// Best SIMD width (lanes of f32) implied by a feature mask.
 pub fn simd_lanes(features:u32)->usize{
  if Self::has(features,feature::AVX){8}
  else if Self::has(features,feature::SSE|feature::NEON){4}
  else{1}}
 pub fn feature_names(features:u32)->Vec<&'static str>{
  let table=[(feature::SSE,"sse"),(feature::SSE2,"sse2"),(feature::SSE3,"sse3"),
   (feature::SSE41,"sse4.1"),(feature::SSE42,"sse4.2"),(feature::AVX,"avx"),
   (feature::AVX2,"avx2"),(feature::FMA,"fma"),(feature::NEON,"neon")];
  table.iter().filter(|(b,_)|Self::has(features,*b)).map(|(_,n)|*n).collect()}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn lanes(){assert_eq!(BtCpuFeatureUtility::simd_lanes(feature::AVX),8);
  assert_eq!(BtCpuFeatureUtility::simd_lanes(0),1);
  let f=BtCpuFeatureUtility::detect_cpu_features();
  assert_eq!(BtCpuFeatureUtility::feature_names(f).len(),f.count_ones() as usize);}}
