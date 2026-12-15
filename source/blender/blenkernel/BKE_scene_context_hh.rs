//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_scene_context.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Scene-or-sequencer-scene resolution from context.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_scene_context.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";


#[derive(Clone, Debug, Default)]
pub struct SceneContext {
    pub scene_name: Option<String>,
    pub sequencer_scene_name: Option<String>,
    pub use_sequencer_scene: bool,
}
/// The scene to operate on: the sequencer's scene when the sequencer
/// is active and has one, otherwise the context scene.
pub fn scene_or_sequencer_scene_from_context(context: &SceneContext) -> Option<&str> {
    if context.use_sequencer_scene {
        if let Some(name) = &context.sequencer_scene_name { return Some(name); }
    }
    context.scene_name.as_deref()
}
#[cfg(test)]
mod tests { use super::*; #[test] fn resolution() {
    let mut ctx = SceneContext { scene_name: Some("Scene".into()),
        sequencer_scene_name: Some("Seq".into()), use_sequencer_scene: false };
    assert_eq!(scene_or_sequencer_scene_from_context(&ctx), Some("Scene"));
    ctx.use_sequencer_scene = true;
    assert_eq!(scene_or_sequencer_scene_from_context(&ctx), Some("Seq"));
} }
