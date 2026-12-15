// Object data transfer: mapping transferable data types (vertex
// groups, UVs, colours, sharp/seam/crease flags, custom normals,
// skin, bevel weights, freestyle marks) between two meshes,
// generating layer pairings, and interpolating values through a
// source->destination element remap with mix modes.
//
// Self-contained mesh/attribute stand-ins replace DNA Mesh,
// AttributeAccessor and Depsgraph. Omissions (named): evaluated
// object/depsgraph handling and BVH-based remap generation (the
// caller supplies `MeshPairRemap`), tangent-space custom-normal
// baking in postprocess (normals are renormalised instead), and
// loop-island computation (only the generator choice is modelled).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/data_transfer.cc";
pub const ORIGINAL_LINES: u32 = 1935;
pub const STATUS: &str = "written-partial";

// ---- transferable data types (DT_TYPE_*) ------------------------------------

pub const DT_TYPE_MDEFORMVERT: i32 = 1 << 0;
pub const DT_TYPE_SKIN: i32 = 1 << 2;
pub const DT_TYPE_BWEIGHT_VERT: i32 = 1 << 3;
pub const DT_TYPE_SHARP_EDGE: i32 = 1 << 8;
pub const DT_TYPE_SEAM: i32 = 1 << 9;
pub const DT_TYPE_CREASE: i32 = 1 << 10;
pub const DT_TYPE_BWEIGHT_EDGE: i32 = 1 << 11;
pub const DT_TYPE_FREESTYLE_EDGE: i32 = 1 << 12;
pub const DT_TYPE_MPROPCOL_VERT: i32 = 1 << 16;
pub const DT_TYPE_LNOR: i32 = 1 << 17;
pub const DT_TYPE_UV: i32 = 1 << 24;
pub const DT_TYPE_SHARP_FACE: i32 = 1 << 25;
pub const DT_TYPE_FREESTYLE_FACE: i32 = 1 << 26;
pub const DT_TYPE_MLOOPCOL_VERT: i32 = 1 << 27;
pub const DT_TYPE_MPROPCOL_LOOP: i32 = 1 << 28;
pub const DT_TYPE_MLOOPCOL_LOOP: i32 = 1 << 29;
pub const DT_TYPE_VCOL_ALL: i32 =
    DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT | DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP;
pub const DT_TYPE_MAX: i32 = 30;
pub const DT_TYPE_VERT_ALL: i32 = DT_TYPE_MDEFORMVERT
    | DT_TYPE_SKIN
    | DT_TYPE_BWEIGHT_VERT
    | DT_TYPE_MPROPCOL_VERT
    | DT_TYPE_MLOOPCOL_VERT;
pub const DT_TYPE_EDGE_ALL: i32 = DT_TYPE_SHARP_EDGE
    | DT_TYPE_SEAM
    | DT_TYPE_CREASE
    | DT_TYPE_BWEIGHT_EDGE
    | DT_TYPE_FREESTYLE_EDGE;
pub const DT_TYPE_LOOP_ALL: i32 =
    DT_TYPE_LNOR | DT_TYPE_UV | DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP;
pub const DT_TYPE_POLY_ALL: i32 = DT_TYPE_UV | DT_TYPE_SHARP_FACE | DT_TYPE_FREESTYLE_FACE;

pub fn dt_datatype_is_vert(dt: i32) -> bool {
    matches!(
        dt,
        DT_TYPE_MDEFORMVERT
            | DT_TYPE_SKIN
            | DT_TYPE_BWEIGHT_VERT
            | DT_TYPE_MLOOPCOL_VERT
            | DT_TYPE_MPROPCOL_VERT
    ) || dt == (DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT)
}
pub fn dt_datatype_is_edge(dt: i32) -> bool {
    matches!(
        dt,
        DT_TYPE_CREASE
            | DT_TYPE_SHARP_EDGE
            | DT_TYPE_SEAM
            | DT_TYPE_BWEIGHT_EDGE
            | DT_TYPE_FREESTYLE_EDGE
    )
}
pub fn dt_datatype_is_loop(dt: i32) -> bool {
    matches!(dt, DT_TYPE_UV | DT_TYPE_LNOR | DT_TYPE_MLOOPCOL_LOOP | DT_TYPE_MPROPCOL_LOOP)
        || dt == (DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP)
}
pub fn dt_datatype_is_face(dt: i32) -> bool {
    matches!(dt, DT_TYPE_UV | DT_TYPE_SHARP_FACE | DT_TYPE_FREESTYLE_FACE)
}
pub fn dt_datatype_is_multilayers(dt: i32) -> bool {
    matches!(
        dt,
        DT_TYPE_MDEFORMVERT
            | DT_TYPE_MPROPCOL_VERT
            | DT_TYPE_MLOOPCOL_VERT
            | DT_TYPE_MPROPCOL_LOOP
            | DT_TYPE_MLOOPCOL_LOOP
            | DT_TYPE_UV
    ) || dt == (DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT)
        || dt == (DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP)
}

pub const DT_MULTILAYER_INDEX_INVALID: i32 = -1;
pub const DT_MULTILAYER_INDEX_MDEFORMVERT: i32 = 0;
pub const DT_MULTILAYER_INDEX_VCOL_LOOP: i32 = 2;
pub const DT_MULTILAYER_INDEX_UV: i32 = 3;
pub const DT_MULTILAYER_INDEX_VCOL_VERT: i32 = 4;
pub const DT_MULTILAYER_INDEX_MAX: usize = 5;

