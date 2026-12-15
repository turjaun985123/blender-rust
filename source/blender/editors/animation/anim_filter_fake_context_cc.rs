//! Rust port of `source/blender/editors/animation/anim_filter_fake_context.cc`.
//!
//! The regular context functions (`CTX_data_selected_objects()` etc.)
//! cannot be used by the anim-filter system: `ctx_data_get()` prevents
//! infinite recursion by stepping through four sources of a context
//! member (overrides on window manager, area, region, screen) and
//! rejects any further call. Since the filter code itself constructs
//! screen context members, it re-implements the two queries it needs
//! directly on the active view layer.
//!
//! The window/scene/view-layer access is a stand-in; the base
//! selection/visibility predicates (`BASE_SELECTED` / `BASE_VISIBLE`)
//! and the iteration are real logic.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/animation/anim_filter_fake_context.cc";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written";

pub type ObjectRef = u32;

/// Base flags relevant to the two predicates (subset of `Base::flag`
/// and the object visibility state they consult).
pub mod base_flag {
    pub const SELECTED: u32 = 1 << 0;
    /// Object hidden in the viewport, already resolved into the base
    /// by view-layer sync.
    pub const HIDDEN: u32 = 1 << 1;
    /// Base excluded by the view layer / collection visibility.
    pub const EXCLUDED: u32 = 1 << 2;
}

/// One `Base` of the synced view layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Base {
    pub object: ObjectRef,
    pub flag: u32,
    /// Local-view membership when a `View3D` is present; `None` models
    /// "no viewport" (the original passes a possibly-null `v3d`).
    pub in_local_view: Option<bool>,
}

impl Base {
    pub fn new(object: ObjectRef, flag: u32) -> Self {
        Self { object, flag, in_local_view: None }
    }
    pub fn with_local_view(mut self, inside: bool) -> Self {
        self.in_local_view = Some(inside);
        self
    }
}

/// `BASE_VISIBLE(v3d, base)`: visible in the view layer and, when a
/// viewport with local view is present, inside that local view.
pub fn base_visible(base: &Base) -> bool {
    if base.flag & (base_flag::HIDDEN | base_flag::EXCLUDED) != 0 {
        return false;
    }
    base.in_local_view.unwrap_or(true)
}

/// `BASE_SELECTED(v3d, base)`: selected and visible (a hidden object
/// cannot contribute selected channels).
pub fn base_selected(base: &Base) -> bool {
    base.flag & base_flag::SELECTED != 0 && base_visible(base)
}

/// Stand-in for the context pieces `foreach_base_in_view_layer` reads:
/// main, window, optional View3D, active scene and view layer. The
/// original calls `BKE_view_layer_synced_ensure` before iterating;
/// that sync is recorded as an action for the depsgraph layer.
#[derive(Clone, Debug, Default)]
pub struct FakeContext {
    pub has_main: bool,
    pub has_window: bool,
    pub has_view3d: bool,
    pub scene: Option<u32>,
    pub view_layer: Option<u32>,
    pub bases: Vec<Base>,
    /// Recorded side effects (view-layer sync) in call order.
    pub actions: Vec<&'static str>,
}

impl FakeContext {
    /// `foreach_base_in_view_layer`: ensure the view layer is synced,
    /// then visit every base. Without a window/scene/view layer there
    /// is nothing to visit.
    pub fn foreach_base_in_view_layer(&mut self, mut visit: impl FnMut(&Base)) {
        if !self.has_main || !self.has_window || self.scene.is_none() || self.view_layer.is_none()
        {
            return;
        }
        self.actions.push("BKE_view_layer_synced_ensure");
        for base in &self.bases {
            visit(base);
        }
    }
}

/// Copy of `screen_ctx_selected_objects()`.
pub fn fake_ctx_selected_objects(ctx: &mut FakeContext) -> Vec<ObjectRef> {
    let mut selected = Vec::new();
    ctx.foreach_base_in_view_layer(|base| {
        if base_selected(base) {
            selected.push(base.object);
        }
    });
    selected
}

/// Copy of `screen_ctx_visible_objects()`.
pub fn fake_ctx_visible_objects(ctx: &mut FakeContext) -> Vec<ObjectRef> {
    let mut visible = Vec::new();
    ctx.foreach_base_in_view_layer(|base| {
        if base_visible(base) {
            visible.push(base.object);
        }
    });
    visible
}

#[cfg(test)]
mod tests {
    use super::base_flag::*;
    use super::*;

    fn ctx() -> FakeContext {
        FakeContext {
            has_main: true,
            has_window: true,
            has_view3d: true,
            scene: Some(1),
            view_layer: Some(2),
            bases: vec![
                Base::new(10, SELECTED),
                Base::new(11, 0),
                Base::new(12, SELECTED | HIDDEN),
                Base::new(13, SELECTED).with_local_view(false),
                Base::new(14, EXCLUDED),
            ],
            actions: Vec::new(),
        }
    }

    #[test]
    fn selected_requires_visible_and_local_view() {
        let mut c = ctx();
        assert_eq!(fake_ctx_selected_objects(&mut c), vec![10]);
        assert_eq!(c.actions, vec!["BKE_view_layer_synced_ensure"]);
    }

    #[test]
    fn visible_excludes_hidden_excluded_and_outside_local_view() {
        let mut c = ctx();
        assert_eq!(fake_ctx_visible_objects(&mut c), vec![10, 11]);
    }

    #[test]
    fn missing_window_yields_nothing_and_no_sync() {
        let mut c = ctx();
        c.has_window = false;
        assert!(fake_ctx_selected_objects(&mut c).is_empty());
        assert!(c.actions.is_empty());
    }

    #[test]
    fn no_viewport_ignores_local_view() {
        let base = Base::new(1, SELECTED);
        assert!(base_selected(&base));
        assert!(base_visible(&base));
    }
}
