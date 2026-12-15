//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_set_grid_transform.cc` (upstream 7d892b4e).
//! Set Grid Transform: replace index-to-object transform, report validity.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_set_grid_transform.cc";
pub const ORIGINAL_LINES: u32 = 179;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Set Grid Transform"];
pub const UI_DESCRIPTION: &str = "Set the transform for the grid from index space into object space.";
pub const IDNAMES: &[&str] = &["GeometryNodeSetGridTransform"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 0;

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
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,RGBA" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "Transform", identifier: "Transform", socket_type: "Matrix", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The new transform from grid index space to object space." },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Is Valid", identifier: "Is Valid", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The new transform is valid and was successfully applied to the grid." },
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic", structure_type: "Grid", default_value: "", min: "", max: "", flags: "align_with_previous", description: "" },
];

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone, Debug, PartialEq)]
pub struct GridStandIn { pub transform: Mat4, pub voxel_count: usize }
fn det3(m: &Mat4) -> f32 {
    m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
    - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
    + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])
}
/// A transform with (near-)zero determinant or non-finite entries is
/// rejected: Is Valid=false, error reported, grid passed through.
pub fn execute(mut grid: GridStandIn, transform: Mat4) -> (GridStandIn, bool, Option<&'static str>) {
    let finite = transform.iter().flatten().all(|v| v.is_finite());
    if !finite || det3(&transform).abs() < 1e-12 {
        return (grid, false, Some("Invalid grid transform"));
    }
    grid.transform = transform;
    (grid, true, None)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn valid_and_invalid() {
        let g = GridStandIn { transform: IDENTITY, voxel_count: 1 };
        let mut t = IDENTITY; t[0][0] = 2.0;
        assert!(execute(g.clone(), t).1);
        let (g2, ok, err) = execute(g, [[0.0; 4]; 4]);
        assert!(!ok && err.is_some() && g2.transform == IDENTITY);
    }
}
