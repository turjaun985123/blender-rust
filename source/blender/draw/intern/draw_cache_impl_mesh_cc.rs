//! Mesh draw batch cache over stand-in mesh geometry: surface, edit,
//! UV-edit, selection, paint-overlay and wire batches, with the
//! upstream buffer/batch flag bookkeeping. Extraction (triangulation,
//! loose geometry, facedots, UV stretch) is real; GPU uploads and
//! BLAS/subdivision work are recorded requests.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_mesh.cc";
pub const ORIGINAL_LINES: u32 = 1810;
pub const STATUS: &str = "written-partial: cache lifecycle, dirty modes, CD/attribute masks, \
    weight state and batch extraction converted; extractors, BLAS and subdiv are recorded requests";

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

pub const WEIGHT_STATE_MULTIPAINT: u32 = 1 << 0;
pub const WEIGHT_STATE_AUTO_NORMALIZE: u32 = 1 << 1;
pub const WEIGHT_STATE_LOCK_RELATIVE: u32 = 1 << 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum MeshBatchDirtyMode {
    All = 0,
    Select = 1,
    SelectPaint = 2,
    Shading = 3,
    UvEditAll = 4,
    UvEditSelect = 5,
}

/// Vertex-buffer kinds. Note upstream has no Attr4 slot; preserved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VboType {
    Position,
    CornerNormal,
    EdgeFactor,
    VertexGroupWeight,
    Uvs,
    Tangents,
    SculptData,
    Orco,
    EditData,
    EditUvData,
    EditUvStretchArea,
    EditUvStretchAngle,
    MeshAnalysis,
    FaceDotPosition,
    FaceDotNormal,
    FaceDotUv,
    FaceDotEditUvData,
    SkinRoots,
    IndexVert,
    IndexEdge,
    IndexFace,
    IndexFaceDot,
    Attr(u8),
    AttrViewer,
    VertexNormal,
    PaintOverlayFlag,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IboType {
    Tris,
    Lines,
    LinesLoose,
    Points,
    FaceDots,
    LinesPaintMask,
    LinesAdjacency,
    UvTris,
    AllUvLines,
    UvLines,
    EditUvTris,
    EditUvLines,
    EditUvPoints,
    EditUvFaceDots,
}

/// Batch slots in upstream order; flag bit = slot index.
pub const BATCH_NAMES: &[&str] = &[
    "surface",
    "surface_weights",
    "edit_triangles",
    "edit_vertices",
    "edit_edges",
    "edit_vnor",
    "edit_lnor",
    "edit_fdots",
    "edit_mesh_analysis",
    "edit_skin_roots",
    "edituv_faces_stretch_area",
    "edituv_faces_stretch_angle",
    "edituv_faces",
    "edituv_edges",
    "edituv_verts",
    "edituv_fdots",
    "edit_selection_verts",
    "edit_selection_edges",
    "edit_selection_faces",
    "edit_selection_fdots",
    "uv_faces",
    "all_verts",
    "all_edges",
    "loose_edges",
    "edge_detection",
    "wire_edges",
    "paint_overlay_wire_loops",
    "wire_loops_all_uvs",
    "wire_loops_uvs",
    "wire_loops_edituvs",
    "sculpt_overlays",
    "surface_viewer_attribute",
    "paint_overlay_verts",
    "paint_overlay_surface",
];

pub fn batch_flag(name: &str) -> u64 {
    match BATCH_NAMES.iter().position(|n| *n == name) {
        Some(i) => 1u64 << i,
        None => 0,
    }
}

/// Per-material surface flag sits just past the batch list.
pub fn surface_per_mat_flag() -> u64 {
    1u64 << BATCH_NAMES.len()
}

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: String, vert_count: usize },
    IndexBuf { name: String, prim: &'static str, index_count: usize },
    Blas { tri_count: usize },
    Discard { name: String },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
}

/// Stand-in mesh: polygon faces over shared verts/edges.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[u32; 2]>,
    pub faces: Vec<Vec<u32>>,
    pub face_material: Vec<i32>,
    pub face_hidden: Vec<bool>,
    pub vert_selected: Vec<bool>,
    pub edge_selected: Vec<bool>,
    pub face_selected: Vec<bool>,
    pub uvs: Vec<[f32; 2]>, // per corner, faces flattened
    pub attributes: Vec<(String, Vec<Vec4>)>,
    pub uv_layer_names: Vec<String>,
    pub active_uv: Option<String>,
    pub default_uv: Option<String>,
    pub default_color_attribute: Option<String>,
    pub stencil_uv: Option<String>,
    pub material_count: i32,
    pub is_editmode: bool,
    pub is_uvsyncsel: bool,
    pub has_gpu_subdiv: bool,
    pub cache: Option<MeshBatchCache>,
}

