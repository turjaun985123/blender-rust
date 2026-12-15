//! Scene selection from an editor context.
//!
//! When the active space is a sequencer, callers that ask for "the scene"
//! actually want the scene the sequencer is editing, which may differ from
//! the window's scene. Everywhere else the window scene is the answer.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/scene_context.cc";
pub const ORIGINAL_LINES: usize = 22;
pub const STATUS: &str = "written";

/// Minimal scene identity used in place of the full DNA scene block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    pub name: String,
}

impl Scene {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// The slice of editor context this query needs: whether a sequencer space
/// is active, plus the two candidate scenes. Borrowing keeps the result
/// tied to the context lifetime, mirroring the upstream raw pointer.
#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub sequencer_space_active: bool,
    pub scene: Option<&'a Scene>,
    pub sequencer_scene: Option<&'a Scene>,
}

impl<'a> Context<'a> {
    pub fn new(scene: Option<&'a Scene>) -> Self {
        Self {
            sequencer_space_active: false,
            scene,
            sequencer_scene: None,
        }
    }

    pub fn with_sequencer(mut self, sequencer_scene: Option<&'a Scene>) -> Self {
        self.sequencer_space_active = true;
        self.sequencer_scene = sequencer_scene;
        self
    }
}

/// Return the sequencer's scene inside a sequencer space, otherwise the
/// context scene. Either may be absent, hence `Option`.
pub fn scene_or_sequencer_scene_from_context<'a>(ctx: &Context<'a>) -> Option<&'a Scene> {
    if ctx.sequencer_space_active {
        ctx.sequencer_scene
    } else {
        ctx.scene
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_context_returns_window_scene() {
        let scene = Scene::new("Scene");
        let ctx = Context::new(Some(&scene));
        assert_eq!(scene_or_sequencer_scene_from_context(&ctx), Some(&scene));
    }

    #[test]
    fn sequencer_context_prefers_sequencer_scene() {
        let scene = Scene::new("Scene");
        let seq = Scene::new("Edit");
        let ctx = Context::new(Some(&scene)).with_sequencer(Some(&seq));
        assert_eq!(scene_or_sequencer_scene_from_context(&ctx), Some(&seq));
    }

    #[test]
    fn sequencer_without_scene_does_not_fall_back() {
        let scene = Scene::new("Scene");
        let ctx = Context::new(Some(&scene)).with_sequencer(None);
        assert_eq!(scene_or_sequencer_scene_from_context(&ctx), None);
    }

    #[test]
    fn empty_context_is_none() {
        let ctx = Context::new(None);
        assert_eq!(scene_or_sequencer_scene_from_context(&ctx), None);
    }
}
