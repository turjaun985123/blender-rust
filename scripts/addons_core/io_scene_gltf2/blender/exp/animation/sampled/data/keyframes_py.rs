//! Sampling data-block property keyframes with glTF value transforms.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/data/keyframes.py";
pub const ORIGINAL_LINES: u32 = 201;
pub const STATUS: &str = "written-partial: bpy frame stepping, node-tree evaluation and sampling-cache reads omitted; value transforms and constancy implemented";

pub const EPSILON: f64 = 0.0001;
#[derive(Debug, Clone, PartialEq)]
pub struct DataKey { pub frame:f64, pub values:Vec<f64> }
/// Pointer paths whose sampled values need a transform before export.
pub const TRANSFORMED_PATHS: &[(&str,&str)] = &[
    ("/materials/XXX/pbrMetallicRoughness/baseColorFactor","factor_channel"),
    ("/materials/XXX/emissiveFactor","factor_channel"),
    ("/materials/XXX/extensions/KHR_materials_emissive_strength/emissiveStrength","strength_channel"),
    ("/materials/XXX/occlusionTexture/strength","strength_channel"),
    ("/extensions/KHR_lights_punctual/lights/XXX/intensity","lamp_type"),
    ("/extensions/KHR_lights_punctual/lights/XXX/spot.outerConeAngle","half_angle")];
pub fn sample_frames(start:f64,end:f64,step:f64) -> Vec<f64> {
    if step<=0.0||end<start { return vec![start]; }
    let mut v=Vec::new(); let mut f=start;
    while f<end-1e-9 { v.push(f); f+=step; } v.push(end); v }
/// Light intensity: SPEC mode divides by 4pi (and applies the watts to
/// lumens factor upstream); SUN stays as-is; huge sentinel values from
/// quadratic falloff are clamped.
pub fn transform_intensity(value:f64, lamp_type:&str, lighting_mode:&str) -> f64 {
    let v = value.min(1.0e13);
    if lighting_mode=="SPEC" && lamp_type!="SUN" { v/(4.0*std::f64::consts::PI) } else { v } }
pub fn transform_value(path:&str, values:&[f64], lamp_type:&str, lighting_mode:&str) -> Vec<f64> {
    if path.ends_with("/intensity") {
        return values.iter().map(|v| transform_intensity(*v,lamp_type,lighting_mode)).collect(); }
    if path.ends_with("spot.outerConeAngle") {
        return values.iter().map(|v| v*0.5).collect(); }
    // Factor channels keep at most 4 components, padded with 1.0 alpha.
    let mut v:Vec<f64>=values.iter().take(4).copied().collect();
    if path.ends_with("baseColorFactor") && v.len()==3 { v.push(1.0); }
    v }
pub fn fcurve_is_constant(keys:&[DataKey]) -> bool {
    keys.len()<2 || keys.windows(2).all(|w| w[0].values.iter().zip(&w[1].values)
        .all(|(a,b)| (a-b).abs()<=EPSILON)) }
pub fn fcurve_channel_is_constant(keys:&[DataKey], channel:usize) -> bool {
    keys.len()<2 || keys.windows(2).all(|w| {
        let a=w[0].values.get(channel).copied().unwrap_or(0.0);
        let b=w[1].values.get(channel).copied().unwrap_or(0.0);
        (a-b).abs()<=EPSILON }) }
pub fn gather_data_sampled_keyframes(keys:Vec<DataKey>, path:&str, lamp_type:&str,
        lighting_mode:&str, reverse:bool) -> Vec<DataKey> {
    let mut out:Vec<DataKey>=keys.into_iter().map(|k| DataKey{frame:k.frame,
        values:transform_value(path,&k.values,lamp_type,lighting_mode)}).collect();
    if reverse { out.reverse(); } out }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn transforms() {
        assert_eq!(transform_value("/materials/0/pbrMetallicRoughness/baseColorFactor",&[1.0,0.0,0.0],"","SPEC"),
                   vec![1.0,0.0,0.0,1.0]);
        assert!((transform_intensity(4.0*std::f64::consts::PI,"POINT","SPEC")-1.0).abs()<1e-9);
    } }

