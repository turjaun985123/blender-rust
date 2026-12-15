//! Curve Edge Loops Between Selected operator.
//! Original: `source/blender/editors/mesh/editmesh_curve_edge_loops_between_selected.cc` (167 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_curve_edge_loops_between_selected.cc";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: BMesh edge-loop walking and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn lerp(self,o:Self,t:f32)->Self{self.add(o.sub(self).scale(t))}
 pub fn len(self)->f32{(self.x*self.x+self.y*self.y+self.z*self.z).sqrt()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Interpolation{Cubic,Linear}
pub const INTERPOLATION_ITEMS:&[(&str,&str,&str)]=&[
 ("CUBIC","Cubic","Natural cubic spline, smooth results"),
 ("LINEAR","Linear","Simple and fast linear algorithm")];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ClampElevation{None,Raise,Lower}
pub const CLAMP_ELEVATION_ITEMS:&[(&str,&str,&str)]=&[
 ("NONE","None","No restrictions on vertex movement"),
 ("RAISE","Only Raise","Only allow extrusions"),
 ("LOWER","Only Lower","Only allow indentation")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CurveProps{pub factor:f32,pub clamp_elevation:ClampElevation,
 pub extend_loop:bool,pub regular:bool,pub lock:[bool;3],
 pub interpolation:Interpolation}
impl Default for CurveProps{fn default()->Self{Self{factor:1.0,
 clamp_elevation:ClampElevation::None,extend_loop:false,regular:true,
 lock:[false;3],interpolation:Interpolation::Cubic}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{
 idname:"MESH_OT_curve_edge_loops_between_selected",
 name:"Curve Edge Loops Between Selected",
 description:"Fits the unselected edge loops to a curve defined by the selected vertices",
 props:"factor=1; clamp_elevation enum; extend_loop; regular=true; lock bool[3]; interpolation enum=CUBIC"};
/// Natural cubic spline through control points (per-coordinate),
/// evaluated at parameter t in [0,1] by arc-length-ish index spacing.
pub fn cubic_spline(points:&[Vec3],t:f32)->Vec3{
 let n=points.len();
 if n==0{return Vec3::default();}
 if n<3{return points[0].lerp(points[n-1],t);}
 // Catmull-Rom form of cubic interpolation through all points.
 let scaled=t.clamp(0.0,1.0)*(n-1) as f32;
 let i=(scaled.floor() as usize).min(n-2);
 let u=scaled-i as f32;
 let p0=points[i.saturating_sub(1)];let p1=points[i];
 let p2=points[i+1];let p3=points[(i+2).min(n-1)];
 let cr=|a:f32,b:f32,c:f32,d:f32|{
  0.5*((2.0*b)+(-a+c)*u+(2.0*a-5.0*b+4.0*c-d)*u*u
       +(-a+3.0*b-3.0*c+d)*u*u*u)};
 Vec3::new(cr(p0.x,p1.x,p2.x,p3.x),cr(p0.y,p1.y,p2.y,p3.y),
           cr(p0.z,p1.z,p2.z,p3.z))}
pub fn interpolate(points:&[Vec3],t:f32,mode:Interpolation)->Vec3{
 match mode{
  Interpolation::Cubic=>cubic_spline(points,t),
  Interpolation::Linear=>{
   if points.is_empty(){return Vec3::default();}
   let scaled=t.clamp(0.0,1.0)*(points.len()-1) as f32;
   let i=(scaled.floor() as usize).min(points.len().saturating_sub(2));
   if points.len()<2{points[0]}
   else{points[i].lerp(points[i+1],scaled-i as f32)}}}}
/// Fit unselected loop verts between selected control verts.
/// `loop_points` ordered along loop; selected flags mark controls.
/// Each run of unselected verts between two controls is redistributed
/// along the interpolation curve through all controls; regular spacing
/// uses equal parameter steps, otherwise preserves relative distances.
/// Elevation clamp restricts z movement sign; locks pin axes.
pub fn curve_edge_loops(loop_points:&[Vec3],selected:&[bool],
 props:&CurveProps)->Vec<Vec3>{
 let controls:Vec<Vec3>=loop_points.iter().zip(selected)
  .filter(|(_,s)|**s).map(|(p,_)|*p).collect();
 if controls.len()<2{return loop_points.to_vec();}
 let n=loop_points.len();
 // Parameter of each control along curve by index fraction.
 let control_idx:Vec<usize>=(0..n).filter(|&i|selected[i]).collect();
 let mut out=loop_points.to_vec();
 for w in 0..control_idx.len()-1{
  let (a,b)=(control_idx[w],control_idx[w+1]);
  if b<=a+1{continue;}
  let (ta,tb)=(w as f32/(controls.len()-1) as f32,
               (w+1) as f32/(controls.len()-1) as f32);
  // Relative distances of original points between controls.
  let seg_len:Vec<f32>=(a..b).map(|i|
   loop_points[i+1].sub(loop_points[i]).len()).collect();
  let total: f32=seg_len.iter().sum();
  let mut acc=0.0;
  for i in a+1..b{
   acc+=seg_len[i-a-1];
   let frac=if props.regular{(i-a) as f32/(b-a) as f32}
    else if total>1e-8{acc/total}else{0.5};
   let target=interpolate(&controls,ta+(tb-ta)*frac,props.interpolation);
   let orig=loop_points[i];
   let mut result=orig.add(target.sub(orig).scale(props.factor.clamp(0.0,1.0)));
   match props.clamp_elevation{
    ClampElevation::Raise=>result.z=result.z.max(orig.z),
    ClampElevation::Lower=>result.z=result.z.min(orig.z),
    ClampElevation::None=>{}}
   if props.lock[0]{result.x=orig.x;}
   if props.lock[1]{result.y=orig.y;}
   if props.lock[2]{result.z=orig.z;}
   out[i]=result;
  }
 }
 out}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn straightens_between_controls(){
  let pts=vec![Vec3::new(0.,0.,0.),Vec3::new(1.,1.,0.),
               Vec3::new(2.,0.,0.),Vec3::new(3.,1.,0.),Vec3::new(4.,0.,0.)];
  let sel=vec![true,false,true,false,true];
  let out=curve_edge_loops(&pts,&sel,&CurveProps{
   interpolation:Interpolation::Linear,..Default::default()});
  assert!(out[1].y.abs()<1e-6&&out[3].y.abs()<1e-6);}
 #[test]fn cubic_passes_through_controls(){
  let pts=vec![Vec3::new(0.,0.,0.),Vec3::new(1.,2.,0.),Vec3::new(2.,0.,0.)];
  let mid=cubic_spline(&pts,0.5);
  assert!((mid.y-2.0).abs()<1e-6);}
 #[test]fn clamp_raise(){
  let pts=vec![Vec3::new(0.,0.,1.),Vec3::new(1.,0.,1.),Vec3::new(2.,0.,1.)];
  let sel=vec![true,false,true];
  let out=curve_edge_loops(&pts,&sel,&CurveProps{
   clamp_elevation:ClampElevation::Raise,..Default::default()});
  assert!(out[1].z>=1.0);}
}
