//! Building a sampled bone animation sampler.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/armature/sampler.py";
pub const ORIGINAL_LINES: u32 = 290;
pub const STATUS: &str = "written-partial: bpy/vtree lookup, meshopt encoding and accessor registration omitted; conversion implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct SampledKey { pub frame: f64, pub values: Vec<f64> }
#[derive(Debug, Clone, PartialEq)]
pub struct AccessorDesc { pub count: usize, pub kind: &'static str, pub byte_length: usize }
#[derive(Debug, Clone, PartialEq)]
pub struct Sampler { pub input: AccessorDesc, pub output: AccessorDesc,
    pub interpolation: String, pub times: Vec<f32>, pub values: Vec<f32>,
    pub meshopt: bool, pub log: Vec<String> }
pub const CHANNELS: &[&str] = &["location", "rotation_quaternion", "scale"];
pub fn convert_values(channel: &str, v: &[f64], yup: bool) -> Vec<f32> {
    let f=|x:f64| x as f32;
    if !yup { return match channel {
        "rotation_quaternion" if v.len()==4 => vec![f(v[1]),f(v[2]),f(v[3]),f(v[0])],
        _ => v.iter().map(|x| f(*x)).collect() }; }
    match channel {
        "location" if v.len()>=3 => vec![f(v[0]),f(v[2]),f(-v[1])],
        "scale" if v.len()>=3 => vec![f(v[0]),f(v[2]),f(v[1])],
        "rotation_quaternion" if v.len()==4 => vec![f(v[1]),f(v[3]),f(-v[2]),f(v[0])],
        _ => v.iter().map(|x| f(*x)).collect(),
    }
}
pub fn output_shape(channel: &str, key_count: usize, value_len: usize) -> (&'static str, usize, usize) {
    match channel {
        "location"|"scale" => ("VEC3", key_count, 12),
        "rotation_quaternion" => ("VEC4", key_count, 16),
        // Morph weights: flat scalars, count = keys * targets.
        _ => ("SCALAR", key_count*value_len, 4),
    }
}
/// STEP only when every key is constant-interpolated and fallback says
/// so; CUBICSPLINE is never produced by sampling (fallback applies).
pub fn gather_interpolation(node_animated: bool, node_interpolation: &str,
        key_count: usize, fallback: &str) -> String {
    if key_count <= 1 { return "LINEAR".into(); }
    if node_animated && node_interpolation=="CONSTANT" { return "STEP".into(); }
    if node_interpolation=="BEZIER" { return fallback.into(); }
    "LINEAR".into()
}
pub fn gather_sampled_animation_sampler(channel: &str, keys: &[SampledKey], fps: f64,
        yup: bool, slide_to_zero: bool, interpolation: &str, meshopt_requested: bool)
        -> Option<Sampler> {
    if keys.is_empty() || fps==0.0 { return None; }
    let first = if slide_to_zero { keys[0].frame } else { 0.0 };
    let times: Vec<f32> = keys.iter().map(|k| ((k.frame-first)/fps) as f32).collect();
    let values: Vec<f32> = keys.iter().flat_map(|k| convert_values(channel,&k.values,yup)).collect();
    let (kind,count,stride) = output_shape(channel, keys.len(), keys[0].values.len());
    let mut log=Vec::new();
    let meshopt = if meshopt_requested && interpolation=="CUBICSPLINE" {
        log.push(format!("Meshopt compression for channel {channel} is not supported, skipping compression for this channel"));
        false } else { meshopt_requested };
    Some(Sampler{ input: AccessorDesc{count:keys.len(),kind:"SCALAR",byte_length:keys.len()*4},
        output: AccessorDesc{count,kind,byte_length:count*stride},
        interpolation: interpolation.into(), times, values, meshopt, log })
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn sampler_times() {
        let keys=vec![SampledKey{frame:10.0,values:vec![0.0;3]},SampledKey{frame:34.0,values:vec![1.0,0.0,0.0]}];
        let s=gather_sampled_animation_sampler(CHANNELS[0],&keys,24.0,true,true,"LINEAR",false).unwrap();
        assert_eq!(s.times,vec![0.0,1.0]);
    } }

