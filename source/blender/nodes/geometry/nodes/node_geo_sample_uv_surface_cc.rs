//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_uv_surface.cc` (upstream 7d892b4e).
//! Sample UV Surface: value at UV coordinates on the mesh surface.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_uv_surface.cc";
pub const ORIGINAL_LINES: u32 = 241;
pub const STATUS: &str = "written-partial: UV BVH replaced by brute-force triangle UV containment";

pub const UI_NAMES: &[&str] = &["Sample UV Surface"];
pub const UI_DESCRIPTION: &str = "Calculate the interpolated values of a mesh attribute at a UV coordinate";
pub const IDNAMES: &[&str] = &["GeometryNodeSampleUVSurface", "GeometryNodeSampleUVSurface"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SAMPLE_UV_SURFACE"];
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
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh whose UV map is used" },
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "" },
    SocketDef { name: "UV Map", identifier: "Source UV Map", socket_type: "Vector", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "The mesh UV map to sample. Should not have overlapping faces" },
    SocketDef { name: "Sample UV", identifier: "Sample UV", socket_type: "Vector", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "The coordinates to sample within the UV map" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Is Valid", identifier: "Is Valid", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Whether the node could find a single face to sample at the UV coordinate" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh { pub faces: Vec<Vec<usize>>, pub corner_uvs: Vec<[f32;2]> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample { pub value: f32, pub is_valid: bool }
/// Barycentric coordinates of `p` in UV triangle, if inside.
pub fn uv_barycentric(p: [f32;2], t: [[f32;2];3]) -> Option<[f32;3]> {
    let den = (t[1][1]-t[2][1])*(t[0][0]-t[2][0]) + (t[2][0]-t[1][0])*(t[0][1]-t[2][1]);
    if den.abs() < 1e-12 { return None; }
    let u = ((t[1][1]-t[2][1])*(p[0]-t[2][0]) + (t[2][0]-t[1][0])*(p[1]-t[2][1]))/den;
    let v = ((t[2][1]-t[0][1])*(p[0]-t[2][0]) + (t[0][0]-t[2][0])*(p[1]-t[2][1]))/den;
    let w = 1.0-u-v;
    if u >= 0.0 && v >= 0.0 && w >= 0.0 { Some([u,v,w]) } else { None }
}
/// Value is a float stand-in on corners, barycentric-interpolated in UV
/// space. UVs outside every face give Is Valid = false. No faces errors.
pub fn execute(mesh: &Mesh, corner_values: &[f32], sample_uvs: &[[f32;2]])
    -> Result<Vec<Sample>, &'static str> {
    if mesh.faces.is_empty() { return Err("The source mesh must have faces"); }
    Ok(sample_uvs.iter().map(|&uv| {
        let mut corner_base = 0usize;
        for f in &mesh.faces {
            for t in 1..f.len().saturating_sub(1) {
                let corners = [corner_base, corner_base+t, corner_base+t+1];
                let tri = corners.map(|c| mesh.corner_uvs.get(c).copied().unwrap_or([0.0;2]));
                if let Some(bary) = uv_barycentric(uv, tri) {
                    let value = (0..3).map(|k| bary[k]*
                        corner_values.get(corners[k]).copied().unwrap_or(0.0)).sum();
                    return Sample { value, is_valid: true };
                }
            }
            corner_base += f.len();
        }
        Sample { value: 0.0, is_valid: false }
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn uv_sample() { let m=Mesh{faces:vec![vec![0,1,2,3]],
        corner_uvs:vec![[0.0,0.0],[1.0,0.0],[1.0,1.0],[0.0,1.0]]};
        let s=execute(&m,&[0.0,1.0,2.0,1.0],&[[0.5,0.5],[2.0,2.0]]).unwrap();
        assert!(s[0].is_valid); assert!((s[0].value-1.0).abs()<1e-5);
        assert!(!s[1].is_valid); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 2);
        assert!(!UI_NAMES.is_empty());
    }
}
