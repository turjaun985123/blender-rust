//! Intentionally empty translation unit that exists so the shader builder tool can link.
//!
//! Backend logic over stand-in handles. Native GPU work is recorded as
//! action values for a future backend to replay; nothing here talks to a
//! device. Shader text, where present, is an own-word descriptor string
//! paired with binding descriptors and a CPU mirror of the logic.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_shader_info_baked.cc";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";


/// This unit carries no code by design: the baked shader-info table is
/// generated into other units, and this placeholder keeps the builder
/// tool's link step satisfied. The constants below record that contract.
pub const IS_INTENTIONALLY_EMPTY: bool = true;
pub const BAKED_INFO_COUNT: usize = 0;
/// Names a baked table would provide; empty here by design.
pub fn baked_info_names() -> &'static [&'static str] { &[] }
pub fn has_baked_info(_name: &str) -> bool { false }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn empty_by_design() {
        assert!(IS_INTENTIONALLY_EMPTY);
        assert_eq!(BAKED_INFO_COUNT, 0);
        assert!(baked_info_names().is_empty());
        assert!(!has_baked_info("anything"));
    }
}

