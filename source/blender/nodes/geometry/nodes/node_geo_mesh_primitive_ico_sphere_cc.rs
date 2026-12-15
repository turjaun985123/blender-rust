//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_ico_sphere.cc` (upstream 7d892b4e).
//! Ico Sphere: subdivided icosahedron projected to radius, with UVs.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_ico_sphere.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: exact upstream triangle ordering/UV seam layout not reproduced";

pub const UI_NAMES: &[&str] = &["Ico Sphere"];
pub const UI_DESCRIPTION: &str = "Generate a spherical mesh that consists of equally sized triangles";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshIcoSphere", "GeometryNodeMeshIcoSphere"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_PRIMITIVE_ICO_SPHERE"];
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
    SocketDef { name: "Radius", identifier: "Radius", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "Distance from the generated points to the origin" },
    SocketDef { name: "Subdivisions", identifier: "Subdivisions", socket_type: "Int", structure_type: "Single", default_value: "1", min: "1", max: "7", flags: "", description: "Number of subdivisions on top of the basic icosahedron" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "UV Map", identifier: "UV Map", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SphereMesh { pub positions: Vec<[f32; 3]>, pub faces: Vec<[usize; 3]>, pub uvs: Vec<[f32; 2]> }
fn norm(p: [f32; 3], r: f32) -> [f32; 3] {
    let l = (p[0]*p[0] + p[1]*p[1] + p[2]*p[2]).sqrt().max(1e-9);
    [p[0]/l*r, p[1]/l*r, p[2]/l*r]
}
/// Base icosahedron (12 verts / 20 faces); each subdivision splits every
/// triangle into 4 and re-projects midpoints onto the sphere. Vertex
/// count follows 10*4^n+2 after welding shared midpoints by position key.
pub fn execute(radius: f32, subdivisions: i32, want_uv: bool) -> SphereMesh {
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let raw = [[-1.0,t,0.0],[1.0,t,0.0],[-1.0,-t,0.0],[1.0,-t,0.0],
               [0.0,-1.0,t],[0.0,1.0,t],[0.0,-1.0,-t],[0.0,1.0,-t],
               [t,0.0,-1.0],[t,0.0,1.0],[-t,0.0,-1.0],[-t,0.0,1.0]];
    let mut pos: Vec<[f32;3]> = raw.iter().map(|p| norm(*p, radius)).collect();
    let mut faces: Vec<[usize;3]> = vec![[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],
        [1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],
        [3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];
    for _ in 0..subdivisions.clamp(0, 6) {
        let mut next = Vec::with_capacity(faces.len() * 4);
        let mut mid = |pos: &mut Vec<[f32;3]>, a: usize, b: usize| -> usize {
            let m = norm([(pos[a][0]+pos[b][0])/2.0,(pos[a][1]+pos[b][1])/2.0,(pos[a][2]+pos[b][2])/2.0], radius);
            if let Some(i) = pos.iter().position(|p| (p[0]-m[0]).abs()<1e-6 && (p[1]-m[1]).abs()<1e-6 && (p[2]-m[2]).abs()<1e-6) { i }
            else { pos.push(m); pos.len() - 1 }
        };
        for f in &faces {
            let (ab, bc, ca) = (mid(&mut pos, f[0], f[1]), mid(&mut pos, f[1], f[2]), mid(&mut pos, f[2], f[0]));
            next.extend([[f[0],ab,ca],[f[1],bc,ab],[f[2],ca,bc],[ab,bc,ca]]);
        }
        faces = next;
    }
    let uvs = if want_uv { pos.iter().map(|p| {
        [0.5 + p[1].atan2(p[0]) / (2.0*std::f32::consts::PI),
         0.5 - (p[2]/radius.max(1e-9)).clamp(-1.0,1.0).asin()/std::f32::consts::PI] }).collect() } else { Vec::new() };
    SphereMesh { positions: pos, faces, uvs }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn base_and_subdivided() {
        let m = execute(2.0, 0, false); assert_eq!(m.positions.len(), 12); assert_eq!(m.faces.len(), 20);
        let m = execute(1.0, 1, true); assert_eq!(m.positions.len(), 42); assert_eq!(m.faces.len(), 80);
        assert!(m.positions.iter().all(|p| ((p[0]*p[0]+p[1]*p[1]+p[2]*p[2]).sqrt()-1.0).abs() < 1e-5)); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
