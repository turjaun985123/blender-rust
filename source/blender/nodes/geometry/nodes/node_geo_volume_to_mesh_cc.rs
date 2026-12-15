//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_volume_to_mesh.cc` (upstream 7d892b4e).
//! Volume to Mesh: isosurface of a volume grid at a threshold, voxel size/amount resolution.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_volume_to_mesh.cc";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: marching-cubes/OpenVDB meshing omitted";

pub const UI_NAMES: &[&str] = &["Volume to Mesh"];
pub const UI_DESCRIPTION: &str = "Generate a mesh on the \\";
pub const IDNAMES: &[&str] = &["GeometryNodeVolumeToMesh"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];
pub const DEFAULT_WIDTH: u32 = 180;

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
    SocketDef { name: "Volume", identifier: "Volume", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Volume to convert to a mesh" },
    SocketDef { name: "Resolution Mode", identifier: "Resolution Mode", socket_type: "Menu", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label,items=resolution_mode_items", description: "How the voxel size is specified" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "", flags: "subtype=PROP_DISTANCE,usage_by_menu=VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_SIZE", description: "" },
    SocketDef { name: "Voxel Amount", identifier: "Voxel Amount", socket_type: "Float", structure_type: "Single", default_value: "64.0f", min: "0.0f", max: "", flags: "usage_by_menu=VOLUME_TO_MESH_RESOLUTION_MODE_VOXEL_AMOUNT", description: "" },
    SocketDef { name: "Threshold", identifier: "Threshold", socket_type: "Float", structure_type: "Single", default_value: "0.1f", min: "", max: "", flags: "", description: "Values larger than the threshold are inside the generated mesh" },
    SocketDef { name: "Adaptivity", identifier: "Adaptivity", socket_type: "Float", structure_type: "Single", default_value: "", min: "0.0f", max: "1.0f", flags: "subtype=PROP_FACTOR", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolutionMode { VoxelSize, VoxelAmount }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolutionParams {
    pub mode: ResolutionMode,
    pub voxel_size: f32,   // default 0.3, min 0.01 in declaration
    pub voxel_amount: f32, // default 64
}
impl ResolutionParams {
    /// Effective voxel size: direct in Voxel Size mode; derived from the
    /// longest bounds axis / amount in Voxel Amount mode. Both clamped
    /// to non-negative upstream, amount at least 1 here.
    pub fn effective_voxel_size(&self, bounds_size: [f32; 3]) -> f32 {
        match self.mode {
            ResolutionMode::VoxelSize => self.voxel_size.max(0.0),
            ResolutionMode::VoxelAmount => {
                let longest = bounds_size.iter().cloned().fold(0.0f32, f32::max);
                longest / self.voxel_amount.max(1.0)
            }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshStandIn { pub vertex_count: usize, pub face_count: usize }
/// Stand-in meshing over a dense grid: counts threshold crossings along
/// grid edges as surface vertices; adaptivity (0..1) only affects
/// simplification upstream. Empty volume yields an empty mesh.
pub fn execute(grid: &[f32], dims: [usize; 3], threshold: f32,
               adaptivity: f32) -> MeshStandIn {
    let _ = adaptivity.clamp(0.0, 1.0);
    if grid.is_empty() || dims.contains(&0) { return MeshStandIn::default(); }
    let idx = |x: usize, y: usize, z: usize| x + dims[0] * (y + dims[1] * z);
    let mut crossings = 0usize;
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let v = grid[idx(x, y, z)] > threshold;
        for (dx, dy, dz) in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
            let (nx, ny, nz) = (x + dx, y + dy, z + dz);
            if nx < dims[0] && ny < dims[1] && nz < dims[2]
                && (grid[idx(nx, ny, nz)] > threshold) != v {
                crossings += 1;
            }
        }
    } } }
    MeshStandIn { vertex_count: crossings, face_count: crossings }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn resolution_modes() {
        let p = ResolutionParams { mode: ResolutionMode::VoxelAmount,
                                   voxel_size: 0.3, voxel_amount: 64.0 };
        assert_eq!(p.effective_voxel_size([6.4, 1.0, 1.0]), 0.1);
        let p = ResolutionParams { mode: ResolutionMode::VoxelSize, ..p };
        assert_eq!(p.effective_voxel_size([6.4, 1.0, 1.0]), 0.3);
    }
    #[test] fn crossings() {
        let mesh = execute(&[0.0, 1.0], [2, 1, 1], 0.5, 0.0);
        assert_eq!(mesh.vertex_count, 1);
        assert_eq!(execute(&[], [0, 0, 0], 0.5, 0.0), MeshStandIn::default());
    }
}
