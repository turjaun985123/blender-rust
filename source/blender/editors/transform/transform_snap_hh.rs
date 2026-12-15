//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap.hh` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap.hh";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial: TransInfo/event stand-ins; drawing omitted";

pub const SNAP_MIN_DISTANCE:i32=30;
/// DNA eSnapFlag bits.
pub mod snap_flag{pub const SCE_SNAP:u16=1<<0;pub const SCE_SNAP_ROTATE:u16=1<<1;pub const SCE_SNAP_PEEL_OBJECT:u16=1<<2;
 pub const SCE_SNAP_NOT_TO_ACTIVE:u16=1<<4;pub const SCE_SNAP_ABS_GRID:u16=1<<5;pub const SCE_SNAP_ABS_TIME_STEP:u16=1<<5;
 pub const SCE_SNAP_BACKFACE_CULLING:u16=1<<6;pub const SCE_SNAP_KEEP_ON_SAME_OBJECT:u16=1<<7;
 pub const SCE_SNAP_TO_INCLUDE_EDITED:u16=1<<8;pub const SCE_SNAP_TO_INCLUDE_NONEDITED:u16=1<<9;pub const SCE_SNAP_TO_ONLY_SELECTABLE:u16=1<<10;}
/// DNA eSnapMode bits (geometry + animation share the type).
pub mod snap_mode{pub const NONE:u32=0;pub const TO_FRAME:u32=1<<0;pub const TO_SECOND:u32=1<<1;pub const TO_MARKERS:u32=1<<2;
 pub const TO_KEYS:u32=1<<3;pub const TO_STRIPS:u32=1<<4;pub const TO_POINT:u32=1<<0;pub const TO_EDGE_MIDPOINT:u32=1<<1;
 pub const TO_EDGE_ENDPOINT:u32=1<<2;pub const TO_EDGE_PERPENDICULAR:u32=1<<3;pub const TO_EDGE:u32=1<<4;pub const TO_FACE:u32=1<<5;
 pub const TO_VOLUME:u32=1<<6;pub const TO_GRID:u32=1<<7;pub const TO_INCREMENT:u32=1<<8;pub const INDIVIDUAL_NEAREST:u32=1<<9;
 pub const INDIVIDUAL_PROJECT:u32=1<<10;pub const TO_FACE_MIDPOINT:u32=1<<11;pub const TO_ORIGIN:u32=1<<12;
 pub const TO_VERTEX:u32=TO_POINT|TO_EDGE_ENDPOINT;
 pub const TO_GEOM:u32=TO_VERTEX|TO_EDGE|TO_FACE|TO_FACE_MIDPOINT|TO_EDGE_MIDPOINT|TO_EDGE_PERPENDICULAR;}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SnapSource{#[default]Closest=0,Center=1,Median=2,Active=3}
#[derive(Clone,Debug,Default)] pub struct TransSnap{pub flag:u16,pub mode:u32,pub snap_source:[f32;3],pub snap_target:[f32;3],pub snap_normal:[f32;3],pub valid:bool}
#[derive(Clone,Debug,Default)] pub struct TransInfo{pub spacetype:i32,pub mode:i32,pub modifiers:u32,pub tsnap:TransSnap,pub snap_points:Vec<[f32;3]>,pub selected_snap_point:Option<usize>}
pub const MOD_SNAP:u32=1; pub const MOD_SNAP_INVERT:u32=2;
pub fn transform_snap_is_active(t:&TransInfo)->bool{t.tsnap.flag&snap_flag::SCE_SNAP!=0||t.modifiers&MOD_SNAP!=0}
pub fn valid_snap(t:&TransInfo)->bool{t.tsnap.valid}
pub fn using_snapping_normal(t:&TransInfo)->bool{t.tsnap.mode&(snap_mode::TO_FACE|snap_mode::TO_VOLUME)!=0}
pub fn valid_snapping_normal(t:&TransInfo)->bool{using_snapping_normal(t)&&t.tsnap.snap_normal.iter().any(|v|*v!=0.0)}
pub fn add_snap_point(t:&mut TransInfo){t.snap_points.push(t.tsnap.snap_target);t.selected_snap_point=Some(t.snap_points.len()-1);}
pub fn remove_snap_point(t:&mut TransInfo){if let Some(i)=t.selected_snap_point.take(){if i<t.snap_points.len(){t.snap_points.remove(i);}}}
pub fn get_snap_point(t:&TransInfo)->[f32;3]{t.selected_snap_point.and_then(|i|t.snap_points.get(i).copied()).unwrap_or(t.tsnap.snap_target)}
pub fn reset_snapping(t:&mut TransInfo){t.tsnap.valid=false;t.tsnap.snap_normal=[0.0;3];}
pub fn free_snapping(t:&mut TransInfo){reset_snapping(t);t.snap_points.clear();t.selected_snap_point=None;}
pub fn transform_snap_distance_len_squared(_t:&TransInfo,p1:[f32;3],p2:[f32;3])->f32{(0..3).map(|i|(p1[i]-p2[i]).powi(2)).sum()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn geom_includes_vertex(){assert_ne!(snap_mode::TO_GEOM&snap_mode::TO_POINT,0);}
 #[test] fn snap_points(){let mut t=TransInfo::default();t.tsnap.snap_target=[1.0,2.0,3.0];add_snap_point(&mut t);assert_eq!(get_snap_point(&t),[1.0,2.0,3.0]);remove_snap_point(&mut t);assert!(t.snap_points.is_empty());}}
