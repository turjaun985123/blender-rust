//! Rust port of upstream `source/blender/bmesh/operators/bmo_bevel.cc`.
//! Status: written (written, unverified; no build run).
//! Wrapper around the bevel engine (`BM_mesh_bevel`, bmesh_tools): read
//! slots, tag input verts plus manifold input edges (and their verts),
//! delegate, collect tagged output. Non-positive offset is a no-op.
//! Custom profile / weight-layer offsets pass through opaquely.
//! No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_bevel.cc";
pub const ORIGINAL_LINES: u32 = 96;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct VertId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct EdgeId(pub usize);
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct FaceId(pub usize);

#[derive(Clone, Debug)]
pub struct BevelParams {
    pub offset: f32, pub offset_type: i32, pub profile_type: i32,
    pub segments: i32, pub affect_type: i32, pub profile: f32,
    pub clamp_overlap: bool, pub material: i32, pub loop_slide: bool,
    pub mark_seam: bool, pub mark_sharp: bool, pub harden_normals: bool,
    pub face_strength_mode: i32, pub miter_outer: i32, pub miter_inner: i32,
    pub spread: f32,
    /// Opaque handle to a custom curve profile, if supplied.
    pub custom_profile: Option<usize>,
    pub vmesh_method: i32,
    /// Custom-data offsets of `bevel_weight_vert` / `bevel_weight_edge`
    /// (-1 when absent), resolved by the caller as upstream does.
    pub bevel_weight_vert_offset: i32, pub bevel_weight_edge_offset: i32,
}
impl Default for BevelParams {
    fn default() -> Self { Self { offset: 0.0, offset_type: 0, profile_type: 0,
        segments: 1, affect_type: 0, profile: 0.5, clamp_overlap: true,
        material: -1, loop_slide: true, mark_seam: false, mark_sharp: false,
        harden_normals: false, face_strength_mode: 0, miter_outer: 0,
        miter_inner: 0, spread: 0.0, custom_profile: None, vmesh_method: 0,
        bevel_weight_vert_offset: -1, bevel_weight_edge_offset: -1 } }
}
#[derive(Clone, Debug)]
pub struct Edge { pub verts: [VertId; 2], pub face_count: usize, pub tagged: bool }
#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub vert_tagged: Vec<bool>, pub edges: Vec<Edge>, pub face_tagged: Vec<bool>,
}
impl Mesh {
    pub fn edge_is_manifold(&self, e: EdgeId) -> bool {
        self.edges[e.0].face_count == 2
    }
    fn clear_tags(&mut self) {
        self.vert_tagged.iter_mut().for_each(|t| *t = false);
        self.edges.iter_mut().for_each(|e| e.tagged = false);
        self.face_tagged.iter_mut().for_each(|t| *t = false);
    }
}
pub trait BevelEngine {
    /// Bevel tagged geometry; tag created faces/edges/verts for output.
    fn bevel(&mut self, mesh: &mut Mesh, params: &BevelParams);
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct BevelOutput { pub faces: Vec<FaceId>, pub edges: Vec<EdgeId>,
    pub verts: Vec<VertId> }

pub fn bevel_exec<E: BevelEngine>(mesh: &mut Mesh, engine: &mut E,
    params: &BevelParams, geom_verts: &[VertId], geom_edges: &[EdgeId]) -> BevelOutput {
    if params.offset <= 0.0 { return BevelOutput::default(); }
    mesh.clear_tags();
    for &v in geom_verts { mesh.vert_tagged[v.0] = true; }
    for &e in geom_edges {
        if mesh.edge_is_manifold(e) {
            mesh.edges[e.0].tagged = true;
            // Verts are tagged even if not themselves in the input geom.
            for v in mesh.edges[e.0].verts { mesh.vert_tagged[v.0] = true; }
        }
    }
    engine.bevel(mesh, params);
    BevelOutput {
        faces: mesh.face_tagged.iter().enumerate()
            .filter(|(_, t)| **t).map(|(i, _)| FaceId(i)).collect(),
        edges: mesh.edges.iter().enumerate()
            .filter(|(_, e)| e.tagged).map(|(i, _)| EdgeId(i)).collect(),
        verts: mesh.vert_tagged.iter().enumerate()
            .filter(|(_, t)| **t).map(|(i, _)| VertId(i)).collect(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Noop;
    impl BevelEngine for Noop { fn bevel(&mut self, _m: &mut Mesh, _p: &BevelParams) {} }
    #[test] fn tagging_and_noop() {
        let mut m = Mesh { vert_tagged: vec![false; 3], face_tagged: vec![false],
            edges: vec![Edge { verts: [VertId(0), VertId(1)], face_count: 2, tagged: false },
                        Edge { verts: [VertId(1), VertId(2)], face_count: 1, tagged: false }] };
        let p = BevelParams { offset: 0.1, ..Default::default() };
        let out = bevel_exec(&mut m, &mut Noop, &p, &[], &[EdgeId(0), EdgeId(1)]);
        assert_eq!(out.edges, vec![EdgeId(0)]); // boundary edge excluded
        assert_eq!(out.verts, vec![VertId(0), VertId(1)]);
        let p0 = BevelParams::default();
        assert_eq!(bevel_exec(&mut m, &mut Noop, &p0, &[VertId(2)], &[]),
            BevelOutput::default());
    }
}
