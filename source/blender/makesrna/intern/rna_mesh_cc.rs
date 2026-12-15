//! Rust port of the RNA definitions for meshes: the `Mesh` struct and
//! its satellite structs (`MeshVertex`, `MeshEdge`, `MeshLoop`,
//! `MeshPolygon`, `MeshLoopTriangle`, UV/color/skin layers, the
//! collection structs), the shared delimit/remesh enum tables, and the
//! runtime callbacks behind them.
//!
//! Behaviour is implemented over a local stand-in mesh model: explicit
//! position/edge/face-offset/corner arrays plus a typed attribute
//! store, which is how the upstream accessors actually reach the data
//! (selection/hide/sharp/seam/material-index are boolean/int
//! attributes with well-known names; UV and byte-color layers are
//! corner-domain attributes; skin data is point-domain attributes).
//! Index/lookup/path callbacks, geometry queries (face/triangle
//! normal, centre, area, flip), texspace computation, layer
//! active/default/clone/stencil bookkeeping with its index quirks,
//! pin-layer naming, layer creation/removal, collection growth,
//! material override replacement and the update callbacks' edit-flag
//! logic are all real. Depsgraph tags, window-manager notifiers and
//! batch-cache dirtying are recorded on the stand-in. Things that need
//! the live kernel — BMesh edit-mode data, exact split-normal/tangent
//! solving, tessellation, attribute storage internals, the
//! attributes/animdata/API surfaces defined in other files — are
//! modelled or named in [`STATUS`].

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_mesh.cc";
pub const ORIGINAL_LINES: u32 = 3352;
pub const STATUS: &str = "written-partial: delimit/walk/remesh/normal-domain enum tables, all struct/property/function metadata defined in this file, and runtime callbacks (update family, index/lookup/path, vertex/edge/loop/polygon/triangle accessors, geometry normal/centre/area/flip, texspace, UV/color layer active/default/clone/stencil + new/remove, pin layers, skin vertices, selected totals, materials override apply, collection add) ported over a local mesh+attribute stand-in; omitted live-kernel effects: DEG/WM/batch-cache delivery (recorded), BMesh edit-mode storage (edit_selected totals and edit-mode layer guards modelled as flags), exact split-normal and tangent computation (stored caches or face-normal fallback), corner-triangle tessellation (stored arrays), ED_mesh_uv_add/color_add default-fill and unique naming beyond copy-active/zero/white fill, attribute VArray/CustomData internals, rna_def_attributes_common/rna_def_animdata_common/RNA_api_mesh surfaces from other files, library-override RNA plumbing beyond slot replacement";

// ---------------------------------------------------------------------------
// Constants verified against DNA_mesh_types.h, DNA_ID.h, WM_types.hh,
// bmesh_operator_api.hh, bmesh_walkers.hh and BKE_mesh_types.hh.
// ---------------------------------------------------------------------------

/// BMesh operator delimit bits (`BMO_DELIM_*`).
pub const BMO_DELIM_NORMAL: i32 = 1 << 0;
pub const BMO_DELIM_MATERIAL: i32 = 1 << 1;
pub const BMO_DELIM_SEAM: i32 = 1 << 2;
pub const BMO_DELIM_SHARP: i32 = 1 << 3;
pub const BMO_DELIM_UV: i32 = 1 << 4;

/// BMesh walker delimit bits (`BMW_DELIMIT_*`).
pub const BMW_DELIMIT_EDGE_LOOP_INNER_CORNERS: i32 = 1 << 0;
pub const BMW_DELIMIT_EDGE_LOOP_OUTER_CORNERS: i32 = 1 << 1;
pub const BMW_DELIMIT_EDGE_LOOP_NGONS: i32 = 1 << 2;
pub const BMW_DELIMIT_EDGE_RING_NGONS: i32 = 1 << 3;
pub const BMW_DELIMIT_EDGE_MARK_SEAM: i32 = 1 << 4;
pub const BMW_DELIMIT_EDGE_MARK_SHARP: i32 = 1 << 5;
pub const BMW_DELIMIT_FACE_MARK_MATERIAL: i32 = 1 << 6;

/// Remesh mode (`eMesh_RemeshMode`).
pub const REMESH_VOXEL: i8 = 0;
pub const REMESH_QUAD: i8 = 1;

/// Texture-space flags.
pub const ME_TEXSPACE_FLAG_AUTO: i8 = 1 << 0;
pub const ME_TEXSPACE_FLAG_AUTO_EVALUATED: i8 = 1 << 1;

/// Edit flags (`eMesh_EditFlag`).
pub const ME_EDIT_MIRROR_VERTEX_GROUPS: i8 = 1 << 0;
pub const ME_EDIT_PAINT_FACE_SEL: i8 = 1 << 3;
pub const ME_EDIT_MIRROR_TOPO: i8 = 1 << 4;
pub const ME_EDIT_PAINT_VERT_SEL: i8 = 1 << 5;

/// Mesh flags used by remesh properties (`eMesh_Flag`).
pub const ME_REMESH_REPROJECT_ATTRIBUTES: i32 = 1 << 8;
pub const ME_REMESH_FIX_POLES: i32 = 1 << 13;
pub const ME_REMESH_REPROJECT_VOLUME: i32 = 1 << 14;

/// Symmetry flags.
pub const ME_SYMMETRY_X: i8 = 1 << 0;
pub const ME_SYMMETRY_Y: i8 = 1 << 1;
pub const ME_SYMMETRY_Z: i8 = 1 << 2;
pub const ME_SYMMETRY_RADIAL: i8 = 1 << 3;

/// Normal domain values (`bke::MeshNormalDomain`): note the enum
/// table lists POINT first although FACE has the smaller value.
pub const MESH_NORMAL_DOMAIN_FACE: i8 = 0;
pub const MESH_NORMAL_DOMAIN_POINT: i8 = 1;
pub const MESH_NORMAL_DOMAIN_CORNER: i8 = 2;

/// Depsgraph recalc bits and notifier codes used by update callbacks.
pub const ID_RECALC_GEOMETRY: i32 = 1 << 1;
pub const ID_RECALC_PARAMETERS: i32 = 1 << 21;
pub const NC_GEOM: u32 = 17 << 24;
pub const NC_SPACE: u32 = 16 << 24;
pub const ND_SELECT: u32 = 90 << 16;
pub const ND_DATA: u32 = 91 << 16;
pub const ND_SPACE_VIEW3D: u32 = 10 << 16;

/// RNA editable flag returned by the texspace editable callback.
pub const PROP_EDITABLE: i32 = 1 << 4;

/// Layer name length cap without prefix (`MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX`).
pub const MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX: usize = 64;
/// Full layer name buffer size (`MAX_CUSTOMDATA_LAYER_NAME`).
pub const MAX_CUSTOMDATA_LAYER_NAME: usize = 68;

// ---------------------------------------------------------------------------
// Enum item tables defined at the top of the upstream file (always
// compiled, shared with operators) plus the local normal-domain table.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub label: &'static str,
    pub description: &'static str,
}

const fn item(value: i32, identifier: &'static str, label: &'static str, description: &'static str) -> EnumItem {
    EnumItem { value, identifier, label, description }
}

pub const MESH_DELIMIT_MODE_ITEMS: &[EnumItem] = &[
    item(BMO_DELIM_NORMAL, "NORMAL", "Normal", "Delimit by face directions"),
    item(BMO_DELIM_MATERIAL, "MATERIAL", "Material", "Delimit by face material"),
    item(BMO_DELIM_SEAM, "SEAM", "Seam", "Delimit by edge seams"),
    item(BMO_DELIM_SHARP, "SHARP", "Sharp", "Delimit by sharp edges"),
    item(BMO_DELIM_UV, "UV", "UVs", "Delimit by UV coordinates"),
];

pub const MESH_WALK_DELIMIT_EDGE_LOOP_ITEMS: &[EnumItem] = &[
    item(BMW_DELIMIT_EDGE_MARK_SEAM, "SEAM", "Seam", "Delimit edge loop selection at seams"),
    item(BMW_DELIMIT_EDGE_MARK_SHARP, "SHARP", "Sharp", "Delimit edge loop selection at sharp edges"),
    item(BMW_DELIMIT_EDGE_LOOP_NGONS, "NGONS", "N-gons", "Stop boundary selection at n-gons"),
    item(BMW_DELIMIT_EDGE_LOOP_INNER_CORNERS, "INNER_CORNERS", "Inner Corners", "Stop boundary selection at vertices with more than three edges"),
    item(BMW_DELIMIT_EDGE_LOOP_OUTER_CORNERS, "OUTER_CORNERS", "Outer Corners", "Stop boundary selection at vertices with two edges when they share a face that is not an n-gon"),
];

pub const MESH_WALK_DELIMIT_EDGE_RING_ITEMS: &[EnumItem] = &[
    item(BMW_DELIMIT_EDGE_MARK_SEAM, "SEAM", "Seam", "Delimit edge ring selection at seams"),
    item(BMW_DELIMIT_EDGE_MARK_SHARP, "SHARP", "Sharp", "Delimit edge ring selection at sharp edges"),
    item(BMW_DELIMIT_FACE_MARK_MATERIAL, "MATERIAL", "Material", "Delimit edge ring selection at material boundaries"),
    item(BMW_DELIMIT_EDGE_RING_NGONS, "NGONS", "N-gons", "Allow edge ring selection to step over n-gons with an even number of sides"),
];

pub const MESH_WALK_DELIMIT_FACE_LOOP_ITEMS: &[EnumItem] = &[
    item(BMW_DELIMIT_EDGE_MARK_SEAM, "SEAM", "Seam", "Delimit face loop selection at seams"),
    item(BMW_DELIMIT_EDGE_MARK_SHARP, "SHARP", "Sharp", "Delimit face loop selection at sharp edges"),
    item(BMW_DELIMIT_FACE_MARK_MATERIAL, "MATERIAL", "Material", "Delimit face loop selection at material boundaries"),
];

pub const MESH_REMESH_MODE_ITEMS: &[EnumItem] = &[
    item(REMESH_VOXEL as i32, "VOXEL", "Voxel", "Use the voxel remesher"),
    item(REMESH_QUAD as i32, "QUAD", "Quad", "Use the quad remesher"),
];

pub const NORMAL_DOMAIN_ITEMS: &[EnumItem] = &[
    item(MESH_NORMAL_DOMAIN_POINT as i32, "POINT", "Point", ""),
    item(MESH_NORMAL_DOMAIN_FACE as i32, "FACE", "Face", ""),
    item(MESH_NORMAL_DOMAIN_CORNER as i32, "CORNER", "Corner", ""),
];

pub fn enum_identifier(items: &[EnumItem], value: i32) -> Option<&'static str> {
    items.iter().find(|i| i.value == value).map(|i| i.identifier)
}

// ---------------------------------------------------------------------------
// Attribute store: the typed layers the accessors read and write.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrDomain {
    Point,
    Edge,
    Face,
    Corner,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AttrData {
    Bool(Vec<bool>),
    Int(Vec<i32>),
    Float2(Vec<[f32; 2]>),
    ByteColor(Vec<[u8; 4]>),
}

impl AttrData {
    pub fn len(&self) -> usize {
        match self {
            AttrData::Bool(v) => v.len(),
            AttrData::Int(v) => v.len(),
            AttrData::Float2(v) => v.len(),
            AttrData::ByteColor(v) => v.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Grow (with type defaults) or truncate to `len` elements.
    pub fn resize(&mut self, len: usize) {
        match self {
            AttrData::Bool(v) => v.resize(len, false),
            AttrData::Int(v) => v.resize(len, 0),
            AttrData::Float2(v) => v.resize(len, [0.0; 2]),
            AttrData::ByteColor(v) => v.resize(len, [0; 4]),
        }
    }

    pub fn kind_name(&self) -> &'static str {
        match self {
            AttrData::Bool(_) => "bool",
            AttrData::Int(_) => "int",
            AttrData::Float2(_) => "float2",
            AttrData::ByteColor(_) => "byte_color",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub domain: AttrDomain,
    pub data: AttrData,
}

impl Attribute {
    /// Internal attributes carry a leading dot and are hidden from the
    /// layer collections (selection/hide/pin layers, for example).
    pub fn is_internal(&self) -> bool {
        self.name.starts_with('.')
    }
}

// ---------------------------------------------------------------------------
// Local stand-in mesh model.
// ---------------------------------------------------------------------------

/// Stand-in for the `Mesh` data-block, reduced to the arrays and
/// fields this file's callbacks touch. `face_offsets` has one entry
/// per face plus a final total, mirroring the upstream layout where a
/// polygon pointer addresses its offset entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Mesh {
    pub name: String,
    pub users: i32,
    pub positions: Vec<[f32; 3]>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    /// Tessellation cache: corner-index triples and their face index.
    pub corner_tris: Vec<[i32; 3]>,
    pub corner_tri_faces: Vec<i32>,
    pub attributes: Vec<Attribute>,
    /// Per-vertex deform weights: `(group index, weight)` pairs.
    pub deform_verts: Vec<Vec<(i32, f32)>>,
    /// Stored normal caches; computed on demand when absent.
    pub vert_normals_cache: Option<Vec<[f32; 3]>>,
    pub face_normals_cache: Option<Vec<[f32; 3]>>,
    pub corner_normals_cache: Option<Vec<[f32; 3]>>,
    /// Tangent layer (`xyz` + bitangent sign in `w`), when computed.
    pub tangents: Option<Vec<[f32; 4]>>,
    /// Original-coordinates layer for undeformed positions.
    pub orco: Option<Vec<[f32; 3]>>,
    pub has_custom_loop_normals: bool,
    pub normals_domain: i8,
    pub loose_edges: Vec<bool>,
    pub editmode: bool,
    /// Edit-mode selected counts `[verts, edges, faces]`; the selected
    /// totals read as zero outside edit mode.
    pub edit_selected: Option<[i32; 3]>,
    pub act_face: i32,
    pub flag: i32,
    pub editflag: i8,
    pub symmetry: i8,
    pub radial_symmetry: [i32; 3],
    pub remesh_mode: i8,
    pub remesh_voxel_size: f32,
    pub remesh_voxel_adaptivity: f32,
    pub texspace_flag: i8,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    /// Texture-space source mesh name (`texcomesh`), if any. Both the
    /// `texture_mesh` and `texco_mesh` properties address this field.
    pub texcomesh: Option<String>,
    pub shape_keys: Option<String>,
    pub materials: Vec<Option<String>>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
    pub clone_uv_map: Option<String>,
    pub stencil_uv_map: Option<String>,
    pub active_color: Option<String>,
    pub default_color: Option<String>,
    // Recorded side effects.
    pub deg_tags: Vec<i32>,
    pub notifiers: Vec<u32>,
    pub batch_cache_dirty: bool,
    pub positions_changed_tags: u32,
    pub tessface_clears: u32,
    pub runtime_geometry_clears: u32,
}

impl Default for Mesh {
    fn default() -> Self {
        Self {
            name: String::new(),
            users: 0,
            positions: Vec::new(),
            edges: Vec::new(),
            face_offsets: vec![0],
            corner_verts: Vec::new(),
            corner_edges: Vec::new(),
            corner_tris: Vec::new(),
            corner_tri_faces: Vec::new(),
            attributes: Vec::new(),
            deform_verts: Vec::new(),
            vert_normals_cache: None,
            face_normals_cache: None,
            corner_normals_cache: None,
            tangents: None,
            orco: None,
            has_custom_loop_normals: false,
            normals_domain: MESH_NORMAL_DOMAIN_POINT,
            loose_edges: Vec::new(),
            editmode: false,
            edit_selected: None,
            act_face: -1,
            flag: ME_REMESH_REPROJECT_VOLUME | ME_REMESH_REPROJECT_ATTRIBUTES,
            editflag: ME_EDIT_MIRROR_VERTEX_GROUPS,
            symmetry: 0,
            radial_symmetry: [1; 3],
            remesh_mode: REMESH_VOXEL,
            remesh_voxel_size: 0.1,
            remesh_voxel_adaptivity: 0.0,
            texspace_flag: ME_TEXSPACE_FLAG_AUTO,
            texspace_location: [0.0; 3],
            texspace_size: [1.0; 3],
            texcomesh: None,
            shape_keys: None,
            materials: Vec::new(),
            active_uv_map: None,
            default_uv_map: None,
            clone_uv_map: None,
            stencil_uv_map: None,
            active_color: None,
            default_color: None,
            deg_tags: Vec::new(),
            notifiers: Vec::new(),
            batch_cache_dirty: false,
            positions_changed_tags: 0,
            tessface_clears: 0,
            runtime_geometry_clears: 0,
        }
    }
}

impl Mesh {
    pub fn new(name: &str, users: i32) -> Self {
        Self { name: name.to_string(), users, ..Default::default() }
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

    pub fn domain_len(&self, domain: AttrDomain) -> usize {
        match domain {
            AttrDomain::Point => self.verts_num(),
            AttrDomain::Edge => self.edges_num(),
            AttrDomain::Face => self.faces_num(),
            AttrDomain::Corner => self.corners_num(),
        }
    }

    /// `(start, size)` corner range of a face.
    pub fn face_range(&self, face: usize) -> (usize, usize) {
        let start = self.face_offsets[face] as usize;
        let end = self.face_offsets[face + 1] as usize;
        (start, end - start)
    }

    pub fn face_verts(&self, face: usize) -> Vec<i32> {
        let (start, size) = self.face_range(face);
        self.corner_verts[start..start + size].to_vec()
    }

    // -- attribute access ---------------------------------------------------

    pub fn attribute(&self, name: &str) -> Option<&Attribute> {
        self.attributes.iter().find(|a| a.name == name)
    }

    pub fn attribute_mut(&mut self, name: &str) -> Option<&mut Attribute> {
        self.attributes.iter_mut().find(|a| a.name == name)
    }

    pub fn has_attribute(&self, name: &str) -> bool {
        self.attribute(name).is_some()
    }

    /// Ensure a boolean attribute exists at domain length; returns
    /// whether it had to be created.
    pub fn ensure_bool_attr(&mut self, name: &str, domain: AttrDomain) -> bool {
        if self.has_attribute(name) {
            return false;
        }
        let len = self.domain_len(domain);
        self.attributes.push(Attribute {
            name: name.to_string(),
            domain,
            data: AttrData::Bool(vec![false; len]),
        });
        true
    }

    pub fn ensure_int_attr(&mut self, name: &str, domain: AttrDomain) -> bool {
        if self.has_attribute(name) {
            return false;
        }
        let len = self.domain_len(domain);
        self.attributes.push(Attribute {
            name: name.to_string(),
            domain,
            data: AttrData::Int(vec![0; len]),
        });
        true
    }

    /// Boolean attribute read with the upstream default of `false`
    /// when the layer does not exist.
    pub fn bool_attr_get(&self, name: &str, index: usize) -> bool {
        match self.attribute(name) {
            Some(Attribute { data: AttrData::Bool(v), .. }) => {
                v.get(index).copied().unwrap_or(false)
            }
            _ => false,
        }
    }

    /// Boolean attribute write, creating the layer on first use (the
    /// `ensure_for_write` behaviour of the setters).
    pub fn bool_attr_set(&mut self, name: &str, domain: AttrDomain, index: usize, value: bool) {
        self.ensure_bool_attr(name, domain);
        if let Some(Attribute { data: AttrData::Bool(v), .. }) = self.attribute_mut(name) {
            if index >= v.len() {
                v.resize(index + 1, false);
            }
            v[index] = value;
        }
    }

    pub fn int_attr_get(&self, name: &str, index: usize) -> i32 {
        match self.attribute(name) {
            Some(Attribute { data: AttrData::Int(v), .. }) => {
                v.get(index).copied().unwrap_or(0)
            }
            _ => 0,
        }
    }

    pub fn int_attr_set(&mut self, name: &str, domain: AttrDomain, index: usize, value: i32) {
        self.ensure_int_attr(name, domain);
        if let Some(Attribute { data: AttrData::Int(v), .. }) = self.attribute_mut(name) {
            if index >= v.len() {
                v.resize(index + 1, 0);
            }
            v[index] = value;
        }
    }

    /// Resize every attribute to its domain length after topology
    /// growth through the collection `add` functions.
    pub fn resize_attributes(&mut self) {
        let lens = [
            (AttrDomain::Point, self.verts_num()),
            (AttrDomain::Edge, self.edges_num()),
            (AttrDomain::Face, self.faces_num()),
            (AttrDomain::Corner, self.corners_num()),
        ];
        for attr in &mut self.attributes {
            let len = lens.iter().find(|(d, _)| *d == attr.domain).unwrap().1;
            attr.data.resize(len);
        }
        self.loose_edges.resize(self.edges_num(), false);
    }

    // -- recorded kernel side effects ---------------------------------------

    pub fn tag_positions_changed(&mut self) {
        self.positions_changed_tags += 1;
        self.vert_normals_cache = None;
        self.face_normals_cache = None;
        self.corner_normals_cache = None;
    }

    pub fn tessface_clear(&mut self) {
        self.tessface_clears += 1;
        self.corner_tris.clear();
        self.corner_tri_faces.clear();
    }

    pub fn runtime_clear_geometry(&mut self) {
        self.runtime_geometry_clears += 1;
        self.vert_normals_cache = None;
        self.face_normals_cache = None;
        self.corner_normals_cache = None;
        self.tangents = None;
    }
}

// ---------------------------------------------------------------------------
// Small vector helpers and face/triangle geometry.
// ---------------------------------------------------------------------------

pub fn sub3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn len3(v: [f32; 3]) -> f32 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

pub fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = len3(v);
    if len > 0.0 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0; 3]
    }
}

