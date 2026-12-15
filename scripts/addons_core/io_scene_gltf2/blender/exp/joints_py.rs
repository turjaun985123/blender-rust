//! Gathering joint nodes from armature bones.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/joints.py";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written-partial: bpy/vtree bone traversal and extras generation omitted; joint node construction implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct JointNode { pub name:String, pub translation:Option<[f64;3]>,
    pub rotation:Option<[f64;4]>, pub scale:Option<[f64;3]>,
    pub children:Vec<String>, pub visible:bool,
    pub extensions:Option<String>, pub extras:Option<String> }
pub fn convert_swizzle_location(loc:[f64;3], yup:bool) -> [f64;3] {
    if yup {[loc[0],loc[2],-loc[1]]} else {loc} }
/// Quaternion wxyz in, wxyz out with Y-up remap.
pub fn convert_swizzle_rotation(rot:[f64;4], yup:bool) -> [f64;4] {
    if yup {[rot[0],rot[1],rot[3],-rot[2]]} else {rot} }
pub fn convert_swizzle_scale(scale:[f64;3], yup:bool) -> [f64;3] {
    if yup {[scale[0],scale[2],scale[1]]} else {scale} }
/// Build a joint node from a decomposed local matrix; identity TRS
/// components are omitted, leaf bones get the `_leaf` suffix.
pub fn gather_joint_vnode(bone_name:&str, leaf_of:Option<&str>,
        translation:[f64;3], rotation_wxyz:[f64;4], scale:[f64;3],
        children:Vec<String>, yup:bool, visible:bool,
        node_visibility:bool, extras:Option<String>) -> JointNode {
    let t=convert_swizzle_location(translation,yup);
    let r=convert_swizzle_rotation(rotation_wxyz,yup);
    let s=convert_swizzle_scale(scale,yup);
    JointNode{
        name:match leaf_of { Some(n)=>format!("{n}_leaf"), None=>bone_name.into() },
        translation:if t!=[0.0;3] {Some(t)} else {None},
        rotation:if r!=[1.0,0.0,0.0,0.0] {Some([r[1],r[2],r[3],r[0]])} else {None},
        scale:if s!=[1.0;3] {Some(s)} else {None},
        children, visible,
        extensions:gather_extensions(visible,node_visibility),
        extras } }
pub fn gather_extensions(visible:bool, enabled:bool) -> Option<String> {
    if enabled && !visible { Some("KHR_node_visibility".into()) } else { None } }
pub fn gather_extras(enabled:bool, extras:Option<String>) -> Option<String> {
    if enabled {extras} else {None} }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn identity_omitted_leaf_named() {
        let n=gather_joint_vnode("b",Some("tip"),[0.0;3],[1.0,0.0,0.0,0.0],[1.0;3],
            vec![],true,false,true,None);
        assert_eq!(n.name,"tip_leaf"); assert!(n.translation.is_none());
        assert_eq!(n.extensions.as_deref(),Some("KHR_node_visibility"));
    } }

