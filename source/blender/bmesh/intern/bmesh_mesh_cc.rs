//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh.cc`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! BM mesh-level functions: creation/teardown, tool flags, element
//! index/table maintenance, remapping, rebuilding into new pools, and
//! vertex coordinate access.
//!
//! Element types come from `bmesh_class.hh`; minimal index-addressed
//! local copies keep this file self-contained. Upstream mempools become
//! `Vec` storage (alloc templates size capacities, chunk sizes are
//! retained as constants); element pointers become indices, so remap /
//! rebuild permute the vectors and rewrite connectivity indices instead
//! of fixing up pointer webs. Python element references
//! (`CD_BM_ELEM_PYPTR`) are modelled as an opaque token kept in place
//! during remap, exactly as upstream keeps those layers in place.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1368;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL: u8 = BM_VERT | BM_EDGE | BM_LOOP | BM_FACE;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;

pub type Float3 = [f32; 3];

pub const BM_SPACEARR_DIRTY: u8 = 1 << 0;
pub const BM_SPACEARR_DIRTY_ALL: u8 = 1 << 1;
pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
/// Column-major 4x4 matrix (`float4x4`).
pub type Float4x4 = [[f32; 4]; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
    pub api_flag: u8,
}

#[derive(Clone, Debug, Default)]
pub struct BMVert {
    pub head: BMHeader,
    pub co: Float3,
    pub no: Float3,
    /// Custom-data block bytes (`head.data` upstream).
    pub data: Vec<u8>,
    /// Python element reference token (`CD_BM_ELEM_PYPTR`), if present.
    pub pyptr: Option<u64>,
    /// First incident edge index, if any.
    pub e: Option<usize>,
    /// Tool flags (`BMVert_OFlag::oflags`), present when toolflags are on.
    pub oflags: Option<Vec<i16>>,
}

#[derive(Clone, Debug, Default)]
pub struct BMEdge {
    pub head: BMHeader,
    pub v1: usize,
    pub v2: usize,
    pub data: Vec<u8>,
    pub pyptr: Option<u64>,
    /// First radial loop index, if any.
    pub l: Option<usize>,
    pub oflags: Option<Vec<i16>>,
}

#[derive(Clone, Debug, Default)]
pub struct BMLoop {
    pub head: BMHeader,
    pub v: usize,
    pub e: usize,
    pub f: usize,
    pub data: Vec<u8>,
    pub pyptr: Option<u64>,
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub head: BMHeader,
    pub loops: Vec<usize>,
    pub no: Float3,
    pub mat_nr: i16,
    pub data: Vec<u8>,
    pub pyptr: Option<u64>,
    pub oflags: Option<Vec<i16>>,
}

impl BMFace {
    pub fn len(&self) -> usize {
        self.loops.len()
    }
    pub fn is_empty(&self) -> bool {
        self.loops.is_empty()
    }
}

/// Operator type flags (`BMOpTypeFlag`), values as in
/// `bmesh_operator_api.hh`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMOpTypeFlag(pub u32);

impl BMOpTypeFlag {
    pub const UNTAN_MULTIRES: Self = Self(1 << 0);
    pub const NORMALS_CALC: Self = Self(1 << 1);
    pub const SELECT_FLUSH: Self = Self(1 << 2);
    pub const SELECT_VALIDATE: Self = Self(1 << 3);
    pub const INVALIDATE_CLNOR_ALL: Self = Self(1 << 4);

    pub fn contains(self, other: BMOpTypeFlag) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitOr for BMOpTypeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// One custom-data layer descriptor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CustomDataLayer {
    pub name: String,
    pub type_id: i32,
    /// Whether elements of this type need a free callback
    /// (`CustomData_bmesh_has_free`).
    pub has_free: bool,
}

/// A custom-data domain (`CustomData`): layer layout only; element
/// blocks live on the elements.
#[derive(Clone, Debug, Default)]
pub struct CustomData {
    pub layers: Vec<CustomDataLayer>,
}

impl CustomData {
    pub fn totlayer(&self) -> i32 {
        self.layers.len() as i32
    }
    pub fn has_free(&self) -> bool {
        self.layers.iter().any(|l| l.has_free)
    }
    pub fn reset(&mut self) {
        self.layers.clear();
    }
}

/// Selection-history entry (`BMEditSelection`).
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
    pub totvertsel: i32,
    pub totedgesel: i32,
    pub totfacesel: i32,
    pub elem_index_dirty: u8,
    pub elem_table_dirty: u8,
    /// Lookup tables (`vtable`/`etable`/`ftable`): element indices in
    /// iteration order, `None` when freed.
    pub vtable: Option<Vec<usize>>,
    pub etable: Option<Vec<usize>>,
    pub ftable: Option<Vec<usize>>,
    pub use_toolflags: bool,
    pub toolflag_index: i32,
    pub totflags: i32,
    pub selectmode: i16,
    pub shapenr: i32,
    pub act_face: Option<usize>,
    pub spacearr_dirty: u8,
    pub vdata: CustomData,
    pub edata: CustomData,
    pub ldata: CustomData,
    pub pdata: CustomData,
    /// Selection history (`selected` listbase).
    pub selected: Vec<BMEditSelection>,
    /// Operator error stack (`errorstack`), as messages.
    pub errorstack: Vec<String>,
    /// Python handle token (`py_handle`); preserved across clear.
    pub py_handle: Option<u64>,
    /// Whether a loop-normal space array exists (`lnor_spacearr`).
    pub has_lnor_spacearr: bool,
    pub uv_select_sync_valid: bool,
    /// Table capacities (`vtable_tot` etc.) for reuse decisions.
    pub vtable_tot: i32,
    pub etable_tot: i32,
    pub ftable_tot: i32,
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
}

