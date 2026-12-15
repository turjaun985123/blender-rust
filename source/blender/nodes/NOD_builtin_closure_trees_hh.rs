//! Rust mirror of `source/blender/nodes/NOD_builtin_closure_trees.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_builtin_closure_trees.hh";
pub const ORIGINAL_LINES: u32 = 69;
pub const STATUS: &str = "written-partial: tree construction and node-info table in .cc omitted";

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum NodeTreeType { Shader, Geometry, Compositor, Texture }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub enum ClosureSocketValueType { Float, Vector, Color, FloatCurve, VectorCurve, RgbCurve, ColorRamp }
#[derive(Clone,Debug,Default,PartialEq)] pub struct ColorBand { pub stops: Vec<(f32,[f32;4])> }
#[derive(Clone,Debug,Default,PartialEq)] pub struct CurveMapping { pub points: Vec<Vec<(f32,f32)>> }
#[derive(Clone,Debug,PartialEq,Eq)] pub struct BuiltinClosureTree { pub tree_id: u64, pub zone_id: Option<u64>, pub kind: ClosureSocketValueType, pub tree_type: NodeTreeType }
#[derive(Clone,Debug,PartialEq,Eq)] pub struct BuiltinClosureNodeInfo { pub idname: String, pub value_input_index: i32 }
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
fn make(kind:ClosureSocketValueType,t:NodeTreeType)->BuiltinClosureTree{
 let id=NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
 BuiltinClosureTree{tree_id:id,zone_id:Some(id),kind,tree_type:t} }
pub fn build_color_ramp_closure_tree(_r:&ColorBand,t:NodeTreeType)->BuiltinClosureTree{make(ClosureSocketValueType::ColorRamp,t)}
pub fn build_curve_mapping_closure_tree(_c:&CurveMapping,kind:ClosureSocketValueType,t:NodeTreeType)->BuiltinClosureTree{make(kind,t)}
pub fn get_builtin_closure_node_info(kind:ClosureSocketValueType,_t:NodeTreeType)->BuiltinClosureNodeInfo{
 let idname=match kind{ClosureSocketValueType::ColorRamp=>"ShaderNodeValToRGB",
  ClosureSocketValueType::FloatCurve|ClosureSocketValueType::VectorCurve|ClosureSocketValueType::RgbCurve=>"ShaderNodeRGBCurve",
  _=>""}; BuiltinClosureNodeInfo{idname:idname.into(),value_input_index:0} }
#[cfg(test)] mod tests{use super::*;#[test]fn separate_trees(){
 let a=build_color_ramp_closure_tree(&ColorBand::default(),NodeTreeType::Shader);
 let b=build_color_ramp_closure_tree(&ColorBand::default(),NodeTreeType::Shader);
 assert_ne!(a.tree_id,b.tree_id); assert!(!get_builtin_closure_node_info(ClosureSocketValueType::ColorRamp,NodeTreeType::Compositor).idname.is_empty());}}
