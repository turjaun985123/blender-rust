//! Rust mirror of `source/blender/nodes/NOD_geometry_nodes_closure_builtin.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_geometry_nodes_closure_builtin.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial: closure construction from curve/ramp data omitted, evaluation kept";

use std::sync::Arc;
#[derive(Clone,Debug,PartialEq)] pub enum BuiltinClosure{FloatCurve(Vec<(f32,f32)>),VectorCurves(Vec<Vec<(f32,f32)>>),
 RgbCurves(Vec<Vec<(f32,f32)>>),ColorRamp(Vec<(f32,[f32;4])>)}
pub type ClosurePtr=Arc<BuiltinClosure>;
fn eval_curve(points:&[(f32,f32)],x:f32)->f32{
 if points.is_empty(){return x;}
 if x<=points[0].0{return points[0].1;}
 for w in points.windows(2){if x<=w[1].0{let t=(x-w[0].0)/((w[1].0-w[0].0).max(f32::EPSILON));
  return w[0].1+(w[1].1-w[0].1)*t;}}
 points[points.len()-1].1}
impl BuiltinClosure{pub fn eval_float(&self,x:f32)->f32{match self{
 Self::FloatCurve(p)=>eval_curve(p,x),Self::ColorRamp(s)=>s.first().map(|(_,c)|c[3]).unwrap_or(1.0),_=>x}}
 pub fn eval_color(&self,x:f32)->[f32;4]{match self{
  Self::ColorRamp(stops)=>{if stops.is_empty(){return [0.0;4];}
   if x<=stops[0].0{return stops[0].1;}
   for w in stops.windows(2){if x<=w[1].0{let t=(x-w[0].0)/((w[1].0-w[0].0).max(f32::EPSILON));
    return std::array::from_fn(|i|w[0].1[i]+(w[1].1[i]-w[0].1[i])*t);}}
   stops[stops.len()-1].1}
  Self::RgbCurves(curves)=>std::array::from_fn(|i|curves.get(i).map(|p|eval_curve(p,x)).unwrap_or(x)),_=>[x,x,x,1.0]}}}
pub fn closure_from_float_curve_mapping(points:Vec<(f32,f32)>)->ClosurePtr{Arc::new(BuiltinClosure::FloatCurve(points))}
pub fn closure_from_vector_curves_mapping(c:Vec<Vec<(f32,f32)>>)->ClosurePtr{Arc::new(BuiltinClosure::VectorCurves(c))}
pub fn closure_from_rgb_curves_mapping(c:Vec<Vec<(f32,f32)>>)->ClosurePtr{Arc::new(BuiltinClosure::RgbCurves(c))}
pub fn closure_from_color_ramp(stops:Vec<(f32,[f32;4])>)->ClosurePtr{Arc::new(BuiltinClosure::ColorRamp(stops))}
#[cfg(test)] mod tests{use super::*;#[test]fn eval(){
 let c=closure_from_float_curve_mapping(vec![(0.0,0.0),(1.0,1.0)]);assert!((c.eval_float(0.5)-0.5).abs()<1e-6);
 let r=closure_from_color_ramp(vec![(0.0,[0.0;4]),(1.0,[1.0;4])]);assert!((r.eval_color(0.5)[0]-0.5).abs()<1e-6);}}
