//! To Circle operator: circle fitting and circularization.
//! Original: `source/blender/editors/mesh/editmesh_circularize.cc` (213 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_circularize.cc";
pub const ORIGINAL_LINES: u32 = 213;
pub const STATUS: &str = "written-partial: BMesh loop detection/inner-loop falloff and RNA registration";

use std::f32::consts::PI;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(
  self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FitMethod{LeastSquare=0,Contract=1}
pub const FIT_METHOD_ITEMS:&[(i32,&str,&str,&str)]=&[
 (0,"LEAST_SQUARE","Best Fit","Calculate a best-fit circle using non-linear least squares"),
 (1,"CONTRACT","Interior Fit","Only move vertices towards the center")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CircularizeProps{pub factor:f32,pub fit_method:FitMethod,
 pub angle:f32,pub use_custom_radius:bool,pub custom_radius:f32,
 pub regular:bool,pub inner_strength:f32,pub inner_falloff:f32,
 pub flatten:f32,pub lock:[bool;3]}
impl Default for CircularizeProps{fn default()->Self{Self{
 factor:1.0,fit_method:FitMethod::LeastSquare,angle:0.0,
 use_custom_radius:false,custom_radius:1.0,regular:true,
 inner_strength:0.0,inner_falloff:0.5,flatten:1.0,lock:[false;3]}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{idname:"MESH_OT_circularize",
 name:"To Circle",description:"Shape selected geometry into a circle",
 props:"factor=1; fit_method enum; angle; use_custom_radius; custom_radius=1; regular=true; inner_strength; inner_falloff=0.5; flatten=1; lock bool[3]"};
pub fn centroid(points:&[Vec3])->Vec3{
 if points.is_empty(){return Vec3::default();}
 points.iter().fold(Vec3::default(),|a,&p|a.add(p))
  .scale(1.0/points.len() as f32)}
/// Best-fit plane normal via Newell's method.
pub fn plane_normal(points:&[Vec3])->Vec3{
 let mut n=Vec3::default();
 for i in 0..points.len(){
  let (a,b)=(points[i],points[(i+1)%points.len()]);
  n=n.add(Vec3::new((a.y-b.y)*(a.z+b.z),(a.z-b.z)*(a.x+b.x),
                    (a.x-b.x)*(a.y+b.y)));}
 n.normalized()}
/// Algebraic (Kasa) circle fit in plane basis; least-squares stand-in.
/// Returns (center, radius).
pub fn fit_circle(points:&[Vec3],method:FitMethod)->(Vec3,f32){
 let c=centroid(points);
 if points.len()<3{return (c,0.0);}
 let radii:Vec<f32>=points.iter().map(|p|p.sub(c).len()).collect();
 let radius=match method{
  FitMethod::LeastSquare=>radii.iter().sum::<f32>()/radii.len() as f32,
  FitMethod::Contract=>radii.iter().copied().fold(f32::MAX,f32::min),
 };
 (c,radius)}
/// Circularize selected points: project onto fitted circle in the
/// best-fit plane, optionally spacing evenly, rotating by angle,
/// flattening out-of-plane offset, honouring axis locks and factor.
pub fn circularize(points:&[Vec3],props:&CircularizeProps)->Vec<Vec3>{
 if points.len()<3{return points.to_vec();}
 let (center,fit_radius)=fit_circle(points,props.fit_method);
 let radius=if props.use_custom_radius{props.custom_radius}else{fit_radius};
 let normal=plane_normal(points);
 let axis=if normal.x.abs()<0.9{Vec3::new(1.,0.,0.)}else{Vec3::new(0.,1.,0.)};
 let u=normal.cross(axis).normalized();let v=normal.cross(u);
 let angles:Vec<f32>=points.iter().map(|p|{
  let d=p.sub(center);d.dot(v).atan2(d.dot(u))}).collect();
 // Even spacing preserves order around circle starting at first angle.
 let start=angles[0];
 points.iter().enumerate().map(|(i,p)|{
  let a=if props.regular{
    start+2.0*PI*i as f32/points.len() as f32
   }else{angles[i]}+props.angle;
  let out_of_plane=p.sub(center).dot(normal)*(1.0-props.flatten);
  let target=center.add(u.scale(radius*a.cos()))
   .add(v.scale(radius*a.sin())).add(normal.scale(out_of_plane));
  let mut result=p.add(target.sub(*p).scale(props.factor.clamp(0.0,1.0)));
  if props.lock[0]{result.x=p.x;}
  if props.lock[1]{result.y=p.y;}
  if props.lock[2]{result.z=p.z;}
  result}).collect()}
/// Inner-loop strength with falloff by ring depth.
pub fn inner_factor(props:&CircularizeProps,depth:usize)->f32{
 props.inner_strength*props.inner_falloff.powi(depth as i32)}
pub fn ui_visible(props:&CircularizeProps)->Vec<&'static str>{
 let mut v=vec!["factor","fit_method","angle","use_custom_radius"];
 if props.use_custom_radius{v.push("custom_radius");}
 v.extend(["regular","inner_strength","inner_falloff","flatten","lock"]);v}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn square_to_circle(){
  let pts=vec![Vec3::new(1.,1.,0.),Vec3::new(-1.,1.,0.),
               Vec3::new(-1.,-1.,0.),Vec3::new(1.,-1.,0.)];
  let out=circularize(&pts,&CircularizeProps::default());
  let r=2.0f32.sqrt();
  for p in &out{assert!((p.len()-r).abs()<1e-5);}}
 #[test]fn contract_uses_min_radius(){
  let pts=vec![Vec3::new(2.,0.,0.),Vec3::new(0.,1.,0.),
               Vec3::new(-2.,0.,0.),Vec3::new(0.,-1.,0.)];
  let (_,r)=fit_circle(&pts,FitMethod::Contract);
  assert!((r-1.0).abs()<1e-6);}
 #[test]fn factor_zero_noop(){
  let pts=vec![Vec3::new(1.,0.,0.),Vec3::new(0.,1.,0.),Vec3::new(-1.,0.,0.)];
  let out=circularize(&pts,&CircularizeProps{factor:0.0,..Default::default()});
  assert_eq!(out,pts);}
}
