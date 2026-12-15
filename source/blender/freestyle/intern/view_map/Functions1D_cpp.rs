//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Functions1D.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Functions1D.cpp";
pub const ORIGINAL_LINES: u32 = 255;
pub const STATUS: &str = "written-partial: Interface1D traversal replaced by value slices; timestamp singleton is explicit state";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum IntegrationType{Mean,Min,Max,First,Last}
pub fn integrate(values:&[f64],kind:IntegrationType)->f64{
 if values.is_empty(){return 0.0;}
 match kind{IntegrationType::Mean=>values.iter().sum::<f64>()/values.len() as f64,
 IntegrationType::Min=>values.iter().cloned().fold(f64::INFINITY,f64::min),
 IntegrationType::Max=>values.iter().cloned().fold(f64::NEG_INFINITY,f64::max),
 IntegrationType::First=>values[0],IntegrationType::Last=>values[values.len()-1]}}
#[derive(Clone,Debug,Default)]
pub struct Curve1D{pub xs:Vec<f64>,pub ys:Vec<f64>,pub zs:Vec<f64>,pub pxs:Vec<f64>,pub pys:Vec<f64>,pub pzs:Vec<f64>,
 pub qi:Option<u32>,pub nature:u32,pub shapes:Vec<usize>,pub occluders:Vec<usize>,pub occludees:Vec<usize>,pub timestamp:u32}
pub fn get_x(c:&Curve1D,k:IntegrationType)->f64{integrate(&c.xs,k)}
pub fn get_y(c:&Curve1D,k:IntegrationType)->f64{integrate(&c.ys,k)}
pub fn get_z(c:&Curve1D,k:IntegrationType)->f64{integrate(&c.zs,k)}
pub fn get_projected_x(c:&Curve1D,k:IntegrationType)->f64{integrate(&c.pxs,k)}
pub fn get_projected_y(c:&Curve1D,k:IntegrationType)->f64{integrate(&c.pys,k)}
pub fn get_projected_z(c:&Curve1D,k:IntegrationType)->f64{integrate(&c.pzs,k)}
pub fn orientation2d(values:&[Vec3],k:IntegrationType)->Vec2{
 let xs:Vec<f64>=values.iter().map(|v|v[0]).collect();let ys:Vec<f64>=values.iter().map(|v|v[1]).collect();
 [integrate(&xs,k),integrate(&ys,k)]}
pub fn quantitative_invisibility(c:&Curve1D,vertex_qis:&[f64],k:IntegrationType)->u32{
 c.qi.unwrap_or_else(||integrate(vertex_qis,k)as u32)}
pub fn curve_nature(c:&Curve1D)->u32{c.nature}
fn unique(mut v:Vec<usize>)->Vec<usize>{v.sort_unstable();v.dedup();v}
pub fn get_shape(c:&Curve1D)->Vec<usize>{unique(c.shapes.clone())}
pub fn get_occluders(c:&Curve1D)->Vec<usize>{unique(c.occluders.clone())}
pub fn get_occludee(c:&Curve1D)->Vec<usize>{unique(c.occludees.clone())}
#[derive(Clone,Copy,Debug,Default)]pub struct TimeStamp{pub value:u32,pub chaining:u32}
impl TimeStamp{
 pub fn stamp(&self,c:&mut Curve1D){c.timestamp=self.value;}
 pub fn chaining_stamp(&self,c:&mut Curve1D){c.timestamp=self.chaining;}
 pub fn increment_chaining(&mut self,c:&mut Curve1D){self.chaining+=1;c.timestamp=self.chaining;}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn curve_funcs(){let c=Curve1D{xs:vec![0.0,2.0],shapes:vec![3,1,3],..Default::default()};
  assert_eq!(get_x(&c,IntegrationType::Mean),1.0);assert_eq!(get_shape(&c),vec![1,3]);}}
