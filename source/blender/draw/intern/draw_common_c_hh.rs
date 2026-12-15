//! Forward declarations and module lifecycle entry points (C-facing surface).
//!
//! Self-contained Rust equivalent of upstream `source/blender/draw/intern/draw_common_c.hh` (commit 7d892b4e).
//! GPU submission is represented as recorded plans; no live GPU calls.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_common_c.hh";
pub const ORIGINAL_LINES: u32 = 86;
pub const STATUS: &str = "written";


#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)] pub struct ObjectId(pub u64);
#[derive(Clone,Debug,Default)] pub struct DrwData{
    pub curves_module: Option<CurvesModule>,
    pub pointcloud_module: Option<PointCloudModule>,
    pub gsplat_module: Option<GSplatModule>,
    pub volume_module: Option<VolumeModule>,
    pub smoke_textures: Vec<u64>,
}
#[derive(Clone,Debug,Default)] pub struct CurvesModule{ pub initialized:bool, pub sync_count:u64 }
#[derive(Clone,Debug,Default)] pub struct PointCloudModule{ pub initialized:bool }
#[derive(Clone,Debug,Default)] pub struct GSplatModule{ pub initialized:bool, pub sync_count:u64 }
#[derive(Clone,Debug,Default)] pub struct VolumeModule{ pub initialized:bool }
#[derive(Clone,Debug,Default)] pub struct Manager{ pub submit_count:u64, pub resource_len:u32 }
#[derive(Clone,Debug,Default)] pub struct View{ pub inverted:bool, pub view_len:u32 }
#[derive(Clone,Debug,Default)] pub struct ObjectRef{ pub object:ObjectId, pub is_dupli:bool }
impl Default for ObjectId{ fn default()->Self{Self(0)} }
// Curves lifecycle (drw_data None upstream means the DST global; here explicit).
pub fn drw_curves_init(data:&mut DrwData){ data.curves_module=Some(CurvesModule{initialized:true,..Default::default()}); }
pub fn drw_curves_begin_sync(data:&mut DrwData){ if let Some(m)=&mut data.curves_module{ m.sync_count+=1; } }
pub fn drw_curves_module_free(data:&mut DrwData){ data.curves_module=None; }
pub fn drw_curves_update(manager:&mut Manager){ manager.submit_count+=1; }
// Point cloud.
pub fn drw_pointcloud_init(data:&mut DrwData){ data.pointcloud_module=Some(PointCloudModule{initialized:true}); }
pub fn drw_pointcloud_module_free(data:&mut DrwData){ data.pointcloud_module=None; }
// GSplat.
pub fn drw_gsplat_init(data:&mut DrwData){ data.gsplat_module=Some(GSplatModule{initialized:true,..Default::default()}); }
pub fn drw_gsplat_begin_sync(data:&mut DrwData){ if let Some(m)=&mut data.gsplat_module{ m.sync_count+=1; } }
pub fn drw_gsplat_module_free(data:&mut DrwData){ data.gsplat_module=None; }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum GSplatEnsure{ Ellipses, Radiance, EllipsesRadiance }
pub fn drw_gsplat_ensure(manager:&mut Manager,_view:&View,_kind:GSplatEnsure){ manager.submit_count+=1; }
pub fn pointcloud_is_gsplat(has_gsplat_attrs:bool, point_count:usize)->bool{ has_gsplat_attrs && point_count>0 }
// Volume.
pub fn drw_volume_init(data:&mut DrwData){ data.volume_module=Some(VolumeModule{initialized:true}); }
pub fn drw_volume_module_free(data:&mut DrwData){ data.volume_module=None; }
// Fluid (draw_fluid.cc surface).
#[derive(Clone,Debug,Default)] pub struct FluidModifierData{
    pub smoke_texture:Option<u64>, pub coba_field:Option<u64>, pub velocity:Option<u64>,
    pub flags:Option<u64>, pub range_field:Option<u64>, pub highres:bool,
}
pub fn drw_smoke_ensure(fmd:&mut FluidModifierData, highres:bool){ fmd.highres=highres; if fmd.smoke_texture.is_none(){fmd.smoke_texture=Some(1);} }
pub fn drw_smoke_ensure_coba_field(fmd:&mut FluidModifierData){ if fmd.coba_field.is_none(){fmd.coba_field=Some(2);} }
pub fn drw_smoke_ensure_velocity(fmd:&mut FluidModifierData){ if fmd.velocity.is_none(){fmd.velocity=Some(3);} }
pub fn drw_fluid_ensure_flags(fmd:&mut FluidModifierData){ if fmd.flags.is_none(){fmd.flags=Some(4);} }
pub fn drw_fluid_ensure_range_field(fmd:&mut FluidModifierData){ if fmd.range_field.is_none(){fmd.range_field=Some(5);} }
pub fn drw_smoke_free(fmd:&mut FluidModifierData){ *fmd=FluidModifierData::default(); }
pub fn drw_smoke_begin_sync(data:&mut DrwData){ data.smoke_textures.clear(); }
pub fn drw_smoke_exit(data:&mut DrwData){ data.smoke_textures.clear(); }
#[cfg(test)] mod tests{ use super::*; #[test] fn lifecycle(){ let mut d=DrwData::default(); drw_curves_init(&mut d); drw_curves_begin_sync(&mut d); assert_eq!(d.curves_module.as_ref().unwrap().sync_count,1); drw_curves_module_free(&mut d); assert!(d.curves_module.is_none()); } }