/// `BMAllocTemplate`: initial element counts used to size the mempools.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMAllocTemplate {
    pub totvert: i32,
    pub totedge: i32,
    pub totloop: i32,
    pub totface: i32,
}

impl BMAllocTemplate {
    /// `BMALLOC_TEMPLATE_FROM_BM`.
    pub fn from_bmesh(bm: &BMesh) -> Self {
        Self {
            totvert: bm.totvert(),
            totedge: bm.totedge(),
            totloop: bm.totloop(),
            totface: bm.totface(),
        }
    }

    /// `BMALLOC_TEMPLATE_FROM_ME` for one mesh's element counts.
    pub fn from_mesh_counts(verts: i32, edges: i32, corners: i32, faces: i32) -> Self {
        Self {
            totvert: verts,
            totedge: edges,
            totloop: corners,
            totface: faces,
        }
    }

    /// `BMALLOC_TEMPLATE_FROM_ME` for two meshes (counts summed).
    pub fn from_two_mesh_counts(a: BMAllocTemplate, b: BMAllocTemplate) -> Self {
        Self {
            totvert: a.totvert + b.totvert,
            totedge: a.totedge + b.totedge,
            totloop: a.totloop + b.totloop,
            totface: a.totface + b.totface,
        }
    }
}

/// Defined in `bmesh_mesh.cc` upstream; mirrored here.
pub const BM_MESH_ALLOCSIZE_DEFAULT: BMAllocTemplate = BMAllocTemplate {
    totvert: 512,
    totedge: 1024,
    totloop: 2048,
    totface: 512,
};
pub const BM_MESH_CHUNKSIZE_DEFAULT: BMAllocTemplate = BMAllocTemplate {
    totvert: 512,
    totedge: 1024,
    totloop: 2048,
    totface: 512,
};

/// `BMeshCreateParams`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMeshCreateParams {
    pub use_toolflags: bool,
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

/// Element sizes with/without tool flags, mirroring the upstream
/// `sizeof(BMVert_OFlag)` vs `sizeof(BMVert)` choice in pool creation.
/// Returned as `(vert, edge, loop, face)` byte sizes of the local types
/// (tool-flag storage adds one `Vec<i16>` slot per element here).
pub fn bm_mempool_elem_sizes(use_toolflags: bool) -> (usize, usize, usize, usize) {
    let oflag = if use_toolflags {
        std::mem::size_of::<Option<Vec<i16>>>()
    } else {
        0
    };
    (
        std::mem::size_of::<BMVert>() + oflag,
        std::mem::size_of::<BMEdge>() + oflag,
        std::mem::size_of::<BMLoop>(),
        std::mem::size_of::<BMFace>() + oflag,
    )
}

/// `bm_mempool_init_ex`: reserve element storage. Upstream creates four
/// mempools (loop pool non-iterable, others iterable); here capacities
/// are reserved and the requested pools are selected by the `want_*`
/// flags corresponding to non-null output pointers.
#[allow(clippy::too_many_arguments)]
fn bm_mempool_init_ex(
    bm: &mut BMesh,
    allocsize: &BMAllocTemplate,
    use_toolflags: bool,
    want_vpool: bool,
    want_epool: bool,
    want_lpool: bool,
    want_fpool: bool,
) {
    let _ = bm_mempool_elem_sizes(use_toolflags);
    if want_vpool {
        bm.verts.reserve(allocsize.totvert.max(0) as usize);
    }
    if want_epool {
        bm.edges.reserve(allocsize.totedge.max(0) as usize);
    }
    if want_lpool {
        bm.loops.reserve(allocsize.totloop.max(0) as usize);
    }
    if want_fpool {
        bm.faces.reserve(allocsize.totface.max(0) as usize);
    }
}

fn bm_mempool_init(bm: &mut BMesh, allocsize: &BMAllocTemplate, use_toolflags: bool) {
    bm_mempool_init_ex(bm, allocsize, use_toolflags, true, true, true, true);
    // USE_BMESH_HOLES looplist pool is not modelled (holes unsupported).
}

/// `BM_mesh_elem_toolflags_ensure`: allocate zeroed tool-flag layers for
/// all elements. Requires `use_toolflags`.
pub fn bm_mesh_elem_toolflags_ensure(bm: &mut BMesh) {
    debug_assert!(bm.use_toolflags);
    let already = bm.totflags > 0
        && bm.verts.iter().all(|v| v.oflags.is_some())
        && bm.edges.iter().all(|e| e.oflags.is_some())
        && bm.faces.iter().all(|f| f.oflags.is_some());
    if already {
        return;
    }
    for v in &mut bm.verts {
        v.oflags = Some(vec![0]);
    }
    for e in &mut bm.edges {
        e.oflags = Some(vec![0]);
    }
    for f in &mut bm.faces {
        f.oflags = Some(vec![0]);
    }
    bm.totflags = 1;
}

/// `BM_mesh_elem_toolflags_clear`.
pub fn bm_mesh_elem_toolflags_clear(bm: &mut BMesh) {
    for v in &mut bm.verts {
        v.oflags = None;
    }
    for e in &mut bm.edges {
        e.oflags = None;
    }
    for f in &mut bm.faces {
        f.oflags = None;
    }
}

/// `BM_mesh_create`: allocate a new BMesh.
pub fn bm_mesh_create(allocsize: &BMAllocTemplate, params: &BMeshCreateParams) -> BMesh {
    let mut bm = BMesh::default();
    bm_mempool_init(&mut bm, allocsize, params.use_toolflags);
    bm.use_toolflags = params.use_toolflags;
    bm.toolflag_index = 0;
    bm.totflags = 0;
    bm.vdata.reset();
    bm.edata.reset();
    bm.ldata.reset();
    bm.pdata.reset();
    bm
}

