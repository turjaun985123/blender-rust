//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_materials.cc` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_materials.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: image/node GPU texture acquisition recorded as plan; color-management transform approximated by sRGB decode";

//! Material color derivation and texture-node sampler state extraction.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Material { pub base_color: [f32; 3], pub packed_data: u32 }

pub fn unit_float_to_uchar_clamp(v: f32) -> u32 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32
}

impl Material {
    pub fn from_color(color: [f32; 3]) -> Self {
        Self { base_color: color, packed_data: Self::pack_data(0.0, 0.4, 1.0) }
    }
    pub fn from_material(rgba: [f32; 4], metallic: f32, roughness: f32) -> Self {
        Self { base_color: [rgba[0], rgba[1], rgba[2]],
               packed_data: Self::pack_data(metallic, roughness, rgba[3]) }
    }
    /// Object color, or a hash-derived random color when `random` is set.
    /// `name_hash`/`lib_hash` stand in for the murmur string hashes upstream.
    pub fn from_object(object_color: [f32; 4], random: bool,
                       name_hash: u32, lib_hash: Option<u32>) -> Self {
        let base_color = if random {
            let mut hash = name_hash;
            if let Some(lib) = lib_hash { hash = hash.wrapping_mul(13) ^ lib; }
            let hue = hash_int_01(hash);
            let rgb = hsv_to_rgb([hue, 0.5, 0.8]);
            [srgb_to_linear(rgb[0]), srgb_to_linear(rgb[1]), srgb_to_linear(rgb[2])]
        } else { [object_color[0], object_color[1], object_color[2]] };
        Self { base_color, packed_data: Self::pack_data(0.0, 0.4, object_color[3]) }
    }
    /// alpha<<16 | sqrt(roughness)<<8 | metallic, each a clamped byte.
    pub fn pack_data(metallic: f32, roughness: f32, alpha: f32) -> u32 {
        (unit_float_to_uchar_clamp(alpha) << 16)
            | (unit_float_to_uchar_clamp(roughness.max(0.0).sqrt()) << 8)
            | unit_float_to_uchar_clamp(metallic)
    }
    pub fn is_transparent(&self) -> bool {
        const FULL_ALPHA: u32 = 0x00ff_0000;
        self.packed_data & FULL_ALPHA != FULL_ALPHA
    }
}

pub fn hash_int_01(hash: u32) -> f32 { (hash & 0x00ff_ffff) as f32 / 0x0100_0000 as f32 }
pub fn srgb_to_linear(v: f32) -> f32 {
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
pub fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let (h, s, v) = (hsv[0].rem_euclid(1.0) * 6.0, hsv[1], hsv[2]);
    let f = h - h.floor();
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match h as i32 % 6 {
        0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t],
        3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtendMode { Extend, Repeat, MirroredRepeat, ClampToBorder }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageExtension { Extend, Repeat, Mirror, Clip }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlphaMode { Premul, Ignore, ChannelPacked, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TexNodeKind { Image, Environment, Unsupported }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplerState { pub linear_filter: bool, pub extend_x: ExtendMode, pub extend_yz: ExtendMode }
impl Default for SamplerState {
    fn default() -> Self { Self { linear_filter: true,
        extend_x: ExtendMode::Extend, extend_yz: ExtendMode::Extend } }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MaterialTexture {
    pub name: Option<String>,
    pub has_texture: bool,
    pub has_tile_mapping: bool,
    pub sampler_state: SamplerState,
    pub premultiplied: bool,
    pub alpha_cutoff: bool,
}

impl MaterialTexture {
    /// Mirrors node-driven construction; `None` image/node leaves defaults.
    pub fn from_node(node: Option<(TexNodeKind, bool, ImageExtension)>,
                     image: Option<(&str, AlphaMode, bool)>) -> Self {
        let (Some((kind, closest_interp, extension)), Some((name, alpha, tiles))) =
            (node, image) else { return Self::default() };
        let mut sampler = SamplerState { linear_filter: !closest_interp, ..Default::default() };
        if kind == TexNodeKind::Image {
            let mode = match extension {
                ImageExtension::Extend => ExtendMode::Extend,
                ImageExtension::Repeat => ExtendMode::Repeat,
                ImageExtension::Mirror => ExtendMode::MirroredRepeat,
                ImageExtension::Clip => ExtendMode::ClampToBorder,
            };
            sampler.extend_x = mode;
            sampler.extend_yz = mode;
        }
        Self { name: Some(name.to_string()), has_texture: true, has_tile_mapping: tiles,
               sampler_state: sampler,
               premultiplied: alpha == AlphaMode::Premul,
               alpha_cutoff: !matches!(alpha, AlphaMode::Ignore | AlphaMode::ChannelPacked) }
    }
    pub fn from_image(name: &str, alpha: AlphaMode, tiles: bool) -> Self {
        Self { name: Some(name.to_string()), has_texture: true, has_tile_mapping: tiles,
               premultiplied: alpha == AlphaMode::Premul,
               alpha_cutoff: !matches!(alpha, AlphaMode::Ignore | AlphaMode::ChannelPacked),
               ..Default::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn packing() {
        assert_eq!(Material::pack_data(0.0, 0.4, 1.0) >> 16, 255);
        assert!(!Material::from_color([1.0; 3]).is_transparent());
        assert!(Material::from_material([0.0, 0.0, 0.0, 0.5], 0.0, 0.4).is_transparent());
    }
    #[test] fn texture_state() {
        let t = MaterialTexture::from_node(
            Some((TexNodeKind::Image, true, ImageExtension::Mirror)),
            Some(("img", AlphaMode::Premul, false)));
        assert!(!t.sampler_state.linear_filter);
        assert_eq!(t.sampler_state.extend_x, ExtendMode::MirroredRepeat);
        assert!(t.premultiplied && t.alpha_cutoff);
        assert!(!MaterialTexture::from_image("i", AlphaMode::Ignore, false).alpha_cutoff);
    }
}
