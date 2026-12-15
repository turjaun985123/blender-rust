//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_skel_convert.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_skel_convert.hh";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written";


use std::collections::HashMap;
pub type ObjExportMap=HashMap<String,String>; // object name -> USD prim path
#[derive(Clone,Debug,Default)] pub struct BlendShape{pub name:String,pub offsets:Vec<[f32;3]>,pub normal_offsets:Vec<[f32;3]>,pub point_indices:Vec<i32>}
#[derive(Clone,Debug,Default)] pub struct Skeleton{pub joints:Vec<String>,pub bind_transforms:Vec<[[f64;4];4]>,pub rest_transforms:Vec<[[f64;4];4]>}
#[derive(Clone,Debug,Default)] pub struct DeformGroup{pub name:String,pub weights:Vec<(usize,f32)>}
/// Declaration surface: blend-shape/skeleton/skinning import and the export
/// chasers that finish UsdSkel authoring after the writers run.
pub fn joint_leaf_name(joint_path:&str)->&str{joint_path.rsplit('/').next().unwrap_or(joint_path)}
pub fn parent_joint_index(joints:&[String],index:usize)->Option<usize>{
 let path=&joints[index];
 let parent=path.rfind('/').map(|i|&path[..i])?;
 joints.iter().position(|j|j==parent)}
pub fn export_maps_valid(arm:&ObjExportMap,skinned:&ObjExportMap,shape:&ObjExportMap)->bool{
 arm.values().chain(skinned.values()).chain(shape.values()).all(|p|p.starts_with('/'))}
#[cfg(test)] mod tests{use super::*;#[test] fn parents(){let j=vec!["root".to_string(),"root/hip".into(),"root/hip/knee".into()];
 assert_eq!(parent_joint_index(&j,2),Some(1));assert_eq!(joint_leaf_name(&j[2]),"knee");}}
