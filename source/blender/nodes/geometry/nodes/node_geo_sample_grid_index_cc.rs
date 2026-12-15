//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_grid_index.cc` (upstream 7d892b4e).
//! Sample Grid Index: grid values at integer voxel coordinates.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_grid_index.cc";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: OpenVDB grid access replaced by dense stand-in grid";

pub const UI_NAMES: &[&str] = &["Sample Grid Index"];
pub const UI_DESCRIPTION: &str = "Retrieve volume grid values at specific voxels";
pub const IDNAMES: &[&str] = &["GeometryNodeSampleGridIndex", "GeometryNodeSampleGridIndex"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SAMPLE_GRID_INDEX"];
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
    PropertyDef { name: "data_type", kind: "enum", default_value: "FLOAT", items: "FLOAT,INT,BOOLEAN,VECTOR,COLOR" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Grid", identifier: "Grid", socket_type: "Dynamic:data_type", structure_type: "Grid", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
    SocketDef { name: "X", identifier: "X", socket_type: "Int", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Y", identifier: "Y", socket_type: "Int", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Z", identifier: "Z", socket_type: "Int", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Value", identifier: "Value", socket_type: "Dynamic:data_type", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid { pub dims: [usize;3], pub values: Vec<f32>, pub background: f32 }
impl Grid {
    pub fn voxel(&self, x: i32, y: i32, z: i32) -> f32 {
        if x < 0 || y < 0 || z < 0 || x as usize >= self.dims[0]
            || y as usize >= self.dims[1] || z as usize >= self.dims[2] {
            return self.background;
        }
        self.values[(z as usize*self.dims[1] + y as usize)*self.dims[0] + x as usize]
    }
}
/// X/Y/Z are field inputs; missing components default to 0. Coordinates
/// outside the active grid return the background value.
pub fn execute(grid: &Grid, xs: &[i32], ys: &[i32], zs: &[i32]) -> Vec<f32> {
    let n = xs.len().max(ys.len()).max(zs.len());
    (0..n).map(|i| grid.voxel(xs.get(i).copied().unwrap_or(0),
        ys.get(i).copied().unwrap_or(0), zs.get(i).copied().unwrap_or(0))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn index_lookup() { let g=Grid{dims:[2,2,1],values:vec![1.0,2.0,3.0,4.0],
        background:0.0};
        assert_eq!(execute(&g,&[1,0,5],&[1,1,0],&[0,0,0]),vec![4.0,3.0,0.0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
