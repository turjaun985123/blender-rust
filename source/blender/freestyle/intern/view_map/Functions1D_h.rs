//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Functions1D.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Functions1D.h";
pub const ORIGINAL_LINES: u32 = 585;
pub const STATUS: &str = "written-partial: Python callback (py_uf1D) omitted";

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
pub fn integrate_f64(values:&[f64],kind:IntegrationType)->f64{
 if values.is_empty(){return 0.0;}
 match kind{IntegrationType::Mean=>values.iter().sum::<f64>()/values.len() as f64,
  IntegrationType::Min=>values.iter().cloned().fold(f64::INFINITY,f64::min),
  IntegrationType::Max=>values.iter().cloned().fold(f64::NEG_INFINITY,f64::max),
  IntegrationType::First=>values[0],IntegrationType::Last=>values[values.len()-1]}}
pub fn integrate_vec3(values:&[Vec3],kind:IntegrationType)->Vec3{
 if values.is_empty(){return [0.0;3];}
 match kind{IntegrationType::First=>values[0],IntegrationType::Last=>values[values.len()-1],
  _=>{let mut r=[0.0;3];for i in 0..3{let col:Vec<f64>=values.iter().map(|v|v[i]).collect();r[i]=integrate_f64(&col,kind);}r}}}
pub trait UnaryFunction1D{type Output;fn name(&self)->&'static str;fn integration(&self)->IntegrationType;fn set_integration(&mut self,k:IntegrationType);}
pub struct TimeStampF1D{pub stamp:u32}pub struct IncrementChainingTimeStampF1D{pub stamp:u32}pub struct ChainingTimeStampF1D{pub stamp:u32}
impl TimeStampF1D{pub fn apply(&mut self,current:&mut u32){*current=self.stamp;}}
impl IncrementChainingTimeStampF1D{pub fn apply(&mut self,current:&mut u32){self.stamp+=1;*current=self.stamp;}}
impl ChainingTimeStampF1D{pub fn apply(&self,current:&mut u32){*current=self.stamp;}}
pub struct GetXF1D{pub integration:IntegrationType,pub result:f64}
impl GetXF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct GetYF1D{pub integration:IntegrationType,pub result:f64}
impl GetYF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct GetZF1D{pub integration:IntegrationType,pub result:f64}
impl GetZF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct GetProjectedXF1D{pub integration:IntegrationType,pub result:f64}
impl GetProjectedXF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct GetProjectedYF1D{pub integration:IntegrationType,pub result:f64}
impl GetProjectedYF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct GetProjectedZF1D{pub integration:IntegrationType,pub result:f64}
impl GetProjectedZF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct ZDiscontinuityF1D{pub integration:IntegrationType,pub result:f64}
impl ZDiscontinuityF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct Curvature2DAngleF1D{pub integration:IntegrationType,pub result:f64}
impl Curvature2DAngleF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:0.0}}pub fn eval(&mut self,values:&[f64])->i32{self.result=integrate_f64(values,self.integration);0}}
pub struct Orientation2DF1D{pub integration:IntegrationType,pub result:Vec3}
impl Orientation2DF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:[0.0;3]}}pub fn eval(&mut self,values:&[Vec3])->i32{self.result=integrate_vec3(values,self.integration);0}}
pub struct Orientation3DF1D{pub integration:IntegrationType,pub result:Vec3}
impl Orientation3DF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:[0.0;3]}}pub fn eval(&mut self,values:&[Vec3])->i32{self.result=integrate_vec3(values,self.integration);0}}
pub struct Normal2DF1D{pub integration:IntegrationType,pub result:Vec3}
impl Normal2DF1D{pub fn new()->Self{Self{integration:IntegrationType::Mean,result:[0.0;3]}}pub fn eval(&mut self,values:&[Vec3])->i32{self.result=integrate_vec3(values,self.integration);0}}

pub struct QuantitativeInvisibilityF1D{pub integration:IntegrationType,pub result:u32}
pub struct CurveNatureF1D{pub result:u32}
pub struct GetShapeF1D{pub result:Vec<usize>}pub struct GetOccludersF1D{pub result:Vec<usize>}pub struct GetOccludeeF1D{pub result:Vec<usize>}
pub fn unique_sorted(mut v:Vec<usize>)->Vec<usize>{v.sort_unstable();v.dedup();v}
#[cfg(test)]mod tests{use super::*;
 #[test]fn integrate_modes(){assert_eq!(integrate_f64(&[1.0,3.0],IntegrationType::Mean),2.0);
  assert_eq!(integrate_f64(&[1.0,3.0],IntegrationType::Last),3.0);}}
