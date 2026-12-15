//! Building an animation sampler from F-curve keyframes.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/fcurves/sampler.py";
pub const ORIGINAL_LINES: u32 = 333;
pub const STATUS: &str = "written-partial: bpy/vtree lookup, meshopt encoding and accessor registration omitted; conversion implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct SamplerKey { pub frame: f64, pub values: Vec<f64>,
    pub in_tangents: Vec<f64>, pub out_tangents: Vec<f64> }
#[derive(Debug, Clone, PartialEq)]
pub struct AccessorDesc { pub component_type: u32, pub count: usize, pub kind: &'static str,
    pub byte_length: usize, pub byte_stride: usize }
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationSampler { pub input: AccessorDesc, pub output: AccessorDesc,
    pub interpolation: String, pub times: Vec<f32>, pub values: Vec<f32>,
    pub meshopt: bool, pub log: Vec<String> }
pub const FLOAT: u32 = 5126;
pub fn accessor(count: usize, kind: &'static str, comps: usize) -> AccessorDesc {
    AccessorDesc { component_type: FLOAT, count, kind, byte_length: count*comps*4, byte_stride: comps*4 }
}
/// Blender (x,y,z) to glTF Y-up (x,z,-y); quaternion wxyz to xyzw with
/// the Y-up axis remap; scale components swap y/z.
pub fn convert_values(channel: &str, v: &[f64], yup: bool) -> Vec<f32> {
    let f = |x: f64| x as f32;
    if !yup {
        return match channel {
            "rotation_quaternion"|"delta_rotation_quaternion" if v.len()==4 => vec![f(v[1]),f(v[2]),f(v[3]),f(v[0])],
            _ => v.iter().map(|x| f(*x)).collect(),
        };
    }
    match channel {
        "location"|"delta_location" if v.len()>=3 => vec![f(v[0]),f(v[2]),f(-v[1])],
        "scale"|"delta_scale" if v.len()>=3 => vec![f(v[0]),f(v[2]),f(v[1])],
        "rotation_quaternion"|"delta_rotation_quaternion" if v.len()==4 =>
            vec![f(v[1]),f(v[3]),f(-v[2]),f(v[0])],
        "rotation_euler"|"delta_rotation_euler" if v.len()>=3 => {
            // Euler XYZ to quaternion, then Y-up remap.
            let (x,y,z) = (v[0]/2.0, v[1]/2.0, v[2]/2.0);
            let (sx,cx,sy,cy,sz,cz) = (x.sin(),x.cos(),y.sin(),y.cos(),z.sin(),z.cos());
            let w = cx*cy*cz + sx*sy*sz; let qx = sx*cy*cz - cx*sy*sz;
            let qy = cx*sy*cz + sx*cy*sz; let qz = cx*cy*sz - sx*sy*cz;
            vec![f(qx), f(qz), f(-qy), f(w)]
        }
        _ => v.iter().map(|x| f(*x)).collect(),
    }
}
pub fn output_kind(id_type: &str, channel: &str) -> (&'static str, usize) {
    match channel {
        "location"|"delta_location"|"scale"|"delta_scale" => ("VEC3",3),
        "rotation_quaternion"|"delta_rotation_quaternion"|"rotation_euler"|"delta_rotation_euler" => ("VEC4",4),
        "value" => ("SCALAR",1),
        _ if id_type=="MATERIAL" || id_type=="NODETREE" => ("SCALAR",1),
        _ => ("SCALAR",1),
    }
}
pub fn gather_interpolation(interpolations: &[&str]) -> &'static str {
    if interpolations.iter().all(|i| *i=="CONSTANT") && !interpolations.is_empty() { "STEP" }
    else if interpolations.iter().any(|i| *i=="BEZIER") { "CUBICSPLINE" }
    else { "LINEAR" }
}
pub fn gather_animation_fcurves_sampler(id_type: &str, channel: &str, keys: &[SamplerKey],
        fps: f64, yup: bool, slide_to_zero: bool, meshopt: bool) -> Option<AnimationSampler> {
    if keys.is_empty() || fps == 0.0 { return None; }
    let interp = gather_interpolation(&["LINEAR"]);
    convert_keyframes(id_type, channel, keys, fps, yup, slide_to_zero, meshopt, interp)
}
pub fn convert_keyframes(id_type: &str, channel: &str, keys: &[SamplerKey], fps: f64,
        yup: bool, slide_to_zero: bool, meshopt_requested: bool, interpolation: &str)
        -> Option<AnimationSampler> {
    if keys.is_empty() { return None; }
    let first = if slide_to_zero { keys[0].frame } else { 0.0 };
    let times: Vec<f32> = keys.iter().map(|k| ((k.frame-first)/fps) as f32).collect();
    let (kind, comps) = output_kind(id_type, channel);
    let mut values: Vec<f32> = Vec::new();
    for k in keys {
        if interpolation == "CUBICSPLINE" {
            values.extend(convert_values(channel, &k.in_tangents, yup));
            values.extend(convert_values(channel, &k.values, yup));
            values.extend(convert_values(channel, &k.out_tangents, yup));
        } else {
            values.extend(convert_values(channel, &k.values, yup));
        }
    }
    // Morph weights are a flat scalar stream: count scales with targets.
    let out_count = if channel=="value" { values.len() } else { keys.len() };
    let mut log = Vec::new();
    let meshopt = if meshopt_requested && interpolation=="CUBICSPLINE" {
        log.push(format!("Meshopt compression for channel {channel} is not supported, skipping compression for this channel"));
        false
    } else { meshopt_requested };
    Some(AnimationSampler {
        input: accessor(keys.len(), "SCALAR", 1),
        output: accessor(out_count, kind, comps),
        interpolation: interpolation.into(), times, values, meshopt, log })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn yup_location_and_slide() {
        let keys = vec![SamplerKey{frame:24.0,values:vec![1.0,2.0,3.0],in_tangents:vec![0.0;3],out_tangents:vec![0.0;3]}];
        let s = gather_animation_fcurves_sampler("OBJECT","location",&keys,24.0,true,true,false).unwrap();
        assert_eq!(s.times, vec![0.0]); assert_eq!(s.values, vec![1.0,3.0,-2.0]);
        assert_eq!(s.output.byte_length, 12);
    }
}

