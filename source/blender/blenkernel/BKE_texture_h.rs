//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_texture.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Legacy texture datablock API. Omissions: image sampling/pool and
//! DNA Tex/MTex storage; defaults, mapping/color mapping and active
//! slot logic are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_texture.h";
pub const ORIGINAL_LINES: u32 = 87;
pub const STATUS: &str = "written-partial";


pub const MAXCOLORBAND: usize = 32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i16)]
pub enum TexType { #[default] None = 0, Clouds = 1, Wood = 2, Marble = 3, Magic = 4,
    Blend = 5, Stucci = 6, Noise = 7, Image = 8, Plugin = 9, Voronoi = 10,
    Musgrave = 11, DistNoise = 12, PointDensity = 13, VoxelData = 14, Ocean = 15 }
#[derive(Clone, Debug)]
pub struct Tex {
    pub name: String, pub tex_type: TexType, pub use_nodes: bool,
    pub preview: bool, pub uses_time: bool,
}
impl Tex {
    pub fn new(name: &str) -> Self { Self { name: name.into(), tex_type: TexType::None,
        use_nodes: false, preview: false, uses_time: false } }
    pub fn set_type(&mut self, t: TexType) { self.tex_type = t; }
    pub fn depends_on_time(&self) -> bool { self.uses_time }
    pub fn is_image_user(&self) -> bool { self.tex_type == TexType::Image }
}
#[derive(Clone, Debug, Default)]
pub struct MTex {
    pub tex_name: Option<String>, pub ofs: [f32; 3], pub size: [f32; 3],
    pub texflag: i32, pub mapto: i32, pub colfac: f32, pub varfac: f32,
}
impl MTex {
    pub fn default_mtex() -> Self { Self { size: [1.0; 3], colfac: 1.0, varfac: 1.0,
        ..Default::default() } }
}
#[derive(Clone, Debug)]
pub struct TexMapping {
    pub mapping_type: i32, pub translation: [f32; 3], pub rotation: [f32; 3],
    pub scale: [f32; 3], pub min: [f32; 3], pub max: [f32; 3],
}
impl TexMapping {
    pub fn add(mapping_type: i32) -> Self { let mut m = Self { mapping_type,
        translation: [0.0; 3], rotation: [0.0; 3], scale: [1.0; 3],
        min: [0.0; 3], max: [1.0; 3] }; m.init(); m }
    pub fn init(&mut self) { if self.scale == [0.0; 3] { self.scale = [1.0; 3]; } }
    pub fn apply(&self, co: [f32; 3]) -> [f32; 3] {
        [co[0] * self.scale[0] + self.translation[0],
         co[1] * self.scale[1] + self.translation[1],
         co[2] * self.scale[2] + self.translation[2]]
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ColorBandPoint { pub pos: f32, pub color: [f32; 4] }
#[derive(Clone, Debug)]
pub struct ColorMapping {
    pub blend_color: [f32; 3], pub blend_factor: f32, pub brightness: f32,
    pub contrast: f32, pub saturation: f32, pub hue: f32,
    pub colorband: Vec<ColorBandPoint>,
}
impl Default for ColorMapping {
    fn default() -> Self { Self { blend_color: [1.0; 3], blend_factor: 0.0,
        brightness: 1.0, contrast: 1.0, saturation: 1.0, hue: 0.5, colorband: Vec::new() } }
}
impl ColorMapping {
    pub fn apply(&self, color: [f32; 3]) -> [f32; 3] {
        let mut out = [0.0; 3];
        for i in 0..3 {
            let c = color[i] * self.brightness;
            out[i] = (c - 0.5) * self.contrast + 0.5;
            out[i] += (self.blend_color[i] - out[i]) * self.blend_factor;
        }
        out
    }
    pub fn add_colorband_point(&mut self, p: ColorBandPoint) -> bool {
        if self.colorband.len() >= MAXCOLORBAND { return false; }
        self.colorband.push(p);
        self.colorband.sort_by(|a, b| a.pos.partial_cmp(&b.pos).unwrap());
        true
    }
}
#[derive(Clone, Debug, Default)]
pub struct TexResult { pub color: [f32; 4], pub tin: f32 }
#[derive(Default)]
pub struct TextureSlots { pub slots: Vec<Option<MTex>>, pub active: i16 }
impl TextureSlots {
    pub fn active_mtex(&self) -> Option<&MTex> {
        self.slots.get(self.active as usize).and_then(|s| s.as_ref())
    }
    pub fn set_active(&mut self, act: i16) {
        if act >= 0 && (act as usize) < self.slots.len() { self.active = act; }
    }
    pub fn add_id(&mut self, slot: usize) -> &mut MTex {
        if slot >= self.slots.len() { self.slots.resize_with(slot + 1, || None); }
        self.slots[slot].get_or_insert_with(MTex::default_mtex)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults_and_slots() {
        let mut slots = TextureSlots::default();
        slots.add_id(2).tex_name = Some("Tex".into());
        slots.set_active(2);
        assert_eq!(slots.active_mtex().unwrap().tex_name.as_deref(), Some("Tex"));
        assert_eq!(TexMapping::add(0).apply([1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert_eq!(ColorMapping::default().apply([0.5; 3]), [0.5; 3]);
    }
}
