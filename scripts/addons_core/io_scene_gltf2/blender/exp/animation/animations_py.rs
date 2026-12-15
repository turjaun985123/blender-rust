//! Rust port of `exp/animation/animations.py`: dispatch to the
//! action/scene/NLA-track animation gatherers by export mode.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/animations.py";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written";

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationMode {
    ActiveActions,
    Actions,
    Broadcast,
    Scene,
    NlaTracks,
}

impl AnimationMode {
    pub fn from_setting(s: &str) -> Option<Self> {
        Some(match s {
            "ACTIVE_ACTIONS" => AnimationMode::ActiveActions,
            "ACTIONS" => AnimationMode::Actions,
            "BROADCAST" => AnimationMode::Broadcast,
            "SCENE" => AnimationMode::Scene,
            "NLA_TRACKS" => AnimationMode::NlaTracks,
            _ => return None,
        })
    }
    pub fn setting_name(self) -> &'static str {
        match self {
            AnimationMode::ActiveActions => "ACTIVE_ACTIONS",
            AnimationMode::Actions => "ACTIONS",
            AnimationMode::Broadcast => "BROADCAST",
            AnimationMode::Scene => "SCENE",
            AnimationMode::NlaTracks => "NLA_TRACKS",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AnimationExportState {
    pub ranges: HashMap<String, HashMap<String, (i64, i64)>>,
    pub slide: HashMap<String, HashMap<String, i64>>,
}

/// `gather_animations`: resets ranges/slide, then dispatches. The three
/// gatherers are supplied by the caller (they live in sibling modules).
pub fn gather_animations<T>(
    mode: AnimationMode,
    state: &mut AnimationExportState,
    gather_actions: impl FnOnce(&mut AnimationExportState) -> T,
    gather_scene: impl FnOnce(&mut AnimationExportState) -> T,
    gather_tracks: impl FnOnce(&mut AnimationExportState) -> T,
) -> T {
    state.ranges.clear();
    state.slide.clear();
    match mode {
        AnimationMode::ActiveActions | AnimationMode::Actions | AnimationMode::Broadcast => {
            gather_actions(state)
        }
        AnimationMode::Scene => gather_scene(state),
        AnimationMode::NlaTracks => gather_tracks(state),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dispatch_and_reset() {
        let mut state = AnimationExportState::default();
        state.slide.insert("x".into(), HashMap::new());
        let which = gather_animations(
            AnimationMode::NlaTracks,
            &mut state,
            |_| "actions",
            |_| "scene",
            |_| "tracks",
        );
        assert_eq!(which, "tracks");
        assert!(state.slide.is_empty());
        assert_eq!(AnimationMode::from_setting("SCENE"), Some(AnimationMode::Scene));
    }
}
