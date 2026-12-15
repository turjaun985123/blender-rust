//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh.hh`
//! (commit 7d892b4e). Write-only conversion: tests are written but not run.
//!
//! Mesh-level BMesh API declarations. Element types come from
//! `bmesh_class.hh`; minimal index-addressed local copies keep this file
//! self-contained. Functions whose bodies live in `bmesh_mesh.cc` are
//! implemented here in miniature where that is short (creation, tables,
//! coordinate access); the full port is `bmesh_mesh_cc.rs`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 219;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL: u8 = BM_VERT | BM_EDGE | BM_LOOP | BM_FACE;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;

pub type Float3 = [f32; 3];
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
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub head: BMHeader,
    pub loops: Vec<usize>,
    pub no: Float3,
    pub mat_nr: i16,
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

/// `BM_mesh_create`: allocate a new empty BMesh. The alloc template only
/// sizes upstream mempools; here it pre-reserves vector capacity.
pub fn bm_mesh_create(allocsize: &BMAllocTemplate, params: &BMeshCreateParams) -> BMesh {
    let mut bm = BMesh {
        use_toolflags: params.use_toolflags,
        ..Default::default()
    };
    bm.verts.reserve(allocsize.totvert.max(0) as usize);
    bm.edges.reserve(allocsize.totedge.max(0) as usize);
    bm.loops.reserve(allocsize.totloop.max(0) as usize);
    bm.faces.reserve(allocsize.totface.max(0) as usize);
    bm
}

/// `BM_mesh_elem_toolflags_ensure`: give every element a zeroed tool-flag
/// layer. Requires `use_toolflags`, as upstream asserts.
pub fn bm_mesh_elem_toolflags_ensure(bm: &mut BMesh) {
    debug_assert!(bm.use_toolflags);
    let already = bm.verts.iter().all(|v| v.oflags.is_some())
        && bm.edges.iter().all(|e| e.oflags.is_some())
        && bm.faces.iter().all(|f| f.oflags.is_some())
        && bm.totflags > 0;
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

/// `BM_mesh_data_free`: drop all mesh data but keep the struct usable.
pub fn bm_mesh_data_free(bm: &mut BMesh) {
    bm.verts.clear();
    bm.edges.clear();
    bm.loops.clear();
    bm.faces.clear();
    bm.vtable = None;
    bm.etable = None;
    bm.ftable = None;
    bm_mesh_elem_toolflags_clear(bm);
    bm.act_face = None;
    bm.totvertsel = 0;
    bm.totedgesel = 0;
    bm.totfacesel = 0;
}

/// `BM_mesh_clear`: free data and reinitialise, keeping `use_toolflags`.
pub fn bm_mesh_clear(bm: &mut BMesh) {
    let use_toolflags = bm.use_toolflags;
    *bm = bm_mesh_create(
        &BM_MESH_ALLOCSIZE_DEFAULT,
        &BMeshCreateParams { use_toolflags },
    );
}

/// `BM_mesh_free`: consume the mesh (upstream also invalidates the Python
/// handle; there is none in this model).
pub fn bm_mesh_free(mut bm: BMesh) {
    bm_mesh_data_free(&mut bm);
}

/// `BM_mesh_elem_table_ensure` (miniature): build lookup tables for the
/// requested types when missing or dirty.
pub fn bm_mesh_elem_table_ensure(bm: &mut BMesh, htype: u8) {
    debug_assert_eq!(htype & !BM_ALL_NOLOOP, 0);
    if htype & BM_VERT != 0 && (bm.vtable.is_none() || bm.elem_table_dirty & BM_VERT != 0) {
        bm.vtable = Some((0..bm.verts.len()).collect());
        bm.elem_table_dirty &= !BM_VERT;
    }
    if htype & BM_EDGE != 0 && (bm.etable.is_none() || bm.elem_table_dirty & BM_EDGE != 0) {
        bm.etable = Some((0..bm.edges.len()).collect());
        bm.elem_table_dirty &= !BM_EDGE;
    }
    if htype & BM_FACE != 0 && (bm.ftable.is_none() || bm.elem_table_dirty & BM_FACE != 0) {
        bm.ftable = Some((0..bm.faces.len()).collect());
        bm.elem_table_dirty &= !BM_FACE;
    }
}

/// `BM_vert_at_index` (inline upstream): table lookup with the same
/// preconditions asserted.
pub fn bm_vert_at_index(bm: &BMesh, index: i32) -> usize {
    debug_assert!(index >= 0 && index < bm.totvert());
    debug_assert_eq!(bm.elem_table_dirty & BM_VERT, 0);
    bm.vtable.as_ref().expect("vtable ensured")[index as usize]
}

/// `BM_edge_at_index`.
pub fn bm_edge_at_index(bm: &BMesh, index: i32) -> usize {
    debug_assert!(index >= 0 && index < bm.totedge());
    debug_assert_eq!(bm.elem_table_dirty & BM_EDGE, 0);
    bm.etable.as_ref().expect("etable ensured")[index as usize]
}

/// `BM_face_at_index`.
pub fn bm_face_at_index(bm: &BMesh, index: i32) -> usize {
    debug_assert!(index >= 0 && index < bm.totface());
    debug_assert_eq!(bm.elem_table_dirty & BM_FACE, 0);
    bm.ftable.as_ref().expect("ftable ensured")[index as usize]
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

/// `BM_mesh_vert_coords_apply_with_mat4` (`mul_v3_m4v3`).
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

    #[test]
    fn create_table_and_coords() {
        let mut bm = bm_mesh_create(
            &BM_MESH_ALLOCSIZE_DEFAULT,
            &BMeshCreateParams {
                use_toolflags: true,
            },
        );
        bm.verts.push(BMVert {
            co: [1.0, 2.0, 3.0],
            ..Default::default()
        });
        bm.verts.push(BMVert {
            co: [4.0, 5.0, 6.0],
            ..Default::default()
        });
        bm_mesh_elem_toolflags_ensure(&mut bm);
        assert_eq!(bm.totflags, 1);
        assert_eq!(bm.verts[0].oflags.as_deref(), Some(&[0][..]));
        bm_mesh_elem_table_ensure(&mut bm, BM_VERT);
        assert_eq!(bm_vert_at_index(&bm, 1), 1);
        assert_eq!(bm_mesh_elem_count(&bm, BM_VERT), 2);
        assert_eq!(bm_mesh_vert_coords_alloc(&bm)[1], [4.0, 5.0, 6.0]);
        let identity: Float4x4 = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [10.0, 0.0, 0.0, 1.0],
        ];
        let coords = bm_mesh_vert_coords_alloc(&bm);
        bm_mesh_vert_coords_apply_with_mat4(&mut bm, &coords, &identity);
        assert_eq!(bm.verts[0].co, [11.0, 2.0, 3.0]);
        bm_mesh_clear(&mut bm);
        assert_eq!(bm.totvert(), 0);
        assert!(bm.use_toolflags);
    }

    #[test]
    fn alloc_template_from_counts() {
        let a = BMAllocTemplate::from_mesh_counts(1, 2, 3, 4);
        let b = BMAllocTemplate::from_mesh_counts(10, 20, 30, 40);
        assert_eq!(
            BMAllocTemplate::from_two_mesh_counts(a, b),
            BMAllocTemplate {
                totvert: 11,
                totedge: 22,
                totloop: 33,
                totface: 44
            }
        );
    }
}
