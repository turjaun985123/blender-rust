//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_planar.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_planar.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 103;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU framebuffers/textures and capture passes omitted; resource descriptors and enable/bind logic mirrored";

pub const PLANAR_PROBE_MAX: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramebufferDesc { pub name: &'static str, pub allocated: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureDesc { pub name: &'static str, pub layers: u32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BufferDesc { pub name: &'static str, pub capacity: usize }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }

/// Per-probe capture resources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanarResources {
    pub prepass_fb: FramebufferDesc,
    pub prepass_hide_from_raycast_fb: FramebufferDesc,
    pub combined_fb: FramebufferDesc,
    pub gbuffer_fb: FramebufferDesc,
    pub radiance_tx: TextureDesc,
    pub depth_tx: TextureDesc,
    pub extent: [u32; 2],
}
impl Default for PlanarResources {
    fn default() -> Self {
        let fb = |name| FramebufferDesc { name, allocated: false };
        Self {
            prepass_fb: fb("planar.prepass_fb"),
            prepass_hide_from_raycast_fb: fb("planar.prepass_hide_from_raycast_fb"),
            combined_fb: fb("planar.combined_fb"),
            gbuffer_fb: fb("planar.gbuffer_fb"),
            radiance_tx: TextureDesc { name: "planar.radiance_tx", layers: 0 },
            depth_tx: TextureDesc { name: "planar.depth_tx", layers: 0 },
            extent: [0, 0],
        }
    }
}
impl PlanarResources {
    pub fn allocate(&mut self, extent: [u32; 2], layers: u32) {
        self.extent = extent;
        self.radiance_tx.layers = layers;
        self.depth_tx.layers = layers;
        for fb in [&mut self.prepass_fb, &mut self.prepass_hide_from_raycast_fb,
                   &mut self.combined_fb, &mut self.gbuffer_fb] {
            fb.allocated = extent[0] > 0 && extent[1] > 0;
        }
    }
    pub fn memory_bytes(&self) -> u64 {
        // radiance RGBA16F + depth 32F per layer pixel.
        self.extent[0] as u64 * self.extent[1] as u64
            * self.radiance_tx.layers as u64 * (8 + 4)
    }
}

#[derive(Debug, Clone)]
pub struct PlanarProbeModule {
    pub resources: PlanarResources,
    pub world_clip_buf: BufferDesc,
    pub probe_planar_buf: BufferDesc,
    pub display_data_buf: BufferDesc,
    pub viewport_display_ps: PassDesc,
    pub dummy_probe_planar_buf: BufferDesc,
    pub dummy_radiance_tx: TextureDesc,
    pub dummy_depth_tx: TextureDesc,
    pub probe_count: usize,
    pub view_is_flipped: bool,
}
impl Default for PlanarProbeModule {
    fn default() -> Self {
        Self {
            resources: PlanarResources::default(),
            world_clip_buf: BufferDesc { name: "world_clip_buf", capacity: 1 },
            probe_planar_buf: BufferDesc { name: "probe_planar_buf", capacity: PLANAR_PROBE_MAX },
            display_data_buf: BufferDesc { name: "probe_planar_display_buf", capacity: 0 },
            viewport_display_ps: PassDesc { name: "PlanarProbeModule.Viewport Display" },
            dummy_probe_planar_buf: BufferDesc { name: "probe_planar_buf", capacity: PLANAR_PROBE_MAX },
            dummy_radiance_tx: TextureDesc { name: "planar.dummy_radiance_tx", layers: 1 },
            dummy_depth_tx: TextureDesc { name: "planar.dummy_depth_tx", layers: 1 },
            probe_count: 0, view_is_flipped: false,
        }
    }
}
impl PlanarProbeModule {
    pub fn init(&mut self, extent: [u32; 2]) {
        self.resources.allocate(extent, PLANAR_PROBE_MAX as u32);
    }
    pub fn enabled(&self) -> bool { self.probe_count > 0 }
    pub fn end_sync(&mut self, probe_count: usize) {
        self.probe_count = probe_count.min(PLANAR_PROBE_MAX);
        self.display_data_buf.capacity = self.probe_count;
    }
    /// Resources bound for shading; dummies when no probe is enabled.
    pub fn bind_resources(&self) -> [&'static str; 3] {
        if self.enabled() {
            [self.probe_planar_buf.name, self.resources.radiance_tx.name,
             self.resources.depth_tx.name]
        } else {
            [self.dummy_probe_planar_buf.name, self.dummy_radiance_tx.name,
             self.dummy_depth_tx.name]
        }
    }
    pub fn set_view(&mut self, flipped: bool) { self.view_is_flipped = flipped; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enable_and_bind() {
        let mut m = PlanarProbeModule::default();
        m.init([512, 512]);
        assert!(!m.enabled());
        assert_eq!(m.bind_resources()[1], "planar.dummy_radiance_tx");
        m.end_sync(3);
        assert!(m.enabled());
        assert_eq!(m.bind_resources()[1], "planar.radiance_tx");
        m.end_sync(99);
        assert_eq!(m.probe_count, PLANAR_PROBE_MAX);
    }
}
