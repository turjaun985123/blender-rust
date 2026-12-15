//! Python-defined bpy.types classes.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_bpy_types.py";
pub const ORIGINAL_LINES: u32 = 1781;
pub const STATUS: &str = "written-partial: bpy RNA types, registration metaclasses and ID data omitted; full class/method table plus pure helper logic ported over stand-ins";

pub const CLASS_TABLE: &[(&str, &str)] = &[
    ("Context", "bases=_StructRNA;methods=path_resolve,copy"),
    ("Library", "bases=_types.ID;methods=users_id"),
    ("Texture", "bases=_types.ID;methods=users_material,users_object_modifier"),
    ("Collection", "bases=_types.ID;methods=children_recursive,users_dupli_group"),
    ("Object", "bases=_types.ID;methods=children,children_recursive,users_collection,users_scene,evaluated_geometry"),
    ("WindowManager", "bases=_types.ID;methods=popup_menu,popover,popup_menu_pie"),
    ("WorkSpace", "bases=_types.ID;methods=status_text_set"),
    ("_GenericBone", "bases=;methods=translate,parent_index,x_axis,y_axis,z_axis,basename,parent_recursive,center,vector,children_recursive,children_recursive_basename,_other_bones"),
    ("PoseBone", "bases=_StructRNA,_GenericBone;methods=children"),
    ("Bone", "bases=_StructRNA,_GenericBone;methods="),
    ("EditBone", "bases=_StructRNA,_GenericBone;methods=children,align_orientation,transform"),
    ("BoneCollection", "bases=_StructRNA;methods=bones_recursive"),
    ("_ord_ind", "function"),
    ("_name_convention_attribute_get", "function"),
    ("_name_convention_attribute_ensure", "function"),
    ("_name_convention_attribute_remove", "function"),
    ("Mesh", "bases=_types.ID;methods=from_pydata,edge_keys,vertex_creases,vertex_creases_ensure,vertex_creases_remove,edge_creases,edge_creases_ensure,edge_creases_remove,vertex_paint_mask,vertex_paint_mask_ensure,vertex_paint_mask_remove,shade_flat,shade_smooth"),
    ("MeshEdge", "bases=_StructRNA;methods=key"),
    ("MeshLoopTriangle", "bases=_StructRNA;methods=center,edge_keys"),
    ("MeshPolygon", "bases=_StructRNA;methods=edge_keys,loop_indices"),
    ("Text", "bases=_types.ID;methods=as_module"),
    ("Sound", "bases=_types.ID;methods=factory"),
    ("_RNAMeta", "bases=type;methods=is_registered"),
    ("_RNAMetaPropGroup", "bases=_StructMetaPropGroup,_RNAMeta;methods="),
    ("Gizmo", "bases=_StructRNA;methods=__getattribute__,__setattr__,__delattr__,draw_custom_shape,new_custom_shape"),
    ("GizmoGroup", "bases=_StructRNA;methods="),
    ("Operator", "bases=_StructRNA;methods=__getattribute__,__setattr__,__delattr__,as_keywords"),
    ("Macro", "bases=_StructRNA;methods=define"),
    ("PropertyGroup", "bases=_StructRNA;methods="),
    ("KeyingSetInfo", "bases=_StructRNA;methods="),
    ("USDHook", "bases=_StructRNA;methods="),
    ("AddonPreferences", "bases=_StructRNA;methods="),
    ("_GenericUI", "bases=;methods=_dyn_ui_initialize,_dyn_owner_apply,is_extended,append,prepend,remove"),
    ("Panel", "bases=_StructRNA,_GenericUI;methods="),
    ("UIList", "bases=_StructRNA,_GenericUI;methods="),
    ("Header", "bases=_StructRNA,_GenericUI;methods="),
    ("Menu", "bases=_StructRNA,_GenericUI;methods=path_menu,draw_preset,draw_collapsible"),
    ("AssetShelf", "bases=_StructRNA;methods="),
    ("FileHandler", "bases=_StructRNA;methods="),
    ("NodeTree", "bases=_types.ID;methods="),
    ("Node", "bases=_StructRNA;methods=poll"),
    ("NodeInternal", "bases=Node;methods="),
    ("NodeSocket", "bases=_StructRNA;methods=links"),
    ("NodeTreeInterfaceItem", "bases=_StructRNA;methods="),
    ("NodeTreeInterfaceSocket", "bases=NodeTreeInterfaceItem;methods="),
    ("CompositorNode", "bases=NodeInternal;methods=poll"),
    ("ShaderNode", "bases=NodeInternal;methods=poll"),
    ("TextureNode", "bases=NodeInternal;methods=poll"),
    ("GeometryNode", "bases=NodeInternal;methods=poll"),
    ("RenderEngine", "bases=_StructRNA;methods="),
    ("HydraRenderEngine", "bases=RenderEngine;methods=__init__,__del__,get_render_settings,update,render,view_update,view_draw"),
    ("GreasePencilDrawing", "bases=_StructRNA;methods=strokes"),
    ("Material", "bases=_types.ID;methods=inline_shader_nodes"),
    ("Light", "bases=_types.ID;methods=inline_shader_nodes"),
    ("World", "bases=_types.ID;methods=inline_shader_nodes"),
];
pub const STRUCT_RNA:&str="_types.bpy_struct";
pub const STRUCT_META_PROP_GROUP:&str="_types.bpy_struct_meta_idprop";
pub fn class_entry(name:&str)->Option<&'static str>{
 CLASS_TABLE.iter().find(|(n,_)|*n==name).map(|(_,v)|*v)}
