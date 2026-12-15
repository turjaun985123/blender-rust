//! Volume implementation: froxel grid sizing, integration range, dispatch plan.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_volume.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 510;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: froxel sizing, integration range and dispatch planning mirrored; GPU compute passes are descriptors";

/// Inputs for sizing the froxel grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeSettings {
    pub tile_size: u32,
    pub step_count: u32,
    pub start: f32,
    pub end: f32,
    pub distribution: f32,
}
impl Default for VolumeSettings {
    fn default() -> Self {
        Self { tile_size: 8, step_count: 64, start: 0.0, end: 100.0, distribution: 1.0 }
    }
}
impl VolumeSettings {
    pub fn clamped_tile_size(&self) -> u32 { self.tile_size.clamp(1, 16) }
}

/// Froxel grid dimensions for a render extent: one froxel per tile
/// in screen space, step_count slices in depth.
pub fn froxel_grid_size(extent: (u32, u32), settings: &VolumeSettings) -> (u32, u32, u32) {
    let tile = settings.clamped_tile_size().max(1);
    (extent.0.div_ceil(tile).max(1),
     extent.1.div_ceil(tile).max(1),
     settings.step_count.max(1))
}

/// Integration range clamped to the camera clip range, with a small
/// epsilon so the first slice is not exactly on the near plane.
pub fn integration_range(settings: &VolumeSettings, clip_start: f32, clip_end: f32) -> (f32, f32) {
    let near = settings.start.max(clip_start - 1e-4).max(0.0);
    let far = settings.end.min(clip_end + 1e-4).max(near);
    (near, far)
}

/// Workgroup dispatch dimensions for a compute pass over the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dispatch { pub x: u32, pub y: u32, pub z: u32 }
impl Dispatch {
    pub fn total_groups(&self) -> u64 {
        self.x as u64 * self.y as u64 * self.z as u64
    }
}
pub fn dispatch_for_grid(grid: (u32, u32, u32), group_size: (u32, u32, u32)) -> Dispatch {
    Dispatch {
        x: grid.0.div_ceil(group_size.0.max(1)),
        y: grid.1.div_ceil(group_size.1.max(1)),
        z: grid.2.div_ceil(group_size.2.max(1)),
    }
}

/// Occupancy: which depth slices contain any volume, as bitmask
/// layers of 32 slices. Empty slices skip scattering work.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Occupancy {
    pub layers: Vec<u32>,
    pub slice_count: u32,
}
impl Occupancy {
    pub fn new(slice_count: u32) -> Self {
        Self { layers: vec![0; slice_count.div_ceil(32) as usize], slice_count }
    }
    pub fn mark(&mut self, slice: u32) {
        if slice < self.slice_count {
            self.layers[(slice / 32) as usize] |= 1u32 << (slice % 32);
        }
    }
    pub fn is_occupied(&self, slice: u32) -> bool {
        slice < self.slice_count
            && self.layers[(slice / 32) as usize] & (1u32 << (slice % 32)) != 0
    }
    pub fn occupied_count(&self) -> u32 {
        self.layers.iter().map(|l| l.count_ones()).sum()
    }
    pub fn first_occupied(&self) -> Option<u32> {
        (0..self.slice_count).find(|&s| self.is_occupied(s))
    }
    pub fn last_occupied(&self) -> Option<u32> {
        (0..self.slice_count).rev().find(|&s| self.is_occupied(s))
    }
}

/// Beer-Lambert transmittance through a slice of density `sigma`
/// and thickness `dt`: the core of front-to-back integration.
pub fn transmittance(sigma: f32, dt: f32) -> f32 {
    (-sigma.max(0.0) * dt.max(0.0)).exp()
}

/// Front-to-back integration over slices: accumulated scattered
/// light and remaining transmittance. This is the CPU mirror of the
/// integration compute pass.
pub fn integrate_slices(scatter: &[f32], sigma: &[f32], dt: f32) -> (f32, f32) {
    let mut accumulated = 0.0f32;
    let mut trans = 1.0f32;
    for (s, sig) in scatter.iter().zip(sigma.iter()) {
        let slice_trans = transmittance(*sig, dt);
        // Light scattered in this slice, attenuated by everything
        // in front of it.
        accumulated += trans * s * (1.0 - slice_trans);
        trans *= slice_trans;
        if trans < 1e-4 { break; }
    }
    (accumulated, trans)
}

/// History blending factor for temporal reprojection of the froxel
/// grid; resets when the camera cuts.
pub fn history_blend_factor(history_frames: u32, camera_cut: bool) -> f32 {
    if camera_cut { return 0.0; }
    let n = history_frames as f32;
    (n / (n + 1.0)).min(0.95)
}

/// Full per-frame volume plan.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeFramePlan {
    pub grid: (u32, u32, u32),
    pub range: (f32, f32),
    pub scatter_dispatch: Dispatch,
    pub occupancy_layers: u32,
    pub enabled: bool,
}
pub fn plan_frame(
    extent: (u32, u32),
    settings: &VolumeSettings,
    clip: (f32, f32),
    has_scatter: bool,
    has_absorption: bool,
) -> VolumeFramePlan {
    let enabled = has_scatter || has_absorption;
    let grid = froxel_grid_size(extent, settings);
    VolumeFramePlan {
        grid,
        range: integration_range(settings, clip.0, clip.1),
        scatter_dispatch: dispatch_for_grid(grid, (8, 8, 1)),
        occupancy_layers: grid.2.div_ceil(32),
        enabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_and_dispatch() {
        let s = VolumeSettings::default();
        assert_eq!(froxel_grid_size((1920, 1080), &s), (240, 135, 64));
        let d = dispatch_for_grid((240, 135, 64), (8, 8, 1));
        assert_eq!(d, Dispatch { x: 30, y: 17, z: 64 });
    }
    #[test]
    fn range_clamps_to_clip() {
        let s = VolumeSettings { start: -5.0, end: 500.0, ..VolumeSettings::default() };
        let (near, far) = integration_range(&s, 0.1, 100.0);
        assert!(near >= 0.0 && far <= 100.001);
    }
    #[test]
    fn occupancy_bits() {
        let mut o = Occupancy::new(64);
        o.mark(0);
        o.mark(63);
        o.mark(64);
        assert_eq!(o.occupied_count(), 2);
        assert_eq!(o.first_occupied(), Some(0));
        assert_eq!(o.last_occupied(), Some(63));
    }
    #[test]
    fn integration_attenuates() {
        let (light, trans) = integrate_slices(&[1.0, 1.0], &[0.0, 0.0], 1.0);
        assert_eq!((light, trans), (0.0, 1.0));
        let (light, trans) = integrate_slices(&[1.0], &[10.0], 1.0);
        assert!(light > 0.99 && trans < 0.01);
        assert_eq!(history_blend_factor(10, true), 0.0);
    }
}
