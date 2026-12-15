//! Draw batch-cache interface declarations.
//!
//! Self-contained Rust stand-in for the upstream header: every declared
//! entry point is represented either as a typed request recorded by
//! [`CacheRegistry`] or as a plain data description. No GPU object is
//! created here; callers in the sibling implementation modules own the
//! actual extraction and record uploads themselves.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl.hh";
pub const ORIGINAL_LINES: u32 = 362;
pub const STATUS: &str = "written-partial: declarations and flag constants converted; \
    opaque upstream types are id stand-ins and no function is linked to a real cache";

/// Opaque identifier standing in for any upstream data-block pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DataId(pub u64);

impl DataId {
    pub const NONE: Self = Self(0);
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
}

/// Which geometry family a cache belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CacheKind {
    Curve,
    Mesh,
    Lattice,
    Particles,
    Curves,
    PointCloud,
    GSplat,
    Volume,
    GreasePencil,
}

impl CacheKind {
    pub const ALL: [Self; 9] = [
        Self::Curve,
        Self::Mesh,
        Self::Lattice,
        Self::Particles,
        Self::Curves,
        Self::PointCloud,
        Self::GSplat,
        Self::Volume,
        Self::GreasePencil,
    ];
    /// Families that expose a validate entry point upstream.
    pub fn has_validate(self) -> bool {
        !matches!(self, Self::Particles)
    }
    /// Families whose stale shading data is collected by `free_old`.
    pub fn has_free_old(self) -> bool {
        matches!(
            self,
            Self::Mesh | Self::Curves | Self::PointCloud | Self::GSplat
        )
    }
}

/// Dirty-tag mode. Upstream passes a small integer (an `i8` enum for
/// meshes); the numeric value is preserved verbatim.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DirtyMode(pub i32);

impl DirtyMode {
    pub const ALL: Self = Self(0);
}

/// Mesh dirty mode, kept as the upstream `i8` width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MeshBatchDirtyMode(pub i8);

/// A batch handle: which cache produced it plus a slot index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BatchHandle {
    pub owner: DataId,
    pub kind: CacheKind,
    pub slot: u32,
}

/// Vertex-buffer handle, analogous to [`BatchHandle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VertBufHandle {
    pub owner: DataId,
    pub kind: CacheKind,
    pub slot: u32,
}

/// Bottom-level acceleration-structure handle (mesh surface BLAS).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BottomLevelAsHandle {
    pub owner: DataId,
}

/// One recorded call against the interface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CacheCall {
    DirtyTag {
        kind: CacheKind,
        id: DataId,
        mode: DirtyMode,
    },
    Validate {
        kind: CacheKind,
        id: DataId,
    },
    Free {
        kind: CacheKind,
        id: DataId,
    },
    FreeOld {
        kind: Option<CacheKind>,
        id: DataId,
        ctime: i32,
    },
    CreateRequested {
        kind: CacheKind,
        object: DataId,
    },
    GetBatch {
        kind: CacheKind,
        id: DataId,
        what: &'static str,
    },
    WireData {
        vert_len: i32,
    },
}

/// Records interface calls instead of touching real caches. The sibling
/// modules can be driven through this in tests and tooling.
#[derive(Clone, Debug, Default)]
pub struct CacheRegistry {
    pub calls: Vec<CacheCall>,
    next_slot: u32,
}

