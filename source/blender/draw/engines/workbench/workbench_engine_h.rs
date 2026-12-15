//! Port of upstream Blender `source/blender/draw/engines/workbench/workbench_engine.h` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/workbench/workbench_engine.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

//! Public engine entry point declarations.

/// Render-engine type descriptor stand-in (idname/name/flags).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderEngineType {
    pub idname: &'static str,
    pub name: &'static str,
    pub internal: bool,
    pub use_stereo_viewport: bool,
    pub use_gpu_context: bool,
}

/// The viewport Workbench engine type registered upstream.
pub const DRW_ENGINE_VIEWPORT_WORKBENCH_TYPE: RenderEngineType = RenderEngineType {
    idname: "BLENDER_WORKBENCH", name: "Workbench",
    internal: true, use_stereo_viewport: true, use_gpu_context: true,
};

/// Engine factory handle: creates instances and frees static (shader) state.
#[derive(Debug, Default)]
pub struct Engine { pub instances_created: u64, pub static_freed: bool }

impl Engine {
    pub fn create_instance(&mut self) -> u64 {
        self.instances_created += 1;
        self.instances_created
    }
    pub fn free_static(&mut self) { self.static_freed = true; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor() {
        assert_eq!(DRW_ENGINE_VIEWPORT_WORKBENCH_TYPE.idname, "BLENDER_WORKBENCH");
        let mut e = Engine::default();
        assert_eq!(e.create_instance(), 1);
        e.free_static();
        assert!(e.static_freed);
    }
}