// Custom-data ids and fake types.
pub const CD_MDEFORMVERT: i32 = 2;
pub const CD_NORMAL: i32 = 8;
pub const CD_PROP_BYTE_COLOR: i32 = 17;
pub const CD_PROP_COLOR: i32 = 47;
pub const CD_PROP_FLOAT2: i32 = 49;
pub const CD_FAKE: i32 = 1 << 8;
pub const CD_FAKE_MDEFORMVERT: i32 = CD_FAKE | CD_MDEFORMVERT;
pub const CD_FAKE_SEAM: i32 = CD_FAKE | 100;
pub const CD_FAKE_UV: i32 = CD_FAKE | CD_PROP_FLOAT2;
pub const CD_FAKE_LNOR: i32 = CD_FAKE | 200;
pub const CD_FAKE_SHARP: i32 = CD_FAKE | 300;
pub const CD_FAKE_BWEIGHT: i32 = CD_FAKE | 400;
pub const CD_FAKE_CREASE: i32 = CD_FAKE | 500;
pub const CD_FAKE_FREESTYLE_EDGE: i32 = CD_FAKE | 600;
pub const CD_FAKE_FREESTYLE_FACE: i32 = CD_FAKE | 700;
pub const CD_FAKE_SKIN_RADIUS: i32 = CD_FAKE | 800;

// Mix modes.
pub const CDT_MIX_NOMIX: i32 = -1;
pub const CDT_MIX_TRANSFER: i32 = 0;
pub const CDT_MIX_REPLACE_ABOVE_THRESHOLD: i32 = 1;
pub const CDT_MIX_REPLACE_BELOW_THRESHOLD: i32 = 2;
pub const CDT_MIX_MIX: i32 = 16;
pub const CDT_MIX_ADD: i32 = 17;
pub const CDT_MIX_SUB: i32 = 18;
pub const CDT_MIX_MUL: i32 = 19;

// Element kinds (ME_*).
pub const ME_VERT: i32 = 1;
pub const ME_EDGE: i32 = 2;
pub const ME_LOOP: i32 = 4;
pub const ME_POLY: i32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub pmask: u64,
    pub lmask: u64,
}

pub fn bke_object_data_transfer_dttype_to_cdtype(dtdata_type: i32) -> i32 {
    match dtdata_type {
        DT_TYPE_MDEFORMVERT => CD_FAKE_MDEFORMVERT,
        DT_TYPE_SKIN => CD_FAKE_SKIN_RADIUS,
        DT_TYPE_BWEIGHT_VERT | DT_TYPE_BWEIGHT_EDGE => CD_FAKE_BWEIGHT,
        DT_TYPE_SHARP_EDGE | DT_TYPE_SHARP_FACE => CD_FAKE_SHARP,
        DT_TYPE_SEAM => CD_FAKE_SEAM,
        DT_TYPE_CREASE => CD_FAKE_CREASE,
        DT_TYPE_FREESTYLE_EDGE => CD_FAKE_FREESTYLE_EDGE,
        DT_TYPE_UV => CD_FAKE_UV,
        DT_TYPE_FREESTYLE_FACE => CD_FAKE_FREESTYLE_FACE,
        DT_TYPE_LNOR => CD_FAKE_LNOR,
        DT_TYPE_MLOOPCOL_VERT | DT_TYPE_MLOOPCOL_LOOP => CD_PROP_BYTE_COLOR,
        DT_TYPE_MPROPCOL_VERT | DT_TYPE_MPROPCOL_LOOP => CD_PROP_COLOR,
        _ => 0,
    }
}

pub fn bke_object_data_transfer_dttypes_to_cdmask(
    dtdata_types: i32,
    masks: &mut CustomDataMeshMasks,
) {
    for i in 0..DT_TYPE_MAX {
        let dt = 1i32 << i;
        if dtdata_types & dt == 0 {
            continue;
        }
        let cd = bke_object_data_transfer_dttype_to_cdtype(dt);
        if cd & CD_FAKE == 0 && cd != 0 {
            let bit = 1u64 << cd;
            if dt_datatype_is_vert(dt) {
                masks.vmask |= bit;
            } else if dt_datatype_is_edge(dt) {
                masks.emask |= bit;
            } else if dt_datatype_is_loop(dt) {
                masks.lmask |= bit;
            } else if dt_datatype_is_face(dt) {
                masks.pmask |= bit;
            }
        } else if cd == CD_FAKE_MDEFORMVERT {
            masks.vmask |= 1u64 << CD_MDEFORMVERT;
        } else if cd == CD_FAKE_UV {
            masks.lmask |= 1u64 << CD_PROP_FLOAT2;
        }
    }
}

/// Returns (any_transferable, advanced_mixing, threshold).
pub fn bke_object_data_transfer_get_dttypes_capacity(
    dtdata_types: i32,
) -> (bool, bool, bool) {
    let (mut ret, mut advanced, mut threshold) = (false, false, false);
    for i in 0..DT_TYPE_MAX {
        if ret && advanced && threshold {
            break;
        }
        let dt = 1i32 << i;
        if dtdata_types & dt == 0 {
            continue;
        }
        match dt {
            DT_TYPE_MDEFORMVERT
            | DT_TYPE_MPROPCOL_VERT
            | DT_TYPE_MLOOPCOL_VERT
            | DT_TYPE_MPROPCOL_LOOP
            | DT_TYPE_MLOOPCOL_LOOP => {
                advanced = true;
                threshold = true;
                ret = true;
            }
            DT_TYPE_SKIN
            | DT_TYPE_SHARP_EDGE
            | DT_TYPE_SEAM
            | DT_TYPE_FREESTYLE_EDGE
            | DT_TYPE_SHARP_FACE
            | DT_TYPE_FREESTYLE_FACE => {
                threshold = true;
                ret = true;
            }
            DT_TYPE_LNOR => {
                advanced = true;
                ret = true;
            }
            DT_TYPE_BWEIGHT_VERT
            | DT_TYPE_CREASE
            | DT_TYPE_BWEIGHT_EDGE
            | DT_TYPE_UV => {
                ret = true;
            }
            _ => {}
        }
    }
    (ret, advanced, threshold)
}

