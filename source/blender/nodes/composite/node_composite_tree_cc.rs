//! Rust conversion of upstream Blender file `source/blender/nodes/composite/node_composite_tree.cc`.
//!
//! Compositor node tree type registration modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/node_composite_tree.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 220;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: scene/render tagging and context lookup modelled as data";

/// Tree type idname / group idname / UI name.
pub const TREE_IDNAME:&str="CompositorNodeTree";
pub const GROUP_IDNAME:&str="CompositorNodeGroup";
pub const UI_NAME:&str="Compositor";
/// Node classes offered in the compositor add menu, in order:
/// (class constant, display name).
pub const NODE_CLASSES:&[(&str,&str)]=&[
 ("NODE_CLASS_INPUT","Input"),("NODE_CLASS_OUTPUT","Output"),
 ("NODE_CLASS_OP_COLOR","Color"),("NODE_CLASS_OP_VECTOR","Vector"),
 ("NODE_CLASS_OP_FILTER","Filter"),("NODE_CLASS_CONVERTER","Converter"),
 ("NODE_CLASS_MATTE","Matte"),("NODE_CLASS_DISTORT","Distort"),
 ("NODE_CLASS_GROUP","Group"),("NODE_CLASS_INTERFACE","Interface"),
 ("NODE_CLASS_LAYOUT","Layout")];
/// Socket types valid in a compositor tree.
pub fn socket_type_valid(socket_type:&str)->bool{
 matches!(socket_type,
  "SOCK_FLOAT"|"SOCK_INT"|"SOCK_BOOLEAN"|"SOCK_VECTOR"|"SOCK_RGBA"|
  "SOCK_STRING"|"SOCK_MENU"|"SOCK_ROTATION"|"SOCK_MATRIX"|
  "SOCK_INT_VECTOR"|"SOCK_BUNDLE"|"SOCK_CLOSURE"|"SOCK_EXTEND")}
/// Whether a link between two socket types is valid: same type, or
/// an implicit conversion between numeric/color types.
pub fn validate_link(from_type:&str,to_type:&str)->bool{
 if from_type==to_type{return true;}
 let numeric=|t:&str|matches!(t,
  "SOCK_FLOAT"|"SOCK_INT"|"SOCK_BOOLEAN"|"SOCK_VECTOR"|"SOCK_RGBA");
 numeric(from_type)&&numeric(to_type)}
/// Registered tree type description.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct CompositorTreeType{pub idname:&'static str,
 pub group_idname:&'static str,pub ui_name:&'static str}
pub fn register_node_tree_type_cmp()->CompositorTreeType{
 CompositorTreeType{idname:TREE_IDNAME,group_idname:GROUP_IDNAME,
  ui_name:UI_NAME}}
/// Tag a scene's compositor for re-render (stand-in flag).
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct SceneCompositorState{pub render_tagged:bool,pub tree_name:String}
impl SceneCompositorState{
 pub fn tag_render(&mut self){self.render_tagged=true;}
 pub fn clear_tag(&mut self){self.render_tagged=false;}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn registration(){
  let tt=register_node_tree_type_cmp();
  assert_eq!(tt.idname,"CompositorNodeTree");
  assert_eq!(NODE_CLASSES.len(),11);
  assert_eq!(NODE_CLASSES[0].1,"Input");}
 #[test]fn socket_and_link_validation(){
  assert!(socket_type_valid("SOCK_RGBA"));
  assert!(!socket_type_valid("SOCK_GEOMETRY"));
  assert!(validate_link("SOCK_FLOAT","SOCK_VECTOR"));
  assert!(validate_link("SOCK_RGBA","SOCK_RGBA"));
  assert!(!validate_link("SOCK_STRING","SOCK_FLOAT"));}
 #[test]fn render_tag(){
  let mut state=SceneCompositorState::default();
  state.tag_render();assert!(state.render_tagged);
  state.clear_tag();assert!(!state.render_tagged);}
}
