//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Volume datablock: grids, loading, velocity grids, bounds.
//! Omissions: OpenVDB file I/O and depsgraph evaluation; grid list
//! management and validity checks ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume.hh";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str = "written-partial";


pub const BKE_VOLUME_BATCH_DIRTY_ALL: i32 = 0;
#[derive(Clone, Debug, Default)]
pub struct VolumeGridData {
    pub name: String, pub grid_type: i8, pub loaded: bool,
    pub transform: [[f32; 4]; 4], pub memory_bytes: usize,
    pub bounds_min: [f32; 3], pub bounds_max: [f32; 3], pub has_bounds: bool,
}
#[derive(Clone, Debug, Default)]
pub struct VolumeRuntime {
    pub grids: Vec<VolumeGridData>, pub frame: i32,
    pub velocity_x_grid: String, pub velocity_y_grid: String,
    pub velocity_z_grid: String, pub has_bake_materials: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Volume {
    pub name: String, pub filepath: String, pub is_sequence: bool,
    pub frame_duration: i32, pub frame_offset: i32, pub frame_start: i32,
    pub axis_up: i32, pub runtime: VolumeRuntime, pub batch_dirty: bool,
    pub grids_error_msg: String, pub grids_frame_filepath: String,
}
pub const VOLUME_AXIS_Y: i32 = 1;
pub const VOLUME_AXIS_Z: i32 = 2;
impl Volume {
    pub fn new(name: &str) -> Self { Self { name: name.into(), axis_up: VOLUME_AXIS_Z,
        ..Default::default() } }
    pub fn init_grids(&mut self) { self.runtime.grids.clear(); }
    pub fn is_y_up(&self) -> bool { self.axis_up == VOLUME_AXIS_Y }
    pub fn is_points_only(&self) -> bool {
        !self.runtime.grids.is_empty()
            && self.runtime.grids.iter().all(|g| g.grid_type == 10) // Points
    }
    pub fn batch_cache_dirty_tag(&mut self, _mode: i32) { self.batch_dirty = true; }
    pub fn batch_cache_free(&mut self) { self.batch_dirty = false; }
    pub fn load(&mut self) -> bool {
        for g in &mut self.runtime.grids { g.loaded = true; }
        self.grids_error_msg.clear();
        true
    }
    pub fn unload(&mut self) { for g in &mut self.runtime.grids { g.loaded = false; } }
    pub fn is_loaded(&self) -> bool {
        !self.runtime.grids.is_empty() && self.runtime.grids.iter().all(|g| g.loaded)
    }
    pub fn num_grids(&self) -> usize { self.runtime.grids.len() }
    pub fn grid_get(&self, index: usize) -> Option<&VolumeGridData> {
        self.runtime.grids.get(index)
    }
    pub fn grid_get_for_write(&mut self, index: usize) -> Option<&mut VolumeGridData> {
        self.runtime.grids.get_mut(index)
    }
    pub fn grid_active_get_for_read(&self) -> Option<&VolumeGridData> {
        self.runtime.grids.first()
    }
    pub fn grid_find(&self, name: &str) -> Option<&VolumeGridData> {
        self.runtime.grids.iter().find(|g| g.name == name)
    }
    pub fn grid_find_for_write(&mut self, name: &str) -> Option<&mut VolumeGridData> {
        self.runtime.grids.iter_mut().find(|g| g.name == name)
    }
    pub fn set_velocity_grid_by_name(&mut self, base_name: &str) -> bool {
        let (x, y, z) = (format!("{base_name}.x"), format!("{base_name}.y"),
            format!("{base_name}.z"));
        if self.grid_find(&x).is_none() { return false; }
        self.runtime.velocity_x_grid = x;
        self.runtime.velocity_y_grid = y;
        self.runtime.velocity_z_grid = z;
        true
    }
    pub fn new_for_eval(&self) -> Volume { self.clone() }
    pub fn copy_for_eval(&self) -> Volume { self.clone() }
    pub fn grid_remove(&mut self, name: &str) {
        self.runtime.grids.retain(|g| g.name != name);
    }
    pub fn grid_add(&mut self, grid: VolumeGridData) { self.runtime.grids.push(grid); }
    pub fn count_memory(&self) -> usize {
        self.runtime.grids.iter().map(|g| g.memory_bytes).sum()
    }
    pub fn min_max(&self) -> Option<([f32; 3], [f32; 3])> {
        let mut iter = self.runtime.grids.iter().filter(|g| g.has_bounds);
        let first = iter.next()?;
        let (mut mn, mut mx) = (first.bounds_min, first.bounds_max);
        for g in iter { for i in 0..3 {
            mn[i] = mn[i].min(g.bounds_min[i]); mx[i] = mx[i].max(g.bounds_max[i]);
        } }
        Some((mn, mx))
    }
}
pub fn grid_determinant_valid(determinant: f64) -> bool {
    determinant.is_finite() && determinant.abs() > 1e-12
}
pub fn voxel_size_valid(voxel_size: [f32; 3]) -> bool {
    voxel_size.iter().all(|v| v.is_finite() && *v > 0.0)
}
pub fn grid_transform_valid(transform: &[[f32; 4]; 4]) -> bool {
    let m = transform;
    let det = m[0][0] * (m[1][1]*m[2][2] - m[1][2]*m[2][1])
        - m[0][1] * (m[1][0]*m[2][2] - m[1][2]*m[2][0])
        + m[0][2] * (m[1][0]*m[2][1] - m[1][1]*m[2][0]);
    grid_determinant_valid(det as f64)
}
pub fn simplify_level(depsgraph_simplify: i32) -> i32 { depsgraph_simplify.max(0) }
pub fn simplify_factor(depsgraph_simplify: i32) -> f32 {
    1.0 / (1 << simplify_level(depsgraph_simplify).min(10)) as f32
}
#[derive(Default)]
pub struct VolumeRegistry { volumes: Vec<Volume> }
impl VolumeRegistry {
    pub fn add(&mut self, name: &str) -> usize {
        self.volumes.push(Volume::new(name)); self.volumes.len() - 1
    }
    pub fn get(&self, i: usize) -> Option<&Volume> { self.volumes.get(i) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn volume_grids() {
        let mut v = Volume::new("Smoke");
        v.grid_add(VolumeGridData { name: "vel.x".into(), ..Default::default() });
        assert!(v.set_velocity_grid_by_name("vel"));
        assert_eq!(v.runtime.velocity_z_grid, "vel.z");
        assert!(!v.is_loaded());
        v.load(); assert!(v.is_loaded());
        assert!(voxel_size_valid([0.1, 0.1, 0.1]) && !voxel_size_valid([0.0, 1.0, 1.0]));
    }
}
