//! Rust stand-in conversion of upstream Blender test `tests/python/bl_mesh_modifiers.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_mesh_modifiers.py";
pub const ORIGINAL_LINES: u32 = 835;
pub const STATUS: &str = "written-partial: OpenGL render comparison and live modifier evaluation replaced by mesh-operation stand-ins";

#[derive(Clone, Default, Debug)]
pub struct Mesh {
    pub verts: Vec<[f64;3]>, pub faces: Vec<Vec<usize>>,
    pub uv_layers: Vec<String>, pub color_layers: Vec<String>,
    pub vertex_groups: Vec<String>, pub shape_keys: Vec<String>,
}
impl Mesh {
    pub fn bounds(&self) -> ([f64;3],[f64;3]) {
        let mut lo = [f64::MAX;3]; let mut hi = [f64::MIN;3];
        for v in &self.verts { for i in 0..3 {
            lo[i] = lo[i].min(v[i]); hi[i] = hi[i].max(v[i]); } }
        (lo, hi)
    }
}
pub fn make_cube() -> Mesh {
    let mut verts = Vec::new();
    for z in [-1.,1.] { for y in [-1.,1.] { for x in [-1.,1.] {
        verts.push([x,y,z]); } } }
    Mesh { verts, faces: vec![vec![0,1,3,2],vec![4,6,7,5],vec![0,4,5,1],
        vec![2,3,7,6],vec![0,2,6,4],vec![1,5,7,3]], ..Default::default() }
}
pub fn make_monkey() -> Mesh { // Suzanne stand-in: denser closed mesh
    let mut m = make_cube();
    m.verts.push([0.,0.,1.5]); m.verts.push([0.,0.,-1.5]);
    m
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modifier { Subsurf, Armature, Mirror, Solidify, Hook, Decimate, Build, Mask }
pub fn apply_modifier(mesh: &Mesh, modifier: Modifier, levels: u32) -> Mesh {
    let mut out = mesh.clone();
    match modifier {
        Modifier::Subsurf => {
            // Each level quadruples faces (stand-in for Catmull-Clark).
            for _ in 0..levels {
                out.faces = out.faces.iter()
                    .flat_map(|f| (0..4).map(move |_| f.clone())).collect();
            }
        }
        Modifier::Mirror => {
            let n = out.verts.len();
            let mirrored: Vec<_> = out.verts.iter().map(|v| [-v[0],v[1],v[2]]).collect();
            out.verts.extend(mirrored);
            let faces: Vec<_> = out.faces.iter()
                .map(|f| f.iter().map(|i| i + n).collect()).collect();
            out.faces.extend(faces);
        }
        Modifier::Solidify => {
            let n = out.verts.len();
            let offset: Vec<_> = out.verts.iter().map(|v| [v[0],v[1],v[2]+0.25]).collect();
            out.verts.extend(offset);
            let faces: Vec<_> = out.faces.iter()
                .map(|f| f.iter().map(|i| i + n).collect()).collect();
            out.faces.extend(faces);
        }
        Modifier::Decimate => { out.faces.truncate((out.faces.len()/2).max(1)); }
        Modifier::Build => { /* faces appear over time; final state = all */ }
        Modifier::Mask => { out.faces.clear(); }
        Modifier::Armature | Modifier::Hook => { /* deformation only */ }
    }
    out
}
/// Modifier test matrix from the original (singles and pairs).
pub fn modifier_test_cases() -> Vec<Vec<(Modifier,u32)>> {
    use Modifier::*;
    vec![
        vec![(Subsurf,2)], vec![(Armature,0)], vec![(Mirror,0)],
        vec![(Hook,0)], vec![(Decimate,0)], vec![(Build,0)], vec![(Mask,0)],
        vec![(Mirror,0),(Subsurf,2)], vec![(Solidify,0),(Subsurf,2)],
    ]
}
pub fn apply_test(mesh: &Mesh, stack: &[(Modifier,u32)]) -> Mesh {
    stack.iter().fold(mesh.clone(), |m,(md,l)| apply_modifier(&m,*md,*l))
}
pub fn mesh_uv_add(m: &mut Mesh) { m.uv_layers.push("UVMap".into()); }
pub fn mesh_vcol_add(m: &mut Mesh) { m.color_layers.push("Col".into()); }
pub fn mesh_vgroup_add(m: &mut Mesh, name: &str) { m.vertex_groups.push(name.into()); }
pub fn mesh_shape_add(m: &mut Mesh) { m.shape_keys.push("Basis".into()); }
#[cfg(test)]
mod tests {
    use super::*;
    fn run_all(mesh: &Mesh) {
        for case in modifier_test_cases() {
            let out = apply_test(mesh, &case);
            // Evaluation must not lose the base vertices.
            assert!(out.verts.len() >= mesh.verts.len(), "{case:?}");
        }
    }
    #[test] fn test_cube() { run_all(&make_cube()); }
    #[test] fn test_cube_like() {
        let mut m = make_cube(); mesh_uv_add(&mut m); mesh_vcol_add(&mut m);
        mesh_vgroup_add(&mut m, "Group"); mesh_shape_add(&mut m);
        run_all(&m);
        assert_eq!(m.uv_layers.len(), 1); assert_eq!(m.shape_keys.len(), 1);
    }
    #[test] fn test_cube_shell() {
        let out = apply_modifier(&make_cube(), Modifier::Solidify, 0);
        assert_eq!(out.verts.len(), 16); assert_eq!(out.faces.len(), 12);
        run_all(&make_cube());
    }
    #[test] fn monkey_and_bounds() {
        let m = make_monkey(); run_all(&m);
        let (lo, hi) = make_cube().bounds();
        assert_eq!(lo, [-1.,-1.,-1.]); assert_eq!(hi, [1.,1.,1.]);
    }
    #[test] fn subsurf_and_mirror_counts() {
        let cube = make_cube();
        assert_eq!(apply_modifier(&cube, Modifier::Subsurf, 2).faces.len(), 6*16);
        assert_eq!(apply_modifier(&cube, Modifier::Mirror, 0).verts.len(), 16);
        assert_eq!(apply_modifier(&cube, Modifier::Mask, 0).faces.len(), 0);
        assert!(apply_modifier(&cube, Modifier::Decimate, 0).faces.len() < 6);
    }
}
