// Core Mesh data-block: lifecycle (init/copy/clear), required attributes,
// UV/color attribute bookkeeping, spatial reordering for cache locality,
// texture space + orco, material-index ops, smooth/sharp flags,
// bounds, transforms and ordered-selection (mselect) handling.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh.cc";
pub const ORIGINAL_LINES: usize = 2295;
pub const STATUS: &str = "written-partial: blend-file write/read, ID/Main library management, depsgraph evaluation, BMesh conversion (to/from), implicit-sharing caches and runtime normal/BVH caches are represented as plain owned fields or omitted; attribute storage is a local typed map, not the full CustomData/AttributeStorage system; spatial organization reorders geometry+face/point/corner attributes but not edge-domain attributes or selection history remapping";

use std::collections::{BTreeMap, BTreeSet, HashMap};

pub type Vec3 = [f32; 3];

// Flag values verified against DNA_mesh_types.h / DNA_meshdata_types.h.
pub const ME_TEXSPACE_FLAG_AUTO: u8 = 1 << 0;
pub const ME_TEXSPACE_FLAG_AUTO_EVALUATED: u8 = 1 << 1;
pub const ME_EDIT_MIRROR_VERTEX_GROUPS: u8 = 1 << 0;
pub const ME_EDIT_PAINT_FACE_SEL: u8 = 1 << 3;
pub const ME_EDIT_MIRROR_TOPO: u8 = 1 << 4;
pub const ME_EDIT_PAINT_VERT_SEL: u8 = 1 << 5;
pub const ME_FLAG_UV_SELECT_SYNC_VALID: u16 = 1 << 3;
pub const ME_REMESH_REPROJECT_ATTRIBUTES: u16 = 1 << 8;
pub const ME_DS_EXPAND: u16 = 1 << 9;
pub const ME_SCULPT_DYNAMIC_TOPOLOGY: u16 = 1 << 10;
pub const ME_NO_OVERLAPPING_TOPOLOGY: u16 = 1 << 11;
pub const ME_REMESH_FIX_POLES: u16 = 1 << 13;
pub const ME_REMESH_REPROJECT_VOLUME: u16 = 1 << 14;
pub const ME_SYMMETRY_X: u8 = 1 << 0;
pub const ME_SYMMETRY_Y: u8 = 1 << 1;
pub const ME_SYMMETRY_Z: u8 = 1 << 2;
pub const ME_SYMMETRY_RADIAL: u8 = 1 << 3;
pub const REMESH_VOXEL: u8 = 0;
pub const REMESH_QUAD: u8 = 1;
pub const ME_VSEL: i32 = 0;
pub const ME_ESEL: i32 = 1;
pub const ME_FSEL: i32 = 2;
/// MAXMAT from DNA_material_types.h.
pub const MAXMAT: i32 = 32767 - 1;
const STACK_FIXED_DEPTH: i32 = 100;

/// AttrDomain values from BKE_attribute_enums.hh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i8)]
pub enum AttrDomain {
    Point = 0,
    Edge = 1,
    Face = 2,
    Corner = 3,
    Curve = 4,
    Instance = 5,
}

/// Attribute element kinds this file distinguishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrType {
    Bool,
    Int32,
    Int32_2D,
    Float,
    Float2,
    Float3,
    ColorByte,
    ColorFloat,
    String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttributeMetaData {
    pub domain: AttrDomain,
    pub data_type: AttrType,
}

/// Typed attribute payload (subset covering this file's operations).
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeData {
    Bool(Vec<bool>),
    Int(Vec<i32>),
    Float(Vec<f32>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<Vec3>),
    Color(Vec<[f32; 4]>),
}

