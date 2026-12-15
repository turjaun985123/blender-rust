//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 255;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Instance/DNA sync integration omitted; probe records, atlas coordinates and location-finder logic mirrored";

/// Atlas placement of one sphere probe (subdivision grid cell).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SphereProbeAtlasCoord {
    pub offset: [i32; 2],
    pub extent: i32,
    pub layer: i32,
    pub subdivision_level: i32,
}
impl SphereProbeAtlasCoord {
    pub fn area_extent(&self) -> i32 { self.extent }
    pub fn area_location(&self) -> [i32; 2] { self.offset }
    pub fn area_offset(&self) -> [i32; 2] { self.offset }
    /// Sampling coordinates in UV space (border inset applied).
    pub fn as_sampling_coord(&self, atlas_extent: i32) -> ([f32; 2], f32, f32) {
        let inv = 1.0 / atlas_extent.max(1) as f32;
        let border = 1.0 * inv;
        ([self.offset[0] as f32 * inv + border,
          self.offset[1] as f32 * inv + border],
         (self.extent as f32 - 2.0) * inv,
         self.layer as f32)
    }
    /// Pixel write coordinates at a mip level.
    pub fn as_write_coord(&self, mip_level: i32) -> ([i32; 2], i32, i32) {
        let shift = mip_level.max(0);
        ([self.offset[0] >> shift, self.offset[1] >> shift],
         (self.extent >> shift).max(1), self.layer)
    }
    pub fn free(&mut self) { self.extent = 0; self.layer = -1; }
    pub fn is_free(&self) -> bool { self.extent <= 0 }
}

/// Occupancy grid over atlas cells at one subdivision level.
#[derive(Debug, Clone)]
pub struct LocationFinder {
    pub cells_per_axis: i32,
    pub layer_count: i32,
    occupied: Vec<bool>,
}
impl LocationFinder {
    pub fn new(subdivision_level: i32, layer_count: i32) -> Self {
        let cells = 1i32 << subdivision_level.max(0);
        Self { cells_per_axis: cells, layer_count: layer_count.max(1),
               occupied: vec![false; (cells * cells * layer_count.max(1)) as usize] }
    }
    fn index(&self, x: i32, y: i32, layer: i32) -> usize {
        ((layer * self.cells_per_axis + y) * self.cells_per_axis + x) as usize
    }
    pub fn mark_space_used(&mut self, coord: &SphereProbeAtlasCoord, atlas_extent: i32) {
        if coord.is_free() || atlas_extent <= 0 { return; }
        let cell = atlas_extent / self.cells_per_axis.max(1);
        if cell <= 0 { return; }
        let cx = coord.offset[0] / cell;
        let cy = coord.offset[1] / cell;
        let span = (coord.extent / cell).max(1);
        for y in cy..(cy + span).min(self.cells_per_axis) {
            for x in cx..(cx + span).min(self.cells_per_axis) {
                let i = self.index(x, y, coord.layer.clamp(0, self.layer_count - 1));
                self.occupied[i] = true;
            }
        }
    }
    pub fn first_free_spot(&self, atlas_extent: i32, subdivision_level: i32)
        -> Option<SphereProbeAtlasCoord> {
        let cell = atlas_extent / self.cells_per_axis.max(1);
        for layer in 0..self.layer_count {
            for y in 0..self.cells_per_axis {
                for x in 0..self.cells_per_axis {
                    if !self.occupied[self.index(x, y, layer)] {
                        return Some(SphereProbeAtlasCoord {
                            offset: [x * cell, y * cell], extent: cell,
                            layer, subdivision_level });
                    }
                }
            }
        }
        None
    }
    pub fn print_debug(&self) -> String {
        let used = self.occupied.iter().filter(|o| **o).count();
        format!("atlas cells {}/{} used", used, self.occupied.len())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeKind { Volume, Sphere, Planar }
#[derive(Debug, Clone, PartialEq)]
pub struct LightProbe {
    pub name: String,
    pub kind: ProbeKind,
    pub location: [f32; 3],
    pub influence_radius: f32,
    pub clip_start: f32,
    pub clip_end: f32,
    pub update_requested: bool,
}
impl LightProbe {
    pub fn new(name: &str, kind: ProbeKind) -> Self {
        Self { name: name.to_string(), kind, location: [0.0; 3],
               influence_radius: 1.0, clip_start: 0.1, clip_end: 100.0,
               update_requested: true }
    }
    /// Reflection clip plane (normal, distance) for planar probes.
    pub fn reflection_clip_plane_get(&self, normal: [f32; 3]) -> [f32; 4] {
        let d = -(normal[0]*self.location[0] + normal[1]*self.location[1]
                  + normal[2]*self.location[2]);
        [normal[0], normal[1], normal[2], d]
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct VolumeProbe { pub base: LightProbe, pub grid_size: [i32; 3] }
#[derive(Debug, Clone, PartialEq)]
pub struct SphereProbe { pub base: LightProbe, pub atlas_coord: SphereProbeAtlasCoord }
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarProbe { pub base: LightProbe, pub layer_id: i32 }

#[derive(Debug, Clone, Default)]
pub struct LightProbeModule {
    pub volume_probes: Vec<VolumeProbe>,
    pub sphere_probes: Vec<SphereProbe>,
    pub planar_probes: Vec<PlanarProbe>,
    pub world_sphere: Option<SphereProbe>,
    pub atlas_extent: i32,
    pub atlas_layers: i32,
}
impl LightProbeModule {
    pub fn init(&mut self, atlas_extent: i32, atlas_layers: i32) {
        self.atlas_extent = atlas_extent;
        self.atlas_layers = atlas_layers.max(1);
    }
    pub fn sphere_layer_count(&self) -> i32 { self.atlas_layers }
    pub fn find_empty_atlas_region(&self, subdivision_level: i32)
        -> Option<SphereProbeAtlasCoord> {
        let mut finder = LocationFinder::new(subdivision_level, self.atlas_layers);
        for p in &self.sphere_probes {
            finder.mark_space_used(&p.atlas_coord, self.atlas_extent);
        }
        finder.first_free_spot(self.atlas_extent, subdivision_level)
    }
    pub fn end_sync(&mut self) {
        for p in &mut self.sphere_probes { p.base.update_requested = false; }
        for p in &mut self.volume_probes { p.base.update_requested = false; }
        for p in &mut self.planar_probes { p.base.update_requested = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn atlas_allocation() {
        let mut m = LightProbeModule::default();
        m.init(1024, 1);
        let a = m.find_empty_atlas_region(2).unwrap();
        assert_eq!(a.offset, [0, 0]);
        assert_eq!(a.extent, 256);
        m.sphere_probes.push(SphereProbe {
            base: LightProbe::new("S", ProbeKind::Sphere), atlas_coord: a });
        let b = m.find_empty_atlas_region(2).unwrap();
        assert_eq!(b.offset, [256, 0]);
        let (uv, scale, _) = a.as_sampling_coord(1024);
        assert!(uv[0] > 0.0 && scale < 0.25);
    }
}
