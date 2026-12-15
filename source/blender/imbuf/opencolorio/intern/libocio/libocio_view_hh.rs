//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_view.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_view.hh";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written-partial: OCIO view replaced by plain data; scope info lazily computed by caller";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gamut { #[default] Unknown, Rec709, P3D65, Rec2020 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransferFunction {
    #[default] Unknown, Srgb, ExtendedSrgb, Gamma18, Gamma22, Gamma24, Gamma26, Pq, Hlg }
#[derive(Clone, Debug, Default)]
pub struct LibOcioView {
    pub index: i32, pub name: String, pub description: String,
    pub hdr: bool, pub data: bool, pub support_emulation: bool,
    pub gamut: Gamut, pub transfer_function: TransferFunction,
    pub display_colorspace: Option<String>,
}
impl LibOcioView {
    #[allow(clippy::too_many_arguments)]
    pub fn new(index: i32, name: &str, description: &str, hdr: bool, data: bool,
               support_emulation: bool, gamut: Gamut,
               transfer_function: TransferFunction,
               display_colorspace: Option<String>) -> Self {
        Self { index, name: name.into(), description: description.into(), hdr, data,
               support_emulation, gamut, transfer_function, display_colorspace }
    }
    pub fn is_hdr(&self) -> bool { self.hdr }
    pub fn support_emulation(&self) -> bool { self.support_emulation }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn view() {
        let v = LibOcioView::new(0, "Standard", "", false, false, true,
            Gamut::Rec709, TransferFunction::Srgb, Some("sRGB".into()));
        assert!(!v.is_hdr());
        assert_eq!(v.gamut, Gamut::Rec709);
    }
}
