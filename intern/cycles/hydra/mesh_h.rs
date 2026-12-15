//! Rust port of `intern/cycles/hydra/mesh.h`: declaration of the mesh
//! rprim, holding cached topology and triangulation primitive params.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/mesh.h";
pub const ORIGINAL_LINES: u32 = 44;
pub const STATUS: &str = "written-partial: HdMesh/HdMeshUtil/HdMeshTopology and Cycles Mesh are stand-ins";

pub const PRIM_TYPE: &str = "mesh";
pub const CYCLES_GEOMETRY: &str = "Mesh";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshDirty {
    pub points: bool, pub normals: bool, pub primvar: bool,
    pub topology: bool, pub display_style: bool, pub subdiv_tags: bool,
    pub material_id: bool,
}
impl MeshDirty {
    pub const INITIAL: Self = Self { points: true, normals: true, primvar: true,
        topology: true, display_style: true, subdiv_tags: true, material_id: true };
    pub const CLEAN: Self = Self { points: false, normals: false, primvar: false,
        topology: false, display_style: false, subdiv_tags: false, material_id: false };
    /// Propagation rules from the .cpp.
    pub fn propagated(mut self) -> Self {
        if self.material_id { self.topology = true; } // subset shaders
        if self.topology || self.display_style || self.subdiv_tags {
            self.topology = true; self.display_style = true; self.subdiv_tags = true;
        }
        if self.topology {
            self.points = true; self.normals = true; self.primvar = true;
        }
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MeshTopologyCache {
    pub scheme: String,
    pub orientation: String,
    pub face_vertex_counts: Vec<i32>,
    pub face_vertex_indices: Vec<i32>,
    pub hole_indices: Vec<i32>,
    pub refine_level: i32,
}
impl MeshTopologyCache {
    pub fn num_faces(&self) -> usize { self.face_vertex_counts.len() }
    pub fn num_corners(&self) -> usize {
        self.face_vertex_counts.iter().map(|&c| c.max(0) as usize).sum()
    }
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesMesh {
    pub id: String,
    pub topology: MeshTopologyCache,
    pub primitive_params: Vec<i32>,
    pub dirty: MeshDirty,
    pub finalized: bool,
}
impl HdCyclesMesh {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), dirty: MeshDirty::INITIAL, ..Default::default() }
    }
    pub fn initial_dirty_bits_mask(&self) -> MeshDirty { MeshDirty::INITIAL }
    pub fn propagate_dirty_bits(&self, bits: MeshDirty) -> MeshDirty { bits.propagated() }
    pub fn finalize(&mut self) {
        self.topology = MeshTopologyCache::default();
        self.primitive_params.clear();
        self.finalized = true;
    }
    pub fn populate_steps(&self, bits: MeshDirty) -> Vec<&'static str> {
        let mut s = Vec::new();
        if bits.topology { s.push("topology"); }
        if bits.points { s.push("points"); }
        if bits.normals { s.push("normals"); }
        if bits.primvar { s.push("primvars"); }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_dirties_topology_chain() {
        let bits = MeshDirty { material_id: true, ..MeshDirty::CLEAN }.propagated();
        assert!(bits.topology && bits.points && bits.normals && bits.primvar);
        assert!(bits.display_style && bits.subdiv_tags);
    }
}
