//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_to_mesh.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Volume-to-mesh (marching cubes) settings and result data.
//! Omissions: OpenVDB meshing; resolution modes, result data and
//! mesh filling from verts/tris/quads are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_to_mesh.hh";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VolumeToMeshResolutionMode { #[default] Grid = 0, VoxelSize = 1, VoxelAmount = 2 }
#[derive(Clone, Copy, Debug)]
pub struct VolumeToMeshResolution {
    pub mode: VolumeToMeshResolutionMode, pub voxel_size: f32, pub voxel_amount: f32,
}
impl Default for VolumeToMeshResolution {
    fn default() -> Self { Self { mode: VolumeToMeshResolutionMode::Grid,
        voxel_size: 0.0, voxel_amount: 0.0 } }
}
impl VolumeToMeshResolution {
    /// Effective voxel size for a grid with `grid_voxel_size` and extent.
    pub fn effective_voxel_size(&self, grid_voxel_size: f32, extent: f32) -> f32 {
        match self.mode {
            VolumeToMeshResolutionMode::Grid => grid_voxel_size,
            VolumeToMeshResolutionMode::VoxelSize => self.voxel_size.max(f32::EPSILON),
            VolumeToMeshResolutionMode::VoxelAmount => {
                if self.voxel_amount > 0.0 { extent / self.voxel_amount } else { grid_voxel_size }
            }
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct OpenVdbMeshData {
    pub verts: Vec<[f32; 3]>, pub tris: Vec<[i32; 3]>, pub quads: Vec<[i32; 4]>,
}
impl OpenVdbMeshData {
    pub fn is_empty(&self) -> bool { self.verts.is_empty() }
    pub fn faces_num(&self) -> usize { self.tris.len() + self.quads.len() }
    pub fn corners_num(&self) -> usize { self.tris.len() * 3 + self.quads.len() * 4 }
}
#[derive(Clone, Debug, Default)]
pub struct VolumeToMeshDataResult { pub data: OpenVdbMeshData, pub error: String }
impl VolumeToMeshDataResult { pub fn is_error(&self) -> bool { !self.error.is_empty() } }
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub vert_positions: Vec<[f32; 3]>, pub faces: Vec<Vec<i32>>,
}
/// fill_mesh_from_openvdb_data: append verts/tris/quads at offsets.
pub fn fill_mesh_from_openvdb_data(data: &OpenVdbMeshData, vert_offset: i32,
                                   mesh: &mut MeshData) {
    mesh.vert_positions.extend_from_slice(&data.verts);
    for t in &data.tris {
        mesh.faces.push(t.iter().map(|i| i + vert_offset).collect());
    }
    for q in &data.quads {
        mesh.faces.push(q.iter().map(|i| i + vert_offset).collect());
    }
}
/// Threshold check used before meshing (grid must cross the iso value).
pub fn crosses_threshold(min_value: f32, max_value: f32, threshold: f32) -> bool {
    min_value <= threshold && threshold <= max_value
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn fill_mesh() {
        let data = OpenVdbMeshData { verts: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            tris: vec![[0, 1, 2]], quads: vec![] };
        let mut mesh = MeshData::default();
        fill_mesh_from_openvdb_data(&data, 10, &mut mesh);
        assert_eq!(mesh.faces[0], vec![10, 11, 12]);
        assert!(crosses_threshold(0.0, 1.0, 0.5));
        assert_eq!(VolumeToMeshResolution::default().effective_voxel_size(0.25, 10.0), 0.25);
    }
}
