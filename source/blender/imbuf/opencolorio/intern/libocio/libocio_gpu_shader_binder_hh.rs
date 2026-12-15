//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_gpu_shader_binder.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_gpu_shader_binder.hh";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written-partial: GPU binder subclass represented by construction plan";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderConstruction {
    pub from_colorspace: String, pub view: String, pub display: String,
    pub look: String, pub use_hdr_buffer: bool,
    pub use_display_emulation: bool, pub use_scope_space: bool,
    pub scene_linear_only: bool, pub valid: bool,
}
impl ShaderConstruction {
    pub fn display(from: &str, view: &str, display: &str, look: &str) -> Self {
        Self { from_colorspace: from.into(), view: view.into(),
               display: display.into(), look: look.into(), ..Default::default() } }
    pub fn scene_linear(from: &str) -> Self {
        Self { from_colorspace: from.into(), scene_linear_only: true,
               ..Default::default() } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn plans() {
        assert!(ShaderConstruction::scene_linear("sRGB").scene_linear_only);
        assert!(!ShaderConstruction::display("sRGB", "AgX", "sRGB", "None")
            .scene_linear_only);
    }
}
