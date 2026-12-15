//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_mesh_partial_update.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Cached vertex/face sets for partial normal/tessellation updates.
//! Elements are indices into the mesh's vertex/face arrays (upstream
//! stores `BMVert *`/`BMFace *`); creation lives in the `.cc` port.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_partial_update.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Which kinds of data a partial update must regenerate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmPartialUpdateParams {
    pub do_normals: bool,
    pub do_tessellate: bool,
}

impl BmPartialUpdateParams {
    pub fn new(do_normals: bool, do_tessellate: bool) -> Self {
        Self { do_normals, do_tessellate }
    }
    /// Whether any face collection work is needed at all.
    pub fn needs_faces(self) -> bool {
        self.do_normals || self.do_tessellate
    }
}

/// Cached data to speed up partial updates. Create once and reuse across
/// updates (e.g. while transforming); creating it for a single update is
/// not worthwhile. `params` records the creation parameters so invalid
/// reuse can be asserted by consumers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BmPartialUpdate {
    /// Vertex indices whose normals must be recomputed (normals only).
    pub verts: Vec<usize>,
    /// Face indices to re-tessellate / whose normals must be recomputed.
    pub faces: Vec<usize>,
    pub params: BmPartialUpdateParams,
}

impl BmPartialUpdate {
    pub fn new(params: BmPartialUpdateParams) -> Self {
        Self { verts: Vec::new(), faces: Vec::new(), params }
    }
    pub fn is_empty(&self) -> bool {
        self.verts.is_empty() && self.faces.is_empty()
    }
}

/// Upstream `BM_mesh_partial_destroy`: explicit free. In Rust, dropping
/// the value is the destroy; this exists for call-site parity.
pub fn bm_mesh_partial_destroy(info: BmPartialUpdate) {
    drop(info);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_and_destroy() {
        let p = BmPartialUpdateParams::new(true, false);
        assert!(p.needs_faces());
        assert!(!BmPartialUpdateParams::default().needs_faces());
        let mut info = BmPartialUpdate::new(p);
        assert!(info.is_empty());
        info.faces.push(3);
        assert!(!info.is_empty());
        bm_mesh_partial_destroy(info);
    }
}
