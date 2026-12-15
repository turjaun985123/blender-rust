//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_render.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Dense-float grid extraction, wireframe/selection-surface callbacks
//! and density scale for rendering. Omissions: OpenVDB sampling;
//! dense grid storage and density-scale math ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_render.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i8)]
pub enum VolumeGridType { #[default] Unknown = 0, Boolean, Float, Double, Int, Int64,
    Mask, VectorFloat, VectorDouble, VectorInt, Points }
#[derive(Clone, Debug, Default)]
pub struct DenseFloatVolumeGrid {
    pub grid_type: VolumeGridType, pub resolution: [i32; 3],
    pub texture_to_object: [[f32; 4]; 4], pub channels: i32, pub voxels: Vec<f32>,
}
impl DenseFloatVolumeGrid {
    pub fn clear(&mut self) { *self = Self::default(); }
    pub fn voxel_count(&self) -> usize {
        self.resolution.iter().map(|r| (*r).max(0) as usize).product::<usize>()
            * self.channels.max(0) as usize
    }
    pub fn is_valid(&self) -> bool { self.voxels.len() == self.voxel_count() }
    pub fn sample(&self, x: i32, y: i32, z: i32, channel: i32) -> f32 {
        let [rx, ry, rz] = self.resolution;
        if x < 0 || y < 0 || z < 0 || x >= rx || y >= ry || z >= rz { return 0.0; }
        let idx = (((z * ry + y) * rx + x) * self.channels.max(1) + channel) as usize;
        self.voxels.get(idx).copied().unwrap_or(0.0)
    }
}
pub type WireframeCallback<'a> = &'a mut dyn FnMut(&[[f32; 3]], &[[i32; 2]]);
pub type SelectionSurfaceCallback<'a> = &'a mut dyn FnMut(&[[f32; 3]], &[[i32; 3]]);
/// Wireframe of the dense grid bounds box (8 verts, 12 edges).
pub fn grid_wireframe(resolution: [i32; 3], cb: WireframeCallback) {
    let [x, y, z] = [resolution[0] as f32, resolution[1] as f32, resolution[2] as f32];
    let verts = [[0.0,0.0,0.0],[x,0.0,0.0],[x,y,0.0],[0.0,y,0.0],
                 [0.0,0.0,z],[x,0.0,z],[x,y,z],[0.0,y,z]];
    let edges = [[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],
                 [0,4],[1,5],[2,6],[3,7]];
    cb(&verts, &edges);
}
/// Density scale compensating object scale (inverse cube root of det).
pub fn density_scale(matrix: &[[f32; 4]; 4]) -> f32 {
    let m = matrix;
    let det = m[0][0] * (m[1][1]*m[2][2] - m[1][2]*m[2][1])
        - m[0][1] * (m[1][0]*m[2][2] - m[1][2]*m[2][0])
        + m[0][2] * (m[1][0]*m[2][1] - m[1][1]*m[2][0]);
    if det.abs() <= f32::EPSILON { 1.0 } else { det.abs().powf(-1.0 / 3.0) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn dense_and_scale() {
        let mut g = DenseFloatVolumeGrid { resolution: [2, 2, 2], channels: 1,
            voxels: vec![1.0; 8], ..Default::default() };
        assert!(g.is_valid() && g.sample(1, 1, 1, 0) == 1.0 && g.sample(5, 0, 0, 0) == 0.0);
        g.clear(); assert_eq!(g.voxel_count(), 0);
        let ident = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
        assert_eq!(density_scale(&ident), 1.0);
        let mut counts = (0, 0);
        grid_wireframe([2, 2, 2], &mut |v, e| counts = (v.len(), e.len()));
        assert_eq!(counts, (8, 12));
    }
}
