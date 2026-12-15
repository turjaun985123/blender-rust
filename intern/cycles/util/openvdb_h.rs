//! Rust conversion of upstream Blender file `intern/cycles/util/openvdb.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/openvdb.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 47;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: OpenVDB FFI grid types; known-type dispatch modelled locally";

#[derive(Clone,Debug,PartialEq)] pub enum GridKind{Float,Vec3f,Vec4f,Other}
#[derive(Clone,Debug)] pub struct GridBase{pub kind:GridKind,pub name:String}
pub fn openvdb_num_channels(g:&GridBase)->i32{match g.kind{GridKind::Float=>1,GridKind::Vec3f=>3,GridKind::Vec4f=>4,GridKind::Other=>0}}
pub fn openvdb_grid_type_operation<F:FnMut(&GridBase,usize)->bool>(g:&GridBase,mut op:F)->bool{
 let ch=openvdb_num_channels(g); if ch==0{return false;} op(g,ch as usize)}
pub fn openvdb_convert_to_known_type(g:&GridBase)->Option<GridBase>{
 if g.kind==GridKind::Other{None}else{Some(g.clone())}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let g=GridBase{kind:GridKind::Vec3f,name:"v".into()};
 assert_eq!(openvdb_num_channels(&g),3);}}