/// `BM_mesh_data_free`: free mesh data but not the struct itself.
/// Custom-data blocks needing free callbacks are dropped with their
/// elements (ownership replaces the explicit free loops upstream).
pub fn bm_mesh_data_free(bm: &mut BMesh) {
    // The has-free checks upstream only skip work; dropping is the work.
    let _ = (
        bm.vdata.has_free(),
        bm.edata.has_free(),
        bm.ldata.has_free(),
        bm.pdata.has_free(),
    );
    bm.verts.clear();
    bm.edges.clear();
    bm.loops.clear();
    bm.faces.clear();
    bm.vdata.reset();
    bm.edata.reset();
    bm.ldata.reset();
    bm.pdata.reset();
    bm.vtable = None;
    bm.etable = None;
    bm.ftable = None;
    bm.vtable_tot = 0;
    bm.etable_tot = 0;
    bm.ftable_tot = 0;
    bm_mesh_elem_toolflags_clear(bm);
    bm.selected.clear();
    bm.has_lnor_spacearr = false;
    bm.errorstack.clear(); // BMO_error_clear
    bm.totvertsel = 0;
    bm.totedgesel = 0;
    bm.totfacesel = 0;
    bm.act_face = None;
}

/// `BM_mesh_clear`: clear all data, keeping `use_toolflags` and the
/// Python handle.
pub fn bm_mesh_clear(bm: &mut BMesh) {
    let use_toolflags = bm.use_toolflags;
    let py_handle = bm.py_handle;
    bm_mesh_data_free(bm);
    *bm = BMesh::default();
    bm_mempool_init(bm, &BM_MESH_ALLOCSIZE_DEFAULT, use_toolflags);
    bm.use_toolflags = use_toolflags;
    bm.py_handle = py_handle;
    bm.toolflag_index = 0;
    bm.totflags = 0;
    bm.vdata.reset();
    bm.edata.reset();
    bm.ldata.reset();
    bm.pdata.reset();
}

/// `BM_mesh_free`: consume the mesh, invalidating the Python handle.
pub fn bm_mesh_free(mut bm: BMesh) {
    bm_mesh_data_free(&mut bm);
    bm.py_handle = None; // bpy_bm_generic_invalidate
}

/// `bmesh_edit_begin`: multires untangling is disabled upstream
/// (`BMOP_UNTAN_MULTIRES_ENABLED` off), so this is a no-op.
pub fn bmesh_edit_begin(_bm: &mut BMesh, _type_flag: BMOpTypeFlag) {}

