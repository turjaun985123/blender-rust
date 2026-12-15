//! Rust port of `io_scene_fbx/import_fbx.py` (FBX 7.1-7.4 loader).
//!
//! Implemented: element/property accessors, Blender name validation
//! (63-byte limit with SHA-1 suffix), custom-property extraction, the
//! FBX node transform composition (Maya and geometric terms, rotation
//! orders), animation curve repair/combination/time conversion,
//! geometry layer mapping and polygon decoding, material/camera/light
//! property extraction, the connection-graph helper node, and global
//! settings parsing. Creating Blender datablocks is bpy work.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/import_fbx.py";
pub const ORIGINAL_LINES: u32 = 4046;
pub const STATUS: &str = "written-partial: bpy scene/datablock construction, armature/skin/shape-key binding, image loading";

use std::collections::HashMap;

// ---------------------------------------------------------------------
// Element model (the parse_fbx FBXElem shape)

#[derive(Clone, Debug, PartialEq)]
pub enum Prop {
    Int8(i8),
    Int16(i16),
    Bool(bool),
    Char(u8),
    Int32(i32),
    Float32(f32),
    Float64(f64),
    Int64(i64),
    Bytes(Vec<u8>),
    Str(Vec<u8>),
    BoolArray(Vec<bool>),
    ByteArray(Vec<u8>),
    Int32Array(Vec<i32>),
    Int64Array(Vec<i64>),
    Float32Array(Vec<f32>),
    Float64Array(Vec<f64>),
}

impl Prop {
    pub fn type_code(&self) -> u8 {
        match self {
            Prop::Int8(_) => b'Z',
            Prop::Int16(_) => b'Y',
            Prop::Bool(_) => b'B',
            Prop::Char(_) => b'C',
            Prop::Int32(_) => b'I',
            Prop::Float32(_) => b'F',
            Prop::Float64(_) => b'D',
            Prop::Int64(_) => b'L',
            Prop::Bytes(_) => b'R',
            Prop::Str(_) => b'S',
            Prop::BoolArray(_) => b'b',
            Prop::ByteArray(_) => b'c',
            Prop::Int32Array(_) => b'i',
            Prop::Int64Array(_) => b'l',
            Prop::Float32Array(_) => b'f',
            Prop::Float64Array(_) => b'd',
        }
    }
    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Prop::Bytes(v) | Prop::Str(v) | Prop::ByteArray(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Prop::Int8(v) => Some(*v as i64),
            Prop::Int16(v) => Some(*v as i64),
            Prop::Int32(v) => Some(*v as i64),
            Prop::Int64(v) => Some(*v),
            Prop::Bool(v) => Some(*v as i64),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Prop::Float32(v) => Some(*v as f64),
            Prop::Float64(v) => Some(*v),
            _ => self.as_i64().map(|v| v as f64),
        }
    }
    pub fn as_f64_array(&self) -> Option<Vec<f64>> {
        match self {
            Prop::Float64Array(v) => Some(v.clone()),
            Prop::Float32Array(v) => Some(v.iter().map(|x| *x as f64).collect()),
            Prop::Int32Array(v) => Some(v.iter().map(|x| *x as f64).collect()),
            Prop::Int64Array(v) => Some(v.iter().map(|x| *x as f64).collect()),
            _ => None,
        }
    }
    pub fn as_i64_array(&self) -> Option<Vec<i64>> {
        match self {
            Prop::Int32Array(v) => Some(v.iter().map(|x| *x as i64).collect()),
            Prop::Int64Array(v) => Some(v.clone()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FbxElem {
    pub id: Vec<u8>,
    pub props: Vec<Prop>,
    pub elems: Vec<FbxElem>,
}

impl FbxElem {
    pub fn new(id: &[u8]) -> Self {
        Self { id: id.to_vec(), props: Vec::new(), elems: Vec::new() }
    }
    pub fn props_type(&self) -> Vec<u8> {
        self.props.iter().map(|p| p.type_code()).collect()
    }
}

// ---------------------------------------------------------------------
// SHA-1 (for name truncation suffixes)

pub fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5a827999),
                20..=39 => (b ^ c ^ d, 0x6ed9eba1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// Blender names are limited to 63 bytes; longer names are truncated
/// and suffixed with `_` + 7 hex chars of the SHA-1 of the full name.
pub fn validate_blend_names(name: &[u8]) -> String {
    if name.len() > 63 {
        let hash = sha1_hex(name);
        let mut n = 55usize;
        loop {
            let candidate = format!("{}_{}", String::from_utf8_lossy(&name[..n]), &hash[..7]);
            if candidate.len() <= 63 || n == 0 {
                return candidate;
            }
            n -= 1;
        }
    }
    String::from_utf8_lossy(name).into_owned()
}

// ---------------------------------------------------------------------
// Element accessors

pub fn elem_find_first<'a>(elem: &'a FbxElem, id_search: &[u8]) -> Option<&'a FbxElem> {
    elem.elems.iter().find(|e| e.id == id_search)
}

pub fn elem_find_iter<'a>(elem: &'a FbxElem, id_search: &'a [u8]) -> impl Iterator<Item = &'a FbxElem> {
    elem.elems.iter().filter(move |e| e.id == id_search)
}

pub fn elem_find_first_string(elem: &FbxElem, id_search: &[u8]) -> Option<String> {
    let item = elem_find_first(elem, id_search)?;
    let prop = item.props.first()?;
    Some(String::from_utf8_lossy(prop.as_bytes()?).into_owned())
}

pub fn elem_find_first_string_as_bytes<'a>(elem: &'a FbxElem, id_search: &[u8]) -> Option<&'a [u8]> {
    elem_find_first(elem, id_search)?.props.first()?.as_bytes()
}

pub fn elem_find_first_bytes<'a>(elem: &'a FbxElem, id_search: &[u8]) -> Option<&'a [u8]> {
    elem_find_first(elem, id_search)?.props.first()?.as_bytes()
}

pub fn elem_repr(elem: &FbxElem) -> String {
    let props: Vec<String> = elem.props.iter().map(|p| format!("{p:?}")).collect();
    let children: Vec<String> = elem
        .elems
        .iter()
        .map(|e| String::from_utf8_lossy(&e.id).into_owned())
        .collect();
    format!(
        "{}: props[{}={}], elems=({})",
        String::from_utf8_lossy(&elem.id),
        elem.props.len(),
        props.join(", "),
        children.join(", ")
    )
}

