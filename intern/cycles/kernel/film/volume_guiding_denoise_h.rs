//! Separable Gaussian filter (radius 5, sigma 1.5) for volume guiding passes.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/film/volume_guiding_denoise.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/film/volume_guiding_denoise.h";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written";
pub const RADIUS:i32=5; pub const FILTER_WIDTH:usize=11;
/// Gaussian weights, sigma 1.5, as tabulated in the original.
pub const GAUSSIAN:[f32;11]=[0.00122737,0.00846742,0.03798436,0.11089219,0.21083797,0.26118138,
 0.21083797,0.11089219,0.03798436,0.00846742,0.00122737];
pub fn gaussian_weight(dx:i32)->f32{
  let i=dx+RADIUS; if i<0||i as usize>=FILTER_WIDTH{0.0}else{GAUSSIAN[i as usize]}}
/// One filter row: neighbours outside [min,max] are dropped and the
/// remaining weights renormalized (edge handling of the original).
pub fn filter_row(values:&[f32],center:usize)->f32{
  let (mut sum,mut wsum)=(0.0f32,0.0f32);
  for dx in -RADIUS..=RADIUS{
    let idx=center as i32+dx;
    if idx<0||idx as usize>=values.len(){continue;}
    let w=gaussian_weight(dx); sum+=values[idx as usize]*w; wsum+=w;}
  if wsum>0.0{sum/wsum}else{0.0}}
pub fn filter_x(image:&[f32],width:usize,height:usize)->Vec<f32>{
  let mut out=vec![0.0;width*height];
  for y in 0..height{let row=&image[y*width..(y+1)*width];
    for x in 0..width{out[y*width+x]=filter_row(row,x);}}out}
pub fn filter_y(image:&[f32],width:usize,height:usize)->Vec<f32>{
  let mut out=vec![0.0;width*height];
  for x in 0..width{let col:Vec<f32>=(0..height).map(|y|image[y*width+x]).collect();
    for y in 0..height{out[y*width+x]=filter_row(&col,y);}}out}
pub fn filter_xy(image:&[f32],width:usize,height:usize)->Vec<f32>{filter_y(&filter_x(image,width,height),width,height)}
#[cfg(test)]mod tests{use super::*;
#[test]fn gauss(){let s:f32=GAUSSIAN.iter().sum();assert!((s-1.0).abs()<0.01,"{s}");
let flat=vec![2.0;25];assert!(filter_xy(&flat,5,5).iter().all(|v|(v-2.0).abs()<1e-5));
let mut impulse=vec![0.0;11];impulse[5]=1.0;assert!(filter_row(&impulse,5)>filter_row(&impulse,0));}}