pub fn bke_object_data_transfer_get_dttypes_item_types(dtdata_types: i32) -> i32 {
    let mut ret = 0;
    for i in 0..DT_TYPE_MAX {
        if ret == (ME_VERT | ME_EDGE | ME_LOOP | ME_POLY) {
            break;
        }
        let dt = 1i32 << i;
        if dtdata_types & dt == 0 {
            continue;
        }
        if dt_datatype_is_vert(dt) {
            ret |= ME_VERT;
        }
        if dt_datatype_is_edge(dt) {
            ret |= ME_EDGE;
        }
        if dt_datatype_is_loop(dt) {
            ret |= ME_LOOP;
        }
        if dt_datatype_is_face(dt) {
            ret |= ME_POLY;
        }
    }
    ret
}

pub fn bke_object_data_transfer_dttype_to_srcdst_index(dtdata_type: i32) -> i32 {
    match dtdata_type {
        DT_TYPE_MDEFORMVERT => DT_MULTILAYER_INDEX_MDEFORMVERT,
        DT_TYPE_UV => DT_MULTILAYER_INDEX_UV,
        DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT => DT_MULTILAYER_INDEX_VCOL_VERT,
        DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP => DT_MULTILAYER_INDEX_VCOL_LOOP,
        x if x == (DT_TYPE_MPROPCOL_VERT | DT_TYPE_MLOOPCOL_VERT) => {
            DT_MULTILAYER_INDEX_VCOL_VERT
        }
        x if x == (DT_TYPE_MPROPCOL_LOOP | DT_TYPE_MLOOPCOL_LOOP) => {
            DT_MULTILAYER_INDEX_VCOL_LOOP
        }
        _ => DT_MULTILAYER_INDEX_INVALID,
    }
}