/// Split the `name\x00\x01class` string at props[-2].
pub fn elem_split_name_class(elem: &FbxElem) -> Option<(Vec<u8>, Vec<u8>)> {
    let raw = elem.props.get(elem.props.len().checked_sub(2)?)?.as_bytes()?;
    let pos = raw.windows(2).position(|w| w == [0, 1])?;
    Some((raw[..pos].to_vec(), raw[pos + 2..].to_vec()))
}

pub fn elem_name_ensure_class(elem: &FbxElem, class: Option<&[u8]>) -> Option<String> {
    let (name, elem_class) = elem_split_name_class(elem)?;
    if let Some(expected) = class {
        if elem_class != expected {
            return None;
        }
    }
    Some(validate_blend_names(&name))
}

pub fn elem_name_ensure_classes(elem: &FbxElem, classes: &[&[u8]]) -> Option<String> {
    let (name, elem_class) = elem_split_name_class(elem)?;
    if !classes.is_empty() && !classes.contains(&elem_class.as_slice()) {
        return None;
    }
    Some(validate_blend_names(&name))
}

/// NodeAttribute variant: class comes from props[-1].
pub fn elem_split_name_class_nodeattr(elem: &FbxElem) -> Option<(Vec<u8>, Vec<u8>)> {
    let (name, class) = elem_split_name_class(elem)?;
    if class != b"NodeAttribute" {
        return None;
    }
    let attr_class = elem.props.last()?.as_bytes()?.to_vec();
    Some((name, attr_class))
}

pub fn elem_uuid(elem: &FbxElem) -> Option<i64> {
    elem.props.first()?.as_i64()
}

pub fn elem_prop_first<'a>(elem: Option<&'a FbxElem>) -> Option<&'a Prop> {
    elem?.props.first()
}

// ---------------------------------------------------------------------
// Properties70 access. A property element is
// P: "name", "type", "label", "flags", values...
// 'U' in flags marks a user property (handled as custom property).

pub fn elem_props_find_first<'a>(props_elems: &[&'a FbxElem], prop_id: &[u8]) -> Option<&'a FbxElem> {
    for props in props_elems {
        for sub in &props.elems {
            if sub.id != b"P" || sub.props.len() < 4 {
                continue;
            }
            let name_matches = sub.props[0].as_bytes() == Some(prop_id);
            let is_user = sub.props[3]
                .as_bytes()
                .map(|flags| flags.contains(&b'U'))
                .unwrap_or(false);
            if name_matches && !is_user {
                return Some(sub);
            }
        }
    }
    None
}

fn prop_values(elem: &FbxElem, count: usize) -> Option<Vec<f64>> {
    if elem.props.len() < 4 + count {
        return None;
    }
    elem.props[4..4 + count].iter().map(|p| p.as_f64()).collect()
}

pub fn elem_props_get_color_rgb(
    props: &[&FbxElem],
    prop_id: &[u8],
    default: Option<[f64; 3]>,
) -> Option<[f64; 3]> {
    let elem = elem_props_find_first(props, prop_id)?;
    let v = prop_values(elem, 3)?;
    Some([v[0], v[1], v[2]]).or(default)
}

pub fn elem_props_get_vector_3d(
    props: &[&FbxElem],
    prop_id: &[u8],
    default: Option<[f64; 3]>,
) -> Option<[f64; 3]> {
    match elem_props_find_first(props, prop_id).and_then(|e| prop_values(e, 3)) {
        Some(v) => Some([v[0], v[1], v[2]]),
        None => default,
    }
}

pub fn elem_props_get_number(props: &[&FbxElem], prop_id: &[u8], default: Option<f64>) -> Option<f64> {
    elem_props_find_first(props, prop_id)
        .and_then(|e| e.props.get(4))
        .and_then(|p| p.as_f64())
        .or(default)
}

pub fn elem_props_get_integer(props: &[&FbxElem], prop_id: &[u8], default: Option<i64>) -> Option<i64> {
    elem_props_find_first(props, prop_id)
        .and_then(|e| e.props.get(4))
        .and_then(|p| p.as_i64())
        .or(default)
}

pub fn elem_props_get_bool(props: &[&FbxElem], prop_id: &[u8], default: Option<bool>) -> Option<bool> {
    elem_props_get_integer(props, prop_id, None).map(|v| v != 0).or(default)
}

pub fn elem_props_get_enum(props: &[&FbxElem], prop_id: &[u8], default: Option<i64>) -> Option<i64> {
    elem_props_get_integer(props, prop_id, default)
}

pub fn elem_props_get_visibility(
    props: &[&FbxElem],
    prop_id: &[u8],
    default: Option<f64>,
) -> Option<f64> {
    elem_props_get_number(props, prop_id, default)
}

// ---------------------------------------------------------------------
// Custom (user) properties

#[derive(Clone, Debug, PartialEq)]
pub enum CustomValue {
    Float(f64),
    Int(i64),
    Bool(bool),
    Str(String),
    Vector(Vec<f64>),
}

