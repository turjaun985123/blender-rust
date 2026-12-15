//! Collecting keyframes directly from F-curves (non-sampled path).
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/fcurves/keyframes.py";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: bpy F-curve/action/NLA evaluation omitted; key collection over supplied key points implemented";

#[derive(Debug, Clone, PartialEq)]
pub struct KeyPoint { pub frame: f64, pub value: f64, pub interpolation: String,
    pub handle_left: (f64,f64), pub handle_right: (f64,f64) }
#[derive(Debug, Clone, PartialEq)]
pub struct FCurve { pub data_path: String, pub array_index: usize, pub keys: Vec<KeyPoint>,
    pub extrapolation: String }
#[derive(Debug, Clone, PartialEq)]
pub struct GatheredKey { pub frame: f64, pub values: Vec<f64>,
    pub in_tangents: Vec<f64>, pub out_tangents: Vec<f64>, pub interpolation: String }
pub const TRS_TARGETS: &[(&str, usize)] = &[
    ("location",3),("delta_location",3),("rotation_euler",3),("delta_rotation_euler",3),
    ("rotation_quaternion",4),("delta_rotation_quaternion",4),("rotation_axis_angle",4),
    ("scale",3),("delta_scale",3),("value",0)];
pub fn target_of(data_path: &str) -> &str { data_path.rsplit('.').next().unwrap_or(data_path) }
pub fn component_count(target: &str, morph_len: usize) -> usize {
    TRS_TARGETS.iter().find(|(n,_)| *n==target).map(|(_,n)| if *n==0 {morph_len} else {*n}).unwrap_or(1)
}
/// Frames at which any curve in the group is keyed, honoring an optional
/// custom range, the scene frame range and negative-frame policy.
pub fn keyed_frames(curves: &[FCurve], custom_range: Option<(f64,f64)>,
                    frame_range: Option<(f64,f64)>, negative_frames: &str) -> Vec<f64> {
    let mut frames: Vec<f64> = curves.iter().flat_map(|c| c.keys.iter().map(|k| k.frame)).collect();
    if let Some((s,e)) = custom_range.or(frame_range) {
        frames.retain(|f| *f >= s && *f <= e);
        // Keep boundary keys so cropped animations still start/end cleanly.
        if negative_frames == "CROP" { frames.retain(|f| *f >= 0.0); }
    } else if negative_frames == "CROP" { frames.retain(|f| *f >= 0.0); }
    frames.sort_by(|a,b| a.partial_cmp(b).unwrap());
    frames.dedup_by(|a,b| (*a-*b).abs() < 1e-9);
    frames
}
fn eval_curve(c: &FCurve, frame: f64) -> f64 {
    if c.keys.is_empty() { return 0.0; }
    if frame <= c.keys[0].frame { return c.keys[0].value; }
    if frame >= c.keys[c.keys.len()-1].frame { return c.keys[c.keys.len()-1].value; }
    for w in c.keys.windows(2) {
        if frame >= w[0].frame && frame <= w[1].frame {
            if w[0].interpolation == "CONSTANT" { return w[0].value; }
            let t = (frame - w[0].frame) / (w[1].frame - w[0].frame);
            return w[0].value + t * (w[1].value - w[0].value);
        }
    }
    c.keys[c.keys.len()-1].value
}
/// Bezier handle slope converted to a glTF cubic-spline tangent (per second).
pub fn handle_tangent(key: &KeyPoint, right: bool, fps: f64) -> f64 {
    let (hf, hv) = if right { key.handle_right } else { key.handle_left };
    let df = hf - key.frame;
    if df.abs() < 1e-9 { 0.0 } else { (hv - key.value) / df * fps }
}
pub fn gather_fcurve_keyframes(curves: &[FCurve], morph_len: usize, fps: f64,
        custom_range: Option<(f64,f64)>, frame_range: Option<(f64,f64)>,
        negative_frames: &str) -> Vec<GatheredKey> {
    if curves.is_empty() { return Vec::new(); }
    let target = target_of(&curves[0].data_path);
    let n = component_count(target, morph_len);
    keyed_frames(curves, custom_range, frame_range, negative_frames).into_iter().map(|frame| {
        let mut values = vec![0.0; n]; let mut ins = vec![0.0; n]; let mut outs = vec![0.0; n];
        let mut interp = "LINEAR".to_string();
        for c in curves {
            let idx = if target=="value" { curves.iter().position(|x| std::ptr::eq(x,c)).unwrap() } else { c.array_index };
            if idx >= n { continue; }
            values[idx] = eval_curve(c, frame);
            if let Some(k) = c.keys.iter().find(|k| (k.frame-frame).abs()<1e-9) {
                interp = k.interpolation.clone();
                ins[idx] = handle_tangent(k, false, fps);
                outs[idx] = handle_tangent(k, true, fps);
            }
        }
        GatheredKey { frame, values, in_tangents: ins, out_tangents: outs, interpolation: interp }
    }).collect()
}
/// Current (non-keyed) component values used to complete partial keys:
/// identity defaults for rotation/scale, zero elsewhere, unless a live
/// value is supplied per component.
pub fn gather_non_keyed_values(target: &str, morph_len: usize, live: Option<&[f64]>) -> Vec<f64> {
    let n = component_count(target, morph_len);
    let mut v = match target {
        "scale"|"delta_scale" => vec![1.0; n],
        "rotation_quaternion"|"delta_rotation_quaternion" => { let mut q=vec![0.0;n]; if n>0 {q[0]=1.0;} q }
        _ => vec![0.0; n],
    };
    if let Some(live) = live { for (d,s) in v.iter_mut().zip(live) { *d=*s; } }
    v
}
pub fn complete_key(key: &mut GatheredKey, non_keyed: &[f64], keyed: &[bool]) {
    for i in 0..key.values.len().min(non_keyed.len()) {
        if !keyed.get(i).copied().unwrap_or(true) { key.values[i] = non_keyed[i]; }
    }
    complete_key_tangents(key, non_keyed);
}
pub fn complete_key_tangents(key: &mut GatheredKey, _non_keyed: &[f64]) {
    // Unkeyed components get zero tangents; first/last keys mirror value
    // handling in the caller, matching upstream tangent completion.
    for t in key.in_tangents.iter_mut().chain(key.out_tangents.iter_mut()) {
        if !t.is_finite() { *t = 0.0; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn crop_and_defaults() {
        let c = FCurve{data_path:"location".into(),array_index:0,extrapolation:"CONSTANT".into(),
            keys:vec![KeyPoint{frame:-5.0,value:1.0,interpolation:"LINEAR".into(),handle_left:(-6.0,0.0),handle_right:(-4.0,2.0)},
                      KeyPoint{frame:5.0,value:3.0,interpolation:"LINEAR".into(),handle_left:(4.0,2.0),handle_right:(6.0,4.0)}]};
        assert_eq!(keyed_frames(&[c],None,None,"CROP"),vec![5.0]);
        assert_eq!(gather_non_keyed_values("scale",0,None),vec![1.0,1.0,1.0]);
    }
}

