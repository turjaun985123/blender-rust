//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_subdivide.cc` (upstream 7d892b4e).
//! Subdivide Mesh: Catmull-Clark level over stand-in quad mesh.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_subdivide.cc";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: OpenSubdiv creases/UV/boundary rules approximated by plain Catmull-Clark";

pub const UI_NAMES: &[&str] = &["Subdivide Mesh"];
pub const UI_DESCRIPTION: &str = "Divide mesh faces into smaller ones without changing the shape or volume, using linear ";
pub const IDNAMES: &[&str] = &["GeometryNodeSubdivideMesh", "GeometryNodeSubdivideMesh"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SUBDIVIDE_MESH"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh to subdivide" },
    SocketDef { name: "Level", identifier: "Level", socket_type: "Int", structure_type: "Single", default_value: "1", min: "0", max: "6", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "align_with_previous,propagate_all_geometry", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32; 3]>, pub faces: Vec<Vec<usize>> }
pub const MAX_LEVEL: i32 = 6;
fn avg(ps: &[[f32;3]]) -> [f32;3] {
    let mut s = [0.0;3]; for p in ps { for k in 0..3 { s[k] += p[k]; } }
    let n = ps.len().max(1) as f32; [s[0]/n, s[1]/n, s[2]/n]
}
/// One Catmull-Clark step: face points, edge points (avg of endpoints and
/// adjacent face points), vertex points (Q + 2R + (n-3)P)/n; boundary
/// vertices use the 3/4-1/8-1/8 rule. Level <= 0 passes through; very
/// large levels are rejected upstream ("level is too large").
pub fn subdivide_once(mesh: &Mesh) -> Mesh {
    let face_pts: Vec<[f32;3]> = mesh.faces.iter()
        .map(|f| avg(&f.iter().map(|&i| mesh.positions[i]).collect::<Vec<_>>())).collect();
    let mut edge_index: Vec<((usize,usize), usize)> = Vec::new();
    let mut out = Mesh::default();
    // Vertex points first (indices 0..nv), then face points, then edge points.
    let nv = mesh.positions.len();
    for v in 0..nv {
        let adj_faces: Vec<usize> = mesh.faces.iter().enumerate()
            .filter(|(_, f)| f.contains(&v)).map(|(i, _)| i).collect();
        let mut nbrs: Vec<usize> = Vec::new();
        for &fi in &adj_faces { let f = &mesh.faces[fi];
            for (i, &x) in f.iter().enumerate() { if x == v {
                for y in [f[(i + f.len() - 1) % f.len()], f[(i + 1) % f.len()]] {
                    if !nbrs.contains(&y) { nbrs.push(y); } } } } }
        let p = mesh.positions[v];
        let boundary: Vec<usize> = nbrs.iter().copied().filter(|&y|
            mesh.faces.iter().filter(|f| f.contains(&v) && f.contains(&y)).count() == 1).collect();
        let newp = if boundary.len() == 2 {
            let (a, b) = (mesh.positions[boundary[0]], mesh.positions[boundary[1]]);
            [(6.0*p[0]+a[0]+b[0])/8.0, (6.0*p[1]+a[1]+b[1])/8.0, (6.0*p[2]+a[2]+b[2])/8.0]
        } else if adj_faces.is_empty() { p } else {
            let q = avg(&adj_faces.iter().map(|&i| face_pts[i]).collect::<Vec<_>>());
            let r = avg(&nbrs.iter().map(|&i| {
                let e = mesh.positions[i];
                [(p[0]+e[0])/2.0,(p[1]+e[1])/2.0,(p[2]+e[2])/2.0] }).collect::<Vec<_>>());
            let n = adj_faces.len() as f32;
            [(q[0]+2.0*r[0]+(n-3.0)*p[0])/n, (q[1]+2.0*r[1]+(n-3.0)*p[1])/n,
             (q[2]+2.0*r[2]+(n-3.0)*p[2])/n]
        };
        out.positions.push(newp);
    }
    let face_base = out.positions.len();
    out.positions.extend(face_pts.iter().copied());
    let mut edge_point = |out: &mut Mesh, a: usize, b: usize| -> usize {
        let key = (a.min(b), a.max(b));
        if let Some((_, idx)) = edge_index.iter().find(|(k, _)| *k == key) { return *idx; }
        let adj: Vec<[f32;3]> = mesh.faces.iter().enumerate()
            .filter(|(_, f)| f.contains(&a) && f.contains(&b))
            .map(|(i, _)| face_pts[i]).collect();
        let mut pts = vec![mesh.positions[a], mesh.positions[b]]; pts.extend(adj);
        out.positions.push(avg(&pts));
        let idx = out.positions.len() - 1; edge_index.push((key, idx)); idx
    };
    for (fi, f) in mesh.faces.iter().enumerate() {
        for i in 0..f.len() {
            let (v, prev, next) = (f[i], f[(i + f.len() - 1) % f.len()], f[(i + 1) % f.len()]);
            let e_prev = edge_point(&mut out, prev, v);
            let e_next = edge_point(&mut out, v, next);
            out.faces.push(vec![v, e_next, face_base + fi, e_prev]);
        }
    }
    out
}
pub fn execute(mesh: Mesh, level: i32, opensubdiv_available: bool) -> Result<Mesh, &'static str> {
    if level > MAX_LEVEL { return Err("The subdivision level is too large"); }
    if level > 0 && !opensubdiv_available {
        return Err("Disabled, Blender was compiled without OpenSubdiv"); }
    let mut m = mesh;
    for _ in 0..level.max(0) { m = subdivide_once(&m); }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn cube_one_level() {
        let cube = Mesh { positions: vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],
            [0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,1.0,1.0],[0.0,1.0,1.0]],
            faces: vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]] };
        let m = execute(cube, 1, true).unwrap();
        assert_eq!(m.faces.len(), 24); assert_eq!(m.positions.len(), 8 + 6 + 12); }
    #[test] fn level_guards() { assert!(execute(Mesh::default(), 99, true).is_err());
        assert!(execute(Mesh::default(), 1, false).is_err());
        assert!(execute(Mesh::default(), 0, false).is_ok()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