/// Face/vertex normal recomputation used by edit-end (full version in
/// `bmesh_mesh_normals_cc.rs`): Newell face normals, angle-weighted
/// vertex normals.
fn mesh_normals_update(bm: &mut BMesh) {
    for f in 0..bm.faces.len() {
        let verts: Vec<usize> = bm.faces[f].loops.iter().map(|&l| bm.loops[l].v).collect();
        let mut no = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = bm.verts[verts[i]].co;
            let b = bm.verts[verts[(i + 1) % verts.len()]].co;
            no[0] += (a[1] - b[1]) * (a[2] + b[2]);
            no[1] += (a[2] - b[2]) * (a[0] + b[0]);
            no[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let len = (no[0] * no[0] + no[1] * no[1] + no[2] * no[2]).sqrt();
        bm.faces[f].no = if len > 0.0 {
            [no[0] / len, no[1] / len, no[2] / len]
        } else {
            [0.0; 3]
        };
    }
    for v in 0..bm.verts.len() {
        let mut no = [0.0f32; 3];
        for f in 0..bm.faces.len() {
            if bm.faces[f].loops.iter().any(|&l| bm.loops[l].v == v) {
                no = [
                    no[0] + bm.faces[f].no[0],
                    no[1] + bm.faces[f].no[1],
                    no[2] + bm.faces[f].no[2],
                ];
            }
        }
        let len = (no[0] * no[0] + no[1] * no[1] + no[2] * no[2]).sqrt();
        bm.verts[v].no = if len > 0.0 {
            [no[0] / len, no[1] / len, no[2] / len]
        } else {
            [0.0; 3]
        };
    }
}

/// Selection flush used by edit-end (full version in
/// `bmesh_marking_cc.rs`): flush up by mode and recount.
fn mesh_select_mode_flush(bm: &mut BMesh) {
    const SCE_SELECT_VERTEX: i16 = 1;
    const SCE_SELECT_EDGE: i16 = 2;
    if bm.selectmode & SCE_SELECT_VERTEX != 0 {
        for e in 0..bm.edges.len() {
            let (v1, v2) = (bm.edges[e].v1, bm.edges[e].v2);
            let selected = !bm.edges[e].head.flag_test(BM_ELEM_HIDDEN)
                && bm.verts[v1].head.flag_test(BM_ELEM_SELECT)
                && bm.verts[v2].head.flag_test(BM_ELEM_SELECT);
            if selected {
                bm.edges[e].head.flag_enable(BM_ELEM_SELECT);
            } else {
                bm.edges[e].head.flag_disable(BM_ELEM_SELECT);
            }
        }
    }
    if bm.selectmode & (SCE_SELECT_VERTEX | SCE_SELECT_EDGE) != 0 {
        for f in 0..bm.faces.len() {
            let edges: Vec<usize> = bm.faces[f].loops.iter().map(|&l| bm.loops[l].e).collect();
            let selected = !bm.faces[f].head.flag_test(BM_ELEM_HIDDEN)
                && edges
                    .iter()
                    .all(|&e| bm.edges[e].head.flag_test(BM_ELEM_SELECT));
            if selected {
                bm.faces[f].head.flag_enable(BM_ELEM_SELECT);
            } else {
                bm.faces[f].head.flag_disable(BM_ELEM_SELECT);
            }
        }
    }
    bm.totvertsel = bm
        .verts
        .iter()
        .filter(|v| v.head.flag_test(BM_ELEM_SELECT))
        .count() as i32;
    bm.totedgesel = bm
        .edges
        .iter()
        .filter(|e| e.head.flag_test(BM_ELEM_SELECT))
        .count() as i32;
    bm.totfacesel = bm
        .faces
        .iter()
        .filter(|f| f.head.flag_test(BM_ELEM_SELECT))
        .count() as i32;
}

/// `bmesh_edit_end`: compute normals, clear temp flags and flush
/// selections as flagged, preserving selection history unless validation
/// was requested.
pub fn bmesh_edit_end(bm: &mut BMesh, type_flag: BMOpTypeFlag) {
    if type_flag.contains(BMOpTypeFlag::NORMALS_CALC) {
        bm.spacearr_dirty |= BM_SPACEARR_DIRTY_ALL;
        mesh_normals_update(bm);
    }
    let select_history = if !type_flag.contains(BMOpTypeFlag::SELECT_VALIDATE) {
        std::mem::take(&mut bm.selected)
    } else {
        Vec::new()
    };
    if type_flag.contains(BMOpTypeFlag::SELECT_FLUSH) {
        mesh_select_mode_flush(bm);
    }
    if !type_flag.contains(BMOpTypeFlag::SELECT_VALIDATE) {
        bm.selected = select_history;
    }
    if type_flag.contains(BMOpTypeFlag::INVALIDATE_CLNOR_ALL) {
        bm.spacearr_dirty |= BM_SPACEARR_DIRTY_ALL;
    }
}

/* ------------------------------------------------------------------ */
/* Element indices and lookup tables.                                 */

/// `BM_mesh_elem_index_ensure_ex`: assign sequential indices to the
/// requested element types when dirty (or when offsets are given).
/// `elem_offset` is `[vert, edge, loop, face]` start offsets, updated
/// to the end offsets; non-zero final offsets re-mark types dirty,
/// exactly as upstream.
pub fn bm_mesh_elem_index_ensure_ex(
    bm: &mut BMesh,
    htype: u8,
    mut elem_offset: Option<&mut [i32; 4]>,
) {
    if elem_offset.is_none() && bm.elem_index_dirty & htype == 0 {
        return;
    }
    if htype & BM_VERT != 0 {
        let offset = elem_offset.as_ref().map_or(0, |o| o[0]);
        if bm.elem_index_dirty & BM_VERT != 0 || offset != 0 {
            for (i, v) in bm.verts.iter_mut().enumerate() {
                v.head.index = offset + i as i32;
            }
        }
    }
    if htype & BM_EDGE != 0 {
        let offset = elem_offset.as_ref().map_or(0, |o| o[1]);
        if bm.elem_index_dirty & BM_EDGE != 0 || offset != 0 {
            for (i, e) in bm.edges.iter_mut().enumerate() {
                e.head.index = offset + i as i32;
            }
        }
    }
    if htype & (BM_FACE | BM_LOOP) != 0 {
        let loop_offset = elem_offset.as_ref().map_or(0, |o| o[2]);
        let face_offset = elem_offset.as_ref().map_or(0, |o| o[3]);
        let update_face = htype & BM_FACE != 0 && bm.elem_index_dirty & BM_FACE != 0;
        let update_loop = htype & BM_LOOP != 0 && bm.elem_index_dirty & BM_LOOP != 0;
        if update_face || update_loop || loop_offset != 0 || face_offset != 0 {
            let mut index_loop = loop_offset;
            let mut index = face_offset;
            for f in 0..bm.faces.len() {
                if update_face || face_offset != 0 {
                    bm.faces[f].head.index = index;
                    index += 1;
                }
                if update_loop || loop_offset != 0 {
                    for l in bm.faces[f].loops.clone() {
                        bm.loops[l].head.index = index_loop;
                        index_loop += 1;
                    }
                }
            }
        }
    }
    bm.elem_index_dirty &= !htype;
    if let Some(offset) = elem_offset.as_deref_mut() {
        if htype & BM_VERT != 0 {
            offset[0] += bm.totvert();
            if offset[0] != bm.totvert() {
                bm.elem_index_dirty |= BM_VERT;
            }
        }
        if htype & BM_EDGE != 0 {
            offset[1] += bm.totedge();
            if offset[1] != bm.totedge() {
                bm.elem_index_dirty |= BM_EDGE;
            }
        }
        if htype & BM_LOOP != 0 {
            offset[2] += bm.totloop();
            if offset[2] != bm.totloop() {
                bm.elem_index_dirty |= BM_LOOP;
            }
        }
        if htype & BM_FACE != 0 {
            offset[3] += bm.totface();
            if offset[3] != bm.totface() {
                bm.elem_index_dirty |= BM_FACE;
            }
        }
    }
}

/// `BM_mesh_elem_index_ensure`.
pub fn bm_mesh_elem_index_ensure(bm: &mut BMesh, htype: u8) {
    bm_mesh_elem_index_ensure_ex(bm, htype, None);
}

/// `BM_mesh_elem_index_validate`: report (to stderr, as upstream) any
/// element whose index does not match iteration order while its type is
/// not marked dirty. Returns whether everything was valid. Read-only,
/// safe for assertions.
pub fn bm_mesh_elem_index_validate(
    bm: &BMesh,
    location: &str,
    func: &str,
    msg_a: &str,
    msg_b: &str,
) -> bool {
    let mut is_any_error = false;
    let checks: [(u8, &str, Vec<i32>); 3] = [
        (
            BM_VERT,
            "vert",
            bm.verts.iter().map(|v| v.head.index).collect(),
        ),
        (
            BM_EDGE,
            "edge",
            bm.edges.iter().map(|e| e.head.index).collect(),
        ),
        (
            BM_FACE,
            "face",
            bm.faces.iter().map(|f| f.head.index).collect(),
        ),
    ];
    for (flag_type, type_name, indices) in checks {
        let is_dirty = bm.elem_index_dirty & flag_type != 0;
        if is_dirty {
            continue;
        }
        for (index, &err_val) in indices.iter().enumerate() {
            if err_val != index as i32 {
                is_any_error = true;
                eprintln!(
                    "Invalid Index: at {location}, {func}, {type_name}[{index}] invalid index {err_val}, '{msg_a}', '{msg_b}'"
                );
                break;
            }
        }
    }
    !is_any_error
}

/// `BM_mesh_elem_table_check` (debug only upstream).
#[cfg(debug_assertions)]
pub fn bm_mesh_elem_table_check(bm: &BMesh) -> bool {
    if let Some(table) = &bm.vtable {
        if bm.elem_table_dirty & BM_VERT == 0
            && table.iter().enumerate().any(|(i, &v)| v != i)
        {
            return false;
        }
    }
    if let Some(table) = &bm.etable {
        if bm.elem_table_dirty & BM_EDGE == 0
            && table.iter().enumerate().any(|(i, &e)| e != i)
        {
            return false;
        }
    }
    if let Some(table) = &bm.ftable {
        if bm.elem_table_dirty & BM_FACE == 0
            && table.iter().enumerate().any(|(i, &f)| f != i)
        {
            return false;
        }
    }
    true
}

/// `BM_mesh_elem_table_ensure`: build lookup tables for types that are
/// missing or dirty, reusing capacity when it is within 2x.
pub fn bm_mesh_elem_table_ensure(bm: &mut BMesh, htype: u8) {
    debug_assert_eq!(htype & !BM_ALL_NOLOOP, 0);
    #[cfg(debug_assertions)]
    debug_assert!(bm_mesh_elem_table_check(bm));
    let needed = (((bm.vtable.is_some() && bm.elem_table_dirty & BM_VERT == 0) as u8 == 0)
        as u8
        * BM_VERT)
        | (((bm.etable.is_some() && bm.elem_table_dirty & BM_EDGE == 0) as u8 == 0) as u8
            * BM_EDGE)
        | (((bm.ftable.is_some() && bm.elem_table_dirty & BM_FACE == 0) as u8 == 0) as u8
            * BM_FACE);
    let htype_needed = needed & htype;
    if htype_needed & BM_VERT != 0 {
        if bm.vtable.is_none() || bm.totvert() > bm.vtable_tot || bm.totvert() * 2 < bm.vtable_tot
        {
            bm.vtable_tot = bm.totvert();
        }
        bm.vtable = Some((0..bm.verts.len()).collect());
    }
    if htype_needed & BM_EDGE != 0 {
        if bm.etable.is_none() || bm.totedge() > bm.etable_tot || bm.totedge() * 2 < bm.etable_tot
        {
            bm.etable_tot = bm.totedge();
        }
        bm.etable = Some((0..bm.edges.len()).collect());
    }
    if htype_needed & BM_FACE != 0 {
        if bm.ftable.is_none() || bm.totface() > bm.ftable_tot || bm.totface() * 2 < bm.ftable_tot
        {
            bm.ftable_tot = bm.totface();
        }
        bm.ftable = Some((0..bm.faces.len()).collect());
    }
    bm.elem_table_dirty &= !htype_needed;
}

/// `BM_mesh_elem_table_init`: force recalculation. Prefer
/// `bm_mesh_elem_table_ensure` to avoid a full rebuild.
pub fn bm_mesh_elem_table_init(bm: &mut BMesh, htype: u8) {
    debug_assert_eq!(htype & !BM_ALL_NOLOOP, 0);
    bm_mesh_elem_table_free(bm, BM_ALL_NOLOOP);
    bm_mesh_elem_table_ensure(bm, htype);
}

/// `BM_mesh_elem_table_free`.
pub fn bm_mesh_elem_table_free(bm: &mut BMesh, htype: u8) {
    if htype & BM_VERT != 0 {
        bm.vtable = None;
    }
    if htype & BM_EDGE != 0 {
        bm.etable = None;
    }
    if htype & BM_FACE != 0 {
        bm.ftable = None;
    }
}

/// `BM_vert_at_index_find`: nth element in iteration order.
pub fn bm_vert_at_index_find(bm: &BMesh, index: i32) -> Option<usize> {
    if index >= 0 && (index as usize) < bm.verts.len() {
        Some(index as usize)
    } else {
        None
    }
}

/// `BM_edge_at_index_find`.
pub fn bm_edge_at_index_find(bm: &BMesh, index: i32) -> Option<usize> {
    if index >= 0 && (index as usize) < bm.edges.len() {
        Some(index as usize)
    } else {
        None
    }
}

/// `BM_face_at_index_find`.
pub fn bm_face_at_index_find(bm: &BMesh, index: i32) -> Option<usize> {
    if index >= 0 && (index as usize) < bm.faces.len() {
        Some(index as usize)
    } else {
        None
    }
}

/// `BM_loop_at_index_find`: walk faces in order, counting loops.
pub fn bm_loop_at_index_find(bm: &BMesh, index: i32) -> Option<usize> {
    let mut i = index;
    for f in &bm.faces {
        if i < f.loops.len() as i32 {
            if i < 0 {
                return None;
            }
            return Some(f.loops[i as usize]);
        }
        i -= f.loops.len() as i32;
    }
    None
}

/// `BM_vert_at_index_find_or_table`: use the table when valid, else find.
pub fn bm_vert_at_index_find_or_table(bm: &BMesh, index: i32) -> Option<usize> {
    if bm.elem_table_dirty & BM_VERT == 0 {
        if let Some(table) = &bm.vtable {
            return table.get(index as usize).copied();
        }
    }
    bm_vert_at_index_find(bm, index)
}

/// `BM_edge_at_index_find_or_table`.
pub fn bm_edge_at_index_find_or_table(bm: &BMesh, index: i32) -> Option<usize> {
    if bm.elem_table_dirty & BM_EDGE == 0 {
        if let Some(table) = &bm.etable {
            return table.get(index as usize).copied();
        }
    }
    bm_edge_at_index_find(bm, index)
}

/// `BM_face_at_index_find_or_table`.
pub fn bm_face_at_index_find_or_table(bm: &BMesh, index: i32) -> Option<usize> {
    if bm.elem_table_dirty & BM_FACE == 0 {
        if let Some(table) = &bm.ftable {
            return table.get(index as usize).copied();
        }
    }
    bm_face_at_index_find(bm, index)
}

/// `BM_mesh_elem_count`.
pub fn bm_mesh_elem_count(bm: &BMesh, htype: u8) -> i32 {
    debug_assert_eq!(htype & !BM_ALL_NOLOOP, 0);
    match htype {
        BM_VERT => bm.totvert(),
        BM_EDGE => bm.totedge(),
        BM_FACE => bm.totface(),
        _ => 0,
    }
}

/// Permute `items` so the element at old index `i` moves to
/// `new_idx[i]`; returns the old->new index map. `pyptr` tokens stay in
/// place (slot `j` keeps the token previously at slot `j`), matching
/// upstream's `CD_BM_ELEM_PYPTR` special case.
fn remap_elements<T: Clone>(
    items: &mut Vec<T>,
    new_idx: &[u32],
    pyptr: impl Fn(&T) -> Option<u64>,
    set_pyptr: impl Fn(&mut T, Option<u64>),
) -> Vec<usize> {
    let old = items.clone();
    let pyptrs: Vec<Option<u64>> = old.iter().map(&pyptr).collect();
    let mut old_to_new = vec![0usize; old.len()];
    for (i, item) in old.into_iter().enumerate() {
        let new_pos = new_idx[i] as usize;
        old_to_new[i] = new_pos;
        items[new_pos] = item;
    }
    for (slot, token) in pyptrs.into_iter().enumerate() {
        set_pyptr(&mut items[slot], token);
    }
    old_to_new
}

/// `BM_mesh_remap`: reorder verts/edges/faces as indicated
/// (`idx[old_index] = new_index`; `None` means no change), fixing all
/// connectivity, selection history and the active face. Indices are not
/// rewritten, only marked dirty. Loops keep their order.
pub fn bm_mesh_remap(
    bm: &mut BMesh,
    vert_idx: Option<&[u32]>,
    edge_idx: Option<&[u32]>,
    face_idx: Option<&[u32]>,
) {
    if vert_idx.is_none() && edge_idx.is_none() && face_idx.is_none() {
        return;
    }
    let table_htype = (if vert_idx.is_some() { BM_VERT } else { 0 })
        | (if edge_idx.is_some() { BM_EDGE } else { 0 })
        | (if face_idx.is_some() { BM_FACE } else { 0 });
    bm_mesh_elem_table_ensure(bm, table_htype);

    let vmap = vert_idx.map(|idx| {
        let map = remap_elements(&mut bm.verts, idx, |v| v.pyptr, |v, t| v.pyptr = t);
        bm.elem_index_dirty |= BM_VERT;
        bm.elem_table_dirty |= BM_VERT;
        map
    });
    let emap = edge_idx.map(|idx| {
        let map = remap_elements(&mut bm.edges, idx, |e| e.pyptr, |e, t| e.pyptr = t);
        bm.elem_index_dirty |= BM_EDGE;
        bm.elem_table_dirty |= BM_EDGE;
        map
    });
    let fmap = face_idx.map(|idx| {
        let map = remap_elements(&mut bm.faces, idx, |f| f.pyptr, |f, t| f.pyptr = t);
        bm.elem_index_dirty |= BM_FACE | BM_LOOP;
        bm.elem_table_dirty |= BM_FACE;
        map
    });

    // Fix connectivity indices.
    if let Some(emap) = &emap {
        for v in &mut bm.verts {
            if let Some(e) = v.e {
                v.e = Some(emap[e]);
            }
        }
    }
    if vmap.is_some() || emap.is_some() {
        for e in &mut bm.edges {
            if let Some(vmap) = &vmap {
                e.v1 = vmap[e.v1];
                e.v2 = vmap[e.v2];
            }
        }
    }
    for l in &mut bm.loops {
        if let Some(vmap) = &vmap {
            l.v = vmap[l.v];
        }
        if let Some(emap) = &emap {
            l.e = emap[l.e];
        }
        if let Some(fmap) = &fmap {
            l.f = fmap[l.f];
        }
    }
    if let Some(fmap) = &fmap {
        // Face loop lists travel with the faces; loop->face fixed above.
        let _ = fmap;
    }
    // Selection history.
    for ese in &mut bm.selected {
        ese.index = match ese.htype {
            BM_VERT => vmap.as_ref().map_or(ese.index, |m| m[ese.index]),
            BM_EDGE => emap.as_ref().map_or(ese.index, |m| m[ese.index]),
            BM_FACE => fmap.as_ref().map_or(ese.index, |m| m[ese.index]),
            _ => ese.index,
        };
    }
    if let (Some(fmap), Some(act)) = (&fmap, bm.act_face) {
        bm.act_face = Some(fmap[act]);
    }
}

/// Which element pools to rebuild into (`BM_mesh_rebuild` destination
/// pool pointers; `true` = new pool supplied).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMRebuildPools {
    pub verts: bool,
    pub edges: bool,
    pub loops: bool,
    pub faces: bool,
}

