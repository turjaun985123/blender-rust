//! Rust mirror of upstream `intern/cycles/scene/image_sky.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_sky.cpp";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial: Nishita sky LUT precompute replaced by caller-supplied pixel fill";

//! Sky loader implementation: fixed 512x256 float4 metadata.
pub const SKY_WIDTH: i32 = 512;
pub const SKY_HEIGHT: i32 = 256;
pub const SKY_CHANNELS: i32 = 3;
pub const IMAGE_DATA_TYPE_FLOAT4: i32 = 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: i32, pub height: i32, pub channels: i32, pub data_type: i32,
    pub is_compressible_as_srgb: bool }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyLoader {
    pub multiple_scattering: bool, pub sun_elevation: f32,
    pub altitude: f32, pub air_density: f32, pub aerosol_density: f32,
    pub ozone_density: f32 }
impl SkyLoader {
    pub fn new(multiple_scattering: bool, sun_elevation: f32, altitude: f32,
               air_density: f32, aerosol_density: f32, ozone_density: f32)
        -> Self {
        Self { multiple_scattering, sun_elevation, altitude, air_density,
               aerosol_density, ozone_density } }
    pub fn load_metadata(&self, metadata: &mut ImageMetaData) -> bool {
        metadata.width = SKY_WIDTH;
        metadata.height = SKY_HEIGHT;
        metadata.channels = SKY_CHANNELS;
        metadata.data_type = IMAGE_DATA_TYPE_FLOAT4;
        metadata.is_compressible_as_srgb = false;
        true
    }
    /// `fill` stands in for the Nishita single/multiple-scattering
    /// precompute; it receives (width, height, channels, params).
    pub fn load_pixels<F: FnMut(&mut [f32], i32, i32, i32, &SkyLoader)>(
        &self, metadata: &ImageMetaData, pixels: &mut [f32],
        mut fill: F) -> bool {
        fill(pixels, metadata.width, metadata.height, metadata.channels, self);
        true
    }
    pub fn name(&self) -> &'static str { "sky_multiple_scattering" }
    pub fn equals(&self, other: &SkyLoader) -> bool { self == other }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn metadata_and_pixels() {
        let sky = SkyLoader::new(true, 0.5, 0.0, 1.0, 1.0, 1.0);
        let mut md = ImageMetaData::default();
        assert!(sky.load_metadata(&mut md));
        assert_eq!((md.width, md.height, md.channels), (512, 256, 3));
        assert!(!md.is_compressible_as_srgb);
        let mut px = vec![0.0f32; 4];
        assert!(sky.load_pixels(&md, &mut px, |p, w, h, c, s| {
            assert_eq!((w, h, c), (512, 256, 3));
            assert!(s.multiple_scattering);
            p.fill(1.0);
        }));
        assert_eq!(px, vec![1.0; 4]);
    }
}
