//! VR Scene Inspection add-on registration.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/viewport_vr_preview/__init__.py";
pub const ORIGINAL_LINES: u32 = 55;
pub const STATUS: &str = "written-partial: bpy registration, OpenXR build option";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct BlInfo{pub name:&'static str,pub author:&'static str,
    pub version:(u32,u32,u32),pub blender:(u32,u32,u32),pub location:&'static str,
    pub description:&'static str,pub support:&'static str,
    pub doc_url:&'static str,pub category:&'static str}
pub const BL_INFO:BlInfo=BlInfo{
    name:"VR Scene Inspection",author:"Blender Foundation",
    version:(0,11,2),blender:(3,2,0),location:"3D View > Sidebar > VR",
    description:"View the viewport with virtual reality glasses (head-mounted displays)",
    support:"OFFICIAL",
    doc_url:"{BLENDER_MANUAL_URL}/addons/3d_view/vr_scene_inspection.html",
    category:"3D View"};
pub const SUBMODULES:&[&str]=&["action_map","gui","operators","properties","preferences"];
pub fn register_plan(xr_openxr:bool)->Vec<String>{
    if !xr_openxr{ return vec!["register_class:gui.VIEW3D_PT_vr_info".into()]; }
    SUBMODULES.iter().map(|m|format!("{}.register",m)).collect() }
pub fn unregister_plan(xr_openxr:bool)->Vec<String>{
    if !xr_openxr{ return vec!["unregister_class:gui.VIEW3D_PT_vr_info".into()]; }
    SUBMODULES.iter().map(|m|format!("{}.unregister",m)).collect() }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn init(){
  assert_eq!(register_plan(false).len(),1);
  assert_eq!(register_plan(true).len(),5);
  assert_eq!(BL_INFO.version,(0,11,2)); } }