/// Unit normal of a triangle from its corner positions.
pub fn normal_tri_v3(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    normalize3(cross3(sub3(b, a), sub3(c, a)))
}

/// Area of a triangle from its corner positions.
pub fn area_tri_v3(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> f32 {
    0.5 * len3(cross3(sub3(b, a), sub3(c, a)))
}

/// Face normal via Newell's method over the face's vertex positions.
pub fn face_normal_calc(positions: &[[f32; 3]], face_verts: &[i32]) -> [f32; 3] {
    let mut n = [0.0f32; 3];
    let count = face_verts.len();
    for i in 0..count {
        let a = positions[face_verts[i] as usize];
        let b = positions[face_verts[(i + 1) % count] as usize];
        n[0] += (a[1] - b[1]) * (a[2] + b[2]);
        n[1] += (a[2] - b[2]) * (a[0] + b[0]);
        n[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    normalize3(n)
}

/// Face centre: average of the face's vertex positions.
pub fn face_center_calc(positions: &[[f32; 3]], face_verts: &[i32]) -> [f32; 3] {
    let mut center = [0.0f32; 3];
    for &v in face_verts {
        let p = positions[v as usize];
        center[0] += p[0];
        center[1] += p[1];
        center[2] += p[2];
    }
    if !face_verts.is_empty() {
        let inv = 1.0 / face_verts.len() as f32;
        center = [center[0] * inv, center[1] * inv, center[2] * inv];
    }
    center
}

/// Face area: fan triangulation from the first vertex.
pub fn face_area_calc(positions: &[[f32; 3]], face_verts: &[i32]) -> f32 {
    if face_verts.len() < 3 {
        return 0.0;
    }
    let a = positions[face_verts[0] as usize];
    let mut area = 0.0;
    for i in 1..face_verts.len() - 1 {
        area += area_tri_v3(
            a,
            positions[face_verts[i] as usize],
            positions[face_verts[i + 1] as usize],
        );
    }
    area
}

/// Escape a layer name for inclusion in a quoted RNA path segment.
pub fn str_escape(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Round-and-clamp a 0..1 float channel to a byte, as the loop-color
/// setter does.
pub fn round_fl_to_uchar_clamp(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

// ---------------------------------------------------------------------------
// Update callbacks. All of them skip meshes without users (importers
// build meshes before linking them); the edit-flag ones still apply
// their flag logic before the draw update checks the user count.
// ---------------------------------------------------------------------------

/// Legacy full-tag update: depsgraph tag 0 plus geometry/data notifier.
pub fn rna_mesh_update_data_legacy_deg_tag_all(mesh: &mut Mesh) {
    if mesh.users <= 0 {
        return;
    }
    mesh.deg_tags.push(0);
    mesh.notifiers.push(NC_GEOM | ND_DATA);
}

/// Geometry + parameters tag, for texture-space changes.
pub fn rna_mesh_update_geom_and_params(mesh: &mut Mesh) {
    if mesh.users <= 0 {
        return;
    }
    mesh.deg_tags.push(ID_RECALC_GEOMETRY | ID_RECALC_PARAMETERS);
    mesh.notifiers.push(NC_GEOM | ND_DATA);
}

/// Weight edits dirty the whole batch cache, then legacy-tag.
pub fn rna_mesh_update_data_edit_weight(mesh: &mut Mesh) {
    mesh.batch_cache_dirty = true;
    rna_mesh_update_data_legacy_deg_tag_all(mesh);
}

/// Active-color edits dirty the whole batch cache, then legacy-tag.
pub fn rna_mesh_update_data_edit_active_color(mesh: &mut Mesh) {
    mesh.batch_cache_dirty = true;
    rna_mesh_update_data_legacy_deg_tag_all(mesh);
}

/// Selection changes only notify; no depsgraph tag.
pub fn rna_mesh_update_select(mesh: &mut Mesh) {
    if mesh.users <= 0 {
        return;
    }
    mesh.notifiers.push(NC_GEOM | ND_SELECT);
}

/// Draw-only update: geometry/data notifier, no depsgraph tag.
pub fn rna_mesh_update_draw(mesh: &mut Mesh) {
    if mesh.users <= 0 {
        return;
    }
    mesh.notifiers.push(NC_GEOM | ND_DATA);
}

/// Enabling bone selection clears both paint-mask modes.
pub fn rna_mesh_update_bone_selection_mode(mesh: &mut Mesh) {
    mesh.editflag &= !ME_EDIT_PAINT_VERT_SEL;
    mesh.editflag &= !ME_EDIT_PAINT_FACE_SEL;
    mesh.batch_cache_dirty = true;
    rna_mesh_update_draw(mesh);
}

/// Vertex paint mask and face paint mask are mutually exclusive:
/// turning the vertex mask on (both bits set) clears the face mask.
pub fn rna_mesh_update_vertmask(mesh: &mut Mesh) {
    if mesh.editflag & ME_EDIT_PAINT_VERT_SEL != 0 && mesh.editflag & ME_EDIT_PAINT_FACE_SEL != 0 {
        mesh.editflag &= !ME_EDIT_PAINT_FACE_SEL;
    }
    mesh.batch_cache_dirty = true;
    rna_mesh_update_draw(mesh);
}

/// Mirror of the vertex-mask update for the face mask.
pub fn rna_mesh_update_facemask(mesh: &mut Mesh) {
    if mesh.editflag & ME_EDIT_PAINT_VERT_SEL != 0 && mesh.editflag & ME_EDIT_PAINT_FACE_SEL != 0 {
        mesh.editflag &= !ME_EDIT_PAINT_VERT_SEL;
    }
    mesh.batch_cache_dirty = true;
    rna_mesh_update_draw(mesh);
}

/// Position edits legacy-tag (the positions-changed tag itself is
/// issued by the coordinate setter).
pub fn rna_mesh_update_positions_tag(mesh: &mut Mesh) {
    rna_mesh_update_data_legacy_deg_tag_all(mesh);
}

// ---------------------------------------------------------------------------
// Index getters and collection lookups. Upstream these are pointer
// differences into the mesh arrays; here the element index is the
// identity, validated against the array length.
// ---------------------------------------------------------------------------

fn checked_index(index: i32, len: usize) -> Option<usize> {
    if index < 0 || index as usize >= len {
        None
    } else {
        Some(index as usize)
    }
}

pub fn rna_mesh_vertex_index_get(mesh: &Mesh, index: i32) -> Option<usize> {
    checked_index(index, mesh.verts_num())
}

pub fn rna_mesh_edge_index_get(mesh: &Mesh, index: i32) -> Option<usize> {
    checked_index(index, mesh.edges_num())
}

pub fn rna_mesh_polygon_index_get(mesh: &Mesh, index: i32) -> Option<usize> {
    checked_index(index, mesh.faces_num())
}

pub fn rna_mesh_loop_index_get(mesh: &Mesh, index: i32) -> Option<usize> {
    checked_index(index, mesh.corners_num())
}

pub fn rna_mesh_loop_triangle_index_get(mesh: &Mesh, index: i32) -> Option<usize> {
    checked_index(index, mesh.corner_tris.len())
}

pub fn rna_mesh_loop_triangle_polygon_index_get(mesh: &Mesh, index: i32) -> Option<i32> {
    let index = rna_mesh_loop_triangle_index_get(mesh, index)?;
    mesh.corner_tri_faces.get(index).copied()
}

pub fn rna_mesh_loop_triangles_length(mesh: &Mesh) -> usize {
    mesh.corner_tris.len()
}

pub fn rna_mesh_loop_triangles_lookup_int(mesh: &Mesh, index: i32) -> Option<[i32; 3]> {
    let index = rna_mesh_loop_triangle_index_get(mesh, index)?;
    Some(mesh.corner_tris[index])
}

pub fn rna_mesh_loop_triangle_polygons_lookup_int(mesh: &Mesh, index: i32) -> Option<i32> {
    rna_mesh_loop_triangle_polygon_index_get(mesh, index)
}

pub fn rna_mesh_vertices_lookup_int(mesh: &Mesh, index: i32) -> Option<[f32; 3]> {
    mesh.positions.get(checked_index(index, mesh.verts_num())?).copied()
}

pub fn rna_mesh_edges_lookup_int(mesh: &Mesh, index: i32) -> Option<[i32; 2]> {
    mesh.edges.get(checked_index(index, mesh.edges_num())?).copied()
}

pub fn rna_mesh_polygons_lookup_int(mesh: &Mesh, index: i32) -> Option<i32> {
    let index = checked_index(index, mesh.faces_num())?;
    Some(mesh.face_offsets[index])
}

pub fn rna_mesh_loops_lookup_int(mesh: &Mesh, index: i32) -> Option<i32> {
    mesh.corner_verts.get(checked_index(index, mesh.corners_num())?).copied()
}

// ---------------------------------------------------------------------------
// Normals. Stored caches win; otherwise face normals come from
// Newell's method, vertex normals average the surrounding face
// normals, and corner normals fall back to their face normal (the
// exact split-normal solve needs sharp-edge/custom data machinery).
// ---------------------------------------------------------------------------

pub fn mesh_face_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    if let Some(cache) = &mesh.face_normals_cache {
        return cache.clone();
    }
    (0..mesh.faces_num())
        .map(|f| face_normal_calc(&mesh.positions, &mesh.face_verts(f)))
        .collect()
}

pub fn mesh_vert_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    if let Some(cache) = &mesh.vert_normals_cache {
        return cache.clone();
    }
    let face_normals = mesh_face_normals(mesh);
    let mut acc = vec![[0.0f32; 3]; mesh.verts_num()];
    for face in 0..mesh.faces_num() {
        let n = face_normals[face];
        for v in mesh.face_verts(face) {
            if let Some(slot) = acc.get_mut(v as usize) {
                slot[0] += n[0];
                slot[1] += n[1];
                slot[2] += n[2];
            }
        }
    }
    acc.into_iter().map(normalize3).collect()
}

pub fn mesh_corner_normals(mesh: &Mesh) -> Vec<[f32; 3]> {
    if let Some(cache) = &mesh.corner_normals_cache {
        return cache.clone();
    }
    let face_normals = mesh_face_normals(mesh);
    let mut out = Vec::with_capacity(mesh.corners_num());
    for face in 0..mesh.faces_num() {
        let (_, size) = mesh.face_range(face);
        for _ in 0..size {
            out.push(face_normals[face]);
        }
    }
    out
}

pub fn rna_mesh_normals_domain_get(mesh: &Mesh) -> i32 {
    mesh.normals_domain as i32
}

pub fn rna_mesh_vertex_normals_length(mesh: &Mesh) -> usize {
    mesh.verts_num()
}

pub fn rna_mesh_vertex_normals_lookup_int(mesh: &Mesh, index: i32) -> Option<[f32; 3]> {
    mesh_vert_normals(mesh).get(checked_index(index, mesh.verts_num())?).copied()
}

pub fn rna_mesh_poly_normals_length(mesh: &Mesh) -> usize {
    mesh.faces_num()
}

pub fn rna_mesh_poly_normals_lookup_int(mesh: &Mesh, index: i32) -> Option<[f32; 3]> {
    mesh_face_normals(mesh).get(checked_index(index, mesh.faces_num())?).copied()
}

pub fn rna_mesh_corner_normals_length(mesh: &Mesh) -> usize {
    mesh.corners_num()
}

pub fn rna_mesh_corner_normals_lookup_int(mesh: &Mesh, index: i32) -> Option<[f32; 3]> {
    let index = checked_index(index, mesh.corners_num())?;
    let normals = mesh_corner_normals(mesh);
    if normals.is_empty() {
        return None;
    }
    normals.get(index).copied()
}

pub fn rna_mesh_has_custom_normals_get(mesh: &Mesh) -> bool {
    mesh.has_custom_loop_normals
}

// ---------------------------------------------------------------------------
// Vertex / edge / loop / polygon / triangle accessors.
// ---------------------------------------------------------------------------

pub fn rna_mesh_vertex_co_get(mesh: &Mesh, index: usize) -> [f32; 3] {
    mesh.positions[index]
}

pub fn rna_mesh_vertex_co_set(mesh: &mut Mesh, index: usize, value: [f32; 3]) {
    mesh.positions[index] = value;
    mesh.tag_positions_changed();
}

pub fn rna_mesh_vertex_normal_get(mesh: &Mesh, index: usize) -> [f32; 3] {
    mesh_vert_normals(mesh)[index]
}

pub fn rna_mesh_vertex_hide_get(mesh: &Mesh, index: usize) -> bool {
    mesh.bool_attr_get(".hide_vert", index)
}

pub fn rna_mesh_vertex_hide_set(mesh: &mut Mesh, index: usize, value: bool) {
    mesh.bool_attr_set(".hide_vert", AttrDomain::Point, index, value);
}

pub fn rna_mesh_vertex_select_get(mesh: &Mesh, index: usize) -> bool {
    mesh.bool_attr_get(".select_vert", index)
}

pub fn rna_mesh_vertex_select_set(mesh: &mut Mesh, index: usize, value: bool) {
    mesh.bool_attr_set(".select_vert", AttrDomain::Point, index, value);
}

/// Weights of the vertex groups this vertex belongs to; empty when
/// there is no deform data at all.
pub fn rna_mesh_vertex_groups(mesh: &Mesh, index: usize) -> Vec<(i32, f32)> {
    mesh.deform_verts.get(index).cloned().unwrap_or_default()
}

/// Undeformed coordinate: with an orco layer, the normalised 0..1
/// value is mapped back through the texture space; without one, the
/// position itself. `texspace` is the (location, size) of the mesh
/// (or its texture-space source mesh) after texspace ensure.
pub fn rna_mesh_vertex_undeformed_co_get(
    mesh: &Mesh,
    index: usize,
    texspace: ([f32; 3], [f32; 3]),
) -> [f32; 3] {
    match &mesh.orco {
        Some(orco) => {
            let (loc, size) = texspace;
            let o = orco[index];
            [
                loc[0] + o[0] * size[0],
                loc[1] + o[1] * size[1],
                loc[2] + o[2] * size[2],
            ]
        }
        None => mesh.positions[index],
    }
}

pub fn rna_mesh_edge_hide_get(mesh: &Mesh, index: usize) -> bool {
    mesh.bool_attr_get(".hide_edge", index)
}

pub fn rna_mesh_edge_hide_set(mesh: &mut Mesh, index: usize, value: bool) {
    mesh.bool_attr_set(".hide_edge", AttrDomain::Edge, index, value);
}

pub fn rna_mesh_edge_select_get(mesh: &Mesh, index: usize) -> bool {
    mesh.bool_attr_get(".select_edge", index)
}

pub fn rna_mesh_edge_select_set(mesh: &mut Mesh, index: usize, value: bool) {
    mesh.bool_attr_set(".select_edge", AttrDomain::Edge, index, value);
}

pub fn rna_mesh_edge_use_edge_sharp_get(mesh: &Mesh, index: usize) -> bool {
    mesh.bool_attr_get("sharp_edge", index)
}

pub fn rna_mesh_edge_use_edge_sharp_set(mesh: &mut Mesh, index: usize, value: bool) {
    mesh.bool_attr_set("sharp_edge", AttrDomain::Edge, index, value);
}

pub fn rna_mesh_edge_use_seam_get(mesh: &Mesh, index: usize) -> bool {
    mesh.bool_attr_get("uv_seam", index)
}

pub fn rna_mesh_edge_use_seam_set(mesh: &mut Mesh, index: usize, value: bool) {
    mesh.bool_attr_set("uv_seam", AttrDomain::Edge, index, value);
}

pub fn rna_mesh_edge_is_loose_get(mesh: &Mesh, index: usize) -> bool {
    mesh.loose_edges.get(index).copied().unwrap_or(false)
}

pub fn rna_mesh_loop_vertex_index_get(mesh: &Mesh, index: usize) -> i32 {
    mesh.corner_verts[index]
}

pub fn rna_mesh_loop_vertex_index_set(mesh: &mut Mesh, index: usize, value: i32) {
    mesh.corner_verts[index] = value;
}

pub fn rna_mesh_loop_edge_index_get(mesh: &Mesh, index: usize) -> i32 {
    mesh.corner_edges[index]
}

pub fn rna_mesh_loop_edge_index_set(mesh: &mut Mesh, index: usize, value: i32) {
    mesh.corner_edges[index] = value;
}

pub fn rna_mesh_loop_normal_get(mesh: &Mesh, index: usize) -> [f32; 3] {
    mesh_corner_normals(mesh)[index]
}

/// Tangent xyz; zero when tangents were never computed.
pub fn rna_mesh_loop_tangent_get(mesh: &Mesh, index: usize) -> [f32; 3] {
    match &mesh.tangents {
        Some(layer) => {
            let t = layer[index];
            [t[0], t[1], t[2]]
        }
        None => [0.0; 3],
    }
}

pub fn rna_mesh_loop_bitangent_sign_get(mesh: &Mesh, index: usize) -> f32 {
    match &mesh.tangents {
        Some(layer) => layer[index][3],
        None => 0.0,
    }
}

/// Bitangent = sign * cross(normal, tangent); zero without tangents.
pub fn rna_mesh_loop_bitangent_get(mesh: &Mesh, index: usize) -> [f32; 3] {
    match &mesh.tangents {
        Some(layer) => {
            let t = layer[index];
            let crossed = cross3(mesh_corner_normals(mesh)[index], [t[0], t[1], t[2]]);
            [crossed[0] * t[3], crossed[1] * t[3], crossed[2] * t[3]]
        }
        None => [0.0; 3],
    }
}

pub fn rna_mesh_polygon_normal_get(mesh: &Mesh, face: usize) -> [f32; 3] {
    face_normal_calc(&mesh.positions, &mesh.face_verts(face))
}

pub fn rna_mesh_polygon_hide_get(mesh: &Mesh, face: usize) -> bool {
    mesh.bool_attr_get(".hide_poly", face)
}

pub fn rna_mesh_polygon_hide_set(mesh: &mut Mesh, face: usize, value: bool) {
    mesh.bool_attr_set(".hide_poly", AttrDomain::Face, face, value);
}

/// Smooth shading is the inverse of the `sharp_face` attribute.
pub fn rna_mesh_polygon_use_smooth_get(mesh: &Mesh, face: usize) -> bool {
    !mesh.bool_attr_get("sharp_face", face)
}

pub fn rna_mesh_polygon_use_smooth_set(mesh: &mut Mesh, face: usize, value: bool) {
    mesh.bool_attr_set("sharp_face", AttrDomain::Face, face, !value);
}

pub fn rna_mesh_polygon_select_get(mesh: &Mesh, face: usize) -> bool {
    mesh.bool_attr_get(".select_poly", face)
}

pub fn rna_mesh_polygon_select_set(mesh: &mut Mesh, face: usize, value: bool) {
    mesh.bool_attr_set(".select_poly", AttrDomain::Face, face, value);
}

pub fn rna_mesh_polygon_material_index_get(mesh: &Mesh, face: usize) -> i32 {
    mesh.int_attr_get("material_index", face)
}

pub fn rna_mesh_polygon_material_index_set(mesh: &mut Mesh, face: usize, value: i32) {
    mesh.int_attr_set("material_index", AttrDomain::Face, face, value.max(0));
}

pub fn rna_mesh_polygon_center_get(mesh: &Mesh, face: usize) -> [f32; 3] {
    face_center_calc(&mesh.positions, &mesh.face_verts(face))
}

pub fn rna_mesh_polygon_area_get(mesh: &Mesh, face: usize) -> f32 {
    face_area_calc(&mesh.positions, &mesh.face_verts(face))
}

pub fn rna_mesh_polygon_loop_total_get(mesh: &Mesh, face: usize) -> i32 {
    mesh.face_range(face).1 as i32
}

pub fn rna_mesh_poly_vertices_get_length(mesh: &Mesh, face: usize) -> usize {
    mesh.face_range(face).1
}

pub fn rna_mesh_poly_vertices_get(mesh: &Mesh, face: usize) -> Vec<i32> {
    mesh.face_verts(face)
}

pub fn rna_mesh_poly_vertices_set(mesh: &mut Mesh, face: usize, values: &[i32]) {
    let (start, size) = mesh.face_range(face);
    for (i, &v) in values.iter().take(size).enumerate() {
        mesh.corner_verts[start + i] = v;
    }
}

/// Flip a face's winding: reverse its corner order (verts and edges),
/// then clear tessellation and runtime geometry.
pub fn rna_mesh_polygon_flip(mesh: &mut Mesh, face: usize) {
    let (start, size) = mesh.face_range(face);
    mesh.corner_verts[start..start + size].reverse();
    if mesh.corner_edges.len() >= start + size {
        mesh.corner_edges[start..start + size].reverse();
    }
    mesh.tessface_clear();
    mesh.runtime_clear_geometry();
}

fn tri_positions(mesh: &Mesh, tri: [i32; 3]) -> [[f32; 3]; 3] {
    [
        mesh.positions[mesh.corner_verts[tri[0] as usize] as usize],
        mesh.positions[mesh.corner_verts[tri[1] as usize] as usize],
        mesh.positions[mesh.corner_verts[tri[2] as usize] as usize],
    ]
}

pub fn rna_mesh_loop_triangle_verts_get(mesh: &Mesh, index: usize) -> [i32; 3] {
    let tri = mesh.corner_tris[index];
    [
        mesh.corner_verts[tri[0] as usize],
        mesh.corner_verts[tri[1] as usize],
        mesh.corner_verts[tri[2] as usize],
    ]
}

pub fn rna_mesh_loop_triangle_normal_get(mesh: &Mesh, index: usize) -> [f32; 3] {
    let p = tri_positions(mesh, mesh.corner_tris[index]);
    normal_tri_v3(p[0], p[1], p[2])
}

pub fn rna_mesh_loop_triangle_split_normals_get(mesh: &Mesh, index: usize) -> [[f32; 3]; 3] {
    let normals = mesh_corner_normals(mesh);
    let tri = mesh.corner_tris[index];
    [
        normals[tri[0] as usize],
        normals[tri[1] as usize],
        normals[tri[2] as usize],
    ]
}

pub fn rna_mesh_loop_triangle_area_get(mesh: &Mesh, index: usize) -> f32 {
    let p = tri_positions(mesh, mesh.corner_tris[index]);
    area_tri_v3(p[0], p[1], p[2])
}

pub fn rna_mesh_loop_triangle_material_index_get(mesh: &Mesh, index: usize) -> i32 {
    let face = mesh.corner_tri_faces[index] as usize;
    mesh.int_attr_get("material_index", face)
}

pub fn rna_mesh_loop_triangle_use_smooth_get(mesh: &Mesh, index: usize) -> bool {
    let face = mesh.corner_tri_faces[index] as usize;
    !mesh.bool_attr_get("sharp_face", face)
}

/// Loop color channels as 0..1 floats.
pub fn rna_mesh_loop_color_color_get(color: [u8; 4]) -> [f32; 4] {
    [
        color[0] as f32 / 255.0,
        color[1] as f32 / 255.0,
        color[2] as f32 / 255.0,
        color[3] as f32 / 255.0,
    ]
}

pub fn rna_mesh_loop_color_color_set(values: [f32; 4]) -> [u8; 4] {
    [
        round_fl_to_uchar_clamp(values[0] * 255.0),
        round_fl_to_uchar_clamp(values[1] * 255.0),
        round_fl_to_uchar_clamp(values[2] * 255.0),
        round_fl_to_uchar_clamp(values[3] * 255.0),
    ]
}

// ---------------------------------------------------------------------------
// Texture space.
// ---------------------------------------------------------------------------

pub fn rna_mesh_texspace_editable(mesh: &Mesh) -> i32 {
    if mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO != 0 {
        0
    } else {
        PROP_EDITABLE
    }
}

/// Recompute the automatic texture space from position bounds:
/// location is the bounds centre, size the half extents, with zero
/// sizes bumped to 1 and tiny sizes clamped to 1e-5. Empty meshes use
/// the (-1..1) fallback bounds. No-op when auto-texspace is off.
pub fn mesh_texspace_calc(mesh: &mut Mesh) {
    if mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO == 0 {
        return;
    }
    let (mut min, mut max) = ([-1.0f32; 3], [1.0f32; 3]);
    if !mesh.positions.is_empty() {
        min = mesh.positions[0];
        max = mesh.positions[0];
        for p in &mesh.positions {
            for a in 0..3 {
                min[a] = min[a].min(p[a]);
                max[a] = max[a].max(p[a]);
            }
        }
    }
    for a in 0..3 {
        mesh.texspace_location[a] = (min[a] + max[a]) * 0.5;
        let mut size = (max[a] - min[a]) * 0.5;
        if size == 0.0 {
            size = 1.0;
        } else if size > 0.0 && size < 0.00001 {
            size = 0.00001;
        } else if size < 0.0 && size > -0.00001 {
            size = -0.00001;
        }
        mesh.texspace_size[a] = size;
    }
}

/// Ensure the automatic texture space is evaluated before reading it.
pub fn mesh_texspace_ensure(mesh: &mut Mesh) {
    if mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO != 0
        && mesh.texspace_flag & ME_TEXSPACE_FLAG_AUTO_EVALUATED == 0
    {
        mesh_texspace_calc(mesh);
    }
}

pub fn rna_mesh_texspace_size_get(mesh: &mut Mesh) -> [f32; 3] {
    mesh_texspace_ensure(mesh);
    mesh.texspace_size
}

pub fn rna_mesh_texspace_location_get(mesh: &mut Mesh) -> [f32; 3] {
    mesh_texspace_ensure(mesh);
    mesh.texspace_location
}

// ---------------------------------------------------------------------------
// Layer collections: UV maps and byte-color layers are the visible
// corner-domain attributes of their type, in attribute order.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerKind {
    Uv,
    ByteColor,
}

fn layer_matches(attr: &Attribute, kind: LayerKind) -> bool {
    if attr.domain != AttrDomain::Corner || attr.is_internal() {
        return false;
    }
    match (kind, &attr.data) {
        (LayerKind::Uv, AttrData::Float2(_)) => true,
        (LayerKind::ByteColor, AttrData::ByteColor(_)) => true,
        _ => false,
    }
}

pub fn layer_names(mesh: &Mesh, kind: LayerKind) -> Vec<String> {
    mesh.attributes
        .iter()
        .filter(|a| layer_matches(a, kind))
        .map(|a| a.name.clone())
        .collect()
}

pub fn rna_mesh_uv_layers_length(mesh: &Mesh) -> usize {
    layer_names(mesh, LayerKind::Uv).len()
}

pub fn rna_mesh_vertex_colors_length(mesh: &Mesh) -> usize {
    layer_names(mesh, LayerKind::ByteColor).len()
}

/// Index range for the active-index properties: `0..=max(len-1, 0)`.
pub fn layer_index_range(mesh: &Mesh, kind: LayerKind) -> (i32, i32) {
    let len = layer_names(mesh, kind).len() as i32;
    (0, (len - 1).max(0))
}

pub fn rna_mesh_uv_layer_index_range(mesh: &Mesh) -> (i32, i32) {
    layer_index_range(mesh, LayerKind::Uv)
}

pub fn rna_mesh_vertex_color_index_range(mesh: &Mesh) -> (i32, i32) {
    layer_index_range(mesh, LayerKind::ByteColor)
}

/// Position of a named layer in its collection, or -1 when absent
/// (the attribute-to-index conversion upstream).
pub fn layer_index_of(mesh: &Mesh, kind: LayerKind, name: Option<&str>) -> i32 {
    let Some(name) = name else { return -1 };
    layer_names(mesh, kind)
        .iter()
        .position(|n| n == name)
        .map(|i| i as i32)
        .unwrap_or(-1)
}

pub fn layer_name_at(mesh: &Mesh, kind: LayerKind, index: i32) -> Option<String> {
    if index < 0 {
        return None;
    }
    layer_names(mesh, kind).into_iter().nth(index as usize)
}

// -- UV layer roles: active / default (render) / clone / stencil. -------

pub fn rna_mesh_uv_layer_active_get(mesh: &Mesh) -> Option<String> {
    mesh.active_uv_map.clone()
}

pub fn rna_mesh_uv_layer_active_set(mesh: &mut Mesh, name: Option<String>) {
    mesh.active_uv_map = name;
    mesh.tessface_clear();
}

pub fn rna_mesh_uv_layer_active_index_get(mesh: &Mesh) -> i32 {
    layer_index_of(mesh, LayerKind::Uv, mesh.active_uv_map.as_deref())
}

pub fn rna_mesh_uv_layer_active_index_set(mesh: &mut Mesh, value: i32) {
    let Some(name) = layer_name_at(mesh, LayerKind::Uv, value) else {
        return;
    };
    mesh.active_uv_map = Some(name);
    mesh.tessface_clear();
}

pub fn rna_mesh_uv_layer_default_get(mesh: &Mesh) -> Option<String> {
    mesh.default_uv_map.clone()
}

pub fn rna_mesh_uv_layer_default_set(mesh: &mut Mesh, name: Option<String>) {
    mesh.default_uv_map = name;
    mesh.tessface_clear();
}

pub fn rna_mesh_uv_layer_default_index_get(mesh: &Mesh) -> i32 {
    layer_index_of(mesh, LayerKind::Uv, mesh.default_uv_map.as_deref())
}

pub fn rna_mesh_uv_layer_default_index_set(mesh: &mut Mesh, value: i32) {
    let Some(name) = layer_name_at(mesh, LayerKind::Uv, value) else {
        return;
    };
    mesh.default_uv_map = Some(name);
    mesh.tessface_clear();
}

pub fn rna_mesh_uv_layer_clone_get(mesh: &Mesh) -> Option<String> {
    mesh.clone_uv_map.clone()
}

/// Setting clone/stencil to an empty name clears the role without
/// clearing tessellation; a real name clears tessellation.
pub fn rna_mesh_uv_layer_clone_set(mesh: &mut Mesh, name: &str) {
    mesh.clone_uv_map = None;
    if name.is_empty() {
        return;
    }
    mesh.clone_uv_map = Some(name.to_string());
    mesh.tessface_clear();
}

/// Clone/stencil index reads as 0 (not -1) when the role is unset or
/// points at a missing layer.
pub fn rna_mesh_uv_layer_clone_index_get(mesh: &Mesh) -> i32 {
    match &mesh.clone_uv_map {
        Some(name) => layer_index_of(mesh, LayerKind::Uv, Some(name)).max(0),
        None => 0,
    }
}

pub fn rna_mesh_uv_layer_clone_index_set(mesh: &mut Mesh, value: i32) {
    mesh.clone_uv_map = None;
    let Some(name) = layer_name_at(mesh, LayerKind::Uv, value) else {
        return;
    };
    mesh.clone_uv_map = Some(name);
    mesh.tessface_clear();
}

pub fn rna_mesh_uv_layer_stencil_get(mesh: &Mesh) -> Option<String> {
    mesh.stencil_uv_map.clone()
}

pub fn rna_mesh_uv_layer_stencil_set(mesh: &mut Mesh, name: &str) {
    mesh.stencil_uv_map = None;
    if name.is_empty() {
        return;
    }
    mesh.stencil_uv_map = Some(name.to_string());
    mesh.tessface_clear();
}

pub fn rna_mesh_uv_layer_stencil_index_get(mesh: &Mesh) -> i32 {
    match &mesh.stencil_uv_map {
        Some(name) => layer_index_of(mesh, LayerKind::Uv, Some(name)).max(0),
        None => 0,
    }
}

pub fn rna_mesh_uv_layer_stencil_index_set(mesh: &mut Mesh, value: i32) {
    mesh.stencil_uv_map = None;
    let Some(name) = layer_name_at(mesh, LayerKind::Uv, value) else {
        return;
    };
    mesh.stencil_uv_map = Some(name);
    mesh.tessface_clear();
}

// -- Per-layer role booleans. Setters only act on `true`. ----------------

pub fn rna_mesh_uv_loop_layer_active_get(mesh: &Mesh, layer: &str) -> bool {
    mesh.active_uv_map.as_deref() == Some(layer)
}

pub fn rna_mesh_uv_loop_layer_active_set(mesh: &mut Mesh, layer: &str, value: bool) {
    if value {
        mesh.active_uv_map = Some(layer.to_string());
    }
}

pub fn rna_mesh_uv_loop_layer_active_render_get(mesh: &Mesh, layer: &str) -> bool {
    mesh.default_uv_map.as_deref() == Some(layer)
}

pub fn rna_mesh_uv_loop_layer_active_render_set(mesh: &mut Mesh, layer: &str, value: bool) {
    if value {
        mesh.default_uv_map = Some(layer.to_string());
    }
}

pub fn rna_mesh_uv_loop_layer_clone_get(mesh: &Mesh, layer: &str) -> bool {
    mesh.clone_uv_map.as_deref() == Some(layer)
}

pub fn rna_mesh_uv_loop_layer_clone_set(mesh: &mut Mesh, layer: &str, value: bool) {
    if !value {
        return;
    }
    rna_mesh_uv_layer_clone_set(mesh, layer);
}

pub fn rna_mesh_color_active_get(mesh: &Mesh, layer: &str) -> bool {
    mesh.active_color.as_deref() == Some(layer)
}

pub fn rna_mesh_color_active_set(mesh: &mut Mesh, layer: &str, value: bool) {
    if value {
        mesh.active_color = Some(layer.to_string());
    }
}

pub fn rna_mesh_color_active_render_get(mesh: &Mesh, layer: &str) -> bool {
    mesh.default_color.as_deref() == Some(layer)
}

pub fn rna_mesh_color_active_render_set(mesh: &mut Mesh, layer: &str, value: bool) {
    if value {
        mesh.default_color = Some(layer.to_string());
    }
}

// -- Vertex-color collection active role. --------------------------------

pub fn rna_mesh_vertex_color_active_get(mesh: &Mesh) -> Option<String> {
    mesh.active_color.clone()
}

/// Setting the active color to nothing is a no-op upstream.
pub fn rna_mesh_vertex_color_active_set(mesh: &mut Mesh, name: Option<String>) {
    let Some(name) = name else { return };
    mesh.active_color = Some(name);
}

pub fn rna_mesh_vertex_color_active_index_get(mesh: &Mesh) -> i32 {
    layer_index_of(mesh, LayerKind::ByteColor, mesh.active_color.as_deref())
}

pub fn rna_mesh_vertex_color_active_index_set(mesh: &mut Mesh, value: i32) -> Result<(), String> {
    let Some(name) = layer_name_at(mesh, LayerKind::ByteColor, value) else {
        return Err(format!("Invalid loop byte attribute index {value}"));
    };
    mesh.active_color = Some(name);
    Ok(())
}

// ---------------------------------------------------------------------------
// UV pin layers: a boolean corner attribute named ".pn.<uv name>",
// truncated to the layer-name buffer. In edit mode the collection
// reads empty and ensure returns nothing.
// ---------------------------------------------------------------------------

pub fn uv_map_pin_name_get(uv_name: &str) -> String {
    let mut name = format!(".pn.{uv_name}");
    name.truncate(MAX_CUSTOMDATA_LAYER_NAME - 1);
    name
}

pub fn rna_mesh_uv_loop_layer_pin_length(mesh: &Mesh, layer: &str) -> usize {
    let pin_name = uv_map_pin_name_get(layer);
    match mesh.attribute(&pin_name) {
        Some(attr) => attr.data.len(),
        None => 0,
    }
}

/// Ensure the pin layer exists; returns its name, or `None` in edit
/// mode where pin data lives in the BMesh instead.
pub fn rna_mesh_uv_loop_layer_pin_ensure(mesh: &mut Mesh, layer: &str) -> Option<String> {
    if mesh.editmode {
        return None;
    }
    let pin_name = uv_map_pin_name_get(layer);
    mesh.ensure_bool_attr(&pin_name, AttrDomain::Corner);
    Some(pin_name)
}

pub fn rna_mesh_uv_loop_pin_uv_get(mesh: &Mesh, layer: &str, index: usize) -> bool {
    mesh.bool_attr_get(&uv_map_pin_name_get(layer), index)
}

pub fn rna_mesh_uv_loop_pin_uv_set(mesh: &mut Mesh, layer: &str, index: usize, value: bool) {
    let pin_name = uv_map_pin_name_get(layer);
    mesh.bool_attr_set(&pin_name, AttrDomain::Corner, index, value);
}

pub fn rna_mesh_uv_loop_uv_get(mesh: &Mesh, layer: &str, index: usize) -> [f32; 2] {
    match mesh.attribute(layer) {
        Some(Attribute { data: AttrData::Float2(v), .. }) => {
            v.get(index).copied().unwrap_or([0.0; 2])
        }
        _ => [0.0; 2],
    }
}

pub fn rna_mesh_uv_loop_uv_set(mesh: &mut Mesh, layer: &str, index: usize, value: [f32; 2]) {
    if let Some(Attribute { data: AttrData::Float2(v), .. }) = mesh.attribute_mut(layer) {
        if index < v.len() {
            v[index] = value;
        }
    }
}

/// Reverse lookup result: which layer an element pointer belongs to,
/// its position within the layer group, and the element index.
#[derive(Clone, Debug, PartialEq)]
pub struct AttrReverseLookup {
    pub name: String,
    pub index_in_group: usize,
    pub elem_index: usize,
}

/// Find a corner layer by name/kind and validate an element index
/// into it (the pointer-scan upstream, as an explicit lookup).
pub fn find_attr_lookup(
    mesh: &Mesh,
    kind: LayerKind,
    layer: &str,
    elem_index: usize,
) -> Option<AttrReverseLookup> {
    let names = layer_names(mesh, kind);
    let index_in_group = names.iter().position(|n| n == layer)?;
    let attr = mesh.attribute(layer)?;
    if elem_index >= attr.data.len() {
        return None;
    }
    Some(AttrReverseLookup {
        name: layer.to_string(),
        index_in_group,
        elem_index,
    })
}

// ---------------------------------------------------------------------------
// Skin vertices: point-domain float2 radius attribute plus boolean
// root/loose attributes. The layer exists only when radius data does.
// ---------------------------------------------------------------------------

pub const SKIN_RADIUS_ATTR: &str = "skin_modifier_radius";
pub const SKIN_ROOT_ATTR: &str = "skin_modifier_root";
pub const SKIN_LOOSE_ATTR: &str = "skin_modifier_loose";

pub fn rna_mesh_skin_vertices_length(mesh: &Mesh) -> usize {
    match mesh.attribute(SKIN_RADIUS_ATTR) {
        Some(Attribute { domain: AttrDomain::Point, data: AttrData::Float2(_), .. }) => 1,
        _ => 0,
    }
}

pub fn rna_mesh_skin_vertex_radius_get(mesh: &Mesh, index: usize) -> [f32; 2] {
    match mesh.attribute(SKIN_RADIUS_ATTR) {
        Some(Attribute { data: AttrData::Float2(v), .. }) => {
            v.get(index).copied().unwrap_or([0.0; 2])
        }
        _ => [0.0; 2],
    }
}

pub fn rna_mesh_skin_vertex_radius_set(mesh: &mut Mesh, index: usize, value: [f32; 2]) {
    if !mesh.has_attribute(SKIN_RADIUS_ATTR) {
        let len = mesh.verts_num();
        mesh.attributes.push(Attribute {
            name: SKIN_RADIUS_ATTR.to_string(),
            domain: AttrDomain::Point,
            data: AttrData::Float2(vec![[0.0; 2]; len]),
        });
    }
    if let Some(Attribute { data: AttrData::Float2(v), .. }) =
        mesh.attribute_mut(SKIN_RADIUS_ATTR)
    {
        if index >= v.len() {
            v.resize(index + 1, [0.0; 2]);
        }
        v[index] = value;
    }
}

pub fn rna_mesh_skin_vertex_use_root_get(mesh: &Mesh, index: usize) -> bool {
    if rna_mesh_skin_vertices_length(mesh) == 0 {
        return false;
    }
    mesh.bool_attr_get(SKIN_ROOT_ATTR, index)
}

pub fn rna_mesh_skin_vertex_use_root_set(mesh: &mut Mesh, index: usize, value: bool) {
    if rna_mesh_skin_vertices_length(mesh) == 0 {
        return;
    }
    mesh.bool_attr_set(SKIN_ROOT_ATTR, AttrDomain::Point, index, value);
}

pub fn rna_mesh_skin_vertex_use_loose_get(mesh: &Mesh, index: usize) -> bool {
    if rna_mesh_skin_vertices_length(mesh) == 0 {
        return false;
    }
    mesh.bool_attr_get(SKIN_LOOSE_ATTR, index)
}

pub fn rna_mesh_skin_vertex_use_loose_set(mesh: &mut Mesh, index: usize, value: bool) {
    if rna_mesh_skin_vertices_length(mesh) == 0 {
        return;
    }
    mesh.bool_attr_set(SKIN_LOOSE_ATTR, AttrDomain::Point, index, value);
}

pub fn rna_mesh_skin_vertex_layer_data_lookup_int(mesh: &Mesh, index: i32) -> Option<usize> {
    if rna_mesh_skin_vertices_length(mesh) == 0 {
        return None;
    }
    checked_index(index, mesh.verts_num())
}

pub fn rna_mesh_uv_loop_layer_data_lookup_int(
    mesh: &Mesh,
    layer: &str,
    index: i32,
) -> Option<usize> {
    let attr = mesh.attribute(layer)?;
    checked_index(index, attr.data.len())
}

// ---------------------------------------------------------------------------
// RNA paths.
// ---------------------------------------------------------------------------

pub fn rna_vertex_group_element_path(mesh: &Mesh, vert: usize, group: usize) -> Option<String> {
    let groups = mesh.deform_verts.get(vert)?;
    if group >= groups.len() {
        return None;
    }
    Some(format!("vertices[{vert}].groups[{group}]"))
}

pub fn rna_mesh_polygon_path(index: usize) -> String {
    format!("polygons[{index}]")
}

pub fn rna_mesh_loop_triangle_path(index: usize) -> String {
    format!("loop_triangles[{index}]")
}

pub fn rna_mesh_edge_path(index: usize) -> String {
    format!("edges[{index}]")
}

pub fn rna_mesh_loop_path(index: usize) -> String {
    format!("loops[{index}]")
}

pub fn rna_mesh_vertex_path(index: usize) -> String {
    format!("vertices[{index}]")
}

pub fn rna_mesh_uv_loop_layer_path(name: &str) -> String {
    format!("uv_layers[\"{}\"]", str_escape(name))
}

pub fn rna_mesh_loop_color_layer_path(name: &str) -> String {
    format!("vertex_colors[\"{}\"]", str_escape(name))
}

/// Path of one element inside a corner layer's data collection.
pub fn loop_custom_data_path(collection: &str, lookup: &AttrReverseLookup) -> String {
    format!(
        "{}[\"{}\"].data[{}]",
        collection,
        str_escape(&lookup.name),
        lookup.elem_index
    )
}

pub fn rna_mesh_uv_loop_path(mesh: &Mesh, layer: &str, index: usize) -> Option<String> {
    let lookup = find_attr_lookup(mesh, LayerKind::Uv, layer, index)?;
    Some(loop_custom_data_path("uv_layers", &lookup))
}

pub fn rna_mesh_color_path(mesh: &Mesh, layer: &str, index: usize) -> Option<String> {
    let lookup = find_attr_lookup(mesh, LayerKind::ByteColor, layer, index)?;
    Some(loop_custom_data_path("vertex_colors", &lookup))
}

/// Legacy name-based skin paths (empty name, by design upstream).
pub fn rna_mesh_skin_vertex_layer_path() -> String {
    "skin_vertices[\"\"]".to_string()
}

pub fn rna_mesh_skin_vertex_path(mesh: &Mesh, index: usize) -> Option<String> {
    if rna_mesh_skin_vertices_length(mesh) == 0 || index >= mesh.verts_num() {
        return None;
    }
    Some(format!("skin_vertices[\"\"].data[{index}]"))
}

// ---------------------------------------------------------------------------
// Selected totals and edit mode. Totals come from the edit mesh only;
// outside edit mode they read zero.
// ---------------------------------------------------------------------------

pub fn mesh_count_selected_items(mesh: &Mesh) -> [i32; 3] {
    if mesh.editmode {
        mesh.edit_selected.unwrap_or([0; 3])
    } else {
        [0; 3]
    }
}

pub fn rna_mesh_tot_vert_get(mesh: &Mesh) -> i32 {
    mesh_count_selected_items(mesh)[0]
}

pub fn rna_mesh_tot_edge_get(mesh: &Mesh) -> i32 {
    mesh_count_selected_items(mesh)[1]
}

pub fn rna_mesh_tot_face_get(mesh: &Mesh) -> i32 {
    mesh_count_selected_items(mesh)[2]
}

pub fn rna_mesh_is_editmode_get(mesh: &Mesh) -> bool {
    mesh.editmode
}

// ---------------------------------------------------------------------------
// Layer creation / removal and collection growth.
// ---------------------------------------------------------------------------

/// Unique layer name: the requested name, or with a `.001`-style
/// numeric suffix when taken (truncated to the name cap).
pub fn unique_layer_name(mesh: &Mesh, requested: &str) -> String {
    let base: String = requested.chars().take(MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX).collect();
    if !mesh.has_attribute(&base) {
        return base;
    }
    for n in 1..1000 {
        let suffix = format!(".{n:03}");
        let keep = MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX.saturating_sub(suffix.len());
        let candidate: String = base.chars().take(keep).collect::<String>() + &suffix;
        if !mesh.has_attribute(&candidate) {
            return candidate;
        }
    }
    base
}

/// `vertex_colors.new(name, do_init)`: create a byte-color layer,
/// copying the active layer when `do_init` and one exists, else
/// filling white. First layer becomes active and default.
pub fn rna_mesh_vertex_color_new(mesh: &mut Mesh, name: &str, do_init: bool) -> String {
    let new_name = unique_layer_name(mesh, name);
    let len = mesh.corners_num();
    let mut data = vec![[255u8; 4]; len];
    if do_init {
        if let Some(active) = mesh.active_color.clone() {
            if let Some(Attribute { data: AttrData::ByteColor(v), .. }) =
                mesh.attribute(&active)
            {
                data = v.clone();
                data.resize(len, [255; 4]);
            }
        }
    }
    mesh.attributes.push(Attribute {
        name: new_name.clone(),
        domain: AttrDomain::Corner,
        data: AttrData::ByteColor(data),
    });
    if mesh.active_color.is_none() {
        mesh.active_color = Some(new_name.clone());
    }
    if mesh.default_color.is_none() {
        mesh.default_color = Some(new_name.clone());
    }
    new_name
}

pub fn rna_mesh_vertex_color_remove(mesh: &mut Mesh, layer: &str) -> Result<(), String> {
    let Some(pos) = mesh.attributes.iter().position(|a| a.name == layer) else {
        return Err(format!("Vertex color '{layer}' not found"));
    };
    mesh.attributes.remove(pos);
    Ok(())
}

/// `uv_layers.new(name, do_init)`: create a UV layer, copying the
/// active layer when `do_init` and one exists, else zero-filled.
/// First layer becomes active and default (render).
pub fn rna_mesh_uv_layers_new(mesh: &mut Mesh, name: &str, do_init: bool) -> String {
    let new_name = unique_layer_name(mesh, name);
    let len = mesh.corners_num();
    let mut data = vec![[0.0f32; 2]; len];
    if do_init {
        if let Some(active) = mesh.active_uv_map.clone() {
            if let Some(Attribute { data: AttrData::Float2(v), .. }) = mesh.attribute(&active) {
                data = v.clone();
                data.resize(len, [0.0; 2]);
            }
        }
    }
    mesh.attributes.push(Attribute {
        name: new_name.clone(),
        domain: AttrDomain::Corner,
        data: AttrData::Float2(data),
    });
    if mesh.active_uv_map.as_deref().unwrap_or("").is_empty() {
        mesh.active_uv_map = Some(new_name.clone());
    }
    if mesh.default_uv_map.as_deref().unwrap_or("").is_empty() {
        mesh.default_uv_map = Some(new_name.clone());
    }
    new_name
}

pub fn rna_mesh_uv_layers_remove(mesh: &mut Mesh, layer: &str) -> Result<(), String> {
    if !mesh.has_attribute(layer) {
        return Err(format!("UV map '{layer}' not found"));
    }
    mesh.attributes.retain(|a| a.name != layer);
    Ok(())
}

/// `vertices.add(count)`: append zero-position vertices.
pub fn mesh_vertices_add(mesh: &mut Mesh, count: i32) -> Result<(), String> {
    if count < 0 {
        return Err("Count must not be negative".to_string());
    }
    for _ in 0..count {
        mesh.positions.push([0.0; 3]);
        mesh.deform_verts.push(Vec::new());
    }
    mesh.resize_attributes();
    Ok(())
}

/// `edges.add(count)`: append degenerate (0, 0) edges.
pub fn mesh_edges_add(mesh: &mut Mesh, count: i32) -> Result<(), String> {
    if count < 0 {
        return Err("Count must not be negative".to_string());
    }
    for _ in 0..count {
        mesh.edges.push([0, 0]);
    }
    mesh.resize_attributes();
    Ok(())
}

/// `loops.add(count)`: append corners referencing vertex/edge 0.
pub fn mesh_loops_add(mesh: &mut Mesh, count: i32) -> Result<(), String> {
    if count < 0 {
        return Err("Count must not be negative".to_string());
    }
    for _ in 0..count {
        mesh.corner_verts.push(0);
        mesh.corner_edges.push(0);
    }
    mesh.resize_attributes();
    Ok(())
}

/// `polygons.add(count)`: append empty faces at the current corner
/// total (loop ranges are filled in by the caller afterwards).
pub fn mesh_polygons_add(mesh: &mut Mesh, count: i32) -> Result<(), String> {
    if count < 0 {
        return Err("Count must not be negative".to_string());
    }
    let total = *mesh.face_offsets.last().unwrap_or(&0);
    for _ in 0..count {
        mesh.face_offsets.push(total);
    }
    mesh.resize_attributes();
    Ok(())
}

// ---------------------------------------------------------------------------
// Materials library-override replacement: every slot holding the
// destination material is swapped to the source material, adjusting
// user counts; a change triggers the property update callback.
// ---------------------------------------------------------------------------

/// Replace every slot holding `dst` with `src`, decrementing the
/// destination material's user count and incrementing the source's
/// per replaced slot. Returns `(applied, update_would_fire)`; the
/// property update fires only when a slot changed and a Main exists.
/// Identical source/destination applies trivially with no change.
pub fn rna_mesh_materials_override_apply(
    slots: &mut [Option<String>],
    material_users: &mut [(String, i32)],
    dst: &str,
    src: &str,
    has_main: bool,
) -> (bool, bool) {
    if src == dst {
        return (true, false);
    }
    let mut modified = false;
    for slot in slots.iter_mut() {
        if slot.as_deref() == Some(dst) {
            for (name, users) in material_users.iter_mut() {
                if name == dst {
                    *users -= 1;
                }
                if name == src {
                    *users += 1;
                }
            }
            *slot = Some(src.to_string());
            modified = true;
        }
    }
    (true, modified && has_main)
}

// ---------------------------------------------------------------------------
// Registration metadata: struct/property/function surface defined in
// this file, in registration order, with the exact builder arguments
// (ranges, defaults, subtypes, callbacks, update functions). Extra
// builder flags that have no dedicated field (override handling,
// never-unlink, name property, id-self-check, no-depsgraph-update,
// self-as-RNA, use-self-id, required/never-null arguments) are listed
// in `flags`.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub array_dims: [usize; 2],
    pub sdna: &'static str,
    pub sdna_bit: i32,
    pub sdna_negative: bool,
    pub label: &'static str,
    pub description: &'static str,
    pub range: [f32; 2],
    pub soft_range: [f32; 2],
    pub step: f32,
    pub precision: i32,
    pub default_f32: f32,
    pub default_i32: i32,
    pub maxlength: usize,
    pub proportional: bool,
    pub editable: bool,
    pub animatable: bool,
    pub struct_type: &'static str,
    pub enum_items: &'static str,
    pub getter: &'static str,
    pub setter: &'static str,
    pub range_func: &'static str,
    pub editable_func: &'static str,
    pub dynamic_length_func: &'static str,
    pub collection_funcs: &'static str,
    pub update: &'static str,
    pub update_notifier: u32,
    pub flags: &'static str,
}

const fn prop(identifier: &'static str, kind: &'static str) -> PropDef {
    PropDef {
        identifier,
        kind,
        subtype: "",
        array_dims: [0, 0],
        sdna: "",
        sdna_bit: 0,
        sdna_negative: false,
        label: "",
        description: "",
        range: [f32::NEG_INFINITY, f32::INFINITY],
        soft_range: [f32::NAN, f32::NAN],
        step: 0.0,
        precision: 0,
        default_f32: 0.0,
        default_i32: 0,
        maxlength: 0,
        proportional: false,
        editable: true,
        animatable: true,
        struct_type: "",
        enum_items: "",
        getter: "",
        setter: "",
        range_func: "",
        editable_func: "",
        dynamic_length_func: "",
        collection_funcs: "",
        update: "",
        update_notifier: 0,
        flags: "",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub flags: &'static str,
    pub args: &'static [PropDef],
    pub return_prop: Option<PropDef>,
}

const fn func(identifier: &'static str, callback: &'static str) -> FunctionDef {
    FunctionDef {
        identifier,
        callback,
        description: "",
        use_reports: false,
        flags: "",
        args: &[],
        return_prop: None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub base: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub path_func: &'static str,
    pub props: &'static [PropDef],
    pub functions: &'static [FunctionDef],
}

const UPD_LEGACY: &str = "rna_Mesh_update_data_legacy_deg_tag_all";
const UPD_SELECT: &str = "rna_Mesh_update_select";
const UPD_DRAW: &str = "rna_Mesh_update_draw";
const ATTR_DATA_FUNCS: &str = "begin=rna_Attribute_data_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Attribute_data_length";

pub const VERTEX_GROUP_ELEMENT_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_UNSIGNED", sdna: "def_nr", editable: false, label: "Group Index", update: UPD_LEGACY, ..prop("group", "int") },
    PropDef { range: [0.0, 1.0], label: "Weight", description: "Vertex Weight", update: "rna_Mesh_update_data_edit_weight", ..prop("weight", "float") },
];

pub const MESH_VERTEX_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_TRANSLATION", array_dims: [3, 0], getter: "rna_MeshVertex_co_get", setter: "rna_MeshVertex_co_set", label: "Position", update: "rna_Mesh_update_positions_tag", ..prop("co", "float_array") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], editable: false, getter: "rna_MeshVertex_normal_get", label: "Normal", description: "Vertex Normal", ..prop("normal", "float_array") },
    PropDef { getter: "rna_MeshVertex_select_get", setter: "rna_MeshVertex_select_set", animatable: false, label: "Select", update: UPD_SELECT, ..prop("select", "bool") },
    PropDef { getter: "rna_MeshVertex_hide_get", setter: "rna_MeshVertex_hide_set", animatable: false, label: "Hide", update: UPD_SELECT, ..prop("hide", "bool") },
    PropDef { collection_funcs: "begin=rna_MeshVertex_groups_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get", struct_type: "VertexGroupElement", label: "Groups", description: "Weights for the vertex groups this vertex is member of", ..prop("groups", "collection") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshVertex_index_get", label: "Index", description: "Index of this vertex", ..prop("index", "int") },
    PropDef { subtype: "PROP_TRANSLATION", array_dims: [3, 0], label: "Undeformed Location", description: "For meshes with modifiers applied, the coordinate of the vertex with no deforming modifiers applied, as used for generated texture coordinates", getter: "rna_MeshVertex_undeformed_co_get", editable: false, ..prop("undeformed_co", "float_array") },
];

pub const MESH_EDGE_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_UNSIGNED", array_dims: [2, 0], sdna: "x", animatable: false, label: "Vertices", description: "Vertex indices", ..prop("vertices", "int_array") },
    PropDef { getter: "rna_MeshEdge_select_get", setter: "rna_MeshEdge_select_set", animatable: false, label: "Select", update: UPD_SELECT, ..prop("select", "bool") },
    PropDef { getter: "rna_MeshEdge_hide_get", setter: "rna_MeshEdge_hide_set", animatable: false, label: "Hide", update: UPD_SELECT, ..prop("hide", "bool") },
    PropDef { getter: "rna_MeshEdge_use_seam_get", setter: "rna_MeshEdge_use_seam_set", label: "Seam", description: "Seam edge for UV unwrapping", update: UPD_SELECT, ..prop("use_seam", "bool") },
    PropDef { getter: "rna_MeshEdge_use_edge_sharp_get", setter: "rna_MeshEdge_use_edge_sharp_set", label: "Sharp", description: "Sharp edge for shading", update: UPD_LEGACY, ..prop("use_edge_sharp", "bool") },
    PropDef { editable: false, getter: "rna_MeshEdge_is_loose_get", label: "Loose", description: "Edge is not connected to any faces", ..prop("is_loose", "bool") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshEdge_index_get", label: "Index", description: "Index of this edge", ..prop("index", "int") },
];

pub const MESH_LOOP_TRIANGLE_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_UNSIGNED", array_dims: [3, 0], getter: "rna_MeshLoopTriangle_verts_get", label: "Vertices", description: "Indices of triangle vertices", editable: false, ..prop("vertices", "int_array") },
    PropDef { subtype: "PROP_UNSIGNED", array_dims: [3, 0], sdna: "x", label: "Loops", description: "Indices of mesh loops that make up the triangle", editable: false, ..prop("loops", "int_array") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_MeshLoopTriangle_polygon_index_get", label: "Polygon", description: "Index of mesh face that the triangle is a part of", editable: false, ..prop("polygon_index", "int") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], range: [-1.0, 1.0], editable: false, getter: "rna_MeshLoopTriangle_normal_get", label: "Triangle Normal", description: "Local space unit length normal vector for this triangle", ..prop("normal", "float_array") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 3], range: [-1.0, 1.0], editable: false, getter: "rna_MeshLoopTriangle_split_normals_get", label: "Custom Normals", description: "Local space unit length custom normal vectors of the face corners of this triangle", ..prop("split_normals", "float_array") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshLoopTriangle_area_get", label: "Triangle Area", description: "Area of this triangle", ..prop("area", "float") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshLoopTriangle_index_get", label: "Index", description: "Index of this loop triangle", ..prop("index", "int") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshLoopTriangle_material_index_get", label: "Material Index", description: "Material slot index of this triangle", ..prop("material_index", "int") },
    PropDef { editable: false, getter: "rna_MeshLoopTriangle_use_smooth_get", label: "Smooth", ..prop("use_smooth", "bool") },
];

pub const MESH_LOOP_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_MeshLoop_vertex_index_get", setter: "rna_MeshLoop_vertex_index_set", animatable: false, label: "Vertex", description: "Vertex index", ..prop("vertex_index", "int") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_MeshLoop_edge_index_get", setter: "rna_MeshLoop_edge_index_set", animatable: false, label: "Edge", description: "Edge index", ..prop("edge_index", "int") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshLoop_index_get", label: "Index", description: "Index of this loop", ..prop("index", "int") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], editable: false, range: [-1.0, 1.0], getter: "rna_MeshLoop_normal_get", label: "Normal", description: "The normal direction of the face corner, taking into account sharp faces, sharp edges, and custom normal data", ..prop("normal", "float_array") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], range: [-1.0, 1.0], editable: false, getter: "rna_MeshLoop_tangent_get", label: "Tangent", description: "Local space unit length tangent vector of this vertex for this face (must be computed beforehand using calc_tangents)", ..prop("tangent", "float_array") },
    PropDef { range: [-1.0, 1.0], editable: false, getter: "rna_MeshLoop_bitangent_sign_get", label: "Bitangent Sign", description: "Sign of the bitangent vector of this vertex for this face (must be computed beforehand using calc_tangents, bitangent = bitangent_sign * cross(normal, tangent))", ..prop("bitangent_sign", "float") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], range: [-1.0, 1.0], editable: false, getter: "rna_MeshLoop_bitangent_get", label: "Bitangent", description: "Bitangent vector of this vertex for this face (must be computed beforehand using calc_tangents, use it only if really needed, slower access than bitangent_sign)", ..prop("bitangent", "float_array") },
];

