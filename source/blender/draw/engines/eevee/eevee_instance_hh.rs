//! Rust mirror of `source/blender/draw/engines/eevee/eevee_instance.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_instance.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 417;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: module implementations and GPU uniform buffers omitted; module roster, flags, shader-group and lifecycle descriptors mirrored";

/// Shader groups the instance can request/load.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ShaderGroups(pub u32);
impl ShaderGroups {
    pub const NONE: Self = Self(0);
    pub const DEFERRED_LIGHTING: Self = Self(1 << 0);
    pub const SHADOW: Self = Self(1 << 1);
    pub const FILM: Self = Self(1 << 2);
    pub const MATERIAL: Self = Self(1 << 3);
    pub const LIGHT_PROBE: Self = Self(1 << 4);
    pub const VOLUME: Self = Self(1 << 5);
    pub const WORLD: Self = Self(1 << 6);
    pub const LOOKDEV: Self = Self(1 << 7);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
    pub fn insert(&mut self, o: Self) { self.0 |= o.0; }
    pub fn missing(self, needed: Self) -> Self { Self(needed.0 & !self.0) }
    pub fn is_empty(self) -> bool { self.0 == 0 }
}
impl core::ops::BitOr for ShaderGroups {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// Every module owned by the instance, in declaration order.
pub const MODULE_ROSTER: &[&str] = &[
    "sync", "uniform_data", "materials", "subsurface", "pipelines",
    "shadows", "lights", "ambient_occlusion", "raytracing", "velocity",
    "motion_blur", "depth_of_field", "cryptomatte", "gbuffer",
    "hiz_buffer", "sampling", "camera", "film", "render_buffers",
    "main_view", "capture_view", "world", "lookdev_view", "lookdev",
    "sphere_probes", "planar_probes", "volume_probes", "light_probes",
    "volume",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceMode { Viewport, Render, Baking }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnisotropicFiltering { Default, Off, X2, X4, X8, X16 }

#[derive(Debug, Clone, Default)]
pub struct UniformDataModule {
    pub push_update_count: u64,
    pub dirty: bool,
}
impl UniformDataModule {
    pub fn push_update(&mut self) { self.push_update_count += 1; self.dirty = true; }
    pub fn bind_resources(&mut self) { self.dirty = false; }
}

/// RAII-style debug scope descriptor (GPU debug groups in original).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugScope { pub name: &'static str, pub active: bool }
impl DebugScope {
    pub fn new(name: &'static str) -> Self { Self { name, active: true } }
    pub fn end(&mut self) { self.active = false; }
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub mode: InstanceMode,
    pub uniform_data: UniformDataModule,
    pub loaded_shaders: ShaderGroups,
    pub needed_shaders: ShaderGroups,
    pub anisotropic_filtering: AnisotropicFiltering,
    pub use_scene_lights_flag: bool,
    pub use_studio_light_flag: bool,
    pub overlays: bool,
    pub gpencil: bool,
    pub time: f32,
    pub frame: i32,
    pub split_direct_indirect: bool,
    initialized: bool,
}
impl Default for Instance {
    fn default() -> Self {
        Self {
            mode: InstanceMode::Viewport,
            uniform_data: UniformDataModule::default(),
            loaded_shaders: ShaderGroups::NONE,
            needed_shaders: ShaderGroups::NONE,
            anisotropic_filtering: AnisotropicFiltering::Default,
            use_scene_lights_flag: true, use_studio_light_flag: false,
            overlays: true, gpencil: false, time: 0.0, frame: 1,
            split_direct_indirect: false, initialized: false,
        }
    }
}
impl Instance {
    pub fn name_get(&self) -> &'static str { "Eevee" }
    pub fn init(&mut self, mode: InstanceMode) {
        self.mode = mode;
        self.initialized = true;
        self.needed_shaders = ShaderGroups::DEFERRED_LIGHTING
            | ShaderGroups::SHADOW | ShaderGroups::FILM | ShaderGroups::MATERIAL;
    }
    pub fn is_loaded(&self) -> bool {
        self.initialized && self.loaded_shaders.missing(self.needed_shaders).is_empty()
    }
    pub fn is_viewport(&self) -> bool { self.mode == InstanceMode::Viewport }
    pub fn is_baking(&self) -> bool { self.mode == InstanceMode::Baking }
    pub fn overlays_enabled(&self) -> bool { self.is_viewport() && self.overlays }
    pub fn gpencil_engine_enabled(&self) -> bool { self.gpencil }
    pub fn use_scene_lights(&self) -> bool { self.use_scene_lights_flag }
    pub fn use_studio_light(&self) -> bool { self.use_studio_light_flag }
    pub fn use_lookdev_overlay(&self) -> bool {
        self.is_viewport() && self.use_studio_light_flag
    }
    pub fn set_time(&mut self, frame: i32, time: f32) {
        self.frame = frame; self.time = time;
    }
    /// Recalc flags are always requested in viewport; render only on
    /// explicit invalidation. Returned as a bitmask descriptor.
    pub fn get_recalc_flags(&self, invalidated: bool) -> u32 {
        if self.is_viewport() || invalidated { 0xFFFF } else { 0 }
    }
    pub fn needs_planar_probe_passes(&self, planar_probe_count: usize) -> bool {
        planar_probe_count > 0 && !self.is_baking()
    }
    pub fn needs_lightprobe_sphere_passes(&self, dirty_spheres: usize) -> bool {
        dirty_spheres > 0
    }
    pub fn info_get(&self) -> String {
        format!("Eevee {:?} frame {} shaders loaded {:#x}/{:#x}",
                self.mode, self.frame, self.loaded_shaders.0, self.needed_shaders.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shader_loading() {
        let mut i = Instance::default();
        i.init(InstanceMode::Viewport);
        assert!(!i.is_loaded());
        i.loaded_shaders = i.needed_shaders;
        assert!(i.is_loaded());
        assert_eq!(MODULE_ROSTER.len(), 29);
    }
}
