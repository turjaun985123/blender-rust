//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_nurbs.cc` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_nurbs.cc";
pub const ORIGINAL_LINES: u32 = 112;
pub const STATUS: &str = "written-partial: Bezier/Catmull-Rom to NURBS shape conversion omitted (type relabelled poly/NURBS only); valid-range trimming implemented";

pub type Vec3=[f32;3]; pub type Mat4=[[f32;4];4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum CurveType{Poly,Bezier,Nurbs,CatmullRom}
#[derive(Clone,Debug,PartialEq)]
pub struct Curve{pub curve_type:CurveType,pub points:Vec<Vec3>,pub order:i32,pub knots:Vec<f32>,pub cyclic:bool}
#[derive(Clone,Debug,PartialEq)]
pub struct ObjCurves{pub curves:Vec<Curve>,pub transform:Mat4,pub name:String}
pub fn multiplicity_sequence(knots:&[f32])->Vec<i32>{let mut out:Vec<i32>=Vec::new();let mut prev:Option<f32>=None;
 for &k in knots{if prev.map(|p|(p-k).abs()<1e-6).unwrap_or(false){*out.last_mut().unwrap()+=1;}else{out.push(1);prev=Some(k);}}out}
pub fn find_leftmost_span(order:i32,multiplicity:&[i32])->i32{let mut index=-1i32;let mut acc=0;
 while acc<order{index+=1;acc+=multiplicity[index as usize];}index}
pub fn find_rightmost_span(order:i32,multiplicity:&[i32])->i32{let mut index=multiplicity.len()as i32;let mut acc=0;
 while acc<order{index-=1;acc+=multiplicity[index as usize];}index}
/// Trim control points/knots that contribute to no valid span.
/// Returns (point_start, point_end_exclusive, knot_start, knot_end_exclusive).
pub fn valid_nurb_control_point_range(order:i32,knots:&[f32],point_count:usize)->(usize,usize,usize,usize){
 let order2=(order*2)as usize;
 if knots.len()<order2||point_count==0{return (0,point_count,0,knots.len());}
 let left_mult=multiplicity_sequence(&knots[..order2.min(knots.len())]);
 let right_mult=multiplicity_sequence(&knots[knots.len()-order2.min(knots.len())..]);
 let leftmost=find_leftmost_span(order,&left_mult)as usize;
 let rightmost=find_rightmost_span(order,&right_mult)as usize;
 let acc_start:i32=left_mult[..=leftmost].iter().sum();
 let acc_end:i32=right_mult[rightmost..].iter().sum();
 let skip_start=(acc_start-order).max(0)as usize;
 let skip_end=(acc_end-order).max(0)as usize;
 (skip_start,point_count.saturating_sub(skip_end),skip_start,knots.len().saturating_sub(skip_end))}

/// OBJ stores only B-splines: Bezier/Catmull-Rom must be converted
/// upstream; here they are marked for conversion and poly stays degree 1.
pub fn needs_nurbs_conversion(c:&Curve)->bool{matches!(c.curve_type,CurveType::Bezier|CurveType::CatmullRom)}
pub fn export_degree(c:&Curve)->i32{match c.curve_type{CurveType::Poly=>1,_=>(c.order-1).max(1)}}
pub fn convert_to_nurbs_or_poly(curves:&[Curve])->Vec<Curve>{
 curves.iter().map(|c|{let mut c=c.clone();if needs_nurbs_conversion(&c){c.curve_type=CurveType::Nurbs;}c}).collect()}
impl ObjCurves{pub fn new(curves:Vec<Curve>,transform:Mat4,name:String)->Self{
 Self{curves:convert_to_nurbs_or_poly(&curves),transform,name}}}
#[cfg(test)]mod tests{use super::*;
#[test]fn multiplicity(){assert_eq!(multiplicity_sequence(&[0.,0.,0.,1.,1.]),vec![3,2]);}
#[test]fn conversion_flag(){let c=Curve{curve_type:CurveType::Bezier,points:vec![],order:4,knots:vec![],cyclic:false};assert!(needs_nurbs_conversion(&c));assert_eq!(export_degree(&c),3);}
}
