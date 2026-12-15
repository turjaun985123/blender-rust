//! 2D paint curve mask cache: AA sampling of brush falloff curve.
//! Upstream commit: 7d892b4e. Self-contained stand-ins; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_image_2d_curve_mask.cc";
pub const ORIGINAL_LINES: u32 = 193;
pub const STATUS: &str = "written";

pub const ANTI_ALIASING_SAMPLES_PER_TEXEL_AXIS_MIN:i32=3;
pub const ANTI_ALIASING_SAMPLES_PER_TEXEL_AXIS_MAX:i32=16;
pub const CURVE_SAMPLES_BASE_LEN:i32=1024;
/// sqrt(2)*1024+1 truncated, as constexpr int upstream (=1449).
pub const CURVE_SAMPLES_LEN:i32=(std::f32::consts::SQRT_2*1024.0)as i32+1;
#[derive(Clone,Debug,Default)]
pub struct CurveMaskCache{pub curve_mask:Vec<u16>,pub curve_mask_size:usize,
 pub sampled_curve:Vec<f32>,pub last_curve_timestamp:i64}
pub fn aa_samples_per_texel_axis(antialiasing:bool,radius:f32)->i32{
 if antialiasing{let aa=(1.0/(radius*0.20))as i32;
  aa.clamp(ANTI_ALIASING_SAMPLES_PER_TEXEL_AXIS_MIN,ANTI_ALIASING_SAMPLES_PER_TEXEL_AXIS_MAX)}
 else{1}}
pub fn diameter_to_curve_mask_size(diameter:i32)->usize{(diameter*diameter)as usize*2}
fn update_curve_mask(cache:&mut CurveMaskCache,antialiasing:bool,diameter:i32,
 radius:f32,cursor:[f32;2]){
 let offset=(diameter as f32/2.0).floor() as i32;
 let clamped_radius=radius.max(0.5);
 let aa=aa_samples_per_texel_axis(antialiasing,radius);
 let aa_offset=1.0/(2.0*aa as f32);let aa_step=1.0/aa as f32;
 let mut bpos=[cursor[0]-cursor[0].floor()+offset as f32,
               cursor[1]-cursor[1].floor()+offset as f32];
 let weight_factor=65535.0/(aa*aa)as f32;
 if aa==1{ // snap to corners (even diameter) or centers (odd)
  if (clamped_radius*2.0)as i32%2==0{bpos=[bpos[0].round(),bpos[1].round()];}
  else{bpos=[bpos[0].floor()+0.5,bpos[1].floor()+0.5];}}
 let mut idx=0usize;
 for y in 0..diameter{for x in 0..diameter{
  let mut total=0.0f32;let mut px=x as f32+aa_offset;
  for _ in 0..aa{let mut py=y as f32+aa_offset;
   for _ in 0..aa{let dx=px-bpos[0];let dy=py-bpos[1];
    let len=(dx*dx+dy*dy).sqrt();
    let sample=((len/clamped_radius)*CURVE_SAMPLES_BASE_LEN as f32)as i32;
    let sample=sample.min(CURVE_SAMPLES_LEN-1).max(0)as usize;
    total+=cache.sampled_curve[sample];py+=aa_step;}
   px+=aa_step;}
  cache.curve_mask[idx]=(total*weight_factor)as u16;idx+=1;}}}
pub fn is_sampled_curve_valid(cache:&CurveMaskCache,curve_timestamp:i64)->bool{
 !cache.sampled_curve.is_empty()&&cache.last_curve_timestamp==curve_timestamp}
/// curve_strength: BKE_brush_curve_strength_clamped(brush, len, 1) stand-in.
pub fn paint_curve_mask_cache_update(cache:&mut CurveMaskCache,antialiasing:bool,
 diameter:i32,radius:f32,cursor:[f32;2],curve_timestamp:i64,
 curve_strength:impl Fn(f32)->f32){
 if !is_sampled_curve_valid(cache,curve_timestamp){
  cache.sampled_curve=(0..CURVE_SAMPLES_LEN)
   .map(|i|curve_strength(i as f32/CURVE_SAMPLES_BASE_LEN as f32)).collect();
  cache.last_curve_timestamp=curve_timestamp;}
 if cache.curve_mask_size!=diameter_to_curve_mask_size(diameter){
  cache.curve_mask=vec![0;(diameter*diameter).max(0)as usize];
  cache.curve_mask_size=diameter_to_curve_mask_size(diameter);}
 update_curve_mask(cache,antialiasing,diameter,radius,cursor);}
pub fn paint_curve_mask_cache_free_data(cache:&mut CurveMaskCache){
 cache.sampled_curve.clear();cache.last_curve_timestamp=0;
 cache.curve_mask.clear();cache.curve_mask_size=0;}
#[cfg(test)]mod tests{use super::*;
 #[test]fn constants(){assert_eq!(CURVE_SAMPLES_LEN,1449);
  assert_eq!(diameter_to_curve_mask_size(10),200);}
 #[test]fn aa_clamp(){assert_eq!(aa_samples_per_texel_axis(false,0.01),1);
  assert_eq!(aa_samples_per_texel_axis(true,100.0),3);
  assert_eq!(aa_samples_per_texel_axis(true,0.01),16);}
 #[test]fn mask_center_strong(){let mut c=CurveMaskCache::default();
  paint_curve_mask_cache_update(&mut c,true,5,2.5,[10.5,10.5],7,|l|(1.0-l).clamp(0.0,1.0));
  assert_eq!(c.curve_mask.len(),25);
  assert!(c.curve_mask[12]>c.curve_mask[0]);assert!(c.curve_mask[12]>0);
  paint_curve_mask_cache_free_data(&mut c);assert!(c.curve_mask.is_empty());}}
