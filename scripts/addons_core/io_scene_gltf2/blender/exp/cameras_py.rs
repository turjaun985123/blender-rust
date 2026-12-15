//! Gathering glTF cameras from Blender cameras.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/cameras.py";
pub const ORIGINAL_LINES: u32 = 154;
pub const STATUS: &str = "written-partial: bpy camera/render settings and extras generation omitted; projection math and pointer paths implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct BlenderCamera { pub name:String, pub cam_type:String, pub ortho_scale:f64,
    pub clip_start:f64, pub clip_end:f64, pub angle:f64, pub sensor_fit:String }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderSettings { pub resolution_x:f64, pub resolution_y:f64,
    pub pixel_aspect_x:f64, pub pixel_aspect_y:f64 }
#[derive(Debug, Clone, PartialEq)]
pub enum Projection { Orthographic{xmag:f64,ymag:f64,znear:f64,zfar:f64},
                      Perspective{aspect_ratio:f64,yfov:f64,znear:f64,zfar:f64} }
#[derive(Debug, Clone, PartialEq)]
pub struct Camera { pub name:String, pub cam_type:String, pub projection:Projection,
    pub pointer_paths:Vec<(&'static str,&'static str,usize)> }
pub fn gather_type(cam:&BlenderCamera) -> Option<&'static str> {
    match cam.cam_type.as_str() { "PERSP"=>Some("perspective"),
        "ORTHO"=>Some("orthographic"), _=>None } }
pub fn filter_camera(cam:&BlenderCamera) -> bool { gather_type(cam).is_some() }
/// Vertical FOV from Blender's angle, honoring sensor fit.
pub fn yfov_blender_to_gltf(angle:f64, width:f64, height:f64, sensor_fit:&str) -> f64 {
    let horizontal = sensor_fit=="HORIZONTAL" || (sensor_fit=="AUTO" && width>=height);
    if horizontal && height>0.0 {
        2.0*((angle/2.0).tan()*height/width).atan()
    } else { angle } }
pub fn gather_orthographic(cam:&BlenderCamera, r:&RenderSettings)
        -> Option<(Projection,Vec<(&'static str,&'static str,usize)>)> {
    if gather_type(cam)!=Some("orthographic") { return None; }
    let scene_x=r.resolution_x*r.pixel_aspect_x;
    let scene_y=r.resolution_y*r.pixel_aspect_y;
    let square=scene_x.max(scene_y);
    if square==0.0 { return None; }
    Some((Projection::Orthographic{
        xmag:cam.ortho_scale*(scene_x/square)/2.0,
        ymag:cam.ortho_scale*(scene_y/square)/2.0,
        znear:cam.clip_start,zfar:cam.clip_end},
        vec![("ortho_scale_x","/cameras/XXX/orthographic/xmag",1),
             ("ortho_scale_y","/cameras/XXX/orthographic/ymag",1),
             ("clip_end","/cameras/XXX/orthographic/zfar",1),
             ("clip_start","/cameras/XXX/orthographic/znear",1)])) }
pub fn gather_perspective(cam:&BlenderCamera, r:&RenderSettings)
        -> Option<(Projection,Vec<(&'static str,&'static str,usize)>)> {
    if gather_type(cam)!=Some("perspective") { return None; }
    let width=r.pixel_aspect_x*r.resolution_x;
    let height=r.pixel_aspect_y*r.resolution_y;
    if height==0.0 { return None; }
    Some((Projection::Perspective{aspect_ratio:width/height,
        yfov:yfov_blender_to_gltf(cam.angle,width,height,&cam.sensor_fit),
        znear:cam.clip_start,zfar:cam.clip_end},
        vec![("clip_end","/cameras/XXX/perspective/zfar",1),
             ("clip_start","/cameras/XXX/perspective/znear",1),
             ("angle","/cameras/XXX/perspective/yfov",1)])) }
pub fn gather_camera(cam:&BlenderCamera, r:&RenderSettings) -> Option<Camera> {
    if !filter_camera(cam) { return None; }
    let (projection,pointer_paths)=gather_orthographic(cam,r)
        .or_else(|| gather_perspective(cam,r))?;
    Some(Camera{name:cam.name.clone(),cam_type:gather_type(cam)?.into(),
        projection,pointer_paths}) }
pub fn gather_name(cam:&BlenderCamera) -> &str { &cam.name }
pub fn gather_extensions() -> Option<String> { None }
pub fn gather_extras(enabled:bool, extras:Option<String>) -> Option<String> {
    if enabled {extras} else {None} }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ortho_mags() {
        let cam=BlenderCamera{name:"C".into(),cam_type:"ORTHO".into(),ortho_scale:10.0,
            clip_start:0.1,clip_end:100.0,angle:0.7,sensor_fit:"AUTO".into()};
        let r=RenderSettings{resolution_x:1920.0,resolution_y:1080.0,pixel_aspect_x:1.0,pixel_aspect_y:1.0};
        match gather_camera(&cam,&r).unwrap().projection {
            Projection::Orthographic{xmag,ymag,..}=>{
                assert!((xmag-5.0).abs()<1e-9); assert!((ymag-2.8125).abs()<1e-9); }
            _=>panic!("ortho expected") }
    } }