/// Ordered index pair used for edge keys.
pub fn ord_ind(i1:u32,i2:u32)->(u32,u32){if i1<i2{(i1,i2)}else{(i2,i1)}}
pub fn edge_key(vertices:(u32,u32))->(u32,u32){ord_ind(vertices.0,vertices.1)}
pub fn triangle_edge_keys(v:[u32;3])->[(u32,u32);3]{
 [ord_ind(v[0],v[1]),ord_ind(v[1],v[2]),ord_ind(v[2],v[0])]}
pub fn polygon_edge_keys(verts:&[u32])->Vec<(u32,u32)>{
 (0..verts.len()).map(|i|ord_ind(verts[i],verts[(i+1)%verts.len()])).collect()}
pub fn loop_indices(loop_start:u32,loop_total:u32)->Vec<u32>{
 (loop_start..loop_start+loop_total).collect()}
#[derive(Clone,Debug,Default)] pub struct BoneRecord{pub name:String,
 pub head:[f64;3],pub tail:[f64;3],pub parent:Option<String>,pub children:Vec<String>}
impl BoneRecord{
 pub fn basename(&self)->&str{self.name.split('.').next().unwrap_or("")}
 pub fn center(&self)->[f64;3]{[(self.head[0]+self.tail[0])*0.5,
  (self.head[1]+self.tail[1])*0.5,(self.head[2]+self.tail[2])*0.5]}
 pub fn vector(&self)->[f64;3]{[self.tail[0]-self.head[0],
  self.tail[1]-self.head[1],self.tail[2]-self.head[2]]}
 pub fn translate(&mut self,vec:[f64;3]){
  for i in 0..3{self.head[i]+=vec[i];self.tail[i]+=vec[i];}}}
pub fn children_recursive(bones:&[BoneRecord],name:&str)->Vec<String>{
 let mut out=Vec::new();
 if let Some(b)=bones.iter().find(|b|b.name==name){
  for child in &b.children{out.push(child.clone());
   out.extend(children_recursive(bones,child));}}
 out}
pub fn parent_recursive(bones:&[BoneRecord],name:&str)->Vec<String>{
 let mut out=Vec::new();let mut cur=name.to_string();
 while let Some(parent)=bones.iter().find(|b|b.name==cur)
  .and_then(|b|b.parent.clone()){out.push(parent.clone());cur=parent;}
 out}