pub fn blen_read_custom_properties(
    fbx_obj: &FbxElem,
    use_custom_props_enum_as_string: bool,
    warnings: &mut Vec<String>,
) -> Vec<(String, CustomValue)> {
    let mut out = Vec::new();
    let Some(props) = elem_find_first(fbx_obj, b"Properties70") else {
        return out;
    };
    for prop in &props.elems {
        if prop.id != b"P" || prop.props.len() < 5 {
            continue;
        }
        let is_user = prop.props[3]
            .as_bytes()
            .map(|flags| flags.contains(&b'U'))
            .unwrap_or(false);
        if !is_user {
            continue;
        }
        let raw_name = prop.props[0].as_bytes().unwrap_or(b"");
        if raw_name == b"UDP3DSMAX" {
            if let Some(items) = prop.props[4].as_bytes() {
                for item in String::from_utf8_lossy(items).split("\r\n") {
                    if item.is_empty() {
                        continue;
                    }
                    let split = item.split_once('=').or_else(|| item.split_once(':'));
                    match split {
                        Some((name, value)) => out.push((
                            validate_blend_names(name.trim().as_bytes()),
                            CustomValue::Str(value.trim().to_string()),
                        )),
                        None => warnings.push(format!(
                            "cannot parse UDP3DSMAX custom property '{item}', ignoring..."
                        )),
                    }
                }
            }
            continue;
        }
        let name = validate_blend_names(raw_name);
        let prop_type = prop.props[1].as_bytes().unwrap_or(b"");
        let value = match prop_type {
            b"Vector" | b"Vector3D" | b"Color" | b"ColorRGB" => {
                prop_values(prop, 3).map(CustomValue::Vector)
            }
            b"Vector4" | b"ColorRGBA" => prop_values(prop, 4).map(CustomValue::Vector),
            b"Vector2D" => prop_values(prop, 2).map(CustomValue::Vector),
            b"Integer" | b"int" => prop.props[4].as_i64().map(CustomValue::Int),
            b"KString" => prop.props[4]
                .as_bytes()
                .map(|b| CustomValue::Str(String::from_utf8_lossy(b).into_owned())),
            b"Number" | b"double" | b"Double" | b"Float" | b"float" => {
                prop.props[4].as_f64().map(CustomValue::Float)
            }
            b"Bool" | b"bool" => prop.props[4].as_i64().map(|v| CustomValue::Bool(v != 0)),
            b"Enum" | b"enum" => {
                let val = prop.props[4].as_i64().unwrap_or(0);
                if use_custom_props_enum_as_string {
                    if let Some(items_raw) = prop.props.get(5).and_then(|p| p.as_bytes()) {
                        let items: Vec<String> = String::from_utf8_lossy(items_raw)
                            .split('~')
                            .map(|s| s.to_string())
                            .collect();
                        if val >= 0 && (val as usize) < items.len() {
                            Some(CustomValue::Str(items[val as usize].clone()))
                        } else {
                            warnings.push(format!(
                                "WARNING: User property '{name}' has wrong enum value, skipped"
                            ));
                            None
                        }
                    } else {
                        Some(CustomValue::Int(val))
                    }
                } else {
                    Some(CustomValue::Int(val))
                }
            }
            other => {
                warnings.push(format!(
                    "WARNING: User property type '{}' is not supported",
                    String::from_utf8_lossy(other)
                ));
                None
            }
        };
        if let Some(value) = value {
            out.push((name, value));
        }
    }
    out
}

// ---------------------------------------------------------------------
// Transform composition

pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY4: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

pub fn mat4_translation(v: [f64; 3]) -> Mat4 {
    let mut m = IDENTITY4;
    m[0][3] = v[0];
    m[1][3] = v[1];
    m[2][3] = v[2];
    m
}

pub fn mat4_scale(v: [f64; 3]) -> Mat4 {
    let mut m = IDENTITY4;
    m[0][0] = v[0];
    m[1][1] = v[1];
    m[2][2] = v[2];
    m
}

