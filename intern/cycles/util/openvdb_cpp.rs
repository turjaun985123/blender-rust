//! Rust conversion of upstream Blender file `intern/cycles/util/openvdb.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/openvdb.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 80;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenVDB FFI conversion of unknown grid types";

#[derive(Clone,Debug,PartialEq)] pub enum GridKind{Float,Vec3f,Vec4f,Double,Vec3d,Other}
#[derive(Clone,Debug)] pub struct GridBase{pub kind:GridKind,pub name:String,pub values:Vec<f64>}
pub fn openvdb_convert_to_known_type(g:&GridBase)->Option<GridBase>{
 let kind=match g.kind{GridKind::Double=>GridKind::Float,GridKind::Vec3d=>GridKind::Vec3f,
  GridKind::Other=>return None,ref k=>k.clone()};
 Some(GridBase{kind,name:g.name.clone(),values:g.values.clone()})}
pub fn openvdb_num_channels(g:&GridBase)->i32{match g.kind{GridKind::Float|GridKind::Double=>1,
 GridKind::Vec3f|GridKind::Vec3d=>3,GridKind::Vec4f=>4,GridKind::Other=>0}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let g=GridBase{kind:GridKind::Double,name:"d".into(),values:vec![1.0]};
 assert_eq!(openvdb_convert_to_known_type(&g).unwrap().kind,GridKind::Float);}}