impl Mesh {
    pub fn vert_len(&self) -> usize {
        self.positions.len()
    }
    pub fn edge_len(&self) -> usize {
        self.edges.len()
    }
    pub fn face_len(&self) -> usize {
        self.faces.len()
    }
    pub fn corner_len(&self) -> usize {
        self.faces.iter().map(|f| f.len()).sum()
    }
    pub fn tri_len(&self) -> usize {
        self.faces.iter().map(|f| f.len().saturating_sub(2)).sum()
    }
    pub fn has_attribute(&self, name: &str) -> bool {
        self.attributes.iter().any(|(n, _)| n == name)
    }
    fn face_visible(&self, face: usize, use_hide: bool) -> bool {
        !(use_hide && self.face_hidden.get(face).copied().unwrap_or(false))
    }
}

/// Custom-data layer mask: which UV/tangent layers are in use.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CdMask {
    pub uv: Vec<String>,
    pub tan: Vec<String>,
    pub orco: bool,
    pub tan_orco: bool,
    pub edit_uv: bool,
}

impl CdMask {
    pub fn merge(&mut self, other: &CdMask) {
        for name in &other.uv {
            if !self.uv.contains(name) {
                self.uv.push(name.clone());
            }
        }
        for name in &other.tan {
            if !self.tan.contains(name) {
                self.tan.push(name.clone());
            }
        }
        self.orco |= other.orco;
        self.tan_orco |= other.tan_orco;
        self.edit_uv |= other.edit_uv;
    }
    pub fn clear(&mut self) {
        *self = CdMask::default();
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeightState {
    pub flags: u32,
    pub alert_mode: i32,
    pub defgroup_selected: Vec<bool>,
    pub defgroup_unlocked: Vec<bool>,
    pub active_group: i32,
}

impl WeightState {
    pub fn clear(&mut self) {
        *self = WeightState::default();
    }
    /// Multi-paint with a single selected group reverts to regular.
    pub fn extract(
        selected: Vec<bool>,
        unlocked: Vec<bool>,
        multipaint: bool,
        auto_normalize: bool,
        lock_relative: bool,
        alert_mode: i32,
        active_group: i32,
    ) -> Self {
        let selected_count = selected.iter().filter(|s| **s).count();
        let mut flags = 0;
        if multipaint && selected_count > 1 {
            flags |= WEIGHT_STATE_MULTIPAINT;
        }
        if auto_normalize {
            flags |= WEIGHT_STATE_AUTO_NORMALIZE;
        }
        if lock_relative {
            flags |= WEIGHT_STATE_LOCK_RELATIVE;
        }
        Self {
            flags,
            alert_mode,
            defgroup_selected: selected,
            defgroup_unlocked: if lock_relative { unlocked } else { Vec::new() },
            active_group,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MeshBufferCache {
    pub vbos: Vec<VboType>,
    pub ibos: Vec<IboType>,
    pub loose_verts: Vec<u32>,
    pub loose_edges: Vec<u32>,
    pub tris_by_material: Vec<usize>,
    pub visible_tris: usize,
}

impl MeshBufferCache {
    fn clear(&mut self) {
        *self = MeshBufferCache::default();
    }
    fn has_vbo(&self, ty: VboType) -> bool {
        self.vbos.contains(&ty)
    }
    fn add_vbo(&mut self, ty: VboType) {
        if !self.has_vbo(ty) {
            self.vbos.push(ty);
        }
    }
    fn remove_vbo(&mut self, ty: VboType) -> bool {
        let before = self.vbos.len();
        self.vbos.retain(|v| *v != ty);
        self.vbos.len() != before
    }
    fn add_ibo(&mut self, ty: IboType) {
        if !self.ibos.contains(&ty) {
            self.ibos.push(ty);
        }
    }
    fn remove_ibo(&mut self, ty: IboType) -> bool {
        let before = self.ibos.len();
        self.ibos.retain(|v| *v != ty);
        self.ibos.len() != before
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BufferList {
    Final,
    Cage,
    UvCage,
}

#[derive(Clone, Debug, Default)]
pub struct MeshBatchCache {
    pub final_cache: MeshBufferCache,
    pub cage: MeshBufferCache,
    pub uv_cage: MeshBufferCache,
    pub batches: Vec<Option<Batch>>,
    pub surface_per_mat: Vec<Option<Batch>>,
    pub tris_per_mat: Vec<(usize, usize)>, // (start tri, count)
    pub surface_blas: Option<usize>,       // tri count
    pub batch_requested: u64,
    pub batch_ready: u64,
    pub surface_blas_requested: bool,
    pub surface_blas_ready: bool,
    pub edge_len: usize,
    pub tri_len: usize,
    pub face_len: usize,
    pub vert_len: usize,
    pub mat_len: usize,
    pub is_dirty: bool,
    pub is_editmode: bool,
    pub is_uvsyncsel: bool,
    pub weight_state: WeightState,
    pub cd_used: CdMask,
    pub cd_needed: CdMask,
    pub cd_used_over_time: CdMask,
    pub attr_used: Vec<String>,
    pub attr_needed: Vec<String>,
    pub attr_used_over_time: Vec<String>,
    pub last_match: i32,
    pub is_manifold: bool,
    pub tot_area: f32,
    pub tot_uv_area: f32,
    pub uploads: Vec<UploadRequest>,
    // Extracted geometry kept for inspection.
    pub tri_indices: Vec<u32>,
    pub line_indices: Vec<u32>,
    pub facedots: Vec<Vec3>,
}

impl MeshBatchCache {
    fn buffer_list(&mut self, list: BufferList) -> &mut MeshBufferCache {
        match list {
            BufferList::Final => &mut self.final_cache,
            BufferList::Cage => &mut self.cage,
            BufferList::UvCage => &mut self.uv_cage,
        }
    }
    pub fn batch(&self, name: &str) -> Option<Batch> {
        let i = BATCH_NAMES.iter().position(|n| *n == name)?;
        self.batches.get(i).cloned().flatten()
    }
    fn set_batch(&mut self, name: &'static str, batch: Batch) {
        if let Some(i) = BATCH_NAMES.iter().position(|n| *n == name) {
            if self.batches.len() <= i {
                self.batches.resize(BATCH_NAMES.len(), None);
            }
            self.batches[i] = Some(batch);
            self.batch_ready |= 1u64 << i;
        }
    }
}

fn cache_valid(mesh: &Mesh) -> bool {
    match &mesh.cache {
        None => false,
        Some(c) => {
            !c.is_dirty
                && c.is_editmode == mesh.is_editmode
                && c.vert_len == mesh.vert_len()
                && c.edge_len == mesh.edge_len()
                && c.face_len == mesh.face_len()
                && c.mat_len == mesh.material_count.max(1) as usize
        }
    }
}

fn discard_buffers(cache: &mut MeshBatchCache, vbos: &[VboType], ibos: &[IboType]) {
    for list in [BufferList::Final, BufferList::Cage, BufferList::UvCage] {
        let mbc = cache.buffer_list(list);
        for vbo in vbos {
            mbc.remove_vbo(*vbo);
        }
        for ibo in ibos {
            mbc.remove_ibo(*ibo);
        }
    }
    for vbo in vbos {
        cache.uploads.push(UploadRequest::Discard { name: format!("vbo:{vbo:?}") });
    }
    for ibo in ibos {
        cache.uploads.push(UploadRequest::Discard { name: format!("ibo:{ibo:?}") });
    }
}

fn discard_shaded_tri(cache: &mut MeshBatchCache) {
    discard_buffers(cache, &[VboType::Uvs, VboType::Tangents, VboType::Orco], &[]);
}

fn discard_uvedit(cache: &mut MeshBatchCache) {
    discard_buffers(
        cache,
        &[
            VboType::EditUvStretchAngle,
            VboType::EditUvStretchArea,
            VboType::Uvs,
            VboType::EditUvData,
            VboType::FaceDotUv,
            VboType::FaceDotEditUvData,
        ],
        &[
            IboType::EditUvTris,
            IboType::EditUvLines,
            IboType::EditUvPoints,
            IboType::EditUvFaceDots,
            IboType::UvLines,
            IboType::UvTris,
        ],
    );
    cache.cd_used.uv.clear();
    cache.cd_used.edit_uv = false;
}

fn discard_uvedit_select(cache: &mut MeshBatchCache) {
    discard_buffers(
        cache,
        &[VboType::EditUvData, VboType::FaceDotEditUvData],
        &[
            IboType::EditUvTris,
            IboType::EditUvLines,
            IboType::EditUvPoints,
            IboType::EditUvFaceDots,
            IboType::UvLines,
            IboType::UvTris,
        ],
    );
}

fn cache_clear(mesh: &mut Mesh) {
    if let Some(c) = &mut mesh.cache {
        c.final_cache.clear();
        c.cage.clear();
        c.uv_cage.clear();
        c.batches.clear();
        c.surface_per_mat.clear();
        c.tris_per_mat.clear();
        c.surface_blas = None;
        c.batch_ready = 0;
        c.surface_blas_ready = false;
        c.weight_state.clear();
        c.tri_indices.clear();
        c.line_indices.clear();
        c.facedots.clear();
    }
}

fn cache_init(mesh: &mut Mesh) {
    let uploads = mesh.cache.take().map(|c| c.uploads).unwrap_or_default();
    mesh.cache = Some(MeshBatchCache {
        batches: vec![None; BATCH_NAMES.len()],
        edge_len: mesh.edge_len(),
        tri_len: mesh.tri_len(),
        face_len: mesh.face_len(),
        vert_len: mesh.vert_len(),
        mat_len: mesh.material_count.max(1) as usize,
        is_dirty: false,
        is_editmode: mesh.is_editmode,
        is_uvsyncsel: mesh.is_uvsyncsel,
        uploads,
        ..Default::default()
    });
}

pub fn drw_mesh_batch_cache_validate(mesh: &mut Mesh) {
    if !cache_valid(mesh) {
        cache_clear(mesh);
        cache_init(mesh);
    }
}

fn cache_get(mesh: &mut Mesh) -> &mut MeshBatchCache {
    drw_mesh_batch_cache_validate(mesh);
    mesh.cache.as_mut().expect("validated cache")
}

pub fn drw_mesh_batch_cache_dirty_tag(mesh: &mut Mesh, mode: MeshBatchDirtyMode) {
    let cache = match &mut mesh.cache {
        Some(c) => c,
        None => return,
    };
    match mode {
        MeshBatchDirtyMode::Select => {
            discard_buffers(cache, &[VboType::EditData, VboType::FaceDotNormal], &[]);
            discard_uvedit_select(cache);
        }
        MeshBatchDirtyMode::SelectPaint => {
            discard_buffers(cache, &[VboType::PaintOverlayFlag], &[IboType::LinesPaintMask]);
        }
        MeshBatchDirtyMode::All => cache.is_dirty = true,
        MeshBatchDirtyMode::Shading => {
            discard_shaded_tri(cache);
            discard_uvedit(cache);
        }
        MeshBatchDirtyMode::UvEditAll => discard_uvedit(cache),
        MeshBatchDirtyMode::UvEditSelect => {
            discard_buffers(cache, &[VboType::EditUvData, VboType::FaceDotEditUvData], &[]);
        }
    }
}

pub fn drw_mesh_batch_cache_free(mesh: &mut Mesh) {
    cache_clear(mesh);
    mesh.cache = None;
}

/// Discard shading buffers unused for longer than the VBO timeout.
pub fn drw_mesh_batch_cache_free_old(mesh: &mut Mesh, ctime: i32, vbo_timeout: i32) {
    let cache = cache_get(mesh);
    let overlap = cache
        .attr_used_over_time
        .iter()
        .any(|n| cache.attr_used.contains(n))
        || cache.cd_used_over_time.uv.iter().any(|n| cache.cd_used.uv.contains(n));
    if overlap {
        cache.last_match = ctime;
    }
    let discard = ctime - cache.last_match > vbo_timeout;
    cache.attr_used_over_time.clear();
    cache.cd_used_over_time.clear();
    if discard {
        discard_shaded_tri(cache);
        cache.attr_used.clear();
    }
}

/// Which GPU layers a material attribute list needs.
#[derive(Clone, Debug, Default)]
pub struct MaterialAttribute {
    pub name: String,
    pub is_default_color: bool,
    pub is_orco: bool,
    pub is_tangent: bool,
    pub is_uv: bool,
}

pub fn calc_used_gpu_layers(
    mesh: &Mesh,
    gpu_attrs: &[MaterialAttribute],
) -> (Vec<String>, CdMask) {
    let mut attributes = Vec::new();
    let mut cd = CdMask::default();
    for attr in gpu_attrs {
        if attr.is_default_color {
            if let Some(name) = &mesh.default_color_attribute {
                if mesh.has_attribute(name) && !attributes.contains(name) {
                    attributes.push(name.clone());
                }
            }
            continue;
        }
        if attr.is_orco {
            cd.orco = true;
            continue;
        }
        if attr.is_tangent {
            if attr.name.is_empty() {
                cd.tan_orco = true;
                cd.orco = true;
            } else if !cd.tan.contains(&attr.name) {
                cd.tan.push(attr.name.clone());
            }
            continue;
        }
        if attr.is_uv {
            let name = if attr.name.is_empty() {
                mesh.default_uv.clone().unwrap_or_default()
            } else {
                attr.name.clone()
            };
            if !name.is_empty() && !cd.uv.contains(&name) {
                cd.uv.push(name);
            }
            continue;
        }
        if mesh.has_attribute(&attr.name) && !attributes.contains(&attr.name) {
            attributes.push(attr.name.clone());
        }
    }
    (attributes, cd)
}

pub fn request_active_uv(mesh: &Mesh, cd: &mut CdMask) {
    if let Some(name) = mesh.active_uv.clone().or_else(|| mesh.default_uv.clone()) {
        if !cd.uv.contains(&name) {
            cd.uv.push(name);
        }
    }
    if let Some(name) = &mesh.stencil_uv {
        if !cd.uv.contains(name) {
            cd.uv.push(name.clone());
        }
    }
}

/// Fan-triangulate visible faces, grouped by material. Returns tri
/// indices (corner indices) and per-material tri ranges.
pub fn extract_tris(mesh: &Mesh, use_hide: bool) -> (Vec<u32>, Vec<(usize, usize)>, usize) {
    let mat_len = mesh.material_count.max(1) as usize;
    let mut by_mat: Vec<Vec<u32>> = vec![Vec::new(); mat_len];
    let mut corner = 0usize;
    for (face_i, face) in mesh.faces.iter().enumerate() {
        let start = corner;
        corner += face.len();
        if face.len() < 3 || !mesh.face_visible(face_i, use_hide) {
            continue;
        }
        let mat = mesh
            .face_material
            .get(face_i)
            .copied()
            .unwrap_or(0)
            .clamp(0, mat_len as i32 - 1) as usize;
        for k in 1..face.len() - 1 {
            by_mat[mat].extend([
                start as u32,
                (start + k) as u32,
                (start + k + 1) as u32,
            ]);
        }
    }
    let mut indices = Vec::new();
    let mut ranges = Vec::new();
    for tris in &by_mat {
        ranges.push((indices.len() / 3, tris.len() / 3));
        indices.extend(tris.iter().copied());
    }
    let visible = indices.len() / 3;
    (indices, ranges, visible)
}

/// Loose verts (in no edge) and loose edges (in no face).
pub fn extract_loose(mesh: &Mesh) -> (Vec<u32>, Vec<u32>) {
    let mut vert_used = vec![false; mesh.vert_len()];
    for edge in &mesh.edges {
        for v in edge {
            if let Some(u) = vert_used.get_mut(*v as usize) {
                *u = true;
            }
        }
    }
    let loose_verts: Vec<u32> = vert_used
        .iter()
        .enumerate()
        .filter(|(_, u)| !**u)
        .map(|(i, _)| i as u32)
        .collect();
    let mut edge_used = vec![false; mesh.edge_len()];
    for face in &mesh.faces {
        for k in 0..face.len() {
            let a = face[k];
            let b = face[(k + 1) % face.len()];
            for (i, edge) in mesh.edges.iter().enumerate() {
                if (edge[0] == a && edge[1] == b) || (edge[0] == b && edge[1] == a) {
                    edge_used[i] = true;
                }
            }
        }
    }
    let loose_edges: Vec<u32> = edge_used
        .iter()
        .enumerate()
        .filter(|(_, u)| !**u)
        .map(|(i, _)| i as u32)
        .collect();
    (loose_verts, loose_edges)
}

/// Face centers (facedots).
pub fn extract_facedots(mesh: &Mesh) -> Vec<Vec3> {
    mesh.faces
        .iter()
        .map(|face| {
            let mut center = [0.0f32; 3];
            for v in face {
                if let Some(p) = mesh.positions.get(*v as usize) {
                    for i in 0..3 {
                        center[i] += p[i];
                    }
                }
            }
            let n = face.len().max(1) as f32;
            [center[0] / n, center[1] / n, center[2] / n]
        })
        .collect()
}

fn tri_area(a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let cross = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt()
}

/// Total mesh-space and UV-space area over triangulated faces.
pub fn uv_stretch_areas(mesh: &Mesh) -> (f32, f32) {
    let mut tot_area = 0.0;
    let mut tot_uv = 0.0;
    let mut corner = 0usize;
    for face in &mesh.faces {
        let start = corner;
        corner += face.len();
        if face.len() < 3 {
            continue;
        }
        for k in 1..face.len() - 1 {
            let idx = [face[0], face[k], face[k + 1]];
            let pos: Vec<Vec3> = idx
                .iter()
                .map(|v| mesh.positions.get(*v as usize).copied().unwrap_or([0.0; 3]))
                .collect();
            tot_area += tri_area(pos[0], pos[1], pos[2]);
            let uv: Vec<[f32; 2]> = [0, k, k + 1]
                .iter()
                .map(|o| mesh.uvs.get(start + o).copied().unwrap_or([0.0; 2]))
                .collect();
            tot_uv += 0.5
                * ((uv[1][0] - uv[0][0]) * (uv[2][1] - uv[0][1])
                    - (uv[2][0] - uv[0][0]) * (uv[1][1] - uv[0][1]))
                    .abs();
        }
    }
    (tot_area, tot_uv)
}

/// Edge manifold check: every edge used by at most two faces.
pub fn is_manifold(mesh: &Mesh) -> bool {
    let mut counts = vec![0usize; mesh.edge_len()];
    for face in &mesh.faces {
        for k in 0..face.len() {
            let a = face[k];
            let b = face[(k + 1) % face.len()];
            for (i, edge) in mesh.edges.iter().enumerate() {
                if (edge[0] == a && edge[1] == b) || (edge[0] == b && edge[1] == a) {
                    counts[i] += 1;
                }
            }
        }
    }
    counts.iter().all(|c| *c <= 2)
}

fn ensure_surface(mesh: &mut Mesh, use_hide: bool) {
    drw_mesh_batch_cache_validate(mesh);
    if mesh.cache.as_ref().map(|c| c.batch("surface").is_some()).unwrap_or(false) {
        return;
    }
    let (tris, ranges, visible) = extract_tris(mesh, use_hide);
    let (loose_verts, loose_edges) = extract_loose(mesh);
    let lines: Vec<u32> = mesh.edges.iter().flat_map(|e| e.iter().copied()).collect();
    let corner_len = mesh.corner_len();
    let cache = mesh.cache.as_mut().expect("validated");
    cache.final_cache.add_vbo(VboType::Position);
    cache.final_cache.add_vbo(VboType::CornerNormal);
    cache.final_cache.add_ibo(IboType::Tris);
    cache.final_cache.add_ibo(IboType::Lines);
    cache.final_cache.loose_verts = loose_verts;
    cache.final_cache.loose_edges = loose_edges;
    cache.final_cache.visible_tris = visible;
    cache.final_cache.tris_by_material = ranges.iter().map(|r| r.1).collect();
    cache.tris_per_mat = ranges;
    cache.uploads.push(UploadRequest::VertBuf {
        name: "position".to_string(),
        vert_count: corner_len,
    });
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "tris".to_string(),
        prim: "tris",
        index_count: tris.len(),
    });
    cache.set_batch(
        "surface",
        Batch { name: "surface", prim: "tris", vert_count: corner_len, index_count: tris.len() },
    );
    cache.surface_per_mat = cache
        .tris_per_mat
        .iter()
        .map(|(_, count)| {
            Some(Batch {
                name: "surface_per_mat",
                prim: "tris",
                vert_count: corner_len,
                index_count: count * 3,
            })
        })
        .collect();
    cache.tri_indices = tris;
    cache.line_indices = lines;
}

pub fn drw_mesh_batch_cache_get_surface(mesh: &mut Mesh) -> Batch {
    ensure_surface(mesh, false);
    mesh.cache.as_ref().unwrap().batch("surface").unwrap()
}

pub fn drw_mesh_batch_cache_get_surface_shaded(mesh: &mut Mesh) -> Vec<Option<Batch>> {
    ensure_surface(mesh, false);
    mesh.cache.as_ref().unwrap().surface_per_mat.clone()
}

pub fn drw_mesh_batch_cache_get_surface_blas(mesh: &mut Mesh) -> usize {
    ensure_surface(mesh, false);
    let cache = mesh.cache.as_mut().expect("validated");
    if cache.surface_blas.is_none() {
        let tris = cache.final_cache.visible_tris;
        cache.uploads.push(UploadRequest::Blas { tri_count: tris });
        cache.surface_blas = Some(tris);
        cache.surface_blas_ready = true;
    }
    cache.surface_blas.unwrap()
}

fn simple_batch(mesh: &mut Mesh, name: &'static str, prim: &'static str, verts: usize, indices: usize) -> Batch {
    drw_mesh_batch_cache_validate(mesh);
    let cache = mesh.cache.as_mut().expect("validated");
    if cache.batch(name).is_none() {
        cache.set_batch(name, Batch { name, prim, vert_count: verts, index_count: indices });
    }
    cache.batch(name).unwrap()
}

pub fn drw_mesh_batch_cache_get_all_verts(mesh: &mut Mesh) -> Batch {
    let n = mesh.vert_len();
    simple_batch(mesh, "all_verts", "points", n, 0)
}

pub fn drw_mesh_batch_cache_get_all_edges(mesh: &mut Mesh) -> Batch {
    ensure_surface(mesh, false);
    let (v, i) = (mesh.vert_len(), mesh.edge_len() * 2);
    simple_batch(mesh, "all_edges", "lines", v, i)
}

pub fn drw_mesh_batch_cache_get_loose_edges(mesh: &mut Mesh) -> Batch {
    ensure_surface(mesh, false);
    let loose = mesh.cache.as_ref().unwrap().final_cache.loose_edges.len();
    let v = mesh.vert_len();
    simple_batch(mesh, "loose_edges", "lines", v, loose * 2)
}

pub fn drw_mesh_batch_cache_get_edge_detection(mesh: &mut Mesh) -> (Batch, bool) {
    let manifold = is_manifold(mesh);
    ensure_surface(mesh, false);
    mesh.cache.as_mut().unwrap().is_manifold = manifold;
    let (v, i) = (mesh.vert_len(), mesh.edge_len() * 2);
    (simple_batch(mesh, "edge_detection", "lines_adjacency", v, i), manifold)
}

pub fn drw_mesh_batch_cache_get_edit_triangles(mesh: &mut Mesh) -> Batch {
    ensure_surface(mesh, true);
    let (v, i) = (
        mesh.corner_len(),
        mesh.cache.as_ref().unwrap().tri_indices.len(),
    );
    simple_batch(mesh, "edit_triangles", "tris", v, i)
}

pub fn drw_mesh_batch_cache_get_edit_vertices(mesh: &mut Mesh) -> Batch {
    let n = mesh.vert_len();
    simple_batch(mesh, "edit_vertices", "points", n, 0)
}

pub fn drw_mesh_batch_cache_get_edit_edges(mesh: &mut Mesh) -> Batch {
    let (v, i) = (mesh.vert_len(), mesh.edge_len() * 2);
    simple_batch(mesh, "edit_edges", "lines", v, i)
}

pub fn drw_mesh_batch_cache_get_edit_facedots(mesh: &mut Mesh) -> Batch {
    drw_mesh_batch_cache_validate(mesh);
    if mesh.cache.as_ref().map(|c| c.facedots.is_empty()).unwrap_or(true) {
        let dots = extract_facedots(mesh);
        let cache = mesh.cache.as_mut().expect("validated");
        cache.final_cache.add_vbo(VboType::FaceDotPosition);
        cache.uploads.push(UploadRequest::VertBuf {
            name: "facedot_position".to_string(),
            vert_count: dots.len(),
        });
        cache.facedots = dots;
    }
    let n = mesh.face_len();
    simple_batch(mesh, "edit_fdots", "points", n, 0)
}

pub fn drw_mesh_batch_cache_get_wireframes_face(mesh: &mut Mesh) -> Batch {
    let (v, i) = (mesh.corner_len(), mesh.corner_len() * 2);
    simple_batch(mesh, "wire_edges", "lines", v, i)
}

/// Selection-id batches: index counts of selected elements.
pub fn selection_counts(mesh: &Mesh) -> (usize, usize, usize, usize) {
    (
        mesh.vert_selected.iter().filter(|s| **s).count(),
        mesh.edge_selected.iter().filter(|s| **s).count(),
        mesh.face_selected.iter().filter(|s| **s).count(),
        mesh.face_selected.iter().filter(|s| **s).count(),
    )
}

pub fn drw_mesh_batch_cache_get_verts_with_select_id(mesh: &mut Mesh) -> Batch {
    let (v, _, _, _) = selection_counts(mesh);
    let n = mesh.vert_len();
    simple_batch(mesh, "edit_selection_verts", "points", n, v)
}

pub fn drw_mesh_batch_cache_get_edges_with_select_id(mesh: &mut Mesh) -> Batch {
    let (_, e, _, _) = selection_counts(mesh);
    let n = mesh.vert_len();
    simple_batch(mesh, "edit_selection_edges", "lines", n, e * 2)
}

pub fn drw_mesh_batch_cache_get_triangles_with_select_id(mesh: &mut Mesh) -> Batch {
    let (_, _, f, _) = selection_counts(mesh);
    let n = mesh.corner_len();
    simple_batch(mesh, "edit_selection_faces", "tris", n, f * 3)
}

pub fn drw_mesh_batch_cache_get_facedots_with_select_id(mesh: &mut Mesh) -> Batch {
    let (_, _, _, d) = selection_counts(mesh);
    let n = mesh.face_len();
    simple_batch(mesh, "edit_selection_fdots", "points", n, d)
}

pub fn drw_mesh_batch_cache_get_edituv_faces_stretch_area(
    mesh: &mut Mesh,
) -> (Batch, f32, f32) {
    let (tot_area, tot_uv) = uv_stretch_areas(mesh);
    drw_mesh_batch_cache_validate(mesh);
    {
        let cache = mesh.cache.as_mut().expect("validated");
        cache.tot_area = tot_area;
        cache.tot_uv_area = tot_uv;
        cache.final_cache.add_vbo(VboType::EditUvStretchArea);
    }
    let n = mesh.corner_len();
    (
        simple_batch(mesh, "edituv_faces_stretch_area", "tris", n, mesh.tri_len() * 3),
        tot_area,
        tot_uv,
    )
}

pub fn drw_mesh_batch_cache_get_edituv_faces(mesh: &mut Mesh) -> Batch {
    let n = mesh.corner_len();
    simple_batch(mesh, "edituv_faces", "tris", n, mesh.tri_len() * 3)
}

pub fn drw_mesh_batch_cache_get_edituv_edges(mesh: &mut Mesh) -> Batch {
    let n = mesh.corner_len();
    simple_batch(mesh, "edituv_edges", "lines", n, n * 2)
}

pub fn drw_mesh_batch_cache_get_edituv_verts(mesh: &mut Mesh) -> Batch {
    let n = mesh.corner_len();
    simple_batch(mesh, "edituv_verts", "points", n, 0)
}

pub fn drw_mesh_batch_cache_get_uv_faces(mesh: &mut Mesh) -> Batch {
    let n = mesh.corner_len();
    simple_batch(mesh, "uv_faces", "tris", n, mesh.tri_len() * 3)
}

pub fn drw_mesh_batch_cache_get_surface_weights(
    mesh: &mut Mesh,
    weight_state: WeightState,
) -> Batch {
    drw_mesh_batch_cache_validate(mesh);
    // A changed weight state discards the weight buffer and batch.
    let changed = mesh
        .cache
        .as_ref()
        .map(|c| c.weight_state != weight_state)
        .unwrap_or(false);
    if changed {
        let cache = mesh.cache.as_mut().expect("validated");
        cache.final_cache.remove_vbo(VboType::VertexGroupWeight);
        if let Some(i) = BATCH_NAMES.iter().position(|n| *n == "surface_weights") {
            cache.batches[i] = None;
            cache.batch_ready &= !(1u64 << i);
        }
        cache.weight_state = weight_state;
    }
    ensure_surface(mesh, false);
    let n = mesh.corner_len();
    let i = mesh.cache.as_ref().unwrap().tri_indices.len();
    simple_batch(mesh, "surface_weights", "tris", n, i)
}

/// Create every requested batch; returns flags actually built.
pub fn drw_mesh_batch_cache_create_requested(
    mesh: &mut Mesh,
    requested: u64,
    use_hide: bool,
) -> u64 {
    drw_mesh_batch_cache_validate(mesh);
    mesh.cache.as_mut().unwrap().batch_requested |= requested;
    let to_create = requested & !mesh.cache.as_ref().unwrap().batch_ready;
    if to_create & batch_flag("surface") != 0
        || to_create & surface_per_mat_flag() != 0
        || mesh.has_gpu_subdiv
    {
        ensure_surface(mesh, use_hide);
    }
    for (i, name) in BATCH_NAMES.iter().enumerate() {
        if to_create & (1u64 << i) == 0 {
            continue;
        }
        match *name {
            "surface" => {}
            "all_verts" => {
                let _ = drw_mesh_batch_cache_get_all_verts(mesh);
            }
            "all_edges" => {
                let _ = drw_mesh_batch_cache_get_all_edges(mesh);
            }
            "loose_edges" => {
                let _ = drw_mesh_batch_cache_get_loose_edges(mesh);
            }
            "edit_fdots" => {
                let _ = drw_mesh_batch_cache_get_edit_facedots(mesh);
            }
            "edituv_faces_stretch_area" => {
                let _ = drw_mesh_batch_cache_get_edituv_faces_stretch_area(mesh);
            }
            other => {
                let prim = if other.contains("vert") || other.contains("fdot") {
                    "points"
                } else if other.contains("edge") || other.contains("wire") || other.contains("loop") {
                    "lines"
                } else {
                    "tris"
                };
                let verts = mesh.corner_len();
                let _ = simple_batch(mesh, leak_name(other), prim, verts, 0);
            }
        }
    }
    if requested & surface_per_mat_flag() != 0 {
        mesh.cache.as_mut().unwrap().batch_ready |= surface_per_mat_flag();
    }
    mesh.cache.as_ref().unwrap().batch_ready
}

/// Batch names are all 'static in BATCH_NAMES; recover that lifetime.
fn leak_name(name: &str) -> &'static str {
    BATCH_NAMES.iter().find(|n| **n == name).copied().unwrap_or("surface")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_mesh() -> Mesh {
        Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
                [5.0, 5.0, 5.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0], [0, 4]],
            faces: vec![vec![0, 1, 2, 3]],
            face_material: vec![0],
            uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
            vert_selected: vec![true, false, false, false, false],
            material_count: 1,
            ..Default::default()
        }
    }

    #[test]
    fn surface_tris_and_loose() {
        let mut mesh = quad_mesh();
        let batch = drw_mesh_batch_cache_get_surface(&mut mesh);
        assert_eq!(batch.index_count, 6);
        let cache = mesh.cache.as_ref().unwrap();
        assert_eq!(cache.final_cache.visible_tris, 2);
        assert_eq!(cache.final_cache.loose_edges, vec![4]);
        assert!(cache.final_cache.loose_verts.is_empty());
    }

    #[test]
    fn stretch_areas_unit_quad() {
        let mesh = quad_mesh();
        let (area, uv) = uv_stretch_areas(&mesh);
        assert!((area - 1.0).abs() < 1e-6);
        assert!((uv - 1.0).abs() < 1e-6);
    }

    #[test]
    fn dirty_modes_discard() {
        let mut mesh = quad_mesh();
        let _ = drw_mesh_batch_cache_get_surface(&mut mesh);
        mesh.cache.as_mut().unwrap().final_cache.add_vbo(VboType::Uvs);
        drw_mesh_batch_cache_dirty_tag(&mut mesh, MeshBatchDirtyMode::Shading);
        assert!(!mesh.cache.as_ref().unwrap().final_cache.has_vbo(VboType::Uvs));
        drw_mesh_batch_cache_dirty_tag(&mut mesh, MeshBatchDirtyMode::All);
        assert!(mesh.cache.as_ref().unwrap().is_dirty);
    }

    #[test]
    fn create_requested_flags() {
        let mut mesh = quad_mesh();
        let want = batch_flag("surface") | batch_flag("all_verts") | surface_per_mat_flag();
        let ready = drw_mesh_batch_cache_create_requested(&mut mesh, want, false);
        assert_eq!(ready & want, want);
        assert_eq!(BATCH_NAMES.len(), 34);
    }

    #[test]
    fn weight_state_multipaint_reverts() {
        let one = WeightState::extract(vec![true, false], vec![], true, false, false, 0, 0);
        assert_eq!(one.flags & WEIGHT_STATE_MULTIPAINT, 0);
        let two = WeightState::extract(vec![true, true], vec![], true, true, false, 0, 0);
        assert!(two.flags & WEIGHT_STATE_MULTIPAINT != 0);
        assert!(two.flags & WEIGHT_STATE_AUTO_NORMALIZE != 0);
    }
}
