//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lookdev.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lookdev.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 228;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU sphere/display passes and node-tree world evaluation omitted; parameters, sphere LOD and module descriptors mirrored";

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookdevParameters {
    pub studio_light_rotation_z: f32,
    pub studio_light_intensity: f32,
    pub background_opacity: f32,
    pub background_blur: f32,
    pub world_opacity: f32,
}
impl Default for LookdevParameters {
    fn default() -> Self {
        Self { studio_light_rotation_z: 0.0, studio_light_intensity: 1.0,
               background_opacity: 1.0, background_blur: 0.0, world_opacity: 1.0 }
    }
}

/// Lookdev world: HDRI/studio-light parameters synced from View3D.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LookdevWorld {
    pub parameters: LookdevParameters,
    pub use_scene_world: bool,
    pub use_scene_lights: bool,
}
impl LookdevWorld {
    pub fn sync(&mut self, params: LookdevParameters) { self.parameters = params; }
    pub fn background_opacity_get(&self) -> f32 {
        if self.use_scene_world { 1.0 } else { self.parameters.background_opacity }
    }
    pub fn background_blur_get(&self) -> f32 { self.parameters.background_blur }
    pub fn intensity_get(&self) -> f32 { self.parameters.studio_light_intensity }
    pub fn world_get(&self) -> &LookdevParameters { &self.parameters }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SphereLod { Low, Medium, High }
impl SphereLod {
    pub fn segments(self) -> (u32, u32) {
        match self { Self::Low => (16, 8), Self::Medium => (32, 16), Self::High => (64, 32) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramebufferDesc { pub name: &'static str }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureDesc { pub name: &'static str }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassDesc { pub name: &'static str }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere {
    pub framebuffer: FramebufferDesc,
    pub color_tx: TextureDesc,
    pub pass: PassDesc,
    pub extent: [u32; 2],
    pub is_metallic: bool,
}
impl Default for Sphere {
    fn default() -> Self {
        Self { framebuffer: FramebufferDesc { name: "Lookdev.Framebuffer" },
               color_tx: TextureDesc { name: "Lookdev.Color" },
               pass: PassDesc { name: "Lookdev.Sphere" },
               extent: [0, 0], is_metallic: false }
    }
}

#[derive(Debug, Clone)]
pub struct LookdevModule {
    pub spheres: [Sphere; Self::NUM_SPHERES],
    pub display_ps: PassDesc,
    pub world_sphere_probe: TextureDesc,
    pub dummy_cryptomatte_tx: TextureDesc,
    pub dummy_aov_color_tx: TextureDesc,
    pub dummy_aov_value_tx: TextureDesc,
    pub world: LookdevWorld,
    pub enabled: bool,
}
impl LookdevModule {
    pub const NUM_SPHERES: usize = 2;
    pub fn calc_level_of_detail(viewport_scale: f32) -> SphereLod {
        if viewport_scale < 0.5 { SphereLod::Low }
        else if viewport_scale < 1.5 { SphereLod::Medium }
        else { SphereLod::High }
    }
    pub fn sphere_get(&self, metallic: bool) -> &Sphere {
        &self.spheres[usize::from(metallic)]
    }
    pub fn init(&mut self, sphere_extent: [u32; 2]) {
        for (i, s) in self.spheres.iter_mut().enumerate() {
            s.extent = sphere_extent;
            s.is_metallic = i == 1;
        }
    }
    pub fn draw(&self) -> usize { if self.enabled { Self::NUM_SPHERES } else { 0 } }
    pub fn display(&self) -> PassDesc { self.display_ps }
}
impl Default for LookdevModule {
    fn default() -> Self {
        Self {
            spheres: [Sphere::default(); Self::NUM_SPHERES],
            display_ps: PassDesc { name: "Lookdev.Display" },
            world_sphere_probe: TextureDesc { name: "world_sphere_probe_" },
            dummy_cryptomatte_tx: TextureDesc { name: "dummy_cryptomatte_tx_" },
            dummy_aov_color_tx: TextureDesc { name: "dummy_aov_color_tx_" },
            dummy_aov_value_tx: TextureDesc { name: "dummy_aov_value_tx_" },
            world: LookdevWorld::default(),
            enabled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lod_and_spheres() {
        assert_eq!(LookdevModule::calc_level_of_detail(0.25), SphereLod::Low);
        assert_eq!(LookdevModule::calc_level_of_detail(2.0), SphereLod::High);
        let mut m = LookdevModule::default();
        m.init([128, 128]);
        assert!(!m.sphere_get(false).is_metallic);
        assert!(m.sphere_get(true).is_metallic);
        assert_eq!(m.draw(), 0);
        m.enabled = true;
        assert_eq!(m.draw(), 2);
    }
}