fn rot_x(a: f64) -> Mat4 {
    let (s, c) = a.sin_cos();
    [[1.0, 0.0, 0.0, 0.0], [0.0, c, -s, 0.0], [0.0, s, c, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
fn rot_y(a: f64) -> Mat4 {
    let (s, c) = a.sin_cos();
    [[c, 0.0, s, 0.0], [0.0, 1.0, 0.0, 0.0], [-s, 0.0, c, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
fn rot_z(a: f64) -> Mat4 {
    let (s, c) = a.sin_cos();
    [[c, -s, 0.0, 0.0], [s, c, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}

/// Euler (radians) to matrix for a Blender rotation order string.
/// Intrinsic composition in the named order.
pub fn euler_to_mat4(euler: [f64; 3], order: &str) -> Mat4 {
    let axis = |i: usize| match i {
        0 => rot_x(euler[0]),
        1 => rot_y(euler[1]),
        _ => rot_z(euler[2]),
    };
    let idx = |c: u8| match c {
        b'X' => 0,
        b'Y' => 1,
        _ => 2,
    };
    let o = order.as_bytes();
    if o.len() != 3 {
        return IDENTITY4;
    }
    mat4_mul(&mat4_mul(&axis(idx(o[0])), &axis(idx(o[1]))), &axis(idx(o[2])))
}

/// Inverse of a rigid/affine matrix (rotation+scale+translation),
/// falling back to identity for singular linear parts (`inverted_safe`).
pub fn mat4_inverted_safe(m: &Mat4) -> Mat4 {
    let a = [
        [m[0][0], m[0][1], m[0][2]],
        [m[1][0], m[1][1], m[1][2]],
        [m[2][0], m[2][1], m[2][2]],
    ];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
        - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    if det.abs() < 1e-12 {
        return IDENTITY4;
    }
    let inv_det = 1.0 / det;
    let mut inv = [[0.0; 3]; 3];
    inv[0][0] = (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * inv_det;
    inv[0][1] = (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * inv_det;
    inv[0][2] = (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * inv_det;
    inv[1][0] = (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * inv_det;
    inv[1][1] = (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * inv_det;
    inv[1][2] = (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * inv_det;
    inv[2][0] = (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * inv_det;
    inv[2][1] = (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * inv_det;
    inv[2][2] = (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * inv_det;
    let t = [m[0][3], m[1][3], m[2][3]];
    let mut out = IDENTITY4;
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = inv[i][j];
        }
        out[i][3] = -(inv[i][0] * t[0] + inv[i][1] * t[1] + inv[i][2] * t[2]);
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct FbxTransformData {
    pub loc: [f64; 3],
    pub geom_loc: [f64; 3],
    pub rot: [f64; 3], // degrees
    pub rot_ofs: [f64; 3],
    pub rot_piv: [f64; 3],
    pub pre_rot: [f64; 3],
    pub pst_rot: [f64; 3],
    pub rot_ord: &'static str,
    pub rot_alt_mat: Mat4,
    pub geom_rot: [f64; 3],
    pub sca: [f64; 3],
    pub sca_ofs: [f64; 3],
    pub sca_piv: [f64; 3],
    pub geom_sca: [f64; 3],
}

impl Default for FbxTransformData {
    fn default() -> Self {
        Self {
            loc: [0.0; 3],
            geom_loc: [0.0; 3],
            rot: [0.0; 3],
            rot_ofs: [0.0; 3],
            rot_piv: [0.0; 3],
            pre_rot: [0.0; 3],
            pst_rot: [0.0; 3],
            rot_ord: "XYZ",
            rot_alt_mat: IDENTITY4,
            geom_rot: [0.0; 3],
            sca: [1.0; 3],
            sca_ofs: [0.0; 3],
            sca_piv: [0.0; 3],
            geom_sca: [1.0; 3],
        }
    }
}

fn deg3(v: [f64; 3]) -> [f64; 3] {
    [v[0].to_radians(), v[1].to_radians(), v[2].to_radians()]
}

/// `blen_read_object_transform_do`: returns (full, base, geometric).
/// full = T Roff Rp Rpre R Rpost^-1 Rp^-1 Soff Sp S Sp^-1 (Maya) with
/// geometric transform appended (3ds Max style, not inherited).
pub fn blen_read_object_transform_do(data: &FbxTransformData) -> (Mat4, Mat4, Mat4) {
    let lcl_rot = mat4_mul(&euler_to_mat4(deg3(data.rot), data.rot_ord), &data.rot_alt_mat);
    let pre_rot = euler_to_mat4(deg3(data.pre_rot), "XYZ");
    let pst_rot = euler_to_mat4(deg3(data.pst_rot), "XYZ");
    let geom_rot = euler_to_mat4(deg3(data.geom_rot), "XYZ");
    let rot_piv = mat4_translation(data.rot_piv);
    let sca_piv = mat4_translation(data.sca_piv);
    let mut base = mat4_translation(data.loc);
    for m in [
        mat4_translation(data.rot_ofs),
        rot_piv,
        pre_rot,
        lcl_rot,
        mat4_inverted_safe(&pst_rot),
        mat4_inverted_safe(&rot_piv),
        mat4_translation(data.sca_ofs),
        sca_piv,
        mat4_scale(data.sca),
        mat4_inverted_safe(&sca_piv),
    ] {
        base = mat4_mul(&base, &m);
    }
    let geom = mat4_mul(
        &mat4_mul(&mat4_translation(data.geom_loc), &geom_rot),
        &mat4_scale(data.geom_sca),
    );
    (mat4_mul(&base, &geom), base, geom)
}

/// `blen_read_object_transform_preprocess` from Properties70 elements
/// (object + template).
pub fn blen_read_object_transform_preprocess(
    fbx_props: &[&FbxElem],
    rot_alt_mat: Mat4,
    use_prepost_rot: bool,
) -> FbxTransformData {
    let zero = Some([0.0; 3]);
    let one = Some([1.0; 3]);
    let get = |name: &[u8], default: Option<[f64; 3]>| {
        elem_props_get_vector_3d(fbx_props, name, default).unwrap_or([0.0; 3])
    };
    let is_rot_act = elem_props_get_bool(fbx_props, b"RotationActive", Some(false)).unwrap_or(false);
    let (pre_rot, pst_rot, rot_ord) = if is_rot_act {
        let (pre, pst) = if use_prepost_rot {
            (get(b"PreRotation", zero), get(b"PostRotation", zero))
        } else {
            ([0.0; 3], [0.0; 3])
        };
        let ord = match elem_props_get_enum(fbx_props, b"RotationOrder", Some(0)).unwrap_or(0) {
            0 => "XYZ",
            1 => "XZY",
            2 => "YZX",
            3 => "YXZ",
            4 => "ZXY",
            5 => "ZYX",
            _ => "XYZ", // eSphericXYZ not really supported
        };
        (pre, pst, ord)
    } else {
        ([0.0; 3], [0.0; 3], "XYZ")
    };
    FbxTransformData {
        loc: get(b"Lcl Translation", zero),
        geom_loc: get(b"GeometricTranslation", zero),
        rot: get(b"Lcl Rotation", zero),
        rot_ofs: get(b"RotationOffset", zero),
        rot_piv: get(b"RotationPivot", zero),
        pre_rot,
        pst_rot,
        rot_ord,
        rot_alt_mat,
        geom_rot: get(b"GeometricRotation", zero),
        sca: get(b"Lcl Scaling", one),
        sca_ofs: get(b"ScalingOffset", zero),
        sca_piv: get(b"ScalingPivot", zero),
        geom_sca: get(b"GeometricScaling", one),
    }
}

// ---------------------------------------------------------------------
// Animation curves

/// Linear interpolation like `np.interp` with a left fill value.
fn interp(x: f64, xs: &[f64], ys: &[f64], left: f64) -> f64 {
    if xs.is_empty() {
        return left;
    }
    if x < xs[0] {
        return left;
    }
    if x >= xs[xs.len() - 1] {
        return ys[ys.len() - 1];
    }
    let idx = xs.partition_point(|v| *v <= x);
    let (x0, x1) = (xs[idx - 1], xs[idx]);
    let (y0, y1) = (ys[idx - 1], ys[idx]);
    if x1 == x0 {
        return y1;
    }
    y0 + (y1 - y0) * (x - x0) / (x1 - x0)
}

/// `_combine_curve_keyframe_times`: union of keyframe times, each curve
/// resampled (linear) onto it.
pub fn combine_curve_keyframe_times(
    times_and_values: &[(Vec<f64>, Vec<f64>)],
    initial_values: &[f64],
) -> (Vec<f64>, Vec<Vec<f64>>) {
    if times_and_values.len() == 1 {
        let (times, values) = &times_and_values[0];
        return (times.clone(), vec![values.clone()]);
    }
    let mut all_times: Vec<f64> = times_and_values.iter().flat_map(|(t, _)| t.iter().copied()).collect();
    all_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    all_times.dedup();
    let values = times_and_values
        .iter()
        .zip(initial_values.iter())
        .map(|((times, values), initial)| {
            if all_times.len() == times.len() {
                values.clone()
            } else {
                all_times.iter().map(|t| interp(*t, times, values, *initial)).collect()
            }
        })
        .collect();
    (all_times, values)
}

/// `blen_read_invalid_animation_curve`: repair non-increasing keyframe
/// times, guaranteeing strictly increasing output times. Follows the
/// original's index-walk + interpolation between the previous key and
/// the indexed key.
pub fn blen_read_invalid_animation_curve(
    key_times: &[f64],
    key_values: &[f64],
) -> (Vec<f64>, Vec<f64>) {
    if key_times.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mut sorted_unique: Vec<f64> = key_times.to_vec();
    sorted_unique.sort_by(|a, b| a.partial_cmp(b).unwrap());
    sorted_unique.dedup();
    // Index walk from the original.
    let mut indices: Vec<i64> = Vec::with_capacity(sorted_unique.len());
    let mut idx: i64 = 0;
    let len = key_times.len() as i64;
    for curr in &sorted_unique {
        if key_times[idx as usize] < *curr {
            if idx >= 0 {
                idx += 1;
                if idx >= len {
                    idx = -1;
                }
            }
        }
        indices.push(idx);
    }
    let indexed_times: Vec<f64> = indices.iter().map(|i| key_times[*i as usize]).collect();
    let indexed_values: Vec<f64> = indices.iter().map(|i| key_values[*i as usize]).collect();
    let first_nonzero = indices.iter().take_while(|i| **i == 0).count();
    let mut interpolated = indexed_values.clone();
    for pos in first_nonzero..sorted_unique.len() {
        let prev_idx = (indices[pos] - 1) as usize;
        let prev_time = key_times[prev_idx];
        let prev_value = key_values[prev_idx];
        let ifac = (sorted_unique[pos] - prev_time) / (indexed_times[pos] - prev_time);
        interpolated[pos] = (indexed_values[pos] - prev_value) * ifac + prev_value;
    }
    let mut out_times = Vec::new();
    let mut out_values = Vec::new();
    for pos in 0..sorted_unique.len() {
        if indexed_times[pos] >= sorted_unique[pos] {
            out_times.push(sorted_unique[pos]);
            out_values.push(interpolated[pos]);
        }
    }
    (out_times, out_values)
}

/// `blen_read_animation_curve` from KeyTime/KeyValueFloat arrays.
pub fn blen_read_animation_curve(fbx_curve: &FbxElem) -> Option<(Vec<f64>, Vec<f64>)> {
    let key_times = elem_prop_first(elem_find_first(fbx_curve, b"KeyTime"))?.as_f64_array()?;
    let key_values =
        elem_prop_first(elem_find_first(fbx_curve, b"KeyValueFloat"))?.as_f64_array()?;
    if key_times.len() != key_values.len() {
        return None;
    }
    let strictly_increasing = key_times.windows(2).all(|w| w[1] > w[0]);
    if strictly_increasing {
        Some((key_times, key_values))
    } else {
        Some(blen_read_invalid_animation_curve(&key_times, &key_values))
    }
}

/// `_convert_fbx_time_to_blender_time`.
pub fn convert_fbx_time_to_blender_time(
    key_times: &[f64],
    blen_start_offset: f64,
    fbx_start_offset: f64,
    fps: f64,
    fbx_ktime: f64,
) -> Vec<f64> {
    let timefac = fps / fbx_ktime;
    key_times
        .iter()
        .map(|t| (t - fbx_start_offset) * timefac + blen_start_offset)
        .collect()
}

/// Keyframe (frame, value) pairs with linear interpolation, the data
/// `blen_store_keyframes` writes into an FCurve.
pub fn store_keyframe_pairs(
    fbx_key_times: &[f64],
    key_values: &[f64],
    blen_start_offset: f64,
    fps: f64,
    fbx_ktime: f64,
    fbx_start_offset: f64,
) -> Vec<(f32, f32)> {
    let times = convert_fbx_time_to_blender_time(
        fbx_key_times,
        blen_start_offset,
        fbx_start_offset,
        fps,
        fbx_ktime,
    );
    times
        .iter()
        .zip(key_values.iter())
        .map(|(t, v)| (*t as f32, *v as f32))
        .collect()
}

// ---------------------------------------------------------------------
// Geometry

#[derive(Clone, Debug, PartialEq)]
pub struct LayerInfo {
    pub name: String,
    pub mapping: Option<Vec<u8>>,
    pub reference: Option<Vec<u8>>,
}

pub fn blen_read_geom_layerinfo(fbx_layer: &FbxElem) -> LayerInfo {
    LayerInfo {
        name: validate_blend_names(
            elem_find_first_string_as_bytes(fbx_layer, b"Name").unwrap_or(b""),
        ),
        mapping: elem_find_first_string_as_bytes(fbx_layer, b"MappingInformationType")
            .map(|b| b.to_vec()),
        reference: elem_find_first_string_as_bytes(fbx_layer, b"ReferenceInformationType")
            .map(|b| b.to_vec()),
    }
}

/// Reshape flat layer data into items of `item_size`, honouring a larger
/// stride; partial trailing items are dropped.
pub fn blen_read_geom_parse_fbx_data<T: Clone>(
    data: &[T],
    stride: usize,
    item_size: usize,
) -> Vec<Vec<T>> {
    assert!(stride >= item_size && item_size > 0);
    if stride == item_size {
        let usable = data.len() - (data.len() % item_size);
        return data[..usable].chunks_exact(item_size).map(|c| c.to_vec()).collect();
    }
    let remainder = data.len() % stride;
    if remainder > 0 && remainder < item_size {
        let usable = data.len() - remainder;
        return data[..usable]
            .chunks_exact(stride)
            .map(|c| c[..item_size].to_vec())
            .collect();
    }
    let num_items = data.len() / stride + usize::from(remainder > 0);
    (0..num_items)
        .filter_map(|i| {
            let start = i * stride;
            if start + item_size <= data.len() {
                Some(data[start..start + item_size].to_vec())
            } else {
                None
            }
        })
        .collect()
}

/// Truncate layer data to the Blender item count; report sufficiency.
pub fn blen_read_geom_check_fbx_data_length<T>(
    bl_num_items: usize,
    mut fbx_items: Vec<T>,
) -> (Vec<T>, bool) {
    let enough = fbx_items.len() >= bl_num_items;
    if fbx_items.len() > bl_num_items {
        fbx_items.truncate(bl_num_items);
    }
    (fbx_items, enough)
}

/// Decode FBX PolygonVertexIndex: negative index `~i` ends a polygon.
/// Returns (polygons of vertex indices, loop vertex indices in order).
pub fn decode_polygon_vertex_index(poly_indices: &[i64]) -> (Vec<Vec<i64>>, Vec<i64>) {
    let mut polygons = Vec::new();
    let mut current = Vec::new();
    let mut loops = Vec::new();
    for &index in poly_indices {
        if index < 0 {
            let vertex = !index;
            current.push(vertex);
            loops.push(vertex);
            polygons.push(std::mem::take(&mut current));
        } else {
            current.push(index);
            loops.push(index);
        }
    }
    if !current.is_empty() {
        polygons.push(current);
    }
    (polygons, loops)
}

/// How a geometry layer maps onto Blender data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerMapping {
    /// ByPolygonVertex, Direct
    PolyLoopDirect,
    /// ByPolygonVertex, IndexToDirect
    PolyLoopIndexed,
    /// ByVertice/ByVertex, Direct
    VertDirect,
    /// ByVertice/ByVertex, IndexToDirect
    VertIndexed,
    /// ByPolygon, Direct
    PolygonDirect,
    /// ByPolygon, IndexToDirect
    PolygonIndexed,
    /// AllSame
    AllSame,
    Unsupported,
}

pub fn layer_mapping(info: &LayerInfo) -> LayerMapping {
    let mapping = info.mapping.as_deref().unwrap_or(b"");
    let reference = info.reference.as_deref().unwrap_or(b"");
    match (mapping, reference) {
        (b"ByPolygonVertex", b"Direct") => LayerMapping::PolyLoopDirect,
        (b"ByPolygonVertex", b"IndexToDirect") => LayerMapping::PolyLoopIndexed,
        (b"ByVertice", b"Direct") | (b"ByVertex", b"Direct") => LayerMapping::VertDirect,
        (b"ByVertice", b"IndexToDirect") | (b"ByVertex", b"IndexToDirect") => {
            LayerMapping::VertIndexed
        }
        (b"ByPolygon", b"Direct") => LayerMapping::PolygonDirect,
        (b"ByPolygon", b"IndexToDirect") => LayerMapping::PolygonIndexed,
        (b"AllSame", _) => LayerMapping::AllSame,
        _ => LayerMapping::Unsupported,
    }
}

/// Expand layer items to per-loop values given the mapping, loop vertex
/// indices, polygon loop ranges, and optional index array.
pub fn expand_layer_to_loops<T: Clone>(
    mapping: LayerMapping,
    items: &[T],
    indices: Option<&[i64]>,
    loop_verts: &[i64],
    polygon_loop_ranges: &[(usize, usize)],
) -> Option<Vec<T>> {
    let get = |i: i64| items.get(i as usize).cloned();
    match mapping {
        LayerMapping::PolyLoopDirect => {
            if items.len() < loop_verts.len() {
                return None;
            }
            Some(items[..loop_verts.len()].to_vec())
        }
        LayerMapping::PolyLoopIndexed => indices?
            .iter()
            .take(loop_verts.len())
            .map(|i| get(*i))
            .collect(),
        LayerMapping::VertDirect => loop_verts.iter().map(|v| get(*v)).collect(),
        LayerMapping::VertIndexed => {
            let indices = indices?;
            loop_verts
                .iter()
                .map(|v| indices.get(*v as usize).and_then(|i| get(*i)))
                .collect()
        }
        LayerMapping::PolygonDirect => {
            let mut out = Vec::with_capacity(loop_verts.len());
            for (poly, (start, end)) in polygon_loop_ranges.iter().enumerate() {
                let item = get(poly as i64)?;
                for _ in *start..*end {
                    out.push(item.clone());
                }
            }
            Some(out)
        }
        LayerMapping::PolygonIndexed => {
            let indices = indices?;
            let mut out = Vec::with_capacity(loop_verts.len());
            for (poly, (start, end)) in polygon_loop_ranges.iter().enumerate() {
                let item = get(*indices.get(poly)?)?;
                for _ in *start..*end {
                    out.push(item.clone());
                }
            }
            Some(out)
        }
        LayerMapping::AllSame => {
            let item = items.first()?.clone();
            Some(vec![item; loop_verts.len()])
        }
        LayerMapping::Unsupported => None,
    }
}

// ---------------------------------------------------------------------
// Material / camera / light extraction

#[derive(Clone, Debug, PartialEq)]
pub struct MaterialData {
    pub name: String,
    pub base_color: [f64; 3],
    pub specular: f64,
    pub shininess: f64,
    pub roughness: f64,
    pub alpha: f64,
    pub metallic: f64,
    pub normalmap_strength: f64,
    pub emission_strength: f64,
    pub emission_color: [f64; 3],
}

pub fn blen_read_material(fbx_obj: &FbxElem, template_props: Option<&FbxElem>) -> Option<MaterialData> {
    let name = elem_name_ensure_class(fbx_obj, Some(b"Material"))?;
    let mut props: Vec<&FbxElem> = Vec::new();
    if let Some(p) = elem_find_first(fbx_obj, b"Properties70") {
        props.push(p);
    }
    if let Some(p) = template_props {
        props.push(p);
    }
    let shininess = elem_props_get_number(&props, b"Shininess", Some(20.0))
        .unwrap_or(20.0)
        .max(0.0);
    // Principled roughness from FBX shininess (material wrapper mapping).
    let roughness = (1.0 - (shininess / 100.0).sqrt()).clamp(0.0, 1.0);
    let mut alpha = 1.0 - elem_props_get_number(&props, b"TransparencyFactor", Some(0.0)).unwrap_or(0.0);
    if let Some(opacity) = elem_props_get_number(&props[..props.len().min(1)], b"Opacity", None) {
        alpha = opacity;
    }
    Some(MaterialData {
        name,
        base_color: elem_props_get_color_rgb(&props, b"DiffuseColor", Some([1.0; 3])).unwrap_or([1.0; 3]),
        specular: elem_props_get_number(&props, b"SpecularFactor", Some(0.25)).unwrap_or(0.25) * 2.0,
        shininess,
        roughness,
        alpha,
        metallic: elem_props_get_number(&props, b"ReflectionFactor", Some(0.0)).unwrap_or(0.0),
        normalmap_strength: elem_props_get_number(&props, b"BumpFactor", Some(1.0)).unwrap_or(1.0),
        emission_strength: elem_props_get_number(&props, b"EmissiveFactor", Some(1.0)).unwrap_or(1.0),
        emission_color: elem_props_get_color_rgb(&props, b"EmissiveColor", Some([0.0; 3])).unwrap_or([0.0; 3]),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextureImageData {
    pub name: String,
    pub filepath: Option<String>,
    pub has_embedded_content: bool,
}

pub fn blen_read_texture_image(fbx_obj: &FbxElem) -> Option<TextureImageData> {
    let name = elem_name_ensure_classes(fbx_obj, &[b"Texture", b"Video"])?;
    let filepath = elem_find_first_string(fbx_obj, b"RelativeFilename")
        .or_else(|| elem_find_first_string(fbx_obj, b"FileName"))
        .or_else(|| elem_find_first_string(fbx_obj, b"Filename"));
    Some(TextureImageData {
        name,
        filepath,
        has_embedded_content: elem_find_first_bytes(fbx_obj, b"Content").is_some(),
    })
}

pub const M2I: f64 = 0.0254; // metres per inch, film size conversion

#[derive(Clone, Debug, PartialEq)]
pub struct CameraData {
    pub name: String,
    pub camera_type: &'static str, // PERSP / ORTHO
    pub lens: f64,
    pub sensor_width: f64,
    pub sensor_height: f64,
    pub ortho_scale: f64,
    pub shift_x: f64,
    pub shift_y: f64,
    pub clip_start: f64,
    pub clip_end: f64,
    pub focus_distance: f64,
    pub use_depth_of_field: bool,
}

pub fn blen_read_camera(
    fbx_obj: &FbxElem,
    template_props: Option<&FbxElem>,
    global_scale: f64,
) -> Option<CameraData> {
    let name = elem_name_ensure_class(fbx_obj, Some(b"NodeAttribute"))?;
    let mut props: Vec<&FbxElem> = Vec::new();
    if let Some(p) = elem_find_first(fbx_obj, b"Properties70") {
        props.push(p);
    }
    if let Some(p) = template_props {
        props.push(p);
    }
    let num = |id: &[u8], default: f64| elem_props_get_number(&props, id, Some(default)).unwrap_or(default);
    let sensor_width = num(b"FilmWidth", 32.0 * M2I) / M2I;
    let sensor_height = num(b"FilmHeight", 32.0 * M2I) / M2I;
    let film_aspect = sensor_width / sensor_height;
    Some(CameraData {
        name,
        camera_type: if elem_props_get_enum(&props, b"CameraProjectionType", Some(0)) == Some(1) {
            "ORTHO"
        } else {
            "PERSP"
        },
        lens: num(b"FocalLength", 35.0),
        sensor_width,
        sensor_height,
        ortho_scale: num(b"OrthoZoom", 1.0),
        shift_x: num(b"FilmOffsetX", 0.0) / (M2I * sensor_width),
        shift_y: num(b"FilmOffsetY", 0.0) / (M2I * sensor_height * film_aspect),
        clip_start: num(b"NearPlane", 0.01) * global_scale,
        clip_end: num(b"FarPlane", 100.0) * global_scale,
        focus_distance: num(b"FocusDistance", 10.0) * global_scale,
        use_depth_of_field: elem_props_get_bool(&props, b"UseDepthOfField", Some(false))
            .unwrap_or(false),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct LightData {
    pub name: String,
    pub light_type: &'static str, // POINT / SUN / SPOT
    pub color: [f64; 3],
    pub energy: f64,
    pub exposure: f64,
    pub use_shadow: bool,
    pub spot_size_deg: Option<f64>,
    pub spot_blend: Option<f64>,
}

pub fn blen_read_light(fbx_obj: &FbxElem, template_props: Option<&FbxElem>) -> Option<LightData> {
    let name = elem_name_ensure_class(fbx_obj, Some(b"NodeAttribute"))?;
    let mut props: Vec<&FbxElem> = Vec::new();
    if let Some(p) = elem_find_first(fbx_obj, b"Properties70") {
        props.push(p);
    }
    if let Some(p) = template_props {
        props.push(p);
    }
    let light_type = match elem_props_get_enum(&props, b"LightType", Some(0)).unwrap_or(0) {
        1 => "SUN",
        2 => "SPOT",
        _ => "POINT",
    };
    let (spot_size_deg, spot_blend) = if light_type == "SPOT" {
        let outer = elem_props_get_number(&props, b"OuterAngle", None)
            .or_else(|| elem_props_get_number(&props, b"Cone angle", Some(45.0)));
        let inner = elem_props_get_number(&props, b"InnerAngle", None)
            .or_else(|| elem_props_get_number(&props, b"HotSpot", Some(45.0)));
        let blend = match (outer, inner) {
            (Some(o), Some(i)) if o > 0.0 => Some(((o - i) / o).clamp(0.0, 1.0)),
            _ => None,
        };
        (outer, blend)
    } else {
        (None, None)
    };
    Some(LightData {
        name,
        light_type,
        color: elem_props_get_color_rgb(&props, b"Color", Some([1.0; 3])).unwrap_or([1.0; 3]),
        energy: elem_props_get_number(&props, b"Intensity", Some(100.0)).unwrap_or(100.0) / 100.0,
        exposure: elem_props_get_number(&props, b"Exposure", Some(0.0)).unwrap_or(0.0),
        use_shadow: elem_props_get_bool(&props, b"CastShadows", Some(true)).unwrap_or(true),
        spot_size_deg,
        spot_blend,
    })
}

// ---------------------------------------------------------------------
// Connection graph helper

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FbxImportHelperNode {
    pub uuid: i64,
    pub fbx_elem_id: Vec<u8>,
    pub is_bone: bool,
    pub parent: Option<i64>,
    pub children: Vec<i64>,
    /// (child uuid, link property) for OO/OP connections
    pub links: Vec<(i64, Option<Vec<u8>>)>,
}

/// Build helper nodes from Objects + Connections elements.
pub fn build_helper_nodes(root: &FbxElem) -> HashMap<i64, FbxImportHelperNode> {
    let mut nodes: HashMap<i64, FbxImportHelperNode> = HashMap::new();
    if let Some(objects) = elem_find_first(root, b"Objects") {
        for elem in &objects.elems {
            if let Some(uuid) = elem_uuid(elem) {
                nodes.insert(
                    uuid,
                    FbxImportHelperNode {
                        uuid,
                        fbx_elem_id: elem.id.clone(),
                        ..Default::default()
                    },
                );
            }
        }
    }
    if let Some(connections) = elem_find_first(root, b"Connections") {
        for conn in &connections.elems {
            if conn.id != b"C" || conn.props.len() < 3 {
                continue;
            }
            let kind = conn.props[0].as_bytes().unwrap_or(b"");
            let child = conn.props[1].as_i64();
            let parent = conn.props[2].as_i64();
            if let (Some(child), Some(parent)) = (child, parent) {
                let link_prop = if kind == b"OP" {
                    conn.props.get(3).and_then(|p| p.as_bytes()).map(|b| b.to_vec())
                } else {
                    None
                };
                if let Some(node) = nodes.get_mut(&child) {
                    if kind == b"OO" && parent != 0 {
                        node.parent = Some(parent);
                    }
                    node.links.push((parent, link_prop));
                }
                if kind == b"OO" {
                    if let Some(parent_node) = nodes.get_mut(&parent) {
                        parent_node.children.push(child);
                    }
                }
            }
        }
    }
    nodes
}

// ---------------------------------------------------------------------
// Global settings / load inventory

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalSettings {
    pub unit_scale: f64,
    pub unit_scale_org: f64,
    pub axis_forward: (i64, i64),
    pub axis_up: (i64, i64),
    pub axis_coord: (i64, i64),
    pub time_mode: Option<i64>,
    pub custom_frame_rate: Option<f64>,
}

pub fn read_global_settings(root: &FbxElem) -> Option<GlobalSettings> {
    let settings = elem_find_first(root, b"GlobalSettings")?;
    let props_elem = elem_find_first(settings, b"Properties70")?;
    let props = [props_elem];
    let int = |id: &[u8], default: i64| {
        elem_props_get_integer(&props, id, Some(default)).unwrap_or(default)
    };
    Some(GlobalSettings {
        unit_scale: elem_props_get_number(&props, b"UnitScaleFactor", Some(1.0)).unwrap_or(1.0),
        unit_scale_org: elem_props_get_number(&props, b"OriginalUnitScaleFactor", Some(1.0))
            .unwrap_or(1.0),
        axis_forward: (int(b"FrontAxis", 1), int(b"FrontAxisSign", 1)),
        axis_up: (int(b"UpAxis", 2), int(b"UpAxisSign", 1)),
        axis_coord: (int(b"CoordAxis", 0), int(b"CoordAxisSign", 1)),
        time_mode: elem_props_get_enum(&props, b"TimeMode", None),
        custom_frame_rate: elem_props_get_number(&props, b"CustomFrameRate", None),
    })
}

/// Inventory of the Objects section by element id and class, the first
/// pass `load` performs before constructing Blender data.
pub fn object_inventory(root: &FbxElem) -> Vec<(Vec<u8>, Option<Vec<u8>>, Option<String>)> {
    let mut out = Vec::new();
    if let Some(objects) = elem_find_first(root, b"Objects") {
        for elem in &objects.elems {
            let class = elem_split_name_class(elem).map(|(_, c)| c);
            let name = elem_name_ensure_classes(elem, &[]);
            out.push((elem.id.clone(), class, name));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elem(id: &[u8], props: Vec<Prop>, elems: Vec<FbxElem>) -> FbxElem {
        FbxElem { id: id.to_vec(), props, elems }
    }
    fn s(text: &str) -> Prop {
        Prop::Str(text.as_bytes().to_vec())
    }

    #[test]
    fn name_validation() {
        assert_eq!(validate_blend_names(b"Cube"), "Cube");
        let long = vec![b'a'; 100];
        let validated = validate_blend_names(&long);
        assert!(validated.len() <= 63);
        assert!(validated.contains('_'));
        assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    }

    #[test]
    fn props_access() {
        let p = elem(
            b"P",
            vec![s("Lcl Translation"), s("Lcl Translation"), s(""), s("A"),
                 Prop::Float64(1.0), Prop::Float64(2.0), Prop::Float64(3.0)],
            vec![],
        );
        let props_elem = elem(b"Properties70", vec![], vec![p]);
        let props = [&props_elem];
        assert_eq!(
            elem_props_get_vector_3d(&props, b"Lcl Translation", None),
            Some([1.0, 2.0, 3.0])
        );
        // User properties are invisible to the typed getters.
        let user = elem(
            b"P",
            vec![s("Lcl Translation"), s("Vector"), s(""), s("AU"),
                 Prop::Float64(9.0), Prop::Float64(9.0), Prop::Float64(9.0)],
            vec![],
        );
        let user_props = elem(b"Properties70", vec![], vec![user]);
        assert_eq!(elem_props_get_vector_3d(&[&user_props], b"Lcl Translation", None), None);
    }

    #[test]
    fn transform_identity_and_translation() {
        let mut data = FbxTransformData::default();
        let (full, _, _) = blen_read_object_transform_do(&data);
        assert_eq!(full, IDENTITY4);
        data.loc = [1.0, 2.0, 3.0];
        data.geom_loc = [0.0, 0.0, 10.0];
        let (full, base, _) = blen_read_object_transform_do(&data);
        assert_eq!([base[0][3], base[1][3], base[2][3]], [1.0, 2.0, 3.0]);
        assert_eq!(full[2][3], 13.0);
    }

    #[test]
    fn curve_repair_and_combine() {
        let (times, values) = blen_read_invalid_animation_curve(
            &[0.0, 10.0, 10.0, 20.0],
            &[0.0, 1.0, 2.0, 3.0],
        );
        assert!(times.windows(2).all(|w| w[1] > w[0]));
        assert_eq!(values.len(), times.len());
        let (times, values) = combine_curve_keyframe_times(
            &[(vec![0.0, 10.0], vec![0.0, 10.0]), (vec![5.0], vec![50.0])],
            &[0.0, 0.0],
        );
        assert_eq!(times, vec![0.0, 5.0, 10.0]);
        assert_eq!(values[0], vec![0.0, 5.0, 10.0]);
        assert_eq!(values[1], vec![0.0, 50.0, 50.0]);
    }

    #[test]
    fn polygon_decode_and_layer_expand() {
        let (polys, loops) = decode_polygon_vertex_index(&[0, 1, -3, 0, 2, 3, -5]);
        assert_eq!(polys, vec![vec![0, 1, 2], vec![0, 2, 3, 4]]);
        assert_eq!(loops.len(), 7);
        let expanded = expand_layer_to_loops(
            LayerMapping::VertDirect,
            &["a", "b", "c", "d", "e"],
            None,
            &loops,
            &[(0, 3), (3, 7)],
        )
        .unwrap();
        assert_eq!(expanded, vec!["a", "b", "c", "a", "c", "d", "e"]);
    }
}
