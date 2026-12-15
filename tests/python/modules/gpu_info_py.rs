//! Rust port of upstream Blender test file `tests/python/modules/gpu_info.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/modules/gpu_info.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live bpy GPU platform query omitted; device-info formatting modelled";

//! GPU platform information printed by render-test harnesses.
#[derive(Clone, Debug, PartialEq)]
pub struct GpuInfo { pub vendor: &'static str, pub renderer: &'static str,
    pub version: &'static str, pub backend: &'static str }
impl GpuInfo {
    pub fn summary(&self) -> String {
        format!("{} | {} | {} | {}", self.backend, self.vendor, self.renderer, self.version)
    }
    pub fn is_supported(&self) -> bool { matches!(self.backend, "OPENGL" | "VULKAN" | "METAL") }
}
pub fn collect_gpu_info() -> GpuInfo {
    // Stand-in for the bpy.gpu platform query.
    GpuInfo{vendor:"Unknown", renderer:"Unknown", version:"0.0", backend:"OPENGL"}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn summary_lists_platform_fields() {
        let info = GpuInfo{vendor:"AMD", renderer:"Radeon Vega", version:"4.6", backend:"OPENGL"};
        assert_eq!(info.summary(), "OPENGL | AMD | Radeon Vega | 4.6");
        assert!(info.is_supported());
        assert!(collect_gpu_info().is_supported());
    }
}