/// `BM_mesh_rebuild`: copy elements into new storage (needed for
/// resizing elements when toggling tool flags, or packing fragmented
/// meshes). Element order and indices are preserved; tool-flag layers
/// are re-zeroed when `params.use_toolflags`. Existing lookup tables
/// are kept valid.
pub fn bm_mesh_rebuild(bm: &mut BMesh, params: &BMeshCreateParams, pools: BMRebuildPools) {
    let use_toolflags = params.use_toolflags;
    if pools.verts {
        let mut verts = bm.verts.clone();
        for (i, v) in verts.iter_mut().enumerate() {
            v.head.index = i as i32;
            if use_toolflags {
                v.oflags = if bm.totflags > 0 {
                    Some(vec![0; bm.totflags as usize])
                } else {
                    None
                };
            }
        }
        bm.verts = verts;
        if bm.vtable.is_some() {
            bm.vtable = Some((0..bm.verts.len()).collect());
            bm.vtable_tot = bm.totvert();
            bm.elem_table_dirty &= !BM_VERT;
        }
    }
    if pools.edges {
        let mut edges = bm.edges.clone();
        for (i, e) in edges.iter_mut().enumerate() {
            e.head.index = i as i32;
            if use_toolflags {
                e.oflags = if bm.totflags > 0 {
                    Some(vec![0; bm.totflags as usize])
                } else {
                    None
                };
            }
        }
        bm.edges = edges;
        if bm.etable.is_some() {
            bm.etable = Some((0..bm.edges.len()).collect());
            bm.etable_tot = bm.totedge();
            bm.elem_table_dirty &= !BM_EDGE;
        }
    }
    if pools.loops || pools.faces {
        if pools.faces {
            let mut faces = bm.faces.clone();
            for (i, f) in faces.iter_mut().enumerate() {
                f.head.index = i as i32;
                if use_toolflags {
                    f.oflags = if bm.totflags > 0 {
                        Some(vec![0; bm.totflags as usize])
                    } else {
                        None
                    };
                }
            }
            bm.faces = faces;
            if bm.ftable.is_some() {
                bm.ftable = Some((0..bm.faces.len()).collect());
                bm.ftable_tot = bm.totface();
                bm.elem_table_dirty &= !BM_FACE;
            }
        }
        if pools.loops {
            let mut loops = bm.loops.clone();
            let mut index_loop = 0;
            for f in 0..bm.faces.len() {
                for l in bm.faces[f].loops.clone() {
                    loops[l].head.index = index_loop;
                    index_loop += 1;
                }
            }
            bm.loops = loops;
        }
    }
}

