//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_raycast.cc` (upstream 7d892b4e).
//! Raycast: ray vs target mesh with hit attribute interpolation.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_raycast.cc";
pub const ORIGINAL_LINES: u32 = 413;
pub const STATUS: &str = "written-partial: BVH replaced by brute-force Moller-Trumbore over triangles";

pub const UI_NAMES: &[&str] = &["Raycast"];
pub const UI_DESCRIPTION: &str = "Cast rays from the context geometry onto a target geometry, and retrieve information from ";
pub const IDNAMES: &[&str] = &["GeometryNodeRaycast", "GeometryNodeRaycast"];
pub const ENUM_NAME_LEGACY: &[&str] = &["RAYCAST"];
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
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,COLOR,ROTATION" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Target Geometry", identifier: "Target Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "only_realized_data", description: "Geometry to cast rays onto" },
    SocketDef { name: "Attribute", identifier: "Attribute", socket_type: "Dynamic:data_type", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "Interpolation", identifier: "Interpolation", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mapping from the target geometry to hit points" },
    SocketDef { name: "Source Position", identifier: "Source Position", socket_type: "Vector", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Ray Direction", identifier: "Ray Direction", socket_type: "Vector", structure_type: "Dynamic", default_value: "{0.0f, 0.0f, -1.0f}", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Ray Length", identifier: "Ray Length", socket_type: "Float", structure_type: "Dynamic", default_value: "100.0f", min: "0.0f", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Is Hit", identifier: "Is Hit", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Hit Position", identifier: "Hit Position", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Hit Normal", identifier: "Hit Normal", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Hit Distance", identifier: "Hit Distance", socket_type: "Float", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Attribute", identifier: "Attribute", socket_type: "Dynamic:data_type", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Interpolation { Interpolated, Nearest }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub positions: Vec<[f32;3]>, pub faces: Vec<Vec<usize>> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit { pub is_hit: bool, pub position: [f32;3], pub normal: [f32;3],
                 pub distance: f32, pub triangle_index: i32, pub barycentric: [f32;3],
                 pub attribute: f32 }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:[f32;3],b:[f32;3])->[f32;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
/// One ray against fan-triangulated faces. Ray length caps the distance;
/// direction is normalized. Attribute is a float stand-in sampled on
/// corners: barycentric-interpolated or nearest-corner. No faces upstream
/// is an error ("The target mesh must have faces").
pub fn raycast_one(mesh: &Mesh, origin: [f32;3], direction: [f32;3], length: f32,
                   corner_attribute: &[f32], interpolation: Interpolation)
    -> Result<Hit, &'static str> {
    if mesh.faces.is_empty() { return Err("The target mesh must have faces"); }
    let dl = dot(direction, direction).sqrt();
    let miss = Hit { is_hit: false, position: origin, normal: [0.0;3], distance: 0.0,
                     triangle_index: -1, barycentric: [0.0;3], attribute: 0.0 };
    if dl < 1e-12 { return Ok(miss); }
    let dir = [direction[0]/dl, direction[1]/dl, direction[2]/dl];
    let mut best = miss; let mut best_t = length.max(0.0);
    let mut tri_index = 0i32; let mut corner_base = 0usize;
    for f in &mesh.faces {
        for t in 1..f.len().saturating_sub(1) {
            let idx = [f[0], f[t], f[t+1]];
            let (a,b,c) = (mesh.positions[idx[0]], mesh.positions[idx[1]], mesh.positions[idx[2]]);
            let (e1,e2) = (sub(b,a), sub(c,a));
            let pvec = cross(dir, e2); let det = dot(e1, pvec);
            if det.abs() > 1e-12 {
                let inv = 1.0/det; let tvec = sub(origin, a);
                let u = dot(tvec, pvec)*inv;
                let qvec = cross(tvec, e1); let v = dot(dir, qvec)*inv;
                let dist = dot(e2, qvec)*inv;
                if u >= 0.0 && v >= 0.0 && u+v <= 1.0 && dist >= 0.0 && dist <= best_t {
                    best_t = dist;
                    let n = cross(e1, e2); let nl = dot(n,n).sqrt().max(1e-12);
                    let bary = [1.0-u-v, u, v];
                    let corners = [corner_base, corner_base+t, corner_base+t+1];
                    let attr = match interpolation {
                        Interpolation::Interpolated => (0..3).map(|k|
                            bary[k]*corner_attribute.get(corners[k]).copied().unwrap_or(0.0)).sum(),
                        Interpolation::Nearest => { let k = (0..3)
                            .max_by(|&x,&y| bary[x].partial_cmp(&bary[y])
                                .unwrap_or(std::cmp::Ordering::Equal)).unwrap_or(0);
                            corner_attribute.get(corners[k]).copied().unwrap_or(0.0) }
                    };
                    best = Hit { is_hit: true,
                        position: [origin[0]+dir[0]*dist, origin[1]+dir[1]*dist, origin[2]+dir[2]*dist],
                        normal: [n[0]/nl, n[1]/nl, n[2]/nl], distance: dist,
                        triangle_index: tri_index, barycentric: bary, attribute: attr };
                }
            }
            tri_index += 1;
        }
        corner_base += f.len();
    }
    Ok(best)
}
pub fn execute(mesh: &Mesh, origins: &[[f32;3]], directions: &[[f32;3]], length: f32,
               corner_attribute: &[f32], interpolation: Interpolation)
    -> Result<Vec<Hit>, &'static str> {
    origins.iter().enumerate().map(|(i, &o)| raycast_one(mesh, o,
        directions.get(i).copied().unwrap_or([0.0,0.0,-1.0]), length,
        corner_attribute, interpolation)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
fn quad() -> Mesh { Mesh { positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,2.0,0.0],[0.0,2.0,0.0]],
        faces: vec![vec![0,1,2,3]] } }
    #[test] fn hit_quad() { let h=execute(&quad(),&[[1.0,1.0,5.0]],&[[0.0,0.0,-1.0]],
        100.0,&[0.0,1.0,2.0,3.0],Interpolation::Interpolated).unwrap();
        assert!(h[0].is_hit); assert_eq!(h[0].distance,5.0);
        assert_eq!(h[0].position,[1.0,1.0,0.0]); }
    #[test] fn miss_and_length_cap() { let h=execute(&quad(),&[[5.0,5.0,5.0],[1.0,1.0,5.0]],
        &[[0.0,0.0,-1.0],[0.0,0.0,-1.0]],2.0,&[],Interpolation::Nearest).unwrap();
        assert!(!h[0].is_hit); assert!(!h[1].is_hit); }
    #[test] fn no_faces_errors() { assert!(execute(&Mesh::default(),&[[0.0;3]],&[[0.0,0.0,-1.0]],
        1.0,&[],Interpolation::Nearest).is_err()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 6);
        assert_eq!(OUTPUTS.len(), 5);
        assert!(!UI_NAMES.is_empty());
    }
}
