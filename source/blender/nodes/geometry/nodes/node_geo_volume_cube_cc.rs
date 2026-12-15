//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_volume_cube.cc` (upstream 7d892b4e).
//! Volume Cube: density field sampled into a voxel grid between Min and Max.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_volume_cube.cc";
pub const ORIGINAL_LINES: u32 = 197;
pub const STATUS: &str = "written-partial: OpenVDB grid creation omitted";

pub const UI_NAMES: &[&str] = &["Volume Cube"];
pub const UI_DESCRIPTION: &str = "Generate a dense volume with a field that controls the density at each grid voxel based on ";
pub const IDNAMES: &[&str] = &["GeometryNodeVolumeCube"];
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

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Density", identifier: "Density", socket_type: "Float", structure_type: "Field", default_value: "1.0f", min: "", max: "", flags: "", description: "Volume density per voxel" },
    SocketDef { name: "Background", identifier: "Background", socket_type: "Float", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Value for voxels outside of the cube" },
    SocketDef { name: "Min", identifier: "Min", socket_type: "Vector", structure_type: "Single", default_value: "float3(-1.0f", min: "", max: "", flags: "", description: "Minimum boundary of volume" },
    SocketDef { name: "Max", identifier: "Max", socket_type: "Vector", structure_type: "Single", default_value: "float3(1.0f", min: "", max: "", flags: "", description: "Maximum boundary of volume" },
    SocketDef { name: "Resolution X", identifier: "Resolution X", socket_type: "Int", structure_type: "Single", default_value: "32", min: "2", max: "", flags: "", description: "Number of voxels in the X axis" },
    SocketDef { name: "Resolution Y", identifier: "Resolution Y", socket_type: "Int", structure_type: "Single", default_value: "32", min: "2", max: "", flags: "", description: "Number of voxels in the Y axis" },
    SocketDef { name: "Resolution Z", identifier: "Resolution Z", socket_type: "Int", structure_type: "Single", default_value: "32", min: "2", max: "", flags: "", description: "Number of voxels in the Z axis" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, PartialEq)]
pub struct VolumeStandIn {
    pub resolution: [i32; 3],
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub background: f32,
    /// Dense voxel stand-in, x fastest.
    pub voxels: Vec<f32>,
}
pub struct ExecResult { pub volume: Option<VolumeStandIn>, pub message: Option<&'static str> }

/// Resolution must be > 1 on every axis; Min must be below Max.
/// Density field is sampled at voxel centers (stand-in closure over
/// position); background fills outside values.
pub fn execute(min: [f32; 3], max: [f32; 3], resolution: [i32; 3],
               background: f32, density: impl Fn([f32; 3]) -> f32) -> ExecResult {
    if resolution.iter().any(|&r| r <= 1) {
        return ExecResult { volume: None,
            message: Some("Resolution must be greater than 1") };
    }
    if (0..3).any(|a| min[a] >= max[a]) {
        return ExecResult { volume: None,
            message: Some("Min must be smaller than Max") };
    }
    let mut voxels = Vec::with_capacity(
        (resolution[0] * resolution[1] * resolution[2]) as usize);
    for z in 0..resolution[2] { for y in 0..resolution[1] { for x in 0..resolution[0] {
        let idx = [x, y, z];
        let mut pos = [0.0; 3];
        for a in 0..3 {
            let t = (idx[a] as f32 + 0.5) / resolution[a] as f32;
            pos[a] = min[a] + t * (max[a] - min[a]);
        }
        voxels.push(density(pos));
    } } }
    ExecResult { volume: Some(VolumeStandIn { resolution, min, max, background, voxels }),
                 message: None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn samples_density() {
        let r = execute([-1.0; 3], [1.0; 3], [2, 2, 2], 0.0, |p| p[0]);
        let v = r.volume.unwrap();
        assert_eq!(v.voxels.len(), 8);
        assert_eq!(v.voxels[0], -0.5);
        assert_eq!(v.voxels[1], 0.5);
    }
    #[test] fn invalid_resolution() {
        assert!(execute([-1.0; 3], [1.0; 3], [1, 2, 2], 0.0, |_| 1.0).volume.is_none());
    }
}
