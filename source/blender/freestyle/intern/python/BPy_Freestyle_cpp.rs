//! Python binding for BPy_Freestyle.cpp: descriptor table plus logic over stand-ins, no CPython FFI.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/python/BPy_Freestyle.cpp";
pub const ORIGINAL_LINES: u32 = 638;
pub const STATUS: &str = "written-partial: RNA scene/ColorRamp/CurveMapping objects and HSV ramp modes over stand-ins";

/// Module function table (name, flags) of the `_freestyle` module.
pub const MODULE_NAME: &str = "_freestyle";
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("getCurrentScene", "METH_NOARGS"), ("blendRamp", "METH_VARARGS"),
    ("evaluateColorRamp", "METH_VARARGS"), ("evaluateCurveMappingF", "METH_VARARGS")];
/// Init calls in upstream order: MediumType/Nature first, then the rest.
pub const INIT_ORDER: &[&str] = &["MediumType", "Nature", "BBox", "BinaryPredicate0D",
    "BinaryPredicate1D", "ContextFunctions", "FrsMaterial", "FrsNoise", "Id", "IntegrationType",
    "Interface0D", "Interface1D", "Iterator", "Operators", "SShape", "StrokeAttribute",
    "StrokeShader", "UnaryFunction0D", "UnaryFunction1D", "UnaryPredicate0D", "UnaryPredicate1D",
    "ViewMap", "ViewShape"];
/// Ramp blend type names to eMaterial_RampBlend values (DNA_material_types.h).
pub fn ramp_blend_type(name: &str) -> Result<i32, String> {
    Ok(match name { "MIX" => 0, "ADD" => 1, "MULTIPLY" => 2, "SUBTRACT" => 3, "SCREEN" => 4,
        "DIVIDE" => 5, "DIFFERENCE" => 6, "DARKEN" => 7, "LIGHTEN" => 8, "OVERLAY" => 9,
        "DODGE" => 10, "BURN" => 11, "HUE" => 12, "SATURATION" => 13, "VALUE" => 14,
        "COLOR" => 15, "SOFT_LIGHT" => 16, "LINEAR_LIGHT" => 17, "EXCLUSION" => 18,
        _ => return Err("argument 1 is an unknown ramp blend type".to_string()) })
}
/// `blendRamp(type, color1, fac, color2)` for the arithmetic modes; fac mixes toward the blend.
pub fn blend_ramp(kind: &str, color1: [f32; 3], fac: f32, color2: [f32; 3]) -> Result<[f32; 3], String> {
    let t = ramp_blend_type(kind)?;
    let mut out = [0.0; 3];
    for i in 0..3 { let (a, b) = (color1[i], color2[i]);
        let blended = match t { 0 => b, 1 => a + b, 2 => a * b, 3 => a - b,
            4 => 1.0 - (1.0 - a) * (1.0 - b), 5 => if b == 0.0 { a } else { a / b },
            6 => (a - b).abs(), 7 => a.min(b), 8 => a.max(b),
            18 => a + b - 2.0 * a * b, _ => b };
        out[i] = a + (blended - a) * fac; }
    Ok(out) }
/// `getCurrentScene()` over a stand-in scene name.
pub fn get_current_scene(scene: Option<&str>) -> Result<&str, String> {
    scene.ok_or_else(|| "current scene not available".to_string()) }
/// `evaluateColorRamp(ramp, position)`: linear interpolation over sorted RGBA stops.
pub fn evaluate_color_ramp(stops: &[(f32, [f32; 4])], position: f32) -> Result<[f32; 4], String> {
    if stops.is_empty() { return Err("failed to evaluate the color ramp".to_string()); }
    if position <= stops[0].0 { return Ok(stops[0].1); }
    for w in stops.windows(2) { if position <= w[1].0 {
        let span = w[1].0 - w[0].0; let t = if span == 0.0 { 0.0 } else { (position - w[0].0) / span };
        let mut out = [0.0; 4]; for i in 0..4 { out[i] = w[0].1[i] + (w[1].1[i] - w[0].1[i]) * t; }
        return Ok(out); } }
    Ok(stops[stops.len() - 1].1) }
/// `evaluateCurveMappingF(curve, value)`: piecewise-linear curve, extrapolate flag upstream.
pub fn evaluate_curve_mapping_f(points: &[(f32, f32)], value: f32) -> Result<f32, String> {
    if points.is_empty() { return Err("2nd argument is out of range".to_string()); }
    if value <= points[0].0 { return Ok(points[0].1); }
    for w in points.windows(2) { if value <= w[1].0 {
        let span = w[1].0 - w[0].0; let t = if span == 0.0 { 0.0 } else { (value - w[0].0) / span };
        return Ok(w[0].1 + (w[1].1 - w[0].1) * t); } }
    Ok(points[points.len() - 1].1) }

#[cfg(test)]
mod tests { use super::*;
    #[test] fn freestyle_module_logic() {
        assert_eq!(MODULE_FUNCTIONS.len(), 4);
        assert_eq!(INIT_ORDER[0], "MediumType"); assert_eq!(INIT_ORDER.len(), 22);
        assert_eq!(ramp_blend_type("EXCLUSION").unwrap(), 18);
        assert!(ramp_blend_type("NOPE").is_err());
        assert_eq!(blend_ramp("ADD", [0.25, 0.5, 0.75], 1.0, [0.25, 0.25, 0.25]).unwrap(), [0.5, 0.75, 1.0]);
        assert!(get_current_scene(None).is_err());
        let stops = [(0.0, [0.0; 4]), (1.0, [1.0; 4])];
        assert_eq!(evaluate_color_ramp(&stops, 0.5).unwrap(), [0.5; 4]);
        assert_eq!(evaluate_curve_mapping_f(&[(0.0, 0.0), (2.0, 4.0)], 1.0).unwrap(), 2.0);
    }
}
