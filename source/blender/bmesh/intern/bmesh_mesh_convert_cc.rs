//! Rust port of upstream Blender file
//! `source/blender/bmesh/intern/bmesh_mesh_convert.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! BM mesh conversion functions: `Mesh` (array-based) <-> `BMesh`
//! (element-based), including attributes/custom data, selection history,
//! UV selection, material/sharp/seam flags, and shape keys.
//!
//! Shape keys: entering edit mode (`bm_mesh_bm_from_me`) takes vertex
//! locations from the active key block and stores every key block as a
//! per-vertex layer; exiting (`bm_mesh_bm_to_me`) writes locations back,
//! propagating basis edits to dependent keys as offsets, and restores
//! basis coordinates into the mesh positions unless editing the basis.
//!
//! Local model: index-addressed BMesh elements with one attribute value
//! per layer; Mesh attributes are named domain arrays (or single
//! values). Named omissions (written-partial): parallel iteration is
//! sequential; multires topology notification and external custom-data
//! (`CD_MDISPS` external flag) are not modelled; legacy custom-data
//! types are limited to the `AttrValue` kinds; depsgraph "is original"
//! is a flag on `Mesh`.

use std::collections::HashSet;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_convert.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2192;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;

pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BM_ELEM_SEAM: u8 = 1 << 2;
pub const BM_ELEM_SMOOTH: u8 = 1 << 3;
pub const BM_ELEM_TAG: u8 = 1 << 4;
pub const BM_ELEM_SELECT_UV: u8 = 1 << 5;
/// Loop edge UV selection shares the seam bit (`BM_ELEM_SELECT_UV_EDGE`).
pub const BM_ELEM_SELECT_UV_EDGE: u8 = BM_ELEM_SEAM;

pub const ME_VSEL: i16 = 1;
pub const ME_ESEL: i16 = 2;
pub const ME_FSEL: i16 = 4;

/// `ORIGINDEX_NONE`.
pub const ORIGINDEX_NONE: i32 = -1;

pub type Float3 = [f32; 3];

/// Attribute domain (`bke::AttrDomain`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

/// Attribute value kinds, standing in for `eCustomDataType` /
/// `bke::AttrType` in layer matching and masks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttrKind {
    Bool,
    Int,
    Float,
    Float2,
    Float3,
    Int2,
    /// Shape-key coordinates layer (`CD_SHAPEKEY`).
    ShapeKey,
    /// Shape-key original index layer (`CD_SHAPE_KEYINDEX`).
    ShapeKeyIndex,
    /// Multires displacements (`CD_MDISPS`), opaque bytes.
    MDisps,
    /// Opaque block of another legacy type.
    Bytes,
}

impl AttrKind {
    pub fn mask_bit(self) -> u64 {
        1u64 << (self as u64)
    }
    pub fn default_value(self) -> AttrValue {
        match self {
            AttrKind::Bool => AttrValue::Bool(false),
            AttrKind::Int | AttrKind::ShapeKeyIndex => AttrValue::Int(0),
            AttrKind::Float => AttrValue::Float(0.0),
            AttrKind::Float2 => AttrValue::Float2([0.0, 0.0]),
            AttrKind::Float3 | AttrKind::ShapeKey => AttrValue::Float3([0.0; 3]),
            AttrKind::Int2 => AttrValue::Int2([0, 0]),
            AttrKind::MDisps | AttrKind::Bytes => AttrValue::Bytes(Vec::new()),
        }
    }
    /// Whether this kind maps to a generic attribute type (vs legacy
    /// custom data only).
    pub fn is_attribute_type(self) -> bool {
        matches!(
            self,
            AttrKind::Bool
                | AttrKind::Int
                | AttrKind::Float
                | AttrKind::Float2
                | AttrKind::Float3
                | AttrKind::Int2
        )
    }
}

/// One attribute/custom-data value.
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Float2([f32; 2]),
    Float3(Float3),
    Int2([i32; 2]),
    Bytes(Vec<u8>),
}

impl AttrValue {
    pub fn kind(&self) -> AttrKind {
        match self {
            AttrValue::Bool(_) => AttrKind::Bool,
            AttrValue::Int(_) => AttrKind::Int,
            AttrValue::Float(_) => AttrKind::Float,
            AttrValue::Float2(_) => AttrKind::Float2,
            AttrValue::Float3(_) => AttrKind::Float3,
            AttrValue::Int2(_) => AttrKind::Int2,
            AttrValue::Bytes(_) => AttrKind::Bytes,
        }
    }
    pub fn as_bool(&self) -> bool {
        matches!(self, AttrValue::Bool(true))
    }
    pub fn as_int(&self) -> i32 {
        match self {
            AttrValue::Int(i) => *i,
            _ => 0,
        }
    }
    pub fn as_float3(&self) -> Float3 {
        match self {
            AttrValue::Float3(v) => *v,
            _ => [0.0; 3],
        }
    }
}

/// Attribute storage: per-element array or single shared value.
#[derive(Clone, Debug, PartialEq)]
pub enum AttrStorage {
    Array(Vec<AttrValue>),
    Single(AttrValue),
}

impl AttrStorage {
    pub fn get(&self, index: usize) -> Option<&AttrValue> {
        match self {
            AttrStorage::Array(values) => values.get(index),
            AttrStorage::Single(value) => Some(value),
        }
    }
    pub fn len(&self) -> usize {
        match self {
            AttrStorage::Array(values) => values.len(),
            AttrStorage::Single(_) => 1,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// A named mesh attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub values: AttrStorage,
}

impl Attribute {
    pub fn kind(&self) -> AttrKind {
        match &self.values {
            AttrStorage::Array(values) => values
                .first()
                .map(|v| v.kind())
                .unwrap_or(AttrKind::Float),
            AttrStorage::Single(value) => value.kind(),
        }
    }
}

/// A legacy custom-data layer on a Mesh domain.
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyLayer {
    pub name: String,
    pub kind: AttrKind,
    pub values: Vec<AttrValue>,
    /// `CD_FLAG_EXTERNAL` (multires).
    pub flag_external: bool,
    /// `CD_FLAG_NOCOPY`.
    pub flag_nocopy: bool,
}

/// Per-domain custom-data type masks (`CustomData_MeshMasks`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub pmask: u64,
    pub lmask: u64,
}

impl CustomDataMeshMasks {
    pub fn all() -> Self {
        Self {
            vmask: u64::MAX,
            emask: u64::MAX,
            pmask: u64::MAX,
            lmask: u64::MAX,
        }
    }
    /// `CD_MASK_BMESH` / `CD_MASK_MESH` / `CD_MASK_DERIVEDMESH` are all
    /// "everything relevant" in this model; derived-mesh excludes shape
    /// keys at the call site, as upstream.
    pub fn update(&mut self, extra: &CustomDataMeshMasks) {
        self.vmask |= extra.vmask;
        self.emask |= extra.emask;
        self.pmask |= extra.pmask;
        self.lmask |= extra.lmask;
    }
    pub fn mask_for(&self, domain: AttrDomain) -> u64 {
        match domain {
            AttrDomain::Point => self.vmask,
            AttrDomain::Edge => self.emask,
            AttrDomain::Face => self.pmask,
            AttrDomain::Corner => self.lmask,
        }
    }
}

impl Default for CustomDataMeshMasks {
    fn default() -> Self {
        Self {
            vmask: 0,
            emask: 0,
            pmask: 0,
            lmask: 0,
        }
    }
}

/// One shape-key block (`KeyBlock`).
#[derive(Clone, Debug, PartialEq)]
pub struct KeyBlock {
    pub name: String,
    pub uid: i32,
    pub data: Vec<Float3>,
    /// Index of the basis block this key is relative to (`relative`).
    pub relative: i32,
}

impl KeyBlock {
    pub fn totelem(&self) -> i32 {
        self.data.len() as i32
    }
}

/// Shape keys (`Key`).
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub blocks: Vec<KeyBlock>,
    /// Index of the reference (basis) block.
    pub refkey: usize,
    /// `KEY_RELATIVE` vs absolute.
    pub type_relative: bool,
    pub uidgen: i32,
}

