//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_points_to_volume.cc` (upstream 7d892b4e).
//! Points to Volume: fog sphere around every point.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_points_to_volume.cc";
pub const ORIGINAL_LINES: u32 = 212;
pub const STATUS: &str = "written-partial: OpenVDB volume replaced by analytic sphere falloff on stand-in grid";

pub const UI_NAMES: &[&str] = &["Points to Volume"];
pub const UI_DESCRIPTION: &str = "Generate a fog volume sphere around every point";
pub const IDNAMES: &[&str] = &["GeometryNodePointsToVolume", "GeometryNodePointsToVolume"];
pub const ENUM_NAME_LEGACY: &[&str] = &["POINTS_TO_VOLUME"];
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
    PropertyDef { name: "resolution_mode", kind: "enum", default_value: "VOXEL_AMOUNT", items: "VOXEL_AMOUNT,VOXEL_SIZE" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Points which are converted to a volume" },
    SocketDef { name: "Density", identifier: "Density", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.0f", max: "", flags: "", description: "" },
    SocketDef { name: "Resolution Mode", identifier: "Resolution Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "How the voxel size is specified" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "", flags: "", description: "" },
    SocketDef { name: "Voxel Amount", identifier: "Voxel Amount", socket_type: "Float", structure_type: "Single", default_value: "64.0f", min: "0.0f", max: "", flags: "", description: "" },
    SocketDef { name: "Radius", identifier: "Radius", socket_type: "Float", structure_type: "Field", default_value: "0.5f", min: "0.0f", max: "", flags: "evaluated_geometry_field", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ResolutionMode { VoxelAmount, VoxelSize }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Volume { pub dims: [usize;3], pub origin: [f32;3], pub voxel_size: f32,
                    pub density: Vec<f32>, pub grid_name: &'static str }
/// Amount mode: voxel size = bounds diagonal / amount.
pub fn voxel_size_for(mode: ResolutionMode, amount: i32, size: f32, extent: [f32;3]) -> f32 {
    match mode { ResolutionMode::VoxelSize => size,
        ResolutionMode::VoxelAmount => if amount > 0 {
            (extent[0]*extent[0]+extent[1]*extent[1]+extent[2]*extent[2]).sqrt() / amount as f32
        } else { 0.0 } }
}
/// Density at a voxel is the max over points of density * falloff, where
/// falloff is 1 inside radius and ramps to 0 at radius + voxel padding
/// (upstream splats a fog sphere per point).
pub fn execute(centres: &[[f32;3]], radii: &[f32], density: f32, mode: ResolutionMode,
               voxel_amount: i32, voxel_size: f32) -> Volume {
    if centres.is_empty() { return Volume { grid_name: "density", ..Default::default() }; }
    let (mut lo, mut hi) = ([f32::MAX;3], [f32::MIN;3]);
    for (i, c) in centres.iter().enumerate() {
        let r = radii.get(i).copied().unwrap_or(0.05);
        for k in 0..3 { lo[k] = lo[k].min(c[k]-r); hi[k] = hi[k].max(c[k]+r); }
    }
    let extent = [hi[0]-lo[0], hi[1]-lo[1], hi[2]-lo[2]];
    let vs = voxel_size_for(mode, voxel_amount, voxel_size, extent);
    if vs <= 0.0 { return Volume { grid_name: "density", ..Default::default() }; }
    let dims = [0,1,2].map(|k| ((extent[k]/vs).ceil() as usize).max(1));
    let mut values = vec![0.0; dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let c = [lo[0]+(x as f32+0.5)*vs, lo[1]+(y as f32+0.5)*vs, lo[2]+(z as f32+0.5)*vs];
        let mut best = 0.0f32;
        for (i, p) in centres.iter().enumerate() {
            let r = radii.get(i).copied().unwrap_or(0.05);
            let d = ((c[0]-p[0]).powi(2)+(c[1]-p[1]).powi(2)+(c[2]-p[2]).powi(2)).sqrt();
            let fall = ((r + vs - d) / vs).clamp(0.0, 1.0);
            best = best.max(density * fall);
        }
        values[(z*dims[1]+y)*dims[0]+x] = best;
    } } }
    Volume { dims, origin: lo, voxel_size: vs, density: values, grid_name: "density" }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn fog_sphere() { let v=execute(&[[0.0;3]],&[1.0],2.0,
        ResolutionMode::VoxelSize,64,0.5);
        assert_eq!(v.dims,[4,4,4]); assert!(v.density.iter().any(|&d| d==2.0));
        assert_eq!(v.grid_name,"density"); }
    #[test] fn empty() { assert!(execute(&[],&[],1.0,ResolutionMode::VoxelSize,64,0.1)
        .density.is_empty()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 6);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