impl AttributeData {
    pub fn len(&self) -> usize {
        match self {
            Self::Bool(v) => v.len(),
            Self::Int(v) => v.len(),
            Self::Float(v) => v.len(),
            Self::Float2(v) => v.len(),
            Self::Float3(v) => v.len(),
            Self::Color(v) => v.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn permuted(&self, order: &[usize]) -> Self {
        fn pick<T: Clone>(values: &[T], order: &[usize]) -> Vec<T> {
            order.iter().map(|&i| values[i].clone()).collect()
        }
        match self {
            Self::Bool(v) => Self::Bool(pick(v, order)),
            Self::Int(v) => Self::Int(pick(v, order)),
            Self::Float(v) => Self::Float(pick(v, order)),
            Self::Float2(v) => Self::Float2(pick(v, order)),
            Self::Float3(v) => Self::Float3(pick(v, order)),
            Self::Color(v) => Self::Color(pick(v, order)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Attribute {
    pub meta: AttributeMetaData,
    pub data: AttributeData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MSelect {
    pub index: i32,
    pub kind: i32,
}

#[derive(Clone, Debug, Default)]
pub struct DeformWeight {
    pub group: u32,
    pub weight: f32,
}

#[derive(Clone, Debug, Default)]
pub struct DeformVert {
    pub weights: Vec<DeformWeight>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn center(&self) -> Vec3 {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
            (self.min[2] + self.max[2]) * 0.5,
        ]
    }
    pub fn merge(self, other: Bounds) -> Bounds {
        let mut out = self;
        for axis in 0..3 {
            out.min[axis] = out.min[axis].min(other.min[axis]);
            out.max[axis] = out.max[axis].max(other.max[axis]);
        }
        out
    }
}

fn negative_bounds() -> Bounds {
    Bounds { min: [f32::MAX; 3], max: [f32::MIN; 3] }
}

/// One node of the spatial-organization tree stored after reordering.
#[derive(Clone, Debug, Default)]
pub struct MeshGroup {
    pub parent: i32,
    pub children_offset: usize,
    pub corners_count: usize,
    pub unique_verts: std::ops::Range<usize>,
    pub faces: std::ops::Range<usize>,
    pub shared_verts: Vec<i32>,
}

#[derive(Clone, Debug)]
pub struct MeshRuntime {
    pub deformed_only: bool,
    pub is_original_bmesh: bool,
    pub bounds_cache: Option<Bounds>,
    pub max_material_index: Option<Option<i32>>,
    pub spatial_groups: Option<Vec<MeshGroup>>,
    pub face_winding_changed: bool,
    pub positions_changed: bool,
    pub topology_changed: bool,
}

impl Default for MeshRuntime {
    fn default() -> Self {
        Self {
            deformed_only: false,
            is_original_bmesh: false,
            bounds_cache: None,
            max_material_index: None,
            spatial_groups: None,
            face_winding_changed: false,
            positions_changed: false,
            topology_changed: false,
        }
    }
}

/// Local Mesh data-block (duplicated neighbour type; see STATUS).
#[derive(Clone, Debug)]
pub struct Mesh {
    pub name: String,
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub attributes: BTreeMap<String, Attribute>,
    pub deform_verts: Vec<DeformVert>,
    pub vertex_group_names: Vec<String>,
    pub vertex_group_active_index: i32,
    pub attributes_active_index: i32,
    pub mselect: Vec<MSelect>,
    pub act_face: i32,
    /// Materials are opaque slot ids; `None` is an empty slot.
    pub materials: Vec<Option<String>>,
    /// Shape-key position layers by key-block name.
    pub shape_keys: Vec<(String, Vec<Vec3>)>,
    pub texspace_location: Vec3,
    pub texspace_size: Vec3,
    pub texspace_flag: u8,
    pub editflag: u8,
    pub flag: u16,
    pub remesh_voxel_size: f32,
    pub remesh_voxel_adaptivity: f32,
    pub remesh_mode: u8,
    pub symmetry: u8,
    pub face_sets_color_seed: i32,
    pub face_sets_color_default: i32,
    pub active_color_attribute: Option<String>,
    pub default_color_attribute: Option<String>,
    pub active_uv_map_attribute: Option<String>,
    pub default_uv_map_attribute: Option<String>,
    pub stencil_uv_map_attribute: Option<String>,
    pub clone_uv_map_attribute: Option<String>,
    pub totface_legacy: usize,
    pub runtime: MeshRuntime,
}

impl Default for Mesh {
    fn default() -> Self {
        Self::new_empty("")
    }
}

impl Mesh {
    /// `mesh_init_data`: DNA defaults plus empty attribute storage.
    pub fn new_empty(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            positions: Vec::new(),
            edges: Vec::new(),
            face_offsets: vec![0],
            corner_verts: Vec::new(),
            corner_edges: Vec::new(),
            attributes: BTreeMap::new(),
            deform_verts: Vec::new(),
            vertex_group_names: Vec::new(),
            vertex_group_active_index: 0,
            attributes_active_index: -1,
            mselect: Vec::new(),
            act_face: -1,
            materials: Vec::new(),
            shape_keys: Vec::new(),
            texspace_location: [0.0; 3],
            texspace_size: [1.0; 3],
            texspace_flag: ME_TEXSPACE_FLAG_AUTO,
            editflag: ME_EDIT_MIRROR_VERTEX_GROUPS,
            flag: ME_REMESH_REPROJECT_VOLUME | ME_REMESH_REPROJECT_ATTRIBUTES,
            remesh_voxel_size: 0.1,
            remesh_voxel_adaptivity: 0.0,
            remesh_mode: REMESH_VOXEL,
            symmetry: 0,
            face_sets_color_seed: 0,
            face_sets_color_default: 1,
            active_color_attribute: None,
            default_color_attribute: None,
            active_uv_map_attribute: None,
            default_uv_map_attribute: None,
            stencil_uv_map_attribute: None,
            clone_uv_map_attribute: None,
            totface_legacy: 0,
            runtime: MeshRuntime::default(),
        }
    }

    pub fn verts_num(&self) -> usize {
        self.positions.len()
    }
    pub fn edges_num(&self) -> usize {
        self.edges.len()
    }
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    pub fn corners_num(&self) -> usize {
        self.corner_verts.len()
    }
    pub fn face_range(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face] as usize..self.face_offsets[face + 1] as usize
    }
    pub fn face_verts(&self, face: usize) -> &[i32] {
        &self.corner_verts[self.face_range(face)]
    }
    pub fn domain_size(&self, domain: AttrDomain) -> usize {
        match domain {
            AttrDomain::Point => self.verts_num(),
            AttrDomain::Edge => self.edges_num(),
            AttrDomain::Face => self.faces_num(),
            AttrDomain::Corner => self.corners_num(),
            _ => 0,
        }
    }

    /// Memory footprint estimate (`Mesh::count_memory` analogue).
    pub fn count_memory(&self) -> usize {
        let mut bytes = self.positions.len() * 12
            + self.edges.len() * 8
            + self.face_offsets.len() * 4
            + self.corner_verts.len() * 4
            + self.corner_edges.len() * 4;
        for attr in self.attributes.values() {
            bytes += attr.data.len()
                * match attr.data {
                    AttributeData::Bool(_) => 1,
                    AttributeData::Int(_) | AttributeData::Float(_) => 4,
                    AttributeData::Float2(_) => 8,
                    AttributeData::Float3(_) => 12,
                    AttributeData::Color(_) => 16,
                };
        }
        bytes
    }

    pub fn clear_geometry(&mut self) {
        self.positions.clear();
        self.edges.clear();
        self.face_offsets = vec![0];
        self.corner_verts.clear();
        self.corner_edges.clear();
        self.attributes.clear();
        self.deform_verts.clear();
        self.mselect.clear();
        self.totface_legacy = 0;
        self.act_face = -1;
        self.runtime = MeshRuntime::default();
    }

    pub fn clear_geometry_and_metadata(&mut self) {
        self.clear_geometry();
        self.vertex_group_names.clear();
        self.active_color_attribute = None;
        self.default_color_attribute = None;
        self.active_uv_map_attribute = None;
        self.default_uv_map_attribute = None;
        self.stencil_uv_map_attribute = None;
        self.clone_uv_map_attribute = None;
    }

    pub fn tessface_clear(&mut self) {
        self.totface_legacy = 0;
    }

    /// Allocate face offsets for `faces_num` faces (first/last preset).
    pub fn face_offsets_ensure_alloc(&mut self, faces_num: usize, corners_num: usize) {
        if faces_num == 0 {
            self.face_offsets = vec![0];
            return;
        }
        self.face_offsets = vec![-1; faces_num + 1];
        self.face_offsets[0] = 0;
        self.face_offsets[faces_num] = corners_num as i32;
    }

    pub fn attribute_meta(&self, name: Option<&str>) -> Option<AttributeMetaData> {
        name.and_then(|n| self.attributes.get(n)).map(|a| a.meta)
    }

    pub fn uv_map_names(&self) -> Vec<String> {
        self.attributes
            .iter()
            .filter(|(_, attr)| is_uv_map(Some(attr.meta)))
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn active_uv_map_name(&self) -> &str {
        self.active_uv_map_attribute.as_deref().unwrap_or("")
    }
    pub fn default_uv_map_name(&self) -> &str {
        self.default_uv_map_attribute.as_deref().unwrap_or("")
    }
    pub fn active_or_default_uv_map_name(&self) -> &str {
        let active = self.active_uv_map_name();
        if active.is_empty() { self.default_uv_map_name() } else { active }
    }
    pub fn uv_maps_active_set(&mut self, name: &str) {
        self.active_uv_map_attribute =
            if name.is_empty() { None } else { Some(name.to_string()) };
    }
    pub fn uv_maps_default_set(&mut self, name: &str) {
        self.default_uv_map_attribute =
            if name.is_empty() { None } else { Some(name.to_string()) };
    }

    pub fn bounds_min_max(&mut self) -> Option<Bounds> {
        if self.positions.is_empty() {
            return None;
        }
        if let Some(bounds) = self.runtime.bounds_cache {
            return Some(bounds);
        }
        let mut bounds = Bounds { min: self.positions[0], max: self.positions[0] };
        for pos in &self.positions[1..] {
            for axis in 0..3 {
                bounds.min[axis] = bounds.min[axis].min(pos[axis]);
                bounds.max[axis] = bounds.max[axis].max(pos[axis]);
            }
        }
        self.runtime.bounds_cache = Some(bounds);
        Some(bounds)
    }

    pub fn bounds_set_eager(&mut self, bounds: Bounds) {
        self.runtime.bounds_cache = Some(bounds);
    }

    pub fn material_indices(&self) -> Vec<i32> {
        match self.attributes.get("material_index") {
            Some(Attribute { data: AttributeData::Int(values), .. }) => values.clone(),
            _ => vec![0; self.faces_num()],
        }
    }

    pub fn material_index_max(&mut self) -> Option<i32> {
        if let Some(cached) = self.runtime.max_material_index {
            return cached;
        }
        let result = if self.faces_num() == 0 {
            None
        } else {
            let max = self.material_indices().into_iter().max().unwrap_or(0);
            Some(max.clamp(0, MAXMAT))
        };
        self.runtime.max_material_index = Some(result);
        result
    }

    pub fn material_index_max_set_eager(&mut self, max: Option<i32>) {
        self.runtime.max_material_index = Some(max);
    }

    pub fn material_indices_used(&mut self) -> BTreeSet<i32> {
        let mut used = BTreeSet::new();
        if let Some(max) = self.material_index_max() {
            for index in self.material_indices() {
                used.insert(index.clamp(0, max));
            }
        }
        used
    }
}

pub fn mesh_attribute_required(name: &str) -> bool {
    matches!(name, "position" | ".corner_vert" | ".corner_edge" | ".edge_verts")
}

pub fn is_uv_map(meta: Option<AttributeMetaData>) -> bool {
    meta.is_some_and(|m| m.domain == AttrDomain::Corner && m.data_type == AttrType::Float2)
}

pub fn is_color_attribute(meta: Option<AttributeMetaData>) -> bool {
    meta.is_some_and(|m| {
        matches!(m.domain, AttrDomain::Point | AttrDomain::Corner)
            && matches!(m.data_type, AttrType::ColorByte | AttrType::ColorFloat)
    })
}

fn attribute_name_is_anonymous(name: &str) -> bool {
    name.starts_with(".anonymous") || name.is_empty()
}

/// Ensure skin-modifier attributes: radius 0.25 everywhere, first vert root.
pub fn mesh_ensure_skin_customdata(mesh: &mut Mesh) {
    let verts = mesh.verts_num();
    mesh.attributes.entry("skin_modifier_radius".to_string()).or_insert_with(|| Attribute {
        meta: AttributeMetaData { domain: AttrDomain::Point, data_type: AttrType::Float2 },
        data: AttributeData::Float2(vec![[0.25, 0.25]; verts]),
    });
    if !mesh.attributes.contains_key("skin_modifier_root") {
        let mut roots = vec![false; verts];
        if verts > 0 {
            roots[0] = true;
        }
        mesh.attributes.insert(
            "skin_modifier_root".to_string(),
            Attribute {
                meta: AttributeMetaData { domain: AttrDomain::Point, data_type: AttrType::Bool },
                data: AttributeData::Bool(roots),
            },
        );
    }
}

pub fn mesh_has_custom_loop_normals(mesh: &Mesh) -> bool {
    mesh.attributes.contains_key("custom_normal")
}

pub fn mesh_ensure_default_color_attribute_on_add(
    mesh: &mut Mesh,
    name: &str,
    domain: AttrDomain,
    data_type: AttrType,
) {
    if attribute_name_is_anonymous(name)
        || !is_color_attribute(Some(AttributeMetaData { domain, data_type }))
        || mesh.default_color_attribute.is_some()
    {
        return;
    }
    mesh.default_color_attribute = Some(name.to_string());
}

pub fn mesh_ensure_default_uv_attribute_on_add(
    mesh: &mut Mesh,
    name: &str,
    domain: AttrDomain,
    data_type: AttrType,
) {
    if attribute_name_is_anonymous(name)
        || !is_uv_map(Some(AttributeMetaData { domain, data_type }))
        || !mesh.default_uv_map_name().is_empty()
    {
        return;
    }
    mesh.uv_maps_default_set(name);
}

/// Create the four required geometry attributes if missing. In this local
/// model positions/edges/corners are primary fields, so the attributes are
/// recorded as metadata-sized mirrors kept in sync by construction calls.
pub fn mesh_ensure_required_data_layers(mesh: &mut Mesh) {
    let specs = [
        ("position", AttrDomain::Point, AttrType::Float3),
        (".edge_verts", AttrDomain::Edge, AttrType::Int32_2D),
        (".corner_vert", AttrDomain::Corner, AttrType::Int32),
        (".corner_edge", AttrDomain::Corner, AttrType::Int32),
    ];
    for (name, domain, data_type) in specs {
        if !mesh.attributes.contains_key(name) {
            let size = mesh.domain_size(domain);
            let data = match data_type {
                AttrType::Float3 => AttributeData::Float3(mesh.positions.clone()),
                AttrType::Int32_2D => AttributeData::Int(
                    mesh.edges.iter().flat_map(|e| [e[0], e[1]]).collect(),
                ),
                _ if name == ".corner_vert" => AttributeData::Int(mesh.corner_verts.clone()),
                _ => AttributeData::Int(mesh.corner_edges.clone()),
            };
            let _ = size;
            mesh.attributes.insert(
                name.to_string(),
                Attribute { meta: AttributeMetaData { domain, data_type }, data },
            );
        }
    }
}

fn first_uv_map_name(mesh: &Mesh) -> Option<String> {
    mesh.uv_map_names().into_iter().next()
}

pub fn mesh_ensure_active_uv_map(mesh: &mut Mesh) {
    if !mesh.active_uv_map_name().is_empty() {
        return;
    }
    let default = mesh.default_uv_map_name().to_string();
    if !default.is_empty() {
        mesh.uv_maps_active_set(&default);
        return;
    }
    if let Some(found) = first_uv_map_name(mesh) {
        mesh.uv_maps_active_set(&found);
    }
}

pub fn mesh_ensure_default_uv_map(mesh: &mut Mesh) {
    if !mesh.default_uv_map_name().is_empty() {
        return;
    }
    if let Some(found) = first_uv_map_name(mesh) {
        mesh.uv_maps_default_set(&found);
    }
}

pub fn mesh_remove_invalid_attribute_strings(mesh: &mut Mesh) {
    if !is_color_attribute(mesh.attribute_meta(mesh.active_color_attribute.as_deref())) {
        mesh.active_color_attribute = None;
    }
    if !is_color_attribute(mesh.attribute_meta(mesh.default_color_attribute.as_deref())) {
        mesh.default_color_attribute = None;
    }
    if !is_uv_map(mesh.attribute_meta(mesh.active_uv_map_attribute.as_deref())) {
        mesh.active_uv_map_attribute = None;
    }
    if !is_uv_map(mesh.attribute_meta(mesh.default_uv_map_attribute.as_deref())) {
        mesh.default_uv_map_attribute = None;
    }
    if !is_uv_map(mesh.attribute_meta(mesh.stencil_uv_map_attribute.as_deref())) {
        mesh.stencil_uv_map_attribute = None;
    }
    if !is_uv_map(mesh.attribute_meta(mesh.clone_uv_map_attribute.as_deref())) {
        mesh.clone_uv_map_attribute = None;
    }
}

/// `BKE_mesh_new_nomain`: sized empty mesh with required layers.
pub fn mesh_new_nomain(verts_num: usize, edges_num: usize, faces_num: usize, corners_num: usize) -> Mesh {
    let mut mesh = Mesh::new_empty("");
    mesh.positions = vec![[0.0; 3]; verts_num];
    mesh.edges = vec![[0, 0]; edges_num];
    mesh.corner_verts = vec![0; corners_num];
    mesh.corner_edges = vec![0; corners_num];
    mesh.face_offsets_ensure_alloc(faces_num, corners_num);
    mesh_ensure_required_data_layers(&mut mesh);
    mesh
}

fn copy_attribute_names(src: &Mesh, dst: &mut Mesh) {
    if src.active_color_attribute.is_some() {
        dst.active_color_attribute = src.active_color_attribute.clone();
    }
    if src.default_color_attribute.is_some() {
        dst.default_color_attribute = src.default_color_attribute.clone();
    }
    if src.active_uv_map_attribute.is_some() {
        dst.active_uv_map_attribute = src.active_uv_map_attribute.clone();
    }
    if src.default_uv_map_attribute.is_some() {
        dst.default_uv_map_attribute = src.default_uv_map_attribute.clone();
    }
    if src.stencil_uv_map_attribute.is_some() {
        dst.stencil_uv_map_attribute = src.stencil_uv_map_attribute.clone();
    }
    if src.clone_uv_map_attribute.is_some() {
        dst.clone_uv_map_attribute = src.clone_uv_map_attribute.clone();
    }
}

pub fn mesh_copy_parameters(dst: &mut Mesh, src: &Mesh) {
    dst.editflag = src.editflag;
    dst.flag = src.flag;
    dst.remesh_voxel_size = src.remesh_voxel_size;
    dst.remesh_voxel_adaptivity = src.remesh_voxel_adaptivity;
    dst.remesh_mode = src.remesh_mode;
    dst.symmetry = src.symmetry;
    dst.face_sets_color_seed = src.face_sets_color_seed;
    dst.face_sets_color_default = src.face_sets_color_default;
    dst.texspace_flag = src.texspace_flag;
    dst.texspace_location = src.texspace_location;
    dst.texspace_size = src.texspace_size;
    dst.vertex_group_active_index = src.vertex_group_active_index;
    dst.attributes_active_index = src.attributes_active_index;
}

pub fn mesh_copy_parameters_for_eval(dst: &mut Mesh, src: &Mesh) {
    dst.name = src.name.clone();
    mesh_copy_parameters(dst, src);
    copy_attribute_names(src, dst);
    dst.vertex_group_names = src.vertex_group_names.clone();
    dst.materials = src.materials.clone();
}

/// Template mesh: same attribute layout as `src`, new element counts,
/// default-filled data.
pub fn mesh_new_nomain_from_template(
    src: &Mesh,
    verts_num: usize,
    edges_num: usize,
    faces_num: usize,
    corners_num: usize,
) -> Mesh {
    let mut dst = mesh_new_nomain(verts_num, edges_num, faces_num, corners_num);
    dst.mselect = src.mselect.clone();
    mesh_copy_parameters_for_eval(&mut dst, src);
    for (name, attr) in &src.attributes {
        if dst.attributes.contains_key(name) {
            continue;
        }
        let size = dst.domain_size(attr.meta.domain);
        let data = match &attr.data {
            AttributeData::Bool(_) => AttributeData::Bool(vec![false; size]),
            AttributeData::Int(_) => AttributeData::Int(vec![0; size]),
            AttributeData::Float(_) => AttributeData::Float(vec![0.0; size]),
            AttributeData::Float2(_) => AttributeData::Float2(vec![[0.0; 2]; size]),
            AttributeData::Float3(_) => AttributeData::Float3(vec![[0.0; 3]; size]),
            AttributeData::Color(_) => AttributeData::Color(vec![[0.0; 4]; size]),
        };
        dst.attributes.insert(name.clone(), Attribute { meta: attr.meta, data });
    }
    dst
}

pub fn mesh_copy_for_eval(src: &Mesh) -> Mesh {
    let mut dst = src.clone();
    dst.runtime.is_original_bmesh = false;
    dst
}

/// Ensure default orig-index layers (identity mapping) exist.
pub fn mesh_ensure_default_orig_index_customdata(mesh: &mut Mesh) {
    for (name, domain) in [
        (".orig_index_vert", AttrDomain::Point),
        (".orig_index_edge", AttrDomain::Edge),
        (".orig_index_face", AttrDomain::Face),
    ] {
        let size = mesh.domain_size(domain) as i32;
        mesh.attributes.entry(name.to_string()).or_insert_with(|| Attribute {
            meta: AttributeMetaData { domain, data_type: AttrType::Int32 },
            data: AttributeData::Int((0..size).collect()),
        });
    }
}

pub fn mesh_texspace_calc(mesh: &mut Mesh) {
    if mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO == 0 {
        return;
    }
    let bounds = mesh
        .bounds_min_max()
        .unwrap_or(Bounds { min: [-1.0; 3], max: [1.0; 3] });
    let location = bounds.center();
    let mut size = [0.0f32; 3];
    for axis in 0..3 {
        size[axis] = (bounds.max[axis] - bounds.min[axis]) / 2.0;
        if size[axis] == 0.0 {
            size[axis] = 1.0;
        } else if size[axis] > 0.0 && size[axis] < 0.00001 {
            size[axis] = 0.00001;
        } else if size[axis] < 0.0 && size[axis] > -0.00001 {
            size[axis] = -0.00001;
        }
    }
    mesh.texspace_location = location;
    mesh.texspace_size = size;
    mesh.texspace_flag |= ME_TEXSPACE_FLAG_AUTO_EVALUATED;
}

pub fn mesh_texspace_ensure(mesh: &mut Mesh) {
    if mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO != 0
        && mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO_EVALUATED == 0
    {
        mesh_texspace_calc(mesh);
    }
}

pub fn mesh_texspace_get(mesh: &mut Mesh) -> (Vec3, Vec3) {
    mesh_texspace_ensure(mesh);
    (mesh.texspace_location, mesh.texspace_size)
}

/// Orco source coordinates: texspace-reference mesh positions padded with
/// zeros / truncated to this mesh's vertex count.
pub fn mesh_orco_verts_get(mesh: &Mesh, texcomesh: Option<&Mesh>) -> Vec<Vec3> {
    let source = texcomesh.unwrap_or(mesh);
    let mut result = vec![[0.0f32; 3]; mesh.verts_num()];
    let count = result.len().min(source.positions.len());
    result[..count].copy_from_slice(&source.positions[..count]);
    result
}

pub fn mesh_orco_verts_transform(mesh: &mut Mesh, orco: &mut [Vec3], invert: bool) {
    let (location, size) = mesh_texspace_get(mesh);
    for co in orco.iter_mut() {
        for axis in 0..3 {
            co[axis] = if invert {
                location[axis] + co[axis] * size[axis]
            } else {
                (co[axis] - location[axis]) / size[axis]
            };
        }
    }
}

/// Store normalized orco layer if absent. Returns true when created.
pub fn mesh_orco_ensure(mesh: &mut Mesh, texcomesh: Option<&Mesh>) -> bool {
    if mesh.attributes.contains_key(".orco") {
        return false;
    }
    let mut orco = mesh_orco_verts_get(mesh, texcomesh);
    // Texspace comes from the reference mesh when present.
    if let Some(reference) = texcomesh {
        let mut reference = reference.clone();
        mesh_orco_verts_transform(&mut reference, &mut orco, false);
    } else {
        mesh_orco_verts_transform(mesh, &mut orco, false);
    }
    mesh.attributes.insert(
        ".orco".to_string(),
        Attribute {
            meta: AttributeMetaData { domain: AttrDomain::Point, data_type: AttrType::Float3 },
            data: AttributeData::Float3(orco),
        },
    );
    true
}

pub fn mesh_material_index_remove(mesh: &mut Mesh, index: i16) {
    if let Some(Attribute { data: AttributeData::Int(values), .. }) =
        mesh.attributes.get_mut("material_index")
    {
        for value in values.iter_mut() {
            if *value > 0 && *value >= i32::from(index) {
                *value -= 1;
            }
        }
    }
    mesh.tessface_clear();
    mesh.runtime.max_material_index = None;
}

pub fn mesh_material_index_used(mesh: &Mesh, index: i16) -> bool {
    mesh.material_indices().contains(&i32::from(index))
}

pub fn mesh_material_index_clear(mesh: &mut Mesh) {
    mesh.attributes.remove("material_index");
    mesh.tessface_clear();
    mesh.runtime.max_material_index = None;
}

pub fn mesh_material_remap(mesh: &mut Mesh, remap: &[u32]) {
    if let Some(Attribute { data: AttributeData::Int(values), .. }) =
        mesh.attributes.get_mut("material_index")
    {
        for value in values.iter_mut() {
            if *value >= 0 && (*value as usize) < remap.len() {
                *value = remap[*value as usize] as i32;
            }
        }
    }
    mesh.runtime.max_material_index = None;
}

pub fn mesh_smooth_set(mesh: &mut Mesh, use_smooth: bool, keep_sharp_edges: bool) {
    if !keep_sharp_edges {
        mesh.attributes.remove("sharp_edge");
    }
    mesh.attributes.remove("sharp_face");
    if !use_smooth {
        mesh.attributes.insert(
            "sharp_face".to_string(),
            Attribute {
                meta: AttributeMetaData { domain: AttrDomain::Face, data_type: AttrType::Bool },
                data: AttributeData::Bool(vec![true; mesh.faces_num()]),
            },
        );
    }
}

/// Mark edges sharp where the angle between adjacent face normals exceeds
/// `angle` (radians); boundary edges follow the sharp-face state.
pub fn mesh_sharp_edges_set_from_angle(mesh: &mut Mesh, angle: f32, keep_sharp_edges: bool) {
    if angle >= std::f32::consts::PI {
        mesh_smooth_set(mesh, true, keep_sharp_edges);
        return;
    }
    if angle == 0.0 {
        mesh_smooth_set(mesh, false, keep_sharp_edges);
        return;
    }
    if !keep_sharp_edges {
        mesh.attributes.remove("sharp_edge");
    }
    let normals: Vec<Vec3> = (0..mesh.faces_num())
        .map(|face| face_normal(&mesh.positions, mesh.face_verts(face)))
        .collect();
    let sharp_faces: Vec<bool> = match mesh.attributes.get("sharp_face") {
        Some(Attribute { data: AttributeData::Bool(values), .. }) => values.clone(),
        _ => vec![false; mesh.faces_num()],
    };
    // Faces per edge.
    let mut edge_faces: Vec<Vec<usize>> = vec![Vec::new(); mesh.edges_num()];
    for face in 0..mesh.faces_num() {
        for corner in mesh.face_range(face) {
            let edge = mesh.corner_edges[corner];
            if edge >= 0 && (edge as usize) < edge_faces.len() {
                edge_faces[edge as usize].push(face);
            }
        }
    }
    let cos_limit = angle.cos();
    let mut sharp = vec![false; mesh.edges_num()];
    for (edge, faces) in edge_faces.iter().enumerate() {
        sharp[edge] = if faces.len() >= 2 {
            let a = normals[faces[0]];
            let b = normals[faces[1]];
            let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            d < cos_limit || sharp_faces.get(faces[0]).copied().unwrap_or(false)
                && sharp_faces.get(faces[1]).copied().unwrap_or(false)
        } else if faces.len() == 1 {
            sharp_faces.get(faces[0]).copied().unwrap_or(false)
        } else {
            false
        };
    }
    mesh.attributes.insert(
        "sharp_edge".to_string(),
        Attribute {
            meta: AttributeMetaData { domain: AttrDomain::Edge, data_type: AttrType::Bool },
            data: AttributeData::Bool(sharp),
        },
    );
}

fn face_normal(positions: &[Vec3], face_verts: &[i32]) -> Vec3 {
    let mut normal = [0.0f32; 3];
    for i in 0..face_verts.len() {
        let a = positions[face_verts[i] as usize];
        let b = positions[face_verts[(i + 1) % face_verts.len()] as usize];
        normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
        normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
        normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if len == 0.0 { [0.0; 3] } else { [normal[0] / len, normal[1] / len, normal[2] / len] }
}

pub fn mesh_translate(mesh: &mut Mesh, translation: Vec3, do_shape_keys: bool) {
    if translation == [0.0; 3] {
        return;
    }
    let bounds = mesh.runtime.bounds_cache;
    for pos in &mut mesh.positions {
        for axis in 0..3 {
            pos[axis] += translation[axis];
        }
    }
    if do_shape_keys {
        for (_, coords) in &mut mesh.shape_keys {
            for pos in coords.iter_mut() {
                for axis in 0..3 {
                    pos[axis] += translation[axis];
                }
            }
        }
    }
    mesh.runtime.positions_changed = true;
    if let Some(mut bounds) = bounds {
        for axis in 0..3 {
            bounds.min[axis] += translation[axis];
            bounds.max[axis] += translation[axis];
        }
        mesh.bounds_set_eager(bounds);
    }
}

/// Row-major 4x4 transform of positions (and shape keys); custom normals
/// are rotated by the upper 3x3 and renormalized when stored as float3.
pub fn mesh_transform(mesh: &mut Mesh, transform: [[f32; 4]; 4], do_shape_keys: bool) {
    fn apply(m: &[[f32; 4]; 4], p: Vec3) -> Vec3 {
        [
            m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
            m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
            m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
        ]
    }
    for pos in &mut mesh.positions {
        *pos = apply(&transform, *pos);
    }
    if do_shape_keys {
        for (_, coords) in &mut mesh.shape_keys {
            for pos in coords.iter_mut() {
                *pos = apply(&transform, *pos);
            }
        }
    }
    if let Some(Attribute { data: AttributeData::Float3(normals), .. }) =
        mesh.attributes.get_mut("custom_normal")
    {
        for normal in normals.iter_mut() {
            let rotated = [
                transform[0][0] * normal[0] + transform[0][1] * normal[1] + transform[0][2] * normal[2],
                transform[1][0] * normal[0] + transform[1][1] * normal[1] + transform[1][2] * normal[2],
                transform[2][0] * normal[0] + transform[2][1] * normal[1] + transform[2][2] * normal[2],
            ];
            let len = (rotated[0] * rotated[0] + rotated[1] * rotated[1] + rotated[2] * rotated[2]).sqrt();
            *normal = if len == 0.0 {
                [0.0; 3]
            } else {
                [rotated[0] / len, rotated[1] / len, rotated[2] / len]
            };
        }
    }
    mesh.runtime.bounds_cache = None;
    mesh.runtime.positions_changed = true;
}

pub fn mesh_mselect_clear(mesh: &mut Mesh) {
    mesh.mselect.clear();
}

/// Drop selection-history entries whose element is no longer selected.
pub fn mesh_mselect_validate(
    mesh: &mut Mesh,
    select_vert: &[bool],
    select_edge: &[bool],
    select_poly: &[bool],
) {
    mesh.mselect.retain(|elem| {
        let table = match elem.kind {
            ME_VSEL => select_vert,
            ME_ESEL => select_edge,
            ME_FSEL => select_poly,
            _ => return false,
        };
        table.get(elem.index as usize).copied().unwrap_or(false)
    });
}

pub fn mesh_mselect_find(mesh: &Mesh, index: i32, kind: i32) -> i32 {
    mesh.mselect
        .iter()
        .position(|elem| elem.index == index && elem.kind == kind)
        .map_or(-1, |i| i as i32)
}

pub fn mesh_mselect_active_get(mesh: &Mesh, kind: i32) -> i32 {
    match mesh.mselect.last() {
        Some(elem) if elem.kind == kind => elem.index,
        _ => -1,
    }
}

pub fn mesh_mselect_active_set(mesh: &mut Mesh, index: i32, kind: i32) {
    let found = mesh_mselect_find(mesh, index, kind);
    if found == -1 {
        mesh.mselect.push(MSelect { index, kind });
    } else if found as usize != mesh.mselect.len() - 1 {
        let last = mesh.mselect.len() - 1;
        mesh.mselect.swap(found as usize, last);
    }
}

/// Sanitize: clamp/remove out-of-range topology references. Returns true
/// when the mesh was already valid.
pub fn mesh_sanitize_data(mesh: &mut Mesh) -> bool {
    let mut valid = true;
    let verts = mesh.verts_num() as i32;
    for edge in &mut mesh.edges {
        for endpoint in edge.iter_mut() {
            if *endpoint < 0 || *endpoint >= verts {
                *endpoint = (*endpoint).clamp(0, (verts - 1).max(0));
                valid = false;
            }
        }
    }
    for vert in &mut mesh.corner_verts {
        if *vert < 0 || *vert >= verts {
            *vert = (*vert).clamp(0, (verts - 1).max(0));
            valid = false;
        }
    }
    let edges = mesh.edges_num() as i32;
    for edge in &mut mesh.corner_edges {
        if *edge < 0 || *edge >= edges {
            *edge = (*edge).clamp(0, (edges - 1).max(0));
            valid = false;
        }
    }
    if mesh.act_face >= mesh.faces_num() as i32 {
        mesh.act_face = -1;
        valid = false;
    }
    valid
}

// ---------------------------------------------------------------------
// Spatial organization: recursively partition faces by dominant axis
// (material-homogeneous leaves), then reorder verts/faces/corners so
// spatially close elements are contiguous.
// ---------------------------------------------------------------------

#[derive(Default)]
struct NonContiguousGroup {
    unique_verts: Vec<i32>,
    faces: Vec<i32>,
    shared_verts: Vec<i32>,
    corner_count: usize,
    parent: i32,
    children_offset: usize,
}

fn leaf_needs_material_split(face_indices: &[i32], material_indices: &[i32]) -> bool {
    if face_indices.len() <= 1 || material_indices.is_empty() {
        return false;
    }
    let first = material_indices[face_indices[0] as usize];
    face_indices.iter().any(|&f| material_indices[f as usize] != first)
}

fn partition_material_indices(material_indices: &[i32], face_indices: &mut [i32]) -> usize {
    // Stable partition: first material first.
    if face_indices.is_empty() {
        return 0;
    }
    let first = material_indices[face_indices[0] as usize];
    let mut split = 0usize;
    for i in 0..face_indices.len() {
        if material_indices[face_indices[i] as usize] == first {
            face_indices.swap(split, i);
            split += 1;
        }
    }
    if split == 0 || split == face_indices.len() {
        face_indices.len() / 2
    } else {
        split
    }
}

fn partition_along_axis(
    face_centers: &[Vec3],
    face_indices: &mut [i32],
    axis: usize,
    midpoint: f32,
) -> usize {
    let mut split = 0usize;
    for i in 0..face_indices.len() {
        if face_centers[face_indices[i] as usize][axis] < midpoint {
            face_indices.swap(split, i);
            split += 1;
        }
    }
    if split == 0 || split == face_indices.len() {
        // Degenerate bounds: split in half to guarantee progress.
        face_indices.len() / 2
    } else {
        split
    }
}

fn partition_faces_recursively(
    face_centers: &[Vec3],
    face_indices: &mut [i32],
    groups: &mut Vec<NonContiguousGroup>,
    node_index: usize,
    depth: i32,
    bounds_precalc: Option<Bounds>,
    material_indices: &[i32],
    target_group_size: usize,
) {
    let small = face_indices.len() <= target_group_size || depth >= STACK_FIXED_DEPTH - 1;
    if small && !leaf_needs_material_split(face_indices, material_indices) {
        groups[node_index].children_offset = 0;
        groups[node_index].faces = face_indices.to_vec();
        return;
    }
    let children_start = groups.len();
    groups[node_index].children_offset = children_start;
    groups.push(NonContiguousGroup { parent: node_index as i32, ..Default::default() });
    groups.push(NonContiguousGroup { parent: node_index as i32, ..Default::default() });

    let split = if !small {
        let bounds = bounds_precalc.unwrap_or_else(|| {
            let mut bounds = negative_bounds();
            for &face in face_indices.iter() {
                let center = face_centers[face as usize];
                for axis in 0..3 {
                    bounds.min[axis] = bounds.min[axis].min(center[axis]);
                    bounds.max[axis] = bounds.max[axis].max(center[axis]);
                }
            }
            bounds
        });
        let extent = [
            bounds.max[0] - bounds.min[0],
            bounds.max[1] - bounds.min[1],
            bounds.max[2] - bounds.min[2],
        ];
        let axis = (0..3).max_by(|&a, &b| extent[a].total_cmp(&extent[b])).unwrap_or(0);
        let midpoint = (bounds.min[axis] + bounds.max[axis]) * 0.5;
        partition_along_axis(face_centers, face_indices, axis, midpoint)
    } else {
        partition_material_indices(material_indices, face_indices)
    };
    let (front, back) = face_indices.split_at_mut(split);
    partition_faces_recursively(
        face_centers, front, groups, children_start, depth + 1, None,
        material_indices, target_group_size,
    );
    partition_faces_recursively(
        face_centers, back, groups, children_start + 1, depth + 1, None,
        material_indices, target_group_size,
    );
}

fn build_vertex_groups_for_leaves(mesh: &Mesh, groups: &mut [NonContiguousGroup]) {
    let leaf_indices: Vec<usize> = groups
        .iter()
        .enumerate()
        .filter(|(_, g)| g.children_offset == 0 && !g.faces.is_empty())
        .map(|(i, _)| i)
        .collect();
    let mut verts_per_leaf: Vec<Vec<i32>> = Vec::with_capacity(leaf_indices.len());
    for &group_idx in &leaf_indices {
        let mut verts = BTreeSet::new();
        let mut corners = 0usize;
        for &face in &groups[group_idx].faces {
            let range = mesh.face_range(face as usize);
            corners += range.end - range.start;
            for &vert in &mesh.corner_verts[range] {
                verts.insert(vert);
            }
        }
        groups[group_idx].corner_count = corners;
        verts_per_leaf.push(verts.into_iter().collect());
    }
    let mut vert_used = vec![false; mesh.verts_num()];
    for (i, &group_idx) in leaf_indices.iter().enumerate() {
        let mut owned = Vec::new();
        let mut shared = Vec::new();
        for &vert in &verts_per_leaf[i] {
            if vert_used[vert as usize] {
                shared.push(vert);
            } else {
                vert_used[vert as usize] = true;
                owned.push(vert);
            }
        }
        groups[group_idx].unique_verts = owned;
        groups[group_idx].shared_verts = shared;
    }
}

fn compute_local_mesh_groups(mesh: &Mesh) -> Vec<NonContiguousGroup> {
    if mesh.faces_num() == 0 {
        return Vec::new();
    }
    let mut face_centers = vec![[0.0f32; 3]; mesh.faces_num()];
    let mut bounds = negative_bounds();
    for face in 0..mesh.faces_num() {
        let mut face_bounds = negative_bounds();
        for &vert in mesh.face_verts(face) {
            let pos = mesh.positions[vert as usize];
            for axis in 0..3 {
                face_bounds.min[axis] = face_bounds.min[axis].min(pos[axis]);
                face_bounds.max[axis] = face_bounds.max[axis].max(pos[axis]);
            }
        }
        face_centers[face] = face_bounds.center();
        bounds = bounds.merge(face_bounds);
    }
    let mut prim_face_indices: Vec<i32> = (0..mesh.faces_num() as i32).collect();
    let mut groups = vec![NonContiguousGroup { parent: -1, ..Default::default() }];
    let material_indices = mesh.material_indices();
    partition_faces_recursively(
        &face_centers,
        &mut prim_face_indices,
        &mut groups,
        0,
        0,
        Some(bounds),
        &material_indices,
        2500,
    );
    build_vertex_groups_for_leaves(mesh, &mut groups);
    groups
}

/// Reorder geometry for spatial locality and record the group tree.
pub fn mesh_apply_spatial_organization(mesh: &mut Mesh) {
    if mesh.verts_num() == 0 || mesh.faces_num() == 0 {
        return;
    }
    let mut local_groups = compute_local_mesh_groups(mesh);
    let mut new_vert_order: Vec<i32> = Vec::with_capacity(mesh.verts_num());
    let mut new_face_order: Vec<i32> = Vec::with_capacity(mesh.faces_num());
    let mut added = vec![false; mesh.verts_num()];
    let mut group_unique_offsets = vec![0usize];
    let mut group_face_offsets = vec![0usize];
    for group in &local_groups {
        for &vert in &group.unique_verts {
            if !added[vert as usize] {
                new_vert_order.push(vert);
                added[vert as usize] = true;
            }
        }
        group_unique_offsets.push(new_vert_order.len());
        for &vert in &group.shared_verts {
            if !added[vert as usize] {
                new_vert_order.push(vert);
                added[vert as usize] = true;
            }
        }
        new_face_order.extend_from_slice(&group.faces);
        group_face_offsets.push(new_face_order.len());
    }
    for vert in 0..mesh.verts_num() as i32 {
        if !added[vert as usize] {
            new_vert_order.push(vert);
            added[vert as usize] = true;
        }
    }
    let mut vert_reverse_map = vec![0i32; mesh.verts_num()];
    for (new_index, &old) in new_vert_order.iter().enumerate() {
        vert_reverse_map[old as usize] = new_index as i32;
    }
    for edge in &mut mesh.edges {
        edge[0] = vert_reverse_map[edge[0] as usize];
        edge[1] = vert_reverse_map[edge[1] as usize];
    }
    // Corner order follows new face order; remember old corner order too.
    let old_offsets = mesh.face_offsets.clone();
    let mut new_corner_verts = Vec::with_capacity(mesh.corners_num());
    let mut new_corner_edges = Vec::with_capacity(mesh.corners_num());
    let mut corner_order: Vec<usize> = Vec::with_capacity(mesh.corners_num());
    for &old_face in &new_face_order {
        let start = old_offsets[old_face as usize] as usize;
        let end = old_offsets[old_face as usize + 1] as usize;
        for corner in start..end {
            corner_order.push(corner);
            new_corner_verts.push(vert_reverse_map[mesh.corner_verts[corner] as usize]);
            new_corner_edges.push(mesh.corner_edges[corner]);
        }
    }
    mesh.corner_verts = new_corner_verts;
    mesh.corner_edges = new_corner_edges;
    // Permute attributes by domain.
    let vert_order: Vec<usize> = new_vert_order.iter().map(|&v| v as usize).collect();
    let face_order: Vec<usize> = new_face_order.iter().map(|&f| f as usize).collect();
    for (name, attr) in mesh.attributes.iter_mut() {
        if name == ".corner_vert" || name == ".corner_edge" {
            continue;
        }
        attr.data = match attr.meta.domain {
            AttrDomain::Face => attr.data.permuted(&face_order),
            AttrDomain::Point => {
                if name == "position" {
                    attr.data.permuted(&vert_order)
                } else {
                    attr.data.permuted(&vert_order)
                }
            }
            AttrDomain::Corner => attr.data.permuted(&corner_order),
            _ => continue,
        };
    }
    mesh.positions = vert_order.iter().map(|&v| mesh.positions[v]).collect();
    if mesh.deform_verts.len() == vert_order.len() {
        mesh.deform_verts = vert_order.iter().map(|&v| mesh.deform_verts[v].clone()).collect();
    }
    // New face offsets from gathered sizes.
    let mut offsets = vec![0i32];
    for &old_face in &new_face_order {
        let size = old_offsets[old_face as usize + 1] - old_offsets[old_face as usize];
        offsets.push(offsets.last().unwrap() + size);
    }
    mesh.face_offsets = offsets;
    // Group tree in new indices.
    for group in &mut local_groups {
        for vert in group.unique_verts.iter_mut().chain(group.shared_verts.iter_mut()) {
            *vert = vert_reverse_map[*vert as usize];
        }
    }
    let mut nodes = Vec::with_capacity(local_groups.len());
    for (index, group) in local_groups.iter().enumerate() {
        let mut node = MeshGroup {
            parent: group.parent,
            children_offset: group.children_offset,
            corners_count: group.corner_count,
            ..Default::default()
        };
        if group.children_offset == 0 && !group.faces.is_empty() {
            node.unique_verts = group_unique_offsets[index]..group_unique_offsets[index + 1];
            node.faces = group_face_offsets[index]..group_face_offsets[index + 1];
            node.shared_verts = group.shared_verts.clone();
        }
        nodes.push(node);
    }
    mesh.runtime.spatial_groups = Some(nodes);
    mesh.runtime.positions_changed = true;
    mesh.runtime.topology_changed = true;
    mesh.runtime.bounds_cache = None;
}

/// Referenced data-block names (texcomesh/key/materials) for foreach-id.
pub fn mesh_foreach_id_names(
    texcomesh: Option<&str>,
    key: Option<&str>,
    materials: &[Option<String>],
) -> Vec<(String, bool)> {
    // (name, is_user) — texcomesh is never-self, key/materials are users.
    let mut out = Vec::new();
    if let Some(name) = texcomesh {
        out.push((name.to_string(), false));
    }
    if let Some(name) = key {
        out.push((name.to_string(), true));
    }
    for material in materials.iter().flatten() {
        out.push((material.clone(), true));
    }
    out
}

/// Working-space color conversion hook: apply `convert` to every color
/// attribute payload in place.
pub fn mesh_foreach_working_space_color<F: FnMut(&mut [f32; 4])>(mesh: &mut Mesh, convert: &mut F) {
    for attr in mesh.attributes.values_mut() {
        if attr.meta.data_type == AttrType::ColorFloat {
            if let AttributeData::Color(colors) = &mut attr.data {
                for color in colors.iter_mut() {
                    convert(color);
                }
            }
        }
    }
}

/// Map from old to new vertex index after a reorder (utility for callers).
pub fn invert_permutation(order: &[i32]) -> HashMap<i32, i32> {
    order.iter().enumerate().map(|(new, &old)| (old, new as i32)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        let mut mesh = Mesh::new_empty("Quad");
        mesh.positions = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        mesh.edges = vec![[0, 1], [1, 2], [2, 3], [3, 0]];
        mesh.face_offsets = vec![0, 4];
        mesh.corner_verts = vec![0, 1, 2, 3];
        mesh.corner_edges = vec![0, 1, 2, 3];
        mesh
    }

    #[test]
    fn defaults_and_texspace() {
        let mut mesh = quad_mesh();
        assert_eq!(mesh.texspace_flag, ME_TEXSPACE_FLAG_AUTO);
        assert_eq!(mesh.flag, ME_REMESH_REPROJECT_VOLUME | ME_REMESH_REPROJECT_ATTRIBUTES);
        let (location, size) = mesh_texspace_get(&mut mesh);
        assert_eq!(location, [0.5, 0.5, 0.0]);
        assert_eq!(size, [0.5, 0.5, 1.0]); // flat axis falls back to 1
        assert!(mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO_EVALUATED != 0);
    }

    #[test]
    fn orco_round_trip() {
        let mut mesh = quad_mesh();
        assert!(mesh_orco_ensure(&mut mesh, None));
        assert!(!mesh_orco_ensure(&mut mesh, None));
        let orco = match &mesh.attributes[".orco"].data {
            AttributeData::Float3(values) => values.clone(),
            _ => panic!("orco type"),
        };
        assert_eq!(orco[0], [-1.0, -1.0, 0.0]);
        let mut back = orco;
        mesh_orco_verts_transform(&mut mesh, &mut back, true);
        assert_eq!(back[2], [1.0, 1.0, 0.0]);
    }

    #[test]
    fn uv_and_color_bookkeeping() {
        let mut mesh = quad_mesh();
        mesh.attributes.insert(
            "UVMap".to_string(),
            Attribute {
                meta: AttributeMetaData { domain: AttrDomain::Corner, data_type: AttrType::Float2 },
                data: AttributeData::Float2(vec![[0.0; 2]; 4]),
            },
        );
        mesh_ensure_default_uv_map(&mut mesh);
        mesh_ensure_active_uv_map(&mut mesh);
        assert_eq!(mesh.active_or_default_uv_map_name(), "UVMap");
        mesh.active_color_attribute = Some("missing".to_string());
        mesh_remove_invalid_attribute_strings(&mut mesh);
        assert_eq!(mesh.active_color_attribute, None);
        assert_eq!(mesh.active_uv_map_attribute.as_deref(), Some("UVMap"));
    }

    #[test]
    fn material_index_ops() {
        let mut mesh = quad_mesh();
        mesh.attributes.insert(
            "material_index".to_string(),
            Attribute {
                meta: AttributeMetaData { domain: AttrDomain::Face, data_type: AttrType::Int32 },
                data: AttributeData::Int(vec![2]),
            },
        );
        assert!(mesh_material_index_used(&mesh, 2));
        assert_eq!(mesh.material_index_max(), Some(2));
        mesh_material_index_remove(&mut mesh, 1);
        assert_eq!(mesh.material_indices(), vec![1]);
        mesh_material_remap(&mut mesh, &[0, 5]);
        assert_eq!(mesh.material_indices(), vec![5]);
        mesh_material_index_clear(&mut mesh);
        assert_eq!(mesh.material_indices(), vec![0]);
    }

    #[test]
    fn mselect_ordering() {
        let mut mesh = quad_mesh();
        mesh_mselect_active_set(&mut mesh, 1, ME_VSEL);
        mesh_mselect_active_set(&mut mesh, 0, ME_FSEL);
        assert_eq!(mesh_mselect_active_get(&mesh, ME_FSEL), 0);
        assert_eq!(mesh_mselect_active_get(&mesh, ME_VSEL), -1);
        mesh_mselect_active_set(&mut mesh, 1, ME_VSEL);
        assert_eq!(mesh_mselect_active_get(&mesh, ME_VSEL), 1);
        mesh_mselect_validate(&mut mesh, &[false, true, false, false], &[], &[false]);
        assert_eq!(mesh.mselect.len(), 1);
    }

    #[test]
    fn spatial_organization_preserves_geometry() {
        // Two far-apart quads sharing no verts; order may change but the
        // position set and face sizes must survive.
        let mut mesh = Mesh::new_empty("Two");
        mesh.positions = vec![
            [100.0, 0.0, 0.0], [101.0, 0.0, 0.0], [101.0, 1.0, 0.0], [100.0, 1.0, 0.0],
            [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
        ];
        mesh.edges = vec![[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4]];
        mesh.face_offsets = vec![0, 4, 8];
        mesh.corner_verts = vec![0, 1, 2, 3, 4, 5, 6, 7];
        mesh.corner_edges = vec![0, 1, 2, 3, 4, 5, 6, 7];
        let before: BTreeSet<[i32; 3]> = mesh
            .positions
            .iter()
            .map(|p| [p[0] as i32, p[1] as i32, p[2] as i32])
            .collect();
        mesh_apply_spatial_organization(&mut mesh);
        let after: BTreeSet<[i32; 3]> = mesh
            .positions
            .iter()
            .map(|p| [p[0] as i32, p[1] as i32, p[2] as i32])
            .collect();
        assert_eq!(before, after);
        assert_eq!(mesh.face_offsets, vec![0, 4, 8]);
        assert!(mesh.runtime.spatial_groups.is_some());
        // Every corner still references a valid vertex.
        assert!(mesh.corner_verts.iter().all(|&v| (0..8).contains(&v)));
    }

    #[test]
    fn smooth_and_sharp_from_angle() {
        let mut mesh = quad_mesh();
        mesh_smooth_set(&mut mesh, false, false);
        assert!(mesh.attributes.contains_key("sharp_face"));
        mesh_smooth_set(&mut mesh, true, false);
        assert!(!mesh.attributes.contains_key("sharp_face"));
        mesh_sharp_edges_set_from_angle(&mut mesh, 0.5, false);
        match &mesh.attributes["sharp_edge"].data {
            AttributeData::Bool(values) => assert_eq!(values.len(), 4),
            _ => panic!("sharp_edge type"),
        }
    }
}