impl CacheRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn slot(&mut self) -> u32 {
        let s = self.next_slot;
        self.next_slot += 1;
        s
    }

    pub fn dirty_tag(&mut self, kind: CacheKind, id: DataId, mode: DirtyMode) {
        if !id.is_none() {
            self.calls.push(CacheCall::DirtyTag { kind, id, mode });
        }
    }

    pub fn validate(&mut self, kind: CacheKind, id: DataId) {
        if kind.has_validate() && !id.is_none() {
            self.calls.push(CacheCall::Validate { kind, id });
        }
    }

    pub fn free(&mut self, kind: CacheKind, id: DataId) {
        if !id.is_none() {
            self.calls.push(CacheCall::Free { kind, id });
        }
    }

    /// Object-level garbage collection of stale caches.
    pub fn batch_cache_free_old(&mut self, object: DataId, ctime: i32) {
        self.calls.push(CacheCall::FreeOld {
            kind: None,
            id: object,
            ctime,
        });
    }

    pub fn free_old(&mut self, kind: CacheKind, id: DataId, ctime: i32) {
        if kind.has_free_old() {
            self.calls.push(CacheCall::FreeOld {
                kind: Some(kind),
                id,
                ctime,
            });
        }
    }

    pub fn create_requested(&mut self, kind: CacheKind, object: DataId) {
        self.calls.push(CacheCall::CreateRequested { kind, object });
    }

    pub fn get_batch(&mut self, kind: CacheKind, id: DataId, what: &'static str) -> BatchHandle {
        self.calls.push(CacheCall::GetBatch { kind, id, what });
        BatchHandle {
            owner: id,
            kind,
            slot: self.slot(),
        }
    }

    pub fn get_vert_buf(
        &mut self,
        kind: CacheKind,
        id: DataId,
        what: &'static str,
    ) -> VertBufHandle {
        self.calls.push(CacheCall::GetBatch { kind, id, what });
        VertBufHandle {
            owner: id,
            kind,
            slot: self.slot(),
        }
    }

    pub fn vertbuf_create_wiredata(&mut self, vert_len: i32) {
        self.calls.push(CacheCall::WireData { vert_len });
    }

    pub fn calls_for(&self, kind: CacheKind) -> usize {
        self.calls
            .iter()
            .filter(|c| match c {
                CacheCall::DirtyTag { kind: k, .. }
                | CacheCall::Validate { kind: k, .. }
                | CacheCall::Free { kind: k, .. }
                | CacheCall::CreateRequested { kind: k, .. }
                | CacheCall::GetBatch { kind: k, .. } => *k == kind,
                CacheCall::FreeOld { kind: k, .. } => *k == Some(kind),
                CacheCall::WireData { .. } => false,
            })
            .count()
    }
}

// Edit-mesh per-vertex/edge byte flags. Values verified against the
// header; note the grease-pencil handle flag deliberately lives far
// outside the byte range because that path uses a wider format.
pub const VFLAG_VERT_ACTIVE: u32 = 1 << 0;
pub const VFLAG_VERT_SELECTED: u32 = 1 << 1;
pub const VFLAG_VERT_SELECTED_BEZT_HANDLE: u32 = 1 << 2;
pub const VFLAG_EDGE_ACTIVE: u32 = 1 << 3;
pub const VFLAG_EDGE_SELECTED: u32 = 1 << 4;
pub const VFLAG_EDGE_SEAM: u32 = 1 << 5;
pub const VFLAG_EDGE_SHARP: u32 = 1 << 6;
pub const VFLAG_EDGE_FREESTYLE: u32 = 1 << 7;
pub const VFLAG_VERT_GPENCIL_BEZT_HANDLE: u32 = 1 << 30;

// Edit-mesh per-face / UV byte flags.
pub const VFLAG_FACE_ACTIVE: u32 = 1 << 0;
pub const VFLAG_FACE_SELECTED: u32 = 1 << 1;
pub const VFLAG_FACE_FREESTYLE: u32 = 1 << 2;
pub const VFLAG_VERT_UV_SELECT: u32 = 1 << 3;
pub const VFLAG_VERT_UV_PINNED: u32 = 1 << 4;
pub const VFLAG_EDGE_UV_SELECT: u32 = 1 << 5;
pub const VFLAG_FACE_UV_ACTIVE: u32 = 1 << 6;
pub const VFLAG_FACE_UV_SELECT: u32 = 1 << 7;