// ---- mesh / attribute stand-ins ---------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue {
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Color([f32; 4]),
    ByteColor([u8; 4]),
    Bool(bool),
}
impl AttrValue {
    pub fn default_for(cd_type: i32) -> Self {
        match cd_type {
            CD_PROP_FLOAT2 => AttrValue::Float2([0.0, 0.0]),
            CD_PROP_COLOR => AttrValue::Color([0.0, 0.0, 0.0, 1.0]),
            CD_PROP_BYTE_COLOR => AttrValue::ByteColor([0, 0, 0, 255]),
            CD_NORMAL => AttrValue::Float3([0.0, 0.0, 1.0]),
            CD_FAKE_SEAM | CD_FAKE_SHARP | CD_FAKE_FREESTYLE_EDGE | CD_FAKE_FREESTYLE_FACE => {
                AttrValue::Bool(false)
            }
            _ => AttrValue::Float(0.0),
        }
    }
    fn as_floats(&self) -> Vec<f32> {
        match self {
            AttrValue::Float(v) => vec![*v],
            AttrValue::Float2(v) => v.to_vec(),
            AttrValue::Float3(v) => v.to_vec(),
            AttrValue::Color(v) => v.to_vec(),
            AttrValue::ByteColor(v) => v.iter().map(|&c| c as f32 / 255.0).collect(),
            AttrValue::Bool(v) => vec![if *v { 1.0 } else { 0.0 }],
        }
    }
    fn from_floats(&self, f: &[f32]) -> AttrValue {
        let g = |i: usize| f.get(i).copied().unwrap_or(0.0);
        match self {
            AttrValue::Float(_) => AttrValue::Float(g(0)),
            AttrValue::Float2(_) => AttrValue::Float2([g(0), g(1)]),
            AttrValue::Float3(_) => AttrValue::Float3([g(0), g(1), g(2)]),
            AttrValue::Color(_) => AttrValue::Color([g(0), g(1), g(2), g(3)]),
            AttrValue::ByteColor(_) => AttrValue::ByteColor([
                (g(0).clamp(0.0, 1.0) * 255.0).round() as u8,
                (g(1).clamp(0.0, 1.0) * 255.0).round() as u8,
                (g(2).clamp(0.0, 1.0) * 255.0).round() as u8,
                (g(3).clamp(0.0, 1.0) * 255.0).round() as u8,
            ]),
            AttrValue::Bool(_) => AttrValue::Bool(g(0) >= 0.5),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub cd_type: i32,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub verts_num: usize,
    pub edges_num: usize,
    pub faces_num: usize,
    pub corners_num: usize,
    pub attributes: Vec<Attribute>,
    pub defgroup_names: Vec<String>,
    /// Per-vertex weights: (group index, weight) pairs.
    pub deform_verts: Vec<Vec<(i32, f32)>>,
    pub active_color_attribute: Option<String>,
    pub default_color_attribute: Option<String>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
}

impl Mesh {
    pub fn domain_len(&self, domain: AttrDomain) -> usize {
        match domain {
            AttrDomain::Point => self.verts_num,
            AttrDomain::Edge => self.edges_num,
            AttrDomain::Face => self.faces_num,
            AttrDomain::Corner => self.corners_num,
        }
    }
    pub fn find_attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }
    pub fn ensure_attribute(
        &mut self,
        name: &str,
        domain: AttrDomain,
        cd_type: i32,
    ) -> usize {
        if let Some(i) = self.attributes.iter().position(|a| a.name == name) {
            return i;
        }
        let len = self.domain_len(domain);
        self.attributes.push(Attribute {
            name: name.to_string(),
            domain,
            cd_type,
            data: vec![AttrValue::default_for(cd_type); len],
        });
        self.attributes.len() - 1
    }
    fn is_color_attribute(&self, name: &str) -> bool {
        self.find_attribute(name)
            .is_some_and(|a| matches!(a.cd_type, CD_PROP_COLOR | CD_PROP_BYTE_COLOR))
    }
    fn is_uv_map(&self, name: &str) -> bool {
        self.find_attribute(name)
            .is_some_and(|a| a.cd_type == CD_PROP_FLOAT2 && a.domain == AttrDomain::Corner)
    }
    fn first_color_name(&self) -> Option<String> {
        self.attributes
            .iter()
            .find(|a| matches!(a.cd_type, CD_PROP_COLOR | CD_PROP_BYTE_COLOR))
            .map(|a| a.name.clone())
    }
    fn first_uv_name(&self) -> Option<String> {
        self.attributes
            .iter()
            .find(|a| a.cd_type == CD_PROP_FLOAT2 && a.domain == AttrDomain::Corner)
            .map(|a| a.name.clone())
    }
}

// ---- name-string transfer ---------------------------------------------------

fn transfer_name_string(
    dst_slot: &mut Option<String>,
    src_name: Option<&str>,
    src_valid: bool,
    dst_has: impl Fn(&str) -> bool,
    dst_first: Option<String>,
) {
    if dst_slot.is_some() || !src_valid {
        return;
    }
    let Some(name) = src_name else { return };
    *dst_slot = if dst_has(name) {
        Some(name.to_string())
    } else {
        dst_first
    };
}

pub fn transfer_attribute_name_strings(cddata_type: i32, mesh_dst: &mut Mesh, mesh_src: &Mesh) {
    if cddata_type == CD_PROP_COLOR || cddata_type == CD_PROP_BYTE_COLOR {
        let (active, default) = (
            mesh_src.active_color_attribute.clone(),
            mesh_src.default_color_attribute.clone(),
        );
        let src_active_ok = active.as_deref().is_some_and(|n| mesh_src.is_color_attribute(n));
        let src_default_ok =
            default.as_deref().is_some_and(|n| mesh_src.is_color_attribute(n));
        let (has_active, has_default, first) = (
            active.as_deref().is_some_and(|n| mesh_dst.is_color_attribute(n)),
            default.as_deref().is_some_and(|n| mesh_dst.is_color_attribute(n)),
            mesh_dst.first_color_name(),
        );
        transfer_name_string(
            &mut mesh_dst.active_color_attribute,
            active.as_deref(),
            src_active_ok,
            |_| has_active,
            first.clone(),
        );
        transfer_name_string(
            &mut mesh_dst.default_color_attribute,
            default.as_deref(),
            src_default_ok,
            |_| has_default,
            first,
        );
    } else if cddata_type == CD_PROP_FLOAT2 {
        let (active, default) = (mesh_src.active_uv_map.clone(), mesh_src.default_uv_map.clone());
        let src_active_ok = active.as_deref().is_some_and(|n| mesh_src.is_uv_map(n));
        let src_default_ok = default.as_deref().is_some_and(|n| mesh_src.is_uv_map(n));
        let (has_active, has_default, first) = (
            active.as_deref().is_some_and(|n| mesh_dst.is_uv_map(n)),
            default.as_deref().is_some_and(|n| mesh_dst.is_uv_map(n)),
            mesh_dst.first_uv_name(),
        );
        transfer_name_string(
            &mut mesh_dst.active_uv_map,
            active.as_deref(),
            src_active_ok,
            |_| has_active,
            first.clone(),
        );
        transfer_name_string(
            &mut mesh_dst.default_uv_map,
            default.as_deref(),
            src_default_ok,
            |_| has_default,
            first,
        );
    }
}

// ---- scalar mixing ----------------------------------------------------------

pub fn data_transfer_interp_float_do(
    mix_mode: i32,
    val_dst: f32,
    val_src: f32,
    mix_factor: f32,
) -> f32 {
    if (mix_mode == CDT_MIX_REPLACE_ABOVE_THRESHOLD && val_dst < mix_factor)
        || (mix_mode == CDT_MIX_REPLACE_BELOW_THRESHOLD && val_dst > mix_factor)
    {
        return val_dst;
    }
    let combined = match mix_mode {
        CDT_MIX_REPLACE_ABOVE_THRESHOLD | CDT_MIX_REPLACE_BELOW_THRESHOLD => return val_src,
        CDT_MIX_MIX => (val_dst + val_src) * 0.5,
        CDT_MIX_ADD => val_dst + val_src,
        CDT_MIX_SUB => val_dst - val_src,
        CDT_MIX_MUL => val_dst * val_src,
        _ => val_src,
    };
    val_dst + (combined - val_dst) * mix_factor
}

// ---- layer mapping ----------------------------------------------------------

#[derive(Clone, Debug)]
pub struct LayerMapItem {
    pub dt_type: i32,
    pub cd_type: i32,
    pub domain: AttrDomain,
    pub src_name: String,
    pub dst_name: String,
    pub mix_mode: i32,
    pub mix_factor: f32,
    /// Vertex-group indices when `dt_type` is MDEFORMVERT.
    pub src_n: i32,
    pub dst_n: i32,
}

fn domain_for_dt(dt: i32) -> AttrDomain {
    if dt_datatype_is_vert(dt) {
        AttrDomain::Point
    } else if dt_datatype_is_edge(dt) {
        AttrDomain::Edge
    } else if dt_datatype_is_loop(dt) {
        AttrDomain::Corner
    } else {
        AttrDomain::Face
    }
}

/// Canonical attribute name for a fake/real layer type.
fn canonical_name(dt: i32, cd: i32) -> &'static str {
    match dt {
        DT_TYPE_SEAM => "uv_seam",
        DT_TYPE_SHARP_EDGE => "sharp_edge",
        DT_TYPE_SHARP_FACE => "sharp_face",
        DT_TYPE_CREASE => "crease_edge",
        DT_TYPE_BWEIGHT_VERT | DT_TYPE_BWEIGHT_EDGE => "bevel_weight",
        DT_TYPE_FREESTYLE_EDGE => "freestyle_edge",
        DT_TYPE_FREESTYLE_FACE => "freestyle_face",
        DT_TYPE_SKIN => "skin_radius",
        DT_TYPE_LNOR => "custom_normal",
        _ => match cd {
            CD_PROP_FLOAT2 => "UVMap",
            CD_PROP_COLOR | CD_PROP_BYTE_COLOR => "Color",
            _ => "attribute",
        },
    }
}