pub const MESH_POLYGON_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_UNSIGNED", array_dims: [3, 0], dynamic_length_func: "rna_MeshPoly_vertices_get_length", getter: "rna_MeshPoly_vertices_get", setter: "rna_MeshPoly_vertices_set", animatable: false, label: "Vertices", description: "Vertex indices", ..prop("vertices", "int_array") },
    PropDef { subtype: "PROP_UNSIGNED", sdna: "i", animatable: false, label: "Loop Start", description: "Index of the first loop of this face", ..prop("loop_start", "int") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshPolygon_loop_total_get", label: "Loop Total", description: "Number of loops used by this face", ..prop("loop_total", "int") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_MeshPolygon_material_index_get", setter: "rna_MeshPolygon_material_index_set", label: "Material Index", description: "Material slot index of this face", update: UPD_LEGACY, ..prop("material_index", "int") },
    PropDef { getter: "rna_MeshPolygon_select_get", setter: "rna_MeshPolygon_select_set", animatable: false, label: "Select", update: UPD_SELECT, ..prop("select", "bool") },
    PropDef { getter: "rna_MeshPolygon_hide_get", setter: "rna_MeshPolygon_hide_set", animatable: false, label: "Hide", update: UPD_SELECT, ..prop("hide", "bool") },
    PropDef { getter: "rna_MeshPolygon_use_smooth_get", setter: "rna_MeshPolygon_use_smooth_set", label: "Smooth", update: UPD_LEGACY, ..prop("use_smooth", "bool") },
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], range: [-1.0, 1.0], editable: false, getter: "rna_MeshPolygon_normal_get", label: "Polygon Normal", description: "Local space unit length normal vector for this face", ..prop("normal", "float_array") },
    PropDef { subtype: "PROP_XYZ", array_dims: [3, 0], editable: false, getter: "rna_MeshPolygon_center_get", label: "Polygon Center", description: "Center of this face", ..prop("center", "float_array") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshPolygon_area_get", label: "Polygon Area", description: "Read only area of this face", ..prop("area", "float") },
    PropDef { subtype: "PROP_UNSIGNED", editable: false, getter: "rna_MeshPolygon_index_get", label: "Index", description: "Index of this face", ..prop("index", "int") },
];

