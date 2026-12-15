//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_studiolight.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Studio-light (HDRI/matcap/solid) registry. Omissions: GPU textures,
//! icon rendering and file loading; flags, lookup and defaults ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_studiolight.h";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial";


pub const STUDIOLIGHT_ICON_ID_TYPE_RADIANCE: i32 = 1 << 0;
pub const STUDIOLIGHT_ICON_ID_TYPE_IRRADIANCE: i32 = 1 << 1;
pub const STUDIOLIGHT_ICON_ID_TYPE_MATCAP: i32 = 1 << 2;
pub const STUDIOLIGHT_ICON_ID_TYPE_MATCAP_FLIPPED: i32 = 1 << 3;
pub const STUDIOLIGHT_MAX_LIGHT: usize = 4;
pub const STUDIOLIGHT_ICON_SIZE: i32 = 96;
pub const STUDIOLIGHT_INTERNAL: i32 = 1 << 0;
pub const STUDIOLIGHT_EXTERNAL_FILE: i32 = 1 << 1;
pub const STUDIOLIGHT_TYPE_STUDIO: i32 = 1 << 2;
pub const STUDIOLIGHT_TYPE_WORLD: i32 = 1 << 3;
pub const STUDIOLIGHT_TYPE_MATCAP: i32 = 1 << 4;
pub const STUDIOLIGHT_EXTERNAL_IMAGE_LOADED: i32 = 1 << 5;
pub const STUDIOLIGHT_EQUIRECT_RADIANCE_GPUTEXTURE: i32 = 1 << 6;
pub const STUDIOLIGHT_USER_DEFINED: i32 = 1 << 7;
pub const STUDIOLIGHT_MATCAP_DIFFUSE_GPUTEXTURE: i32 = 1 << 8;
pub const STUDIOLIGHT_MATCAP_SPECULAR_GPUTEXTURE: i32 = 1 << 9;
pub const STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS: i32 = 1 << 10;
pub const STUDIOLIGHT_FLAG_ALL: i32 = STUDIOLIGHT_INTERNAL | STUDIOLIGHT_EXTERNAL_FILE;
pub const STUDIOLIGHT_ORIENTATIONS_MATERIAL_MODE: i32 = STUDIOLIGHT_TYPE_WORLD;
pub const STUDIOLIGHT_ORIENTATIONS_SOLID: i32 = STUDIOLIGHT_INTERNAL | STUDIOLIGHT_TYPE_STUDIO;
#[derive(Clone, Copy, Debug, Default)]
pub struct SolidLight { pub direction: [f32; 3], pub color: [f32; 3],
    pub specular_color: [f32; 3], pub smooth: f32, pub glossy: f32 }
#[derive(Clone, Debug, Default)]
pub struct StudioLightImage { pub has_ibuf: bool, pub has_gputexture: bool }
#[derive(Clone, Debug)]
pub struct StudioLight {
    pub index: i32, pub flag: i32, pub name: String, pub filepath: String,
    pub icon_id_irradiance: i32, pub icon_id_radiance: i32,
    pub icon_id_matcap: i32, pub icon_id_matcap_flipped: i32,
    pub matcap_diffuse: StudioLightImage, pub matcap_specular: StudioLightImage,
    pub has_equirect_buffer: bool, pub equirect_working_space: String,
    pub light: [SolidLight; STUDIOLIGHT_MAX_LIGHT], pub light_ambient: [f32; 3],
}
impl Default for StudioLight {
    fn default() -> Self { Self { index: 0, flag: 0, name: String::new(), filepath: String::new(),
        icon_id_irradiance: 0, icon_id_radiance: 0, icon_id_matcap: 0, icon_id_matcap_flipped: 0,
        matcap_diffuse: StudioLightImage::default(), matcap_specular: StudioLightImage::default(),
        has_equirect_buffer: false, equirect_working_space: String::new(),
        light: [SolidLight::default(); STUDIOLIGHT_MAX_LIGHT], light_ambient: [0.0; 3] } }
}
impl StudioLight {
    pub fn ensure_flag(&mut self, flag: i32) { self.flag |= flag; }
    pub fn unset_icon_id(&mut self, icon_id: i32) {
        for slot in [&mut self.icon_id_irradiance, &mut self.icon_id_radiance,
                     &mut self.icon_id_matcap, &mut self.icon_id_matcap_flipped] {
            if *slot == icon_id { *slot = 0; }
        }
    }
}
pub fn default_lights() -> ([SolidLight; STUDIOLIGHT_MAX_LIGHT], [f32; 3]) {
    let mk = |d: [f32;3], c: [f32;3]| SolidLight { direction: d, color: c,
        specular_color: c, smooth: 0.5, glossy: 0.5 };
    ([mk([0.0, 0.0, 1.0], [1.0, 1.0, 1.0]), mk([1.0, 0.0, 0.0], [0.5; 3]),
      mk([-1.0, 0.0, 0.0], [0.3; 3]), mk([0.0, 1.0, 0.0], [0.2; 3])], [0.1; 3])
}
#[derive(Default)]
pub struct StudioLightRegistry { lights: Vec<StudioLight> }
impl StudioLightRegistry {
    pub fn init(&mut self) { self.lights.clear(); }
    pub fn free(&mut self) { self.lights.clear(); }
    pub fn load(&mut self, filepath: &str, kind: i32) -> usize {
        let name = filepath.rsplit('/').next().unwrap_or(filepath).to_string();
        let index = self.lights.len() as i32;
        self.lights.push(StudioLight { index, name, filepath: filepath.into(),
            flag: STUDIOLIGHT_EXTERNAL_FILE | kind, ..Default::default() });
        self.lights.len() - 1
    }
    pub fn find(&self, name: &str, flag: i32) -> Option<&StudioLight> {
        self.lights.iter().find(|l| l.name == name && l.flag & flag != 0)
    }
    pub fn find_index(&self, index: i32, flag: i32) -> Option<&StudioLight> {
        self.lights.iter().find(|l| l.index == index && l.flag & flag != 0)
    }
    pub fn find_default(&self, flag: i32) -> Option<&StudioLight> {
        self.lights.iter().find(|l| l.flag & flag != 0)
    }
    pub fn remove(&mut self, name: &str) { self.lights.retain(|l| l.name != name); }
    pub fn list(&self) -> &[StudioLight] { &self.lights }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registry_lookup() {
        let mut r = StudioLightRegistry::default();
        r.load("/hdri/city.exr", STUDIOLIGHT_TYPE_WORLD);
        assert!(r.find("city.exr", STUDIOLIGHT_FLAG_ALL).is_some());
        assert!(r.find_default(STUDIOLIGHT_TYPE_WORLD).is_some());
        assert_eq!(default_lights().0.len(), STUDIOLIGHT_MAX_LIGHT);
    }
}
