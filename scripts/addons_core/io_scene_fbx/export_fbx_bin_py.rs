//! FBX binary exporter: templates (full property tables), scene element
//! generation over plain data, header/global/definitions/objects/
//! connections/takes, and save planning.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/export_fbx_bin.py";
pub const ORIGINAL_LINES: u32 = 3851;
pub const STATUS: &str = "written-partial: bpy scene/depsgraph/mesh/armature/animation sampling, node-shader material/texture extraction, media path copying/embedding and encode_bin file writing are caller responsibilities; element generation runs over plain scene data";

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
pub const FBX_KTIME: i64 = 46186158000;
pub fn convert_sec_to_ktime(sec: f64) -> f64 { sec * FBX_KTIME as f64 }
pub fn convert_mm_to_inch(mm: f64) -> f64 { mm * (1.0 / 0.0254) / 1000.0 }
pub fn convert_rad_to_deg(rad: f64) -> f64 { rad * 360.0 / (std::f64::consts::PI * 2.0) }
pub fn fbx_name_class(name: &[u8], cls: &[u8]) -> Vec<u8> {
    let mut out = name.to_vec();
    out.extend_from_slice(b"\x00\x01");
    out.extend_from_slice(cls);
    out
}
pub fn apply_overrides(properties: &mut Vec<TemplateProp>, overrides: &[TemplateProp]) {
    for o in overrides {
        if let Some(p) = properties.iter_mut().find(|p| p.name == o.name) {
            *p = o.clone();
        } else {
            properties.push(o.clone());
        }
    }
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

// ---------- template definitions (full tables) ----------
pub fn fbx_template_def_globalsettings(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![

    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "GlobalSettings".as_bytes().to_vec(),
        prop_type_name: "".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_model(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "QuaternionInterpolate".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "RotationOffset".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "RotationPivot".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "ScalingOffset".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "ScalingPivot".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "TranslationActive".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "TranslationMin".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "TranslationMax".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "TranslationMinX".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "TranslationMinY".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "TranslationMinZ".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "TranslationMaxX".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "TranslationMaxY".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "TranslationMaxZ".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationOrder".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "RotationSpaceForLimitOnly".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationStiffnessX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "RotationStiffnessY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "RotationStiffnessZ".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "AxisLen".as_bytes().to_vec(), value: PropValue::Float(10.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "PreRotation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "PostRotation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "RotationActive".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationMin".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "RotationMax".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "RotationMinX".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationMinY".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationMinZ".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationMaxX".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationMaxY".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "RotationMaxZ".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "InheritType".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "ScalingActive".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ScalingMin".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "ScalingMax".as_bytes().to_vec(), value: PropValue::Vec3([1.0, 1.0, 1.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "ScalingMinX".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ScalingMinY".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ScalingMinZ".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ScalingMaxX".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ScalingMaxY".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ScalingMaxZ".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "GeometricTranslation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "GeometricRotation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "GeometricScaling".as_bytes().to_vec(), value: PropValue::Vec3([1.0, 1.0, 1.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "MinDampRangeX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MinDampRangeY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MinDampRangeZ".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MaxDampRangeX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MaxDampRangeY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MaxDampRangeZ".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MinDampStrengthX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MinDampStrengthY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MinDampStrengthZ".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MaxDampStrengthX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MaxDampStrengthY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "MaxDampStrengthZ".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "PreferedAngleX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "PreferedAngleY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "PreferedAngleZ".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "LookAtProperty".as_bytes().to_vec(), value: PropValue::None, ptype: "p_object", animatable: false },
        TemplateProp { name: "UpVectorProperty".as_bytes().to_vec(), value: PropValue::None, ptype: "p_object", animatable: false },
        TemplateProp { name: "Show".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "NegativePercentShapeSupport".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "DefaultAttributeIndex".as_bytes().to_vec(), value: PropValue::Int(-1), ptype: "p_integer", animatable: false },
        TemplateProp { name: "Freeze".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "LODBox".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Lcl Translation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_lcl_translation", animatable: true },
        TemplateProp { name: "Lcl Rotation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_lcl_rotation", animatable: true },
        TemplateProp { name: "Lcl Scaling".as_bytes().to_vec(), value: PropValue::Vec3([1.0, 1.0, 1.0]), ptype: "p_lcl_scaling", animatable: true },
        TemplateProp { name: "Visibility".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_visibility", animatable: true },
        TemplateProp { name: "Visibility Inheritance".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_visibility_inheritance", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Model".as_bytes().to_vec(),
        prop_type_name: "FbxNode".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_null(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "Color".as_bytes().to_vec(), value: PropValue::Vec3([0.8, 0.8, 0.8]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "Size".as_bytes().to_vec(), value: PropValue::Float(100.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "Look".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_enum", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "NodeAttribute".as_bytes().to_vec(),
        prop_type_name: "FbxNull".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_light(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "LightType".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "CastLight".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Color".as_bytes().to_vec(), value: PropValue::Vec3([1.0, 1.0, 1.0]), ptype: "p_color", animatable: true },
        TemplateProp { name: "Intensity".as_bytes().to_vec(), value: PropValue::Float(100.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "Exposure".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "DecayType".as_bytes().to_vec(), value: PropValue::Int(2), ptype: "p_enum", animatable: false },
        TemplateProp { name: "DecayStart".as_bytes().to_vec(), value: PropValue::Float(30.0 * global_scale), ptype: "p_double", animatable: false },
        TemplateProp { name: "CastShadows".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShadowColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_color", animatable: true },
        TemplateProp { name: "AreaLightShape".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "NodeAttribute".as_bytes().to_vec(),
        prop_type_name: "FbxLight".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_camera(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "Color".as_bytes().to_vec(), value: PropValue::Vec3([0.8, 0.8, 0.8]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "Position".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, -50.0]), ptype: "p_vector", animatable: true },
        TemplateProp { name: "UpVector".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 1.0, 0.0]), ptype: "p_vector", animatable: true },
        TemplateProp { name: "InterestPosition".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector", animatable: true },
        TemplateProp { name: "Roll".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_roll", animatable: true },
        TemplateProp { name: "OpticalCenterX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_opticalcenterx", animatable: true },
        TemplateProp { name: "OpticalCenterY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_opticalcentery", animatable: true },
        TemplateProp { name: "BackgroundColor".as_bytes().to_vec(), value: PropValue::Vec3([0.63, 0.63, 0.63]), ptype: "p_color", animatable: true },
        TemplateProp { name: "TurnTable".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "DisplayTurnTableIcon".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "UseMotionBlur".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "UseRealTimeMotionBlur".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Motion Blur Intensity".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "AspectRatioMode".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "AspectWidth".as_bytes().to_vec(), value: PropValue::Float(320.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "AspectHeight".as_bytes().to_vec(), value: PropValue::Float(200.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "PixelAspectRatio".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "FilmOffsetX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmOffsetY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmWidth".as_bytes().to_vec(), value: PropValue::Float(0.816), ptype: "p_double", animatable: false },
        TemplateProp { name: "FilmHeight".as_bytes().to_vec(), value: PropValue::Float(0.612), ptype: "p_double", animatable: false },
        TemplateProp { name: "FilmAspectRatio".as_bytes().to_vec(), value: PropValue::Float(1.3333333333333333), ptype: "p_double", animatable: false },
        TemplateProp { name: "FilmSqueezeRatio".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "FilmFormatIndex".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "PreScale".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmTranslateX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmTranslateY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmRollPivotX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmRollPivotY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmRollValue".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FilmRollOrder".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "ApertureMode".as_bytes().to_vec(), value: PropValue::Int(2), ptype: "p_enum", animatable: false },
        TemplateProp { name: "GateFit".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "FieldOfView".as_bytes().to_vec(), value: PropValue::Float(25.114999771118164), ptype: "p_fov", animatable: true },
        TemplateProp { name: "FieldOfViewX".as_bytes().to_vec(), value: PropValue::Float(40.0), ptype: "p_fov_x", animatable: true },
        TemplateProp { name: "FieldOfViewY".as_bytes().to_vec(), value: PropValue::Float(40.0), ptype: "p_fov_y", animatable: true },
        TemplateProp { name: "FocalLength".as_bytes().to_vec(), value: PropValue::Float(34.89327621672628), ptype: "p_number", animatable: true },
        TemplateProp { name: "CameraFormat".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "UseFrameColor".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FrameColor".as_bytes().to_vec(), value: PropValue::Vec3([0.3, 0.3, 0.3]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "ShowName".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShowInfoOnMoving".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShowGrid".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShowOpticalCenter".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShowAzimut".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShowTimeCode".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ShowAudio".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "AudioColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 1.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "NearPlane".as_bytes().to_vec(), value: PropValue::Float(10.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "FarPlane".as_bytes().to_vec(), value: PropValue::Float(4000.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "AutoComputeClipPanes".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ViewCameraToLookAt".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ViewFrustumNearFarPlane".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ViewFrustumBackPlaneMode".as_bytes().to_vec(), value: PropValue::Int(2), ptype: "p_enum", animatable: false },
        TemplateProp { name: "BackPlaneDistance".as_bytes().to_vec(), value: PropValue::Float(4000.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "BackPlaneDistanceMode".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_enum", animatable: false },
        TemplateProp { name: "ViewFrustumFrontPlaneMode".as_bytes().to_vec(), value: PropValue::Int(2), ptype: "p_enum", animatable: false },
        TemplateProp { name: "FrontPlaneDistance".as_bytes().to_vec(), value: PropValue::Float(10.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FrontPlaneDistanceMode".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_enum", animatable: false },
        TemplateProp { name: "LockMode".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "LockInterestNavigation".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FitImage".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Crop".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Center".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "KeepRatio".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "BackgroundAlphaTreshold".as_bytes().to_vec(), value: PropValue::Float(0.5), ptype: "p_double", animatable: false },
        TemplateProp { name: "ShowBackplate".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "BackPlaneOffsetX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "BackPlaneOffsetY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "BackPlaneRotation".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "BackPlaneScaleX".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "BackPlaneScaleY".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "Background Texture".as_bytes().to_vec(), value: PropValue::None, ptype: "p_object", animatable: false },
        TemplateProp { name: "FrontPlateFitImage".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FrontPlateCrop".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FrontPlateCenter".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FrontPlateKeepRatio".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Foreground Opacity".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "ShowFrontplate".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FrontPlaneOffsetX".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FrontPlaneOffsetY".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FrontPlaneRotation".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FrontPlaneScaleX".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "FrontPlaneScaleY".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "Foreground Texture".as_bytes().to_vec(), value: PropValue::None, ptype: "p_object", animatable: false },
        TemplateProp { name: "DisplaySafeArea".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "DisplaySafeAreaOnRender".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "SafeAreaDisplayStyle".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_enum", animatable: false },
        TemplateProp { name: "SafeAreaAspectRatio".as_bytes().to_vec(), value: PropValue::Float(1.3333333333333333), ptype: "p_double", animatable: false },
        TemplateProp { name: "Use2DMagnifierZoom".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "2D Magnifier Zoom".as_bytes().to_vec(), value: PropValue::Float(100.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "2D Magnifier X".as_bytes().to_vec(), value: PropValue::Float(50.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "2D Magnifier Y".as_bytes().to_vec(), value: PropValue::Float(50.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "CameraProjectionType".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "OrthoZoom".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "UseRealTimeDOFAndAA".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "UseDepthOfField".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FocusSource".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "FocusAngle".as_bytes().to_vec(), value: PropValue::Float(3.5), ptype: "p_double", animatable: false },
        TemplateProp { name: "FocusDistance".as_bytes().to_vec(), value: PropValue::Float(200.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "UseAntialiasing".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "AntialiasingIntensity".as_bytes().to_vec(), value: PropValue::Float(0.77777), ptype: "p_double", animatable: false },
        TemplateProp { name: "AntialiasingMethod".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "UseAccumulationBuffer".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "FrameSamplingCount".as_bytes().to_vec(), value: PropValue::Int(7), ptype: "p_integer", animatable: false },
        TemplateProp { name: "FrameSamplingType".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_enum", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "NodeAttribute".as_bytes().to_vec(),
        prop_type_name: "FbxCamera".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_bone(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![

    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "NodeAttribute".as_bytes().to_vec(),
        prop_type_name: "LimbNode".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_geometry(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "Color".as_bytes().to_vec(), value: PropValue::Vec3([0.8, 0.8, 0.8]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "BBoxMin".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "BBoxMax".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "Primary Visibility".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Casts Shadows".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Receive Shadows".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Geometry".as_bytes().to_vec(),
        prop_type_name: "FbxMesh".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_material(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "ShadingModel".as_bytes().to_vec(), value: PropValue::Str("Phong".into()), ptype: "p_string", animatable: false },
        TemplateProp { name: "MultiLayer".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "EmissiveColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_color", animatable: true },
        TemplateProp { name: "EmissiveFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "AmbientColor".as_bytes().to_vec(), value: PropValue::Vec3([0.2, 0.2, 0.2]), ptype: "p_color", animatable: true },
        TemplateProp { name: "AmbientFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "DiffuseColor".as_bytes().to_vec(), value: PropValue::Vec3([0.8, 0.8, 0.8]), ptype: "p_color", animatable: true },
        TemplateProp { name: "DiffuseFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "TransparentColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_color", animatable: true },
        TemplateProp { name: "TransparencyFactor".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "Opacity".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "NormalMap".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "Bump".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "BumpFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "DisplacementColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "DisplacementFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "VectorDisplacementColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "VectorDisplacementFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "SpecularColor".as_bytes().to_vec(), value: PropValue::Vec3([0.2, 0.2, 0.2]), ptype: "p_color", animatable: true },
        TemplateProp { name: "SpecularFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "Shininess".as_bytes().to_vec(), value: PropValue::Float(20.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "ShininessExponent".as_bytes().to_vec(), value: PropValue::Float(20.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "ReflectionColor".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_color", animatable: true },
        TemplateProp { name: "ReflectionFactor".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_number", animatable: true },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Material".as_bytes().to_vec(),
        prop_type_name: "FbxSurfacePhong".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_texture_file(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "TextureTypeUse".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "AlphaSource".as_bytes().to_vec(), value: PropValue::Int(2), ptype: "p_enum", animatable: false },
        TemplateProp { name: "Texture alpha".as_bytes().to_vec(), value: PropValue::Float(1.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "PremultiplyAlpha".as_bytes().to_vec(), value: PropValue::Bool(true), ptype: "p_bool", animatable: false },
        TemplateProp { name: "CurrentTextureBlendMode".as_bytes().to_vec(), value: PropValue::Int(1), ptype: "p_enum", animatable: false },
        TemplateProp { name: "CurrentMappingType".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "UVSet".as_bytes().to_vec(), value: PropValue::Str("default".into()), ptype: "p_string", animatable: false },
        TemplateProp { name: "WrapModeU".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "WrapModeV".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "UVSwap".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Translation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "Rotation".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "Scaling".as_bytes().to_vec(), value: PropValue::Vec3([1.0, 1.0, 1.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "TextureRotationPivot".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "TextureScalingPivot".as_bytes().to_vec(), value: PropValue::Vec3([0.0, 0.0, 0.0]), ptype: "p_vector_3d", animatable: false },
        TemplateProp { name: "UseMaterial".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "UseMipMap".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Texture".as_bytes().to_vec(),
        prop_type_name: "FbxFileTexture".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_video(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "Width".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_integer", animatable: false },
        TemplateProp { name: "Height".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_integer", animatable: false },
        TemplateProp { name: "Path".as_bytes().to_vec(), value: PropValue::Str("".into()), ptype: "p_string_url", animatable: false },
        TemplateProp { name: "AccessMode".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "StartFrame".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_integer", animatable: false },
        TemplateProp { name: "StopFrame".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_integer", animatable: false },
        TemplateProp { name: "Offset".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_timestamp", animatable: false },
        TemplateProp { name: "PlaySpeed".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "FreeRunning".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Loop".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "InterlaceMode".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "ImageSequence".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "ImageSequenceOffset".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_integer", animatable: false },
        TemplateProp { name: "FrameRate".as_bytes().to_vec(), value: PropValue::Float(0.0), ptype: "p_double", animatable: false },
        TemplateProp { name: "LastFrame".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_integer", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Video".as_bytes().to_vec(),
        prop_type_name: "FbxVideo".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_pose(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![

    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Pose".as_bytes().to_vec(),
        prop_type_name: "".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_deformer(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![

    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "Deformer".as_bytes().to_vec(),
        prop_type_name: "".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_animstack(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "Description".as_bytes().to_vec(), value: PropValue::Str("".into()), ptype: "p_string", animatable: false },
        TemplateProp { name: "LocalStart".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_timestamp", animatable: false },
        TemplateProp { name: "LocalStop".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_timestamp", animatable: false },
        TemplateProp { name: "ReferenceStart".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_timestamp", animatable: false },
        TemplateProp { name: "ReferenceStop".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_timestamp", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "AnimationStack".as_bytes().to_vec(),
        prop_type_name: "FbxAnimStack".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_animlayer(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "Weight".as_bytes().to_vec(), value: PropValue::Float(100.0), ptype: "p_number", animatable: true },
        TemplateProp { name: "Mute".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Solo".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Lock".as_bytes().to_vec(), value: PropValue::Bool(false), ptype: "p_bool", animatable: false },
        TemplateProp { name: "Color".as_bytes().to_vec(), value: PropValue::Vec3([0.8, 0.8, 0.8]), ptype: "p_color_rgb", animatable: false },
        TemplateProp { name: "BlendMode".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "RotationAccumulationMode".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "ScaleAccumulationMode".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_enum", animatable: false },
        TemplateProp { name: "BlendModeBypass".as_bytes().to_vec(), value: PropValue::Int(0), ptype: "p_ulonglong", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "AnimationLayer".as_bytes().to_vec(),
        prop_type_name: "FbxAnimLayer".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_animcurvenode(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![
        TemplateProp { name: "d".as_bytes().to_vec(), value: PropValue::None, ptype: "p_compound", animatable: false },
    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "AnimationCurveNode".as_bytes().to_vec(),
        prop_type_name: "FbxAnimCurveNode".as_bytes().to_vec(), properties, nbr_users, written: false }
}
pub fn fbx_template_def_animcurve(global_scale: f64, override_defaults: &[TemplateProp], nbr_users: i32) -> FbxTemplate {
    let _ = global_scale;
    let mut properties = vec![

    ];
    apply_overrides(&mut properties, override_defaults);
    FbxTemplate { type_name: "AnimationCurve".as_bytes().to_vec(),
        prop_type_name: "".as_bytes().to_vec(), properties, nbr_users, written: false }
}
// ---------- scene data (plain descriptions of bpy data) ----------
#[derive(Clone, Debug, Default)]
pub struct CustomProp {
    pub name: String,
    pub value: CustomValue,
    pub is_rna_runtime: bool,
}
#[derive(Clone, Debug)]
pub enum CustomValue {
    Str(String), Int(i64), Float(f64), List(Vec<f64>), Other(String),
}
impl Default for CustomValue {
    fn default() -> Self { CustomValue::Other(String::new()) }
}

pub fn fbx_data_element_custom_properties(props: &mut FbxElem, custom: &[CustomProp]) {
    for prop in custom {
        if prop.is_rna_runtime {
            continue;
        }
        let name = prop.name.as_bytes();
        match &prop.value {
            CustomValue::Str(s) => elem_props_set(props, "p_string", name,
                &PropValue::Str(s.clone()), false, false, true),
            CustomValue::Int(v) => elem_props_set(props, "p_integer", name,
                &PropValue::Int(*v), false, false, true),
            CustomValue::Float(v) => elem_props_set(props, "p_double", name,
                &PropValue::Float(*v), false, false, true),
            CustomValue::List(list) if list.len() == 3 => elem_props_set(props, "p_vector", name,
                &PropValue::Vec3([list[0], list[1], list[2]]), false, false, true),
            CustomValue::List(list) => elem_props_set(props, "p_string", name,
                &PropValue::Str(format!("{list:?}")), false, false, true),
            CustomValue::Other(s) => elem_props_set(props, "p_string", name,
                &PropValue::Str(s.clone()), false, false, true),
        }
    }
}

pub fn elem_connection(parent: &mut FbxElem, c_type: &[u8], uid_src: i64, uid_dst: i64,
                       prop_dst: Option<&[u8]>) {
    let i = elem_data_single_string(parent, b"C", c_type);
    parent.elems[i].add_int64(uid_src);
    parent.elems[i].add_int64(uid_dst);
    if let Some(prop) = prop_dst {
        parent.elems[i].add_string(prop);
    }
}

#[derive(Clone, Debug, Default)]
pub struct ModelData {
    pub uid: i64,
    pub name: String,
    pub class: String, // Mesh/Light/Camera/LimbNode/Null/...
    pub loc: [f64; 3],
    pub rot_deg: [f64; 3],
    pub scale: [f64; 3],
    pub visible: bool,
    pub parent_uid: Option<i64>,
    pub custom_props: Vec<CustomProp>,
    /// Extra template properties to set (name, ptype, value, animatable).
    pub extra_props: Vec<(String, &'static str, PropValue, bool)>,
}
fn model_element(parent: &mut FbxElem, model: &ModelData, template: Option<&FbxTemplate>) {
    let i = elem_data_single_int64(parent, b"Model", model.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(model.name.as_bytes(), b"Model"));
    elem.add_string(model.class.as_bytes());
    elem_data_single_int32(elem, b"Version", FBX_MODELS_VERSION);
    let props_i = elem_properties(elem);
    let mut state = elem_props_template_init(template);
    let props = &mut elem.elems[props_i];
    elem_props_template_set(&mut state, props, "p_lcl_translation", b"Lcl Translation",
        &PropValue::Vec3(model.loc), true, false);
    elem_props_template_set(&mut state, props, "p_lcl_rotation", b"Lcl Rotation",
        &PropValue::Vec3(model.rot_deg), true, false);
    elem_props_template_set(&mut state, props, "p_lcl_scaling", b"Lcl Scaling",
        &PropValue::Vec3(model.scale), true, false);
    elem_props_template_set(&mut state, props, "p_visibility", b"Visibility",
        &PropValue::Float(if model.visible { 1.0 } else { 0.0 }), true, false);
    for (name, ptype, value, animatable) in &model.extra_props {
        elem_props_template_set(&mut state, props, ptype, name.as_bytes(), value, *animatable, false);
    }
    elem_props_template_finalize(&state, props);
    fbx_data_element_custom_properties(props, &model.custom_props);
}

#[derive(Clone, Debug, Default)]
pub struct NodeAttributeData {
    pub uid: i64,
    pub name: String,
    pub class: String, // Light/Camera/LimbNode/Null
    pub type_flags: String,
    pub props: Vec<(String, &'static str, PropValue, bool)>,
    pub model_uid: i64,
}
fn node_attribute_element(parent: &mut FbxElem, attr: &NodeAttributeData,
                          template: Option<&FbxTemplate>) {
    let i = elem_data_single_int64(parent, b"NodeAttribute", attr.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(attr.name.as_bytes(), b"NodeAttribute"));
    elem.add_string(attr.class.as_bytes());
    if !attr.type_flags.is_empty() {
        elem_data_single_string(elem, b"TypeFlags", attr.type_flags.as_bytes());
    }
    let props_i = elem_properties(elem);
    let mut state = elem_props_template_init(template);
    let props = &mut elem.elems[props_i];
    for (name, ptype, value, animatable) in &attr.props {
        elem_props_template_set(&mut state, props, ptype, name.as_bytes(), value, *animatable, false);
    }
    elem_props_template_finalize(&state, props);
}

/// Empty / armature NodeAttribute (fbx_type custom property selects class).
pub fn fbx_data_empty_elements(parent: &mut FbxElem, uid: i64, name: &str, fbx_type: &str,
                               model_uid: i64, template: Option<&FbxTemplate>,
                               connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let attr = NodeAttributeData {
        uid, name: name.into(), class: fbx_type.into(),
        type_flags: if fbx_type == "Null" { "Null".into() } else { String::new() },
        props: Vec::new(), model_uid,
    };
    node_attribute_element(parent, &attr, template);
    connections.push((b"OO".to_vec(), uid, model_uid, None));
}

#[derive(Clone, Debug, Default)]
pub struct LightData {
    pub attr: NodeAttributeData,
    pub light_type: i32,       // FBX_LIGHT_TYPES value
    pub color: [f64; 3],
    pub intensity: f64,        // already x100
    pub decay_type: i32,
    pub decay_start: f64,
    pub cast_shadow: bool,
    pub shadow_color: [f64; 3],
    pub area_shape: Option<i32>,
    pub spot_inner_deg: Option<f64>,
    pub spot_outer_deg: Option<f64>,
}
pub fn fbx_data_light_elements(parent: &mut FbxElem, lamp: &LightData,
                               template: Option<&FbxTemplate>,
                               connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let mut attr = lamp.attr.clone();
    attr.class = "Light".into();
    attr.type_flags = "Light".into();
    attr.props = vec![
        ("LightType".into(), "p_enum", PropValue::Int(lamp.light_type as i64), false),
        ("CastLight".into(), "p_bool", PropValue::Bool(true), false),
        ("Color".into(), "p_color", PropValue::Vec3(lamp.color), true),
        ("Intensity".into(), "p_number", PropValue::Float(lamp.intensity), true),
        ("DecayType".into(), "p_enum", PropValue::Int(lamp.decay_type as i64), false),
        ("DecayStart".into(), "p_double", PropValue::Float(lamp.decay_start), false),
        ("CastShadows".into(), "p_bool", PropValue::Bool(lamp.cast_shadow), false),
        ("ShadowColor".into(), "p_color", PropValue::Vec3(lamp.shadow_color), true),
    ];
    if let Some(shape) = lamp.area_shape {
        attr.props.push(("AreaLightShape".into(), "p_enum", PropValue::Int(shape as i64), false));
    }
    if let Some(v) = lamp.spot_inner_deg {
        attr.props.push(("InnerAngle".into(), "p_number", PropValue::Float(v), true));
    }
    if let Some(v) = lamp.spot_outer_deg {
        attr.props.push(("OuterAngle".into(), "p_number", PropValue::Float(v), true));
    }
    node_attribute_element(parent, &attr, template);
    connections.push((b"OO".to_vec(), attr.uid, attr.model_uid, None));
}

#[derive(Clone, Debug, Default)]
pub struct CameraData {
    pub attr: NodeAttributeData,
    pub focal_length_mm: f64,
    pub fov_deg: f64,
    pub near_plane: f64,
    pub far_plane: f64,
    pub ortho: bool,
    pub ortho_zoom: f64,
    pub aspect_width: f64,
    pub aspect_height: f64,
    pub film_width_inch: f64,
    pub film_height_inch: f64,
    pub focus_distance: f64,
    pub use_dof: bool,
}
pub fn fbx_data_camera_elements(parent: &mut FbxElem, cam: &CameraData,
                                template: Option<&FbxTemplate>,
                                connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let mut attr = cam.attr.clone();
    attr.class = "Camera".into();
    attr.type_flags = "Camera".into();
    attr.props = vec![
        ("Position".into(), "p_vector", PropValue::Vec3([0.0, 0.0, 0.0]), true),
        ("UpVector".into(), "p_vector", PropValue::Vec3([0.0, 1.0, 0.0]), true),
        ("InterestPosition".into(), "p_vector", PropValue::Vec3([0.0, 0.0, -1.0]), true),
        ("AspectWidth".into(), "p_double", PropValue::Float(cam.aspect_width), false),
        ("AspectHeight".into(), "p_double", PropValue::Float(cam.aspect_height), false),
        ("FilmWidth".into(), "p_double", PropValue::Float(cam.film_width_inch), false),
        ("FilmHeight".into(), "p_double", PropValue::Float(cam.film_height_inch), false),
        ("FieldOfView".into(), "p_fov", PropValue::Float(cam.fov_deg), true),
        ("FocalLength".into(), "p_number", PropValue::Float(cam.focal_length_mm), true),
        ("NearPlane".into(), "p_double", PropValue::Float(cam.near_plane), false),
        ("FarPlane".into(), "p_double", PropValue::Float(cam.far_plane), false),
        ("CameraProjectionType".into(), "p_enum", PropValue::Int(cam.ortho as i64), false),
        ("OrthoZoom".into(), "p_double", PropValue::Float(cam.ortho_zoom), false),
        ("UseDepthOfField".into(), "p_bool", PropValue::Bool(cam.use_dof), false),
        ("FocusDistance".into(), "p_double", PropValue::Float(cam.focus_distance), false),
    ];
    node_attribute_element(parent, &attr, template);
    connections.push((b"OO".to_vec(), attr.uid, attr.model_uid, None));
}

#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub uid: i64,
    pub name: String,
    pub model_uid: i64,
    pub vertices: Vec<f64>,            // flat xyz
    pub polygon_vertex_index: Vec<i32>, // last index of each face is ~index
    pub edges: Vec<i32>,
    pub normals: Vec<f64>,             // per polygon-vertex, flat xyz
    pub binormals: Vec<f64>,
    pub tangents: Vec<f64>,
    pub uv_layers: Vec<(String, Vec<f64>, Vec<i32>)>, // name, flat uv, indices
    pub color_layers: Vec<(String, Vec<f64>, Vec<i32>)>, // flat rgba, indices
    pub material_indices: Vec<i32>,    // per polygon
    pub smoothing: Vec<i32>,           // per polygon (or per edge)
    pub smoothing_by_edge: bool,
    pub creases: Vec<f64>,
    pub custom_props: Vec<CustomProp>,
}
fn layer_element(parent: &mut FbxElem, kind: &[u8], version: i32, name: &str,
                 mapping: &[u8], reference: &[u8]) -> usize {
    let i = elem_empty(parent, kind);
    let elem = &mut parent.elems[i];
    elem_data_single_int32(elem, b"Version", version);
    elem_data_single_string_unicode(elem, b"Name", name);
    elem_data_single_string(elem, b"MappingInformationType", mapping);
    elem_data_single_string(elem, b"ReferenceInformationType", reference);
    i
}
pub fn fbx_data_mesh_elements(parent: &mut FbxElem, mesh: &MeshData,
                              template: Option<&FbxTemplate>,
                              connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let i = elem_data_single_int64(parent, b"Geometry", mesh.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(mesh.name.as_bytes(), b"Geometry"));
    elem.add_string(b"Mesh");
    let props_i = elem_properties(elem);
    {
        let mut state = elem_props_template_init(template);
        let props = &mut elem.elems[props_i];
        elem_props_template_finalize(&state, props);
        let _ = &mut state;
        fbx_data_element_custom_properties(props, &mesh.custom_props);
    }
    elem_data_single_int32(elem, b"GeometryVersion", FBX_GEOMETRY_VERSION);
    elem_data_single_float64_array(elem, b"Vertices", &mesh.vertices);
    elem_data_single_int32_array(elem, b"PolygonVertexIndex", &mesh.polygon_vertex_index);
    if !mesh.edges.is_empty() {
        elem_data_single_int32_array(elem, b"Edges", &mesh.edges);
    }
    let mut layer_index = 0;
    let mut layer_elements: Vec<(Vec<u8>, i32)> = Vec::new();
    if !mesh.normals.is_empty() {
        let li = layer_element(elem, b"LayerElementNormal", FBX_GEOMETRY_NORMAL_VERSION,
                               "", b"ByPolygonVertex", b"Direct");
        elem_data_single_float64_array(&mut elem.elems[li], b"Normals", &mesh.normals);
        layer_elements.push((b"LayerElementNormal".to_vec(), layer_index));
    }
    if !mesh.binormals.is_empty() {
        let li = layer_element(elem, b"LayerElementBinormal", FBX_GEOMETRY_BINORMAL_VERSION,
                               "", b"ByPolygonVertex", b"Direct");
        elem_data_single_float64_array(&mut elem.elems[li], b"Binormals", &mesh.binormals);
        layer_elements.push((b"LayerElementBinormal".to_vec(), layer_index));
    }
    if !mesh.tangents.is_empty() {
        let li = layer_element(elem, b"LayerElementTangent", FBX_GEOMETRY_TANGENT_VERSION,
                               "", b"ByPolygonVertex", b"Direct");
        elem_data_single_float64_array(&mut elem.elems[li], b"Tangents", &mesh.tangents);
        layer_elements.push((b"LayerElementTangent".to_vec(), layer_index));
    }
    if !mesh.smoothing.is_empty() {
        let mapping: &[u8] = if mesh.smoothing_by_edge { b"ByEdge" } else { b"ByPolygon" };
        let li = layer_element(elem, b"LayerElementSmoothing", FBX_GEOMETRY_SMOOTHING_VERSION,
                               "", mapping, b"Direct");
        elem_data_single_int32_array(&mut elem.elems[li], b"Smoothing", &mesh.smoothing);
        layer_elements.push((b"LayerElementSmoothing".to_vec(), layer_index));
    }
    if !mesh.creases.is_empty() {
        let li = layer_element(elem, b"LayerElementEdgeCrease", FBX_GEOMETRY_CREASE_VERSION,
                               "", b"ByEdge", b"Direct");
        elem_data_single_float64_array(&mut elem.elems[li], b"EdgeCrease", &mesh.creases);
        layer_elements.push((b"LayerElementEdgeCrease".to_vec(), layer_index));
    }
    for (name, uvs, indices) in &mesh.uv_layers {
        let li = layer_element(elem, b"LayerElementUV", FBX_GEOMETRY_UV_VERSION,
                               name, b"ByPolygonVertex", b"IndexToDirect");
        elem_data_single_float64_array(&mut elem.elems[li], b"UV", uvs);
        elem_data_single_int32_array(&mut elem.elems[li], b"UVIndex", indices);
        layer_elements.push((b"LayerElementUV".to_vec(), layer_index));
    }
    for (name, colors, indices) in &mesh.color_layers {
        let li = layer_element(elem, b"LayerElementColor", FBX_GEOMETRY_VCOLOR_VERSION,
                               name, b"ByPolygonVertex", b"IndexToDirect");
        elem_data_single_float64_array(&mut elem.elems[li], b"Colors", colors);
        elem_data_single_int32_array(&mut elem.elems[li], b"ColorIndex", indices);
        layer_elements.push((b"LayerElementColor".to_vec(), layer_index));
    }
    if !mesh.material_indices.is_empty() {
        let li = layer_element(elem, b"LayerElementMaterial", FBX_GEOMETRY_MATERIAL_VERSION,
                               "", b"ByPolygon", b"IndexToDirect");
        elem_data_single_int32_array(&mut elem.elems[li], b"Materials", &mesh.material_indices);
        layer_elements.push((b"LayerElementMaterial".to_vec(), layer_index));
    }
    // Layer 0 index table.
    let layer_i = elem_data_single_int32(elem, b"Layer", layer_index);
    let layer = &mut elem.elems[layer_i];
    elem_data_single_int32(layer, b"Version", FBX_GEOMETRY_LAYER_VERSION);
    for (kind, typed_index) in layer_elements {
        let lei = elem_empty(layer, b"LayerElement");
        elem_data_single_string(&mut layer.elems[lei], b"Type", &kind);
        elem_data_single_int32(&mut layer.elems[lei], b"TypedIndex", typed_index);
    }
    layer_index += 1;
    let _ = layer_index;
    connections.push((b"OO".to_vec(), mesh.uid, mesh.model_uid, None));
}

#[derive(Clone, Debug, Default)]
pub struct MaterialData {
    pub uid: i64,
    pub name: String,
    pub model_uids: Vec<i64>,
    pub diffuse: [f64; 3],
    pub diffuse_factor: f64,
    pub specular: [f64; 3],
    pub specular_factor: f64,
    pub shininess: f64,
    pub emissive: [f64; 3],
    pub emissive_factor: f64,
    pub ambient: [f64; 3],
    pub ambient_factor: f64,
    pub transparency_factor: f64,
    pub reflection: [f64; 3],
    pub reflection_factor: f64,
    pub custom_props: Vec<CustomProp>,
    /// (texture uid, FBX property name e.g. "DiffuseColor")
    pub textures: Vec<(i64, String)>,
}
/// Principled BSDF socket -> FBX texture property mapping (upstream table).
pub const PRINCIPLED_TEXTURE_SOCKETS_TO_FBX: &[(&str, &str)] = &[
    ("Base Color", "DiffuseColor"),
    ("Metallic", "ReflectionFactor"),
    ("Roughness", "ShininessExponent"),
    ("IOR", "ReflectionFactor"),
    ("Alpha", "TransparentColor"),
    ("Normal", "NormalMap"),
    ("Emission Color", "EmissiveColor"),
    ("Emission Strength", "EmissiveFactor"),
    ("Specular IOR Level", "SpecularFactor"),
    ("Specular Tint", "SpecularColor"),
];
pub fn fbx_data_material_elements(parent: &mut FbxElem, ma: &MaterialData,
                                  template: Option<&FbxTemplate>,
                                  connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let i = elem_data_single_int64(parent, b"Material", ma.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(ma.name.as_bytes(), b"Material"));
    elem.add_string(b"");
    elem_data_single_int32(elem, b"Version", FBX_MATERIAL_VERSION);
    elem_data_single_string(elem, b"ShadingModel", b"Phong");
    elem_data_single_int32(elem, b"MultiLayer", 0);
    let props_i = elem_properties(elem);
    let mut state = elem_props_template_init(template);
    let props = &mut elem.elems[props_i];
    let sets: &[(&str, &str, PropValue, bool)] = &[
        ("EmissiveColor", "p_color", PropValue::Vec3(ma.emissive), true),
        ("EmissiveFactor", "p_number", PropValue::Float(ma.emissive_factor), true),
        ("AmbientColor", "p_color", PropValue::Vec3(ma.ambient), true),
        ("AmbientFactor", "p_number", PropValue::Float(ma.ambient_factor), true),
        ("DiffuseColor", "p_color", PropValue::Vec3(ma.diffuse), true),
        ("DiffuseFactor", "p_number", PropValue::Float(ma.diffuse_factor), true),
        ("TransparentColor", "p_color", PropValue::Vec3([0.0, 0.0, 0.0]), true),
        ("TransparencyFactor", "p_number", PropValue::Float(ma.transparency_factor), true),
        ("Opacity", "p_number", PropValue::Float(1.0 - ma.transparency_factor), true),
        ("SpecularColor", "p_color", PropValue::Vec3(ma.specular), true),
        ("SpecularFactor", "p_number", PropValue::Float(ma.specular_factor), true),
        ("Shininess", "p_number", PropValue::Float(ma.shininess), true),
        ("ShininessExponent", "p_number", PropValue::Float(ma.shininess), true),
        ("ReflectionColor", "p_color", PropValue::Vec3(ma.reflection), true),
        ("ReflectionFactor", "p_number", PropValue::Float(ma.reflection_factor), true),
    ];
    for (name, ptype, value, animatable) in sets {
        elem_props_template_set(&mut state, props, ptype, name.as_bytes(), value, *animatable, false);
    }
    elem_props_template_finalize(&state, props);
    fbx_data_element_custom_properties(props, &ma.custom_props);
    for model_uid in &ma.model_uids {
        connections.push((b"OO".to_vec(), ma.uid, *model_uid, None));
    }
    for (tex_uid, prop) in &ma.textures {
        connections.push((b"OP".to_vec(), *tex_uid, ma.uid, Some(prop.as_bytes().to_vec())));
    }
}

#[derive(Clone, Debug, Default)]
pub struct TextureData {
    pub uid: i64,
    pub name: String,
    pub filename: String,
    pub relative_filename: String,
    pub uv_set: String,
    pub translation: [f64; 3],
    pub rotation: [f64; 3],
    pub scaling: [f64; 3],
    pub wrap_u_repeat: bool,
    pub wrap_v_repeat: bool,
    pub video_uid: Option<i64>,
}
pub fn fbx_data_texture_file_elements(parent: &mut FbxElem, tex: &TextureData,
                                      template: Option<&FbxTemplate>,
                                      connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let i = elem_data_single_int64(parent, b"Texture", tex.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(tex.name.as_bytes(), b"Texture"));
    elem.add_string(b"");
    elem_data_single_string(elem, b"Type", b"TextureFile");
    elem_data_single_int32(elem, b"Version", FBX_TEXTURE_VERSION);
    elem_data_single_string_unicode(elem, b"TextureName",
        &String::from_utf8_lossy(&fbx_name_class(tex.name.as_bytes(), b"Texture")));
    let props_i = elem_properties(elem);
    let mut state = elem_props_template_init(template);
    let props = &mut elem.elems[props_i];
    elem_props_template_set(&mut state, props, "p_string", b"UVSet",
        &PropValue::Str(tex.uv_set.clone()), false, false);
    elem_props_template_set(&mut state, props, "p_enum", b"WrapModeU",
        &PropValue::Int(if tex.wrap_u_repeat { 0 } else { 1 }), false, false);
    elem_props_template_set(&mut state, props, "p_enum", b"WrapModeV",
        &PropValue::Int(if tex.wrap_v_repeat { 0 } else { 1 }), false, false);
    elem_props_template_set(&mut state, props, "p_vector_3d", b"Translation",
        &PropValue::Vec3(tex.translation), false, false);
    elem_props_template_set(&mut state, props, "p_vector_3d", b"Rotation",
        &PropValue::Vec3(tex.rotation), false, false);
    elem_props_template_set(&mut state, props, "p_vector_3d", b"Scaling",
        &PropValue::Vec3(tex.scaling), false, false);
    elem_props_template_finalize(&state, props);
    elem_data_single_string_unicode(elem, b"FileName", &tex.filename);
    elem_data_single_string_unicode(elem, b"RelativeFilename", &tex.relative_filename);
    elem_data_single_vec_float64(elem, b"ModelUVTranslation", &[0.0, 0.0]);
    elem_data_single_vec_float64(elem, b"ModelUVScaling", &[1.0, 1.0]);
    elem_data_single_string(elem, b"Texture_Alpha_Source", b"None");
    elem_data_single_float64(elem, b"Cropping", 0.0);
    if let Some(video_uid) = tex.video_uid {
        connections.push((b"OO".to_vec(), video_uid, tex.uid, None));
    }
}
fn elem_data_single_vec_float64(parent: &mut FbxElem, name: &[u8], value: &[f64]) -> usize {
    elem_data_vec_float64(parent, name, value)
}

#[derive(Clone, Debug, Default)]
pub struct VideoData {
    pub uid: i64,
    pub name: String,
    pub filename: String,
    pub relative_filename: String,
    pub width: i32,
    pub height: i32,
    pub content: Option<Vec<u8>>, // embedded image bytes
}
pub fn fbx_data_video_elements(parent: &mut FbxElem, vid: &VideoData,
                               template: Option<&FbxTemplate>) {
    let i = elem_data_single_int64(parent, b"Video", vid.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(vid.name.as_bytes(), b"Video"));
    elem.add_string(b"Clip");
    elem_data_single_string(elem, b"Type", b"Clip");
    let props_i = elem_properties(elem);
    let mut state = elem_props_template_init(template);
    let props = &mut elem.elems[props_i];
    elem_props_template_set(&mut state, props, "p_integer", b"Width",
        &PropValue::Int(vid.width as i64), false, false);
    elem_props_template_set(&mut state, props, "p_integer", b"Height",
        &PropValue::Int(vid.height as i64), false, false);
    elem_props_template_set(&mut state, props, "p_string_url", b"Path",
        &PropValue::Str(vid.filename.clone()), false, false);
    elem_props_template_finalize(&state, props);
    elem_data_single_int32(elem, b"UseMipMap", 0);
    elem_data_single_string_unicode(elem, b"Filename", &vid.filename);
    elem_data_single_string_unicode(elem, b"RelativeFilename", &vid.relative_filename);
    if let Some(content) = &vid.content {
        elem_data_single_bytes(elem, b"Content", content);
    }
}

#[derive(Clone, Debug, Default)]
pub struct ShapeData {
    pub uid: i64,           // Geometry shape
    pub deformer_uid: i64,  // Shape deformer
    pub channel_uid: i64,
    pub name: String,
    pub mesh_uid: i64,
    pub indexes: Vec<i32>,
    pub vertices: Vec<f64>,
    pub normals: Vec<f64>,
    pub default_weight: f64,
}
pub fn fbx_data_mesh_shapes_elements(parent: &mut FbxElem, shape: &ShapeData,
                                     connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    // Geometry (shape target)
    let i = elem_data_single_int64(parent, b"Geometry", shape.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(shape.name.as_bytes(), b"Geometry"));
    elem.add_string(b"Shape");
    elem_data_single_int32(elem, b"Version", FBX_GEOMETRY_SHAPE_VERSION);
    elem_data_single_int32_array(elem, b"Indexes", &shape.indexes);
    elem_data_single_float64_array(elem, b"Vertices", &shape.vertices);
    if !shape.normals.is_empty() {
        elem_data_single_float64_array(elem, b"Normals", &shape.normals);
    }
    // Deformer (shape) + SubDeformer (channel)
    let di = elem_data_single_int64(parent, b"Deformer", shape.deformer_uid);
    let deformer = &mut parent.elems[di];
    deformer.add_string(&fbx_name_class(shape.name.as_bytes(), b"Deformer"));
    deformer.add_string(b"BlendShape");
    elem_data_single_int32(deformer, b"Version", FBX_DEFORMER_SHAPE_VERSION);
    let ci = elem_data_single_int64(parent, b"Deformer", shape.channel_uid);
    let channel = &mut parent.elems[ci];
    channel.add_string(&fbx_name_class(shape.name.as_bytes(), b"SubDeformer"));
    channel.add_string(b"BlendShapeChannel");
    elem_data_single_int32(channel, b"Version", FBX_DEFORMER_SHAPECHANNEL_VERSION);
    elem_data_single_float64(channel, b"DeformPercent", shape.default_weight * 100.0);
    let props_i = elem_properties(channel);
    elem_props_set(&mut channel.elems[props_i], "p_number", b"DeformPercent",
                   &PropValue::Float(shape.default_weight * 100.0), true, false, false);
    connections.push((b"OO".to_vec(), shape.deformer_uid, shape.mesh_uid, None));
    connections.push((b"OO".to_vec(), shape.channel_uid, shape.deformer_uid, None));
    connections.push((b"OO".to_vec(), shape.uid, shape.channel_uid, None));
}

#[derive(Clone, Debug, Default)]
pub struct ClusterData {
    pub uid: i64,
    pub bone_uid: i64,
    pub indexes: Vec<i32>,
    pub weights: Vec<f64>,
    pub transform: [f64; 16],      // column-major
    pub transform_link: [f64; 16],
}
#[derive(Clone, Debug, Default)]
pub struct SkinData {
    pub uid: i64,
    pub mesh_uid: i64,
    pub clusters: Vec<ClusterData>,
}
pub fn fbx_data_skin_elements(parent: &mut FbxElem, skin: &SkinData,
                              connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let i = elem_data_single_int64(parent, b"Deformer", skin.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(b"", b"Deformer"));
    elem.add_string(b"Skin");
    elem_data_single_int32(elem, b"Version", FBX_DEFORMER_SKIN_VERSION);
    elem_data_single_float64(elem, b"Link_DeformAcuracy", 50.0);
    elem_data_single_string(elem, b"SkinningType", b"Linear");
    connections.push((b"OO".to_vec(), skin.uid, skin.mesh_uid, None));
    for cluster in &skin.clusters {
        let ci = elem_data_single_int64(parent, b"Deformer", cluster.uid);
        let celem = &mut parent.elems[ci];
        celem.add_string(&fbx_name_class(b"", b"SubDeformer"));
        celem.add_string(b"Cluster");
        elem_data_single_int32(celem, b"Version", FBX_DEFORMER_CLUSTER_VERSION);
        elem_data_single_string(celem, b"UserData", b"");
        elem_data_single_string(celem, b"Mode", b"TotalOne");
        elem_data_single_int32_array(celem, b"Indexes", &cluster.indexes);
        elem_data_single_float64_array(celem, b"Weights", &cluster.weights);
        elem_data_single_float64_array(celem, b"Transform", &cluster.transform);
        elem_data_single_float64_array(celem, b"TransformLink", &cluster.transform_link);
        connections.push((b"OO".to_vec(), cluster.uid, skin.uid, None));
        connections.push((b"OO".to_vec(), cluster.bone_uid, cluster.uid, None));
    }
}

#[derive(Clone, Debug, Default)]
pub struct BindPoseData {
    pub uid: i64,
    pub nodes: Vec<(i64, [f64; 16])>, // (model uid, column-major matrix)
}
pub fn fbx_data_bindpose_element(parent: &mut FbxElem, pose: &BindPoseData) {
    let i = elem_data_single_int64(parent, b"Pose", pose.uid);
    let elem = &mut parent.elems[i];
    elem.add_string(&fbx_name_class(b"BindPose", b"Pose"));
    elem.add_string(b"BindPose");
    elem_data_single_string(elem, b"Type", b"BindPose");
    elem_data_single_int32(elem, b"Version", FBX_POSE_BIND_VERSION);
    elem_data_single_int32(elem, b"NbPoseNodes", pose.nodes.len() as i32);
    for (node_uid, matrix) in &pose.nodes {
        let ni = elem_empty(elem, b"PoseNode");
        elem_data_single_int64(&mut elem.elems[ni], b"Node", *node_uid);
        elem_data_single_float64_array(&mut elem.elems[ni], b"Matrix", matrix);
    }
}

#[derive(Clone, Debug, Default)]
pub struct BoneData {
    pub model: ModelData,
    pub attr_uid: i64,
    pub size: f64,
    pub is_leaf: bool,
}
pub fn fbx_data_armature_elements(parent: &mut FbxElem, bones: &[BoneData],
                                  model_template: Option<&FbxTemplate>,
                                  bone_template: Option<&FbxTemplate>,
                                  connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    for bone in bones {
        let attr = NodeAttributeData {
            uid: bone.attr_uid, name: bone.model.name.clone(),
            class: "LimbNode".into(), type_flags: "Skeleton".into(),
            props: vec![("Size".into(), "p_double", PropValue::Float(bone.size), false)],
            model_uid: bone.model.uid,
        };
        node_attribute_element(parent, &attr, bone_template);
        connections.push((b"OO".to_vec(), bone.attr_uid, bone.model.uid, None));
        let mut model = bone.model.clone();
        model.class = "LimbNode".into();
        model_element(parent, &model, model_template);
        if let Some(parent_uid) = model.parent_uid {
            connections.push((b"OO".to_vec(), model.uid, parent_uid, None));
        }
    }
}
/// Leaf bones are plain LimbNode models appended at chain ends.
pub fn fbx_data_leaf_bone_elements(parent: &mut FbxElem, leaves: &[BoneData],
                                   model_template: Option<&FbxTemplate>,
                                   bone_template: Option<&FbxTemplate>,
                                   connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    fbx_data_armature_elements(parent, leaves, model_template, bone_template, connections);
}

pub fn fbx_data_object_elements(parent: &mut FbxElem, model: &ModelData,
                                template: Option<&FbxTemplate>,
                                connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    model_element(parent, model, template);
    connections.push((b"OO".to_vec(), model.uid,
                      model.parent_uid.unwrap_or(0), None));
}

// ---------- animation ----------
#[derive(Clone, Debug, Default)]
pub struct AnimCurveData {
    pub uid: i64,
    pub item: String, // e.g. "d|X"
    pub default: f64,
    pub times_ktime: Vec<i64>,
    pub values: Vec<f64>,
}
#[derive(Clone, Debug, Default)]
pub struct AnimCurveNodeData {
    pub uid: i64,
    pub name: String,
    pub group: String,  // e.g. "Lcl Translation"
    pub gname: String,  // e.g. "T"
    pub target_uid: i64,
    pub curves: Vec<AnimCurveData>,
}
#[derive(Clone, Debug, Default)]
pub struct AnimStackData {
    pub uid: i64,
    pub layer_uid: i64,
    pub name: String,
    pub start_ktime: i64,
    pub stop_ktime: i64,
    pub nodes: Vec<AnimCurveNodeData>,
}
pub fn fbx_data_animation_elements(parent: &mut FbxElem, stacks: &[AnimStackData],
                                   templates: &HashMap<&str, FbxTemplate>,
                                   connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    for stack in stacks {
        let i = elem_data_single_int64(parent, b"AnimationStack", stack.uid);
        let elem = &mut parent.elems[i];
        elem.add_string(&fbx_name_class(stack.name.as_bytes(), b"AnimStack"));
        elem.add_string(b"");
        let props_i = elem_properties(elem);
        let mut state = elem_props_template_init(templates.get("animstack"));
        let props = &mut elem.elems[props_i];
        elem_props_template_set(&mut state, props, "p_timestamp", b"LocalStart",
            &PropValue::Int(stack.start_ktime), false, false);
        elem_props_template_set(&mut state, props, "p_timestamp", b"LocalStop",
            &PropValue::Int(stack.stop_ktime), false, false);
        elem_props_template_set(&mut state, props, "p_timestamp", b"ReferenceStart",
            &PropValue::Int(stack.start_ktime), false, false);
        elem_props_template_set(&mut state, props, "p_timestamp", b"ReferenceStop",
            &PropValue::Int(stack.stop_ktime), false, false);
        elem_props_template_finalize(&state, props);

        let li = elem_data_single_int64(parent, b"AnimationLayer", stack.layer_uid);
        let layer = &mut parent.elems[li];
        layer.add_string(&fbx_name_class(b"BaseLayer", b"AnimLayer"));
        layer.add_string(b"");
        let lprops_i = elem_properties(layer);
        let mut lstate = elem_props_template_init(templates.get("animlayer"));
        elem_props_template_finalize(&lstate, &mut layer.elems[lprops_i]);
        let _ = &mut lstate;
        connections.push((b"OO".to_vec(), stack.layer_uid, stack.uid, None));

        for node in &stack.nodes {
            let ni = elem_data_single_int64(parent, b"AnimationCurveNode", node.uid);
            let nelem = &mut parent.elems[ni];
            nelem.add_string(&fbx_name_class(node.name.as_bytes(), b"AnimCurveNode"));
            nelem.add_string(b"");
            let nprops_i = elem_properties(nelem);
            let nprops = &mut nelem.elems[nprops_i];
            let cmpd = elem_props_compound(nprops, b"d", false);
            for curve in &node.curves {
                let item = curve.item.strip_prefix("d|").unwrap_or(&curve.item);
                elem_props_compound_set(nprops, &cmpd, "p_number", item.as_bytes(),
                    &PropValue::Float(curve.default), true, true, false);
            }
            connections.push((b"OO".to_vec(), node.uid, stack.layer_uid, None));
            connections.push((b"OP".to_vec(), node.uid, node.target_uid,
                              Some(node.group.as_bytes().to_vec())));
            for curve in &node.curves {
                let ci = elem_data_single_int64(parent, b"AnimationCurve", curve.uid);
                let celem = &mut parent.elems[ci];
                celem.add_string(&fbx_name_class(b"", b"AnimCurve"));
                celem.add_string(b"");
                elem_data_single_float64(celem, b"Default", curve.default);
                elem_data_single_int32(celem, b"KeyVer", FBX_ANIM_KEY_VERSION);
                elem_data_single_int64_array(celem, b"KeyTime", &curve.times_ktime);
                elem_data_single_float32_array(celem, b"KeyValueFloat",
                    &curve.values.iter().map(|v| *v as f32).collect::<Vec<_>>());
                // KeyAttr flags: cubic, auto, tangent break etc. (upstream
                // writes per-key attribute arrays; constant form here).
                elem_data_single_int32_array(celem, b"KeyAttrFlags", &[0x00000408]);
                elem_data_single_float32_array(celem, b"KeyAttrDataFloat",
                    &[0.0, 0.0, 0.0, 0.0]);
                elem_data_single_int32_array(celem, b"KeyAttrRefCount",
                    &[curve.times_ktime.len() as i32]);
                connections.push((b"OP".to_vec(), curve.uid, node.uid,
                                  Some(curve.item.as_bytes().to_vec())));
            }
        }
    }
}

// ---------- header / documents / definitions / takes ----------
#[derive(Clone, Debug)]
pub struct HeaderData {
    pub app_vendor: String,
    pub app_name: String,
    pub app_version: String,
    pub addon_version: (u32, u32, u32),
    pub blend_filepath: String,
    /// (year, month, day, hour, minute, second, microsecond)
    pub time: (i32, i32, i32, i32, i32, i32, i32),
    pub scene_name: String,
    pub up_axis: (i32, i32),
    pub front_axis: (i32, i32),
    pub coord_axis: (i32, i32),
    pub unit_scale: f64,
    pub fps: f64,
}
impl Default for HeaderData {
    fn default() -> Self {
        Self {
            app_vendor: "Blender Foundation".into(),
            app_name: "Blender (stable FBX IO)".into(),
            app_version: String::new(),
            addon_version: (5, 15, 0),
            blend_filepath: String::new(),
            time: (1970, 1, 1, 10, 0, 0, 0),
            scene_name: "Scene".into(),
            up_axis: (2, 1), front_axis: (1, -1), coord_axis: (0, 1),
            unit_scale: 1.0,
            fps: 24.0,
        }
    }
}
pub const FBX_FRAMERATES: &[(f64, i32)] = &[
    (-1.0, 14), (120.0, 1), (100.0, 2), (60.0, 3), (50.0, 4), (48.0, 5),
    (30.0, 6), (30.0, 7), (30.0 / 1.001, 9), (30.0 / 1.001, 8),
    (25.0, 10), (24.0, 11), (24.0 / 1.001, 13), (96.0, 15), (72.0, 16),
    (60.0 / 1.001, 17), (120.0 / 1.001, 18),
];
fn similar_values(v1: f64, v2: f64) -> bool {
    v1 == v2 || (v1 - v2).abs() / v1.abs().max(v2.abs()) <= 1e-6
}
pub fn fbx_header_elements(root: &mut FbxElem, data: &HeaderData) {
    let creator = format!("{} - {} - {}.{}.{}", data.app_name, data.app_version,
                          data.addon_version.0, data.addon_version.1, data.addon_version.2);
    let hi = elem_empty(root, b"FBXHeaderExtension");
    let header = &mut root.elems[hi];
    elem_data_single_int32(header, b"FBXHeaderVersion", FBX_HEADER_VERSION);
    elem_data_single_int32(header, b"FBXVersion", FBX_VERSION as i32);
    elem_data_single_int32(header, b"EncryptionType", 0);
    let (y, mo, d, h, mi, s, us) = data.time;
    let ti = elem_empty(header, b"CreationTimeStamp");
    let ts = &mut header.elems[ti];
    elem_data_single_int32(ts, b"Version", 1000);
    elem_data_single_int32(ts, b"Year", y);
    elem_data_single_int32(ts, b"Month", mo);
    elem_data_single_int32(ts, b"Day", d);
    elem_data_single_int32(ts, b"Hour", h);
    elem_data_single_int32(ts, b"Minute", mi);
    elem_data_single_int32(ts, b"Second", s);
    elem_data_single_int32(ts, b"Millisecond", us / 1000);
    elem_data_single_string_unicode(header, b"Creator", &creator);
    let si = elem_data_single_string(header, b"SceneInfo",
                                     &fbx_name_class(b"GlobalInfo", b"SceneInfo"));
    let scene_info = &mut header.elems[si];
    scene_info.add_string(b"UserData");
    elem_data_single_string(scene_info, b"Type", b"UserData");
    elem_data_single_int32(scene_info, b"Version", FBX_SCENEINFO_VERSION);
    let mdi = elem_empty(scene_info, b"MetaData");
    let meta = &mut scene_info.elems[mdi];
    elem_data_single_int32(meta, b"Version", FBX_SCENEINFO_VERSION);
    for field in [b"Title".as_slice(), b"Subject", b"Author", b"Keywords", b"Revision", b"Comment"] {
        elem_data_single_string(meta, field, b"");
    }
    let props_i = elem_properties(scene_info);
    let props = &mut scene_info.elems[props_i];
    elem_props_set(props, "p_string_url", b"DocumentUrl",
                   &PropValue::Str("/foobar.fbx".into()), false, false, false);
    elem_props_set(props, "p_string_url", b"SrcDocumentUrl",
                   &PropValue::Str("/foobar.fbx".into()), false, false, false);
    let original = elem_props_compound(props, b"Original", false);
    elem_props_compound_set(props, &original, "p_string", b"ApplicationVendor",
        &PropValue::Str(data.app_vendor.clone()), false, false, false);
    elem_props_compound_set(props, &original, "p_string", b"ApplicationName",
        &PropValue::Str(data.app_name.clone()), false, false, false);
    elem_props_compound_set(props, &original, "p_string", b"ApplicationVersion",
        &PropValue::Str(data.app_version.clone()), false, false, false);
    elem_props_compound_set(props, &original, "p_datetime", b"DateTime_GMT",
        &PropValue::Str("01/01/1970 00:00:00.000".into()), false, false, false);
    elem_props_compound_set(props, &original, "p_string", b"FileName",
        &PropValue::Str("/foobar.fbx".into()), false, false, false);
    let lastsaved = elem_props_compound(props, b"LastSaved", false);
    elem_props_compound_set(props, &lastsaved, "p_string", b"ApplicationVendor",
        &PropValue::Str(data.app_vendor.clone()), false, false, false);
    elem_props_compound_set(props, &lastsaved, "p_string", b"ApplicationName",
        &PropValue::Str(data.app_name.clone()), false, false, false);
    elem_props_compound_set(props, &lastsaved, "p_string", b"ApplicationVersion",
        &PropValue::Str(data.app_version.clone()), false, false, false);
    elem_props_compound_set(props, &lastsaved, "p_datetime", b"DateTime_GMT",
        &PropValue::Str("01/01/1970 00:00:00.000".into()), false, false, false);
    elem_props_compound_set(props, &original, "p_string", b"ApplicationNativeFile",
        &PropValue::Str(data.blend_filepath.clone()), false, false, false);

    elem_data_single_bytes(root, b"FileId", b"FooBar");
    elem_data_single_string_unicode(root, b"CreationTime",
        &format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}:{:03}", us * 1000));
    elem_data_single_string_unicode(root, b"Creator", &creator);

    let gi = elem_empty(root, b"GlobalSettings");
    let global = &mut root.elems[gi];
    elem_data_single_int32(global, b"Version", 1000);
    let props_i = elem_properties(global);
    let props = &mut global.elems[props_i];
    let int_prop = |props: &mut FbxElem, name: &[u8], v: i32| {
        elem_props_set(props, "p_integer", name, &PropValue::Int(v as i64), false, false, false);
    };
    int_prop(props, b"UpAxis", data.up_axis.0);
    int_prop(props, b"UpAxisSign", data.up_axis.1);
    int_prop(props, b"FrontAxis", data.front_axis.0);
    int_prop(props, b"FrontAxisSign", data.front_axis.1);
    int_prop(props, b"CoordAxis", data.coord_axis.0);
    int_prop(props, b"CoordAxisSign", data.coord_axis.1);
    int_prop(props, b"OriginalUpAxis", -1);
    int_prop(props, b"OriginalUpAxisSign", 1);
    elem_props_set(props, "p_double", b"UnitScaleFactor",
                   &PropValue::Float(data.unit_scale), false, false, false);
    elem_props_set(props, "p_double", b"OriginalUnitScaleFactor",
                   &PropValue::Float(data.unit_scale), false, false, false);
    elem_props_set(props, "p_color_rgb", b"AmbientColor",
                   &PropValue::Vec3([0.0, 0.0, 0.0]), false, false, false);
    elem_props_set(props, "p_string", b"DefaultCamera",
                   &PropValue::Str("Producer Perspective".into()), false, false, false);
    let (mut fbx_fps, mut fbx_fps_mode) = (data.fps, FBX_FRAMERATES[0].1);
    for (ref_fps, mode) in FBX_FRAMERATES {
        if similar_values(data.fps, *ref_fps) {
            fbx_fps = *ref_fps;
            fbx_fps_mode = *mode;
            break;
        }
    }
    elem_props_set(props, "p_enum", b"TimeMode",
                   &PropValue::Int(fbx_fps_mode as i64), false, false, false);
    elem_props_set(props, "p_timestamp", b"TimeSpanStart",
                   &PropValue::Int(0), false, false, false);
    elem_props_set(props, "p_timestamp", b"TimeSpanStop",
                   &PropValue::Int(FBX_KTIME), false, false, false);
    elem_props_set(props, "p_double", b"CustomFrameRate",
                   &PropValue::Float(fbx_fps), false, false, false);
}

pub fn fbx_documents_elements(root: &mut FbxElem, scene_name: &str, doc_uid: i64) {
    let di = elem_empty(root, b"Documents");
    let docs = &mut root.elems[di];
    elem_data_single_int32(docs, b"Count", 1);
    let i = elem_data_single_int64(docs, b"Document", doc_uid);
    let doc = &mut docs.elems[i];
    doc.add_string_unicode(scene_name);
    doc.add_string_unicode(scene_name);
    let props_i = elem_properties(doc);
    let props = &mut doc.elems[props_i];
    elem_props_set(props, "p_object", b"SourceObject", &PropValue::None, false, false, false);
    elem_props_set(props, "p_string", b"ActiveAnimStackName",
                   &PropValue::Str(String::new()), false, false, false);
    elem_data_single_int64(doc, b"RootNode", 0);
}
pub fn fbx_references_elements(root: &mut FbxElem) {
    elem_empty(root, b"References");
}
pub fn fbx_definitions_elements(root: &mut FbxElem, templates: &mut [FbxTemplate],
                                templates_users: i32) {
    let di = elem_empty(root, b"Definitions");
    let definitions = &mut root.elems[di];
    elem_data_single_int32(definitions, b"Version", FBX_TEMPLATES_VERSION);
    elem_data_single_int32(definitions, b"Count", templates_users);
    fbx_templates_generate(definitions, templates);
}
pub fn fbx_connections_elements(root: &mut FbxElem,
                                connections: &[(Vec<u8>, i64, i64, Option<Vec<u8>>)]) {
    let ci = elem_empty(root, b"Connections");
    let elem = &mut root.elems[ci];
    for (c_type, src, dst, prop) in connections {
        elem_connection(elem, c_type, *src, *dst, prop.as_deref());
    }
}
pub fn fbx_takes_elements(root: &mut FbxElem, stacks: &[AnimStackData]) {
    let ti = elem_empty(root, b"Takes");
    let takes = &mut root.elems[ti];
    elem_data_single_string(takes, b"Current", b"");
    for stack in stacks {
        let name = stack.name.as_bytes();
        let i = elem_data_single_string(takes, b"Take", name);
        let take = &mut takes.elems[i];
        let mut filename = name.to_vec();
        filename.extend_from_slice(b".tak");
        elem_data_single_string(take, b"FileName", &filename);
        let li = elem_data_single_int64(take, b"LocalTime", stack.start_ktime);
        take.elems[li].add_int64(stack.stop_ktime);
        let ri = elem_data_single_int64(take, b"ReferenceTime", stack.start_ktime);
        take.elems[ri].add_int64(stack.stop_ktime);
    }
}

// ---------- whole-scene assembly ----------
#[derive(Default)]
pub struct SceneData {
    pub header: HeaderData,
    pub doc_uid: i64,
    pub global_scale: f64,
    pub models: Vec<ModelData>,
    pub empties: Vec<(i64, String, String, i64)>, // uid, name, fbx_type, model uid
    pub lights: Vec<LightData>,
    pub cameras: Vec<CameraData>,
    pub meshes: Vec<MeshData>,
    pub shapes: Vec<ShapeData>,
    pub skins: Vec<SkinData>,
    pub bind_poses: Vec<BindPoseData>,
    pub bones: Vec<BoneData>,
    pub leaf_bones: Vec<BoneData>,
    pub materials: Vec<MaterialData>,
    pub textures: Vec<TextureData>,
    pub videos: Vec<VideoData>,
    pub anim_stacks: Vec<AnimStackData>,
}
pub fn build_templates(scene: &SceneData) -> (Vec<FbxTemplate>, HashMap<&'static str, FbxTemplate>) {
    let gs = scene.global_scale;
    let mut by_name: HashMap<&'static str, FbxTemplate> = HashMap::new();
    let mut add = |name: &'static str, t: FbxTemplate, by_name: &mut HashMap<&'static str, FbxTemplate>| {
        by_name.insert(name, t);
    };
    add("globalsettings", fbx_template_def_globalsettings(gs, &[], 1), &mut by_name);
    add("model", fbx_template_def_model(gs, &[], scene.models.len() as i32), &mut by_name);
    add("null", fbx_template_def_null(gs, &[], scene.empties.len() as i32), &mut by_name);
    add("light", fbx_template_def_light(gs, &[], scene.lights.len() as i32), &mut by_name);
    add("camera", fbx_template_def_camera(gs, &[], scene.cameras.len() as i32), &mut by_name);
    add("bone", fbx_template_def_bone(gs, &[], (scene.bones.len() + scene.leaf_bones.len()) as i32), &mut by_name);
    add("geometry", fbx_template_def_geometry(gs, &[], scene.meshes.len() as i32), &mut by_name);
    add("material", fbx_template_def_material(gs, &[], scene.materials.len() as i32), &mut by_name);
    add("texture", fbx_template_def_texture_file(gs, &[], scene.textures.len() as i32), &mut by_name);
    add("video", fbx_template_def_video(gs, &[], scene.videos.len() as i32), &mut by_name);
    add("pose", fbx_template_def_pose(gs, &[], scene.bind_poses.len() as i32), &mut by_name);
    add("deformer", fbx_template_def_deformer(gs, &[],
        (scene.skins.len() + scene.shapes.len()) as i32), &mut by_name);
    add("animstack", fbx_template_def_animstack(gs, &[], scene.anim_stacks.len() as i32), &mut by_name);
    add("animlayer", fbx_template_def_animlayer(gs, &[], scene.anim_stacks.len() as i32), &mut by_name);
    add("animcurvenode", fbx_template_def_animcurvenode(gs, &[], 0), &mut by_name);
    add("animcurve", fbx_template_def_animcurve(gs, &[], 0), &mut by_name);
    let list: Vec<FbxTemplate> = by_name.values().cloned().collect();
    (list, by_name)
}

/// Build the full FBX element tree (root id empty) in upstream order:
/// header, documents, references, definitions, objects, connections, takes.
pub fn fbx_objects_elements(root: &mut FbxElem, scene: &SceneData,
                            templates: &HashMap<&str, FbxTemplate>,
                            connections: &mut Vec<(Vec<u8>, i64, i64, Option<Vec<u8>>)>) {
    let oi = elem_empty(root, b"Objects");
    let objects = &mut root.elems[oi];
    for (uid, name, fbx_type, model_uid) in &scene.empties {
        fbx_data_empty_elements(objects, *uid, name, fbx_type, *model_uid,
                                templates.get("null"), connections);
    }
    for lamp in &scene.lights {
        fbx_data_light_elements(objects, lamp, templates.get("light"), connections);
    }
    for cam in &scene.cameras {
        fbx_data_camera_elements(objects, cam, templates.get("camera"), connections);
    }
    for mesh in &scene.meshes {
        fbx_data_mesh_elements(objects, mesh, templates.get("geometry"), connections);
    }
    for shape in &scene.shapes {
        fbx_data_mesh_shapes_elements(objects, shape, connections);
    }
    for skin in &scene.skins {
        fbx_data_skin_elements(objects, skin, connections);
    }
    for pose in &scene.bind_poses {
        fbx_data_bindpose_element(objects, pose);
    }
    for model in &scene.models {
        fbx_data_object_elements(objects, model, templates.get("model"), connections);
    }
    fbx_data_armature_elements(objects, &scene.bones, templates.get("model"),
                               templates.get("bone"), connections);
    if !scene.leaf_bones.is_empty() {
        fbx_data_leaf_bone_elements(objects, &scene.leaf_bones, templates.get("model"),
                                    templates.get("bone"), connections);
    }
    for ma in &scene.materials {
        fbx_data_material_elements(objects, ma, templates.get("material"), connections);
    }
    for tex in &scene.textures {
        fbx_data_texture_file_elements(objects, tex, templates.get("texture"), connections);
    }
    for vid in &scene.videos {
        fbx_data_video_elements(objects, vid, templates.get("video"));
    }
    fbx_data_animation_elements(objects, &scene.anim_stacks, templates, connections);
}

pub fn build_fbx_root(scene: &SceneData) -> FbxElem {
    let (mut templates, by_name) = build_templates(scene);
    let templates_users: i32 = templates.iter().map(|t| t.nbr_users).sum();
    let mut root = FbxElem::new(b"");
    fbx_header_elements(&mut root, &scene.header);
    fbx_documents_elements(&mut root, &scene.header.scene_name, scene.doc_uid);
    fbx_references_elements(&mut root);
    // Definitions first (marks chosen templates written), but element
    // generation needs the same written flags: generate into a scratch
    // definitions element, then rebuild by_name from the mutated list.
    let mut by_name = by_name;
    {
        let mut scratch = FbxElem::new(b"");
        fbx_definitions_elements(&mut scratch, &mut templates, templates_users);
        root.elems.extend(scratch.elems);
    }
    for t in &templates {
        for (name, entry) in by_name.iter_mut() {
            if entry.type_name == t.type_name && entry.prop_type_name == t.prop_type_name {
                entry.written = t.written;
                let _ = name;
            }
        }
    }
    let mut connections = Vec::new();
    fbx_objects_elements(&mut root, scene, &by_name, &mut connections);
    fbx_connections_elements(&mut root, &connections);
    fbx_takes_elements(&mut root, &scene.anim_stacks);
    root
}

// ---------- save planning ----------
#[derive(Clone, Debug)]
pub struct SaveOptions {
    pub filepath: String,
    pub global_scale: f64,
    pub apply_unit_scale: bool,
    pub apply_scale_options: String, // FBX_SCALE_NONE/UNITS/CUSTOM/ALL
    pub axis_up: String,
    pub axis_forward: String,
    pub object_types: Vec<String>,
    pub use_mesh_modifiers: bool,
    pub mesh_smooth_type: String,
    pub use_subsurf: bool,
    pub use_armature_deform_only: bool,
    pub bake_anim: bool,
    pub bake_anim_use_all_bones: bool,
    pub bake_anim_use_nla_strips: bool,
    pub bake_anim_use_all_actions: bool,
    pub bake_anim_step: f64,
    pub bake_anim_simplify_factor: f64,
    pub bake_anim_force_startend_keying: bool,
    pub add_leaf_bones: bool,
    pub primary_bone_axis: String,
    pub secondary_bone_axis: String,
    pub use_metadata: bool,
    pub path_mode: String,
    pub use_mesh_edges: bool,
    pub use_tspace: bool,
    pub use_triangles: bool,
    pub embed_textures: bool,
    pub use_custom_props: bool,
    pub bake_space_transform: bool,
    pub armature_nodetype: String,
    pub colors_type: String,
    pub prioritize_active_color: bool,
}
impl Default for SaveOptions {
    fn default() -> Self {
        // save_single defaults
        Self {
            filepath: String::new(), global_scale: 1.0, apply_unit_scale: false,
            apply_scale_options: "FBX_SCALE_NONE".into(),
            axis_up: "Z".into(), axis_forward: "Y".into(),
            object_types: ["EMPTY", "CAMERA", "LIGHT", "ARMATURE", "MESH", "OTHER"]
                .iter().map(|s| s.to_string()).collect(),
            use_mesh_modifiers: true, mesh_smooth_type: "FACE".into(),
            use_subsurf: false, use_armature_deform_only: false,
            bake_anim: true, bake_anim_use_all_bones: true,
            bake_anim_use_nla_strips: true, bake_anim_use_all_actions: true,
            bake_anim_step: 1.0, bake_anim_simplify_factor: 1.0,
            bake_anim_force_startend_keying: true, add_leaf_bones: false,
            primary_bone_axis: "Y".into(), secondary_bone_axis: "X".into(),
            use_metadata: true, path_mode: "AUTO".into(),
            use_mesh_edges: true, use_tspace: true, use_triangles: false,
            embed_textures: false, use_custom_props: false,
            bake_space_transform: false, armature_nodetype: "NULL".into(),
            colors_type: "SRGB".into(), prioritize_active_color: false,
        }
    }
}
pub fn defaults_unity3d() -> SaveOptions {
    SaveOptions {
        axis_up: "Y".into(), axis_forward: "-Z".into(),
        bake_space_transform: false,
        object_types: ["ARMATURE", "EMPTY", "MESH", "OTHER"].iter().map(|s| s.to_string()).collect(),
        use_mesh_modifiers: true, use_mesh_edges: false,
        mesh_smooth_type: "FACE".into(), colors_type: "SRGB".into(),
        use_subsurf: false, use_tspace: false, use_triangles: false,
        use_armature_deform_only: true, use_custom_props: true,
        bake_anim: true, bake_anim_simplify_factor: 1.0, bake_anim_step: 1.0,
        bake_anim_use_nla_strips: true, bake_anim_use_all_actions: true,
        add_leaf_bones: false, primary_bone_axis: "Y".into(),
        secondary_bone_axis: "X".into(), path_mode: "AUTO".into(),
        embed_textures: false,
        ..SaveOptions::default()
    }
}

/// Resolved scaling: (global matrix scale factor, FBX unit_scale).
pub fn resolve_scaling(options: &SaveOptions, unit_system: &str, scale_length: f64)
    -> (f64, f64)
{
    let mut unit_scale = if options.apply_unit_scale {
        if unit_system == "NONE" { 100.0 } else { 100.0 * scale_length }
    } else {
        100.0
    };
    let matrix_scale = match options.apply_scale_options.as_str() {
        "FBX_SCALE_NONE" => {
            let s = unit_scale * options.global_scale;
            unit_scale = 1.0;
            s
        }
        "FBX_SCALE_UNITS" => options.global_scale,
        "FBX_SCALE_CUSTOM" => {
            let s = unit_scale;
            unit_scale = options.global_scale;
            s
        }
        _ => {
            // FBX_SCALE_ALL
            unit_scale *= options.global_scale;
            1.0
        }
    };
    (matrix_scale, unit_scale)
}
/// Embed textures only in COPY path mode.
pub fn resolve_embed_textures(options: &SaveOptions) -> bool {
    options.embed_textures && options.path_mode == "COPY"
}
/// OTHER expands to curve/surface/font/meta object types.
pub fn expanded_object_types(options: &SaveOptions) -> Vec<String> {
    let mut types = options.object_types.clone();
    if types.iter().any(|t| t == "OTHER") {
        for t in ["CURVE", "SURFACE", "FONT", "META"] {
            if !types.iter().any(|x| x == t) {
                types.push(t.into());
            }
        }
    }
    types
}
pub fn bone_correction_needed(options: &SaveOptions) -> bool {
    !(options.primary_bone_axis == "Y" && options.secondary_bone_axis == "X")
}
/// Media subdir: `<fbx stem>.fbm`.
pub fn media_subdir(filepath: &str) -> String {
    let base = std::path::Path::new(filepath).file_stem()
        .map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    format!("{base}.fbm")
}

/// Batch export planning: (data name, output filepath) per scene/collection.
pub fn batch_output_paths(filepath: &str, data_names: &[&str], use_batch_own_dir: bool)
    -> Vec<(String, String)>
{
    let path = std::path::Path::new(filepath);
    let prefix = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let dir = path.parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    data_names.iter().map(|name| {
        let clean = clean_name(name);
        let newname = if prefix.is_empty() { clean } else { format!("{prefix}_{clean}") };
        let out = if use_batch_own_dir {
            format!("{dir}/{newname}/{newname}.fbx")
        } else if dir.is_empty() {
            format!("{newname}.fbx")
        } else {
            format!("{dir}/{newname}.fbx")
        };
        (name.to_string(), out)
    }).collect()
}
pub fn clean_name(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn templates_and_root() {
        assert_eq!(fbx_template_def_model(1.0, &[], 1).properties.len(), 71);
        assert_eq!(fbx_template_def_camera(1.0, &[], 1).properties.len(), 106);
        assert_eq!(fbx_template_def_light(2.0, &[], 1).properties[6].value,
                   PropValue::Float(60.0)); // DecayStart 30*gscale
        let mut scene = SceneData::default();
        scene.global_scale = 1.0;
        scene.models.push(ModelData {
            uid: 1, name: "Cube".into(), class: "Mesh".into(),
            scale: [1.0, 1.0, 1.0], visible: true, ..Default::default()
        });
        scene.meshes.push(MeshData {
            uid: 2, name: "Cube".into(), model_uid: 1,
            vertices: vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0],
            polygon_vertex_index: vec![0, 1, -3],
            ..Default::default()
        });
        let root = build_fbx_root(&scene);
        let ids: Vec<&[u8]> = root.elems.iter().map(|e| e.id.as_slice()).collect();
        assert_eq!(ids, vec![b"FBXHeaderExtension".as_slice(), b"FileId", b"CreationTime",
                             b"Creator", b"GlobalSettings", b"Documents", b"References",
                             b"Definitions", b"Objects", b"Connections", b"Takes"]);
    }
    #[test]
    fn scaling() {
        let mut opts = SaveOptions::default();
        opts.global_scale = 2.0;
        assert_eq!(resolve_scaling(&opts, "METRIC", 1.0), (200.0, 1.0));
        opts.apply_scale_options = "FBX_SCALE_ALL".into();
        assert_eq!(resolve_scaling(&opts, "METRIC", 1.0), (1.0, 200.0));
        assert_eq!(media_subdir("/tmp/scene.fbx"), "scene.fbm");
        assert_eq!(defaults_unity3d().axis_forward, "-Z");
    }
}
