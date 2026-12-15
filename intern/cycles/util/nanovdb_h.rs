//! Rust conversion of upstream Blender file `intern/cycles/util/nanovdb.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/nanovdb.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 44;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: NanoVDB/OpenVDB FFI grid conversion; stand-in grid types only";

// Stand-ins for the external NanoVDB/OpenVDB grid handles.
#[derive(Clone,Debug,Default)] pub struct GridHandle{pub name:String,pub voxel_count:usize,pub precision:i32}
#[derive(Clone,Debug,Default)] pub struct MaskGrid{pub name:String,pub active_voxels:usize}
#[derive(Clone,Debug,Default)] pub struct GridBase{pub name:String,pub channels:usize}
pub const NANOVDB_USE_TBB_MIN:(u32,u32)=(32,9);
pub fn nanovdb_use_tbb(major:u32,minor:u32)->bool{ major>32||(major==32&&minor>=9) }
pub fn nanovdb_to_openvdb_mask(handle:&GridHandle)->MaskGrid{MaskGrid{name:handle.name.clone(),active_voxels:handle.voxel_count}}
pub fn openvdb_to_nanovdb(grid:&GridBase,precision:i32,_clipping:f32)->GridHandle{GridHandle{name:grid.name.clone(),voxel_count:0,precision}}
#[cfg(test)] mod tests{use super::*;#[test] fn t(){assert!(nanovdb_use_tbb(32,9));assert!(!nanovdb_use_tbb(32,8));}}