pub fn add_attribute_unique_name(mesh_dst: &Mesh, base: &str) -> String {
    if mesh_dst.find_attribute(base).is_none() {
        return base.to_string();
    }
    for n in 1..1000 {
        let candidate = format!("{base}.{n:03}");
        if mesh_dst.find_attribute(&candidate).is_none() {
            return candidate;
        }
    }
    base.to_string()
}

/// Find (or create, converting colour type if needed) the matching
/// destination attribute index for a source attribute.
pub fn lookup_matching_writer(
    mesh_dst: &mut Mesh,
    src: &Attribute,
    use_create: bool,
) -> Option<usize> {
    if let Some(i) = mesh_dst
        .attributes
        .iter()
        .position(|a| a.name == src.name && a.domain == src.domain)
    {
        return Some(i);
    }
    if !use_create {
        return None;
    }
    let name = if mesh_dst.find_attribute(&src.name).is_some() {
        add_attribute_unique_name(mesh_dst, &src.name)
    } else {
        src.name.clone()
    };
    Some(mesh_dst.ensure_attribute(&name, src.domain, src.cd_type))
}

#[derive(Clone, Debug)]
pub struct TransferSettings {
    pub data_types: i32,
    pub mix_mode: i32,
    pub mix_factor: f32,
    pub use_create: bool,
    pub use_delete: bool,
    /// Per-multilayer source/destination selections (-1 = all,
    /// -2 = active only in the original encoding; here: -1 all,
    /// >=0 single index).
    pub layers_select_src: [i32; DT_MULTILAYER_INDEX_MAX],
    pub layers_select_dst: [i32; DT_MULTILAYER_INDEX_MAX],
}
impl Default for TransferSettings {
    fn default() -> Self {
        Self {
            data_types: 0,
            mix_mode: CDT_MIX_TRANSFER,
            mix_factor: 1.0,
            use_create: true,
            use_delete: false,
            layers_select_src: [-1; DT_MULTILAYER_INDEX_MAX],
            layers_select_dst: [-1; DT_MULTILAYER_INDEX_MAX],
        }
    }
}

/// Generate pairings for one data type. Multilayer types pair by
/// name (creating/deleting as requested); single layers pair their
/// canonical attributes.
pub fn data_transfer_layersmapping_generate(
    settings: &TransferSettings,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
) -> Vec<LayerMapItem> {
    let mut map = Vec::new();
    for i in 0..DT_TYPE_MAX {
        let dt = 1i32 << i;
        if settings.data_types & dt == 0 {
            continue;
        }
        let cd = bke_object_data_transfer_dttype_to_cdtype(dt);
        if cd == 0 {
            continue;
        }
        let domain = domain_for_dt(dt);
        // Upstream dispatches CD_FAKE_UV to the CD_PROP_FLOAT2 layer
        // mapping; attribute matching/name strings use the real type.
        let cd = if cd == CD_FAKE_UV { CD_PROP_FLOAT2 } else { cd };
        if dt == DT_TYPE_MDEFORMVERT {
            map.extend(vgroup_items(settings, mesh_src, mesh_dst));
            continue;
        }
        // Source attributes of this kind.
        let src_attrs: Vec<Attribute> = if dt_datatype_is_multilayers(dt) {
            mesh_src
                .attributes
                .iter()
                .filter(|a| a.cd_type == cd && a.domain == domain)
                .cloned()
                .collect()
        } else {
            mesh_src
                .attributes
                .iter()
                .filter(|a| a.name == canonical_name(dt, cd) && a.domain == domain)
                .cloned()
                .collect()
        };
        let sel = bke_object_data_transfer_dttype_to_srcdst_index(dt);
        let selected: Vec<Attribute> = if sel >= 0
            && settings.layers_select_src[sel as usize] >= 0
        {
            src_attrs
                .into_iter()
                .nth(settings.layers_select_src[sel as usize] as usize)
                .into_iter()
                .collect()
        } else {
            src_attrs
        };
        for src in &selected {
            let Some(dst_idx) = lookup_matching_writer(mesh_dst, src, settings.use_create)
            else {
                continue;
            };
            map.push(LayerMapItem {
                dt_type: dt,
                cd_type: cd,
                domain,
                src_name: src.name.clone(),
                dst_name: mesh_dst.attributes[dst_idx].name.clone(),
                mix_mode: settings.mix_mode,
                mix_factor: settings.mix_factor,
                src_n: -1,
                dst_n: -1,
            });
        }
        if settings.use_delete && dt_datatype_is_multilayers(dt) {
            let src_names: Vec<&str> = selected.iter().map(|a| a.name.as_str()).collect();
            mesh_dst.attributes.retain(|a| {
                !(a.cd_type == cd && a.domain == domain && !src_names.contains(&a.name.as_str()))
            });
        }
        transfer_attribute_name_strings(cd, mesh_dst, mesh_src);
    }
    map
}