pub const MESH_POLYGON_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { description: "Invert winding of this face (flip its normal)", flags: "use_self_id", ..func("flip", "rna_MeshPolygon_flip") },
];

pub const MESH_UV_LOOP_LAYER_PROPS: &[PropDef] = &[
    PropDef { struct_type: "MeshUVLoop", label: "MeshUVLoop (Deprecated)", description: "Deprecated, use 'uv', 'vertex_select', 'edge_select' or 'pin' properties instead", flags: "override_ignore", collection_funcs: "begin=rna_Attribute_data_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Attribute_data_length,lookup=rna_MeshUVLoopLayer_data_lookup_int", ..prop("data", "collection") },
    PropDef { flags: "name_property", getter: "rna_Attribute_name_get", setter: "rna_Attribute_name_set", maxlength: MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX, label: "Name", description: "Name of UV map", update: UPD_LEGACY, ..prop("name", "string") },
    PropDef { getter: "rna_MeshUVLoopLayer_active_get", setter: "rna_MeshUVLoopLayer_active_set", animatable: false, label: "Active", description: "Set the map as active for display and editing", update: UPD_LEGACY, ..prop("active", "bool") },
    PropDef { getter: "rna_MeshUVLoopLayer_active_render_get", setter: "rna_MeshUVLoopLayer_active_render_set", animatable: false, label: "Active Render", description: "Set the UV map as active for rendering", update: UPD_LEGACY, ..prop("active_render", "bool") },
    PropDef { getter: "rna_MeshUVLoopLayer_clone_get", setter: "rna_MeshUVLoopLayer_clone_set", animatable: false, label: "Active Clone", description: "Set the map as active for cloning", update: UPD_LEGACY, ..prop("active_clone", "bool") },
    PropDef { struct_type: "Float2AttributeValue", label: "UV", description: "UV coordinates on face corners", flags: "override_ignore", collection_funcs: "begin=rna_Attribute_data_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Attribute_data_length,lookup=rna_Attribute_data_lookup_int", ..prop("uv", "collection") },
    PropDef { struct_type: "BoolAttributeValue", animatable: false, label: "UV Pin", description: "UV pinned state in the UV editor", flags: "override_ignore", collection_funcs: "begin=rna_MeshUVLoopLayer_pin_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_MeshUVLoopLayer_pin_length,lookup=rna_Attribute_data_lookup_int", ..prop("pin", "collection") },
];

