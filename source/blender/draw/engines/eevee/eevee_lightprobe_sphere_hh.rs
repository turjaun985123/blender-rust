//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_sphere.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_sphere.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 228;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU atlas/cubemap textures and remap/convolve passes omitted; module descriptors, update queue and sizing logic mirrored";

pub const SPHERE_PROBE_MAX: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureDesc { pub name: &'static str, pub extent: [u32; 2], pub layers: u32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferDesc { pub name: &'static str, pub capacity: usize }

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UvArea { pub offset: [f32; 2], pub scale: f32, pub layer: f32 }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PixelArea { pub offset: [i32; 2], pub extent: i32, pub layer: i32 }

/// Pending probe update work item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateInfo {
    pub probe_index: i32,
    pub atlas_offset: [i32; 2],
    pub extent: i32,
    pub layer: i32,
    pub is_world: bool,
    pub priority: i32,
}

#[derive(Debug, Clone)]
pub struct SphereProbeModule {
    pub data_buf: BufferDesc,
    pub probes_tx: TextureDesc,
    pub remap_ps: PassDesc,
    pub sum_sh_ps: PassDesc,
    pub sum_sun_ps: PassDesc,
    pub select_ps: PassDesc,
    pub convolve_ps: PassDesc,
    pub cubemap_tx: TextureDesc,
    pub probe_sampling_coord: UvArea,
    pub probe_write_coord: PixelArea,
    pub probe_read_coord: PixelArea,
    pub world_sampling_coord: UvArea,
    pub display_data_buf: BufferDesc,
    pub viewport_display_ps: PassDesc,
    pub atlas_extent: u32,
    pub atlas_layers: u32,
    update_queue: Vec<UpdateInfo>,
    world_update: Option<UpdateInfo>,
}
impl Default for SphereProbeModule {
    fn default() -> Self {
        Self {
            data_buf: BufferDesc { name: "probe_sphere_buf", capacity: SPHERE_PROBE_MAX },
            probes_tx: TextureDesc { name: "Probes", extent: [0, 0], layers: 0 },
            remap_ps: PassDesc { name: "Probe.CubemapToOctahedral" },
            sum_sh_ps: PassDesc { name: "Probe.SumSphericalHarmonics" },
            sum_sun_ps: PassDesc { name: "Probe.SumSunlight" },
            select_ps: PassDesc { name: "Probe.Select" },
            convolve_ps: PassDesc { name: "Probe.Convolve" },
            cubemap_tx: TextureDesc { name: "Probe.Cubemap", extent: [0, 0], layers: 6 },
            probe_sampling_coord: UvArea::default(),
            probe_write_coord: PixelArea::default(),
            probe_read_coord: PixelArea::default(),
            world_sampling_coord: UvArea::default(),
            display_data_buf: BufferDesc { name: "probe_sphere_display_buf", capacity: 0 },
            viewport_display_ps: PassDesc { name: "ProbeSphereModule.Viewport Display" },
            atlas_extent: 0, atlas_layers: 0,
            update_queue: Vec::new(), world_update: None,
        }
    }
}
impl SphereProbeModule {
    pub fn init(&mut self, atlas_extent: u32, atlas_layers: u32) {
        self.atlas_extent = atlas_extent;
        self.atlas_layers = atlas_layers.max(1);
        self.probes_tx.extent = [atlas_extent, atlas_extent];
        self.probes_tx.layers = self.atlas_layers;
    }
    pub fn ensure_atlas(&mut self, needed_layers: u32) -> bool {
        if needed_layers > self.atlas_layers {
            self.atlas_layers = needed_layers;
            self.probes_tx.layers = needed_layers;
            true
        } else { false }
    }
    pub fn ensure_cubemap_render_target(&mut self, resolution: u32) {
        self.cubemap_tx.extent = [resolution, resolution];
    }
    pub fn release_render_target(&mut self) { self.cubemap_tx.extent = [0, 0]; }
    /// Render extent for a probe at a subdivision level.
    pub fn probe_render_extent(&self, subdivision_level: u32) -> u32 {
        (self.atlas_extent >> subdivision_level).max(1)
    }
    pub fn subdivision_level_get(&self, resolution: u32) -> u32 {
        let mut level = 0;
        let mut size = self.atlas_extent;
        while size > resolution && level < 16 { size /= 2; level += 1; }
        level
    }
    pub fn queue_update(&mut self, info: UpdateInfo) {
        if info.is_world { self.world_update = Some(info); }
        else { self.update_queue.push(info); }
    }
    pub fn world_update_info_pop(&mut self) -> Option<UpdateInfo> {
        self.world_update.take()
    }
    /// Highest priority first (closest / most recently invalidated).
    pub fn probe_update_info_pop(&mut self) -> Option<UpdateInfo> {
        if self.update_queue.is_empty() { return None; }
        let mut best = 0;
        for i in 1..self.update_queue.len() {
            if self.update_queue[i].priority > self.update_queue[best].priority { best = i; }
        }
        Some(self.update_queue.swap_remove(best))
    }
    pub fn pending_updates(&self) -> usize {
        self.update_queue.len() + usize::from(self.world_update.is_some())
    }
    pub fn octahedral_probes_texture(&self) -> TextureDesc { self.probes_tx }
    pub fn bind_resources(&self) -> [&'static str; 2] {
        [self.data_buf.name, self.probes_tx.name]
    }
    pub fn begin_sync(&mut self) {}
    pub fn end_sync(&mut self, probe_count: usize) {
        self.display_data_buf.capacity = probe_count.min(SPHERE_PROBE_MAX);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_priority_and_sizing() {
        let mut m = SphereProbeModule::default();
        m.init(2048, 2);
        assert_eq!(m.probe_render_extent(3), 256);
        assert_eq!(m.subdivision_level_get(256), 3);
        let mk = |idx, prio, world| UpdateInfo { probe_index: idx,
            atlas_offset: [0, 0], extent: 256, layer: 0, is_world: world, priority: prio };
        m.queue_update(mk(1, 1, false));
        m.queue_update(mk(2, 5, false));
        m.queue_update(mk(-1, 0, true));
        assert_eq!(m.pending_updates(), 3);
        assert_eq!(m.probe_update_info_pop().unwrap().probe_index, 2);
        assert!(m.world_update_info_pop().is_some());
    }
}
