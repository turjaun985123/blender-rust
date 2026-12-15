//! Set Attribute operator over selected BMesh elements.
//! Original: `source/blender/editors/mesh/editmesh_attribute.cc` (288 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_attribute.cc";
pub const ORIGINAL_LINES: u32 = 288;
pub const STATUS: &str = "written-partial: BMesh custom-data layers, attribute RNA property registration and invoke popup";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttrDomain{Point,Edge,Face,Corner}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AttrType{Float,Int,Bool,Float2,Float3,Color,ByteColor,Quaternion,String}
#[derive(Clone,Debug,PartialEq)]
pub enum AttrValue{Float(f32),Int(i32),Bool(bool),Float2([f32;2]),
 Float3([f32;3]),Color([f32;4]),ByteColor([u8;4]),Quaternion([f32;4]),
 Str(String)}
impl AttrValue{
 pub fn attr_type(&self)->AttrType{match self{
  Self::Float(_)=>AttrType::Float,Self::Int(_)=>AttrType::Int,
  Self::Bool(_)=>AttrType::Bool,Self::Float2(_)=>AttrType::Float2,
  Self::Float3(_)=>AttrType::Float3,Self::Color(_)=>AttrType::Color,
  Self::ByteColor(_)=>AttrType::ByteColor,
  Self::Quaternion(_)=>AttrType::Quaternion,Self::Str(_)=>AttrType::String}}
 pub fn default_for(t:AttrType)->Self{match t{
  AttrType::Float=>Self::Float(0.0),AttrType::Int=>Self::Int(0),
  AttrType::Bool=>Self::Bool(false),AttrType::Float2=>Self::Float2([0.;2]),
  AttrType::Float3=>Self::Float3([0.;3]),AttrType::Color=>Self::Color([0.;4]),
  AttrType::ByteColor=>Self::ByteColor([0;4]),
  AttrType::Quaternion=>Self::Quaternion([1.,0.,0.,0.]),
  AttrType::String=>Self::Str(String::new())}}
}
/// domain_to_htype: BMesh element type flags.
pub const BM_VERT:u8=1;pub const BM_EDGE:u8=2;
pub const BM_LOOP:u8=4;pub const BM_FACE:u8=8;
pub fn domain_to_htype(d:AttrDomain)->u8{match d{
 AttrDomain::Point=>BM_VERT,AttrDomain::Edge=>BM_EDGE,
 AttrDomain::Face=>BM_FACE,AttrDomain::Corner=>BM_LOOP}}
#[derive(Clone,Debug,Default)]
pub struct BMeshStandIn{
 pub vert_select:Vec<bool>,pub edge_select:Vec<bool>,
 pub face_select:Vec<bool>,pub loop_face:Vec<usize>,
 pub active_attribute:Option<(String,AttrDomain,AttrType)>,
 pub values:Vec<AttrValue>,
}
impl BMeshStandIn{
 pub fn domain_len(&self,d:AttrDomain)->usize{match d{
  AttrDomain::Point=>self.vert_select.len(),
  AttrDomain::Edge=>self.edge_select.len(),
  AttrDomain::Face=>self.face_select.len(),
  AttrDomain::Corner=>self.loop_face.len()}}
 fn selected(&self,d:AttrDomain,i:usize)->bool{match d{
  AttrDomain::Point=>self.vert_select.get(i).copied().unwrap_or(false),
  AttrDomain::Edge=>self.edge_select.get(i).copied().unwrap_or(false),
  AttrDomain::Face=>self.face_select.get(i).copied().unwrap_or(false),
  // Loop selected when its face is selected (upstream loop-layer path).
  AttrDomain::Corner=>self.loop_face.get(i)
   .map(|&f|self.face_select.get(f).copied().unwrap_or(false))
   .unwrap_or(false)}}
}
/// mesh_active_attribute_poll.
pub fn mesh_active_attribute_poll(bm:Option<&BMeshStandIn>,
 attribute_set_poll:bool)->bool{
 attribute_set_poll&&bm.map_or(false,|b|b.active_attribute.is_some())}
