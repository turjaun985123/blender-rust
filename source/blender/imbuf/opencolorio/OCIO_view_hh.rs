//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_view.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_view.hh";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gamut { #[default] Unknown, Rec709, P3D65, Rec2020 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransferFunction {
    #[default] Unknown, Srgb, ExtendedSrgb, Gamma18, Gamma22, Gamma24, Gamma26, Pq, Hlg,
}
impl TransferFunction {
    pub fn gamma(self) -> Option<f32> {
        match self {
            TransferFunction::Gamma18 => Some(1.8),
            TransferFunction::Gamma22 => Some(2.2),
            TransferFunction::Gamma24 => Some(2.4),
            TransferFunction::Gamma26 => Some(2.6),
            _ => None,
        }
    }
    /// Peak linear value relative to 100-nit SDR white, when bounded.
    pub fn clamp_max(self) -> Option<f64> {
        match self {
            TransferFunction::Srgb | TransferFunction::Gamma18
            | TransferFunction::Gamma22 | TransferFunction::Gamma24
            | TransferFunction::Gamma26 => Some(1.0),
            TransferFunction::Pq => Some(100.0),
            TransferFunction::Hlg => Some(10.0),
            TransferFunction::ExtendedSrgb | TransferFunction::Unknown => None,
        }
    }
}
pub trait View {
    fn index(&self) -> i32;
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn is_hdr(&self) -> bool;
    fn support_emulation(&self) -> bool;
    fn gamut(&self) -> Gamut;
    fn transfer_function(&self) -> TransferFunction;
    fn display_colorspace_name(&self) -> Option<&str>;
    fn max_nits(&self) -> i32 { 0 }
}
#[derive(Clone, Debug, Default)]
pub struct ViewInfo {
    pub index: i32, pub name: String, pub description: String,
    pub hdr: bool, pub emulation: bool, pub gamut: Gamut,
    pub transfer: TransferFunction, pub display_colorspace: Option<String>,
    pub max_nits: i32,
}
impl View for ViewInfo {
    fn index(&self) -> i32 { self.index }
    fn name(&self) -> &str { &self.name }
    fn description(&self) -> &str { &self.description }
    fn is_hdr(&self) -> bool { self.hdr }
    fn support_emulation(&self) -> bool { self.emulation }
    fn gamut(&self) -> Gamut { self.gamut }
    fn transfer_function(&self) -> TransferFunction { self.transfer }
    fn display_colorspace_name(&self) -> Option<&str> {
        self.display_colorspace.as_deref() }
    fn max_nits(&self) -> i32 { self.max_nits }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn transfer() {
        assert_eq!(TransferFunction::Gamma24.gamma(), Some(2.4));
        assert_eq!(TransferFunction::Pq.clamp_max(), Some(100.0));
        assert_eq!(Gamut::default(), Gamut::Unknown);
    }
}
