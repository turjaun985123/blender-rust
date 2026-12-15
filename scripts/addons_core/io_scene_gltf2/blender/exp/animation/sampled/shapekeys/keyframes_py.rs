//! Sampling shape-key keyframes frame by frame.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/sampled/shapekeys/keyframes.py";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: bpy frame stepping/depsgraph evaluation and sampling-cache reads omitted; frame enumeration and optimization implemented";

pub const EPSILON: f64 = 0.0001;
#[derive(Debug, Clone, PartialEq)]
pub struct SampledKey { pub frame: f64, pub values: Vec<f64> }
/// Frames to sample: start..=end by step, always including the end frame.
pub fn sample_frames(start: f64, end: f64, step: f64) -> Vec<f64> {
    if step <= 0.0 || end < start { return vec![start]; }
    let mut frames = Vec::new(); let mut f = start;
    while f < end - 1e-9 { frames.push(f); f += step; }
    frames.push(end); frames
}
pub fn fcurve_is_constant(keys: &[SampledKey]) -> bool {
    if keys.len() < 2 { return true; }
    keys.windows(2).all(|w| w[0].values.iter().zip(&w[1].values)
        .all(|(a,b)| (a-b).abs() <= EPSILON))
}
/// Optimize: collapse a constant run to its first/last keys unless the
/// keep-setting (gltf_optimize_animation) or a non-animated node channel
/// forces retention. Interior keys equal to both neighbours are dropped.
pub fn gather_sampled_keyframes(mut keys: Vec<SampledKey>, optimize: bool,
        keep: bool, node_channel_animated: bool) -> Vec<SampledKey> {
    if keys.len() <= 2 || !optimize || keep { return keys; }
    if fcurve_is_constant(&keys) && !node_channel_animated {
        return vec![keys.remove(0)];
    }
    let mut out: Vec<SampledKey> = Vec::new();
    for k in keys {
        let redundant = out.len() >= 1 && {
            let prev = &out[out.len()-1];
            prev.values.iter().zip(&k.values).all(|(a,b)| (a-b).abs() <= EPSILON)
        };
        if redundant && out.len() > 1 { continue; }
        out.push(k);
    }
    out
}

/// Complete a morph key with live values for unkeyed shape keys.
pub fn complete_key(values: &mut [f64], non_keyed: &[f64], keyed: &[bool]) {
    for i in 0..values.len().min(non_keyed.len()) {
        if !keyed.get(i).copied().unwrap_or(true) { values[i]=non_keyed[i]; }
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn frames_include_end() { assert_eq!(sample_frames(0.0,10.0,3.0),vec![0.0,3.0,6.0,9.0,10.0]); }
    #[test] fn constant_collapses() {
        let keys=(0..5).map(|i| SampledKey{frame:i as f64,values:vec![1.0]}).collect();
        assert_eq!(gather_sampled_keyframes(keys,true,false,false).len(),1);
    } }