pub const MESH_UV_LOOP_LAYER_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef {
        flags: "self_as_rna",
        return_prop: Some(PropDef { struct_type: "BoolAttribute", description: "The boolean attribute", flags: "rna_pointer,function_return", ..prop("layer", "pointer") }),
        ..func("pin_ensure", "rna_MeshUVLoopLayer_pin_ensure")
    },
];

pub const MESH_UV_LOOP_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_XYZ", array_dims: [2, 0], getter: "rna_MeshUVLoop_uv_get", setter: "rna_MeshUVLoop_uv_set", update: UPD_LEGACY, ..prop("uv", "float_array") },
    PropDef { getter: "rna_MeshUVLoop_pin_uv_get", setter: "rna_MeshUVLoop_pin_uv_set", animatable: false, label: "UV Pinned", ..prop("pin_uv", "bool") },
];

pub const MESH_LOOP_COLOR_LAYER_PROPS: &[PropDef] = &[
    PropDef { flags: "name_property", getter: "rna_Attribute_name_get", setter: "rna_Attribute_name_set", maxlength: MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX, label: "Name", description: "Name of Vertex color layer", update: UPD_LEGACY, ..prop("name", "string") },
    PropDef { getter: "rna_mesh_color_active_get", setter: "rna_mesh_color_active_set", animatable: false, label: "Active", description: "Sets the layer as active for display and editing", update: UPD_LEGACY, ..prop("active", "bool") },
    PropDef { getter: "rna_mesh_color_active_render_get", setter: "rna_mesh_color_active_render_set", animatable: false, label: "Active Render", description: "Sets the layer as active for rendering", update: UPD_LEGACY, ..prop("active_render", "bool") },
    PropDef { struct_type: "MeshLoopColor", label: "Data", flags: "override_ignore", collection_funcs: ATTR_DATA_FUNCS, ..prop("data", "collection") },
];