/// Name-convention attributes backing Mesh crease/paint-mask/sharp-face helpers.
pub const NAME_CONVENTION_ATTRIBUTES:&[(&str,&str,&str,&str)]=&[
 ("vertex_creases","crease_vert","POINT","FLOAT"),
 ("edge_creases","crease_edge","EDGE","FLOAT"),
 ("vertex_paint_mask",".sculpt_mask","POINT","FLOAT"),
 ("shade_flat","sharp_face","FACE","BOOLEAN")];
pub fn shade_flat(face_count:usize)->Vec<bool>{vec![true;face_count]}
pub const NODE_POLL_IDNAMES:&[(&str,&str)]=&[
 ("CompositorNode","CompositorNodeTree"),("ShaderNode","ShaderNodeTree"),
 ("TextureNode","TextureNodeTree"),("GeometryNode","GeometryNodeTree")];
pub fn node_poll(node_class:&str,tree_bl_idname:&str)->bool{
 match NODE_POLL_IDNAMES.iter().find(|(n,_)|*n==node_class){
  Some((_,id))=>*id==tree_bl_idname,None=>true}} // base Node.poll returns True
pub const HYDRA_DELEGATE_ID:&str="HdStormRendererPlugin";
/// _GenericUI dynamic draw-function list semantics.
#[derive(Default)] pub struct DynUi{draw_funcs:Vec<String>}
impl DynUi{
 pub fn new(base_draw:&str)->Self{Self{draw_funcs:vec![base_draw.into()]}}
 pub fn is_extended(&self)->bool{self.draw_funcs.len()>1}
 pub fn append(&mut self,func:&str){self.draw_funcs.push(func.into());}
 pub fn prepend(&mut self,func:&str){
  // Original inserts after the base draw function.
  if self.draw_funcs.len()>1{self.draw_funcs.insert(1,func.into());}
  else{self.draw_funcs.push(func.into());}}
 pub fn remove(&mut self,func:&str){self.draw_funcs.retain(|f|f!=func);}
 pub fn draw_funcs(&self)->&[String]{&self.draw_funcs}}
pub fn natural_sort_key(item:&str)->Vec<NaturalPart>{
 let mut parts=Vec::new();let mut cur=String::new();let mut cur_digit=None;
 for c in item.to_lowercase().chars(){
  let d=c.is_ascii_digit();
  if cur_digit==Some(d){cur.push(c);}
  else{if !cur.is_empty(){parts.push(part(&cur));}cur=c.to_string();cur_digit=Some(d);}}
 if !cur.is_empty(){parts.push(part(&cur));}parts}
fn part(s:&str)->NaturalPart{
 if s.chars().all(|c|c.is_ascii_digit()){NaturalPart::Num(s.parse().unwrap_or(0))}
 else{NaturalPart::Text(s.to_string())}}
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)] pub enum NaturalPart{Num(u64),Text(String)}
pub const PRESET_EXTENSIONS:&[&str]=&[".py",".xml"];
pub fn operator_as_keywords(props:&[(String,String)],ignore:&[&str])->Vec<(String,String)>{
 props.iter().filter(|(k,_)|!ignore.contains(&k.as_str())).cloned().collect()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn helpers(){assert_eq!(ord_ind(3,1),(1,3));
  assert_eq!(polygon_edge_keys(&[0,2,1]),vec![(0,2),(1,2),(0,1)]);
  assert!(node_poll("ShaderNode","ShaderNodeTree"));
  assert!(!node_poll("ShaderNode","GeometryNodeTree"));
  assert!(class_entry("Mesh").unwrap().contains("from_pydata"));
  let mut names=vec!["file10","file2"];names.sort_by_key(|n|natural_sort_key(n));
  assert_eq!(names,vec!["file2","file10"]);}
 #[test] fn dyn_ui(){let mut ui=DynUi::new("draw");assert!(!ui.is_extended());
  ui.append("extra");assert!(ui.is_extended());ui.remove("extra");
  assert!(!ui.is_extended());}}