fn vgroup_items(
    settings: &TransferSettings,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
) -> Vec<LayerMapItem> {
    let mut items = Vec::new();
    let sel_src = settings.layers_select_src[DT_MULTILAYER_INDEX_MDEFORMVERT as usize];
    let sel_dst = settings.layers_select_dst[DT_MULTILAYER_INDEX_MDEFORMVERT as usize];
    let src_indices: Vec<usize> = if sel_src >= 0 {
        vec![sel_src as usize]
    } else {
        (0..mesh_src.defgroup_names.len()).collect()
    };
    for src_n in src_indices {
        let Some(name) = mesh_src.defgroup_names.get(src_n).cloned() else {
            continue;
        };
        let dst_n = if sel_dst >= 0 && (sel_dst as usize) < mesh_dst.defgroup_names.len() {
            sel_dst
        } else {
            match mesh_dst.defgroup_names.iter().position(|n| *n == name) {
                Some(i) => i as i32,
                None if settings.use_create => {
                    mesh_dst.defgroup_names.push(name.clone());
                    (mesh_dst.defgroup_names.len() - 1) as i32
                }
                None => continue,
            }
        };
        items.push(LayerMapItem {
            dt_type: DT_TYPE_MDEFORMVERT,
            cd_type: CD_FAKE_MDEFORMVERT,
            domain: AttrDomain::Point,
            src_name: name.clone(),
            dst_name: name,
            mix_mode: settings.mix_mode,
            mix_factor: settings.mix_factor,
            src_n: src_n as i32,
            dst_n,
        });
    }
    if settings.use_delete && sel_src < 0 {
        let keep: Vec<String> = mesh_src.defgroup_names.clone();
        mesh_dst.defgroup_names.retain(|n| keep.contains(n));
    }
    items
}

/// Several sources onto one destination layer (colour conversion
/// between float and byte colours is handled by value conversion).
pub fn data_transfer_layersmapping_multisrc_to_dst(
    settings: &TransferSettings,
    dt_type: i32,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
) -> Vec<LayerMapItem> {
    let cd = bke_object_data_transfer_dttype_to_cdtype(dt_type);
    // As in layersmapping_generate: CD_FAKE_UV maps to CD_PROP_FLOAT2.
    let cd = if cd == CD_FAKE_UV { CD_PROP_FLOAT2 } else { cd };
    let domain = domain_for_dt(dt_type);
    let mut map = Vec::new();
    for src in mesh_src
        .attributes
        .iter()
        .filter(|a| a.domain == domain && (a.cd_type == cd || is_color_pair(a.cd_type, cd)))
        .cloned()
        .collect::<Vec<_>>()
    {
        if let Some(dst_idx) = lookup_matching_writer(mesh_dst, &src, settings.use_create) {
            map.push(LayerMapItem {
                dt_type,
                cd_type: cd,
                domain,
                src_name: src.name.clone(),
                dst_name: mesh_dst.attributes[dst_idx].name.clone(),
                mix_mode: settings.mix_mode,
                mix_factor: settings.mix_factor,
                src_n: -1,
                dst_n: -1,
            });
        }
    }
    map
}

fn is_color_pair(a: i32, b: i32) -> bool {
    matches!(a, CD_PROP_COLOR | CD_PROP_BYTE_COLOR)
        && matches!(b, CD_PROP_COLOR | CD_PROP_BYTE_COLOR)
}

/// Which loop-island generator a type needs (UV only).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopIslandsGenerator {
    None,
    FaceEdgeSeam,
}
pub fn data_transfer_get_loop_islands_generator(cddata_type: i32) -> LoopIslandsGenerator {
    if cddata_type == CD_FAKE_UV {
        LoopIslandsGenerator::FaceEdgeSeam
    } else {
        LoopIslandsGenerator::None
    }
}

// ---- applying a transfer ----------------------------------------------------

/// For each destination element, the weighted source elements.
#[derive(Clone, Debug, Default)]
pub struct MeshPairRemap {
    /// Per domain: dst index -> [(src index, weight)].
    pub vert: Vec<Vec<(usize, f32)>>,
    pub edge: Vec<Vec<(usize, f32)>>,
    pub face: Vec<Vec<(usize, f32)>>,
    pub corner: Vec<Vec<(usize, f32)>>,
}
impl MeshPairRemap {
    pub fn for_domain(&self, domain: AttrDomain) -> &[Vec<(usize, f32)>] {
        match domain {
            AttrDomain::Point => &self.vert,
            AttrDomain::Edge => &self.edge,
            AttrDomain::Face => &self.face,
            AttrDomain::Corner => &self.corner,
        }
    }
    /// Identity remap for equal element counts.
    pub fn identity(mesh: &Mesh) -> Self {
        let id = |n: usize| (0..n).map(|i| vec![(i, 1.0)]).collect();
        Self {
            vert: id(mesh.verts_num),
            edge: id(mesh.edges_num),
            face: id(mesh.faces_num),
            corner: id(mesh.corners_num),
        }
    }
}