pub const MESH_LOOP_COLOR_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_COLOR", array_dims: [4, 0], range: [0.0, 1.0], getter: "rna_MeshLoopColor_color_get", setter: "rna_MeshLoopColor_color_set", label: "Color", description: "Color in sRGB color space", update: UPD_LEGACY, ..prop("color", "float_array") },
];

/// Texture-space + materials properties shared via
/// `rna_def_texmat_common` (also used by other data-blocks); the
/// editable callback name is the parameter of that helper.
pub const TEXMAT_COMMON_PROPS: &[PropDef] = &[
    PropDef { sdna: "texspace_flag", sdna_bit: ME_TEXSPACE_FLAG_AUTO as i32, label: "Auto Texture Space", description: "Adjust active object's texture space automatically when transforming object", ..prop("auto_texspace", "bool") },
    PropDef { subtype: "PROP_TRANSLATION", array_dims: [3, 0], sdna: "texspace_location", label: "Texture Space Location", description: "Texture space location", getter: "rna_Mesh_texspace_location_get", editable_func: "texspace_editable_param", update: UPD_LEGACY, ..prop("texspace_location", "float_array") },
    PropDef { subtype: "PROP_XYZ", array_dims: [3, 0], sdna: "texspace_size", proportional: true, label: "Texture Space Size", description: "Texture space size", getter: "rna_Mesh_texspace_size_get", editable_func: "texspace_editable_param", update: UPD_LEGACY, ..prop("texspace_size", "float_array") },
    PropDef { sdna: "mat/totcol", struct_type: "Material", label: "Materials", flags: "srna=IDMaterials,overridable_library,override_apply=rna_Mesh_materials_override_apply,assign_int=rna_IDMaterials_assign_int", ..prop("materials", "collection") },
];

const fn count_arg(description: &'static str) -> PropDef {
    let mut def = prop("count", "int");
    def.label = "Count";
    def.description = description;
    def.range = [0.0, i32::MAX as f32];
    def.flags = "required";
    def
}

const VERT_COUNT_ARG: &[PropDef] = &[count_arg("Number of vertices to add")];
const EDGE_COUNT_ARG: &[PropDef] = &[count_arg("Number of edges to add")];
const LOOP_COUNT_ARG: &[PropDef] = &[count_arg("Number of loops to add")];
const FACE_COUNT_ARG: &[PropDef] = &[count_arg("Number of polygons to add")];

pub const MESH_VERTICES_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { use_reports: true, args: VERT_COUNT_ARG, ..func("add", "ED_mesh_verts_add") },
];
pub const MESH_EDGES_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { use_reports: true, args: EDGE_COUNT_ARG, ..func("add", "ED_mesh_edges_add") },
];
pub const MESH_LOOPS_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { use_reports: true, args: LOOP_COUNT_ARG, ..func("add", "ED_mesh_loops_add") },
];
pub const MESH_POLYGONS_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { use_reports: true, args: FACE_COUNT_ARG, ..func("add", "ED_mesh_faces_add") },
];

pub const MESH_POLYGONS_PROPS: &[PropDef] = &[
    PropDef { sdna: "act_face", animatable: false, label: "Active Polygon", description: "The active face for this mesh", ..prop("active", "int") },
];

pub const MESH_NORMAL_VALUE_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_DIRECTION", array_dims: [3, 0], label: "Vector", description: "3D vector", sdna: "x", editable: false, ..prop("vector", "float_array") },
];

const LOOP_COLOR_NEW_ARGS: &[PropDef] = &[
    PropDef { description: "Vertex color name", flags: "default=\"Col\"", ..prop("name", "string") },
    PropDef { description: "Whether new layer's data should be initialized by copying current active one", default_i32: 1, ..prop("do_init", "bool") },
];
const LOOP_COLOR_REMOVE_ARGS: &[PropDef] = &[
    PropDef { struct_type: "MeshLoopColorLayer", description: "The layer to remove", flags: "never_null,required,rna_pointer_ref", ..prop("layer", "pointer") },
];

pub const LOOP_COLORS_PROPS: &[PropDef] = &[
    PropDef { struct_type: "MeshLoopColorLayer", getter: "rna_Mesh_vertex_color_active_get", setter: "rna_Mesh_vertex_color_active_set", flags: "editable,never_unlink", label: "Active Vertex Color Layer", description: "Active vertex color layer", update: "rna_Mesh_update_data_edit_active_color", ..prop("active", "pointer") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_vertex_color_active_index_get", setter: "rna_Mesh_vertex_color_active_index_set", range_func: "rna_Mesh_vertex_color_index_range", animatable: false, label: "Active Vertex Color Index", description: "Active vertex color index", update: "rna_Mesh_update_data_edit_active_color", ..prop("active_index", "int") },
];

pub const LOOP_COLORS_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef {
        description: "Add a vertex color layer to Mesh",
        use_reports: true,
        args: LOOP_COLOR_NEW_ARGS,
        return_prop: Some(PropDef { struct_type: "MeshLoopColorLayer", description: "The newly created layer", flags: "never_null,rna_pointer,function_return", ..prop("layer", "pointer") }),
        ..func("new", "rna_Mesh_vertex_color_new")
    },
    FunctionDef {
        description: "Remove a vertex color layer",
        use_reports: true,
        args: LOOP_COLOR_REMOVE_ARGS,
        ..func("remove", "rna_Mesh_vertex_color_remove")
    },
];

const UV_LAYER_NEW_ARGS: &[PropDef] = &[
    PropDef { description: "UV map name", flags: "default=\"UVMap\"", ..prop("name", "string") },
    PropDef { description: "Whether new layer's data should be initialized by copying current active one, or if none is active, with a default UVmap", default_i32: 1, ..prop("do_init", "bool") },
];
const UV_LAYER_REMOVE_ARGS: &[PropDef] = &[
    PropDef { struct_type: "MeshUVLoopLayer", description: "The layer to remove", flags: "never_null,required,rna_pointer", ..prop("layer", "pointer") },
];