/// `BM_mesh_toolflags_set`: re-allocate mesh data with/without tool
/// flags via rebuild.
pub fn bm_mesh_toolflags_set(bm: &mut BMesh, use_toolflags: bool) {
    if bm.use_toolflags == use_toolflags {
        return;
    }
    if !use_toolflags {
        bm_mesh_elem_toolflags_clear(bm);
    }
    let params = BMeshCreateParams { use_toolflags };
    bm_mesh_rebuild(
        bm,
        &params,
        BMRebuildPools {
            verts: true,
            edges: true,
            loops: false,
            faces: true,
        },
    );
    bm.use_toolflags = use_toolflags;
}

/* ------------------------------------------------------------------ */
/* Vertex coordinate access.                                          */

/// `BM_mesh_vert_coords_get`.
pub fn bm_mesh_vert_coords_get(bm: &BMesh, positions: &mut [Float3]) {
    for (dst, v) in positions.iter_mut().zip(&bm.verts) {
        *dst = v.co;
    }
}

/// `BM_mesh_vert_normals_get`.
pub fn bm_mesh_vert_normals_get(bm: &BMesh, normals: &mut [Float3]) {
    for (dst, v) in normals.iter_mut().zip(&bm.verts) {
        *dst = v.no;
    }
}

/// `BM_mesh_vert_coords_alloc`.
pub fn bm_mesh_vert_coords_alloc(bm: &BMesh) -> Vec<Float3> {
    bm.verts.iter().map(|v| v.co).collect()
}

