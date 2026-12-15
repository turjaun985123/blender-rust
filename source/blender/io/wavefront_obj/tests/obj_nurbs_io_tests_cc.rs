//! Rust equivalent of upstream `source/blender/io/wavefront_obj/tests/obj_nurbs_io_tests.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/tests/obj_nurbs_io_tests.cc";
pub const ORIGINAL_LINES: u32 = 694;
pub const STATUS: &str = "written-partial: CurvesGeometry/file round-trip fixtures omitted; knot generation and OBJ curve write/read round-trip tested as pure functions";

pub type Vec3=[f32;3];
#[derive(Clone,Debug,PartialEq)]
pub struct Curve{pub points:Vec<Vec3>,pub degree:i32,pub cyclic:bool,pub knots:Vec<f32>}
/// Uniform clamped (endpoint) knot vector.
pub fn clamped_knots(point_count:usize,degree:i32)->Vec<f32>{
 let order=(degree+1)as usize;let mut knots=vec![0f32;order];
 let interior=point_count.saturating_sub(order);
 for i in 1..=interior{knots.push(i as f32);}
 let last=(interior+1)as f32;knots.extend(std::iter::repeat(last).take(order));knots}
pub fn uniform_knots(point_count:usize,degree:i32)->Vec<f32>{
 (0..point_count+degree as usize+1).map(|i|i as f32).collect()}
pub fn write_curve_obj(curve:&Curve,name:&str)->String{
 let mut s=String::new();
 for p in &curve.points{s.push_str(&format!("v {:.6} {:.6} {:.6}\n",p[0],p[1],p[2]));}
 s.push_str(&format!("o {}\ncstype bspline\ndeg {}\ncurv",name,curve.degree));
 if let (Some(&a),Some(&b))=(curve.knots.first(),curve.knots.last()){s.push_str(&format!(" {:.6} {:.6}",a,b));}
 for i in 0..curve.points.len(){s.push_str(&format!(" {}",i+1));}
 s.push_str("\nparm u");
 for k in &curve.knots{s.push_str(&format!(" {:.6}",k));}
 s.push_str("\nend\n");s}
pub fn read_curve_obj(text:&str)->Option<Curve>{
 let mut points=Vec::new();let mut degree=1;let mut knots=Vec::new();let mut indices:Vec<i32>=Vec::new();
 for line in text.lines(){let line=line.trim();
  let mut parts=line.split_whitespace();let Some(kw)=parts.next()else{continue};
  let rest:Vec<&str>=parts.collect();
  match kw{"v"=>{let f:Vec<f32>=rest.iter().filter_map(|t|t.parse().ok()).collect();
    if f.len()>=3{points.push([f[0],f[1],f[2]]);}}
   "deg"=>degree=rest.first().and_then(|t|t.parse().ok()).unwrap_or(1),
   "curv"=>{indices=rest.iter().skip(2).filter_map(|t|t.parse().ok()).collect();}
   "parm"=>{knots=rest.iter().skip(1).filter_map(|t|t.parse().ok()).collect();}
   _=>{}}}
 if indices.is_empty(){return None;}
 let pts=indices.iter().filter_map(|&i|points.get((i-1)as usize).copied()).collect();
 Some(Curve{points:pts,degree,cyclic:false,knots})}
pub fn round_trip(curve:&Curve)->Curve{read_curve_obj(&write_curve_obj(curve,"Curve")).unwrap()}
#[cfg(test)]mod tests{use super::*;
fn pts(n:usize)->Vec<Vec3>{(0..n).map(|i|[i as f32,0.,0.]).collect()}
#[test]fn uniform_polyline(){let c=Curve{points:pts(4),degree:1,cyclic:false,knots:uniform_knots(4,1)};
 assert_eq!(round_trip(&c),c);}
#[test]fn endpoint_clamped_deg3(){let c=Curve{points:pts(6),degree:3,cyclic:false,knots:clamped_knots(6,3)};
 assert_eq!(c.knots,vec![0.,0.,0.,0.,1.,2.,3.,3.,3.,3.]);assert_eq!(round_trip(&c),c);}
#[test]fn clamped_deg5(){let c=Curve{points:pts(8),degree:5,cyclic:false,knots:clamped_knots(8,5)};
 assert_eq!(round_trip(&c),c);}
#[test]fn custom_knots(){let c=Curve{points:pts(4),degree:2,cyclic:false,knots:vec![0.,0.,0.,0.5,1.,1.,1.]};
 assert_eq!(round_trip(&c),c);}
#[test]fn single_point_skipped(){assert!(read_curve_obj("v 0 0 0\n").is_none());}
}
