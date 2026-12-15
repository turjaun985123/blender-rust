//! FBX exporter/importer utilities: constants, units, matrices, element
//! and property generators, templates, animation curve wrapper, object
//! wrapper over plain data descriptions.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::{HashMap, HashSet};
use std::time::Instant;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/fbx_utils.py";
pub const ORIGINAL_LINES: u32 = 1941;
pub const STATUS: &str = "written-partial: bpy Object/Bone/depsgraph/attribute access and numpy arrays replaced by plain data structs and Vec<f64> rows; global UUID registry is an explicit UuidRegistry; ObjectWrapper cache is caller-managed";

pub const FBX_VERSION: u32 = 7400;
pub const FBX_HEADER_VERSION: i32 = 1003;
pub const FBX_SCENEINFO_VERSION: i32 = 100;
pub const FBX_TEMPLATES_VERSION: i32 = 100;
pub const FBX_MODELS_VERSION: i32 = 232;
pub const FBX_GEOMETRY_VERSION: i32 = 124;
pub const FBX_GEOMETRY_NORMAL_VERSION: i32 = 101;
pub const FBX_GEOMETRY_BINORMAL_VERSION: i32 = 101;
pub const FBX_GEOMETRY_TANGENT_VERSION: i32 = 101;
pub const FBX_GEOMETRY_SMOOTHING_VERSION: i32 = 102;
pub const FBX_GEOMETRY_CREASE_VERSION: i32 = 101;
pub const FBX_GEOMETRY_VCOLOR_VERSION: i32 = 101;
pub const FBX_GEOMETRY_UV_VERSION: i32 = 101;
pub const FBX_GEOMETRY_MATERIAL_VERSION: i32 = 101;
pub const FBX_GEOMETRY_LAYER_VERSION: i32 = 100;
pub const FBX_GEOMETRY_SHAPE_VERSION: i32 = 100;
pub const FBX_DEFORMER_SHAPE_VERSION: i32 = 100;
pub const FBX_DEFORMER_SHAPECHANNEL_VERSION: i32 = 100;
pub const FBX_POSE_BIND_VERSION: i32 = 100;
pub const FBX_DEFORMER_SKIN_VERSION: i32 = 101;
pub const FBX_DEFORMER_CLUSTER_VERSION: i32 = 100;
pub const FBX_MATERIAL_VERSION: i32 = 102;
pub const FBX_TEXTURE_VERSION: i32 = 202;
pub const FBX_ANIM_KEY_VERSION: i32 = 4008;
pub const FBX_NAME_CLASS_SEP: &[u8] = b"\x00\x01";
pub const FBX_ANIM_PROPSGROUP_NAME: &str = "d";
pub const FBX_KTIME_V7: i64 = 46186158000;
pub const FBX_KTIME_V8: i64 = 141120000;
pub const FBX_TIMECODE_DEFINITION_TO_KTIME_PER_SECOND: &[(i32, i64)] =
    &[(0, FBX_KTIME_V8), (127, FBX_KTIME_V7)];
pub const FBX_KTIME: i64 = if FBX_VERSION >= 8000 { FBX_KTIME_V8 } else { FBX_KTIME_V7 };

