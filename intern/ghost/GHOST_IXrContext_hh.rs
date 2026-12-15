//! Conversion of upstream Blender file `intern/ghost/GHOST_IXrContext.hh`.
//!
//! XR context interface: session lifecycle, view drawing, error dispatch
//! and the graphics-context / draw-view / passthrough callback hooks.
//! Ghost convention: stand-in session ids, actions recorded, no OpenXR.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_IXrContext.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written";

pub type XrSessionId = u64;
pub type ContextId = u64;
pub type CustomDataId = u64;

/// Stand-in for `GHOST_XrSessionBeginInfo` (opaque here; the real fields
/// live in the XR headers).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XrSessionBeginInfo {
    pub custom_data: CustomDataId,
}
/// Stand-in for `GHOST_XrException`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XrException {
    pub message: String,
}
/// `GHOST_XrGraphicsContextBindFn` / `...UnbindFn` (verified signatures).
pub type GraphicsContextBindFn = fn() -> Option<ContextId>;
pub type GraphicsContextUnbindFn = fn(context: ContextId);
/// `GHOST_XrDrawViewFn`: draw-view info is passed by id stand-in.
pub type DrawViewFn = fn(draw_view: u64, custom_data: CustomDataId);
pub type PassthroughEnabledFn = fn(custom_data: CustomDataId) -> bool;
pub type DisablePassthroughFn = fn(custom_data: CustomDataId);

/// Recorded XR action (OS/runtime call stand-in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum XrAction {
    StartSession,
    EndSession,
    DrawSessionViews(CustomDataId),
    DispatchError(String),
}

/// `GHOST_IXrContext` interface.
pub trait IXrContext {
    fn start_session(&mut self, begin_info: &XrSessionBeginInfo);
    fn end_session(&mut self);
    fn is_session_running(&self) -> bool;
    fn draw_session_views(&mut self, draw_custom_data: CustomDataId);
    /// Session handle for the C API; `None` when no session exists.
    fn session(&self) -> Option<XrSessionId>;
    fn dispatch_error_message(&mut self, error: &XrException);
    fn set_graphics_context_bind_funcs(
        &mut self,
        bind: Option<GraphicsContextBindFn>,
        unbind: Option<GraphicsContextUnbindFn>,
    );
    fn set_draw_view_func(&mut self, f: Option<DrawViewFn>);
    fn set_passthrough_enabled_func(&mut self, f: Option<PassthroughEnabledFn>);
    fn set_disable_passthrough_func(&mut self, f: Option<DisablePassthroughFn>);
    fn needs_upside_down_drawing(&self) -> bool;
}

/// Stand-in XR context with session state machine + recorded actions.
#[derive(Clone, Debug, Default)]
pub struct FakeXrContext {
    session: Option<XrSessionId>,
    next_session: XrSessionId,
    pub upside_down: bool,
    pub actions: Vec<XrAction>,
    pub bind_fn: Option<GraphicsContextBindFn>,
    pub unbind_fn: Option<GraphicsContextUnbindFn>,
    pub draw_view_fn: Option<DrawViewFn>,
    pub passthrough_enabled_fn: Option<PassthroughEnabledFn>,
    pub disable_passthrough_fn: Option<DisablePassthroughFn>,
}
impl IXrContext for FakeXrContext {
    fn start_session(&mut self, _begin_info: &XrSessionBeginInfo) {
        if self.session.is_none() {
            self.next_session += 1;
            self.session = Some(self.next_session);
            self.actions.push(XrAction::StartSession);
        }
    }
    fn end_session(&mut self) {
        if self.session.take().is_some() {
            self.actions.push(XrAction::EndSession);
        }
    }
    fn is_session_running(&self) -> bool { self.session.is_some() }
    fn draw_session_views(&mut self, draw_custom_data: CustomDataId) {
        if self.is_session_running() {
            self.actions.push(XrAction::DrawSessionViews(draw_custom_data));
        }
    }
    fn session(&self) -> Option<XrSessionId> { self.session }
    fn dispatch_error_message(&mut self, error: &XrException) {
        self.actions.push(XrAction::DispatchError(error.message.clone()));
    }
    fn set_graphics_context_bind_funcs(
        &mut self,
        bind: Option<GraphicsContextBindFn>,
        unbind: Option<GraphicsContextUnbindFn>,
    ) {
        self.bind_fn = bind;
        self.unbind_fn = unbind;
    }
    fn set_draw_view_func(&mut self, f: Option<DrawViewFn>) { self.draw_view_fn = f; }
    fn set_passthrough_enabled_func(&mut self, f: Option<PassthroughEnabledFn>) {
        self.passthrough_enabled_fn = f;
    }
    fn set_disable_passthrough_func(&mut self, f: Option<DisablePassthroughFn>) {
        self.disable_passthrough_fn = f;
    }
    fn needs_upside_down_drawing(&self) -> bool { self.upside_down }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_lifecycle() {
        let mut xr = FakeXrContext::default();
        assert!(!xr.is_session_running() && xr.session().is_none());
        xr.draw_session_views(1); // no session: ignored
        xr.start_session(&XrSessionBeginInfo::default());
        xr.start_session(&XrSessionBeginInfo::default()); // already running
        assert!(xr.is_session_running() && xr.session() == Some(1));
        xr.draw_session_views(9);
        xr.dispatch_error_message(&XrException { message: "boom".into() });
        xr.end_session();
        xr.end_session();
        assert_eq!(xr.actions, vec![
            XrAction::StartSession,
            XrAction::DrawSessionViews(9),
            XrAction::DispatchError("boom".into()),
            XrAction::EndSession,
        ]);
        assert!(!xr.needs_upside_down_drawing());
    }
}
