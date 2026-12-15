//! Building a sampled data animation sampler.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/data/sampler.py";
pub const ORIGINAL_LINES: u32 = 162;
pub const STATUS: &str = "written-partial: bpy lookup, meshopt encoding and accessor registration omitted; conversion implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct DataKey { pub frame:f64, pub values:Vec<f64> }
#[derive(Debug, Clone, PartialEq)]
pub struct Sampler { pub interpolation:String, pub times:Vec<f32>, pub values:Vec<f32>,
    pub input_count:usize, pub output_count:usize, pub output_kind:&'static str,
    pub meshopt:bool }
pub fn convert_to_gltf(value:&[f64]) -> Vec<f32> { value.iter().map(|v| *v as f32).collect() }
pub fn output_kind(value_len:usize) -> &'static str {
    match value_len { 1=>"SCALAR", 2=>"VEC2", 3=>"VEC3", 4=>"VEC4", _=>"SCALAR" } }
pub fn gather_interpolation(animated:bool, node_interpolation:&str, fallback:&str) -> String {
    if animated && node_interpolation=="CONSTANT" { "STEP".into() }
    else if node_interpolation=="BEZIER" { fallback.into() }
    else { "LINEAR".into() } }
pub fn gather_data_sampled_animation_sampler(keys:&[DataKey], fps:f64, slide_to_zero:bool,
        interpolation:&str, meshopt:bool) -> Option<Sampler> {
    if keys.is_empty()||fps==0.0 { return None; }
    let first=if slide_to_zero {keys[0].frame} else {0.0};
    let times=keys.iter().map(|k| ((k.frame-first)/fps) as f32).collect();
    let values:Vec<f32>=keys.iter().flat_map(|k| convert_to_gltf(&k.values)).collect();
    Some(Sampler{interpolation:interpolation.into(),times,values,
        input_count:keys.len(),output_count:keys.len(),
        output_kind:output_kind(keys[0].values.len()),meshopt}) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn kinds() { assert_eq!(output_kind(3),"VEC3"); assert_eq!(output_kind(1),"SCALAR"); } }

