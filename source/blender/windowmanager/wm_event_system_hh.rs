//! Rust equivalent of the event-system declarations: handler kinds,
//! per-window event queues, tablet pressure, drag-and-drop boxes.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_event_system.hh";
pub const ORIGINAL_LINES: u32 = 222;
pub const STATUS: &str =
    "written-partial: GHOST event translation and depsgraph evaluation recorded as state";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum WmEventHandlerType {
    Gizmo = 1,
    Ui = 2,
    Op = 3,
    Dropbox = 4,
    Keymap = 5,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpCallContext {
    #[default] InvokeDefault,
    InvokeRegionWin,
    InvokeRegionChannels,
    InvokeRegionPreview,
    InvokeArea,
    InvokeScreen,
    ExecDefault,
    ExecRegionWin,
    ExecRegionChannels,
    ExecRegionPreview,
    ExecArea,
    ExecScreen,
}

#[derive(Clone, Debug, Default)]
pub struct WmEvent {
    pub event_type: i32,
    pub value: i32,
    pub mouse_xy: [i32; 2],
    pub time_ms: u64,
    pub custom_data_kind: i32,
    pub handled: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ARegion { pub id: u64, pub region_type: i32 }
#[derive(Clone, Debug, Default)]
pub struct ScrArea { pub id: u64, pub space_type: i32 }
#[derive(Clone, Debug, Default)]
pub struct BToolRef { pub idname: String }

pub type EventHandlerPoll = fn(&WmWindow, Option<&ScrArea>, Option<&ARegion>, &WmEvent) -> bool;

#[derive(Clone, Debug)]
pub struct WmEventHandler {
    pub handler_type: WmEventHandlerType,
    pub flag: u32,
    pub poll: Option<EventHandlerPoll>,
    pub removed: bool,
}
impl WmEventHandler {
    pub fn new(handler_type: WmEventHandlerType) -> Self {
        Self { handler_type, flag: 0, poll: None, removed: false }
    }
    pub fn poll_passes(&self, win: &WmWindow, event: &WmEvent) -> bool {
        !self.removed && self.poll.map_or(true, |poll| poll(win, None, None, event))
    }
}

#[derive(Clone, Debug, Default)]
pub struct WmKeyMap { pub idname: String, pub items: Vec<String> }
#[derive(Clone, Debug, Default)]
pub struct WmKeyMapItem { pub idname: String, pub event_type: i32 }

pub type KeymapPostFn = fn(&mut WmKeyMap, &WmKeyMapItem, u64);
#[derive(Clone, Copy, Debug, Default)]
pub struct WmEventHandlerKeymapPost {
    pub post_fn: Option<KeymapPostFn>,
    pub user_data: u64,
}

pub type KeymapDynamicFn = fn(u64) -> Option<WmKeyMap>;
#[derive(Clone, Copy, Debug, Default)]
pub struct WmEventHandlerKeymapDynamic {
    pub keymap_fn: Option<KeymapDynamicFn>,
    pub user_data: u64,
}
impl WmEventHandlerKeymapDynamic {
    pub fn resolve(&self) -> Option<WmKeyMap> {
        self.keymap_fn.and_then(|f| f(self.user_data))
    }
}

#[derive(Clone, Debug)]
pub struct WmEventHandlerKeymap {
    pub head: WmEventHandler,
    pub keymap: WmKeyMap,
    pub post: WmEventHandlerKeymapPost,
    pub dynamic: WmEventHandlerKeymapDynamic,
    pub keymap_tool: Option<BToolRef>,
}

#[derive(Clone, Debug)]
pub struct WmEventHandlerGizmo {
    pub head: WmEventHandler,
    pub gizmo_map_id: u64,
}

pub type UiHandlerFn = fn(&mut BContext, &WmEvent) -> bool;
pub type UiHandlerRemoveFn = fn(&mut BContext, u64);

#[derive(Clone, Debug)]
pub struct WmEventHandlerUi {
    pub head: WmEventHandler,
    pub handle_fn: Option<UiHandlerFn>,
    pub remove_fn: Option<UiHandlerRemoveFn>,
    pub user_data: u64,
    pub context_area: Option<ScrArea>,
    pub context_region: Option<ARegion>,
    pub context_region_popup: Option<ARegion>,
}

#[derive(Clone, Debug, Default)]
pub struct WmOperator { pub type_idname: String }

#[derive(Clone, Debug)]
pub struct WmEventHandlerOp {
    pub head: WmEventHandler,
    pub op: Option<WmOperator>,
    pub is_fileselect: bool,
    pub is_fileselect_keep_popup: bool,
    pub context_window_id: Option<u64>,
    pub context_area: Option<ScrArea>,
    pub context_region: Option<ARegion>,
    pub context_region_type: i16,
}

#[derive(Clone, Debug, Default)]
pub struct WmDropBox {
    pub idname: String,
    pub poll_passes: bool,
    pub prepared: bool,
    pub ended: bool,
}

#[derive(Clone, Debug)]
pub struct WmEventHandlerDropbox {
    pub head: WmEventHandler,
    pub dropboxes: Vec<WmDropBox>,
}

#[derive(Clone, Debug, Default)]
pub struct WmDrag {
    pub paths: Vec<String>,
    pub active: bool,
    pub drawn: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WmWindow {
    pub id: u64,
    pub event_queue: Vec<WmEvent>,
    pub handlers: Vec<WmEventHandler>,
    pub drag: Option<WmDrag>,
}

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub windows: Vec<WmWindow>,
    pub dropboxes_freed: bool,
    pub depsgraph_evaluations: u32,
    pub notifiers_handled: u32,
}

#[derive(Clone, Debug, Default)]
pub struct BContext { pub wm: WmWindowManager }

#[derive(Clone, Copy, Debug, Default)]
pub struct WmXrActionData {
    pub action_set_id: u64,
    pub bimanual: bool,
}

pub fn wm_event_free_all(win: &mut WmWindow) {
    win.event_queue.clear();
    for handler in &mut win.handlers { handler.removed = true; }
    win.handlers.clear();
}
pub fn wm_event_free(event: &mut WmEvent) {
    *event = WmEvent::default();
}
pub fn wm_event_free_handler(handler: &mut WmEventHandler) {
    handler.removed = true;
    handler.poll = None;
}

/// Drain every window queue through its handlers (poll-gated).
pub fn wm_event_do_handlers(ctx: &mut BContext) -> usize {
    let mut handled = 0;
    for win in &mut ctx.wm.windows {
        let events = std::mem::take(&mut win.event_queue);
        for mut event in events {
            for handler in &win.handlers {
                if handler.poll_passes(win, &event) {
                    event.handled = true;
                    break;
                }
            }
            if event.handled { handled += 1; }
        }
    }
    handled
}

pub fn wm_event_add_ghostevent(
    wm: &mut WmWindowManager, window_id: u64, event_type: i32,
    custom_data_kind: i32, event_time_ms: u64,
) -> bool {
    match wm.windows.iter_mut().find(|w| w.id == window_id) {
        Some(win) => {
            win.event_queue.push(WmEvent {
                event_type, time_ms: event_time_ms, custom_data_kind,
                ..Default::default() });
            true
        }
        None => false,
    }
}

pub const EVT_XR_ACTION: i32 = 0x5030;
pub const EVT_DATA_XR: i32 = 5;

pub fn wm_event_add_xrevent(win: &mut WmWindow, _actiondata: &WmXrActionData, value: i16) {
    win.event_queue.push(WmEvent {
        event_type: EVT_XR_ACTION, value: i32::from(value),
        custom_data_kind: EVT_DATA_XR, ..Default::default() });
}

pub fn wm_event_do_depsgraph(ctx: &mut BContext, _is_after_open_file: bool) {
    ctx.wm.depsgraph_evaluations += 1;
}
pub fn wm_event_do_refresh_wm_and_depsgraph(ctx: &mut BContext) {
    wm_event_do_depsgraph(ctx, false);
    wm_event_do_notifiers(ctx);
}
pub fn wm_event_do_notifiers(ctx: &mut BContext) {
    ctx.wm.notifiers_handled += 1;
}

pub fn wm_event_handler_ui_cancel_ex(
    ctx: &mut BContext, window_id: u64, _region: Option<&ARegion>,
    _reactivate_button: bool,
) {
    if let Some(win) = ctx.wm.windows.iter_mut().find(|w| w.id == window_id) {
        for handler in &mut win.handlers {
            if handler.handler_type == WmEventHandlerType::Ui {
                handler.removed = true;
            }
        }
        win.handlers.retain(|h| !h.removed);
    }
}

/// Global tablet pressure correction: a soft S-curve on [0, 1].
pub fn wm_pressure_curve(raw_pressure: f32) -> f32 {
    let p = raw_pressure.clamp(0.0, 1.0);
    p * p * (3.0 - 2.0 * p)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GhostTabletData {
    pub active: i32,
    pub pressure: f32,
    pub x_tilt: f32,
    pub y_tilt: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct WmTabletData {
    pub active: i32,
    pub pressure: f32,
    pub x_tilt: f32,
    pub y_tilt: f32,
}
pub fn wm_tablet_data_from_ghost(ghost: &GhostTabletData, out: &mut WmTabletData) {
    out.active = ghost.active;
    out.pressure = wm_pressure_curve(ghost.pressure);
    out.x_tilt = ghost.x_tilt;
    out.y_tilt = ghost.y_tilt;
}

pub fn wm_dropbox_free(wm: &mut WmWindowManager) {
    wm.dropboxes_freed = true;
}
pub fn wm_drags_exit(wm: &mut WmWindowManager, window_id: u64) {
    if let Some(win) = wm.windows.iter_mut().find(|w| w.id == window_id) {
        if let Some(drag) = &mut win.drag {
            drag.active = false;
            drag.drawn = false;
        }
    }
}
pub fn wm_drop_prepare(_ctx: &mut BContext, drag: &mut WmDrag, drop: &mut WmDropBox) {
    if drag.active { drop.prepared = true; }
}
pub fn wm_drop_end(_ctx: &mut BContext, drag: &mut WmDrag, drop: &mut WmDropBox) {
    drop.ended = true;
    drag.active = false;
}
pub fn wm_drags_handle_events(ctx: &mut BContext, event: &WmEvent) {
    if event.event_type == 0x5023 {
        // EVT_DROP: end active drags.
        for win in &mut ctx.wm.windows {
            if let Some(drag) = &mut win.drag { drag.active = false; }
        }
    }
}
/// Dropbox operators always run in the mouse-determined context.
pub fn wm_drop_operator_context_get(_drop: &WmDropBox) -> OpCallContext {
    OpCallContext::InvokeDefault
}
pub fn wm_drags_draw(_ctx: &mut BContext, win: &mut WmWindow) {
    if let Some(drag) = &mut win.drag {
        if drag.active { drag.drawn = true; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handler_kinds_and_queue() {
        assert_eq!(WmEventHandlerType::Gizmo as i32, 1);
        assert_eq!(WmEventHandlerType::Keymap as i32, 5);
        let mut ctx = BContext::default();
        ctx.wm.windows.push(WmWindow { id: 1, ..Default::default() });
        ctx.wm.windows[0].handlers.push(
            WmEventHandler::new(WmEventHandlerType::Keymap));
        assert!(wm_event_add_ghostevent(&mut ctx.wm, 1, 0x61, 0, 100));
        assert!(!wm_event_add_ghostevent(&mut ctx.wm, 99, 0x61, 0, 100));
        assert_eq!(wm_event_do_handlers(&mut ctx), 1);
        assert!(ctx.wm.windows[0].event_queue.is_empty());
        wm_event_add_xrevent(&mut ctx.wm.windows[0], &WmXrActionData::default(), 1);
        assert_eq!(ctx.wm.windows[0].event_queue[0].event_type, EVT_XR_ACTION);
        wm_event_free_all(&mut ctx.wm.windows[0]);
        assert!(ctx.wm.windows[0].handlers.is_empty());
    }
    #[test]
    fn pressure_and_drop() {
        assert_eq!(wm_pressure_curve(0.0), 0.0);
        assert_eq!(wm_pressure_curve(1.0), 1.0);
        assert!((wm_pressure_curve(0.5) - 0.5).abs() < 1e-6);
        assert_eq!(wm_pressure_curve(2.0), 1.0);
        let mut tablet = WmTabletData::default();
        wm_tablet_data_from_ghost(
            &GhostTabletData { active: 1, pressure: 0.5, x_tilt: 0.1, y_tilt: -0.2 },
            &mut tablet);
        assert_eq!(tablet.active, 1);
        let mut ctx = BContext::default();
        let mut drag = WmDrag { active: true, ..Default::default() };
        let mut drop = WmDropBox::default();
        wm_drop_prepare(&mut ctx, &mut drag, &mut drop);
        assert!(drop.prepared);
        assert_eq!(wm_drop_operator_context_get(&drop), OpCallContext::InvokeDefault);
        wm_drop_end(&mut ctx, &mut drag, &mut drop);
        assert!(drop.ended && !drag.active);
    }
}