impl Key {
    /// Blocks dependent on block `index` (`BKE_keyblock_get_dependent_keys`):
    /// `Some` mask when any other block uses it as basis.
    pub fn dependent_keys(&self, index: usize) -> Option<Vec<bool>> {
        let mask: Vec<bool> = self
            .blocks
            .iter()
            .enumerate()
            .map(|(i, block)| i != index && block.relative == index as i32)
            .collect();
        if mask.iter().any(|&d| d) {
            Some(mask)
        } else {
            None
        }
    }
}

/// Selection-history entry (`MSelect`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MSelect {
    pub sel_type: i16,
    pub index: i32,
}

/// Minimal local `Mesh`.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<Float3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub attributes: Vec<Attribute>,
    pub vert_legacy: Vec<LegacyLayer>,
    pub edge_legacy: Vec<LegacyLayer>,
    pub face_legacy: Vec<LegacyLayer>,
    pub corner_legacy: Vec<LegacyLayer>,
    pub key: Option<Key>,
    pub act_face: i32,
    pub mselect: Vec<MSelect>,
    pub uv_select_sync_valid: bool,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
    pub attributes_active_name: String,
    pub attributes_active_index: i32,
    /// Depsgraph originality (`DEG_is_original`).
    pub is_original: bool,
    pub deformed_only: bool,
    /// Loose caches: `Some(false)` = known none.
    pub loose_verts: Option<bool>,
    pub loose_edges: Option<bool>,
}

impl Mesh {
    pub fn verts_num(&self) -> i32 {
        self.positions.len() as i32
    }
    pub fn edges_num(&self) -> i32 {
        self.edges.len() as i32
    }
    pub fn corners_num(&self) -> i32 {
        self.corner_verts.len() as i32
    }
    pub fn faces_num(&self) -> i32 {
        if self.face_offsets.is_empty() {
            0
        } else {
            self.face_offsets.len() as i32 - 1
        }
    }
    pub fn face_range(&self, i: usize) -> std::ops::Range<usize> {
        self.face_offsets[i] as usize..self.face_offsets[i + 1] as usize
    }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        match domain {
            AttrDomain::Point => self.positions.len(),
            AttrDomain::Edge => self.edges.len(),
            AttrDomain::Face => self.faces_num() as usize,
            AttrDomain::Corner => self.corner_verts.len(),
        }
    }
    pub fn attribute(&self, name: &str, domain: AttrDomain) -> Option<&Attribute> {
        self.attributes
            .iter()
            .find(|a| a.name == name && a.domain == domain)
    }
    pub fn attribute_mut(&mut self, name: &str, domain: AttrDomain) -> Option<&mut Attribute> {
        self.attributes
            .iter_mut()
            .find(|a| a.name == name && a.domain == domain)
    }
    /// Bool attribute values, empty when absent (upstream `VArraySpan`
    /// default handling).
    pub fn bool_attribute(&self, name: &str, domain: AttrDomain) -> Vec<bool> {
        match self.attribute(name, domain) {
            Some(attr) => (0..self.domain_size(domain))
                .map(|i| attr.values.get(i).is_some_and(|v| v.as_bool()))
                .collect(),
            None => Vec::new(),
        }
    }
    pub fn int_attribute(&self, name: &str, domain: AttrDomain) -> Vec<i32> {
        match self.attribute(name, domain) {
            Some(attr) => (0..self.domain_size(domain))
                .map(|i| attr.values.get(i).map_or(0, |v| v.as_int()))
                .collect(),
            None => Vec::new(),
        }
    }
    /// Ensure a bool attribute exists with domain size, returning it.
    pub fn ensure_bool_attribute(&mut self, name: &str, domain: AttrDomain) -> &mut Vec<AttrValue> {
        let size = self.domain_size(domain);
        if self.attribute(name, domain).is_none() {
            self.attributes.push(Attribute {
                name: name.to_string(),
                domain,
                values: AttrStorage::Array(vec![AttrValue::Bool(false); size]),
            });
        }
        match &mut self.attribute_mut(name, domain).expect("ensured").values {
            AttrStorage::Array(values) => {
                values.resize(size, AttrValue::Bool(false));
                values
            }
            AttrStorage::Single(value) => {
                let fill = value.clone();
                self.attribute_mut(name, domain).expect("ensured").values =
                    AttrStorage::Array(vec![fill; size]);
                match &mut self.attribute_mut(name, domain).expect("ensured").values {
                    AttrStorage::Array(values) => values,
                    AttrStorage::Single(_) => unreachable!(),
                }
            }
        }
    }
    pub fn legacy_layers(&self, domain: AttrDomain) -> &[LegacyLayer] {
        match domain {
            AttrDomain::Point => &self.vert_legacy,
            AttrDomain::Edge => &self.edge_legacy,
            AttrDomain::Face => &self.face_legacy,
            AttrDomain::Corner => &self.corner_legacy,
        }
    }
    pub fn legacy_layers_mut(&mut self, domain: AttrDomain) -> &mut Vec<LegacyLayer> {
        match domain {
            AttrDomain::Point => &mut self.vert_legacy,
            AttrDomain::Edge => &mut self.edge_legacy,
            AttrDomain::Face => &mut self.face_legacy,
            AttrDomain::Corner => &mut self.corner_legacy,
        }
    }
    /// Vertex normals computed from topology (`mesh->vert_normals()`).
    pub fn vert_normals(&self) -> Vec<Float3> {
        let mut normals = vec![[0.0f32; 3]; self.positions.len()];
        for f in 0..self.faces_num() as usize {
            let range = self.face_range(f);
            let verts: Vec<usize> = range
                .clone()
                .map(|j| self.corner_verts[j] as usize)
                .collect();
            let mut no = [0.0f32; 3];
            for i in 0..verts.len() {
                let a = self.positions[verts[i]];
                let b = self.positions[verts[(i + 1) % verts.len()]];
                no[0] += (a[1] - b[1]) * (a[2] + b[2]);
                no[1] += (a[2] - b[2]) * (a[0] + b[0]);
                no[2] += (a[0] - b[0]) * (a[1] + b[1]);
            }
            for v in verts {
                normals[v] = [
                    normals[v][0] + no[0],
                    normals[v][1] + no[1],
                    normals[v][2] + no[2],
                ];
            }
        }
        for no in &mut normals {
            let len = (no[0] * no[0] + no[1] * no[1] + no[2] * no[2]).sqrt();
            if len > 0.0 {
                *no = [no[0] / len, no[1] / len, no[2] / len];
            }
        }
        normals
    }
}

/// Objects holding vertex references, for object remap (`Main` subset).
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub object_vert_refs: Vec<Vec<i32>>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
}

impl BMHeader {
    pub fn flag_test(&self, flag: u8) -> bool {
        self.hflag & flag != 0
    }
    pub fn flag_enable(&mut self, flag: u8) {
        self.hflag |= flag;
    }
    pub fn flag_disable(&mut self, flag: u8) {
        self.hflag &= !flag;
    }
}

/// A BMesh custom-data layer.
#[derive(Clone, Debug, PartialEq)]
pub struct BMLayer {
    pub name: String,
    pub kind: AttrKind,
    pub uid: i32,
    pub flag_nocopy: bool,
    pub flag_external: bool,
}

