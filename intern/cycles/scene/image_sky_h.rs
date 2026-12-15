//! Rust mirror of upstream `intern/cycles/scene/image_sky.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_sky.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

//! Nishita sky loader declaration.
/// `SkyLoader` parameters (private upstream, accessors here).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SkyLoader {
    pub multiple_scattering: bool,
    pub sun_elevation: f32,
    pub altitude: f32,
    pub air_density: f32,
    pub aerosol_density: f32,
    pub ozone_density: f32,
}
impl SkyLoader {
    pub fn new(multiple_scattering: bool, sun_elevation: f32, altitude: f32,
               air_density: f32, aerosol_density: f32, ozone_density: f32) -> Self {
        Self { multiple_scattering, sun_elevation, altitude,
               air_density, aerosol_density, ozone_density }
    }
    pub fn name(&self) -> &'static str { "sky_multiple_scattering" }
    pub fn equals(&self, other: &SkyLoader) -> bool { self == other }
    pub fn loader_kind(&self) -> &'static str { "sky" }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn equality() {
        let a = SkyLoader::new(true, 0.5, 0.0, 1.0, 1.0, 1.0);
        assert!(a.equals(&a));
        assert!(!a.equals(&SkyLoader::new(false, 0.5, 0.0, 1.0, 1.0, 1.0)));
        assert_eq!(a.name(), "sky_multiple_scattering");
    }
}