/// `BM_mesh_vert_coords_apply`.
pub fn bm_mesh_vert_coords_apply(bm: &mut BMesh, vert_coords: &[Float3]) {
    for (v, co) in bm.verts.iter_mut().zip(vert_coords) {
        v.co = *co;
    }
}

/// `BM_mesh_vert_coords_apply_with_mat4` (`mul_v3_m4v3`, column-major).
pub fn bm_mesh_vert_coords_apply_with_mat4(
    bm: &mut BMesh,
    vert_coords: &[Float3],
    transform: &Float4x4,
) {
    for (v, co) in bm.verts.iter_mut().zip(vert_coords) {
        let [x, y, z] = *co;
        let m = transform;
        v.co = [
            m[0][0] * x + m[1][0] * y + m[2][0] * z + m[3][0],
            m[0][1] * x + m[1][1] * y + m[2][1] * z + m[3][1],
            m[0][2] * x + m[1][2] * y + m[2][2] * z + m[3][2],
        ];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle() -> BMesh {
        let mut bm = bm_mesh_create(
            &BM_MESH_ALLOCSIZE_DEFAULT,
            &BMeshCreateParams {
                use_toolflags: false,
            },
        );
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            bm.verts.push(BMVert {
                co,
                ..Default::default()
            });
        }
        for (v1, v2) in [(0, 1), (1, 2), (2, 0)] {
            bm.edges.push(BMEdge {
                v1,
                v2,
                ..Default::default()
            });
        }
        for (v, e) in [(0, 0), (1, 1), (2, 2)] {
            bm.loops.push(BMLoop {
                v,
                e,
                f: 0,
                ..Default::default()
            });
        }
        bm.faces.push(BMFace {
            loops: vec![0, 1, 2],
            ..Default::default()
        });
        bm.elem_index_dirty = BM_ALL;
        bm.elem_table_dirty = BM_ALL_NOLOOP;
        bm
    }

    #[test]
    fn index_ensure_and_validate() {
        let mut bm = triangle();
        bm_mesh_elem_index_ensure(&mut bm, BM_ALL);
        assert_eq!(bm.elem_index_dirty, 0);
        assert_eq!(bm.verts[2].head.index, 2);
        assert_eq!(bm.loops[2].head.index, 2);
        assert!(bm_mesh_elem_index_validate(&bm, "test", "fn", "a", "b"));
        bm.verts[1].head.index = 7;
        assert!(!bm_mesh_elem_index_validate(&bm, "test", "fn", "a", "b"));
        // With an offset, indices shift and the type re-marks dirty.
        let mut offset = [10, 0, 0, 0];
        bm.elem_index_dirty |= BM_VERT;
        bm_mesh_elem_index_ensure_ex(&mut bm, BM_VERT, Some(&mut offset));
        assert_eq!(bm.verts[0].head.index, 10);
        assert_eq!(offset[0], 13);
        assert!(bm.elem_index_dirty & BM_VERT != 0);
    }

    #[test]
    fn table_ensure_find_and_count() {
        let mut bm = triangle();
        bm_mesh_elem_table_ensure(&mut bm, BM_ALL_NOLOOP);
        assert_eq!(bm.elem_table_dirty, 0);
        assert_eq!(bm_vert_at_index_find_or_table(&bm, 2), Some(2));
        assert_eq!(bm_vert_at_index_find_or_table(&bm, 9), None);
        assert_eq!(bm_loop_at_index_find(&bm, 1), Some(1));
        assert_eq!(bm_loop_at_index_find(&bm, 3), None);
        assert_eq!(bm_mesh_elem_count(&bm, BM_FACE), 1);
        bm_mesh_elem_table_free(&mut bm, BM_VERT);
        assert!(bm.vtable.is_none());
        assert_eq!(bm_vert_at_index_find(&bm, 1), Some(1));
    }

    #[test]
    fn remap_reverses_verts_keeps_pyptr_in_place() {
        let mut bm = triangle();
        bm.verts[0].pyptr = Some(100);
        bm.verts[2].pyptr = Some(102);
        bm.selected.push(BMEditSelection {
            htype: BM_VERT,
            index: 0,
        });
        bm_mesh_remap(&mut bm, Some(&[2, 1, 0]), None, None);
        // Vert formerly 0 (co origin) is now at slot 2.
        assert_eq!(bm.verts[2].co, [0.0, 0.0, 0.0]);
        assert_eq!(bm.verts[0].co, [0.0, 1.0, 0.0]);
        // Pyptr tokens stayed with their slots.
        assert_eq!(bm.verts[0].pyptr, Some(100));
        assert_eq!(bm.verts[2].pyptr, Some(102));
        // Connectivity and history followed the elements.
        assert_eq!(bm.edges[0].v1, 2);
        assert_eq!(bm.edges[0].v2, 1);
        assert_eq!(bm.selected[0].index, 2);
        assert!(bm.elem_index_dirty & BM_VERT != 0);
    }

    #[test]
    fn toolflags_toggle_and_clear_preserves_handle() {
        let mut bm = triangle();
        bm.py_handle = Some(42);
        bm_mesh_toolflags_set(&mut bm, true);
        assert!(bm.use_toolflags);
        bm_mesh_elem_toolflags_ensure(&mut bm);
        assert_eq!(bm.totflags, 1);
        assert!(bm.verts[0].oflags.is_some());
        bm_mesh_toolflags_set(&mut bm, false);
        assert!(!bm.use_toolflags);
        assert!(bm.verts[0].oflags.is_none());
        bm_mesh_clear(&mut bm);
        assert_eq!(bm.totvert(), 0);
        assert_eq!(bm.py_handle, Some(42));
    }

    #[test]
    fn edit_end_normals_and_coords() {
        let mut bm = triangle();
        bm.selected.push(BMEditSelection {
            htype: BM_FACE,
            index: 0,
        });
        bmesh_edit_begin(&mut bm, BMOpTypeFlag::NORMALS_CALC);
        bmesh_edit_end(
            &mut bm,
            BMOpTypeFlag::NORMALS_CALC | BMOpTypeFlag::INVALIDATE_CLNOR_ALL,
        );
        assert_eq!(bm.faces[0].no, [0.0, 0.0, 1.0]);
        assert_eq!(bm.selected.len(), 1, "history preserved without validate");
        assert!(bm.spacearr_dirty & BM_SPACEARR_DIRTY_ALL != 0);
        let coords = bm_mesh_vert_coords_alloc(&bm);
        bm_mesh_vert_coords_apply(&mut bm, &coords);
        assert_eq!(bm.verts[1].co, [1.0, 0.0, 0.0]);
    }
}
