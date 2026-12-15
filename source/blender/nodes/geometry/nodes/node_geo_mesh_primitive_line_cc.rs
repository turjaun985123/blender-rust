//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_line.cc` (upstream 7d892b4e).
//! Mesh Line: vertices in a line by offset or end points, count or resolution.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_primitive_line.cc";
pub const ORIGINAL_LINES: u32 = 247;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Mesh Line"];
pub const UI_DESCRIPTION: &str = "Generate vertices in a line and connect them with edges";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshLine", "GeometryNodeMeshLine"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_PRIMITIVE_LINE"];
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
    PropertyDef { name: "mode", kind: "enum", default_value: "OFFSET", items: "OFFSET,END_POINTS" },
    PropertyDef { name: "count_mode", kind: "enum", default_value: "TOTAL", items: "TOTAL,RESOLUTION" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Count", identifier: "Count", socket_type: "Int", structure_type: "Single", default_value: "10", min: "1", max: "10000", flags: "", description: "Number of vertices on the line" },
    SocketDef { name: "Resolution", identifier: "Resolution", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.1f", max: "", flags: "", description: "Length of each individual edge" },
    SocketDef { name: "Start Location", identifier: "Start Location", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Position of the first vertex" },
    SocketDef { name: "Offset", identifier: "Offset", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Mode { Offset, EndPoints }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum CountMode { Total, Resolution }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineMesh { pub positions: Vec<[f32; 3]>, pub edges: Vec<[usize; 2]> }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn len(a:[f32;3])->f32{(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt()}
/// Count resolution: TOTAL uses Count directly; RESOLUTION derives the
/// count from total length / resolution (at least 1 edge when length > 0).
/// In EndPoints+Resolution the last segment may be shorter than Resolution.
pub fn vertex_count(mode: Mode, cm: CountMode, count: i32, resolution: f32,
                    start: [f32;3], offset: [f32;3], end: [f32;3]) -> usize {
    match cm {
        CountMode::Total => count.max(0) as usize,
        CountMode::Resolution => {
            if resolution <= 0.0 { return 0; }
            let total = match mode { Mode::Offset => len(offset) * count.max(0) as f32,
                                     Mode::EndPoints => len(sub(end, start)) };
            if total <= 0.0 { 1 } else { (total / resolution).ceil() as usize + 1 }
        }
    }
}
pub fn execute(mode: Mode, cm: CountMode, count: i32, resolution: f32,
               start: [f32;3], offset: [f32;3], end: [f32;3]) -> LineMesh {
    let n = vertex_count(mode, cm, count, resolution, start, offset, end);
    let mut m = LineMesh::default();
    for i in 0..n {
        let p = match (mode, cm) {
            (Mode::Offset, CountMode::Total) =>
                [start[0]+offset[0]*i as f32, start[1]+offset[1]*i as f32, start[2]+offset[2]*i as f32],
            (Mode::Offset, CountMode::Resolution) => {
                let l = len(offset).max(1e-9); let s = resolution * i as f32 / l;
                [start[0]+offset[0]*s, start[1]+offset[1]*s, start[2]+offset[2]*s] }
            (Mode::EndPoints, _) => {
                let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
                [start[0]+(end[0]-start[0])*t, start[1]+(end[1]-start[1])*t, start[2]+(end[2]-start[2])*t] }
        };
        m.positions.push(p);
        if i > 0 { m.edges.push([i - 1, i]); }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn offset_total() { let m = execute(Mode::Offset, CountMode::Total, 3, 1.0,
        [0.0;3], [0.0,2.0,0.0], [0.0;3]);
        assert_eq!(m.positions, vec![[0.0,0.0,0.0],[0.0,2.0,0.0],[0.0,4.0,0.0]]);
        assert_eq!(m.edges.len(), 2); }
    #[test] fn endpoints_resolution() { let m = execute(Mode::EndPoints, CountMode::Resolution, 0, 1.0,
        [0.0;3], [0.0;3], [2.5,0.0,0.0]); assert_eq!(m.positions.len(), 4);
        assert_eq!(m.positions[3], [2.5,0.0,0.0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