fn interp_value(
    dst: &AttrValue,
    sources: &[AttrValue],
    weights: &[f32],
    mix_mode: i32,
    mix_factor: f32,
) -> AttrValue {
    let dst_f = dst.as_floats();
    let mut src_f = vec![0.0f32; dst_f.len()];
    for (i, s) in sources.iter().enumerate() {
        let w = weights.get(i).copied().unwrap_or(0.0);
        for (k, v) in s.as_floats().iter().enumerate() {
            if k < src_f.len() {
                src_f[k] += v * w;
            }
        }
    }
    // Bool layers use threshold semantics on the interpolated value.
    if matches!(dst, AttrValue::Bool(_)) {
        let threshold = if mix_mode == CDT_MIX_REPLACE_BELOW_THRESHOLD {
            1.0 - mix_factor
        } else {
            mix_factor.max(0.5)
        };
        return AttrValue::Bool(src_f[0] >= threshold);
    }
    let out: Vec<f32> = dst_f
        .iter()
        .zip(&src_f)
        .map(|(&d, &s)| data_transfer_interp_float_do(mix_mode, d, s, mix_factor))
        .collect();
    dst.from_floats(&out)
}

/// Apply all pairings through the remap. Returns whether anything
/// changed. Vertex groups and custom normals get their special
/// interpolation; everything else is generic per-component mixing.
pub fn custom_data_transfer(
    remap: &MeshPairRemap,
    map: &[LayerMapItem],
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
    mix_weights: Option<&[f32]>,
) -> bool {
    let mut changed = false;
    for item in map {
        if item.dt_type == DT_TYPE_MDEFORMVERT {
            changed |= transfer_vgroup(remap, item, mesh_src, mesh_dst, mix_weights);
            continue;
        }
        let Some(src) = mesh_src.find_attribute(&item.src_name).cloned() else {
            continue;
        };
        let Some(dst_idx) = mesh_dst.attributes.iter().position(|a| a.name == item.dst_name)
        else {
            continue;
        };
        let entries = remap.for_domain(item.domain);
        let dst_len = mesh_dst.attributes[dst_idx].data.len();
        for dst_i in 0..dst_len.min(entries.len()) {
            let (indices, weights): (Vec<usize>, Vec<f32>) =
                entries[dst_i].iter().copied().unzip();
            let sources: Vec<AttrValue> = indices
                .iter()
                .map(|&i| {
                    src.data
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| AttrValue::default_for(item.cd_type))
                })
                .collect();
            let factor = mix_weights
                .and_then(|w| w.get(dst_i).copied())
                .unwrap_or(item.mix_factor);
            let old = mesh_dst.attributes[dst_idx].data[dst_i].clone();
            let new = if item.dt_type == DT_TYPE_LNOR {
                interp_normal(&old, &sources, &weights, factor)
            } else {
                interp_value(&old, &sources, &weights, item.mix_mode, factor)
            };
            if new != old {
                changed = true;
            }
            mesh_dst.attributes[dst_idx].data[dst_i] = new;
        }
    }
    changed
}

fn interp_normal(
    dst: &AttrValue,
    sources: &[AttrValue],
    weights: &[f32],
    mix_factor: f32,
) -> AttrValue {
    let d = dst.as_floats();
    let mut acc = [0.0f32; 3];
    for (i, s) in sources.iter().enumerate() {
        let w = weights.get(i).copied().unwrap_or(0.0);
        let f = s.as_floats();
        for k in 0..3 {
            acc[k] += f.get(k).copied().unwrap_or(0.0) * w;
        }
    }
    let len = (acc[0] * acc[0] + acc[1] * acc[1] + acc[2] * acc[2]).sqrt();
    if len <= f32::EPSILON {
        return dst.clone();
    }
    let mut out = [0.0f32; 3];
    for k in 0..3 {
        let src = acc[k] / len;
        out[k] = d.get(k).copied().unwrap_or(0.0)
            + (src - d.get(k).copied().unwrap_or(0.0)) * mix_factor;
    }
    let l = (out[0] * out[0] + out[1] * out[1] + out[2] * out[2]).sqrt();
    if l > f32::EPSILON {
        for v in &mut out {
            *v /= l;
        }
    }
    AttrValue::Float3(out)
}

fn transfer_vgroup(
    remap: &MeshPairRemap,
    item: &LayerMapItem,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
    mix_weights: Option<&[f32]>,
) -> bool {
    let weight_of = |verts: &[Vec<(i32, f32)>], v: usize, group: i32| -> f32 {
        verts
            .get(v)
            .and_then(|dw| dw.iter().find(|&&(nr, _)| nr == group))
            .map_or(0.0, |&(_, w)| w)
    };
    if mesh_dst.deform_verts.len() < mesh_dst.verts_num {
        mesh_dst.deform_verts.resize(mesh_dst.verts_num, Vec::new());
    }
    let mut changed = false;
    for dst_i in 0..mesh_dst.verts_num.min(remap.vert.len()) {
        let mut src_value = 0.0f32;
        for &(src_i, w) in &remap.vert[dst_i] {
            src_value += weight_of(&mesh_src.deform_verts, src_i, item.src_n) * w;
        }
        let dst_value = weight_of(&mesh_dst.deform_verts, dst_i, item.dst_n);
        let factor = mix_weights
            .and_then(|w| w.get(dst_i).copied())
            .unwrap_or(item.mix_factor);
        let value =
            data_transfer_interp_float_do(item.mix_mode, dst_value, src_value, factor)
                .clamp(0.0, 1.0);
        let dw = &mut mesh_dst.deform_verts[dst_i];
        match dw.iter_mut().find(|(nr, _)| *nr == item.dst_n) {
            Some(entry) => {
                if entry.1 != value {
                    changed = true;
                }
                entry.1 = value;
            }
            None => {
                if value != 0.0 {
                    changed = true;
                }
                dw.push((item.dst_n, value));
            }
        }
    }
    changed
}

