//! Rust equivalent of upstream `source/blender/io/wavefront_obj/exporter/obj_export_nurbs.hh` (write-only conversion).
//! Self-contained: local stand-in types model the scene/format data;
//! parsing/serialization logic is expressed as pure functions.

pub const ORIGINAL_PATH: &str = "source/blender/io/wavefront_obj/exporter/obj_export_nurbs.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial: CurvesGeometry replaced by local curve model";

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

#[cfg(test)]mod tests{use super::*;
#[test]fn example_range(){let knots=[0.,0.,0.,1.,1.];assert_eq!(valid_nurb_control_point_range(2,&knots,3),(1,3,1,5));}
}
