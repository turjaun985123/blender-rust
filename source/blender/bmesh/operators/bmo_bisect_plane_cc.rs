//! Rust port of upstream `source/blender/bmesh/operators/bmo_bisect_plane.cc`.
//! Status: written (written, unverified; no build run).
//! Wrapper around the bisect engine (`BM_mesh_bisect_plane`): build the
//! plane, tag input geom, delegate the cut, optionally delete verts
//! strictly outside/inside (offset by `dist`), collect outputs.
//! Zero normal cancels. No copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_bisect_plane.cc";
pub const ORIGINAL_LINES: u32 = 99;
pub const STATUS: &str = "written";
pub const ELE_NEW: u16 = 1;
pub const ELE_CUT: u16 = 2;
pub const ELE_INPUT: u16 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] pub struct VertId(pub usize);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane { pub normal: [f32; 3], pub d: f32 }
impl Plane {
    pub fn from_point_normal(co: [f32; 3], no: [f32; 3]) -> Option<Self> {
        if no == [0.0; 3] { return None; }
        Some(Self { normal: no, d: -(no[0]*co[0] + no[1]*co[1] + no[2]*co[2]) })
    }
    /// Signed side value; >0 is the normal side ("outer" upstream).
    pub fn point_side(&self, co: [f32; 3]) -> f32 {
        self.normal[0]*co[0] + self.normal[1]*co[1] + self.normal[2]*co[2] + self.d
    }
    pub fn shifted(&self, delta_d: f32) -> Self {
        Self { normal: self.normal, d: self.d + delta_d }
    }
}
#[derive(Clone, Debug)]
pub struct Vert { pub co: [f32; 3], pub tagged: bool, pub tool_flags: u16,
    pub alive: bool }
#[derive(Clone, Default, Debug)]
pub struct Mesh { pub verts: Vec<Vert> }
pub trait BisectEngine {
    /// Cut tagged geometry by `plane`; flag cut/new elements in the
    /// returned id lists (verts/edges for cut, all geom for new).
    fn bisect(&mut self, mesh: &mut Mesh, plane: Plane, use_snap_center: bool,
        dist: f32) -> (Vec<usize>, Vec<usize>);
}
#[derive(Clone, Copy, Debug)]
pub struct BisectParams {
    pub plane_co: [f32; 3], pub plane_no: [f32; 3], pub dist: f32,
    pub use_snap_center: bool, pub clear_outer: bool, pub clear_inner: bool,
}
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub struct BisectOutput { pub geom_out: Vec<usize>, pub geom_cut_out: Vec<usize>,
    pub killed_verts: Vec<VertId> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BisectError { ZeroNormal }

pub fn bisect_plane_exec<E: BisectEngine>(mesh: &mut Mesh, engine: &mut E,
    params: &BisectParams, geom_verts: &[VertId])
    -> Result<BisectOutput, BisectError> {
    let plane = Plane::from_point_normal(params.plane_co, params.plane_no)
        .ok_or(BisectError::ZeroNormal)?;
    for v in &mut mesh.verts { v.tagged = false; }
    for &v in geom_verts {
        mesh.verts[v.0].tagged = true;
        mesh.verts[v.0].tool_flags |= ELE_INPUT;
    }
    let (new_geom, cut_geom) = engine.bisect(mesh, plane, params.use_snap_center, params.dist);
    let mut killed = Vec::new();
    if params.clear_outer || params.clear_inner {
        // Outer test uses plane d - dist, inner uses d + dist (upstream).
        let outer = plane.shifted(-params.dist);
        let inner = plane.shifted(params.dist);
        // Collect first: killing a vert invalidates edges referencing it.
        let doomed: Vec<VertId> = geom_verts.iter().copied().filter(|&v| {
            let co = mesh.verts[v.0].co;
            (params.clear_outer && outer.point_side(co) > 0.0)
                || (params.clear_inner && inner.point_side(co) < 0.0)
        }).collect();
        for v in doomed { mesh.verts[v.0].alive = false; killed.push(v); }
    }
    let mut geom_out: Vec<usize> = geom_verts.iter().map(|v| v.0).collect();
    geom_out.extend(new_geom);
    Ok(BisectOutput { geom_out, geom_cut_out: cut_geom, killed_verts: killed })
}
#[cfg(test)]
mod tests {
    use super::*;
    struct NoCut;
    impl BisectEngine for NoCut {
        fn bisect(&mut self, _m: &mut Mesh, _p: Plane, _s: bool, _d: f32)
            -> (Vec<usize>, Vec<usize>) { (vec![9], vec![9]) }
    }
    #[test] fn clear_outer_and_zero_normal() {
        let mut m = Mesh { verts: vec![
            Vert { co: [1.,0.,0.], tagged: false, tool_flags: 0, alive: true },
            Vert { co: [-1.,0.,0.], tagged: false, tool_flags: 0, alive: true }] };
        let p = BisectParams { plane_co: [0.;3], plane_no: [1.,0.,0.], dist: 0.0,
            use_snap_center: false, clear_outer: true, clear_inner: false };
        let out = bisect_plane_exec(&mut m, &mut NoCut, &p, &[VertId(0), VertId(1)]).unwrap();
        assert_eq!(out.killed_verts, vec![VertId(0)]);
        assert!(!m.verts[0].alive && m.verts[1].alive);
        let bad = BisectParams { plane_no: [0.;3], ..p };
        assert_eq!(bisect_plane_exec(&mut m, &mut NoCut, &bad, &[]),
            Err(BisectError::ZeroNormal));
    }
}
