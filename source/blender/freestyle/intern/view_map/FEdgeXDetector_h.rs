//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/FEdgeXDetector.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/FEdgeXDetector.h";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written-partial: ProgressBar/RenderMonitor/WingedEdge replaced by flags and index mesh types in cpp file";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Debug)]
pub struct FEdgeXDetector{
 pub viewpoint:Vec3,pub bbox_diagonal:f64,pub compute_view_independent:bool,
 pub mean_k1:f64,pub mean_kr:f64,pub min_k1:f64,pub min_kr:f64,pub max_k1:f64,pub max_kr:f64,
 pub n_points:u32,pub mean_edge_size:f64,pub orthographic_projection:bool,
 pub compute_ridges_and_valleys:bool,pub compute_suggestive_contours:bool,
 pub compute_material_boundaries:bool,pub face_smoothness:bool,pub face_marks:bool,
 pub sphere_radius:f32,pub crease_angle:f32,pub changes:bool,pub kr_derivative_epsilon:f32,
 pub progress_bar:bool,pub render_monitor_break:bool}
impl Default for FEdgeXDetector{fn default()->Self{Self{
 viewpoint:[0.0;3],bbox_diagonal:1.0,compute_view_independent:true,
 mean_k1:0.0,mean_kr:0.0,min_k1:0.0,min_kr:0.0,max_k1:0.0,max_kr:0.0,n_points:0,
 mean_edge_size:0.0,orthographic_projection:false,compute_ridges_and_valleys:false,
 compute_suggestive_contours:false,compute_material_boundaries:false,face_smoothness:false,
 face_marks:false,sphere_radius:1.0,crease_angle:0.7,changes:false,
 kr_derivative_epsilon:0.0,progress_bar:false,render_monitor_break:false}}}
impl FEdgeXDetector{
 pub fn new()->Self{Self::default()}
 /// Angle in degrees, clamped to [0,180]; stored as cos(pi*(180-angle)/180).
 pub fn set_crease_angle(&mut self,mut angle:f32){
  angle=angle.clamp(0.0,180.0);
  let v=(std::f32::consts::PI*(180.0-angle)/180.0).cos();
  if v!=self.crease_angle{self.crease_angle=v;self.changes=true;}}
 pub fn set_suggestive_contour_kr_derivative_epsilon(&mut self,dkr:f32){
  if dkr!=self.kr_derivative_epsilon{self.kr_derivative_epsilon=dkr;self.changes=true;}}
 pub fn set_sphere_radius(&mut self,r:f32){if r!=self.sphere_radius{self.sphere_radius=r;self.changes=true;}}
 pub fn set_viewpoint(&mut self,v:Vec3){self.viewpoint=v;}
 pub fn enable_orthographic_projection(&mut self,b:bool){self.orthographic_projection=b;}
 pub fn enable_ridges_and_valleys(&mut self,b:bool){self.compute_ridges_and_valleys=b;}
 pub fn enable_suggestive_contours(&mut self,b:bool){self.compute_suggestive_contours=b;}
 pub fn enable_material_boundaries(&mut self,b:bool){self.compute_material_boundaries=b;}
 pub fn enable_face_smoothness(&mut self,b:bool){self.face_smoothness=b;}
 pub fn enable_face_marks(&mut self,b:bool){self.face_marks=b;}
 pub fn record_curvature(&mut self,k1:f64,kr:f64){
  let ak1=k1.abs();let akr=kr.abs();
  if self.n_points==0{self.min_k1=ak1;self.max_k1=ak1;self.min_kr=akr;self.max_kr=akr;}
  else{self.min_k1=self.min_k1.min(ak1);self.max_k1=self.max_k1.max(ak1);self.min_kr=self.min_kr.min(akr);self.max_kr=self.max_kr.max(akr);}
  self.n_points+=1;let n=self.n_points as f64;
  self.mean_k1+=(ak1-self.mean_k1)/n;self.mean_kr+=(akr-self.mean_kr)/n;}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn defaults_and_crease(){let mut d=FEdgeXDetector::new();assert_eq!(d.crease_angle,0.7);assert_eq!(d.sphere_radius,1.0);
  d.set_crease_angle(180.0);assert!((d.crease_angle-1.0).abs()<1e-6);d.set_crease_angle(0.0);assert!((d.crease_angle+1.0).abs()<1e-6);}}
