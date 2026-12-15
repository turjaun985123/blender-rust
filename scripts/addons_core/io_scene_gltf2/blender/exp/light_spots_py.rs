//! Spot-light cone angles for KHR_lights_punctual.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/light_spots.py";
pub const ORIGINAL_LINES: u32 = 47;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightSpot { pub inner_cone_angle:f64, pub outer_cone_angle:f64 }
pub const POINTER_PATHS: &[(&str,&str)] = &[
    ("spot_blend","/extensions/KHR_lights_punctual/lights/XXX/spot.innerConeAngle"),
    ("spot_size","/extensions/KHR_lights_punctual/lights/XXX/spot.outerConeAngle")];
pub fn filter_light_spot(lamp_type:&str) -> bool { lamp_type=="SPOT" }
pub fn gather_inner_cone_angle(spot_size:f64, spot_blend:f64) -> f64 {
    let angle=spot_size*0.5; angle-angle*spot_blend }
pub fn gather_outer_cone_angle(spot_size:f64) -> f64 { spot_size*0.5 }
pub fn gather_light_spot(lamp_type:&str, spot_size:f64, spot_blend:f64) -> Option<LightSpot> {
    if !filter_light_spot(lamp_type) { return None; }
    Some(LightSpot{inner_cone_angle:gather_inner_cone_angle(spot_size,spot_blend),
                   outer_cone_angle:gather_outer_cone_angle(spot_size)}) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn cones() {
        let s=gather_light_spot("SPOT",1.0,0.5).unwrap();
        assert_eq!((s.inner_cone_angle,s.outer_cone_angle),(0.25,0.5));
        assert!(gather_light_spot("POINT",1.0,0.0).is_none()); } }