impl BMLayer {
    pub fn new(name: &str, kind: AttrKind) -> Self {
        Self {
            name: name.to_string(),
            kind,
            uid: 0,
            flag_nocopy: false,
            flag_external: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BMVert {
    pub head: BMHeader,
    pub co: Float3,
    pub no: Float3,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug, Default)]
pub struct BMEdge {
    pub head: BMHeader,
    pub v1: usize,
    pub v2: usize,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug, Default)]
pub struct BMLoop {
    pub head: BMHeader,
    pub v: usize,
    pub e: usize,
    pub f: usize,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub head: BMHeader,
    pub loops: Vec<usize>,
    pub no: Float3,
    pub mat_nr: i16,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BMEditSelection {
    pub htype: u8,
    pub index: usize,
}

/// Minimal local `BMesh`.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
    pub vdata: Vec<BMLayer>,
    pub edata: Vec<BMLayer>,
    pub ldata: Vec<BMLayer>,
    pub pdata: Vec<BMLayer>,
    pub totvertsel: i32,
    pub totedgesel: i32,
    pub totfacesel: i32,
    pub elem_index_dirty: u8,
    pub act_face: Option<usize>,
    pub selected: Vec<BMEditSelection>,
    pub shapenr: i32,
    pub uv_select_sync_valid: bool,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
}

impl BMesh {
    pub fn totvert(&self) -> i32 {
        self.verts.len() as i32
    }
    pub fn totedge(&self) -> i32 {
        self.edges.len() as i32
    }
    pub fn totloop(&self) -> i32 {
        self.loops.len() as i32
    }
    pub fn totface(&self) -> i32 {
        self.faces.len() as i32
    }
    pub fn layers(&self, domain: AttrDomain) -> &[BMLayer] {
        match domain {
            AttrDomain::Point => &self.vdata,
            AttrDomain::Edge => &self.edata,
            AttrDomain::Face => &self.pdata,
            AttrDomain::Corner => &self.ldata,
        }
    }
    pub fn layers_mut(&mut self, domain: AttrDomain) -> &mut Vec<BMLayer> {
        match domain {
            AttrDomain::Point => &mut self.vdata,
            AttrDomain::Edge => &mut self.edata,
            AttrDomain::Face => &mut self.pdata,
            AttrDomain::Corner => &mut self.ldata,
        }
    }
    fn default_block(layers: &[BMLayer]) -> Vec<AttrValue> {
        layers.iter().map(|l| l.kind.default_value()).collect()
    }
    pub fn vert_create(&mut self, co: Float3) -> usize {
        let index = self.verts.len();
        self.verts.push(BMVert {
            head: BMHeader {
                index: index as i32,
                htype: BM_VERT,
                hflag: 0,
            },
            co,
            no: [0.0; 3],
            data: Self::default_block(&self.vdata),
        });
        index
    }
    pub fn edge_create(&mut self, v1: usize, v2: usize) -> usize {
        let index = self.edges.len();
        self.edges.push(BMEdge {
            head: BMHeader {
                index: index as i32,
                htype: BM_EDGE,
                hflag: 0,
            },
            v1,
            v2,
            data: Self::default_block(&self.edata),
        });
        index
    }
    pub fn face_create(&mut self, verts: &[usize], edges: &[usize]) -> Option<usize> {
        if verts.len() < 3 || verts.len() != edges.len() {
            return None;
        }
        let face_index = self.faces.len();
        let mut loops = Vec::with_capacity(verts.len());
        for (&v, &e) in verts.iter().zip(edges) {
            loops.push(self.loops.len());
            self.loops.push(BMLoop {
                head: BMHeader {
                    index: self.loops.len() as i32,
                    htype: BM_LOOP,
                    hflag: 0,
                },
                v,
                e,
                f: face_index,
                data: Self::default_block(&self.ldata),
            });
        }
        self.faces.push(BMFace {
            head: BMHeader {
                index: face_index as i32,
                htype: BM_FACE,
                hflag: 0,
            },
            loops,
            no: [0.0; 3],
            mat_nr: 0,
            data: Self::default_block(&self.pdata),
        });
        Some(face_index)
    }
    pub fn face_normal_update(&mut self, f: usize) {
        let verts: Vec<usize> = self.faces[f].loops.iter().map(|&l| self.loops[l].v).collect();
        let mut no = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = self.verts[verts[i]].co;
            let b = self.verts[verts[(i + 1) % verts.len()]].co;
            no[0] += (a[1] - b[1]) * (a[2] + b[2]);
            no[1] += (a[2] - b[2]) * (a[0] + b[0]);
            no[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let len = (no[0] * no[0] + no[1] * no[1] + no[2] * no[2]).sqrt();
        self.faces[f].no = if len > 0.0 {
            [no[0] / len, no[1] / len, no[2] / len]
        } else {
            [0.0; 3]
        };
    }
}

/// `BMeshFromMeshParams`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BMeshFromMeshParams {
    pub calc_face_normal: bool,
    pub calc_vert_normal: bool,
    pub add_key_index: bool,
    pub use_shapekey: bool,
    pub active_shapekey: i32,
    pub cd_mask_extra: CustomDataMeshMasks,
}

/// `BMeshToMeshParams`.
#[derive(Clone, Copy, Debug, Default)]
pub struct BMeshToMeshParams {
    pub calc_object_remap: bool,
    pub update_shapekey_indices: bool,
    pub active_shapekey_to_mvert: bool,
    pub cd_mask_extra: CustomDataMeshMasks,
}

/// `BM_attribute_stored_in_bmesh_builtin`.
pub fn bm_attribute_stored_in_bmesh_builtin(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    if name.starts_with('.') {
        return matches!(
            name,
            ".edge_verts"
                | ".corner_vert"
                | ".corner_edge"
                | ".hide_vert"
                | ".hide_edge"
                | ".hide_poly"
                | ".select_vert"
                | ".select_edge"
                | ".select_poly"
                | ".uv_select_vert"
                | ".uv_select_edge"
                | ".uv_select_face"
        );
    }
    matches!(
        name,
        "position" | "uv_seam" | "material_index" | "sharp_face" | "sharp_edge"
    )
}

/// UV pin layer name for a UV map (`BKE_uv_map_pin_name_get`).
pub fn uv_map_pin_name(uv_name: &str) -> String {
    format!(".{uv_name}.pin")
}

/* ------------------------------------------------------------------ */
/* Mesh -> BMesh.                                                     */

/// `MeshToBMeshLayerInfo` (values cloned; upstream holds spans).
#[derive(Clone, Debug)]
pub struct MeshToBMeshLayerInfo {
    pub name: String,
    pub kind: AttrKind,
    pub bmesh_layer_index: usize,
    pub values: AttrStorage,
}

/// `mesh_to_bm_copy_info_calc`: for each mesh attribute not stored in
/// BMesh builtins and each legacy layer passing the mask, ensure a
/// BMesh layer and record the source values.
fn mesh_to_bm_copy_info_calc(
    bm: &mut BMesh,
    mesh: &Mesh,
    domain: AttrDomain,
    cd_mask: u64,
) -> Vec<MeshToBMeshLayerInfo> {
    let mut infos = Vec::new();
    let attributes: Vec<Attribute> = mesh
        .attributes
        .iter()
        .filter(|a| a.domain == domain)
        .cloned()
        .collect();
    for attr in &attributes {
        if bm_attribute_stored_in_bmesh_builtin(&attr.name) {
            continue;
        }
        let kind = attr.kind();
        if kind.mask_bit() & cd_mask == 0 {
            continue;
        }
        let layer_index = ensure_bm_layer(bm, domain, &attr.name, kind);
        infos.push(MeshToBMeshLayerInfo {
            name: attr.name.clone(),
            kind,
            bmesh_layer_index: layer_index,
            values: attr.values.clone(),
        });
    }
    for layer in mesh.legacy_layers(domain) {
        if layer.kind.mask_bit() & cd_mask == 0 || layer.flag_nocopy {
            continue;
        }
        let layer_index = ensure_bm_layer(bm, domain, &layer.name, layer.kind);
        infos.push(MeshToBMeshLayerInfo {
            name: layer.name.clone(),
            kind: layer.kind,
            bmesh_layer_index: layer_index,
            values: AttrStorage::Array(layer.values.clone()),
        });
    }
    infos
}

/// Ensure a BMesh layer exists, extending existing element blocks.
fn ensure_bm_layer(bm: &mut BMesh, domain: AttrDomain, name: &str, kind: AttrKind) -> usize {
    if let Some(i) = bm
        .layers(domain)
        .iter()
        .position(|l| l.name == name && l.kind == kind)
    {
        return i;
    }
    bm.layers_mut(domain).push(BMLayer::new(name, kind));
    let default = kind.default_value();
    match domain {
        AttrDomain::Point => {
            for v in &mut bm.verts {
                v.data.push(default.clone());
            }
        }
        AttrDomain::Edge => {
            for e in &mut bm.edges {
                e.data.push(default.clone());
            }
        }
        AttrDomain::Face => {
            for f in &mut bm.faces {
                f.data.push(default.clone());
            }
        }
        AttrDomain::Corner => {
            for l in &mut bm.loops {
                l.data.push(default.clone());
            }
        }
    }
    bm.layers(domain).len() - 1
}

/// `mesh_attributes_copy_to_bmesh_block`.
fn mesh_attributes_copy_to_bmesh_block(
    infos: &[MeshToBMeshLayerInfo],
    src_index: usize,
    block: &mut [AttrValue],
) {
    for info in infos {
        if let Some(value) = info.values.get(src_index) {
            block[info.bmesh_layer_index] = value.clone();
        }
    }
}

/// `get_mesh_to_bm_custom_data`: layer layout from an existing BMesh
/// (for appending to a non-empty mesh, shape keys excluded by caller).
fn get_mesh_to_bm_custom_data(bm: &BMesh, domain: AttrDomain) -> Vec<BMLayer> {
    bm.layers(domain).to_vec()
}

/// Shape-key layer indices in vdata (`CD_SHAPEKEY` layers).
fn shape_key_layers(bm: &BMesh) -> Vec<usize> {
    bm.vdata
        .iter()
        .enumerate()
        .filter(|(_, l)| l.kind == AttrKind::ShapeKey)
        .map(|(i, _)| i)
        .collect()
}

/// `BM_mesh_bm_from_me`: build/append BMesh elements from a Mesh.
pub fn bm_mesh_bm_from_me(bm: &mut BMesh, mesh: &Mesh, params: &BMeshFromMeshParams) {
    let is_new = bm.totvert() == 0 && bm.totedge() == 0 && bm.totface() == 0;
    let mut cd_mask = CustomDataMeshMasks::all();
    cd_mask.update(&params.cd_mask_extra);

    // UV pin attributes become temporary bool layers on loops.
    let mut pin_layers: Vec<(String, Vec<bool>)> = Vec::new();
    for attr in &mesh.attributes {
        if attr.domain == AttrDomain::Corner
            && attr.name.starts_with('.')
            && attr.name.ends_with(".pin")
        {
            let uv_name = attr.name[1..attr.name.len() - 4].to_string();
            pin_layers.push((
                uv_name,
                (0..mesh.corners_num() as usize)
                    .map(|i| attr.values.get(i).is_some_and(|v| v.as_bool()))
                    .collect(),
            ));
        }
    }

    if is_new && mesh.positions.is_empty() {
        // Copy the (empty) data layout so later code sees the layers.
        for domain in [
            AttrDomain::Point,
            AttrDomain::Edge,
            AttrDomain::Face,
            AttrDomain::Corner,
        ] {
            let _ = mesh_to_bm_copy_info_calc(bm, mesh, domain, cd_mask.mask_for(domain));
        }
        return;
    }

    // Copy-info per domain (ensures layers before elements exist).
    let vert_infos = mesh_to_bm_copy_info_calc(bm, mesh, AttrDomain::Point, cd_mask.vmask);
    let edge_infos = mesh_to_bm_copy_info_calc(bm, mesh, AttrDomain::Edge, cd_mask.emask);
    let face_infos = mesh_to_bm_copy_info_calc(bm, mesh, AttrDomain::Face, cd_mask.pmask);
    let loop_infos = mesh_to_bm_copy_info_calc(bm, mesh, AttrDomain::Corner, cd_mask.lmask);
    for (uv_name, _) in &pin_layers {
        ensure_bm_layer(bm, AttrDomain::Corner, &uv_map_pin_name(uv_name), AttrKind::Bool);
    }

    bm.active_uv_map = mesh.active_uv_map.clone();
    bm.default_uv_map = mesh.default_uv_map.clone();

    // Shape keys (original meshes only, when requested).
    let mut shapekey_offset: Option<Vec<usize>> = None;
    let mut active_key_coords: Option<Vec<Float3>> = None;
    let use_shapekey = params.use_shapekey && mesh.is_original && mesh.key.is_some();
    if use_shapekey {
        let key = mesh.key.as_ref().expect("checked");
        if params.active_shapekey > 0
            && (params.active_shapekey as usize) <= key.blocks.len()
        {
            let block = &key.blocks[params.active_shapekey as usize - 1];
            if block.totelem() == mesh.verts_num() {
                active_key_coords = Some(block.data.clone());
            }
        }
        let mut offsets = Vec::new();
        for block in &key.blocks {
            let index = ensure_bm_layer(bm, AttrDomain::Point, &block.name, AttrKind::ShapeKey);
            bm.vdata[index].uid = block.uid;
            offsets.push(index);
        }
        shapekey_offset = Some(offsets);
        if params.add_key_index {
            ensure_bm_layer(bm, AttrDomain::Point, "", AttrKind::ShapeKeyIndex);
        }
    }

    let v_offset = bm.verts.len();
    let e_offset = bm.edges.len();
    let f_offset = bm.faces.len();

    // Vertices.
    let hide_vert = mesh.bool_attribute(".hide_vert", AttrDomain::Point);
    let select_vert = mesh.bool_attribute(".select_vert", AttrDomain::Point);
    let vert_normals = if params.calc_vert_normal {
        mesh.vert_normals()
    } else {
        Vec::new()
    };
    let key_index_layer = bm
        .vdata
        .iter()
        .position(|l| l.kind == AttrKind::ShapeKeyIndex);
    for i in 0..mesh.positions.len() {
        let co = active_key_coords
            .as_ref()
            .map_or(mesh.positions[i], |coords| coords[i]);
        let v = bm.vert_create(co);
        if !vert_normals.is_empty() {
            bm.verts[v].no = vert_normals[i];
        }
        if hide_vert.get(i).copied().unwrap_or(false) {
            bm.verts[v].head.flag_enable(BM_ELEM_HIDDEN);
        } else if select_vert.get(i).copied().unwrap_or(false) {
            bm.verts[v].head.flag_enable(BM_ELEM_SELECT);
            bm.totvertsel += 1;
        }
        mesh_attributes_copy_to_bmesh_block(&vert_infos, i, &mut bm.verts[v].data);
        if let (Some(offsets), Some(key)) = (&shapekey_offset, &mesh.key) {
            for (block, &layer) in key.blocks.iter().zip(offsets) {
                if i < block.data.len() {
                    bm.verts[v].data[layer] = AttrValue::Float3(block.data[i]);
                }
            }
        }
        if let Some(layer) = key_index_layer {
            bm.verts[v].data[layer] = AttrValue::Int(i as i32);
        }
    }

    // Edges.
    let hide_edge = mesh.bool_attribute(".hide_edge", AttrDomain::Edge);
    let select_edge = mesh.bool_attribute(".select_edge", AttrDomain::Edge);
    let uv_seam = mesh.bool_attribute("uv_seam", AttrDomain::Edge);
    let sharp_edge = mesh.bool_attribute("sharp_edge", AttrDomain::Edge);
    for i in 0..mesh.edges.len() {
        let e = bm.edge_create(
            v_offset + mesh.edges[i][0] as usize,
            v_offset + mesh.edges[i][1] as usize,
        );
        if hide_edge.get(i).copied().unwrap_or(false) {
            bm.edges[e].head.flag_enable(BM_ELEM_HIDDEN);
        } else if select_edge.get(i).copied().unwrap_or(false) {
            bm.edges[e].head.flag_enable(BM_ELEM_SELECT);
            bm.totedgesel += 1;
        }
        if uv_seam.get(i).copied().unwrap_or(false) {
            bm.edges[e].head.flag_enable(BM_ELEM_SEAM);
        }
        if !sharp_edge.get(i).copied().unwrap_or(false) {
            bm.edges[e].head.flag_enable(BM_ELEM_SMOOTH);
        }
        mesh_attributes_copy_to_bmesh_block(&edge_infos, i, &mut bm.edges[e].data);
    }

    // Faces + loops.
    let hide_poly = mesh.bool_attribute(".hide_poly", AttrDomain::Face);
    let select_poly = mesh.bool_attribute(".select_poly", AttrDomain::Face);
    let sharp_face = mesh.bool_attribute("sharp_face", AttrDomain::Face);
    let material_index = mesh.int_attribute("material_index", AttrDomain::Face);
    let uv_select_vert = mesh.bool_attribute(".uv_select_vert", AttrDomain::Corner);
    let uv_select_edge = mesh.bool_attribute(".uv_select_edge", AttrDomain::Corner);
    let uv_select_face = mesh.bool_attribute(".uv_select_face", AttrDomain::Face);
    let has_uv_select = mesh.attribute(".uv_select_vert", AttrDomain::Corner).is_some()
        && mesh.attribute(".uv_select_edge", AttrDomain::Corner).is_some()
        && mesh.attribute(".uv_select_face", AttrDomain::Face).is_some();

    for i in 0..mesh.faces_num() as usize {
        let range = mesh.face_range(i);
        if range.len() < 3 {
            continue;
        }
        let verts: Vec<usize> = range
            .clone()
            .map(|j| v_offset + mesh.corner_verts[j] as usize)
            .collect();
        let edges: Vec<usize> = range
            .clone()
            .map(|j| e_offset + mesh.corner_edges[j] as usize)
            .collect();
        let Some(f) = bm.face_create(&verts, &edges) else {
            continue;
        };
        if hide_poly.get(i).copied().unwrap_or(false) {
            bm.faces[f].head.flag_enable(BM_ELEM_HIDDEN);
        } else if select_poly.get(i).copied().unwrap_or(false) {
            bm.faces[f].head.flag_enable(BM_ELEM_SELECT);
            bm.totfacesel += 1;
        }
        if !sharp_face.get(i).copied().unwrap_or(false) {
            bm.faces[f].head.flag_enable(BM_ELEM_SMOOTH);
        }
        bm.faces[f].mat_nr = material_index.get(i).copied().unwrap_or(0) as i16;
        mesh_attributes_copy_to_bmesh_block(&face_infos, i, &mut bm.faces[f].data);
        for (k, j) in range.enumerate() {
            let l = bm.faces[f].loops[k];
            mesh_attributes_copy_to_bmesh_block(&loop_infos, j, &mut bm.loops[l].data);
            for (uv_name, pins) in &pin_layers {
                let layer = bm
                    .ldata
                    .iter()
                    .position(|layer| layer.name == uv_map_pin_name(uv_name))
                    .expect("pin layer ensured");
                bm.loops[l].data[layer] =
                    AttrValue::Bool(pins.get(j).copied().unwrap_or(false));
            }
            if is_new && has_uv_select {
                if uv_select_vert.get(j).copied().unwrap_or(false) {
                    bm.loops[l].head.flag_enable(BM_ELEM_SELECT_UV);
                }
                if uv_select_edge.get(j).copied().unwrap_or(false) {
                    bm.loops[l].head.flag_enable(BM_ELEM_SELECT_UV_EDGE);
                }
            }
        }
        if is_new && has_uv_select && uv_select_face.get(i).copied().unwrap_or(false) {
            bm.faces[f].head.flag_enable(BM_ELEM_SELECT_UV);
        }
        if params.calc_face_normal {
            bm.face_normal_update(f);
        }
    }

    if mesh.act_face >= 0 && (mesh.act_face as usize) < mesh.faces_num() as usize {
        bm.act_face = Some(f_offset + mesh.act_face as usize);
    }

    // Selection history.
    if is_new {
        let mut seen: HashSet<(u8, usize)> = HashSet::new();
        for entry in &mesh.mselect {
            let (htype, index) = match entry.sel_type {
                ME_VSEL => (BM_VERT, entry.index as usize),
                ME_ESEL => (BM_EDGE, entry.index as usize),
                ME_FSEL => (BM_FACE, entry.index as usize),
                _ => continue,
            };
            let valid = match htype {
                BM_VERT => index < mesh.positions.len(),
                BM_EDGE => index < mesh.edges.len(),
                _ => index < mesh.faces_num() as usize,
            };
            if valid && seen.insert((htype, index)) {
                bm.selected.push(BMEditSelection { htype, index });
            }
        }
    } else {
        bm.selected.clear();
    }
    bm.elem_index_dirty = 0;
    bm.uv_select_sync_valid = mesh.uv_select_sync_valid;
    let _ = get_mesh_to_bm_custom_data(bm, AttrDomain::Point);
}

/* ------------------------------------------------------------------ */
/* BMesh -> Mesh.                                                     */

/// `bm_to_mesh_vertex_map`: map old vertex indices to new ones (-1 for
/// deleted), from the shape-key index layer.
fn bm_to_mesh_vertex_map(bm: &BMesh, old_verts_num: i32) -> Vec<i32> {
    let mut map = vec![-1i32; old_verts_num as usize];
    if let Some(layer) = bm
        .vdata
        .iter()
        .position(|l| l.kind == AttrKind::ShapeKeyIndex)
    {
        for (i, vert) in bm.verts.iter().enumerate() {
            let orig = vert.data[layer].as_int();
            if orig >= 0 && orig < old_verts_num {
                map[orig as usize] = i as i32;
            }
        }
    }
    map
}

/// Index of the shape-key layer for key block `i` (matched by name).
fn bm_shape_layer_index(bm: &BMesh, block: &KeyBlock) -> Option<usize> {
    bm.vdata
        .iter()
        .position(|l| l.kind == AttrKind::ShapeKey && l.name == block.name)
}

/// `bm_to_mesh_shape`: write BMesh locations back into shape-key blocks,
/// propagating basis edits to dependent keys, and set mesh positions.
fn bm_to_mesh_shape(
    bm: &BMesh,
    mesh: &mut Mesh,
    params: &BMeshToMeshParams,
    warnings: &mut Vec<String>,
) {
    let Some(key) = &mut mesh.key else { return };
    let shapenr = bm.shapenr;
    let active_index = if shapenr > 0 {
        (shapenr - 1) as usize
    } else {
        key.refkey
    };
    if active_index >= key.blocks.len() {
        return;
    }
    // Dependent keys of the active block (only when relative).
    let dependent = if key.type_relative {
        key.dependent_keys(active_index)
    } else {
        None
    };
    let layer_of: Vec<Option<usize>> = key
        .blocks
        .iter()
        .map(|block| bm_shape_layer_index(bm, block))
        .collect();
    let key_index_layer = bm
        .vdata
        .iter()
        .position(|l| l.kind == AttrKind::ShapeKeyIndex);

    // Resize blocks to the new vertex count (new verts get locations).
    for (i, block) in key.blocks.iter_mut().enumerate() {
        let old_len = block.data.len();
        block.data.resize(bm.verts.len(), [0.0; 3]);
        for j in old_len..bm.verts.len() {
            block.data[j] = bm.verts[j].co;
            let _ = i;
        }
    }

    for (j, vert) in bm.verts.iter().enumerate() {
        let orig = key_index_layer.map_or(ORIGINDEX_NONE, |layer| vert.data[layer].as_int());
        // Offset of the edited location from the stored active coords.
        let stored_active = layer_of[active_index]
            .map(|layer| vert.data[layer].as_float3())
            .unwrap_or(vert.co);
        let offset = [
            vert.co[0] - stored_active[0],
            vert.co[1] - stored_active[1],
            vert.co[2] - stored_active[2],
        ];
        for (i, block) in key.blocks.iter_mut().enumerate() {
            if i == active_index {
                block.data[j] = vert.co;
            } else if let Some(layer) = layer_of[i] {
                let mut co = vert.data[layer].as_float3();
                if dependent.as_ref().is_some_and(|mask| mask[i]) {
                    co = [co[0] + offset[0], co[1] + offset[1], co[2] + offset[2]];
                }
                block.data[j] = co;
            } else if orig >= 0 && (orig as usize) < block.data.len() {
                // No layer: keep the original block data for old verts.
                let keep = block.data[orig as usize];
                block.data[j] = keep;
            } else {
                if orig == ORIGINDEX_NONE {
                    warnings.push(format!(
                        "shape key '{}' missing layer data for new vertex",
                        block.name
                    ));
                }
                block.data[j] = vert.co;
            }
        }
    }

    // Mesh positions: basis coords, unless editing the basis or asked
    // to keep active-shapekey positions.
    let refkey = key.refkey;
    if params.active_shapekey_to_mvert || active_index == refkey {
        mesh.positions = bm.verts.iter().map(|v| v.co).collect();
    } else {
        mesh.positions = key.blocks[refkey].data.clone();
        mesh.positions.resize(bm.verts.len(), [0.0; 3]);
    }
}

/// Object vertex-reference remap (`BKE_object_foreach_id` subset):
/// references to deleted verts become -1, others follow the map.
fn object_remap(main: &mut Main, vertex_map: &[i32]) {
    for refs in &mut main.object_vert_refs {
        for r in refs.iter_mut() {
            if *r >= 0 && (*r as usize) < vertex_map.len() {
                *r = vertex_map[*r as usize];
            }
        }
    }
}

/// `BMeshToMeshLayerInfo`.
#[derive(Clone, Debug)]
pub struct BMeshToMeshLayerInfo {
    pub name: String,
    pub kind: AttrKind,
    pub bmesh_layer_index: usize,
    pub domain: AttrDomain,
}

/// `bm_to_mesh_copy_info_calc`: layers to copy back, skipping nocopy,
/// external, shape-key (handled separately) and mask-excluded layers.
fn bm_to_mesh_copy_info_calc(
    bm: &BMesh,
    domain: AttrDomain,
    cd_mask: u64,
) -> Vec<BMeshToMeshLayerInfo> {
    bm.layers(domain)
        .iter()
        .enumerate()
        .filter(|(_, layer)| {
            !layer.flag_nocopy
                && !layer.flag_external
                && layer.kind != AttrKind::ShapeKey
                && layer.kind != AttrKind::ShapeKeyIndex
                && layer.kind.mask_bit() & cd_mask != 0
        })
        .map(|(i, layer)| BMeshToMeshLayerInfo {
            name: layer.name.clone(),
            kind: layer.kind,
            bmesh_layer_index: i,
            domain,
        })
        .collect()
}

/// `AttrSingleValueChecker`: tracks whether all values are identical,
/// allowing single-value storage.
#[derive(Clone, Debug, Default)]
pub struct AttrSingleValueChecker {
    first: Option<AttrValue>,
    all_same: bool,
}

impl AttrSingleValueChecker {
    pub fn new() -> Self {
        Self {
            first: None,
            all_same: true,
        }
    }
    pub fn update(&mut self, value: &AttrValue) {
        match &self.first {
            None => self.first = Some(value.clone()),
            Some(first) => {
                if first != value {
                    self.all_same = false;
                }
            }
        }
    }
    pub fn is_single(&self) -> bool {
        self.all_same && self.first.is_some()
    }
}

/// Copy one domain's layers into mesh attributes / legacy layers,
/// applying single-value optimization to attribute kinds.
fn add_bm_cd_to_mesh(
    mesh: &mut Mesh,
    infos: &[BMeshToMeshLayerInfo],
    blocks: &[&[AttrValue]],
) {
    for info in infos {
        let values: Vec<AttrValue> = blocks
            .iter()
            .map(|block| block[info.bmesh_layer_index].clone())
            .collect();
        if info.kind.is_attribute_type() {
            let mut checker = AttrSingleValueChecker::new();
            for value in &values {
                checker.update(value);
            }
            let storage = if checker.is_single() && !values.is_empty() {
                AttrStorage::Single(values[0].clone())
            } else {
                AttrStorage::Array(values)
            };
            mesh.attributes.push(Attribute {
                name: info.name.clone(),
                domain: info.domain,
                values: storage,
            });
        } else {
            mesh.legacy_layers_mut(info.domain).push(LegacyLayer {
                name: info.name.clone(),
                kind: info.kind,
                values,
                flag_external: false,
                flag_nocopy: false,
            });
        }
    }
}

/// `bm_mesh_bm_to_me` core (compact flag selects the compact variant).
fn bm_mesh_bm_to_me_impl(
    bm: &BMesh,
    mesh: &mut Mesh,
    params: &BMeshToMeshParams,
    compact: bool,
    only_select_and_hide: bool,
    main: Option<&mut Main>,
    warnings: &mut Vec<String>,
) {
    let old_verts_num = mesh.verts_num();
    let active_name = mesh.attributes_active_name.clone();

    let mut cd_mask = CustomDataMeshMasks::all();
    cd_mask.update(&params.cd_mask_extra);

    // Clear geometry + attributes (key and identity are kept).
    mesh.positions.clear();
    mesh.edges.clear();
    mesh.face_offsets = vec![0];
    mesh.corner_verts.clear();
    mesh.corner_edges.clear();
    mesh.attributes.clear();
    mesh.vert_legacy.clear();
    mesh.edge_legacy.clear();
    mesh.face_legacy.clear();
    mesh.corner_legacy.clear();
    mesh.mselect.clear();

    // Need-detection for optional builtin attributes.
    let need_hide_vert = bm.verts.iter().any(|v| v.head.flag_test(BM_ELEM_HIDDEN));
    let need_select_vert = bm.verts.iter().any(|v| v.head.flag_test(BM_ELEM_SELECT));
    let need_hide_edge = bm.edges.iter().any(|e| e.head.flag_test(BM_ELEM_HIDDEN));
    let need_select_edge = bm.edges.iter().any(|e| e.head.flag_test(BM_ELEM_SELECT));
    let need_hide_poly = bm.faces.iter().any(|f| f.head.flag_test(BM_ELEM_HIDDEN));
    let need_select_poly = bm.faces.iter().any(|f| f.head.flag_test(BM_ELEM_SELECT));
    let need_sharp_face = !only_select_and_hide
        && bm.faces.iter().any(|f| !f.head.flag_test(BM_ELEM_SMOOTH));
    let need_sharp_edge = !only_select_and_hide
        && bm.edges.iter().any(|e| !e.head.flag_test(BM_ELEM_SMOOTH));
    let need_seam = !only_select_and_hide
        && bm.edges.iter().any(|e| e.head.flag_test(BM_ELEM_SEAM));
    let need_material = !only_select_and_hide && bm.faces.iter().any(|f| f.mat_nr != 0);
    let need_uv_select = !only_select_and_hide
        && (bm.loops.iter().any(|l| l.head.flag_test(BM_ELEM_SELECT_UV))
            || bm.faces.iter().any(|f| f.head.flag_test(BM_ELEM_SELECT_UV)));

    // Verts.
    mesh.positions = bm.verts.iter().map(|v| v.co).collect();
    let mut add_bool = |mesh: &mut Mesh, name: &str, domain: AttrDomain, values: Vec<bool>| {
        mesh.attributes.push(Attribute {
            name: name.to_string(),
            domain,
            values: AttrStorage::Array(values.into_iter().map(AttrValue::Bool).collect()),
        });
    };
    if need_hide_vert {
        add_bool(
            mesh,
            ".hide_vert",
            AttrDomain::Point,
            bm.verts.iter().map(|v| v.head.flag_test(BM_ELEM_HIDDEN)).collect(),
        );
    }
    if need_select_vert {
        add_bool(
            mesh,
            ".select_vert",
            AttrDomain::Point,
            bm.verts.iter().map(|v| v.head.flag_test(BM_ELEM_SELECT)).collect(),
        );
    }

    // Edges.
    mesh.edges = bm
        .edges
        .iter()
        .map(|e| [e.v1 as i32, e.v2 as i32])
        .collect();
    if need_hide_edge {
        add_bool(
            mesh,
            ".hide_edge",
            AttrDomain::Edge,
            bm.edges.iter().map(|e| e.head.flag_test(BM_ELEM_HIDDEN)).collect(),
        );
    }
    if need_select_edge {
        add_bool(
            mesh,
            ".select_edge",
            AttrDomain::Edge,
            bm.edges.iter().map(|e| e.head.flag_test(BM_ELEM_SELECT)).collect(),
        );
    }
    if need_seam {
        add_bool(
            mesh,
            "uv_seam",
            AttrDomain::Edge,
            bm.edges.iter().map(|e| e.head.flag_test(BM_ELEM_SEAM)).collect(),
        );
    }
    if need_sharp_edge {
        add_bool(
            mesh,
            "sharp_edge",
            AttrDomain::Edge,
            bm.edges
                .iter()
                .map(|e| !e.head.flag_test(BM_ELEM_SMOOTH))
                .collect(),
        );
    }

    // Faces + corners.
    for face in &bm.faces {
        for &l in &face.loops {
            mesh.corner_verts.push(bm.loops[l].v as i32);
            mesh.corner_edges.push(bm.loops[l].e as i32);
        }
        mesh.face_offsets.push(mesh.corner_verts.len() as i32);
    }
    if need_hide_poly {
        add_bool(
            mesh,
            ".hide_poly",
            AttrDomain::Face,
            bm.faces.iter().map(|f| f.head.flag_test(BM_ELEM_HIDDEN)).collect(),
        );
    }
    if need_select_poly {
        add_bool(
            mesh,
            ".select_poly",
            AttrDomain::Face,
            bm.faces.iter().map(|f| f.head.flag_test(BM_ELEM_SELECT)).collect(),
        );
    }
    if need_sharp_face {
        add_bool(
            mesh,
            "sharp_face",
            AttrDomain::Face,
            bm.faces
                .iter()
                .map(|f| !f.head.flag_test(BM_ELEM_SMOOTH))
                .collect(),
        );
    }
    if need_material {
        mesh.attributes.push(Attribute {
            name: "material_index".to_string(),
            domain: AttrDomain::Face,
            values: AttrStorage::Array(
                bm.faces
                    .iter()
                    .map(|f| AttrValue::Int(f.mat_nr as i32))
                    .collect(),
            ),
        });
    }
    if need_uv_select {
        add_bool(
            mesh,
            ".uv_select_vert",
            AttrDomain::Corner,
            bm.loops
                .iter()
                .map(|l| l.head.flag_test(BM_ELEM_SELECT_UV))
                .collect(),
        );
        add_bool(
            mesh,
            ".uv_select_edge",
            AttrDomain::Corner,
            bm.loops
                .iter()
                .map(|l| l.head.flag_test(BM_ELEM_SELECT_UV_EDGE))
                .collect(),
        );
        add_bool(
            mesh,
            ".uv_select_face",
            AttrDomain::Face,
            bm.faces
                .iter()
                .map(|f| f.head.flag_test(BM_ELEM_SELECT_UV))
                .collect(),
        );
    }

    // Generic attributes / legacy layers per domain.
    if !only_select_and_hide {
        let vert_blocks: Vec<&[AttrValue]> =
            bm.verts.iter().map(|v| v.data.as_slice()).collect();
        add_bm_cd_to_mesh(
            mesh,
            &bm_to_mesh_copy_info_calc(bm, AttrDomain::Point, cd_mask.vmask),
            &vert_blocks,
        );
        let edge_blocks: Vec<&[AttrValue]> =
            bm.edges.iter().map(|e| e.data.as_slice()).collect();
        add_bm_cd_to_mesh(
            mesh,
            &bm_to_mesh_copy_info_calc(bm, AttrDomain::Edge, cd_mask.emask),
            &edge_blocks,
        );
        let face_blocks: Vec<&[AttrValue]> =
            bm.faces.iter().map(|f| f.data.as_slice()).collect();
        add_bm_cd_to_mesh(
            mesh,
            &bm_to_mesh_copy_info_calc(bm, AttrDomain::Face, cd_mask.pmask),
            &face_blocks,
        );
        let loop_blocks: Vec<&[AttrValue]> =
            bm.loops.iter().map(|l| l.data.as_slice()).collect();
        add_bm_cd_to_mesh(
            mesh,
            &bm_to_mesh_copy_info_calc(bm, AttrDomain::Corner, cd_mask.lmask),
            &loop_blocks,
        );
    }

    // Loose element tagging.
    let mut vert_has_edge = vec![false; bm.verts.len()];
    for edge in &bm.edges {
        vert_has_edge[edge.v1] = true;
        vert_has_edge[edge.v2] = true;
    }
    mesh.loose_verts = Some(vert_has_edge.iter().any(|&has| !has));
    let mut edge_has_face = vec![false; bm.edges.len()];
    for l in &bm.loops {
        edge_has_face[l.e] = true;
    }
    mesh.loose_edges = Some(edge_has_face.iter().any(|&has| !has));

    mesh.act_face = bm.act_face.map_or(-1, |f| f as i32);
    mesh.uv_select_sync_valid = bm.uv_select_sync_valid;
    mesh.active_uv_map = bm.active_uv_map.clone();
    mesh.default_uv_map = bm.default_uv_map.clone();

    if !compact {
        // Shape keys + positions from basis.
        if mesh.key.is_some() {
            bm_to_mesh_shape(bm, mesh, params, warnings);
        }
        // Selection history.
        for entry in &bm.selected {
            let sel_type = match entry.htype {
                BM_VERT => ME_VSEL,
                BM_EDGE => ME_ESEL,
                BM_FACE => ME_FSEL,
                _ => continue,
            };
            mesh.mselect.push(MSelect {
                sel_type,
                index: entry.index as i32,
            });
        }
        // Object remap.
        if params.calc_object_remap && old_verts_num > 0 {
            if let Some(main) = main {
                let map = bm_to_mesh_vertex_map(bm, old_verts_num);
                object_remap(main, &map);
            }
        }
    }
    mesh.deformed_only = compact;

    // Restore the active attribute by name.
    mesh.attributes_active_index = mesh
        .attributes
        .iter()
        .position(|a| a.name == active_name)
        .map_or(-1, |i| i as i32);
    mesh.attributes_active_name = active_name;
}

/// `BM_mesh_bm_to_me`.
pub fn bm_mesh_bm_to_me(
    bm: &BMesh,
    mesh: &mut Mesh,
    params: &BMeshToMeshParams,
    main: Option<&mut Main>,
    warnings: &mut Vec<String>,
) {
    bm_mesh_bm_to_me_impl(bm, mesh, params, false, false, main, warnings);
}

/// `BM_mesh_bm_to_me_compact`: deformed-only, no shape keys/history.
pub fn bm_mesh_bm_to_me_compact(
    bm: &BMesh,
    mesh: &mut Mesh,
    params: &BMeshToMeshParams,
    warnings: &mut Vec<String>,
) {
    debug_assert!(mesh.positions.is_empty(), "compact destination must be empty");
    bm_mesh_bm_to_me_impl(bm, mesh, params, true, false, None, warnings);
}

/// `BM_mesh_bm_to_me_for_eval`: derived-mesh mask minus shape keys.
pub fn bm_mesh_bm_to_me_for_eval(
    bm: &BMesh,
    mesh: &mut Mesh,
    params: &BMeshToMeshParams,
    warnings: &mut Vec<String>,
) {
    let mut params = *params;
    params.cd_mask_extra.vmask &= !AttrKind::ShapeKey.mask_bit();
    bm_mesh_bm_to_me_compact(bm, mesh, &params, warnings);
}

/// `BM_mesh_bm_to_me_only_select_and_hide`.
pub fn bm_mesh_bm_to_me_only_select_and_hide(
    bm: &BMesh,
    mesh: &mut Mesh,
    params: &BMeshToMeshParams,
    warnings: &mut Vec<String>,
) {
    bm_mesh_bm_to_me_impl(bm, mesh, params, false, true, None, warnings);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        let mut mesh = Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![0, 1, 2, 3],
            act_face: 0,
            is_original: true,
            ..Default::default()
        };
        mesh.attributes.push(Attribute {
            name: "weight".to_string(),
            domain: AttrDomain::Point,
            values: AttrStorage::Array(vec![
                AttrValue::Float(0.5),
                AttrValue::Float(0.5),
                AttrValue::Float(0.5),
                AttrValue::Float(0.5),
            ]),
        });
        mesh.attributes.push(Attribute {
            name: ".select_vert".to_string(),
            domain: AttrDomain::Point,
            values: AttrStorage::Array(vec![
                AttrValue::Bool(true),
                AttrValue::Bool(false),
                AttrValue::Bool(false),
                AttrValue::Bool(false),
            ]),
        });
        mesh
    }

    #[test]
    fn round_trip_with_single_value_optimization() {
        let mesh = quad_mesh();
        let mut bm = BMesh::default();
        bm_mesh_bm_from_me(
            &mut bm,
            &mesh,
            &BMeshFromMeshParams {
                calc_face_normal: true,
                calc_vert_normal: true,
                ..Default::default()
            },
        );
        assert_eq!(bm.totvert(), 4);
        assert_eq!(bm.totface(), 1);
        assert_eq!(bm.faces[0].no, [0.0, 0.0, 1.0]);
        assert!(bm.verts[0].head.flag_test(BM_ELEM_SELECT));
        assert_eq!(bm.act_face, Some(0));

        let mut out = Mesh::default();
        let mut warnings = Vec::new();
        bm_mesh_bm_to_me(&bm, &mut out, &BMeshToMeshParams::default(), None, &mut warnings);
        assert_eq!(out.positions, mesh.positions);
        assert_eq!(out.faces_num(), 1);
        let weight = out.attribute("weight", AttrDomain::Point).unwrap();
        assert_eq!(
            weight.values,
            AttrStorage::Single(AttrValue::Float(0.5)),
            "constant attribute becomes single-valued"
        );
        assert!(out.attribute(".select_vert", AttrDomain::Point).is_some());
        assert_eq!(out.loose_verts, Some(false));
    }

    #[test]
    fn shape_key_basis_edit_propagates_to_dependent() {
        let mut mesh = quad_mesh();
        let basis: Vec<Float3> = mesh.positions.clone();
        let mut key1 = basis.clone();
        key1[0][2] = 1.0;
        mesh.key = Some(Key {
            blocks: vec![
                KeyBlock {
                    name: "Basis".to_string(),
                    uid: 1,
                    data: basis,
                    relative: 0,
                },
                KeyBlock {
                    name: "Key1".to_string(),
                    uid: 2,
                    data: key1,
                    relative: 0,
                },
            ],
            refkey: 0,
            type_relative: true,
            uidgen: 2,
        });
        let mut bm = BMesh::default();
        bm_mesh_bm_from_me(
            &mut bm,
            &mesh,
            &BMeshFromMeshParams {
                use_shapekey: true,
                add_key_index: true,
                active_shapekey: 1,
                ..Default::default()
            },
        );
        assert_eq!(shape_key_layers(&bm).len(), 2);
        bm.shapenr = 1;
        bm.verts[0].co[0] += 0.25; // Edit the basis.
        let mut warnings = Vec::new();
        bm_mesh_bm_to_me(
            &bm,
            &mut mesh,
            &BMeshToMeshParams::default(),
            None,
            &mut warnings,
        );
        let key = mesh.key.as_ref().unwrap();
        assert_eq!(key.blocks[0].data[0][0], 0.25);
        assert_eq!(key.blocks[1].data[0], [0.25, 0.0, 1.0], "offset propagated");
        assert_eq!(mesh.positions[0][0], 0.25, "basis positions restored");
    }

    #[test]
    fn only_select_and_hide_suppresses_other_attributes() {
        let mesh = quad_mesh();
        let mut bm = BMesh::default();
        bm_mesh_bm_from_me(&mut bm, &mesh, &BMeshFromMeshParams::default());
        bm.faces[0].mat_nr = 3;
        let mut out = Mesh::default();
        let mut warnings = Vec::new();
        bm_mesh_bm_to_me_only_select_and_hide(
            &bm,
            &mut out,
            &BMeshToMeshParams::default(),
            &mut warnings,
        );
        assert!(out.attribute("material_index", AttrDomain::Face).is_none());
        assert!(out.attribute("weight", AttrDomain::Point).is_none());
        assert!(out.attribute(".select_vert", AttrDomain::Point).is_some());
    }

    #[test]
    fn builtin_names_and_empty_mesh() {
        assert!(bm_attribute_stored_in_bmesh_builtin("position"));
        assert!(bm_attribute_stored_in_bmesh_builtin(".hide_vert"));
        assert!(!bm_attribute_stored_in_bmesh_builtin("weight"));
        assert!(!bm_attribute_stored_in_bmesh_builtin(""));
        let mut bm = BMesh::default();
        bm_mesh_bm_from_me(&mut bm, &Mesh::default(), &BMeshFromMeshParams::default());
        assert_eq!(bm.totvert(), 0);
    }
}
