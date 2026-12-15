//! Rust conversion of upstream Blender file `intern/cycles/util/nanovdb.cpp`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/nanovdb.cpp";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 311;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: actual NanoVDB tree traversal/conversion via OpenVDB FFI";

#[derive(Clone,Debug,Default)] pub struct GridHandle{pub name:String,pub voxels:Vec<([i32;3],f32)>,pub precision:i32}
#[derive(Clone,Debug,Default)] pub struct MaskGrid{pub name:String,pub active:Vec<[i32;3]>}
#[derive(Clone,Debug,Default)] pub struct GridBase{pub name:String,pub voxels:Vec<([i32;3],f32)>}
pub fn nanovdb_to_openvdb_mask(h:&GridHandle)->MaskGrid{MaskGrid{name:h.name.clone(),active:h.voxels.iter().map(|v|v.0).collect()}}
pub fn openvdb_to_nanovdb(g:&GridBase,precision:i32,clipping:f32)->GridHandle{
 let step=if precision>0{10f32.powi(-precision)}else{1.0};
 let voxels=g.voxels.iter().filter(|v|v.1.abs()>=clipping)
  .map(|v|(v.0,(v.1/step).round()*step)).collect();
 GridHandle{name:g.name.clone(),voxels,precision}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){let g=GridBase{name:"d".into(),voxels:vec![([0,0,0],0.001),([1,0,0],2.0)]};
 assert_eq!(openvdb_to_nanovdb(&g,2,0.01).voxels.len(),1);}}
