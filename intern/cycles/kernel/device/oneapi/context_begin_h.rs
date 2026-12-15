//! Rust port of upstream Blender file `intern/cycles/kernel/device/oneapi/context_begin.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/oneapi/context_begin.h";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

/// ONEAPIKernelContext extends KernelParamsOneAPI and embeds the GPU
/// image code, or the software texturing code when that is enabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Texturing { Hardware, Software }
pub fn texturing(software_texturing_enabled: bool) -> Texturing {
    if software_texturing_enabled { Texturing::Software } else { Texturing::Hardware }
}
pub fn image_include(t: Texturing) -> &'static str {
    match t { Texturing::Hardware => "kernel/device/gpu/image.h",
              Texturing::Software => "kernel/util/image.h" }
}
#[derive(Clone, Debug, Default)]
pub struct OneapiKernelContext {
    pub data_words: Vec<u32>, pub integrator_state_len: usize,
    pub texturing: Option<Texturing>, pub nanovdb: bool,
}
impl OneapiKernelContext {
    pub fn new(software_texturing: bool) -> Self {
        Self { texturing: Some(texturing(software_texturing)), nanovdb: true,
               ..Default::default() }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn context() {
        assert_eq!(image_include(texturing(false)), "kernel/device/gpu/image.h");
        assert_eq!(image_include(texturing(true)), "kernel/util/image.h");
    }
}
