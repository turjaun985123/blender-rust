//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_uv_sphere.cc` (upstream 7d892b4e).
//! UV Sphere: lat/long sphere from segments, rings and radius, with UVs.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_uv_sphere.cc";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["UV Sphere"];
pub const UI_DESCRIPTION: &str = "Generate a spherical mesh with quads, except for triangles at the top and bottom";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshUVSphere", "GeometryNodeMeshUVSphere"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_PRIMITIVE_UV_SPHERE"];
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
    SocketDef { name: "Segments", identifier: "Segments", socket_type: "Int", structure_type: "Single", default_value: "32", min: "3", max: "1024", flags: "", description: "Horizontal resolution of the sphere" },
    SocketDef { name: "Rings", identifier: "Rings", socket_type: "Int", structure_type: "Single", default_value: "16", min: "2", max: "1024", flags: "", description: "The number of horizontal rings" },
    SocketDef { name: "Radius", identifier: "Radius", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "Distance from the generated points to the origin" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "UV Map", identifier: "UV Map", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "anonymous_attribute_output", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SphereMesh { pub positions: Vec<[f32; 3]>, pub faces: Vec<Vec<usize>>, pub uvs: Vec<[f32; 2]> }
/// Segments/rings below 3 are errors upstream (warning + no output).
/// Poles are single vertices; interior rings have `segments` vertices.
pub fn execute(segments: i32, rings: i32, radius: f32, want_uv: bool) -> Result<SphereMesh, &'static str> {
    if segments < 3 { return Err("Segments must be at least 3"); }
    if rings < 3 { return Err("Rings must be at least 3"); }
    let (seg, rng) = (segments as usize, rings as usize);
    let mut m = SphereMesh::default();
    m.positions.push([0.0, 0.0, radius]); if want_uv { m.uvs.push([0.5, 1.0]); }
    for r in 1..rng {
        let phi = std::f32::consts::PI * r as f32 / rng as f32;
        for s in 0..seg {
            let th = 2.0 * std::f32::consts::PI * s as f32 / seg as f32;
            m.positions.push([radius*phi.sin()*th.cos(), radius*phi.sin()*th.sin(), radius*phi.cos()]);
            if want_uv { m.uvs.push([s as f32 / seg as f32, 1.0 - r as f32 / rng as f32]); }
        }
    }
    let bottom = m.positions.len();
    m.positions.push([0.0, 0.0, -radius]); if want_uv { m.uvs.push([0.5, 0.0]); }
    for s in 0..seg { m.faces.push(vec![0, 1 + (s + 1) % seg, 1 + s]); }
    for r in 0..rng - 2 {
        let (a0, b0) = (1 + r * seg, 1 + (r + 1) * seg);
        for s in 0..seg { let s1 = (s + 1) % seg;
            m.faces.push(vec![a0 + s, a0 + s1, b0 + s1, b0 + s]); }
    }
    let last = 1 + (rng - 2) * seg;
    for s in 0..seg { m.faces.push(vec![bottom, last + s, last + (s + 1) % seg]); }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn sphere_counts() { let m = execute(8, 4, 1.0, true).unwrap();
        assert_eq!(m.positions.len(), 2 + 3 * 8); assert_eq!(m.faces.len(), 8 + 2 * 8 + 8); }
    #[test] fn too_small() { assert!(execute(2, 4, 1.0, false).is_err());
        assert!(execute(8, 2, 1.0, false).is_err()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
