//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_display_processor.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_display_processor.hh";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written-partial: OCIO transform objects replaced by step list";

#[derive(Clone, Debug, PartialEq)]
pub enum TransformStep {
    ColorSpace { src: String, dst: String },
    Matrix([[f64; 4]; 4]),
    Exponent([f64; 4]),
    ExponentWithLinear { gamma: f64, offset: f64, inverse: bool },
    RangeClamp { min: Option<f64>, max: Option<f64> },
    Look { src: String, dst: String, looks: String },
    DisplayView { src: String, display: String, view: String, looks_bypass: bool },
    ScopeSpace { display: String, view: String },
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayParameters {
    pub from_colorspace: String, pub view: String, pub display: String,
    pub look: String, pub scale: f32, pub exponent: f32,
    pub temperature: f32, pub tint: f32, pub use_white_balance: bool,
    pub use_hdr_buffer: bool, pub use_hdr_display: bool,
    pub is_image_output: bool, pub use_display_emulation: bool,
    pub use_scope_space: bool, pub inverse: bool,
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn steps() {
        let s = TransformStep::RangeClamp { min: Some(0.0), max: Some(1.0) };
        assert!(matches!(s, TransformStep::RangeClamp { .. }));
    }
}
