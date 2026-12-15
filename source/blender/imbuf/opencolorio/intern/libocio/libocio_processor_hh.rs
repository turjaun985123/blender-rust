//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_processor.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_processor.hh";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: OCIO processor handle replaced by request record";

#[derive(Clone, Debug, PartialEq)]
pub struct ProcessorRequest {
    pub from_config_id: u64, pub from_colorspace: String,
    pub to_config_id: u64, pub to_colorspace: String, pub silent: bool,
}
impl ProcessorRequest {
    pub fn within_config(config_id: u64, from: &str, to: &str, silent: bool) -> Self {
        Self { from_config_id: config_id, from_colorspace: from.into(),
               to_config_id: config_id, to_colorspace: to.into(), silent } }
    pub fn between_configs(from_config: u64, from: &str,
                           to_config: u64, to: &str) -> Self {
        Self { from_config_id: from_config, from_colorspace: from.into(),
               to_config_id: to_config, to_colorspace: to.into(), silent: true } }
    pub fn is_identity(&self) -> bool {
        self.from_config_id == self.to_config_id
            && self.from_colorspace == self.to_colorspace }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn requests() {
        assert!(ProcessorRequest::within_config(1, "sRGB", "sRGB", false).is_identity());
        assert!(!ProcessorRequest::between_configs(1, "sRGB", 2, "sRGB").is_identity());
    }
}