/// True when a flag word fits the byte-sized edit-mesh attribute.
pub fn fits_byte_flag(flags: u32) -> bool {
    flags & !0xff == 0
}

/// Names of the mesh batches reachable through the interface, grouped
/// the way the header groups them. Used by tooling and tests to check
/// coverage of the mesh implementation module.
pub const MESH_BATCH_GETTERS: &[&str] = &[
    "all_verts",
    "paint_overlay_verts",
    "all_edges",
    "loose_edges",
    "edge_detection",
    "surface",
    "paint_overlay_surface",
    "paint_overlay_edges",
    "surface_shaded",
    "surface_texpaint",
    "surface_texpaint_single",
    "surface_vertpaint",
    "surface_sculpt",
    "surface_weights",
    "sculpt_overlays",
    "surface_viewer_attribute",
    "surface_blas",
    "edit_triangles",
    "edit_vertices",
    "edit_edges",
    "edit_vert_normals",
    "edit_loop_normals",
    "edit_facedots",
    "edit_skin_roots",
    "triangles_with_select_id",
    "facedots_with_select_id",
    "edges_with_select_id",
    "verts_with_select_id",
    "wireframes_face",
    "edituv_faces_stretch_area",
    "edituv_faces_stretch_angle",
    "edituv_faces",
    "edituv_wireframe",
    "edituv_edges",
    "edituv_verts",
    "edituv_facedots",
    "uv_faces",
    "all_uv_wireframe",
    "uv_wireframe",
    "edit_mesh_analysis",
];

pub const CURVE_BATCH_GETTERS: &[&str] = &[
    "wire_edge",
    "wire_edge_viewer_attribute",
    "normal_edge",
    "edit_edges",
    "edit_verts",
];

pub const CURVES_BATCH_GETTERS: &[&str] = &[
    "edit_points",
    "sculpt_curves_cage",
    "edit_curves_handles",
    "edit_curves_lines",
];

pub const PARTICLE_BATCH_GETTERS: &[&str] = &[
    "hair",
    "dots",
    "edit_strands",
    "edit_inner_points",
    "edit_tip_points",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_values() {
        assert_eq!(VFLAG_VERT_ACTIVE, 1);
        assert_eq!(VFLAG_EDGE_FREESTYLE, 128);
        assert_eq!(VFLAG_VERT_GPENCIL_BEZT_HANDLE, 1 << 30);
        assert!(fits_byte_flag(VFLAG_FACE_UV_SELECT | VFLAG_FACE_ACTIVE));
        assert!(!fits_byte_flag(VFLAG_VERT_GPENCIL_BEZT_HANDLE));
    }

    #[test]
    fn registry_records_and_filters() {
        let mut r = CacheRegistry::new();
        let id = DataId(7);
        r.dirty_tag(CacheKind::Mesh, id, DirtyMode::ALL);
        r.validate(CacheKind::Particles, id); // no validate upstream
        r.validate(CacheKind::Curves, id);
        r.free_old(CacheKind::Volume, id, 3); // no free_old upstream
        r.free_old(CacheKind::Mesh, id, 3);
        r.batch_cache_free_old(id, 3);
        assert_eq!(r.calls_for(CacheKind::Mesh), 2);
        assert_eq!(r.calls_for(CacheKind::Particles), 0);
        let b = r.get_batch(CacheKind::Lattice, id, "all_edges");
        assert_eq!(b.kind, CacheKind::Lattice);
    }

    #[test]
    fn getter_tables_have_no_duplicates() {
        for table in [
            MESH_BATCH_GETTERS,
            CURVE_BATCH_GETTERS,
            CURVES_BATCH_GETTERS,
            PARTICLE_BATCH_GETTERS,
        ] {
            let mut v: Vec<_> = table.to_vec();
            v.sort_unstable();
            v.dedup();
            assert_eq!(v.len(), table.len());
        }
    }
}