pub const UV_LOOP_LAYERS_PROPS: &[PropDef] = &[
    PropDef { struct_type: "MeshUVLoopLayer", getter: "rna_Mesh_uv_layer_active_get", setter: "rna_Mesh_uv_layer_active_set", animatable: false, flags: "editable,never_unlink", label: "Active UV Map Layer", description: "Active UV Map layer", update: UPD_LEGACY, ..prop("active", "pointer") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_uv_layer_active_index_get", setter: "rna_Mesh_uv_layer_active_index_set", range_func: "rna_Mesh_uv_layer_index_range", animatable: false, label: "Active UV Map Index", description: "Active UV map index", update: UPD_LEGACY, ..prop("active_index", "int") },
    PropDef { struct_type: "MeshUVLoopLayer", getter: "rna_Mesh_uv_layer_default_get", setter: "rna_Mesh_uv_layer_default_set", animatable: false, flags: "editable,never_unlink", label: "Active Render UV Map Layer", description: "Active Render UV Map layer", update: UPD_LEGACY, ..prop("active_render", "pointer") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_uv_layer_default_index_get", setter: "rna_Mesh_uv_layer_default_index_set", range_func: "rna_Mesh_uv_layer_index_range", animatable: false, label: "Active Render UV Map Index", description: "Active Render UV map index", update: UPD_LEGACY, ..prop("active_render_index", "int") },
];

pub const UV_LOOP_LAYERS_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef {
        description: "Add a UV map layer to Mesh",
        use_reports: true,
        args: UV_LAYER_NEW_ARGS,
        return_prop: Some(PropDef { struct_type: "MeshUVLoopLayer", description: "The newly created layer", flags: "rna_pointer,function_return", ..prop("layer", "pointer") }),
        ..func("new", "rna_Mesh_uv_layers_new")
    },
    FunctionDef {
        description: "Remove a UV map layer",
        use_reports: true,
        args: UV_LAYER_REMOVE_ARGS,
        ..func("remove", "rna_Mesh_uv_layers_remove")
    },
];

pub const MESH_SKIN_VERTEX_LAYER_PROPS: &[PropDef] = &[
    PropDef { flags: "name_property", getter: "rna_Attribute_name_get", setter: "rna_Attribute_name_set", maxlength: MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX, label: "Name", description: "Name of skin layer", update: UPD_LEGACY, ..prop("name", "string") },
    PropDef { struct_type: "MeshSkinVertex", label: "Data", flags: "override_ignore", collection_funcs: "begin=rna_Attribute_data_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Attribute_data_length,lookup=rna_MeshSkinVertexLayer_data_lookup_int", ..prop("data", "collection") },
];

pub const MESH_SKIN_VERTEX_PROPS: &[PropDef] = &[
    PropDef { subtype: "PROP_UNSIGNED", array_dims: [2, 0], getter: "rna_MeshSkinVertex_radius_get", setter: "rna_MeshSkinVertex_radius_set", soft_range: [0.001, 100.0], step: 1.0, label: "Radius", description: "Radius of the skin", update: UPD_LEGACY, ..prop("radius", "float_array") },
    PropDef { getter: "rna_MeshSkinVertex_use_root_get", setter: "rna_MeshSkinVertex_use_root_set", label: "Root", description: "Vertex is a root for rotation calculations and armature generation, setting this flag does not clear other roots in the same mesh island", update: UPD_LEGACY, ..prop("use_root", "bool") },
    PropDef { getter: "rna_MeshSkinVertex_use_loose_get", setter: "rna_MeshSkinVertex_use_loose_set", label: "Loose", description: "If vertex has multiple adjacent edges, it is hulled to them directly", update: UPD_LEGACY, ..prop("use_loose", "bool") },
];

pub const READ_ONLY_INTEGER_PROPS: &[PropDef] = &[
    PropDef { label: "Value", sdna: "i", editable: false, ..prop("value", "int") },
];

/// Properties of the `Mesh` struct itself, in registration order.
/// The struct additionally gains attribute properties
/// (`rna_def_attributes_common`), animation-data properties
/// (`rna_def_animdata_common`), the texmat-common properties in
/// [`TEXMAT_COMMON_PROPS`] (registered with the
/// `rna_Mesh_texspace_editable` editable callback) and the API
/// functions from `RNA_api_mesh`, all defined in other files.
pub const MESH_PROPS: &[PropDef] = &[
    PropDef { collection_funcs: "begin=rna_Mesh_vertices_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_vertices_length,lookup=rna_Mesh_vertices_lookup_int", struct_type: "MeshVertex", flags: "srna=MeshVertices,override_ignore", label: "Vertices", description: "Vertices of the mesh", ..prop("vertices", "collection") },
    PropDef { collection_funcs: "begin=rna_Mesh_edges_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_edges_length,lookup=rna_Mesh_edges_lookup_int", struct_type: "MeshEdge", flags: "srna=MeshEdges,override_ignore", label: "Edges", description: "Edges of the mesh", ..prop("edges", "collection") },
    PropDef { collection_funcs: "begin=rna_Mesh_loops_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_loops_length,lookup=rna_Mesh_loops_lookup_int", struct_type: "MeshLoop", flags: "srna=MeshLoops,override_ignore", label: "Loops", description: "Loops of the mesh (face corners)", ..prop("loops", "collection") },
    PropDef { collection_funcs: "begin=rna_Mesh_polygons_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_polygons_length,lookup=rna_Mesh_polygons_lookup_int", struct_type: "MeshPolygon", flags: "srna=MeshPolygons,override_ignore", label: "Polygons", description: "Polygons of the mesh", ..prop("polygons", "collection") },
    PropDef { enum_items: "normal_domain_items", label: "Normal Domain", description: "The attribute domain that gives enough information to represent the mesh's normals", editable: false, getter: "rna_Mesh_normals_domain_get", ..prop("normals_domain", "enum") },
    PropDef { struct_type: "MeshNormalValue", flags: "override_ignore", label: "Vertex Normals", description: "The normal direction of each vertex, defined as the average of the surrounding face normals", collection_funcs: "begin=rna_Mesh_vertex_normals_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_vertex_normals_length,lookup=rna_Mesh_vertex_normals_lookup_int", ..prop("vertex_normals", "collection") },
    PropDef { struct_type: "MeshNormalValue", flags: "override_ignore", label: "Polygon Normals", description: "The normal direction of each face, defined by the winding order and position of its vertices", collection_funcs: "begin=rna_Mesh_poly_normals_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_poly_normals_length,lookup=rna_Mesh_poly_normals_lookup_int", ..prop("polygon_normals", "collection") },
    PropDef { struct_type: "MeshNormalValue", flags: "override_ignore", label: "Corner Normals", description: "The \"split\" normal direction of each face corner, influenced by vertex normals, sharp faces, sharp edges, and custom normals. May be empty.", collection_funcs: "begin=rna_Mesh_corner_normals_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_corner_normals_length,lookup=rna_Mesh_corner_normals_lookup_int", ..prop("corner_normals", "collection") },
    PropDef { collection_funcs: "begin=rna_Mesh_loop_triangles_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_loop_triangles_length,lookup=rna_Mesh_loop_triangles_lookup_int", struct_type: "MeshLoopTriangle", flags: "srna=MeshLoopTriangles,override_ignore", label: "Loop Triangles", description: "Tessellation of mesh polygons into triangles", ..prop("loop_triangles", "collection") },
    PropDef { collection_funcs: "begin=rna_Mesh_loop_triangle_polygons_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_iterator_array_get,length=rna_Mesh_loop_triangles_length,lookup=rna_Mesh_loop_triangle_polygons_lookup_int", struct_type: "ReadOnlyInteger", flags: "override_ignore", editable: false, label: "Triangle Faces", description: "The face index for each loop triangle", ..prop("loop_triangle_polygons", "collection") },
    PropDef { sdna: "texcomesh", struct_type: "Mesh", flags: "editable,id_self_check,overridable_library", label: "Texture Mesh", description: "Use another mesh for texture indices (vertex indices must be aligned)", ..prop("texture_mesh", "pointer") },
    PropDef { collection_funcs: "begin=rna_Mesh_uv_layers_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_Mesh_uv_layers_iterator_get,length=rna_Mesh_uv_layers_length", struct_type: "MeshUVLoopLayer", flags: "srna=UVLoopLayers,override_ignore", label: "UV Loop Layers", description: "All UV loop layers", ..prop("uv_layers", "collection") },
    PropDef { struct_type: "MeshUVLoopLayer", getter: "rna_Mesh_uv_layer_clone_get", setter: "rna_Mesh_uv_layer_clone_set", flags: "editable,override_ignore", label: "Clone UV Loop Layer", description: "UV loop layer to be used as cloning source", ..prop("uv_layer_clone", "pointer") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_uv_layer_clone_index_get", setter: "rna_Mesh_uv_layer_clone_index_set", range_func: "rna_Mesh_uv_layer_index_range", animatable: false, label: "Clone UV Loop Layer Index", description: "Clone UV loop layer index", ..prop("uv_layer_clone_index", "int") },
    PropDef { struct_type: "MeshUVLoopLayer", getter: "rna_Mesh_uv_layer_stencil_get", setter: "rna_Mesh_uv_layer_stencil_set", flags: "editable,override_ignore", label: "Mask UV Loop Layer", description: "UV loop layer to mask the painted area", ..prop("uv_layer_stencil", "pointer") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_uv_layer_stencil_index_get", setter: "rna_Mesh_uv_layer_stencil_index_set", range_func: "rna_Mesh_uv_layer_index_range", animatable: false, label: "Mask UV Loop Layer Index", description: "Mask UV loop layer index", update: UPD_LEGACY, ..prop("uv_layer_stencil_index", "int") },
    PropDef { collection_funcs: "begin=rna_Mesh_vertex_colors_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_Mesh_vertex_colors_iterator_get,length=rna_Mesh_vertex_colors_length", struct_type: "MeshLoopColorLayer", flags: "srna=LoopColors,override_ignore", label: "Vertex Colors", description: "Legacy vertex color layers. Deprecated, use color attributes instead.", ..prop("vertex_colors", "collection") },
    PropDef { collection_funcs: "begin=rna_Mesh_skin_vertices_begin,next=rna_iterator_array_next,end=rna_iterator_array_end,get=rna_Mesh_skin_vertices_iterator_get,length=rna_Mesh_skin_vertices_length", struct_type: "MeshSkinVertexLayer", flags: "override_ignore", label: "Skin Vertices", description: "All skin vertices", ..prop("skin_vertices", "collection") },
    // Remesh settings: draw update only, no depsgraph update.
    PropDef { subtype: "PROP_DISTANCE", sdna: "remesh_voxel_size", range: [0.0, f32::MAX], soft_range: [0.0001, f32::MAX], step: 0.01, precision: 4, label: "Voxel Size", description: "Size of the voxel in object space used for volume evaluation. Lower values preserve finer details.", update: UPD_DRAW, animatable: false, flags: "no_deg_update", ..prop("remesh_voxel_size", "float") },
    PropDef { sdna: "remesh_voxel_adaptivity", range: [0.0, 1.0], step: 0.01, precision: 4, label: "Adaptivity", description: "Reduces the final face count by simplifying geometry where detail is not needed, generating triangles. A value greater than 0 disables Fix Poles.", update: UPD_DRAW, animatable: false, flags: "no_deg_update", ..prop("remesh_voxel_adaptivity", "float") },
    PropDef { sdna: "flag", sdna_bit: ME_REMESH_FIX_POLES, label: "Fix Poles", description: "Produces fewer poles and a better topology flow", update: UPD_DRAW, animatable: false, flags: "no_deg_update", ..prop("use_remesh_fix_poles", "bool") },
    PropDef { sdna: "flag", sdna_bit: ME_REMESH_REPROJECT_VOLUME, default_i32: 1, label: "Preserve Volume", description: "Projects the mesh to preserve the volume and details of the original mesh", update: UPD_DRAW, animatable: false, flags: "no_deg_update", ..prop("use_remesh_preserve_volume", "bool") },
    PropDef { sdna: "flag", sdna_bit: ME_REMESH_REPROJECT_ATTRIBUTES, default_i32: 1, label: "Preserve Attributes", description: "Transfer all attributes to the new mesh", update: UPD_DRAW, animatable: false, flags: "no_deg_update", ..prop("use_remesh_preserve_attributes", "bool") },
    PropDef { sdna: "remesh_mode", enum_items: "rna_enum_mesh_remesh_mode_items", label: "Remesh Mode", update: UPD_DRAW, animatable: false, flags: "no_deg_update", ..prop("remesh_mode", "enum") },
    // Symmetry.
    PropDef { sdna: "symmetry", sdna_bit: ME_SYMMETRY_X as i32, animatable: false, label: "X", description: "Enable symmetry in the X axis", update: UPD_DRAW, ..prop("use_mirror_x", "bool") },
    PropDef { sdna: "symmetry", sdna_bit: ME_SYMMETRY_Y as i32, animatable: false, label: "Y", description: "Enable symmetry in the Y axis", update: UPD_DRAW, ..prop("use_mirror_y", "bool") },
    PropDef { sdna: "symmetry", sdna_bit: ME_SYMMETRY_Z as i32, animatable: false, label: "Z", description: "Enable symmetry in the Z axis", update: UPD_DRAW, ..prop("use_mirror_z", "bool") },
    PropDef { sdna: "editflag", sdna_bit: ME_EDIT_MIRROR_VERTEX_GROUPS as i32, animatable: false, label: "Mirror Vertex Groups", description: "Mirror the left/right vertex groups when painting. The symmetry axis is determined by the symmetry settings.", update: UPD_DRAW, ..prop("use_mirror_vertex_groups", "bool") },
    PropDef { sdna: "symmetry", sdna_bit: ME_SYMMETRY_RADIAL as i32, animatable: false, label: "Radial Symmetry", description: "Mirror brush strokes radially around a central axis.", update: UPD_DRAW, ..prop("use_radial_symmetry", "bool") },
    PropDef { subtype: "PROP_XYZ", array_dims: [3, 0], sdna: "radial_symmetry", animatable: false, default_i32: 1, range: [1.0, 64.0], soft_range: [1.0, 32.0], label: "Radial Symmetry Count", description: "Number of mirrored regions around a central axis", ..prop("radial_symmetry", "int_array") },
    PropDef { editable: false, label: "Has Custom Normals", description: "True if there is custom normal data for this mesh", getter: "rna_Mesh_has_custom_normals_get", flags: "sdna_verify_disabled", ..prop("has_custom_normals", "bool") },
    PropDef { sdna: "texcomesh", struct_type: "Mesh", flags: "editable,overridable_library", label: "Texture Space Mesh", description: "Derive texture coordinates from another mesh", ..prop("texco_mesh", "pointer") },
    PropDef { sdna: "key", struct_type: "Key", flags: "overridable_library,no_ownership=false", label: "Shape Keys", ..prop("shape_keys", "pointer") },
    PropDef { sdna: "texspace_flag", sdna_bit: ME_TEXSPACE_FLAG_AUTO as i32, label: "Auto Texture Space", description: "Adjust active object's texture space automatically when transforming object", update: "rna_Mesh_update_geom_and_params", ..prop("use_auto_texspace", "bool") },
    // Edit-flag paint modes; updates also notify the 3D viewport space.
    PropDef { sdna: "editflag", sdna_bit: ME_EDIT_MIRROR_TOPO as i32, animatable: false, label: "Topology Mirror", description: "Use topology based mirroring (for when both sides of mesh have matching, unique topology)", ..prop("use_mirror_topology", "bool") },
    PropDef { sdna: "editflag", sdna_bit: (ME_EDIT_PAINT_FACE_SEL | ME_EDIT_PAINT_VERT_SEL) as i32, sdna_negative: true, animatable: false, label: "Bone Selection", description: "Bone selection during painting", update: "rna_Mesh_update_bone_selection_mode", update_notifier: NC_SPACE | ND_SPACE_VIEW3D, flags: "icon=ICON_BONE_DATA", ..prop("use_paint_bone_selection", "bool") },
    PropDef { sdna: "editflag", sdna_bit: ME_EDIT_PAINT_FACE_SEL as i32, animatable: false, label: "Paint Mask", description: "Face selection masking for painting", update: "rna_Mesh_update_facemask", update_notifier: NC_SPACE | ND_SPACE_VIEW3D, flags: "icon=ICON_FACESEL", ..prop("use_paint_mask", "bool") },
    PropDef { sdna: "editflag", sdna_bit: ME_EDIT_PAINT_VERT_SEL as i32, animatable: false, label: "Vertex Selection", description: "Vertex selection masking for painting", update: "rna_Mesh_update_vertmask", update_notifier: NC_SPACE | ND_SPACE_VIEW3D, flags: "icon=ICON_VERTEXSEL", ..prop("use_paint_mask_vertex", "bool") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_tot_vert_get", label: "Selected Vertex Total", description: "Selected vertex count in editmode", editable: false, ..prop("total_vert_sel", "int") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_tot_edge_get", label: "Selected Edge Total", description: "Selected edge count in editmode", editable: false, ..prop("total_edge_sel", "int") },
    PropDef { subtype: "PROP_UNSIGNED", getter: "rna_Mesh_tot_face_get", label: "Selected Face Total", description: "Selected face count in editmode", editable: false, ..prop("total_face_sel", "int") },
    PropDef { getter: "rna_Mesh_is_editmode_get", editable: false, label: "Is Editmode", description: "True when used in editmode", ..prop("is_editmode", "bool") },
];

const fn struct_def(
    identifier: &'static str,
    sdna: &'static str,
    label: &'static str,
    description: &'static str,
    props: &'static [PropDef],
) -> StructDef {
    StructDef {
        identifier,
        base: "",
        sdna,
        label,
        description,
        icon: "",
        path_func: "",
        props,
        functions: &[],
    }
}

/// All structs whose definitions live in this file. `RNA_def_mesh`
/// registers Mesh, MeshVertex, VertexGroupElement, MeshEdge,
/// MeshLoopTriangle, MeshLoop, MeshPolygon, the UV layer structs and
/// the color layer structs; the collection/layer helper structs are
/// registered from within `rna_def_mesh` as their collections are
/// defined.
pub const RNA_DEF_MESH_STRUCTS: &[StructDef] = &[
    StructDef { base: "ID", icon: "ICON_MESH_DATA", ..struct_def("Mesh", "", "Mesh", "Mesh data-block defining geometric surfaces", MESH_PROPS) },
    StructDef { icon: "ICON_VERTEXSEL", path_func: "rna_MeshVertex_path", ..struct_def("MeshVertex", "", "Mesh Vertex", "Vertex in a Mesh data-block", MESH_VERTEX_PROPS) },
    StructDef { icon: "ICON_GROUP_VERTEX", path_func: "rna_VertexGroupElement_path", ..struct_def("VertexGroupElement", "MDeformWeight", "Vertex Group Element", "Weight value of a vertex in a vertex group", VERTEX_GROUP_ELEMENT_PROPS) },
    StructDef { icon: "ICON_EDGESEL", path_func: "rna_MeshEdge_path", ..struct_def("MeshEdge", "vec2i", "Mesh Edge", "Edge in a Mesh data-block", MESH_EDGE_PROPS) },
    StructDef { icon: "ICON_FACESEL", path_func: "rna_MeshLoopTriangle_path", ..struct_def("MeshLoopTriangle", "vec3i", "Mesh Loop Triangle", "Tessellated triangle in a Mesh data-block", MESH_LOOP_TRIANGLE_PROPS) },
    StructDef { icon: "ICON_EDGESEL", path_func: "rna_MeshLoop_path", ..struct_def("MeshLoop", "", "Mesh Loop", "Loop in a Mesh data-block", MESH_LOOP_PROPS) },
    StructDef { icon: "ICON_FACESEL", path_func: "rna_MeshPolygon_path", functions: MESH_POLYGON_FUNCTIONS, ..struct_def("MeshPolygon", "MIntProperty", "Mesh Polygon", "Polygon in a Mesh data-block", MESH_POLYGON_PROPS) },
    StructDef { path_func: "rna_MeshUVLoopLayer_path", functions: MESH_UV_LOOP_LAYER_FUNCTIONS, ..struct_def("MeshUVLoopLayer", "", "", "", MESH_UV_LOOP_LAYER_PROPS) },
    StructDef { path_func: "rna_MeshUVLoop_path", ..struct_def("MeshUVLoop", "", "Mesh UV Layer", "(Deprecated) Layer of UV coordinates in a Mesh data-block", MESH_UV_LOOP_PROPS) },
    StructDef { icon: "ICON_GROUP_VCOL", path_func: "rna_MeshLoopColorLayer_path", ..struct_def("MeshLoopColorLayer", "", "Mesh Vertex Color Layer", "Layer of vertex colors in a Mesh data-block", MESH_LOOP_COLOR_LAYER_PROPS) },
    StructDef { path_func: "rna_MeshColor_path", ..struct_def("MeshLoopColor", "MLoopCol", "Mesh Vertex Color", "Vertex loop colors in a Mesh", MESH_LOOP_COLOR_PROPS) },
    StructDef { functions: MESH_VERTICES_FUNCTIONS, ..struct_def("MeshVertices", "Mesh", "Mesh Vertices", "Collection of mesh vertices", &[]) },
    StructDef { functions: MESH_EDGES_FUNCTIONS, ..struct_def("MeshEdges", "Mesh", "Mesh Edges", "Collection of mesh edges", &[]) },
    struct_def("MeshLoopTriangles", "Mesh", "Mesh Loop Triangles", "Tessellation of mesh polygons into triangles", &[]),
    StructDef { functions: MESH_LOOPS_FUNCTIONS, ..struct_def("MeshLoops", "Mesh", "Mesh Loops", "Collection of mesh loops", &[]) },
    StructDef { functions: MESH_POLYGONS_FUNCTIONS, ..struct_def("MeshPolygons", "Mesh", "Mesh Polygons", "Collection of mesh polygons", MESH_POLYGONS_PROPS) },
    struct_def("MeshNormalValue", "vec3f", "Mesh Normal Vector", "Vector in a mesh normal array", MESH_NORMAL_VALUE_PROPS),
    StructDef { functions: LOOP_COLORS_FUNCTIONS, ..struct_def("LoopColors", "Mesh", "Loop Colors", "Collection of vertex colors", LOOP_COLORS_PROPS) },
    StructDef { functions: UV_LOOP_LAYERS_FUNCTIONS, ..struct_def("UVLoopLayers", "Mesh", "UV Map Layers", "Collection of UV map layers", UV_LOOP_LAYERS_PROPS) },
    StructDef { path_func: "rna_MeshSkinVertexLayer_path", ..struct_def("MeshSkinVertexLayer", "", "Mesh Skin Vertex Layer", "Per-vertex skin data for use with the Skin modifier", MESH_SKIN_VERTEX_LAYER_PROPS) },
    StructDef { path_func: "rna_MeshSkinVertex_path", ..struct_def("MeshSkinVertex", "", "Skin Vertex", "Per-vertex skin data for use with the Skin modifier", MESH_SKIN_VERTEX_PROPS) },
    struct_def("ReadOnlyInteger", "MIntProperty", "Read-only Integer", "", READ_ONLY_INTEGER_PROPS),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Unit quad in the XY plane, one face, two tessellation triangles.
    fn quad_mesh() -> Mesh {
        let mut mesh = Mesh::new("Quad", 1);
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
        mesh.corner_tris = vec![[0, 1, 2], [0, 2, 3]];
        mesh.corner_tri_faces = vec![0, 0];
        mesh.loose_edges = vec![false; 4];
        mesh.deform_verts = vec![vec![(0, 0.5)], Vec::new(), Vec::new(), Vec::new()];
        mesh
    }

    #[test]
    fn enum_tables_have_exact_values() {
        assert_eq!(enum_identifier(MESH_DELIMIT_MODE_ITEMS, 16), Some("UV"));
        assert_eq!(enum_identifier(MESH_WALK_DELIMIT_EDGE_LOOP_ITEMS, 16), Some("SEAM"));
        assert_eq!(enum_identifier(MESH_WALK_DELIMIT_EDGE_RING_ITEMS, 64), Some("MATERIAL"));
        assert_eq!(enum_identifier(MESH_WALK_DELIMIT_FACE_LOOP_ITEMS, 32), Some("SHARP"));
        assert_eq!(enum_identifier(MESH_REMESH_MODE_ITEMS, 1), Some("QUAD"));
        // Normal domain: POINT is listed first but FACE is value 0.
        assert_eq!(NORMAL_DOMAIN_ITEMS[0].value, 1);
        assert_eq!(enum_identifier(NORMAL_DOMAIN_ITEMS, 0), Some("FACE"));
    }

    #[test]
    fn update_callbacks_respect_user_count() {
        let mut mesh = quad_mesh();
        mesh.users = 0;
        rna_mesh_update_data_legacy_deg_tag_all(&mut mesh);
        rna_mesh_update_select(&mut mesh);
        rna_mesh_update_draw(&mut mesh);
        assert!(mesh.deg_tags.is_empty());
        assert!(mesh.notifiers.is_empty());
        mesh.users = 1;
        rna_mesh_update_geom_and_params(&mut mesh);
        assert_eq!(mesh.deg_tags, vec![ID_RECALC_GEOMETRY | ID_RECALC_PARAMETERS]);
        rna_mesh_update_select(&mut mesh);
        assert_eq!(mesh.notifiers.last(), Some(&(NC_GEOM | ND_SELECT)));
        rna_mesh_update_data_edit_weight(&mut mesh);
        assert!(mesh.batch_cache_dirty);
        assert_eq!(mesh.deg_tags.last(), Some(&0));
    }

    #[test]
    fn paint_mask_modes_are_mutually_exclusive() {
        let mut mesh = quad_mesh();
        mesh.editflag = ME_EDIT_PAINT_VERT_SEL | ME_EDIT_PAINT_FACE_SEL;
        rna_mesh_update_vertmask(&mut mesh);
        assert_eq!(mesh.editflag & ME_EDIT_PAINT_FACE_SEL, 0);
        assert_ne!(mesh.editflag & ME_EDIT_PAINT_VERT_SEL, 0);
        mesh.editflag = ME_EDIT_PAINT_VERT_SEL | ME_EDIT_PAINT_FACE_SEL;
        rna_mesh_update_facemask(&mut mesh);
        assert_eq!(mesh.editflag & ME_EDIT_PAINT_VERT_SEL, 0);
        mesh.editflag = ME_EDIT_PAINT_VERT_SEL | ME_EDIT_PAINT_FACE_SEL;
        rna_mesh_update_bone_selection_mode(&mut mesh);
        assert_eq!(mesh.editflag & (ME_EDIT_PAINT_VERT_SEL | ME_EDIT_PAINT_FACE_SEL), 0);
    }

    #[test]
    fn vertex_edge_polygon_accessors_use_attributes() {
        let mut mesh = quad_mesh();
        assert!(!rna_mesh_vertex_select_get(&mesh, 0));
        rna_mesh_vertex_select_set(&mut mesh, 0, true);
        assert!(rna_mesh_vertex_select_get(&mesh, 0));
        assert!(mesh.has_attribute(".select_vert"));
        rna_mesh_vertex_hide_set(&mut mesh, 1, true);
        assert!(rna_mesh_vertex_hide_get(&mesh, 1));
        rna_mesh_edge_use_seam_set(&mut mesh, 2, true);
        assert!(rna_mesh_edge_use_seam_get(&mesh, 2));
        rna_mesh_edge_use_edge_sharp_set(&mut mesh, 2, true);
        assert!(rna_mesh_edge_use_edge_sharp_get(&mesh, 2));
        // Smooth is inverse sharp_face, defaulting to smooth.
        assert!(rna_mesh_polygon_use_smooth_get(&mesh, 0));
        rna_mesh_polygon_use_smooth_set(&mut mesh, 0, false);
        assert!(!rna_mesh_polygon_use_smooth_get(&mesh, 0));
        assert!(!rna_mesh_loop_triangle_use_smooth_get(&mesh, 0));
        // Material index clamps at zero.
        rna_mesh_polygon_material_index_set(&mut mesh, 0, -3);
        assert_eq!(rna_mesh_polygon_material_index_get(&mesh, 0), 0);
        rna_mesh_polygon_material_index_set(&mut mesh, 0, 2);
        assert_eq!(rna_mesh_loop_triangle_material_index_get(&mesh, 1), 2);
        // Coordinate setter tags positions.
        rna_mesh_vertex_co_set(&mut mesh, 0, [0.5, 0.0, 0.0]);
        assert_eq!(mesh.positions_changed_tags, 1);
        assert_eq!(rna_mesh_vertex_groups(&mesh, 0), vec![(0, 0.5)]);
    }

    #[test]
    fn geometry_queries_and_flip() {
        let mut mesh = quad_mesh();
        assert_eq!(rna_mesh_polygon_normal_get(&mesh, 0), [0.0, 0.0, 1.0]);
        assert_eq!(rna_mesh_polygon_center_get(&mesh, 0), [0.5, 0.5, 0.0]);
        assert!((rna_mesh_polygon_area_get(&mesh, 0) - 1.0).abs() < 1e-6);
        assert_eq!(rna_mesh_polygon_loop_total_get(&mesh, 0), 4);
        assert_eq!(rna_mesh_loop_triangle_verts_get(&mesh, 1), [0, 2, 3]);
        assert!((rna_mesh_loop_triangle_area_get(&mesh, 0) - 0.5).abs() < 1e-6);
        assert_eq!(rna_mesh_loop_triangle_normal_get(&mesh, 0), [0.0, 0.0, 1.0]);
        assert_eq!(rna_mesh_loop_triangle_polygon_index_get(&mesh, 1), Some(0));
        assert_eq!(rna_mesh_loop_triangle_polygon_index_get(&mesh, 5), None);
        rna_mesh_polygon_flip(&mut mesh, 0);
        assert_eq!(mesh.face_verts(0), vec![3, 2, 1, 0]);
        assert_eq!(rna_mesh_polygon_normal_get(&mesh, 0), [0.0, 0.0, -1.0]);
        assert_eq!(mesh.tessface_clears, 1);
        assert_eq!(mesh.runtime_geometry_clears, 1);
    }

    #[test]
    fn texspace_auto_computation() {
        let mut mesh = quad_mesh();
        assert_eq!(rna_mesh_texspace_editable(&mesh), 0);
        assert_eq!(rna_mesh_texspace_location_get(&mut mesh), [0.5, 0.5, 0.0]);
        // Flat Z extent becomes size 1.
        assert_eq!(rna_mesh_texspace_size_get(&mut mesh), [0.5, 0.5, 1.0]);
        mesh.texspace_flag = 0;
        assert_eq!(rna_mesh_texspace_editable(&mesh), PROP_EDITABLE);
        // Empty mesh falls back to (-1..1) bounds.
        let mut empty = Mesh::new("Empty", 1);
        assert_eq!(rna_mesh_texspace_size_get(&mut empty), [1.0, 1.0, 1.0]);
        assert_eq!(rna_mesh_texspace_location_get(&mut empty), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn uv_layer_roles_and_index_quirks() {
        let mut mesh = quad_mesh();
        let first = rna_mesh_uv_layers_new(&mut mesh, "UVMap", true);
        let second = rna_mesh_uv_layers_new(&mut mesh, "UVMap", true);
        assert_eq!(first, "UVMap");
        assert_eq!(second, "UVMap.001");
        assert_eq!(rna_mesh_uv_layers_length(&mesh), 2);
        assert_eq!(rna_mesh_uv_layer_index_range(&mesh), (0, 1));
        assert_eq!(rna_mesh_uv_layer_active_get(&mesh).as_deref(), Some("UVMap"));
        assert_eq!(rna_mesh_uv_layer_default_index_get(&mesh), 0);
        rna_mesh_uv_layer_active_index_set(&mut mesh, 1);
        assert_eq!(rna_mesh_uv_layer_active_index_get(&mesh), 1);
        // Out-of-range index set is ignored.
        rna_mesh_uv_layer_active_index_set(&mut mesh, 9);
        assert_eq!(rna_mesh_uv_layer_active_index_get(&mesh), 1);
        // Clone/stencil index reads 0 when unset.
        assert_eq!(rna_mesh_uv_layer_clone_index_get(&mesh), 0);
        rna_mesh_uv_layer_clone_index_set(&mut mesh, 1);
        assert_eq!(rna_mesh_uv_layer_clone_get(&mesh).as_deref(), Some("UVMap.001"));
        let clears = mesh.tessface_clears;
        rna_mesh_uv_layer_clone_set(&mut mesh, "");
        assert_eq!(rna_mesh_uv_layer_clone_get(&mesh), None);
        assert_eq!(mesh.tessface_clears, clears);
        // Per-layer booleans only act on true.
        rna_mesh_uv_loop_layer_active_set(&mut mesh, "UVMap", false);
        assert_eq!(rna_mesh_uv_layer_active_index_get(&mesh), 1);
        rna_mesh_uv_loop_layer_active_set(&mut mesh, "UVMap", true);
        assert!(rna_mesh_uv_loop_layer_active_get(&mesh, "UVMap"));
        // Removal errors name the missing map.
        assert_eq!(
            rna_mesh_uv_layers_remove(&mut mesh, "Nope").unwrap_err(),
            "UV map 'Nope' not found"
        );
        rna_mesh_uv_layers_remove(&mut mesh, "UVMap.001").unwrap();
        assert_eq!(rna_mesh_uv_layers_length(&mesh), 1);
    }

    #[test]
    fn color_layers_and_loop_color_conversion() {
        let mut mesh = quad_mesh();
        let name = rna_mesh_vertex_color_new(&mut mesh, "Col", true);
        assert_eq!(name, "Col");
        assert_eq!(rna_mesh_vertex_colors_length(&mesh), 1);
        assert_eq!(rna_mesh_vertex_color_active_index_get(&mesh), 0);
        assert!(rna_mesh_color_active_render_get(&mesh, "Col"));
        assert_eq!(
            rna_mesh_vertex_color_active_index_set(&mut mesh, 4).unwrap_err(),
            "Invalid loop byte attribute index 4"
        );
        let bytes = rna_mesh_loop_color_color_set([1.0, 0.5, 0.0, 2.0]);
        assert_eq!(bytes, [255, 128, 0, 255]);
        let floats = rna_mesh_loop_color_color_get(bytes);
        assert!((floats[1] - 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn pin_layers_and_paths() {
        let mut mesh = quad_mesh();
        rna_mesh_uv_layers_new(&mut mesh, "UVMap", true);
        assert_eq!(uv_map_pin_name_get("UVMap"), ".pn.UVMap");
        assert_eq!(rna_mesh_uv_loop_layer_pin_length(&mesh, "UVMap"), 0);
        assert_eq!(
            rna_mesh_uv_loop_layer_pin_ensure(&mut mesh, "UVMap").as_deref(),
            Some(".pn.UVMap")
        );
        rna_mesh_uv_loop_pin_uv_set(&mut mesh, "UVMap", 2, true);
        assert!(rna_mesh_uv_loop_pin_uv_get(&mesh, "UVMap", 2));
        assert!(!rna_mesh_uv_loop_pin_uv_get(&mesh, "UVMap", 0));
        // Internal pin layer does not count as a UV layer.
        assert_eq!(rna_mesh_uv_layers_length(&mesh), 1);
        mesh.editmode = true;
        assert_eq!(rna_mesh_uv_loop_layer_pin_ensure(&mut mesh, "UVMap"), None);
        assert_eq!(rna_mesh_uv_loop_layer_path("UVMap"), "uv_layers[\"UVMap\"]");
        assert_eq!(
            rna_mesh_uv_loop_path(&mesh, "UVMap", 3).as_deref(),
            Some("uv_layers[\"UVMap\"].data[3]")
        );
        assert_eq!(rna_mesh_vertex_path(2), "vertices[2]");
        assert_eq!(
            rna_vertex_group_element_path(&mesh, 0, 0).as_deref(),
            Some("vertices[0].groups[0]")
        );
        assert_eq!(rna_vertex_group_element_path(&mesh, 0, 1), None);
    }

    #[test]
    fn skin_vertices() {
        let mut mesh = quad_mesh();
        assert_eq!(rna_mesh_skin_vertices_length(&mesh), 0);
        assert!(!rna_mesh_skin_vertex_use_root_get(&mesh, 0));
        rna_mesh_skin_vertex_radius_set(&mut mesh, 1, [0.25, 0.5]);
        assert_eq!(rna_mesh_skin_vertices_length(&mesh), 1);
        assert_eq!(rna_mesh_skin_vertex_radius_get(&mesh, 1), [0.25, 0.5]);
        rna_mesh_skin_vertex_use_root_set(&mut mesh, 1, true);
        assert!(rna_mesh_skin_vertex_use_root_get(&mesh, 1));
        rna_mesh_skin_vertex_use_loose_set(&mut mesh, 1, true);
        assert!(rna_mesh_skin_vertex_use_loose_get(&mesh, 1));
        assert_eq!(rna_mesh_skin_vertex_layer_path(), "skin_vertices[\"\"]");
        assert_eq!(
            rna_mesh_skin_vertex_path(&mesh, 1).as_deref(),
            Some("skin_vertices[\"\"].data[1]")
        );
    }

    #[test]
    fn selected_totals_only_in_editmode() {
        let mut mesh = quad_mesh();
        mesh.edit_selected = Some([2, 3, 1]);
        assert_eq!(rna_mesh_tot_vert_get(&mesh), 0);
        mesh.editmode = true;
        assert!(rna_mesh_is_editmode_get(&mesh));
        assert_eq!(rna_mesh_tot_vert_get(&mesh), 2);
        assert_eq!(rna_mesh_tot_edge_get(&mesh), 3);
        assert_eq!(rna_mesh_tot_face_get(&mesh), 1);
    }

    #[test]
    fn collection_add_grows_topology_and_attributes() {
        let mut mesh = quad_mesh();
        rna_mesh_vertex_select_set(&mut mesh, 0, true);
        mesh_vertices_add(&mut mesh, 2).unwrap();
        assert_eq!(mesh.verts_num(), 6);
        assert_eq!(mesh.bool_attr_get(".select_vert", 5), false);
        mesh_edges_add(&mut mesh, 1).unwrap();
        assert_eq!(mesh.edges_num(), 5);
        mesh_loops_add(&mut mesh, 4).unwrap();
        assert_eq!(mesh.corners_num(), 8);
        mesh_polygons_add(&mut mesh, 1).unwrap();
        assert_eq!(mesh.faces_num(), 2);
        assert!(mesh_vertices_add(&mut mesh, -1).is_err());
    }

    #[test]
    fn materials_override_replaces_slots_and_users() {
        let mut slots = vec![
            Some("MatA".to_string()),
            Some("MatB".to_string()),
            Some("MatA".to_string()),
            None,
        ];
        let mut users = vec![("MatA".to_string(), 2), ("MatB".to_string(), 1)];
        let (applied, update) =
            rna_mesh_materials_override_apply(&mut slots, &mut users, "MatA", "MatB", true);
        assert!(applied && update);
        assert_eq!(slots[0].as_deref(), Some("MatB"));
        assert_eq!(slots[2].as_deref(), Some("MatB"));
        assert_eq!(users, vec![("MatA".to_string(), 0), ("MatB".to_string(), 3)]);
        // Same material: applied, no change, no update.
        let (applied, update) =
            rna_mesh_materials_override_apply(&mut slots, &mut users, "MatB", "MatB", true);
        assert!(applied && !update);
    }

    #[test]
    fn tangent_and_bitangent() {
        let mut mesh = quad_mesh();
        assert_eq!(rna_mesh_loop_tangent_get(&mesh, 0), [0.0; 3]);
        assert_eq!(rna_mesh_loop_bitangent_sign_get(&mesh, 0), 0.0);
        mesh.tangents = Some(vec![[1.0, 0.0, 0.0, -1.0]; 4]);
        assert_eq!(rna_mesh_loop_tangent_get(&mesh, 0), [1.0, 0.0, 0.0]);
        // cross((0,0,1), (1,0,0)) = (0,1,0), times sign -1.
        assert_eq!(rna_mesh_loop_bitangent_get(&mesh, 0), [0.0, -1.0, 0.0]);
    }

    #[test]
    fn undeformed_co_with_orco() {
        let mut mesh = quad_mesh();
        assert_eq!(
            rna_mesh_vertex_undeformed_co_get(&mesh, 2, ([0.0; 3], [1.0; 3])),
            [1.0, 1.0, 0.0]
        );
        mesh.orco = Some(vec![[0.5, 0.5, 0.5]; 4]);
        assert_eq!(
            rna_mesh_vertex_undeformed_co_get(&mesh, 0, ([1.0, 2.0, 3.0], [2.0, 2.0, 2.0])),
            [2.0, 3.0, 4.0]
        );
    }

    #[test]
    fn metadata_surface() {
        assert_eq!(RNA_DEF_MESH_STRUCTS.len(), 22);
        assert_eq!(MESH_PROPS.len(), 42);
        assert_eq!(TEXMAT_COMMON_PROPS.len(), 4);
        let voxel = MESH_PROPS.iter().find(|p| p.identifier == "remesh_voxel_size").unwrap();
        assert_eq!(voxel.soft_range[0], 0.0001);
        assert_eq!(voxel.precision, 4);
        let radial = MESH_PROPS.iter().find(|p| p.identifier == "radial_symmetry").unwrap();
        assert_eq!(radial.range, [1.0, 64.0]);
        assert_eq!(radial.default_i32, 1);
        let bone = MESH_PROPS.iter().find(|p| p.identifier == "use_paint_bone_selection").unwrap();
        assert!(bone.sdna_negative);
        assert_eq!(bone.update_notifier, NC_SPACE | ND_SPACE_VIEW3D);
        let mesh_struct = &RNA_DEF_MESH_STRUCTS[0];
        assert_eq!(mesh_struct.identifier, "Mesh");
        assert_eq!(mesh_struct.base, "ID");
    }
}
