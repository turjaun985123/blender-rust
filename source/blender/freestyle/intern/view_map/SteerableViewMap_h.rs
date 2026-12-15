//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/SteerableViewMap.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/SteerableViewMap.h";
pub const ORIGINAL_LINES: u32 = 141;
pub const STATUS: &str = "written-partial: GrayImage/ImagePyramid (other batch) as nested Vec levels";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug,Default)]
pub struct GrayImage{pub width:usize,pub height:usize,pub pixels:Vec<f32>}
impl GrayImage{
 pub fn new(w:usize,h:usize)->Self{Self{width:w,height:h,pixels:vec![0.0;w*h]}}
 pub fn pixel(&self,x:usize,y:usize)->f32{
  if x<self.width&&y<self.height{self.pixels[y*self.width+x]}else{0.0}}
 pub fn set_pixel(&mut self,x:usize,y:usize,v:f32){
  if x<self.width&&y<self.height{self.pixels[y*self.width+x]=v;}}}
#[derive(Clone,Debug)]
pub struct SteerableViewMap{pub nb_orientations:u32,pub bound:f64,pub directions:Vec<Vec2>,
 pub pyramids:Vec<Vec<GrayImage>>,pub complete:Vec<GrayImage>,pub weights:Vec<Vec<f64>>}
impl SteerableViewMap{
 pub fn new(nb_orientations:u32)->Self{let n=nb_orientations.max(1);
  let directions=(0..n).map(|i|{let a=i as f64*std::f64::consts::PI/n as f64;[a.cos(),a.sin()]}).collect();
  Self{nb_orientations:n,bound:(std::f64::consts::PI/n as f64).cos(),directions,
   pyramids:Vec::new(),complete:Vec::new(),weights:Vec::new()}}
 pub fn number_of_orientations(&self)->u32{self.nb_orientations}
 pub fn number_of_pyramid_levels(&self)->usize{self.complete.len()}
 pub fn reset(&mut self){self.pyramids.clear();self.complete.clear();self.weights.clear();}
 pub fn clear(&mut self){self.reset();}}
impl Default for SteerableViewMap{fn default()->Self{Self::new(4)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn default_four(){let s=SteerableViewMap::default();assert_eq!(s.nb_orientations,4);
  assert!((s.bound-std::f64::consts::FRAC_1_SQRT_2).abs()<1e-12);}}
