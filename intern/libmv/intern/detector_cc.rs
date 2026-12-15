//! C-API feature detection: Harris response, non-maximum suppression.
//!
//! Rust conversion of upstream Blender file `intern/libmv/intern/detector.cc`
//! (commit 7d892b4e). Self-contained stand-ins; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/libmv/intern/detector.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 126;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: FAST/Moravec detectors approximated by the Harris corner response; margin, min-distance suppression and max-count implemented";

pub const LIBMV_DETECTOR_FAST:i32=0;
pub const LIBMV_DETECTOR_MORAVEC:i32=1;
pub const LIBMV_DETECTOR_HARRIS:i32=2;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct LibmvDetectOptions{pub detector:i32,pub margin:i32,pub min_distance:i32,
 pub fast_min_trackness:i32,pub moravec_max_count:i32,pub harris_threshold:f64}
impl Default for LibmvDetectOptions{fn default()->Self{Self{
 detector:LIBMV_DETECTOR_HARRIS,margin:0,min_distance:0,fast_min_trackness:0,
 moravec_max_count:0,harris_threshold:0.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Feature{pub x:f64,pub y:f64,pub trackness:f64}
#[derive(Default,Debug)] pub struct LibmvFeatures{pub features:Vec<Feature>}
impl LibmvFeatures{
 pub fn count(&self)->usize{self.features.len()}
 pub fn get(&self,number:usize)->Option<Feature>{self.features.get(number).copied()}
 pub fn destroy(self){}
}

pub fn convert_detector_options(options:&LibmvDetectOptions)->LibmvDetectOptions{
 let mut o=*options;
 o.margin=o.margin.max(0);o.min_distance=o.min_distance.max(0);o}
/// Harris corner response over a mono float image (row-major).
pub fn detect(options:&LibmvDetectOptions,image:&[f32],width:usize,height:usize,
 channels:usize)->LibmvFeatures{
 let at=|x:usize,y:usize|->f64{
  if x>=width||y>=height{0.0}else{image[(y*width+x)*channels.max(1)] as f64}};
 let margin=options.margin.max(1) as usize;
 let mut candidates:Vec<Feature>=Vec::new();
 if width<=2*margin||height<=2*margin{return LibmvFeatures::default();}
 for y in margin..height-margin{for x in margin..width-margin{
  let ix=at(x+1,y)-at(x-1,y);let iy=at(x,y+1)-at(x,y-1);
  // Structure tensor over a 3x3 neighbourhood.
  let (mut sxx,mut syy,mut sxy)=(0.0,0.0,0.0);
  for dy in -1i32..=1{for dx in -1i32..=1{
   let (sx,sy)=((x as i32+dx) as usize,(y as i32+dy) as usize);
   let gx=at(sx+1,sy)-at(sx.saturating_sub(1),sy);
   let gy=at(sx,sy+1)-at(sx,sy.saturating_sub(1));
   sxx+=gx*gx;syy+=gy*gy;sxy+=gx*gy;}}
  let _=(ix,iy);
  let det=sxx*syy-sxy*sxy;let trace=sxx+syy;
  let response=det-0.04*trace*trace;
  if response>options.harris_threshold{
   candidates.push(Feature{x:x as f64,y:y as f64,trackness:response});}}}
 candidates.sort_by(|a,b|b.trackness.partial_cmp(&a.trackness)
   .unwrap_or(std::cmp::Ordering::Equal));
 let min_d=options.min_distance.max(0) as f64;
 let mut kept:Vec<Feature>=Vec::new();
 for c in candidates{
  if kept.iter().all(|k|((k.x-c.x).powi(2)+(k.y-c.y).powi(2)).sqrt()>=min_d){
   kept.push(c);}
  if options.detector==LIBMV_DETECTOR_MORAVEC&&options.moravec_max_count>0
    &&kept.len()>=options.moravec_max_count as usize{break;}}
 LibmvFeatures{features:kept}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn finds_corner(){let mut img=vec![0.0f32;20*20];
  for y in 10..20{for x in 10..20{img[y*20+x]=1.0;}}
  let o=LibmvDetectOptions{margin:2,min_distance:3,harris_threshold:0.0,
   ..Default::default()};
  let f=detect(&o,&img,20,20,1);
  assert!(f.count()>0);
  assert!((f.get(0).unwrap().x-10.0).abs()<=2.0);
  let none=detect(&o,&vec![0.5f32;400],20,20,1);
  assert_eq!(none.count(),0);}}