pub type Mat4 = [[f64; 4]; 4];
pub const MAT_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mat_rotation_x(ang: f64) -> Mat4 {
    let (c, s) = (ang.cos(), ang.sin());
    [[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat_rotation_y(ang: f64) -> Mat4 {
    let (c, s) = (ang.cos(), ang.sin());
    [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat_rotation_z(ang: f64) -> Mat4 {
    let (c, s) = (ang.cos(), ang.sin());
    [[c, -s, 0.0, 0.0], [s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
/// Blender light -Z to FBX -Y.
pub fn mat_convert_light() -> Mat4 { mat_rotation_x(std::f64::consts::PI / 2.0) }
/// Blender camera -Z to FBX +X.
pub fn mat_convert_camera() -> Mat4 { mat_rotation_y(std::f64::consts::PI / 2.0) }
pub const MAT_CONVERT_BONE: Mat4 = MAT_IDENTITY;

pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}
pub fn mat_transposed(m: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = m[j][i];
        }
    }
    out
}
pub fn mat_translation(x: f64, y: f64, z: f64) -> Mat4 {
    let mut m = MAT_IDENTITY;
    m[0][3] = x; m[1][3] = y; m[2][3] = z;
    m
}
pub fn mat_scale(s: f64) -> Mat4 {
    [[s, 0.0, 0.0, 0.0], [0.0, s, 0.0, 0.0], [0.0, 0.0, s, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
/// General 4x4 inverse via Gauss-Jordan; identity if singular (inverted_safe).
pub fn mat_inverted_safe(m: &Mat4) -> Mat4 {
    let mut a = [[0.0; 8]; 4];
    for i in 0..4 {
        a[i][..4].copy_from_slice(&m[i]);
        a[i][4 + i] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&x, &y| a[x][col].abs().partial_cmp(&a[y][col].abs()).unwrap());
        let pivot = match pivot {
            Some(p) if a[p][col].abs() > 1e-12 => p,
            _ => return MAT_IDENTITY,
        };
        a.swap(col, pivot);
        let d = a[col][col];
        for j in 0..8 { a[col][j] /= d; }
        for row in 0..4 {
            if row != col {
                let f = a[row][col];
                for j in 0..8 {
                    let v = a[col][j] * f;
                    a[row][j] -= v;
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        out[i].copy_from_slice(&a[i][4..]);
    }
    out
}
pub fn mat_median_scale(m: &Mat4) -> f64 {
    let mut scales: Vec<f64> = (0..3).map(|col| {
        (m[0][col] * m[0][col] + m[1][col] * m[1][col] + m[2][col] * m[2][col]).sqrt()
    }).collect();
    scales.sort_by(|a, b| a.partial_cmp(b).unwrap());
    scales[1]
}
/// Decompose into (location, rotation matrix, scale) — no shear handling,
/// matching the common FBX transform case.
pub fn mat_decompose(m: &Mat4) -> ([f64; 3], Mat4, [f64; 3]) {
    let loc = [m[0][3], m[1][3], m[2][3]];
    let mut scale = [0.0; 3];
    let mut rot = MAT_IDENTITY;
    for col in 0..3 {
        scale[col] = (m[0][col].powi(2) + m[1][col].powi(2) + m[2][col].powi(2)).sqrt();
        if scale[col] != 0.0 {
            for row in 0..3 {
                rot[row][col] = m[row][col] / scale[col];
            }
        }
    }
    (loc, rot, scale)
}
/// Rotation matrix to XYZ euler (degrees are applied by callers).
pub fn mat_to_euler_xyz(m: &Mat4) -> [f64; 3] {
    let sy = (-m[2][0]).clamp(-1.0, 1.0);
    let y = sy.asin();
    if y.cos().abs() > 1e-6 {
        [m[2][1].atan2(m[2][2]), y, m[1][0].atan2(m[0][0])]
    } else {
        [(-m[1][2]).atan2(m[1][1]), y, 0.0]
    }
}

pub const BLENDER_OTHER_OBJECT_TYPES: &[&str] = &["CURVE", "SURFACE", "FONT", "META"];
pub const BLENDER_OBJECT_TYPES_MESHLIKE: &[&str] = &["MESH", "CURVE", "SURFACE", "FONT", "META"];
/// bpy ShapeKey slider hard limits (RNA values).
pub const SHAPE_KEY_SLIDER_HARD_MIN: f64 = -10.0;
pub const SHAPE_KEY_SLIDER_HARD_MAX: f64 = 10.0;

pub const FBX_LIGHT_TYPES: &[(&str, i32)] = &[
    ("POINT", 0), ("SUN", 1), ("SPOT", 2), ("HEMI", 1), ("AREA", 3),
];
pub const FBX_LIGHT_DECAY_TYPES: &[(&str, i32)] = &[
    ("CONSTANT", 0), ("INVERSE_LINEAR", 1), ("INVERSE_SQUARE", 2),
    ("INVERSE_COEFFICIENTS", 2), ("CUSTOM_CURVE", 2), ("LINEAR_QUADRATIC_WEIGHTED", 2),
];
pub fn lookup_i32(table: &[(&str, i32)], key: &str) -> Option<i32> {
    table.iter().find(|(n, _)| *n == key).map(|(_, v)| *v)
}

/// (up, forward) -> ((up axis, sign), (front axis, sign), (coord axis, sign))
pub const RIGHT_HAND_AXES: &[((&str, &str), ((i32, i32), (i32, i32), (i32, i32)))] = &[
    (("X", "-Y"), ((0, 1), (1, 1), (2, 1))),
    (("X", "Y"), ((0, 1), (1, -1), (2, -1))),
    (("X", "-Z"), ((0, 1), (2, 1), (1, -1))),
    (("X", "Z"), ((0, 1), (2, -1), (1, 1))),
    (("-X", "-Y"), ((0, -1), (1, 1), (2, -1))),
    (("-X", "Y"), ((0, -1), (1, -1), (2, 1))),
    (("-X", "-Z"), ((0, -1), (2, 1), (1, 1))),
    (("-X", "Z"), ((0, -1), (2, -1), (1, -1))),
    (("Y", "-X"), ((1, 1), (0, 1), (2, -1))),
    (("Y", "X"), ((1, 1), (0, -1), (2, 1))),
    (("Y", "-Z"), ((1, 1), (2, 1), (0, 1))),
    (("Y", "Z"), ((1, 1), (2, -1), (0, -1))),
    (("-Y", "-X"), ((1, -1), (0, 1), (2, 1))),
    (("-Y", "X"), ((1, -1), (0, -1), (2, -1))),
    (("-Y", "-Z"), ((1, -1), (2, 1), (0, -1))),
    (("-Y", "Z"), ((1, -1), (2, -1), (0, 1))),
    (("Z", "-X"), ((2, 1), (0, 1), (1, 1))),
    (("Z", "X"), ((2, 1), (0, -1), (1, -1))),
    (("Z", "-Y"), ((2, 1), (1, 1), (0, -1))),
    (("Z", "Y"), ((2, 1), (1, -1), (0, 1))),
    (("-Z", "-X"), ((2, -1), (0, 1), (1, -1))),
    (("-Z", "X"), ((2, -1), (0, -1), (1, 1))),
    (("-Z", "-Y"), ((2, -1), (1, 1), (0, 1))),
    (("-Z", "Y"), ((2, -1), (1, -1), (0, -1))),
];
pub fn right_hand_axes(up: &str, forward: &str) -> Option<((i32, i32), (i32, i32), (i32, i32))> {
    RIGHT_HAND_AXES.iter().find(|(k, _)| *k == (up, forward)).map(|(_, v)| *v)
}

/// (fps, FBX time mode) in upstream preference order.
pub const FBX_FRAMERATES: &[(f64, i32)] = &[
    (-1.0, 14), (120.0, 1), (100.0, 2), (60.0, 3), (50.0, 4), (48.0, 5),
    (30.0, 6), (30.0, 7), (30.0 / 1.001, 9), (30.0 / 1.001, 8),
    (25.0, 10), (24.0, 11), (24.0 / 1.001, 13), (96.0, 15), (72.0, 16),
    (60.0 / 1.001, 17), (120.0 / 1.001, 18),
];

pub const DO_PERFMON: bool = false;
pub struct PerfMon {
    level: i32,
    ref_time: Vec<Option<Instant>>,
    enabled: bool,
}
impl PerfMon {
    pub fn new() -> Self { Self { level: -1, ref_time: Vec::new(), enabled: DO_PERFMON } }
    pub fn enabled(enabled: bool) -> Self { Self { level: -1, ref_time: Vec::new(), enabled } }
    pub fn level_up(&mut self, message: &str) {
        if !self.enabled { return; }
        self.level += 1;
        self.ref_time.push(None);
        if !message.is_empty() {
            println!("{}{}", "\t".repeat(self.level as usize), message);
        }
    }
    pub fn level_down(&mut self, message: &str) {
        if !self.enabled || self.ref_time.is_empty() { return; }
        let elapsed = self.ref_time[self.level as usize]
            .map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
        println!("{}\tDone ({elapsed:.6} sec)\n", "\t".repeat(self.level as usize));
        if !message.is_empty() {
            println!("{}{}", "\t".repeat(self.level as usize), message);
        }
        self.ref_time.remove(self.level as usize);
        self.level -= 1;
    }
    pub fn step(&mut self, message: &str) {
        if !self.enabled { return; }
        if let Some(t) = self.ref_time[self.level as usize] {
            println!("{}\tDone ({:.6} sec)\n", "\t".repeat(self.level as usize),
                     t.elapsed().as_secs_f64());
        }
        self.ref_time[self.level as usize] = Some(Instant::now());
        println!("{}{}", "\t".repeat(self.level as usize), message);
    }
}
impl Default for PerfMon { fn default() -> Self { Self::new() } }

pub fn units_blender_to_fbx_factor(unit_system: &str, scale_length: f64) -> f64 {
    if unit_system == "NONE" { 100.0 } else { 100.0 * scale_length }
}
pub fn units_table() -> Vec<(&'static str, f64)> {
    vec![
        ("meter", 1.0), ("kilometer", 0.001), ("millimeter", 1000.0),
        ("foot", 1.0 / 0.3048), ("inch", 1.0 / 0.0254),
        ("turn", 1.0), ("degree", 360.0), ("radian", std::f64::consts::PI * 2.0),
        ("second", 1.0), ("ktime", FBX_KTIME as f64),
    ]
}
pub fn units_convertor(u_from: &str, u_to: &str) -> impl Fn(f64) -> f64 {
    let table = units_table();
    let get = |u: &str| table.iter().find(|(n, _)| *n == u).map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("unknown unit {u}"));
    let conv = get(u_to) / get(u_from);
    move |v| v * conv
}
pub fn units_convertor_iter<'a>(u_from: &str, u_to: &str, it: impl Iterator<Item = f64> + 'a)
    -> impl Iterator<Item = f64> + 'a
{
    let conv = units_convertor(u_from, u_to);
    it.map(move |v| conv(v))
}

/// Column-major flattening (FBX order) of a row-major matrix.
pub fn matrix4_to_array(mat: &Mat4) -> [f64; 16] {
    let t = mat_transposed(mat);
    let mut out = [0.0; 16];
    for i in 0..4 {
        out[i * 4..i * 4 + 4].copy_from_slice(&t[i]);
    }
    out
}
pub fn array_to_matrix4(arr: &[f64; 16]) -> Mat4 {
    let mut m = [[0.0; 4]; 4];
    for i in 0..4 {
        m[i].copy_from_slice(&arr[i * 4..i * 4 + 4]);
    }
    mat_transposed(&m)
}

pub fn similar_values(v1: f64, v2: f64, e: f64) -> bool {
    if v1 == v2 { return true; }
    (v1 - v2).abs() / v1.abs().max(v2.abs()) <= e
}
pub fn similar_values_iter(v1: &[f64], v2: &[f64], e: f64) -> bool {
    if v1 == v2 { return true; }
    v1.iter().zip(v2).all(|(a, b)| a == b || (a - b).abs() / a.abs().max(b.abs()) <= e)
}

/// Shape-key difference excluding near-identical vertices.
/// Inputs are flat xyz arrays; returns (diff cos, diff nors, indices).
pub fn shape_difference_exclude_similar(
    sv_cos: &[f64], sv_nors: &[f64], ref_cos: &[f64], ref_nors: &[f64], e: f64,
) -> (Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<i32>) {
    assert_eq!(sv_cos.len(), ref_cos.len());
    assert_eq!(sv_cos.len(), sv_nors.len());
    assert_eq!(sv_cos.len(), ref_nors.len());
    if sv_cos == ref_cos {
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let is_close = |a: f64, b: f64, atol: f64| (a - b).abs() <= atol + e * b.abs();
    let (mut diff_cos, mut diff_nors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for v in 0..sv_cos.len() / 3 {
        let similar = (0..3).all(|c| {
            is_close(sv_cos[v * 3 + c], ref_cos[v * 3 + c], 0.0)
                && is_close(sv_nors[v * 3 + c], ref_nors[v * 3 + c], 1e-4)
        });
        if !similar {
            diff_cos.push([sv_cos[v * 3] - ref_cos[v * 3],
                           sv_cos[v * 3 + 1] - ref_cos[v * 3 + 1],
                           sv_cos[v * 3 + 2] - ref_cos[v * 3 + 2]]);
            diff_nors.push([sv_nors[v * 3] - ref_nors[v * 3],
                            sv_nors[v * 3 + 1] - ref_nors[v * 3 + 1],
                            sv_nors[v * 3 + 2] - ref_nors[v * 3 + 2]]);
            indices.push(v as i32);
        }
    }
    (diff_cos, diff_nors, indices)
}

/// Multiply a 4x4 matrix by flat xyz vectors; optionally emit xyzw.
pub fn mat4_vec3_array_multiply(mat: Option<&Mat4>, vec3: &[f64], return_4d: bool) -> Vec<f64> {
    let mut out = Vec::new();
    for v in vec3.chunks_exact(3) {
        let (x, y, z) = match mat {
            None => (v[0], v[1], v[2]),
            Some(m) => (
                m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2] + m[0][3],
                m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2] + m[1][3],
                m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2] + m[2][3],
            ),
        };
        out.extend_from_slice(&[x, y, z]);
        if return_4d {
            let w = match mat {
                None => 1.0,
                Some(m) => m[3][0] * v[0] + m[3][1] * v[1] + m[3][2] * v[2] + m[3][3],
            };
            out.push(w);
        }
    }
    out
}
pub fn vcos_transformed(raw_cos: &[f64], m: Option<&Mat4>) -> Vec<f64> {
    mat4_vec3_array_multiply(m, raw_cos, false)
}
pub fn nors_transformed(raw_nors: &[f64], m: Option<&Mat4>) -> Vec<f64> {
    mat4_vec3_array_multiply(m, raw_nors, false)
}

/// Reinterpret unsigned values as signed of the same width (astype view
/// signedness); values wrap modulo 2^32 like a same-size dtype view.
pub fn astype_view_signedness_u32_to_i32(arr: &[u32]) -> Vec<i32> {
    arr.iter().map(|v| *v as i32).collect()
}
pub fn astype_view_signedness_i32_to_u32(arr: &[i32]) -> Vec<u32> {
    arr.iter().map(|v| *v as u32).collect()
}

/// Unique rows (first-axis) preserving first occurrence order, with
/// optional first indices, inverse mapping and counts. -0.0 collapses to
/// 0.0, matching the original float handling.
pub struct UniqueResult {
    pub unique: Vec<Vec<f64>>,
    pub index: Vec<usize>,
    pub inverse: Vec<usize>,
    pub counts: Vec<usize>,
}
pub fn fast_first_axis_unique(rows: &[Vec<f64>]) -> UniqueResult {
    let mut seen: HashMap<Vec<u64>, usize> = HashMap::new();
    let mut result = UniqueResult { unique: Vec::new(), index: Vec::new(),
                                    inverse: Vec::new(), counts: Vec::new() };
    for (i, row) in rows.iter().enumerate() {
        let key: Vec<u64> = row.iter().map(|v| {
            if *v == 0.0 { 0.0f64.to_bits() } else { v.to_bits() }
        }).collect();
        match seen.get(&key) {
            Some(&u) => {
                result.inverse.push(u);
                result.counts[u] += 1;
            }
            None => {
                let u = result.unique.len();
                seen.insert(key, u);
                result.unique.push(row.iter().map(|v| if *v == 0.0 { 0.0 } else { *v }).collect());
                result.index.push(i);
                result.inverse.push(u);
                result.counts.push(1);
            }
        }
    }
    result
}

/// Edit-mode guard decision: objects not in EDIT pass; EDIT objects need
/// the mode-set dance (bpy), whose outcome the caller reports.
pub fn ensure_object_not_in_edit_mode(mode: &str, mode_set_succeeded: bool) -> bool {
    if mode != "EDIT" {
        return true;
    }
    mode_set_succeeded
}

/// Expand shape-key slider range to fit a value; returns
/// (new_min, new_max, fits_within_hard_limits).
pub fn expand_shape_key_range(slider_min: f64, slider_max: f64, value_to_fit: f64)
    -> (f64, f64, bool)
{
    if value_to_fit < slider_min {
        let target = if value_to_fit < 0.0 {
            value_to_fit * 2.0
        } else {
            slider_min - (slider_min - value_to_fit) * 2.0
        };
        (target.floor(), slider_max, value_to_fit >= SHAPE_KEY_SLIDER_HARD_MIN)
    } else if value_to_fit > slider_max {
        let target = if value_to_fit > 0.0 {
            value_to_fit * 2.0
        } else {
            slider_max + (value_to_fit - slider_max) * 2.0
        };
        (slider_min, target.ceil(), value_to_fit <= SHAPE_KEY_SLIDER_HARD_MAX)
    } else {
        (slider_min, slider_max, true)
    }
}

// ---------- attributes ----------
#[derive(Clone, Copy, Debug)]
pub struct AttributeDataTypeInfo {
    pub dtype: &'static str,
    pub foreach_attribute: &'static str,
    pub item_size: usize,
}
pub const ATTRIBUTE_DATA_TYPE_INFO: &[(&str, AttributeDataTypeInfo)] = &[
    ("FLOAT", AttributeDataTypeInfo { dtype: "f32", foreach_attribute: "value", item_size: 1 }),
    ("INT", AttributeDataTypeInfo { dtype: "i32", foreach_attribute: "value", item_size: 1 }),
    ("FLOAT_VECTOR", AttributeDataTypeInfo { dtype: "f32", foreach_attribute: "vector", item_size: 3 }),
    ("FLOAT_COLOR", AttributeDataTypeInfo { dtype: "f32", foreach_attribute: "color", item_size: 4 }),
    ("BYTE_COLOR", AttributeDataTypeInfo { dtype: "f32", foreach_attribute: "color", item_size: 4 }),
    ("STRING", AttributeDataTypeInfo { dtype: "", foreach_attribute: "value", item_size: 1 }),
    ("BOOLEAN", AttributeDataTypeInfo { dtype: "bool", foreach_attribute: "value", item_size: 1 }),
    ("FLOAT2", AttributeDataTypeInfo { dtype: "f32", foreach_attribute: "vector", item_size: 2 }),
    ("INT8", AttributeDataTypeInfo { dtype: "i32", foreach_attribute: "value", item_size: 1 }),
    ("INT32_2D", AttributeDataTypeInfo { dtype: "i32", foreach_attribute: "value", item_size: 2 }),
];
pub fn attribute_data_type_info(data_type: &str) -> Option<AttributeDataTypeInfo> {
    ATTRIBUTE_DATA_TYPE_INFO.iter().find(|(n, _)| *n == data_type).map(|(_, i)| *i)
}

#[derive(Clone, Debug, Default)]
pub struct Attribute {
    pub name: String,
    pub data_type: String,
    pub domain: String,
    /// Flat numeric data (foreach_get result).
    pub data: Vec<f64>,
    pub len: usize,
}
pub fn attribute_get<'a>(attributes: &'a [Attribute], name: &str, data_type: &str, domain: &str)
    -> Option<&'a Attribute>
{
    attributes.iter().find(|a| a.name == name && a.data_type == data_type && a.domain == domain)
}

#[derive(Clone, Copy, Debug)]
pub struct AttributeDescription {
    pub name: &'static str,
    pub data_type: &'static str,
    pub domain: &'static str,
    /// Required-check key: "vertices" / "edges" / "loops" / "" (never).
    pub required_when: &'static str,
}
impl AttributeDescription {
    pub fn info(&self) -> AttributeDataTypeInfo {
        attribute_data_type_info(self.data_type).expect("known data type")
    }
    pub fn is_required(&self, has_vertices: bool, has_edges: bool, has_loops: bool) -> bool {
        match self.required_when {
            "vertices" => has_vertices,
            "edges" => has_edges,
            "loops" => has_loops,
            _ => false,
        }
    }
    pub fn get<'a>(&self, attributes: &'a [Attribute],
                   has_vertices: bool, has_edges: bool, has_loops: bool)
        -> Result<Option<&'a Attribute>, String>
    {
        let attr = attribute_get(attributes, self.name, self.data_type, self.domain);
        if attr.is_none() && self.is_required(has_vertices, has_edges, has_loops) {
            return Err(format!("Required attribute '{}' with type '{}' and domain '{}' not found",
                               self.name, self.data_type, self.domain));
        }
        Ok(attr)
    }
    /// Get or create (creating may yield a different name upstream when the
    /// name is taken by another type/domain; here the exact description is
    /// created and appended).
    pub fn ensure<'a>(&self, attributes: &'a mut Vec<Attribute>) -> &'a mut Attribute {
        if let Some(pos) = attributes.iter().position(|a| {
            a.name == self.name && a.data_type == self.data_type && a.domain == self.domain
        }) {
            return &mut attributes[pos];
        }
        attributes.push(Attribute {
            name: self.name.into(), data_type: self.data_type.into(),
            domain: self.domain.into(), data: Vec::new(), len: 0,
        });
        attributes.last_mut().unwrap()
    }
    pub fn get_data(&self, attributes: &[Attribute]) -> Option<Vec<f64>> {
        attribute_get(attributes, self.name, self.data_type, self.domain).map(|a| a.data.clone())
    }
    pub fn to_data(&self, attributes: &[Attribute]) -> Vec<f64> {
        self.get_data(attributes).unwrap_or_default()
    }
}
pub const MESH_ATTRIBUTE_MATERIAL_INDEX: AttributeDescription = AttributeDescription {
    name: "material_index", data_type: "INT", domain: "FACE", required_when: "" };
pub const MESH_ATTRIBUTE_POSITION: AttributeDescription = AttributeDescription {
    name: "position", data_type: "FLOAT_VECTOR", domain: "POINT", required_when: "vertices" };
pub const MESH_ATTRIBUTE_SHARP_EDGE: AttributeDescription = AttributeDescription {
    name: "sharp_edge", data_type: "BOOLEAN", domain: "EDGE", required_when: "" };
pub const MESH_ATTRIBUTE_EDGE_VERTS: AttributeDescription = AttributeDescription {
    name: ".edge_verts", data_type: "INT32_2D", domain: "EDGE", required_when: "edges" };
pub const MESH_ATTRIBUTE_CORNER_VERT: AttributeDescription = AttributeDescription {
    name: ".corner_vert", data_type: "INT", domain: "CORNER", required_when: "loops" };
pub const MESH_ATTRIBUTE_CORNER_EDGE: AttributeDescription = AttributeDescription {
    name: ".corner_edge", data_type: "INT", domain: "CORNER", required_when: "loops" };
pub const MESH_ATTRIBUTE_SHARP_FACE: AttributeDescription = AttributeDescription {
    name: "sharp_face", data_type: "BOOLEAN", domain: "FACE", required_when: "" };

// ---------- UUIDs ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Uuid(pub i64);
#[derive(Default)]
pub struct UuidRegistry {
    keys_to_uuids: HashMap<String, Uuid>,
    uuids_to_keys: HashMap<Uuid, String>,
}
fn hash_key(key: &str) -> i64 {
    // Deterministic stand-in for Python's hash() of the key.
    let mut h: u64 = 0xcbf29ce484222325;
    for b in key.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    (h & 0x7fff_ffff_ffff_ffff) as i64
}
impl UuidRegistry {
    pub fn new() -> Self { Self::default() }
    fn key_to_uuid(&self, key: &str, int_key: Option<i64>) -> Result<Uuid, String> {
        let mut uuid = match int_key {
            Some(k) if (0..(1i64 << 63)).contains(&k) => k,
            _ => {
                let mut u = hash_key(key);
                if u < 0 { u = -u; }
                if u >= (1i64 << 62) { u /= 2; }
                u
            }
        };
        if uuid > 1_000_000_000 {
            let t = uuid % 1_000_000_000;
            if !self.uuids_to_keys.contains_key(&Uuid(t)) {
                uuid = t;
            }
        }
        if self.uuids_to_keys.contains_key(&Uuid(uuid)) {
            let inc: i64 = if uuid < (1i64 << 62) { 1 } else { -1 };
            while self.uuids_to_keys.contains_key(&Uuid(uuid)) {
                uuid += inc;
                if !(0..(1i64 << 63)).contains(&uuid) {
                    return Err(format!("Unable to generate an UUID for key {key:?}"));
                }
            }
        }
        Ok(Uuid(uuid))
    }
    pub fn get_fbx_uuid_from_key(&mut self, key: &str) -> Uuid {
        if let Some(u) = self.keys_to_uuids.get(key) {
            return *u;
        }
        let uuid = self.key_to_uuid(key, key.parse::<i64>().ok()).expect("uuid");
        self.keys_to_uuids.insert(key.to_string(), uuid);
        self.uuids_to_keys.insert(uuid, key.to_string());
        uuid
    }
    pub fn get_key_from_fbx_uuid(&self, uuid: Uuid) -> Option<&str> {
        self.uuids_to_keys.get(&uuid).map(|s| s.as_str())
    }
}

// ---------- Blender ID keys ----------
#[derive(Clone, Debug, Default)]
pub struct Bid {
    pub rna_type: String,
    pub name: String,
    pub library: Option<String>,
}
pub fn get_bid_name(bid: &Bid) -> String {
    match &bid.library {
        Some(lib) => format!("{}_L_{}", bid.name, lib),
        None => bid.name.clone(),
    }
}
pub fn get_blender_id_key(bids: &[Bid]) -> String {
    bids.iter().map(|b| format!("B{}#{}", b.rna_type, get_bid_name(b)))
        .collect::<Vec<_>>().join("|")
}
pub fn get_blender_id_name(bids: &[Bid]) -> String {
    bids.iter().map(get_bid_name).collect::<Vec<_>>().join("|")
}
pub fn get_blender_empty_key(obj: &Bid) -> String {
    format!("{}|Empty", get_blender_id_key(&[obj.clone()]))
}
pub fn get_blender_mesh_shape_key(me: &Bid) -> String {
    format!("{}|Shape", get_blender_id_key(&[me.clone()]))
}
pub fn get_blender_mesh_shape_channel_key(me: &Bid, shape: &Bid) -> (String, String) {
    (format!("{}|Shape|{}", get_blender_id_key(&[me.clone()]), get_blender_id_key(&[shape.clone()])),
     format!("{}|Geometry|{}", get_blender_id_key(&[me.clone()]), get_blender_id_key(&[shape.clone()])))
}
pub fn get_blender_bone_key(armature: &Bid, bone: &Bid) -> String {
    format!("{}|Data", get_blender_id_key(&[armature.clone(), bone.clone()]))
}
pub fn get_blender_bindpose_key(obj: &Bid, mesh: &Bid) -> String {
    format!("{}|{}|BindPose", get_blender_id_key(&[obj.clone()]), get_blender_id_key(&[mesh.clone()]))
}
pub fn get_blender_armature_skin_key(armature: &Bid, mesh: &Bid) -> String {
    format!("{}|{}|DeformerSkin", get_blender_id_key(&[armature.clone()]), get_blender_id_key(&[mesh.clone()]))
}
pub fn get_blender_bone_cluster_key(armature: &Bid, mesh: &Bid, bone: &Bid) -> String {
    format!("{}|{}|{}|SubDeformerCluster",
            get_blender_id_key(&[armature.clone()]),
            get_blender_id_key(&[mesh.clone()]),
            get_blender_id_key(&[bone.clone()]))
}
pub fn get_blender_anim_id_base(scene: &Bid, ref_id: Option<&Bid>) -> String {
    match ref_id {
        Some(r) => format!("{}|{}", get_blender_id_key(&[scene.clone()]), get_blender_id_key(&[r.clone()])),
        None => get_blender_id_key(&[scene.clone()]),
    }
}
pub fn get_blender_anim_stack_key(scene: &Bid, ref_id: Option<&Bid>) -> String {
    format!("{}|AnimStack", get_blender_anim_id_base(scene, ref_id))
}
pub fn get_blender_anim_layer_key(scene: &Bid, ref_id: Option<&Bid>) -> String {
    format!("{}|AnimLayer", get_blender_anim_id_base(scene, ref_id))
}
pub fn get_blender_anim_curve_node_key(scene: &Bid, ref_id: Option<&Bid>, obj_key: &str, fbx_prop_name: &str) -> String {
    format!("{}|{}|{}|AnimCurveNode", get_blender_anim_id_base(scene, ref_id), obj_key, fbx_prop_name)
}
pub fn get_blender_anim_curve_key(scene: &Bid, ref_id: Option<&Bid>, obj_key: &str,
                                  fbx_prop_name: &str, fbx_prop_item_name: &str) -> String {
    format!("{}|{}|{}|{}|AnimCurve", get_blender_anim_id_base(scene, ref_id),
            obj_key, fbx_prop_name, fbx_prop_item_name)
}
pub fn get_blender_nodetexture_key(ma: &Bid, socket_names: &[&str]) -> String {
    let mut parts = vec![get_blender_id_key(&[ma.clone()])];
    parts.extend(socket_names.iter().map(|s| s.to_string()));
    parts.join("|")
}
pub fn fbx_name_class(name: &[u8], cls: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    out.extend_from_slice(FBX_NAME_CLASS_SEP);
    out.extend_from_slice(cls);
    out
}

// ---------- FBX element (local copy of encode_bin API) ----------
#[derive(Clone, Debug, Default)]
pub struct FbxElem {
    pub id: Vec<u8>,
    pub props: Vec<Vec<u8>>,
    pub props_type: Vec<u8>,
    pub elems: Vec<FbxElem>,
}
impl FbxElem {
    pub fn new(id: &[u8]) -> Self {
        assert!(id.len() < 256);
        Self { id: id.to_vec(), ..Default::default() }
    }
    fn push(&mut self, t: u8, data: Vec<u8>) {
        self.props_type.push(t);
        self.props.push(data);
    }
    pub fn add_bool(&mut self, v: bool) { self.push(b'B', vec![v as u8]); }
    pub fn add_char(&mut self, v: u8) { self.push(b'C', vec![v]); }
    pub fn add_int8(&mut self, v: i8) { self.push(b'Z', v.to_le_bytes().to_vec()); }
    pub fn add_int16(&mut self, v: i16) { self.push(b'Y', v.to_le_bytes().to_vec()); }
    pub fn add_int32(&mut self, v: i32) { self.push(b'I', v.to_le_bytes().to_vec()); }
    pub fn add_int64(&mut self, v: i64) { self.push(b'L', v.to_le_bytes().to_vec()); }
    pub fn add_float32(&mut self, v: f32) { self.push(b'F', v.to_le_bytes().to_vec()); }
    pub fn add_float64(&mut self, v: f64) { self.push(b'D', v.to_le_bytes().to_vec()); }
    pub fn add_bytes(&mut self, v: &[u8]) {
        let mut d = (v.len() as u32).to_le_bytes().to_vec();
        d.extend_from_slice(v);
        self.push(b'R', d);
    }
    pub fn add_string(&mut self, v: &[u8]) {
        let mut d = (v.len() as u32).to_le_bytes().to_vec();
        d.extend_from_slice(v);
        self.push(b'S', d);
    }
    pub fn add_string_unicode(&mut self, v: &str) { self.add_string(v.as_bytes()); }
    fn add_array(&mut self, t: u8, bytes: &[u8], length: usize) {
        // Uncompressed encoding (encode_bin compresses above 128 bytes;
        // both encodings are valid FBX).
        let mut d = Vec::new();
        d.extend_from_slice(&(length as u32).to_le_bytes());
        d.extend_from_slice(&0u32.to_le_bytes());
        d.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        d.extend_from_slice(bytes);
        self.push(t, d);
    }
    pub fn add_int32_array(&mut self, v: &[i32]) {
        self.add_array(b'i', &v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(), v.len());
    }
    pub fn add_int64_array(&mut self, v: &[i64]) {
        self.add_array(b'l', &v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(), v.len());
    }
    pub fn add_float32_array(&mut self, v: &[f32]) {
        self.add_array(b'f', &v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(), v.len());
    }
    pub fn add_float64_array(&mut self, v: &[f64]) {
        self.add_array(b'd', &v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>(), v.len());
    }
    pub fn add_bool_array(&mut self, v: &[bool]) {
        self.add_array(b'b', &v.iter().map(|x| *x as u8).collect::<Vec<_>>(), v.len());
    }
    pub fn add_byte_array(&mut self, v: &[u8]) { self.add_array(b'c', v, v.len()); }
}

/// Create a child element; returns its index in `parent.elems`.
/// (Original returns the element; indices keep ownership simple here.)
pub fn elem_empty(parent: &mut FbxElem, name: &[u8]) -> usize {
    parent.elems.push(FbxElem::new(name));
    parent.elems.len() - 1
}
macro_rules! elem_data_single {
    ($name:ident, $ty:ty, $method:ident) => {
        pub fn $name(parent: &mut FbxElem, name: &[u8], value: $ty) -> usize {
            let i = elem_empty(parent, name);
            parent.elems[i].$method(value);
            i
        }
    };
}
elem_data_single!(elem_data_single_bool, bool, add_bool);
elem_data_single!(elem_data_single_char, u8, add_char);
elem_data_single!(elem_data_single_int8, i8, add_int8);
elem_data_single!(elem_data_single_int16, i16, add_int16);
elem_data_single!(elem_data_single_int32, i32, add_int32);
elem_data_single!(elem_data_single_int64, i64, add_int64);
elem_data_single!(elem_data_single_float32, f32, add_float32);
elem_data_single!(elem_data_single_float64, f64, add_float64);
pub fn elem_data_single_bytes(parent: &mut FbxElem, name: &[u8], value: &[u8]) -> usize {
    let i = elem_empty(parent, name);
    parent.elems[i].add_bytes(value);
    i
}
pub fn elem_data_single_string(parent: &mut FbxElem, name: &[u8], value: &[u8]) -> usize {
    let i = elem_empty(parent, name);
    parent.elems[i].add_string(value);
    i
}
pub fn elem_data_single_string_unicode(parent: &mut FbxElem, name: &[u8], value: &str) -> usize {
    let i = elem_empty(parent, name);
    parent.elems[i].add_string_unicode(value);
    i
}
macro_rules! elem_data_array {
    ($name:ident, $ty:ty, $method:ident) => {
        pub fn $name(parent: &mut FbxElem, name: &[u8], value: &[$ty]) -> usize {
            let i = elem_empty(parent, name);
            parent.elems[i].$method(value);
            i
        }
    };
}
elem_data_array!(elem_data_single_bool_array, bool, add_bool_array);
elem_data_array!(elem_data_single_int32_array, i32, add_int32_array);
elem_data_array!(elem_data_single_int64_array, i64, add_int64_array);
elem_data_array!(elem_data_single_float32_array, f32, add_float32_array);
elem_data_array!(elem_data_single_float64_array, f64, add_float64_array);
elem_data_array!(elem_data_single_byte_array, u8, add_byte_array);
pub fn elem_data_vec_float64(parent: &mut FbxElem, name: &[u8], value: &[f64]) -> usize {
    let i = elem_empty(parent, name);
    for v in value {
        parent.elems[i].add_float64(*v);
    }
    i
}

// ---------- Properties70 ----------
pub fn elem_properties(parent: &mut FbxElem) -> usize {
    elem_empty(parent, b"Properties70")
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropValue {
    Bool(bool), Int(i64), Float(f64), Vec3([f64; 3]), Str(String), None,
}
/// (type name, label, value kind) — value kind names the add_* method(s).
pub struct PropDef {
    pub ptype: &'static [u8],
    pub label: &'static [u8],
    pub kind: &'static str, // add_int32/add_int64/add_float64/add_string_unicode/none/vec3
}
pub const FBX_PROPERTIES_DEFINITIONS: &[(&str, PropDef)] = &[
    ("p_bool", PropDef { ptype: b"bool", label: b"", kind: "add_int32" }),
    ("p_integer", PropDef { ptype: b"int", label: b"Integer", kind: "add_int32" }),
    ("p_ulonglong", PropDef { ptype: b"ULongLong", label: b"", kind: "add_int64" }),
    ("p_double", PropDef { ptype: b"double", label: b"Number", kind: "add_float64" }),
    ("p_number", PropDef { ptype: b"Number", label: b"", kind: "add_float64" }),
    ("p_enum", PropDef { ptype: b"enum", label: b"", kind: "add_int32" }),
    ("p_vector_3d", PropDef { ptype: b"Vector3D", label: b"Vector", kind: "vec3" }),
    ("p_vector", PropDef { ptype: b"Vector", label: b"", kind: "vec3" }),
    ("p_color_rgb", PropDef { ptype: b"ColorRGB", label: b"Color", kind: "vec3" }),
    ("p_color", PropDef { ptype: b"Color", label: b"", kind: "vec3" }),
    ("p_string", PropDef { ptype: b"KString", label: b"", kind: "add_string_unicode" }),
    ("p_string_url", PropDef { ptype: b"KString", label: b"Url", kind: "add_string_unicode" }),
    ("p_timestamp", PropDef { ptype: b"KTime", label: b"Time", kind: "add_int64" }),
    ("p_datetime", PropDef { ptype: b"DateTime", label: b"", kind: "add_string_unicode" }),
    ("p_object", PropDef { ptype: b"object", label: b"", kind: "none" }),
    ("p_compound", PropDef { ptype: b"Compound", label: b"", kind: "none" }),
    ("p_lcl_translation", PropDef { ptype: b"Lcl Translation", label: b"", kind: "vec3" }),
    ("p_lcl_rotation", PropDef { ptype: b"Lcl Rotation", label: b"", kind: "vec3" }),
    ("p_lcl_scaling", PropDef { ptype: b"Lcl Scaling", label: b"", kind: "vec3" }),
    ("p_visibility", PropDef { ptype: b"Visibility", label: b"", kind: "add_float64" }),
    ("p_visibility_inheritance", PropDef { ptype: b"Visibility Inheritance", label: b"", kind: "add_int32" }),
    ("p_roll", PropDef { ptype: b"Roll", label: b"", kind: "add_float64" }),
    ("p_opticalcenterx", PropDef { ptype: b"OpticalCenterX", label: b"", kind: "add_float64" }),
    ("p_opticalcentery", PropDef { ptype: b"OpticalCenterY", label: b"", kind: "add_float64" }),
    ("p_fov", PropDef { ptype: b"FieldOfView", label: b"", kind: "add_float64" }),
    ("p_fov_x", PropDef { ptype: b"FieldOfViewX", label: b"", kind: "add_float64" }),
    ("p_fov_y", PropDef { ptype: b"FieldOfViewY", label: b"", kind: "add_float64" }),
];
pub fn prop_def(ptype_name: &str) -> &'static PropDef {
    FBX_PROPERTIES_DEFINITIONS.iter().find(|(n, _)| *n == ptype_name)
        .map(|(_, d)| d).unwrap_or_else(|| panic!("unknown ptype {ptype_name}"))
}
pub fn elem_props_flags(animatable: bool, animated: bool, custom: bool) -> &'static [u8] {
    if animatable {
        if animated {
            if custom { b"A+U" } else { b"A+" }
        } else if custom {
            b"A+U"
        } else {
            b"A"
        }
    } else if custom {
        b"A+U"
    } else {
        b""
    }
}
fn add_prop_value(elem: &mut FbxElem, def: &PropDef, value: &PropValue) {
    match def.kind {
        "add_int32" => elem.add_int32(match value {
            PropValue::Bool(b) => *b as i32,
            PropValue::Int(v) => *v as i32,
            PropValue::Float(v) => *v as i32,
            _ => 0,
        }),
        "add_int64" => elem.add_int64(match value {
            PropValue::Int(v) => *v,
            PropValue::Bool(b) => *b as i64,
            _ => 0,
        }),
        "add_float64" => elem.add_float64(match value {
            PropValue::Float(v) => *v,
            PropValue::Int(v) => *v as f64,
            _ => 0.0,
        }),
        "add_string_unicode" => elem.add_string_unicode(match value {
            PropValue::Str(s) => s.as_str(),
            _ => "",
        }),
        "vec3" => {
            let v = match value { PropValue::Vec3(v) => *v, _ => [0.0; 3] };
            for c in v {
                elem.add_float64(c);
            }
        }
        _ => {} // p_object / p_compound carry no value
    }
}
pub fn elem_props_set(parent: &mut FbxElem, ptype_name: &str, name: &[u8], value: &PropValue,
                      animatable: bool, animated: bool, custom: bool) {
    let def = prop_def(ptype_name);
    let i = elem_data_single_string(parent, b"P", name);
    let p = &mut parent.elems[i];
    p.add_string(def.ptype);
    p.add_string(def.label);
    p.add_string(elem_props_flags(animatable, animated, custom));
    add_prop_value(p, def, value);
}
/// Compound property: writes the compound entry, returns the name prefix
/// for member properties (`cmpd|member`).
pub fn elem_props_compound(parent: &mut FbxElem, cmpd_name: &[u8], custom: bool) -> Vec<u8> {
    elem_props_set(parent, "p_compound", cmpd_name, &PropValue::None, false, false, custom);
    cmpd_name.to_vec()
}
pub fn elem_props_compound_set(parent: &mut FbxElem, cmpd_name: &[u8], ptype_name: &str,
                               name: &[u8], value: &PropValue,
                               animatable: bool, animated: bool, custom: bool) {
    let mut full = cmpd_name.to_vec();
    full.push(b'|');
    full.extend_from_slice(name);
    elem_props_set(parent, ptype_name, &full, value, animatable, animated, custom);
}

// ---------- templates ----------
#[derive(Clone, Debug)]
pub struct TemplateProp {
    pub name: Vec<u8>,
    pub value: PropValue,
    pub ptype: &'static str,
    pub animatable: bool,
}
#[derive(Clone, Debug)]
pub struct FbxTemplate {
    pub type_name: Vec<u8>,
    pub prop_type_name: Vec<u8>,
    pub properties: Vec<TemplateProp>,
    pub nbr_users: i32,
    pub written: bool,
}
/// Per-element template state: name -> (value, ptype, animatable, written).
pub struct ElemTemplateState {
    pub entries: Vec<(Vec<u8>, PropValue, &'static str, bool, bool)>,
    pub template_written: bool,
}
pub fn elem_props_template_init(template: Option<&FbxTemplate>) -> ElemTemplateState {
    match template {
        Some(t) => ElemTemplateState {
            entries: t.properties.iter().map(|p| {
                (p.name.clone(), p.value.clone(), p.ptype, p.animatable, false)
            }).collect(),
            template_written: t.written,
        },
        None => ElemTemplateState { entries: Vec::new(), template_written: false },
    }
}
pub fn elem_props_template_set(state: &mut ElemTemplateState, parent: &mut FbxElem,
                               ptype_name: &str, name: &[u8], value: &PropValue,
                               animatable: bool, animated: bool) {
    let pos = state.entries.iter().position(|(n, _, _, _, _)| n == name);
    if let Some(pos) = pos {
        if !animated {
            let (tmpl_val, tmpl_ptype, tmpl_animatable) = {
                let e = &state.entries[pos];
                (e.1.clone(), e.2, e.3)
            };
            if state.template_written && tmpl_ptype == ptype_name && tmpl_val == *value {
                return; // already in template with same value
            }
            elem_props_set(parent, ptype_name, name, value, tmpl_animatable, animated, false);
            state.entries[pos].4 = true;
            return;
        }
    }
    elem_props_set(parent, ptype_name, name, value, animatable, animated, false);
}
pub fn elem_props_template_finalize(state: &ElemTemplateState, parent: &mut FbxElem) {
    for (name, value, ptype, animatable, written) in &state.entries {
        if *written {
            continue;
        }
        elem_props_set(parent, ptype, name, value, *animatable, false, false);
    }
}

/// Generate Definitions/ObjectType/PropertyTemplate elements. When several
/// subtypes share a type, only the most-used (then largest) is written.
pub fn fbx_templates_generate(root: &mut FbxElem, templates: &mut [FbxTemplate]) {
    // Group indices by type_name, preserving first-seen order.
    let mut type_order: Vec<Vec<u8>> = Vec::new();
    for t in templates.iter() {
        if !type_order.contains(&t.type_name) {
            type_order.push(t.type_name.clone());
        }
    }
    for type_name in type_order {
        let members: Vec<usize> = templates.iter().enumerate()
            .filter(|(_, t)| t.type_name == type_name).map(|(i, _)| i).collect();
        let nbr_users: i32 = members.iter().map(|&i| templates[i].nbr_users).sum();
        let ti = elem_data_single_string(root, b"ObjectType", &type_name);
        elem_data_single_int32(&mut root.elems[ti], b"Count", nbr_users);
        let chosen = if members.len() == 1 {
            members[0]
        } else {
            *members.iter().max_by_key(|&&i| (templates[i].nbr_users, templates[i].properties.len()))
                .unwrap()
        };
        templates[chosen].written = true;
        let (prop_type_name, properties) = {
            let t = &templates[chosen];
            (t.prop_type_name.clone(), t.properties.clone())
        };
        if !prop_type_name.is_empty() && !properties.is_empty() {
            let template_elem = &mut root.elems[ti];
            let pi = elem_data_single_string(template_elem, b"PropertyTemplate", &prop_type_name);
            let props_i = elem_properties(&mut template_elem.elems[pi]);
            for prop in &properties {
                elem_props_set(&mut template_elem.elems[pi].elems[props_i],
                               prop.ptype, &prop.name, &prop.value, prop.animatable, false, false);
            }
        }
    }
}

// ---------- animation curve node wrapper ----------
pub const ANIM_CURVE_KINDS: &[(&str, &str, &str, &[&str])] = &[
    ("LCL_TRANSLATION", "Lcl Translation", "T", &["X", "Y", "Z"]),
    ("LCL_ROTATION", "Lcl Rotation", "R", &["X", "Y", "Z"]),
    ("LCL_SCALING", "Lcl Scaling", "S", &["X", "Y", "Z"]),
    ("SHAPE_KEY", "DeformPercent", "DeformPercent", &["DeformPercent"]),
    ("CAMERA_FOCAL", "FocalLength", "FocalLength", &["FocalLength"]),
    ("CAMERA_FOCUS_DISTANCE", "FocusDistance", "FocusDistance", &["FocusDistance"]),
];
pub struct AnimationCurveNodeWrapper {
    pub elem_keys: Vec<String>,
    pub default_values: Vec<f64>,
    pub fbx_group: Vec<String>,
    pub fbx_gname: Vec<String>,
    pub fbx_props: Vec<Vec<String>>,
    pub force_keying: bool,
    pub force_startend_keying: bool,
    frame_times: Option<Vec<i64>>,
    frame_values: Option<Vec<Vec<f64>>>, // one row per curve
    frame_write_mask: Option<Vec<Vec<bool>>>,
}
impl AnimationCurveNodeWrapper {
    pub fn new(elem_key: &str, kind: &str, force_keying: bool, force_startend_keying: bool,
               default_values: Option<Vec<f64>>) -> Self {
        let (_, group, gname, props) = ANIM_CURVE_KINDS.iter()
            .find(|(k, _, _, _)| *k == kind).unwrap_or_else(|| panic!("unknown kind {kind}"));
        let default_values = match default_values {
            Some(v) => {
                assert_eq!(v.len(), props.len());
                v
            }
            None => vec![0.0; props.len()],
        };
        Self {
            elem_keys: vec![elem_key.to_string()],
            default_values,
            fbx_group: vec![group.to_string()],
            fbx_gname: vec![gname.to_string()],
            fbx_props: vec![props.iter().map(|s| s.to_string()).collect()],
            force_keying,
            force_startend_keying,
            frame_times: None,
            frame_values: None,
            frame_write_mask: None,
        }
    }
    pub fn is_keyed(&self) -> bool {
        self.frame_write_mask.as_ref()
            .map_or(false, |m| m.iter().flatten().any(|v| *v))
    }
    pub fn add_group(&mut self, elem_key: &str, fbx_group: &str, fbx_gname: &str, fbx_props: &[&str]) {
        assert_eq!(fbx_props.len(), self.fbx_props[0].len());
        self.elem_keys.push(elem_key.to_string());
        self.fbx_group.push(fbx_group.to_string());
        self.fbx_gname.push(fbx_gname.to_string());
        self.fbx_props.push(fbx_props.iter().map(|s| s.to_string()).collect());
    }
    pub fn set_keyframes(&mut self, keyframe_times: Vec<i64>, keyframe_values: Vec<Vec<f64>>) {
        let values = if keyframe_values.len() == 1 && self.fbx_props[0].len() == 1 {
            keyframe_values
        } else {
            keyframe_values
        };
        assert!(values.iter().all(|row| row.len() == keyframe_times.len()));
        assert_eq!(values.len(), self.fbx_props[0].len());
        self.frame_write_mask = Some(values.iter().map(|r| vec![true; r.len()]).collect());
        self.frame_times = Some(keyframe_times);
        self.frame_values = Some(values);
    }
    pub fn simplify(&mut self, fac: f64, _step: f64, force_keep: bool) {
        if self.frame_times.is_none() || fac == 0.0 {
            return;
        }
        let min_reldiff_fac = fac * 1.0e-3;
        let min_absdiff_fac = 0.1;
        let values = self.frame_values.clone().unwrap();
        let mut mask: Vec<Vec<bool>> = values.iter().map(|r| vec![false; r.len()]).collect();
        let is_different = |a: f64, b: f64| {
            (a - b).abs() > min_reldiff_fac * (a.abs() + b.abs()).max(min_absdiff_fac)
        };
        for (row, row_mask) in values.iter().zip(mask.iter_mut()) {
            // Adjacent difference enables both samples.
            for i in 1..row.len() {
                if is_different(row[i], row[i - 1]) {
                    row_mask[i - 1] = true;
                    row_mask[i] = true;
                }
            }
            // Difference from nearest previous enabled sample (iterative,
            // since enabling changes the nearest enabled predecessor).
            let mut last_enabled: Option<usize> = None;
            for i in 0..row.len() {
                if row_mask[i] {
                    last_enabled = Some(i);
                } else if i > 0 && row[i] != row[i - 1] {
                    let prev = last_enabled.unwrap_or(0);
                    if is_different(row[i], row[prev]) {
                        row_mask[i] = true;
                        last_enabled = Some(i);
                    }
                }
            }
        }
        self.frame_write_mask = Some(mask);
        let are_keyed: Vec<bool> = if self.force_keying || (force_keep && !self.is_keyed()) {
            vec![true; self.frame_write_mask.as_ref().unwrap().len()]
        } else {
            self.frame_write_mask.as_ref().unwrap().iter()
                .map(|r| r.iter().any(|v| *v)).collect()
        };
        if self.force_startend_keying {
            let mask = self.frame_write_mask.as_mut().unwrap();
            for (is_keyed, row_mask) in are_keyed.iter().zip(mask.iter_mut()) {
                if *is_keyed && !row_mask.is_empty() {
                    row_mask[0] = true;
                    let last = row_mask.len() - 1;
                    row_mask[last] = true;
                }
            }
        }
    }
    /// (elem_key, group_key, [(item, curve_key, default, times, values, write)], group, gname)
    pub fn get_final_data(&self, scene: &Bid, ref_id: Option<&Bid>, force_keep: bool)
        -> Vec<(String, String, Vec<(String, String, f64, Vec<i64>, Vec<f64>, bool)>, String, String)>
    {
        let times = self.frame_times.clone().unwrap_or_default();
        let values = self.frame_values.clone().unwrap_or_default();
        let mask = self.frame_write_mask.clone().unwrap_or_default();
        let curves: Vec<(Vec<i64>, Vec<f64>)> = values.iter().zip(&mask).map(|(row, m)| {
            let mut t = Vec::new();
            let mut v = Vec::new();
            for i in 0..row.len() {
                if m[i] {
                    t.push(times[i]);
                    v.push(row[i]);
                }
            }
            (t, v)
        }).collect();
        let force_keep = force_keep || self.force_keying;
        let mut out = Vec::new();
        for g in 0..self.elem_keys.len() {
            let group_key = get_blender_anim_curve_node_key(
                scene, ref_id, &self.elem_keys[g], &self.fbx_group[g]);
            let mut group = Vec::new();
            for (c, (def_val, item)) in curves.iter()
                .zip(self.default_values.iter().zip(&self.fbx_props[g]))
            {
                let fbx_item = format!("{FBX_ANIM_PROPSGROUP_NAME}|{item}");
                let curve_key = get_blender_anim_curve_key(
                    scene, ref_id, &self.elem_keys[g], &self.fbx_group[g], &fbx_item);
                let write_flag = c.0.len() > if force_keep { 0 } else { 1 };
                group.push((fbx_item, curve_key, *def_val, c.0.clone(), c.1.clone(), write_flag));
            }
            out.push((self.elem_keys[g].clone(), group_key, group,
                      self.fbx_group[g].clone(), self.fbx_gname[g].clone()));
        }
        out
    }
}

// ---------- object wrapper over plain data ----------
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WrapperTag { Object, Dupli, Bone }
#[derive(Clone, Debug, Default)]
pub struct ObjectData {
    pub bid: Bid,
    pub object_type: String,       // MESH/LIGHT/CAMERA/ARMATURE/EMPTY/...
    pub hide_viewport: bool,
    pub hide: bool,                // bone hide
    pub parent_key: Option<String>,
    pub parent_type: String,       // OBJECT/BONE/ARMATURE/...
    pub parent_is_armature: bool,
    pub parent_bone_key: Option<String>,
    pub matrix_local: Mat4,
    pub matrix_world: Mat4,
    pub matrix_rest_local: Mat4,   // bones: relative rest
    pub bone_length: f64,          // tail-head length for bone parents
    pub is_instancer: bool,
    pub materials: Vec<Option<String>>,
    pub modifiers: Vec<(String, Option<String>)>, // (type, object key)
}
#[derive(Clone, Debug)]
pub struct ObjectWrapper {
    pub name: String,
    pub key: String,
    pub tag: WrapperTag,
    pub data: ObjectData,
    pub parented_to_armature: bool,
    pub override_materials: Option<Vec<Option<String>>>,
    pub dupli_matrix: Option<Mat4>,
    pub armature_key: Option<String>,
}
impl ObjectWrapper {
    pub fn new_object(data: ObjectData) -> Self {
        let key = get_blender_id_key(&[data.bid.clone()]);
        let name = get_blender_id_name(&[data.bid.clone()]);
        Self { name, key, tag: WrapperTag::Object, data, parented_to_armature: false,
               override_materials: None, dupli_matrix: None, armature_key: None }
    }
    pub fn new_dupli(parent: &Bid, instance: &Bid, persistent_id: &[i64],
                     matrix_world: Mat4, mut data: ObjectData) -> Self {
        let dup_id = Self::get_dup_num_id(persistent_id);
        let key = format!("{}|{}", get_blender_id_key(&[parent.clone(), instance.clone()]), dup_id);
        let name = format!("{}|Dupli|{}",
                           get_blender_id_name(&[parent.clone(), instance.clone()]), dup_id);
        data.parent_key = Some(get_blender_id_key(&[parent.clone()]));
        Self { name, key, tag: WrapperTag::Dupli, data, parented_to_armature: false,
               override_materials: None, dupli_matrix: Some(matrix_world), armature_key: None }
    }
    pub fn new_bone(armature: &Bid, bone: &Bid, mut data: ObjectData) -> Self {
        let key = get_blender_id_key(&[armature.clone(), bone.clone()]);
        let name = get_blender_id_name(&[armature.clone(), bone.clone()]);
        data.object_type = String::new();
        Self { name, key, tag: WrapperTag::Bone, data, parented_to_armature: false,
               override_materials: None, dupli_matrix: None,
               armature_key: Some(get_blender_id_key(&[armature.clone()])) }
    }
    pub fn get_dup_num_id(persistent_id: &[i64]) -> String {
        const INVALID: [i64; 2] = [2147483647, 0];
        let mut idx_valid = 0;
        let mut prev = i64::MIN;
        for (idx, i) in persistent_id.iter().rev().enumerate() {
            if !INVALID.contains(i)
                || (idx == persistent_id.len() && *i == 0 && prev != 0)
            {
                idx_valid = persistent_id.len() - idx;
                break;
            }
            prev = *i;
        }
        persistent_id[..idx_valid].iter().map(|i| i.to_string()).collect::<Vec<_>>().join(".")
    }
    pub fn fbx_uuid(&self, registry: &mut UuidRegistry) -> Uuid {
        registry.get_fbx_uuid_from_key(&self.key)
    }
    pub fn hide(&self) -> bool {
        match self.tag {
            WrapperTag::Bone => self.data.hide,
            _ => self.data.hide_viewport,
        }
    }
    pub fn is_object(&self) -> bool { self.tag == WrapperTag::Object }
    pub fn is_dupli(&self) -> bool { self.tag == WrapperTag::Dupli }
    pub fn is_bone(&self) -> bool { self.tag == WrapperTag::Bone }
    pub fn object_type(&self) -> Option<&str> {
        match self.tag {
            WrapperTag::Bone => None,
            _ => Some(&self.data.object_type),
        }
    }
    pub fn materials(&self) -> Vec<Option<String>> {
        if let Some(m) = &self.override_materials {
            return m.clone();
        }
        match self.tag {
            WrapperTag::Bone => Vec::new(),
            _ => self.data.materials.clone(),
        }
    }
    pub fn matrix_local(&self, parent: Option<&ObjectWrapper>) -> Mat4 {
        match self.tag {
            WrapperTag::Dupli => {
                let parent_world = parent.map(|p| p.data.matrix_world).unwrap_or(MAT_IDENTITY);
                mat_mul(&mat_inverted_safe(&parent_world),
                        &self.dupli_matrix.unwrap_or(MAT_IDENTITY))
            }
            _ => self.data.matrix_local,
        }
    }
    pub fn matrix_global(&self) -> Mat4 {
        match self.tag {
            WrapperTag::Dupli => self.dupli_matrix.unwrap_or(MAT_IDENTITY),
            _ => self.data.matrix_world,
        }
    }
    pub fn matrix_rest_local(&self) -> Mat4 {
        match self.tag {
            WrapperTag::Bone => self.data.matrix_rest_local,
            _ => self.data.matrix_local,
        }
    }
    pub fn matrix_rest_global(&self, armature_world: Option<&Mat4>) -> Mat4 {
        match self.tag {
            WrapperTag::Bone => mat_mul(armature_world.unwrap_or(&MAT_IDENTITY),
                                        &self.data.matrix_rest_local),
            _ => self.matrix_global(),
        }
    }
    pub fn has_valid_parent(&self, object_keys: &HashSet<String>) -> bool {
        match &self.data.parent_key {
            Some(parent) if object_keys.contains(parent) => {
                if self.tag == WrapperTag::Object {
                    matches!(self.data.parent_type.as_str(), "OBJECT" | "BONE")
                } else {
                    true
                }
            }
            _ => false,
        }
    }
    pub fn use_bake_space_transform(&self, bake_space_transform: bool) -> bool {
        bake_space_transform
            && matches!(self.tag, WrapperTag::Object | WrapperTag::Dupli)
            && (BLENDER_OBJECT_TYPES_MESHLIKE.contains(&self.data.object_type.as_str())
                || self.data.object_type == "EMPTY")
    }
    pub fn is_deformed_by_armature(&self, arm_key: &str) -> bool {
        if !(self.is_object() && self.data.object_type == "MESH") {
            return false;
        }
        if self.data.parent_key.as_deref() == Some(arm_key)
            && self.data.parent_type == "ARMATURE"
        {
            return true;
        }
        self.data.modifiers.iter().any(|(t, obj)| {
            t == "ARMATURE" && obj.as_deref() == Some(arm_key)
        })
    }
}

/// Transform settings needed by fbx_object_matrix.
pub struct ObjectMatrixSettings {
    pub global_matrix: Mat4,
    pub global_matrix_inv: Mat4,
    pub bake_space_transform: bool,
    pub bone_correction_matrix: Option<Mat4>,
    pub bone_correction_matrix_inv: Option<Mat4>,
}
/// FBX-space object matrix (see upstream fbx_object_matrix for the rules).
pub fn fbx_object_matrix(
    obj: &ObjectWrapper,
    parent: Option<&ObjectWrapper>,
    settings: &ObjectMatrixSettings,
    object_keys: &HashSet<String>,
    rest: bool,
    local_space: bool,
    global_space: bool,
) -> Mat4 {
    let mut is_global = !local_space
        && (global_space
            || !(matches!(obj.tag, WrapperTag::Dupli | WrapperTag::Bone)
                 || obj.has_valid_parent(object_keys)));
    is_global = is_global || obj.parented_to_armature;
    let mut matrix = if rest { obj.matrix_rest_local() } else { obj.matrix_local(parent) };
    if obj.tag == WrapperTag::Bone {
        if !is_global {
            if let (Some(inv), Some(p)) = (settings.bone_correction_matrix_inv, parent) {
                if p.is_bone() {
                    matrix = mat_mul(&inv, &matrix);
                }
            }
        }
        if let Some(corr) = settings.bone_correction_matrix {
            matrix = mat_mul(&matrix, &corr);
        }
    } else if obj.data.object_type == "LIGHT" {
        matrix = mat_mul(&matrix, &mat_convert_light());
    } else if obj.data.object_type == "CAMERA" {
        matrix = mat_mul(&matrix, &mat_convert_camera());
    }
    if matches!(obj.tag, WrapperTag::Dupli | WrapperTag::Object) {
        if let Some(p) = parent {
            if p.tag == WrapperTag::Bone {
                matrix = mat_mul(&mat_translation(0.0, p.data.bone_length, 0.0), &matrix);
            }
        }
    }
    if let Some(p) = parent {
        if is_global {
            let parent_global = if rest {
                p.matrix_rest_global(None)
            } else {
                p.matrix_global()
            };
            matrix = mat_mul(&parent_global, &matrix);
        } else if p.use_bake_space_transform(settings.bake_space_transform) {
            let parent_local = if rest { p.matrix_rest_local() } else { p.matrix_local(None) };
            matrix = mat_mul(&parent_local, &matrix);
            let par_fbx = fbx_object_matrix(p, None, settings, object_keys, rest, true, false);
            matrix = mat_mul(&mat_inverted_safe(&par_fbx), &matrix);
        }
    }
    if obj.use_bake_space_transform(settings.bake_space_transform) {
        matrix = mat_mul(&matrix, &settings.global_matrix_inv);
    }
    if is_global {
        matrix = mat_mul(&settings.global_matrix, &matrix);
    }
    matrix
}
/// (loc, rot euler XYZ radians, scale, matrix, rotation matrix)
pub fn fbx_object_tx(
    obj: &ObjectWrapper,
    parent: Option<&ObjectWrapper>,
    settings: &ObjectMatrixSettings,
    object_keys: &HashSet<String>,
    rest: bool,
) -> ([f64; 3], [f64; 3], [f64; 3], Mat4, Mat4) {
    let matrix = fbx_object_matrix(obj, parent, settings, object_keys, rest, false, false);
    let (loc, rot_mat, scale) = mat_decompose(&matrix);
    (loc, mat_to_euler_xyz(&rot_mat), scale, matrix, rot_mat)
}

// ---------- top-level containers (field lists) ----------
pub const FBX_EXPORT_SETTINGS_MEDIA_FIELDS: &[&str] = &[
    "path_mode", "base_src", "base_dst", "subdir", "embed_textures", "copy_set", "embedded_set",
];
pub const FBX_EXPORT_SETTINGS_FIELDS: &[&str] = &[
    "report", "to_axes", "global_matrix", "global_scale", "apply_unit_scale", "unit_scale",
    "bake_space_transform", "global_matrix_inv", "global_matrix_inv_transposed",
    "context_objects", "object_types", "use_mesh_modifiers", "use_mesh_modifiers_render",
    "mesh_smooth_type", "use_subsurf", "use_mesh_edges", "use_tspace", "use_triangles",
    "armature_nodetype", "use_armature_deform_only", "add_leaf_bones",
    "bone_correction_matrix", "bone_correction_matrix_inv",
    "bake_anim", "bake_anim_use_all_bones", "bake_anim_use_nla_strips", "bake_anim_use_all_actions",
    "bake_anim_step", "bake_anim_simplify_factor", "bake_anim_force_startend_keying",
    "use_metadata", "media_settings", "use_custom_props", "colors_type", "prioritize_active_color",
];
pub const FBX_EXPORT_DATA_FIELDS: &[&str] = &[
    "templates", "templates_users", "connections", "settings", "scene", "depsgraph",
    "objects", "animations", "animated", "frame_start", "frame_end",
    "data_empties", "data_lights", "data_cameras", "data_meshes", "mesh_material_indices",
    "data_bones", "data_leaf_bones", "data_deformers_skin", "data_deformers_shape",
    "data_world", "data_materials", "data_textures", "data_videos",
];
pub const FBX_IMPORT_SETTINGS_FIELDS: &[&str] = &[
    "report", "to_axes", "global_matrix", "global_scale", "bake_space_transform",
    "global_matrix_inv", "global_matrix_inv_transposed", "use_custom_normals",
    "use_image_search", "use_alpha_decals", "decal_offset", "use_anim", "anim_offset",
    "use_subsurf", "use_custom_props", "use_custom_props_enum_as_string",
    "nodal_material_wrap_map", "image_cache", "ignore_leaf_bones",
    "force_connect_children", "automatic_bone_orientation", "bone_correction_matrix",
    "use_prepost_rot", "colors_type", "mtl_name_collision_mode",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn utils() {
        assert_eq!(FBX_KTIME, FBX_KTIME_V7);
        assert!(similar_values(1.0, 1.0 + 1e-7, 1e-6));
        let conv = units_convertor("second", "ktime");
        assert_eq!(conv(1.0), FBX_KTIME as f64);
        let arr = matrix4_to_array(&mat_translation(1.0, 2.0, 3.0));
        assert_eq!(&arr[12..15], &[1.0, 2.0, 3.0]);
        assert_eq!(array_to_matrix4(&arr), mat_translation(1.0, 2.0, 3.0));
        let u = fast_first_axis_unique(&[vec![1.0, -0.0], vec![1.0, 0.0], vec![2.0, 0.0]]);
        assert_eq!(u.unique.len(), 2);
        assert_eq!(u.counts, vec![2, 1]);
        let mut reg = UuidRegistry::new();
        let a = reg.get_fbx_uuid_from_key("Cube");
        assert_eq!(reg.get_fbx_uuid_from_key("Cube"), a);
        assert_eq!(reg.get_key_from_fbx_uuid(a), Some("Cube"));
    }
    #[test]
    fn props_and_templates() {
        let mut root = FbxElem::new(b"");
        let props = elem_properties(&mut root);
        elem_props_set(&mut root.elems[props], "p_lcl_translation", b"Lcl Translation",
                       &PropValue::Vec3([1.0, 2.0, 3.0]), true, false, false);
        let p = &root.elems[props].elems[0];
        assert_eq!(p.id, b"P");
        assert_eq!(p.props_type, vec![b'S', b'S', b'S', b'S', b'D', b'D', b'D']);
        assert_eq!(elem_props_flags(true, true, true), b"A+U");
        let mut templates = vec![FbxTemplate {
            type_name: b"Model".to_vec(), prop_type_name: b"FbxNode".to_vec(),
            properties: vec![TemplateProp { name: b"Show".to_vec(), value: PropValue::Bool(true),
                                            ptype: "p_bool", animatable: false }],
            nbr_users: 2, written: false,
        }];
        let mut defs = FbxElem::new(b"Definitions");
        fbx_templates_generate(&mut defs, &mut templates);
        assert!(templates[0].written);
        assert_eq!(defs.elems[0].id, b"ObjectType");
    }
    #[test]
    fn anim_simplify() {
        let mut w = AnimationCurveNodeWrapper::new("k", "SHAPE_KEY", false, true, None);
        w.set_keyframes(vec![0, 1, 2, 3], vec![vec![0.0, 0.0, 1.0, 1.0]]);
        w.simplify(1.0, 1.0, false);
        assert!(w.is_keyed());
        let scene = Bid { rna_type: "Scene".into(), name: "Scene".into(), library: None };
        let data = w.get_final_data(&scene, None, false);
        assert_eq!(data[0].2[0].0, "d|DeformPercent");
    }
}
