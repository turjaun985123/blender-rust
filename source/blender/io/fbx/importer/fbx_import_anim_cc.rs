//! Rust equivalent of upstream Blender file `source/blender/io/fbx/importer/fbx_import_anim.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/fbx/importer/fbx_import_anim.cc";
pub const ORIGINAL_LINES: u32 = 959;
pub const STATUS: &str = "written-partial: ufbx animation evaluation and Blender action/slot/FCurve storage replaced by stand-in records behind AnimProvider trait; property conversion, transform curve baking and action assembly logic preserved";

use std::collections::{HashMap, HashSet};

pub type Mat4 = [[f64; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
pub fn mat4_invert(m: &Mat4) -> Mat4 {
    let mut a = [[0.0f64; 8]; 4];
    for row in 0..4 {
        for col in 0..4 { a[row][col] = m[col][row]; }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs())).unwrap();
        if a[pivot][col].abs() < 1e-15 { return MAT4_IDENTITY; }
        a.swap(col, pivot);
        let div = a[col][col];
        for v in &mut a[col] { *v /= div; }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                for k in 0..8 { let sub = factor * a[col][k]; a[row][k] -= sub; }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 { out[col][row] = a[row][4 + col]; }
    }
    out
}
fn mat4_translation(m: &Mat4) -> [f64; 3] { [m[3][0], m[3][1], m[3][2]] }
fn decompose(m: &Mat4) -> ([f64; 3], [f64; 4], [f64; 3]) {
    // Location, quaternion (w,x,y,z), scale.
    let mut scale = [0.0; 3];
    let mut rot = [[0.0; 3]; 3]; // rot[row][col]
    for col in 0..3 {
        scale[col] = (m[col][0] * m[col][0] + m[col][1] * m[col][1]
            + m[col][2] * m[col][2]).sqrt();
        let inv = if scale[col] > 0.0 { 1.0 / scale[col] } else { 0.0 };
        for row in 0..3 {
            rot[row][col] = m[col][row] * inv;
        }
    }
    let trace = rot[0][0] + rot[1][1] + rot[2][2];
    let quat = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s / 4.0, (rot[2][1] - rot[1][2]) / s,
         (rot[0][2] - rot[2][0]) / s, (rot[1][0] - rot[0][1]) / s]
    } else if rot[0][0] > rot[1][1] && rot[0][0] > rot[2][2] {
        let s = (1.0 + rot[0][0] - rot[1][1] - rot[2][2]).sqrt() * 2.0;
        [(rot[2][1] - rot[1][2]) / s, s / 4.0,
         (rot[0][1] + rot[1][0]) / s, (rot[0][2] + rot[2][0]) / s]
    } else if rot[1][1] > rot[2][2] {
        let s = (1.0 + rot[1][1] - rot[0][0] - rot[2][2]).sqrt() * 2.0;
        [(rot[0][2] - rot[2][0]) / s, (rot[0][1] + rot[1][0]) / s,
         s / 4.0, (rot[1][2] + rot[2][1]) / s]
    } else {
        let s = (1.0 + rot[2][2] - rot[0][0] - rot[1][1]).sqrt() * 2.0;
        [(rot[1][0] - rot[0][1]) / s, (rot[0][2] + rot[2][0]) / s,
         (rot[1][2] + rot[2][1]) / s, s / 4.0]
    };
    (mat4_translation(m), quat, scale)
}
fn quat_to_euler_xyz(q: [f64; 4]) -> [f64; 3] {
    let [w, x, y, z] = q;
    let sinr_cosp = 2.0 * (w * x + y * z);
    let cosr_cosp = 1.0 - 2.0 * (x * x + y * y);
    let sinp = 2.0 * (w * y - z * x);
    let siny_cosp = 2.0 * (w * z + x * y);
    let cosy_cosp = 1.0 - 2.0 * (y * y + z * z);
    [
        sinr_cosp.atan2(cosr_cosp),
        if sinp.abs() >= 1.0 {
            std::f64::consts::FRAC_PI_2.copysign(sinp)
        } else {
            sinp.asin()
        },
        siny_cosp.atan2(cosy_cosp),
    ]
}
fn quat_to_axis_angle(q: [f64; 4]) -> [f64; 4] {
    // (angle, x, y, z)
    let w = q[0].clamp(-1.0, 1.0);
    let angle = 2.0 * w.acos();
    let s = (1.0 - w * w).sqrt();
    if s < 1e-8 {
        [angle, 1.0, 0.0, 0.0]
    } else {
        [angle, q[1] / s, q[2] / s, q[3] / s]
    }
}
pub fn escape_rna(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}
/// Custom property names are truncated to fit ID property limits.
pub fn custom_property_name(name: &str) -> String {
    const MAX_IDPROP_NAME: usize = 64;
    let mut out = String::new();
    for ch in name.chars() {
        if out.len() + ch.len_utf8() >= MAX_IDPROP_NAME { break; }
        out.push(ch);
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct CurveKey {
    pub time: f64,
    pub value: f64,
    pub cubic: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Curve {
    pub keys: Vec<CurveKey>,
}
impl Curve {
    pub fn evaluate(&self, time: f64, default: f64) -> f64 {
        if self.keys.is_empty() { return default; }
        if time <= self.keys[0].time { return self.keys[0].value; }
        for pair in self.keys.windows(2) {
            if time <= pair[1].time {
                let span = pair[1].time - pair[0].time;
                if span <= 0.0 { return pair[1].value; }
                let t = (time - pair[0].time) / span;
                return pair[0].value + (pair[1].value - pair[0].value) * t;
            }
        }
        self.keys[self.keys.len() - 1].value
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Node,
    Camera,
    Light,
    Material,
    BlendChannel,
}
#[derive(Clone, Debug)]
pub struct AnimProp {
    pub element: u64,
    pub kind: PropKind,
    pub name: String,
    pub curves: Vec<Option<Curve>>,
    pub static_values: Vec<f64>,
    pub is_user_defined: bool,
    /// Custom property type: "double", "int", "bool", "double_array".
    pub custom_type: String,
}
impl AnimProp {
    pub fn is_transform(&self) -> bool {
        matches!(self.name.as_str(), "Lcl Translation" | "Lcl Rotation" | "Lcl Scaling")
    }
    fn curve(&self, channel: usize) -> Option<&Curve> {
        self.curves.get(channel).and_then(|c| c.as_ref())
    }
    fn static_value(&self, channel: usize) -> f64 {
        self.static_values.get(channel).copied().unwrap_or(0.0)
    }
}
#[derive(Clone, Debug, Default)]
pub struct CameraInfo {
    pub aperture_mode: String, // focal_length/horizontal/vertical/horizontal_and_vertical
    pub film_size_inch: [f64; 2],
    pub lens: f64,
    pub clip_start: f64,
    pub clip_end: f64,
    pub shift_x: f64,
    pub shift_y: f64,
    pub ortho_scale: f64,
    pub focus_distance: f64,
}
#[derive(Clone, Debug, Default)]
pub struct LightInfo {
    pub color: [f64; 3],
    pub energy: f64,
    pub spot_size: f64,
    pub spot_blend: f64,
}
#[derive(Clone, Debug, Default)]
pub struct TargetInfo {
    pub element: u64,
    pub name: String,
    pub object: Option<u64>,
    pub object_type: String,
    pub data: Option<u64>,
    pub data_type: String,
    pub data_name: String,
    pub rotation_mode: String,
    pub is_bone: bool,
    pub bone_name: String,
    pub armature: Option<u64>,
    pub bone_depth: usize,
    pub bone_local_bind_inverse: Mat4,
    pub armature_pose_matrix: Mat4,
    pub parent_bone_length: f64,
    pub bone_parent_offset: Option<Mat4>,
    pub camera: CameraInfo,
    pub light: LightInfo,
    pub hidden: bool,
    pub material: Option<u64>,
    pub material_name: String,
    pub diffuse_color: [f64; 3],
    pub shape_key: Option<(u64, usize, String)>, // key id, block index, block name
}
#[derive(Clone, Debug, Default)]
pub struct Mapping {
    pub targets: HashMap<u64, TargetInfo>,
    pub meshes_reparented_to_armature: HashSet<u64>,
    pub shape_slider_ranges: HashMap<(u64, usize), (f32, f32)>,
}
#[derive(Clone, Debug)]
pub struct FbxImportParams {
    pub fps: f64,
    pub anim_offset: f64,
    pub geometry_scale: f64,
    pub root_scale: f64,
    pub bake_space_transform: bool,
    pub axis_adjust_matrix: Mat4,
}
impl Default for FbxImportParams {
    fn default() -> Self {
        Self {
            fps: 24.0, anim_offset: 1.0, geometry_scale: 1.0, root_scale: 1.0,
            bake_space_transform: false, axis_adjust_matrix: MAT4_IDENTITY,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interpolation {
    Linear,
    Constant,
}
#[derive(Clone, Debug)]
pub struct CurveSample {
    pub time_sec: f64,
    pub value: f64,
}
#[derive(Clone, Debug)]
pub struct PropertyCurve {
    pub rna_path: String,
    pub array_index: i32,
    pub samples: Vec<CurveSample>,
    pub interpolation: Interpolation,
    pub group: String,
}
pub trait AnimProvider {
    fn create_action(&mut self, name: &str) -> u64;
    fn ensure_slot(&mut self, action: u64, id_type: &str, name: &str) -> u64;
    fn assign_action_if_unassigned(&mut self, id: u64, action: u64, slot: u64);
    fn create_fcurve(
        &mut self, action: u64, slot: u64, group: &str, rna_path: &str,
        array_index: i32, samples: &[(f32, f32)], interpolation: Interpolation);
    fn set_manual_frame_range(&mut self, action: u64, start: f32, end: f32);
    fn warn(&mut self, message: &str);
    /// Evaluate a node's local transform at a time in a layer.
    fn evaluate_transform(&self, element: u64, layer: u64, time: f64) -> Mat4;
}
fn check_key_count<P: AnimProvider>(provider: &mut P, count: usize) -> bool {
    if count > i32::MAX as usize {
        provider.warn("Animation curve too large to import, exceeds max int size");
        false
    } else {
        true
    }
}
pub fn samples_match_static(samples: &[CurveSample], value: f64) -> bool {
    let threshold = 1e-5 * 1.0f64.max(value.abs());
    samples.iter().all(|s| (s.value - value).abs() <= threshold)
}
fn add_property_curves(
    out: &mut Vec<PropertyCurve>,
    prop: &AnimProp,
    rna_path: &str,
    static_values: &[f64],
    convert: &dyn Fn(f64, usize) -> f64,
    skip_static: bool,
    interpolation: Interpolation,
    group: &str,
) {
    let num_channels = prop.curves.len();
    for channel in 0..num_channels {
        let Some(curve) = prop.curve(channel) else { continue };
        let samples: Vec<CurveSample> = curve.keys.iter().map(|key| CurveSample {
            time_sec: key.time,
            value: convert(key.value, channel),
        }).collect();
        let static_value = static_values.get(channel).copied().unwrap_or(0.0);
        if skip_static && samples_match_static(&samples, static_value) {
            continue;
        }
        out.push(PropertyCurve {
            rna_path: rna_path.to_string(),
            array_index: if num_channels > 1 { channel as i32 } else { 0 },
            samples,
            interpolation,
            group: group.to_string(),
        });
    }
}
fn has_animated_prop(props: &[&AnimProp], name: &str) -> bool {
    props.iter().any(|p| p.name == name && p.curves.iter().any(|c| c.is_some()))
}
fn camera_curves(
    out: &mut Vec<PropertyCurve>,
    props: &[&AnimProp],
    target: &TargetInfo,
    params: &FbxImportParams,
) {
    let camera = &target.camera;
    let fov_prop = match camera.aperture_mode.as_str() {
        "focal_length" => None,
        "horizontal_and_vertical" => Some("FieldOfViewX"),
        _ => Some("FieldOfView"),
    };
    let film_mm = 25.4 * if camera.aperture_mode == "vertical" {
        camera.film_size_inch[1]
    } else {
        camera.film_size_inch[0]
    };
    let unit_scale = params.geometry_scale * params.root_scale;
    let fov_animated = fov_prop.map(|name| has_animated_prop(props, name)).unwrap_or(false);
    for prop in props {
        match prop.name.as_str() {
            "FocalLength" => {
                if !fov_animated {
                    add_property_curves(
                        out, prop, "lens", &[camera.lens], &|v, _| v,
                        true, Interpolation::Linear, "");
                }
            }
            name if Some(name) == fov_prop => {
                add_property_curves(
                    out, prop, "lens", &[camera.lens],
                    &|fov, _| {
                        let half_tan = (fov.to_radians() / 2.0).tan();
                        if half_tan > 0.0 { film_mm * 0.5 / half_tan } else { 0.0 }
                    },
                    true, Interpolation::Linear, "");
            }
            "FocusDistance" => add_property_curves(
                out, prop, "dof.focus_distance", &[camera.focus_distance],
                &|v, _| v * unit_scale / 1000.0, true, Interpolation::Linear, ""),
            "NearPlane" => add_property_curves(
                out, prop, "clip_start", &[camera.clip_start],
                &|v, _| v * unit_scale, true, Interpolation::Linear, ""),
            "FarPlane" => add_property_curves(
                out, prop, "clip_end", &[camera.clip_end],
                &|v, _| v * unit_scale, true, Interpolation::Linear, ""),
            "FilmOffsetX" if camera.film_size_inch[0] > 0.0 => add_property_curves(
                out, prop, "shift_x", &[camera.shift_x],
                &|v, _| v / camera.film_size_inch[0], true, Interpolation::Linear, ""),
            // Note: Y also divides by sensor width upstream.
            "FilmOffsetY" if camera.film_size_inch[0] > 0.0 => add_property_curves(
                out, prop, "shift_y", &[camera.shift_y],
                &|v, _| v / camera.film_size_inch[0], true, Interpolation::Linear, ""),
            "OrthoZoom" => add_property_curves(
                out, prop, "ortho_scale", &[camera.ortho_scale],
                &|v, _| v, true, Interpolation::Linear, ""),
            _ => {}
        }
    }
}
fn light_curves(out: &mut Vec<PropertyCurve>, props: &[&AnimProp], target: &TargetInfo) {
    let light = &target.light;
    let inner = props.iter().find(|p| p.name == "InnerAngle").copied();
    let outer = props.iter().find(|p| p.name == "OuterAngle").copied();
    for prop in props {
        match prop.name.as_str() {
            "Color" => add_property_curves(
                out, prop, "color", &light.color, &|v, _| v,
                true, Interpolation::Linear, ""),
            "Intensity" => add_property_curves(
                out, prop, "energy", &[light.energy], &|v, _| v * 0.01,
                true, Interpolation::Linear, ""),
            "OuterAngle" => {
                add_property_curves(
                    out, prop, "spot_size", &[light.spot_size],
                    &|v, _| v.to_radians(), true, Interpolation::Linear, "");
                if inner.is_none() {
                    // Blend curve is created from outer alone.
                    spot_blend_curve(out, None, outer, light.spot_blend);
                }
            }
            "InnerAngle" => {
                // Inner processing creates the blend curve once.
                spot_blend_curve(out, inner, outer, light.spot_blend);
            }
            _ => {}
        }
    }
}
fn spot_blend_curve(
    out: &mut Vec<PropertyCurve>,
    inner: Option<&AnimProp>,
    outer: Option<&AnimProp>,
    static_blend: f64,
) {
    let mut times: Vec<f64> = Vec::new();
    for prop in [inner, outer].into_iter().flatten() {
        if let Some(curve) = prop.curve(0) {
            times.extend(curve.keys.iter().map(|k| k.time));
        }
    }
    times.sort_by(|a, b| a.total_cmp(b));
    times.dedup();
    let inner_default = inner.map(|p| p.static_value(0)).unwrap_or(0.0);
    let outer_default = outer.map(|p| p.static_value(0)).unwrap_or(0.0);
    let mut samples: Vec<CurveSample> = times.iter().map(|&time| {
        let inner_value = inner
            .and_then(|p| p.curve(0))
            .map(|c| c.evaluate(time, inner_default))
            .unwrap_or(inner_default);
        let outer_value = outer
            .and_then(|p| p.curve(0))
            .map(|c| c.evaluate(time, outer_default))
            .unwrap_or(outer_default);
        CurveSample {
            time_sec: time,
            value: if outer_value > 0.0 { 1.0 - inner_value / outer_value } else { 0.0 },
        }
    }).collect();
    samples.sort_by(|a, b| a.time_sec.total_cmp(&b.time_sec));
    if samples_match_static(&samples, static_blend) { return; }
    out.push(PropertyCurve {
        rna_path: "spot_blend".into(),
        array_index: 0,
        samples,
        interpolation: Interpolation::Linear,
        group: String::new(),
    });
}
fn visibility_curves(out: &mut Vec<PropertyCurve>, prop: &AnimProp, target: &TargetInfo) {
    if target.is_bone { return; }
    let static_hidden = if target.hidden { 1.0 } else { 0.0 };
    for path in ["hide_viewport", "hide_render"] {
        add_property_curves(
            out, prop, path, &[static_hidden],
            &|v, _| if v.trunc() == 0.0 { 1.0 } else { 0.0 },
            true, Interpolation::Constant, "");
    }
}
fn user_property_curves(
    out: &mut Vec<PropertyCurve>, prop: &AnimProp, target: &TargetInfo,
) {
    let name = custom_property_name(&prop.name);
    let prefix = if target.is_bone {
        format!("pose.bones[\"{}\"]", escape_rna(&target.bone_name))
    } else {
        String::new()
    };
    let path = format!("{prefix}[\"{}\"]", escape_rna(&name));
    match prop.custom_type.as_str() {
        "double" => add_property_curves(
            out, prop, &path, &prop.static_values, &|v, _| v,
            true, Interpolation::Linear, ""),
        "int" | "bool" => add_property_curves(
            out, prop, &path, &prop.static_values, &|v, _| v.trunc(),
            true, Interpolation::Constant, ""),
        "double_array" if prop.curves.len() >= 3 => add_property_curves(
            out, prop, &path, &prop.static_values, &|v, _| v,
            true, Interpolation::Linear, ""),
        _ => {}
    }
}
pub fn property_curves_for_element(
    props: &[&AnimProp],
    target: &TargetInfo,
    params: &FbxImportParams,
    shape_blocks: &mut Vec<(u64, usize)>,
) -> Vec<PropertyCurve> {
    let mut out: Vec<PropertyCurve> = Vec::new();
    match target.data_type.as_str() {
        "camera" => camera_curves(&mut out, props, target, params),
        "light" => light_curves(&mut out, props, target),
        _ => {}
    }
    for prop in props {
        if prop.is_user_defined {
            user_property_curves(&mut out, prop, target);
            continue;
        }
        match prop.name.as_str() {
            "Visibility" => visibility_curves(&mut out, prop, target),
            "DiffuseColor" if target.material.is_some() => {
                add_property_curves(
                    &mut out, prop, "diffuse_color", &target.diffuse_color,
                    &|v, _| v, false, Interpolation::Linear, "");
                add_property_curves(
                    &mut out, prop,
                    "node_tree.nodes[\"Principled BSDF\"].inputs[0].default_value",
                    &target.diffuse_color, &|v, _| v, false, Interpolation::Linear, "");
            }
            "DeformPercent" => {
                if let Some((key_id, block_index, block_name)) = &target.shape_key {
                    let path = format!("key_blocks[\"{}\"].value", escape_rna(block_name));
                    add_property_curves(
                        &mut out, prop, &path, &[0.0], &|v, _| v * 0.01,
                        true, Interpolation::Linear, "");
                    shape_blocks.push((*key_id, *block_index));
                }
            }
            _ => {}
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct ElementAnimations {
    pub element: u64,
    pub order: usize,
    pub transform_props: Vec<AnimProp>,
    pub property_props: Vec<AnimProp>,
}
pub fn gather_animated_properties(
    props: &[AnimProp],
    mapping: &Mapping,
) -> Vec<ElementAnimations> {
    let mut by_element: HashMap<u64, ElementAnimations> = HashMap::new();
    let mut order = 0usize;
    for prop in props {
        if prop.curves.iter().all(|c| c.is_none()) { continue; }
        if prop.is_transform() {
            let Some(target) = mapping.targets.get(&prop.element) else { continue };
            if target.object.is_none() && !target.is_bone { continue; }
            if let Some(object) = target.object {
                if mapping.meshes_reparented_to_armature.contains(&object) {
                    continue;
                }
            }
            by_element.entry(prop.element)
                .or_insert_with(|| ElementAnimations {
                    element: prop.element, order,
                    transform_props: Vec::new(), property_props: Vec::new(),
                })
                .transform_props.push(prop.clone());
        } else {
            by_element.entry(prop.element)
                .or_insert_with(|| ElementAnimations {
                    element: prop.element, order,
                    transform_props: Vec::new(), property_props: Vec::new(),
                })
                .property_props.push(prop.clone());
        }
        order += 1;
    }
    let mut result: Vec<ElementAnimations> = by_element.into_values().collect();
    result.sort_by_key(|e| e.order);
    result
}

#[derive(Clone, Debug)]
pub struct TransformCurveDescriptor {
    pub group: String,
    pub rna_prefix: String,
    pub rotation_channels: usize,
    pub rotation_mode: String,
}
pub fn transform_curve_descriptor(target: &TargetInfo) -> TransformCurveDescriptor {
    if target.is_bone {
        TransformCurveDescriptor {
            group: target.bone_name.clone(),
            rna_prefix: format!("pose.bones[\"{}\"].", escape_rna(&target.bone_name)),
            rotation_channels: 4,
            rotation_mode: "QUATERNION".into(),
        }
    } else {
        let (channels, mode) = match target.rotation_mode.as_str() {
            "QUATERNION" => (4, "QUATERNION"),
            "AXIS_ANGLE" => (4, "AXIS_ANGLE"),
            _ => (3, "XYZ"),
        };
        TransformCurveDescriptor {
            group: target.name.clone(),
            rna_prefix: String::new(),
            rotation_channels: channels,
            rotation_mode: mode.into(),
        }
    }
}
pub fn transform_curve_data<P: AnimProvider>(
    provider: &mut P,
    element: &ElementAnimations,
    target: &TargetInfo,
    layer: u64,
    params: &FbxImportParams,
) -> Vec<PropertyCurve> {
    let descriptor = transform_curve_descriptor(target);
    // Union of key times over all nine input curves; cubic keys are
    // forced linear upstream.
    let mut times: Vec<f64> = Vec::new();
    for prop in &element.transform_props {
        for curve in prop.curves.iter().flatten() {
            times.extend(curve.keys.iter().map(|k| k.time));
        }
    }
    times.sort_by(|a, b| a.total_cmp(b));
    times.dedup();
    if !check_key_count(provider, times.len()) {
        return Vec::new();
    }
    let mut location: [Vec<CurveSample>; 3] = Default::default();
    let mut rotation: Vec<Vec<CurveSample>> =
        vec![Vec::new(); descriptor.rotation_channels];
    let mut scale: [Vec<CurveSample>; 3] = Default::default();
    let mut prev_quat: Option<[f64; 4]> = None;
    for &time in &times {
        let mut matrix = provider.evaluate_transform(element.element, layer, time);
        if target.data_type == "camera" || target.data_type == "light" {
            // Camera/light correction precedes bone-parent offset.
            let correction = [
                [1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0],
                [0.0, -1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0],
            ];
            matrix = mat4_mul(&matrix, &correction);
        }
        if target.is_bone {
            let world_to_arm = if target.bone_depth <= 1 {
                MAT4_IDENTITY
            } else {
                target.armature_pose_matrix
            };
            matrix = mat4_mul(&world_to_arm, &matrix);
            matrix = mat4_mul(&target.bone_local_bind_inverse, &matrix);
        } else if let Some(offset) = &target.bone_parent_offset {
            matrix = mat4_mul(offset, &matrix);
        } else if target.parent_bone_length != 0.0 {
            matrix[3][1] -= target.parent_bone_length;
        }
        if !target.is_bone && params.bake_space_transform {
            matrix = mat4_mul(&params.axis_adjust_matrix, &matrix);
        }
        let (loc, mut quat, scl) = decompose(&matrix);
        if let Some(prev) = prev_quat {
            let dot: f64 = quat.iter().zip(prev.iter()).map(|(a, b)| a * b).sum();
            if dot < 0.0 {
                quat = quat.map(|v| -v); // Shortest path.
            }
        }
        prev_quat = Some(quat);
        for axis in 0..3 {
            location[axis].push(CurveSample { time_sec: time, value: loc[axis] });
            scale[axis].push(CurveSample { time_sec: time, value: scl[axis] });
        }
        let rotation_values: Vec<f64> = match descriptor.rotation_mode.as_str() {
            "QUATERNION" => quat.to_vec(),
            "AXIS_ANGLE" => quat_to_axis_angle(quat).to_vec(),
            _ => quat_to_euler_xyz(quat).to_vec(),
        };
        for (channel, value) in rotation_values.into_iter().enumerate() {
            rotation[channel].push(CurveSample { time_sec: time, value });
        }
    }
    let mut out: Vec<PropertyCurve> = Vec::new();
    let prefix = &descriptor.rna_prefix;
    for (axis, samples) in location.into_iter().enumerate() {
        out.push(PropertyCurve {
            rna_path: format!("{prefix}location"),
            array_index: axis as i32, samples,
            interpolation: Interpolation::Linear, group: descriptor.group.clone(),
        });
    }
    let rotation_path = match descriptor.rotation_mode.as_str() {
        "QUATERNION" => "rotation_quaternion",
        "AXIS_ANGLE" => "rotation_axis_angle",
        _ => "rotation_euler",
    };
    for (channel, samples) in rotation.into_iter().enumerate() {
        out.push(PropertyCurve {
            rna_path: format!("{prefix}{rotation_path}"),
            array_index: channel as i32, samples,
            interpolation: Interpolation::Linear, group: descriptor.group.clone(),
        });
    }
    for (axis, samples) in scale.into_iter().enumerate() {
        out.push(PropertyCurve {
            rna_path: format!("{prefix}scale"),
            array_index: axis as i32, samples,
            interpolation: Interpolation::Linear, group: descriptor.group.clone(),
        });
    }
    out
}
fn expand_shape_key_range(block: &mut (f32, f32), min: f32, max: f32) {
    if min < block.0 {
        block.0 = (-10.0f32).max((2.0 * min).floor());
    }
    if max > block.1 {
        block.1 = 10.0f32.min((2.0 * max).ceil());
    }
}
fn create_property_curves<P: AnimProvider>(
    provider: &mut P,
    action: u64,
    slot: u64,
    curves: &[PropertyCurve],
    params: &FbxImportParams,
    shape_blocks: &[(u64, usize)],
    mapping: &mut Mapping,
) {
    for curve in curves {
        if !check_key_count(provider, curve.samples.len()) { continue; }
        let samples: Vec<(f32, f32)> = curve.samples.iter().map(|s| {
            ((s.time_sec * params.fps + params.anim_offset) as f32, s.value as f32)
        }).collect();
        provider.create_fcurve(
            action, slot, &curve.group, &curve.rna_path,
            curve.array_index, &samples, curve.interpolation);
    }
    for block in shape_blocks {
        let range = mapping.shape_slider_ranges.entry(*block).or_insert((0.0, 1.0));
        for curve in curves {
            if curve.rna_path.contains("key_blocks") {
                let min = curve.samples.iter().map(|s| s.value as f32)
                    .fold(f32::INFINITY, f32::min);
                let max = curve.samples.iter().map(|s| s.value as f32)
                    .fold(f32::NEG_INFINITY, f32::max);
                if min.is_finite() && max.is_finite() {
                    expand_shape_key_range(range, min, max);
                }
            }
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct AnimLayer {
    pub id: u64,
    pub name: String,
    pub props: Vec<AnimProp>,
}
#[derive(Clone, Debug, Default)]
pub struct AnimStack {
    pub name: String,
    pub layers: Vec<AnimLayer>,
    pub time_begin: f64,
    pub time_end: f64,
    pub has_time_range: bool,
}
fn set_action_frame_range<P: AnimProvider>(
    provider: &mut P,
    action: u64,
    stack: &AnimStack,
    key_time_range: Option<(f64, f64)>,
    params: &FbxImportParams,
) {
    if !stack.has_time_range || stack.time_end <= stack.time_begin {
        return;
    }
    if let Some((key_begin, key_end)) = key_time_range {
        if stack.time_end < key_begin || stack.time_begin > key_end {
            return; // Non-overlapping.
        }
        if (stack.time_begin - key_begin).abs() <= 0.001
            && (stack.time_end - key_end).abs() <= 0.001
        {
            return; // Matches keys.
        }
    }
    provider.set_manual_frame_range(
        action,
        (stack.time_begin * params.fps + params.anim_offset) as f32,
        (stack.time_end * params.fps + params.anim_offset) as f32);
}
/// Each stack/layer becomes an independent action; layer mixing is
/// ignored, matching the Python importer.
pub fn import_animations<P: AnimProvider>(
    provider: &mut P,
    stacks: &[AnimStack],
    mapping: &mut Mapping,
    params: &FbxImportParams,
) {
    for stack in stacks {
        for layer in &stack.layers {
            let elements = gather_animated_properties(&layer.props, mapping);
            if elements.is_empty() { continue; }
            let action_name = if stack.layers.len() != 1 && layer.name != stack.name {
                format!("{}|{}", stack.name, layer.name)
            } else {
                stack.name.clone()
            };
            let action = provider.create_action(&action_name);
            let mut key_range: Option<(f64, f64)> = None;
            for element in &elements {
                let Some(target) = mapping.targets.get(&element.element).cloned() else {
                    continue;
                };
                let (id, id_type, id_name) = if target.is_bone {
                    match target.armature {
                        Some(armature) => (armature, "object".to_string(), target.bone_name.clone()),
                        None => continue,
                    }
                } else if let Some(material) = target.material {
                    (material, "material".to_string(), target.material_name.clone())
                } else if let Some((key_id, _, _)) = target.shape_key {
                    (key_id, "key".to_string(), target.name.clone())
                } else if let Some(data) = target.data {
                    (data, target.data_type.clone(), target.data_name.clone())
                } else if let Some(object) = target.object {
                    (object, "object".to_string(), target.name.clone())
                } else {
                    continue;
                };
                let slot = provider.ensure_slot(action, &id_type, &id_name);
                provider.assign_action_if_unassigned(id, action, slot);
                if !element.transform_props.is_empty() {
                    let curves = transform_curve_data(
                        provider, element, &target, layer.id, params);
                    for curve in &curves {
                        for sample in &curve.samples {
                            key_range = Some(match key_range {
                                None => (sample.time_sec, sample.time_sec),
                                Some((begin, end)) => {
                                    (begin.min(sample.time_sec), end.max(sample.time_sec))
                                }
                            });
                        }
                    }
                    create_property_curves(
                        provider, action, slot, &curves, params, &[], mapping);
                }
                if !element.property_props.is_empty() {
                    let props: Vec<&AnimProp> = element.property_props.iter().collect();
                    let mut shape_blocks: Vec<(u64, usize)> = Vec::new();
                    let curves = property_curves_for_element(
                        &props, &target, params, &mut shape_blocks);
                    create_property_curves(
                        provider, action, slot, &curves, params, &shape_blocks, mapping);
                }
            }
            set_action_frame_range(provider, action, stack, key_range, params);
        }
    }
}
