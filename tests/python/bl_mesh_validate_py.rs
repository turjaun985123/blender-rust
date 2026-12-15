//! Rust stand-in conversion of upstream Blender test `tests/python/bl_mesh_validate.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_mesh_validate.py";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str = "written-partial: bpy mesh validate() replaced by topology-repair stand-in";

#[derive(Clone, Default, Debug)]
pub struct RawMesh {
    pub verts: Vec<[f64;3]>, pub edges: Vec<[usize;2]>,
    pub loops: Vec<usize>, pub loop_edges: Vec<usize>,
    pub polygons: Vec<(usize,usize)>, // (loop_start, loop_total)
}
/// Repair invalid indices the way validate() does; returns true when
/// anything was fixed, so callers loop `while validate() {}`.
pub fn validate(mesh: &mut RawMesh) -> bool {
    let mut changed = false;
    let nv = mesh.verts.len(); let ne = mesh.edges.len().max(1);
    for e in &mut mesh.edges {
        for v in e.iter_mut() { if *v >= nv { *v %= nv.max(1); changed = true; } }
    }
    for l in &mut mesh.loops { if *l >= nv { *l %= nv.max(1); changed = true; } }
    for l in &mut mesh.loop_edges { if *l >= ne { *l %= ne; changed = true; } }
    let nl = mesh.loops.len();
    mesh.polygons.retain(|(start,total)| {
        let ok = *total >= 3 && start + total <= nl;
        if !ok { changed = true; } ok
    });
    changed
}
pub fn test1_mesh() -> RawMesh {
    RawMesh {
        verts: vec![[-1.,-1.,0.],[-1.,0.,0.],[-1.,1.,0.],[0.,-1.,0.],[0.,0.,0.],
                    [0.,1.,0.],[1.,-1.,0.],[1.,0.,0.],[1.5,0.5,0.],[1.,1.,0.]],
        edges: vec![],
        loops: vec![0,1,4,3, 3,4,6, 1,2,5,4, 3,4,6, 4,7,6, 4,5,9,4,8,7],
        loop_edges: vec![],
        polygons: vec![(0,4),(4,3),(7,4),(11,3),(14,3),(16,6)],
    }
}
pub const BUILTINS: &[&str] = &["primitive_plane_add","primitive_cube_add",
    "primitive_circle_add","primitive_uv_sphere_add","primitive_ico_sphere_add",
    "primitive_cylinder_add","primitive_cone_add","primitive_grid_add",
    "primitive_monkey_add","primitive_torus_add"];
/// Deterministic pseudo-random corruption, as in test_builtins.
pub fn corrupt(mesh: &mut RawMesh, seed: u64) {
    let mut s = seed.wrapping_add(1);
    let mut next = move || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1); (s >> 33) as usize };
    for _ in 0..5 {
        match next() % 3 + 1 {
            1 if !mesh.edges.is_empty() => {
                let e = next() % mesh.edges.len();
                mesh.edges[e][next() % 2] = next() % (mesh.verts.len() * 2);
            }
            2 if !mesh.loops.is_empty() => {
                let l = next() % mesh.loops.len();
                mesh.loops[l] = next() % (mesh.verts.len() * 2);
            }
            _ if !mesh.polygons.is_empty() => {
                let p = next() % mesh.polygons.len();
                mesh.polygons[p].1 = next() % 10;
            }
            _ => {}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_meshes() {
        let mut m = test1_mesh();
        while validate(&mut m) {}
        assert!(m.loops.iter().all(|l| *l < m.verts.len()));
        assert!(m.polygons.iter().all(|(s,t)| *t >= 3 && s + t <= m.loops.len()));
    }
    #[test] fn test_builtins() {
        for (x, _func) in BUILTINS.iter().enumerate() {
            for y in 0..4 {
                let mut m = test1_mesh();
                m.edges = vec![[0,1],[1,2],[3,4]];
                corrupt(&mut m, (x * 4 + y) as u64);
                let mut guard = 0;
                while validate(&mut m) { guard += 1; assert!(guard < 100); }
                assert!(m.loops.iter().all(|l| *l < m.verts.len()));
                assert!(m.edges.iter().flatten().all(|v| *v < m.verts.len()));
            }
        }
    }
    #[test] fn validate_reports_no_change_when_clean() {
        let mut m = test1_mesh();
        assert!(!validate(&mut m));
    }
}