/// Post-transfer fixups. Custom normals are renormalised (the
/// original additionally bakes them into tangent space).
pub fn data_transfer_dtdata_type_postprocess(
    mesh_dst: &mut Mesh,
    dtdata_type: i32,
    changed: bool,
) {
    if dtdata_type != DT_TYPE_LNOR || !changed {
        return;
    }
    for attr in &mut mesh_dst.attributes {
        if attr.name == "custom_normal" {
            for v in &mut attr.data {
                if let AttrValue::Float3(n) = v {
                    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                    if l > f32::EPSILON {
                        for c in n.iter_mut() {
                            *c /= l;
                        }
                    }
                }
            }
        }
    }
}

/// Ensure destination layout matches the requested types without
/// transferring values (create/delete layers and name strings).
pub fn bke_object_data_transfer_layout(
    settings: &TransferSettings,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
) {
    let _ = data_transfer_layersmapping_generate(settings, mesh_src, mesh_dst);
}

/// Full transfer: generate pairings, interpolate, postprocess.
pub fn bke_object_data_transfer_ex(
    settings: &TransferSettings,
    remap: &MeshPairRemap,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
    mix_weights: Option<&[f32]>,
) -> bool {
    let map = data_transfer_layersmapping_generate(settings, mesh_src, mesh_dst);
    if map.is_empty() {
        return false;
    }
    let changed = custom_data_transfer(remap, &map, mesh_src, mesh_dst, mix_weights);
    for i in 0..DT_TYPE_MAX {
        let dt = 1i32 << i;
        if settings.data_types & dt != 0 {
            data_transfer_dtdata_type_postprocess(mesh_dst, dt, changed);
        }
    }
    changed
}

/// Mesh-to-mesh convenience wrapper with an identity remap when
/// counts match; otherwise the caller must use `_ex` with a remap.
pub fn bke_object_data_transfer_mesh(
    settings: &TransferSettings,
    mesh_src: &Mesh,
    mesh_dst: &mut Mesh,
) -> bool {
    let remap = MeshPairRemap::identity(mesh_dst);
    bke_object_data_transfer_ex(settings, &remap, mesh_src, mesh_dst, None)
}

/// Group destination attribute names by (domain, cd_type); used by
/// callers auditing what a layout step created.
pub fn attribute_inventory(mesh: &Mesh) -> HashMap<(AttrDomain, i32), Vec<String>> {
    let mut out: HashMap<(AttrDomain, i32), Vec<String>> = HashMap::new();
    for a in &mesh.attributes {
        out.entry((a.domain, a.cd_type)).or_default().push(a.name.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_tables() {
        assert_eq!(
            bke_object_data_transfer_dttype_to_cdtype(DT_TYPE_UV),
            CD_FAKE_UV
        );
        assert_eq!(
            bke_object_data_transfer_dttype_to_srcdst_index(DT_TYPE_UV),
            DT_MULTILAYER_INDEX_UV
        );
        let (any, adv, thr) =
            bke_object_data_transfer_get_dttypes_capacity(DT_TYPE_MDEFORMVERT);
        assert!(any && adv && thr);
        assert_eq!(
            bke_object_data_transfer_get_dttypes_item_types(DT_TYPE_UV),
            ME_LOOP | ME_POLY
        );
        let mut masks = CustomDataMeshMasks::default();
        bke_object_data_transfer_dttypes_to_cdmask(
            DT_TYPE_MDEFORMVERT | DT_TYPE_UV | DT_TYPE_MPROPCOL_LOOP,
            &mut masks,
        );
        assert_ne!(masks.vmask & (1u64 << CD_MDEFORMVERT), 0);
        assert_ne!(masks.lmask & (1u64 << CD_PROP_FLOAT2), 0);
        assert_ne!(masks.lmask & (1u64 << CD_PROP_COLOR), 0);
    }
    #[test]
    fn uv_and_vgroup_transfer() {
        let mut src = Mesh { verts_num: 2, corners_num: 2, ..Default::default() };
        src.defgroup_names = vec!["Arm".into()];
        src.deform_verts = vec![vec![(0, 1.0)], vec![(0, 0.0)]];
        let uv = src.ensure_attribute("UVMap", AttrDomain::Corner, CD_PROP_FLOAT2);
        src.attributes[uv].data = vec![
            AttrValue::Float2([0.0, 0.0]),
            AttrValue::Float2([1.0, 1.0]),
        ];
        src.active_uv_map = Some("UVMap".into());
        let mut dst = Mesh { verts_num: 2, corners_num: 2, ..Default::default() };
        let settings = TransferSettings {
            data_types: DT_TYPE_UV | DT_TYPE_MDEFORMVERT,
            ..Default::default()
        };
        assert!(bke_object_data_transfer_mesh(&settings, &src, &mut dst));
        assert_eq!(dst.defgroup_names, vec!["Arm".to_string()]);
        assert_eq!(dst.active_uv_map.as_deref(), Some("UVMap"));
        let dst_uv = dst.find_attribute("UVMap").unwrap();
        assert_eq!(dst_uv.data[1], AttrValue::Float2([1.0, 1.0]));
        assert_eq!(dst.deform_verts[0], vec![(0, 1.0)]);
    }
    #[test]
    fn float_mix() {
        assert_eq!(data_transfer_interp_float_do(CDT_MIX_MIX, 0.0, 1.0, 1.0), 0.5);
        assert_eq!(
            data_transfer_interp_float_do(CDT_MIX_REPLACE_BELOW_THRESHOLD, 0.9, 0.1, 0.5),
            0.9
        );
    }
}