/// bmesh_vert_edge_face_layer_selected_values_set /
/// bmesh_loop_layer_selected_values_set, unified by domain.
pub fn selected_values_set(bm:&mut BMeshStandIn,domain:AttrDomain,
 value:&AttrValue)->usize{
 let n=bm.domain_len(domain);
 if bm.values.len()!=n{
  bm.values=vec![AttrValue::default_for(value.attr_type());n];}
 let mut changed=0;
 for i in 0..n{
  if bm.selected(domain,i){bm.values[i]=value.clone();changed+=1;}}
 changed}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OpStatus{Finished,Cancelled}
/// mesh_set_attribute_exec: value type must match active attribute type;
/// string attributes are not settable in edit mode upstream.
pub fn mesh_set_attribute_exec(bm:&mut BMeshStandIn,value:AttrValue)->OpStatus{
 let Some((_,domain,ty))=bm.active_attribute.clone()else{
  return OpStatus::Cancelled};
 if ty==AttrType::String||value.attr_type()!=ty{
  return OpStatus::Cancelled;}
 if selected_values_set(bm,domain,&value)>0{OpStatus::Finished}
 else{OpStatus::Cancelled}}
/// Invoke seeds the operator value from the first selected element.
pub fn mesh_set_attribute_invoke(bm:&BMeshStandIn)->Option<AttrValue>{
 let (_,domain,ty)=bm.active_attribute.clone()?;
 for i in 0..bm.domain_len(domain){
  if bm.selected(domain,i){
   return bm.values.get(i).cloned()
    .or_else(||Some(AttrValue::default_for(ty)));}}
 Some(AttrValue::default_for(ty))}
/// UI rows shown for the value type.
pub fn mesh_set_attribute_ui(ty:AttrType)->&'static str{match ty{
 AttrType::Float=>"value_float",AttrType::Int=>"value_int",
 AttrType::Bool=>"value_bool",AttrType::Float2=>"value_float_vector_2d",
 AttrType::Float3=>"value_float_vector_3d",
 AttrType::Color|AttrType::ByteColor=>"value_color",
 AttrType::Quaternion=>"value_quaternion",
 AttrType::String=>"(unsupported)"}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub poll:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{
 idname:"MESH_OT_attribute_set",name:"Set Attribute",
 description:"Set values of the active attribute for selected elements",
 poll:"mesh_active_attribute_poll",
 props:"value_* per attribute type (register_rna_properties_for_attribute_types)"};
#[cfg(test)]
mod tests{use super::*;
 #[test]fn set_selected_only(){
  let mut bm=BMeshStandIn{vert_select:vec![true,false,true],
   active_attribute:Some(("weight".into(),AttrDomain::Point,AttrType::Float)),
   values:vec![AttrValue::Float(0.0);3],..Default::default()};
  assert!(mesh_active_attribute_poll(Some(&bm),true));
  assert_eq!(mesh_set_attribute_exec(&mut bm,AttrValue::Float(0.5)),
   OpStatus::Finished);
  assert_eq!(bm.values[1],AttrValue::Float(0.0));
  assert_eq!(mesh_set_attribute_exec(&mut bm,AttrValue::Int(1)),
   OpStatus::Cancelled);
  assert_eq!(domain_to_htype(AttrDomain::Corner),BM_LOOP);}
 #[test]fn corner_via_face(){
  let mut bm=BMeshStandIn{face_select:vec![true,false],
   loop_face:vec![0,0,1],
   active_attribute:Some(("uv".into(),AttrDomain::Corner,AttrType::Float2)),
   values:vec![AttrValue::Float2([0.;2]);3],..Default::default()};
  mesh_set_attribute_exec(&mut bm,AttrValue::Float2([1.,1.]));
  assert_eq!(bm.values[2],AttrValue::Float2([0.,0.]));}
}
