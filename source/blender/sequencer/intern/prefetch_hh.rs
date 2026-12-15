//! Rust port of upstream Blender file `source/blender/sequencer/intern/prefetch.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/prefetch.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

//! Declarations for the prefetch job (see prefetch_cc).

pub const SEQ_CACHE_PREFETCH_ENABLE: u32 = 1 << 10;

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub has_editing: bool,
    pub cache_flag: u32,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene_name: String,
    pub is_prefetch_render: bool,
    pub rectx: i32,
    pub recty: i32,
}

/// Operations the header exposes; state lives in the prefetch job itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefetchOp {
    Start,
    Free,
    JobIsRunning,
    GetTimeRange,
    GetOriginalScene,
    GetOriginalSceneAndStrip,
}

pub const PREFETCH_OPS: [PrefetchOp; 6] = [
    PrefetchOp::Start,
    PrefetchOp::Free,
    PrefetchOp::JobIsRunning,
    PrefetchOp::GetTimeRange,
    PrefetchOp::GetOriginalScene,
    PrefetchOp::GetOriginalSceneAndStrip,
];

/// "Impossible" range reported when no job is running.
pub fn no_prefetch_range() -> (i32, i32) { (i32::MIN, i32::MIN) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_sentinel() {
        assert_eq!(no_prefetch_range(), (i32::MIN, i32::MIN));
        assert_eq!(PREFETCH_OPS.len(), 6);
    }
}
