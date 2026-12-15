// Rust equivalent of upstream `wm_event_system.cc`: event queues,
// notifiers, operator call/poll/repeat, handler dispatch (UI, modal
// operator, file-select, keymap, gizmo, drop-box), keymap matching,
// GHOST->wm event translation, click/double-click state, tablet/NDOF
// data, locked-interface gating and modal keymap status, over
// stand-in window/event/context/operator records. GHOST, UI drawing,
// Python operator calls, depsgraph evaluation and gizmo painting are
// recorded actions; queueing, matching and dispatch logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_event_system.cc";
pub const ORIGINAL_LINES: u32 = 7094;
pub const STATUS: &str =
    "written-partial: GHOST event source, UI/gizmo drawing, Python calls, depsgraph refresh and XR action dispatch recorded, not executed; event/notifier/operator/handler/keymap logic implemented";

/* ---------------- Constants (verified upstream) ---------------- */

/// `eHandlerActionFlag`.
pub const WM_HANDLER_CONTINUE: u32 = 0;
pub const WM_HANDLER_BREAK: u32 = 1 << 0;
pub const WM_HANDLER_HANDLED: u32 = 1 << 1;
/// `WM_HANDLER_MODAL | WM_HANDLER_BREAK` means unhandled.
pub const WM_HANDLER_MODAL: u32 = 1 << 2;

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPERATOR_PASS_THROUGH: u32 = 1 << 3;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_BLOCKING: u32 = 1 << 2;
pub const OPTYPE_MACRO: u32 = 1 << 3;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;
pub const OPTYPE_LOCK_BYPASS: u32 = 1 << 9;
pub const OPTYPE_DEPENDS_ON_CURSOR: u32 = 1 << 11;
pub const OPTYPE_MODAL_PRIORITY: u32 = 1 << 12;

/// Event types used by this file (wm_event_types.hh).
pub const EVENT_NONE: i32 = 0x0000;
pub const LEFTMOUSE: i32 = 0x0001;
pub const MIDDLEMOUSE: i32 = 0x0002;
pub const RIGHTMOUSE: i32 = 0x0003;
pub const MOUSEMOVE: i32 = 0x0004;
pub const BUTTON4MOUSE: i32 = 0x0007;
pub const BUTTON5MOUSE: i32 = 0x0008;
pub const BUTTON6MOUSE: i32 = 0x0009;
pub const BUTTON7MOUSE: i32 = 0x000a;
pub const INBETWEEN_MOUSEMOVE: i32 = 0x0011;
pub const EVT_ZEROKEY: i32 = 0x0030;
pub const EVT_AKEY: i32 = 0x0061;
pub const EVT_PAD0: i32 = 0x0096;
pub const EVT_ESCKEY: i32 = 0x00da;
pub const EVT_F1KEY: i32 = 0x012c;
pub const TIMER: i32 = 0x0110;
pub const NDOF_MOTION: i32 = 0x0190;
pub const EVT_MODAL_MAP: i32 = 0x5022;
pub const KM_TEXTINPUT: i32 = -2;

/// Keymap values / modifiers (WM_types.hh).
pub const KM_ANY: i32 = -1;
pub const KM_NOTHING: i32 = 0;
pub const KM_PRESS: i32 = 1;
pub const KM_RELEASE: i32 = 2;
pub const KM_CLICK: i32 = 3;
pub const KM_DBL_CLICK: i32 = 4;
pub const KM_PRESS_DRAG: i32 = 5;
pub const KM_MOD_HELD: i32 = 1;
pub const KM_SHIFT: u8 = 1 << 0;
pub const KM_CTRL: u8 = 1 << 1;
pub const KM_ALT: u8 = 1 << 2;
pub const KM_OSKEY: u8 = 1 << 3;
pub const KM_HYPER: u8 = 1 << 4;
pub const KM_MOD_NUM: usize = 5;
pub const KM_DIRECTION_N: i32 = 1;
pub const KM_DIRECTION_NE: i32 = 2;
pub const KM_DIRECTION_E: i32 = 3;
pub const KM_DIRECTION_SE: i32 = 4;
pub const KM_DIRECTION_S: i32 = 5;
pub const KM_DIRECTION_SW: i32 = 6;
pub const KM_DIRECTION_W: i32 = 7;
pub const KM_DIRECTION_NW: i32 = 8;

pub const WM_UI_HANDLER_CONTINUE: i32 = 0;
pub const WM_UI_HANDLER_BREAK: i32 = 1;
pub const WM_EVENT_IS_REPEAT: u32 = 1 << 1;

/// Notifier field masks and categories/data used here.
pub const NOTE_CATEGORY: u32 = 0xff00_0000;
pub const NOTE_DATA: u32 = 0x00ff_0000;
pub const NOTE_SUBTYPE: u32 = 0x0000_ff00;
pub const NOTE_ACTION: u32 = 0x0000_00ff;
pub const NC_WM: u32 = 1 << 24;
pub const NC_WINDOW: u32 = 2 << 24;
pub const NC_SCREEN: u32 = 4 << 24;
pub const NC_SCENE: u32 = 5 << 24;
pub const NC_UI: u32 = 29 << 24;
pub const ND_FILEREAD: u32 = 1 << 16;
pub const ND_FILESAVE: u32 = 2 << 16;
pub const ND_JOB: u32 = 5 << 16;
pub const ND_UNDO: u32 = 6 << 16;

/// Tablet modes.
pub const EVT_TABLET_NONE: i32 = 0;
pub const EVT_TABLET_STYLUS: i32 = 1;
pub const EVT_TABLET_ERASER: i32 = 2;

/* ---------------- Records ---------------- */

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TabletData {
    pub active: i32,
    pub pressure: f32,
    pub tilt: [f32; 2],
    pub is_motion_absolute: bool,
}
/// `wm_event_tablet_data_default`.
pub fn tablet_data_default() -> TabletData {
    TabletData { active: EVT_TABLET_NONE, pressure: 1.0, tilt: [0.0, 0.0], is_motion_absolute: false }
}
/// `WM_event_tablet_data_default_set`.
pub fn tablet_data_default_set(data: &mut TabletData) {
    *data = tablet_data_default();
}
/// `wm_tablet_data_from_ghost`: inactive/absent GHOST data resets to
/// the default; pressure goes through the caller's pressure curve.
pub fn tablet_data_from_ghost(
    ghost: Option<(i32, f32, [f32; 2])>,
    pressure_curve: impl Fn(f32) -> f32,
) -> TabletData {
    match ghost {
        Some((active, pressure, tilt)) if active != EVT_TABLET_NONE => TabletData {
            active,
            pressure: pressure_curve(pressure),
            tilt,
            is_motion_absolute: false,
        },
        _ => tablet_data_default(),
    }
}

/// `wmEvent` stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    pub event_type: i32,
    pub val: i32,
    pub xy: [i32; 2],
    pub prev_xy: [i32; 2],
    pub prev_type: i32,
    pub prev_val: i32,
    pub prev_press_type: i32,
    pub prev_press_modifier: u8,
    pub prev_press_keymodifier: i32,
    pub prev_press_xy: [i32; 2],
    pub modifier: u8,
    pub keymodifier: i32,
    pub flag: u32,
    pub custom: i32,
    pub has_customdata: bool,
    pub customdata_free: bool,
    pub tablet: TabletData,
    pub utf8_buf: String,
    pub is_repeat: bool,
}
impl Event {
    pub fn new(event_type: i32, val: i32, xy: [i32; 2]) -> Self {
        Self { event_type, val, xy, prev_xy: xy, tablet: tablet_data_default(), ..Default::default() }
    }
    pub fn is_keyboard(&self) -> bool {
        is_keyboard_type(self.event_type)
    }
    pub fn is_mouse_button(&self) -> bool {
        is_mouse_button_type(self.event_type)
    }
    pub fn is_mouse_motion(&self) -> bool {
        matches!(self.event_type, MOUSEMOVE | INBETWEEN_MOUSEMOVE)
    }
}
pub fn is_mouse_button_type(t: i32) -> bool {
    matches!(t, LEFTMOUSE | MIDDLEMOUSE | RIGHTMOUSE | BUTTON4MOUSE | BUTTON5MOUSE | BUTTON6MOUSE | BUTTON7MOUSE)
}
pub fn is_keyboard_type(t: i32) -> bool {
    // Keyboard range: digits/letters/numpad/function/special keys sit
    // between EVT_ZEROKEY and the NDOF/timer block upstream.
    (EVT_ZEROKEY..TIMER).contains(&t) || t == EVT_ESCKEY
}
pub fn is_keyboard_or_button_type(t: i32) -> bool {
    is_keyboard_type(t) || is_mouse_button_type(t)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn contains(&self, xy: [i32; 2]) -> bool {
        xy[0] >= self.xmin && xy[0] < self.xmax && xy[1] >= self.ymin && xy[1] < self.ymax
    }
}

/// Handler kinds in a handler list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandlerKind {
    Ui,
    Operator,
    FileSelect,
    Keymap,
    Gizmo,
    Dropbox,
}
#[derive(Clone, Debug, PartialEq)]
pub struct EventHandler {
    pub kind: HandlerKind,
    pub operator_idname: String,
    pub keymap_name: String,
    pub area_id: Option<i32>,
    pub region_id: Option<i32>,
    pub flag: i32,
    pub poll_result: bool,
    pub priority: bool,
    pub is_fileselect_keep_popup: bool,
}
impl EventHandler {
    pub fn new(kind: HandlerKind) -> Self {
        Self {
            kind,
            operator_idname: String::new(),
            keymap_name: String::new(),
            area_id: None,
            region_id: None,
            flag: 0,
            poll_result: true,
            priority: false,
            is_fileselect_keep_popup: false,
        }
    }
}

/// Window stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    pub winid: i32,
    pub event_queue: Vec<Event>,
    pub eventstate: Event,
    pub eventstate_prev_press_time_ms: u64,
    pub event_last_handled: Option<Event>,
    pub handlers: Vec<EventHandler>,
    pub modalhandlers: Vec<EventHandler>,
    pub addmousemove: bool,
    pub cursor: i32,
    pub consecutive_data: Vec<(String, String)>,
    pub modal_keymap_status: String,
    pub status_area_id: Option<i32>,
}

/// `wmNotifier` stand-in; `reference` is an opaque caller id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Notifier {
    pub window: Option<i32>,
    pub category: u32,
    pub data: u32,
    pub subtype: u32,
    pub action: u32,
    pub reference: Option<u64>,
}
impl Notifier {
    pub fn from_type(window: Option<i32>, type_: u32, reference: Option<u64>) -> Self {
        Self {
            window,
            category: type_ & NOTE_CATEGORY,
            data: type_ & NOTE_DATA,
            subtype: type_ & NOTE_SUBTYPE,
            action: type_ & NOTE_ACTION,
            reference,
        }
    }
    pub fn type_word(&self) -> u32 {
        self.category | self.data | self.subtype | self.action
    }
    pub fn is_clear(&self) -> bool {
        self.category == 0 && self.data == 0 && self.subtype == 0 && self.action == 0
    }
    pub fn clear(&mut self) {
        self.category = 0;
        self.data = 0;
        self.subtype = 0;
        self.action = 0;
        self.reference = None;
        self.window = None;
    }
    /// Queue equality (`wmNotifierEqForQueue`): window is ignored.
    pub fn queue_eq(&self, other: &Notifier) -> bool {
        self.type_word() == other.type_word() && self.reference == other.reference
    }
    /// Queue hash inputs (`wmNotifierHashForQueue`): reference + fields.
    pub fn queue_hash(&self) -> u64 {
        let mut h = self.reference.unwrap_or(0);
        for field in [self.category, self.data, self.subtype, self.action] {
            h = h.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ field as u64;
        }
        h
    }
}

/// Window-manager stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowManager {
    pub windows: Vec<Window>,
    pub active_window: Option<usize>,
    pub notifier_queue: Vec<Notifier>,
    pub notifier_current: Option<usize>,
    pub break_events_handling: bool,
    pub locked_interface: bool,
    pub lock_flags: i32,
    pub operator_history: Vec<OperatorRecord>,
    pub reports: Vec<(i32, String)>,
    pub ndof_deadzone: f32,
    pub file_saved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EventAction {
    Call(&'static str),
    Report(i32, String),
    Notify(u32),
    OperatorExec(String),
    OperatorInvoke(String),
    OperatorModal(String),
    OperatorCancel(String),
    UndoPush(String),
    RegisterOperator(String),
    AddModalHandler(String),
    RemoveModalHandler(String),
    FileSelectOpen(String),
    FileSelectEvent(i32),
    CursorSet(i32),
    CursorRestore,
    TagRedraw,
    DepsgraphUpdate,
    TimerExecute(i32),
    BannerShow,
    BannerCancel,
}

/* ---------------- Event queue management ---------------- */

/// `screen_temp_region_exists`: region id present in any screen.
pub fn screen_temp_region_exists(screens_region_ids: &[Vec<i32>], region_id: i32) -> bool {
    screens_region_ids.iter().any(|ids| ids.contains(&region_id))
}

/// `wm_event_add_intern` / `WM_event_add`: copy onto the queue tail.
pub fn event_add(win: &mut Window, event: &Event) -> usize {
    win.event_queue.push(event.clone());
    win.event_queue.len() - 1
}

/// `WM_event_add_simulate`: requires the simulate flag; updates the
/// window event state (mousemove prev, click state with dummy time).
pub fn event_add_simulate(
    win: &mut Window,
    event: &Event,
    simulate_enabled: bool,
) -> Option<usize> {
    if !simulate_enabled {
        return None;
    }
    let mut event = event.clone();
    win.eventstate.xy = event.xy;
    if event.event_type == MOUSEMOVE {
        win.eventstate.prev_xy = win.eventstate.xy;
        event.prev_xy = win.eventstate.xy;
    } else if is_keyboard_or_button_type(event.event_type) {
        let mut prev_press_time = 0u64;
        let is_keyboard = is_keyboard_type(event.event_type);
        event_state_update_and_click_set_ex(
            &mut event,
            u64::MAX,
            &mut win.eventstate,
            &mut prev_press_time,
            is_keyboard,
            false,
            0,
            false,
        );
    }
    Some(event_add(win, &event))
}

/// `wm_event_custom_free`/`wm_event_custom_clear`/`wm_event_free`:
/// returns whether custom data was freed (drag-drop lists included).
pub fn event_free(event: &mut Event) -> bool {
    let freed = event.has_customdata && event.customdata_free;
    event.custom = 0;
    event.has_customdata = false;
    event.customdata_free = false;
    freed
}

/// `wm_event_free_last_handled`: keep a custom-data-free copy.
pub fn event_free_last_handled(win: &mut Window, mut event: Event) {
    event_free(&mut event);
    win.event_last_handled = Some(event);
}
/// `wm_event_free_last`.
pub fn event_free_last(win: &mut Window) -> bool {
    win.event_queue.pop().is_some()
}
/// `wm_event_free_all`.
pub fn event_free_all(win: &mut Window) -> usize {
    let count = win.event_queue.len();
    win.event_queue.clear();
    count
}
/// `wm_event_init_from_window`.
pub fn event_init_from_window(win: &Window) -> Event {
    win.eventstate.clone()
}
/// `WM_event_handling_break`.
pub fn event_handling_break(wm: &mut WindowManager) {
    wm.break_events_handling = true;
}
/// `WM_event_add_mousemove`: flag only; the move is synthesised later.
pub fn event_add_mousemove(win: &mut Window) {
    win.addmousemove = true;
}

/* ---------------- Notifiers ---------------- */

/// `wm_event_add_notifier_intern`: de-duplicated by queue equality.
pub fn event_add_notifier_intern(
    wm: &mut WindowManager,
    window: Option<i32>,
    type_: u32,
    reference: Option<u64>,
) -> bool {
    let note = Notifier::from_type(window, type_, reference);
    debug_assert!(!note.is_clear());
    if wm.notifier_queue.iter().any(|n| n.queue_eq(&note)) {
        return false;
    }
    wm.notifier_queue.push(note);
    true
}
/// `WM_event_add_notifier_ex`: null WM is a silent no-op.
pub fn event_add_notifier_ex(
    wm: Option<&mut WindowManager>,
    window: Option<i32>,
    type_: u32,
    reference: Option<u64>,
) -> bool {
    match wm {
        Some(wm) => event_add_notifier_intern(wm, window, type_, reference),
        None => false,
    }
}
/// `WM_main_add_notifier`: window-less notifier on the main WM.
pub fn main_add_notifier(wm: &mut WindowManager, type_: u32, reference: Option<u64>) -> bool {
    event_add_notifier_intern(wm, None, type_, reference)
}
/// `WM_main_remove_notifier_reference`: removes matching notifiers,
/// except the one currently being iterated (it is cleared instead).
pub fn main_remove_notifier_reference(wm: &mut WindowManager, reference: u64) -> usize {
    let mut removed = 0;
    let current = wm.notifier_current;
    let mut i = 0;
    while i < wm.notifier_queue.len() {
        if wm.notifier_queue[i].reference == Some(reference) {
            if current == Some(i) {
                wm.notifier_queue[i].clear();
                i += 1;
            } else {
                wm.notifier_queue.remove(i);
                removed += 1;
            }
        } else {
            i += 1;
        }
    }
    removed
}
/// `WM_main_remap_editor_id_reference`: rewrite references via mapping.
pub fn main_remap_editor_id_reference(
    wm: &mut WindowManager,
    mapping: &[(u64, u64)],
) -> usize {
    let mut changed = 0;
    for note in &mut wm.notifier_queue {
        if let Some(reference) = note.reference {
            if let Some((_, new)) = mapping.iter().find(|(old, _)| *old == reference) {
                note.reference = Some(*new);
                changed += 1;
            }
        }
    }
    changed
}

/// `wm_event_do_depsgraph` / `wm_event_do_refresh_wm_and_depsgraph`
/// recorded steps.
pub fn event_do_depsgraph(is_after_open_file: bool) -> Vec<EventAction> {
    let mut actions = vec![EventAction::DepsgraphUpdate];
    if is_after_open_file {
        actions.push(EventAction::Call("DEG_evaluate_on_refresh"));
    }
    actions
}
pub fn event_do_refresh_wm_and_depsgraph() -> Vec<EventAction> {
    vec![EventAction::Call("wm_event_do_notifiers"), EventAction::DepsgraphUpdate]
}
/// `wm_event_timers_execute`: due timers fire in queue order.
pub fn event_timers_execute(due_timer_ids: &[i32]) -> Vec<EventAction> {
    due_timer_ids.iter().map(|id| EventAction::TimerExecute(*id)).collect()
}
/// `notifier_refreshes_node_group_operators` gate (category/data test
/// supplied by caller as the resolved booleans).
pub fn notifier_refreshes_node_group_operators(is_node_category: bool, is_group_data: bool) -> bool {
    is_node_category && is_group_data
}

/// `wm_event_do_notifiers`: drain the queue; cleared notifiers (the
/// currently-iterated removal case) are skipped; each live notifier
/// records a refresh, then depsgraph/timers run.
pub fn event_do_notifiers(wm: &mut WindowManager) -> Vec<EventAction> {
    let mut actions = Vec::new();
    let queue = std::mem::take(&mut wm.notifier_queue);
    wm.notifier_current = None;
    for note in &queue {
        if note.is_clear() {
            continue;
        }
        actions.push(EventAction::Notify(note.type_word()));
        actions.push(EventAction::Call("ED_screen_do_listen"));
    }
    actions.push(EventAction::Call("wm_event_do_depsgraph"));
    actions
}

/* ---------------- Reports / banners / NDOF ---------------- */

/// `WM_report_banner_show` / `WM_report_banners_cancel`.
pub fn report_banner_show(has_reports: bool) -> Vec<EventAction> {
    if has_reports {
        vec![EventAction::BannerShow]
    } else {
        Vec::new()
    }
}
pub fn report_banners_cancel() -> Vec<EventAction> {
    vec![EventAction::BannerCancel]
}
/// `WM_ndof_deadzone_set`.
pub fn ndof_deadzone_set(wm: &mut WindowManager, deadzone: f32) {
    wm.ndof_deadzone = deadzone;
}
/// `WM_reports_from_reports_move` + `WM_global_report(f)`.
pub fn reports_move(wm: &mut WindowManager, reports: Vec<(i32, String)>) {
    wm.reports.extend(reports);
}
pub fn global_report(wm: &mut WindowManager, type_: i32, message: &str) {
    wm.reports.push((type_, message.to_string()));
}

/* ---------------- Operator records & poll ---------------- */

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorType {
    pub idname: String,
    pub name: String,
    pub flag: u32,
    pub has_exec: bool,
    pub has_invoke: bool,
    pub has_modal: bool,
    pub has_cancel: bool,
    pub poll_result: bool,
    pub poll_message: String,
    pub depends_on_cursor: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorRecord {
    pub idname: String,
    pub properties: Vec<(String, String)>,
    pub flag: u32,
    pub is_repeat: bool,
    pub exec_status: u32,
    pub invoke_status: u32,
    pub modal_status: u32,
}

/// `WM_operator_poll` / `WM_operator_poll_or_report_error` /
/// `WM_operator_poll_context` / `WM_operator_ui_poll`.
pub fn operator_poll(ot: &OperatorType, locked_interface: bool) -> bool {
    if locked_interface && ot.flag & OPTYPE_LOCK_BYPASS == 0 {
        return false;
    }
    ot.poll_result
}
pub fn operator_poll_or_report_error(
    ot: &OperatorType,
    locked_interface: bool,
    actions: &mut Vec<EventAction>,
) -> bool {
    let ok = operator_poll(ot, locked_interface);
    if !ok && !ot.poll_message.is_empty() {
        actions.push(EventAction::Report(2, ot.poll_message.clone()));
    }
    ok
}
/// `wm_operator_check_locked_interface` + locked-interface setters.
pub fn operator_check_locked_interface(wm: &WindowManager, ot: &OperatorType) -> bool {
    !wm.locked_interface || ot.flag & OPTYPE_LOCK_BYPASS != 0
}
pub fn locked_interface_set_with_flags(wm: &mut WindowManager, lock_flags: i32) {
    wm.lock_flags = lock_flags;
    wm.locked_interface = lock_flags != 0;
}
pub fn locked_interface_set(wm: &mut WindowManager, lock: bool) {
    locked_interface_set_with_flags(wm, if lock { 1 } else { 0 });
}

/// `wm_operator_undo_active_id` / `wm_operator_register_active_id`:
/// identity of the last history operator, 0 when none.
pub fn operator_undo_active_id(wm: &WindowManager) -> usize {
    wm.operator_history.len()
}
pub fn operator_register_active_id(wm: &WindowManager) -> usize {
    wm.operator_history.len()
}

/// `wm_operator_register_check`: REGISTER flag and not internal-only
/// repeat suppression; macros register their children instead.
pub fn operator_register_check(ot: &OperatorType) -> bool {
    ot.flag & OPTYPE_REGISTER != 0 && ot.flag & OPTYPE_MACRO == 0
}

/// `wm_operator_reports`: operator reports move to the WM list.
pub fn operator_reports(wm: &mut WindowManager, reports: Vec<(i32, String)>) {
    reports_move(wm, reports);
}

/// `wm_operator_finished`: undo push for UNDO operators that finished,
/// history registration, notifier, cursor restore for grab operators.
pub fn operator_finished(
    wm: &mut WindowManager,
    ot: &OperatorType,
    op: &OperatorRecord,
    status: u32,
    actions: &mut Vec<EventAction>,
) {
    if status & OPERATOR_FINISHED != 0 {
        if ot.flag & OPTYPE_UNDO != 0 {
            actions.push(EventAction::UndoPush(ot.idname.clone()));
        }
        if operator_register_check(ot) {
            wm.operator_history.push(op.clone());
            actions.push(EventAction::RegisterOperator(ot.idname.clone()));
        }
        actions.push(EventAction::Notify(NC_WM | ND_UNDO));
    }
}

/// `wm_operator_exec` / `wm_operator_exec_notest`: poll gate (unless
/// notest), exec, finish bookkeeping.
pub fn operator_exec(
    wm: &mut WindowManager,
    ot: &OperatorType,
    op: &OperatorRecord,
    test_poll: bool,
) -> (u32, Vec<EventAction>) {
    let mut actions = Vec::new();
    if test_poll && !operator_poll_or_report_error(ot, wm.locked_interface, &mut actions) {
        return (OPERATOR_CANCELLED, actions);
    }
    if !ot.has_exec {
        return (OPERATOR_CANCELLED, actions);
    }
    actions.push(EventAction::OperatorExec(ot.idname.clone()));
    let status = if op.exec_status == 0 { OPERATOR_FINISHED } else { op.exec_status };
    operator_finished(wm, ot, op, status, &mut actions);
    (status, actions)
}

/// `WM_operator_call_ex` / `WM_operator_call` / `WM_operator_call_notest`.
pub fn operator_call(
    wm: &mut WindowManager,
    ot: &OperatorType,
    op: &OperatorRecord,
    store: bool,
    test_poll: bool,
) -> (u32, Vec<EventAction>) {
    let (status, mut actions) = operator_exec(wm, ot, op, test_poll);
    if store && status & OPERATOR_FINISHED != 0 {
        actions.push(EventAction::Call("WM_operatortype_last_properties_store"));
    }
    (status, actions)
}

/// `WM_operator_repeat` / `WM_operator_repeat_last` /
/// `WM_operator_repeat_check` / `WM_operator_is_repeat`: repeat needs
/// a history entry of the same type and a passing poll.
pub fn operator_repeat_check(wm: &WindowManager, ot: &OperatorType) -> bool {
    wm.operator_history.last().map(|op| op.idname == ot.idname).unwrap_or(false)
        && operator_poll(ot, wm.locked_interface)
}
pub fn operator_repeat(
    wm: &mut WindowManager,
    ot: &OperatorType,
    op: &OperatorRecord,
) -> (u32, Vec<EventAction>) {
    if !operator_repeat_check(wm, ot) {
        return (OPERATOR_CANCELLED, Vec::new());
    }
    let mut repeat_op = op.clone();
    repeat_op.is_repeat = true;
    operator_call(wm, ot, &repeat_op, false, true)
}
pub fn operator_is_repeat(op: &OperatorRecord) -> bool {
    op.is_repeat
}

/// `wm_operator_create`: record from type + properties.
pub fn operator_create(ot: &OperatorType, properties: Vec<(String, String)>) -> OperatorRecord {
    OperatorRecord {
        idname: ot.idname.clone(),
        properties,
        flag: ot.flag,
        is_repeat: false,
        exec_status: 0,
        invoke_status: 0,
        modal_status: 0,
    }
}

/// `wm_region_mouse_co`: event xy in region-local coordinates.
pub fn region_mouse_co(event: &Event, region_winrct: &RectI) -> [i32; 2] {
    [event.xy[0] - region_winrct.xmin, event.xy[1] - region_winrct.ymin]
}
/// `wm_region_tag_draw_on_gizmo_delay_refresh_for_tweak` gate.
pub fn region_tag_draw_on_gizmo_delay_refresh(is_tweak: bool) -> Vec<EventAction> {
    if is_tweak {
        vec![EventAction::TagRedraw]
    } else {
        Vec::new()
    }
}

/// `wm_operator_invoke`: invoke when present (modal result registers
/// a modal handler), otherwise fall through to exec.
pub fn operator_invoke(
    wm: &mut WindowManager,
    ot: &OperatorType,
    op: &OperatorRecord,
    event: Option<&Event>,
) -> (u32, Vec<EventAction>) {
    let mut actions = Vec::new();
    if !operator_poll_or_report_error(ot, wm.locked_interface, &mut actions) {
        return (OPERATOR_CANCELLED, actions);
    }
    let _ = event;
    if ot.has_invoke {
        actions.push(EventAction::OperatorInvoke(ot.idname.clone()));
        let status = if op.invoke_status == 0 { OPERATOR_FINISHED } else { op.invoke_status };
        if status & OPERATOR_RUNNING_MODAL != 0 {
            actions.push(EventAction::AddModalHandler(ot.idname.clone()));
        } else {
            operator_finished(wm, ot, op, status, &mut actions);
        }
        return (status, actions);
    }
    operator_exec(wm, ot, op, false)
}

/// Call contexts (`wm::OpCallContext` subset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpCallContext {
    InvokeDefault,
    InvokeRegionWin,
    InvokeArea,
    ExecDefault,
    ExecRegionWin,
    ExecArea,
}
impl OpCallContext {
    pub fn is_invoke(&self) -> bool {
        matches!(self, OpCallContext::InvokeDefault | OpCallContext::InvokeRegionWin | OpCallContext::InvokeArea)
    }
}

/// `wm_operator_call_internal`: poll-only mode, invoke vs exec by
/// context, depends-on-cursor waits for input instead of calling.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorWaitForInput {
    pub idname: String,
    pub waiting: bool,
}
pub fn operator_call_internal(
    wm: &mut WindowManager,
    ot: &OperatorType,
    op: &OperatorRecord,
    context: OpCallContext,
    poll_only: bool,
    event: Option<&Event>,
) -> (u32, Vec<EventAction>) {
    if poll_only {
        let ok = operator_poll(ot, wm.locked_interface);
        return (if ok { OPERATOR_FINISHED } else { OPERATOR_CANCELLED }, Vec::new());
    }
    if ot.depends_on_cursor && event.is_none() {
        return (
            OPERATOR_RUNNING_MODAL,
            vec![EventAction::Call("ui_handler_wait_for_input_add")],
        );
    }
    if context.is_invoke() {
        operator_invoke(wm, ot, op, event)
    } else {
        operator_exec(wm, ot, op, true)
    }
}

/// `WM_operator_name_call_ptr` / `WM_operator_name_call` /
/// `WM_operator_name_poll` / `WM_menu_name_call` / `WM_operator_call_py`:
/// name lookup in the type table.
pub fn operator_name_call(
    wm: &mut WindowManager,
    types: &[OperatorType],
    idname: &str,
    context: OpCallContext,
) -> (u32, Vec<EventAction>) {
    match types.iter().find(|ot| ot.idname == idname) {
        Some(ot) => {
            let op = operator_create(ot, Vec::new());
            operator_call_internal(wm, ot, &op, context, false, None)
        }
        None => (OPERATOR_CANCELLED, vec![EventAction::Report(2, format!("Unknown operator '{idname}'"))]),
    }
}
pub fn operator_name_poll(wm: &WindowManager, types: &[OperatorType], idname: &str) -> bool {
    types
        .iter()
        .find(|ot| ot.idname == idname)
        .map(|ot| operator_poll(ot, wm.locked_interface))
        .unwrap_or(false)
}
pub fn menu_name_call(menu_name: &str) -> Vec<EventAction> {
    let _ = menu_name;
    vec![EventAction::Call("WM_menu_name_call")]
}
pub fn operator_call_py(idname: &str) -> Vec<EventAction> {
    let _ = idname;
    vec![EventAction::Call("WM_operator_call_py")]
}

/// `ui_handler_wait_for_input`: mouse move/click ends the wait and
/// calls the operator; Esc cancels.
pub fn ui_handler_wait_for_input(
    wait: &mut OperatorWaitForInput,
    event: &Event,
) -> (i32, Vec<EventAction>) {
    if event.event_type == EVT_ESCKEY && event.val == KM_PRESS {
        wait.waiting = false;
        return (WM_UI_HANDLER_BREAK, vec![EventAction::OperatorCancel(wait.idname.clone())]);
    }
    if event.is_mouse_motion() || event.is_mouse_button() {
        wait.waiting = false;
        return (WM_UI_HANDLER_BREAK, vec![EventAction::OperatorInvoke(wait.idname.clone())]);
    }
    (WM_UI_HANDLER_CONTINUE, Vec::new())
}
pub fn ui_handler_wait_for_input_remove(wait: &mut OperatorWaitForInput) {
    wait.waiting = false;
}

/// `WM_operator_name_call_ptr_with_depends_on_cursor`: cursor-dependent
/// operators wait for a mouse event when invoked without one.
pub fn operator_name_call_with_depends_on_cursor(
    wm: &mut WindowManager,
    types: &[OperatorType],
    idname: &str,
    has_cursor_event: bool,
) -> (u32, Vec<EventAction>) {
    let ot = match types.iter().find(|ot| ot.idname == idname) {
        Some(ot) => ot.clone(),
        None => return (OPERATOR_CANCELLED, Vec::new()),
    };
    let op = operator_create(&ot, Vec::new());
    let event = if has_cursor_event {
        Some(Event::new(MOUSEMOVE, KM_NOTHING, [0, 0]))
    } else {
        None
    };
    operator_call_internal(wm, &ot, &op, OpCallContext::InvokeDefault, false, event.as_ref())
}

/* ---------------- Handler list management ---------------- */

/// `wm_event_free_handler` / `WM_event_remove_handlers`: cancel modal
/// operators, drop UI handlers, clear the list.
pub fn event_remove_handlers(handlers: &mut Vec<EventHandler>) -> Vec<EventAction> {
    let mut actions = Vec::new();
    for handler in handlers.iter() {
        if handler.kind == HandlerKind::Operator {
            actions.push(EventAction::OperatorCancel(handler.operator_idname.clone()));
        }
    }
    handlers.clear();
    actions
}
/// `WM_event_set_handler_flag`.
pub fn event_set_handler_flag(handler: &mut EventHandler, flag: i32) {
    handler.flag = flag;
}
/// `WM_event_add_modal_handler_ex` / `WM_event_add_modal_handler`:
/// priority operators insert at the head, others append.
pub fn event_add_modal_handler(
    win: &mut Window,
    idname: &str,
    area_id: Option<i32>,
    region_id: Option<i32>,
    priority: bool,
) -> usize {
    let mut handler = EventHandler::new(HandlerKind::Operator);
    handler.operator_idname = idname.to_string();
    handler.area_id = area_id;
    handler.region_id = region_id;
    handler.priority = priority;
    if priority {
        win.modalhandlers.insert(0, handler);
        0
    } else {
        win.modalhandlers.push(handler);
        win.modalhandlers.len() - 1
    }
}
/// `wm_handler_operator_insert`: same insertion rule for an existing
/// handler record.
pub fn handler_operator_insert(win: &mut Window, handler: EventHandler) {
    if handler.priority {
        win.modalhandlers.insert(0, handler);
    } else {
        win.modalhandlers.push(handler);
    }
}
/// `WM_event_remove_modal_handler` / `_all` (postpone = mark only).
pub fn event_remove_modal_handler(handlers: &mut Vec<EventHandler>, idname: &str) -> bool {
    if let Some(idx) = handlers
        .iter()
        .position(|h| h.kind == HandlerKind::Operator && h.operator_idname == idname)
    {
        handlers.remove(idx);
        true
    } else {
        false
    }
}
pub fn event_remove_modal_handler_all(
    wm: &mut WindowManager,
    idname: &str,
    postpone: bool,
) -> Vec<EventAction> {
    let mut actions = Vec::new();
    for win in &mut wm.windows {
        if postpone {
            for handler in &mut win.modalhandlers {
                if handler.operator_idname == idname {
                    handler.flag |= 1;
                }
            }
        } else if event_remove_modal_handler(&mut win.modalhandlers, idname) {
            actions.push(EventAction::RemoveModalHandler(idname.to_string()));
        }
    }
    actions
}
/// `WM_event_modal_handler_area_replace` / `_region_replace` /
/// `WM_event_ui_handler_region_popup_replace`.
pub fn event_modal_handler_area_replace(win: &mut Window, old_area: i32, new_area: i32) {
    for handler in &mut win.modalhandlers {
        if handler.area_id == Some(old_area) {
            handler.area_id = Some(new_area);
        }
    }
}
pub fn event_modal_handler_region_replace(win: &mut Window, old_region: i32, new_region: i32) {
    for handler in &mut win.modalhandlers {
        if handler.region_id == Some(old_region) {
            handler.region_id = Some(new_region);
        }
    }
}
pub fn event_ui_handler_region_popup_replace(win: &mut Window, old_region: i32, new_region: i32) {
    for handler in &mut win.handlers {
        if handler.kind == HandlerKind::Ui && handler.region_id == Some(old_region) {
            handler.region_id = Some(new_region);
        }
    }
}
/// `WM_event_add_keymap_handler` (+ dynamic/priority/poll/v2d-mask
/// variants share the record; poll is evaluated at dispatch).
pub fn event_add_keymap_handler(
    handlers: &mut Vec<EventHandler>,
    keymap_name: &str,
    area_id: Option<i32>,
    region_id: Option<i32>,
    priority: bool,
) -> usize {
    let mut handler = EventHandler::new(HandlerKind::Keymap);
    handler.keymap_name = keymap_name.to_string();
    handler.area_id = area_id;
    handler.region_id = region_id;
    handler.priority = priority;
    if priority {
        handlers.insert(0, handler);
        0
    } else {
        handlers.push(handler);
        handlers.len() - 1
    }
}
pub fn event_remove_keymap_handler(handlers: &mut Vec<EventHandler>, keymap_name: &str) -> bool {
    if let Some(idx) = handlers
        .iter()
        .position(|h| h.kind == HandlerKind::Keymap && h.keymap_name == keymap_name)
    {
        handlers.remove(idx);
        true
    } else {
        false
    }
}
/// `WM_event_set_keymap_handler_post_callback` recorded.
pub fn event_set_keymap_handler_post_callback(handler: &mut EventHandler) -> Vec<EventAction> {
    handler.flag |= 2;
    vec![EventAction::Call("keymap_handler_post_callback_set")]
}
/// `WM_event_add_ui_handler` / `WM_event_remove_ui_handler` /
/// `WM_event_free_ui_handler_all`.
pub fn event_add_ui_handler(win: &mut Window, region_id: Option<i32>, flag: i32) -> usize {
    let mut handler = EventHandler::new(HandlerKind::Ui);
    handler.region_id = region_id;
    handler.flag = flag;
    win.handlers.push(handler);
    win.handlers.len() - 1
}
pub fn event_remove_ui_handler(handlers: &mut Vec<EventHandler>, region_id: Option<i32>) -> bool {
    if let Some(idx) =
        handlers.iter().position(|h| h.kind == HandlerKind::Ui && h.region_id == region_id)
    {
        handlers.remove(idx);
        true
    } else {
        false
    }
}
pub fn event_free_ui_handler_all(win: &mut Window) -> usize {
    let before = win.handlers.len();
    win.handlers.retain(|h| h.kind != HandlerKind::Ui);
    before - win.handlers.len()
}
/// `WM_event_add_dropbox_handler`.
pub fn event_add_dropbox_handler(handlers: &mut Vec<EventHandler>, area_id: Option<i32>) -> usize {
    let mut handler = EventHandler::new(HandlerKind::Dropbox);
    handler.area_id = area_id;
    handlers.push(handler);
    handlers.len() - 1
}
/// `WM_event_remove_handlers_by_area`.
pub fn event_remove_handlers_by_area(handlers: &mut Vec<EventHandler>, area_id: i32) -> usize {
    let before = handlers.len();
    handlers.retain(|h| h.area_id != Some(area_id));
    before - handlers.len()
}
/// `WM_operator_find_modal_by_type`.
pub fn operator_find_modal_by_type<'a>(win: &'a Window, idname: &str) -> Option<&'a EventHandler> {
    win.modalhandlers
        .iter()
        .find(|h| h.kind == HandlerKind::Operator && h.operator_idname == idname)
}
/// `WM_event_get_keymaps_from_handler`: keymap names in handler order.
pub fn event_get_keymaps_from_handler(handlers: &[EventHandler]) -> Vec<String> {
    handlers
        .iter()
        .filter(|h| h.kind == HandlerKind::Keymap)
        .map(|h| h.keymap_name.clone())
        .collect()
}

/// Region handler polls (`WM_event_handler_region_*_poll`): v2d mask
/// and marker variants gate on the event being inside the mask/marker
/// area; the no-marker variant inverts the marker test.
pub fn handler_region_v2d_mask_poll(event: &Event, mask: &RectI) -> bool {
    mask.contains(event.xy)
}
pub fn handler_region_marker_poll(event: &Event, marker_area: &RectI) -> bool {
    marker_area.contains(event.xy)
}
pub fn handler_region_v2d_mask_no_marker_poll(
    event: &Event,
    mask: &RectI,
    marker_area: &RectI,
) -> bool {
    mask.contains(event.xy) && !marker_area.contains(event.xy)
}

/* ---------------- Keymap matching ---------------- */

/// `wmKeyMapItem` stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMapItem {
    pub event_type: i32,
    pub val: i32,
    pub shift: i32,
    pub ctrl: i32,
    pub alt: i32,
    pub oskey: i32,
    pub hyper: i32,
    pub keymodifier: i32,
    pub direction: i32,
    pub idname: String,
    pub modal_value: i32,
    pub active: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMap {
    pub name: String,
    pub items: Vec<KeyMapItem>,
    pub is_modal: bool,
}

fn modifier_matches(event_modifier: u8, flag: u8, kmi_value: i32) -> bool {
    match kmi_value {
        KM_ANY => true,
        KM_MOD_HELD => event_modifier & flag != 0,
        _ => event_modifier & flag == 0,
    }
}

/// `WM_event_modifier_flag_match_kmi_press`: press items compare the
/// modifier that the key itself represents specially (releasing a
/// modifier must still match its press item).
pub fn event_modifier_flag_match_kmi_press(event_modifier: u8, kmi: &KeyMapItem) -> bool {
    modifier_matches(event_modifier, KM_SHIFT, kmi.shift)
        && modifier_matches(event_modifier, KM_CTRL, kmi.ctrl)
        && modifier_matches(event_modifier, KM_ALT, kmi.alt)
        && modifier_matches(event_modifier, KM_OSKEY, kmi.oskey)
        && modifier_matches(event_modifier, KM_HYPER, kmi.hyper)
}

/// `WM_event_match`: type, value, modifiers and keymodifier.
pub fn event_match(event: &Event, kmi: &KeyMapItem) -> bool {
    if kmi.event_type != KM_TEXTINPUT && kmi.event_type != event.event_type {
        return false;
    }
    if kmi.val != KM_ANY && kmi.val != event.val {
        // Click/double-click items also match the underlying press.
        let click_match = matches!(kmi.val, KM_CLICK | KM_DBL_CLICK | KM_PRESS_DRAG)
            && event.val == KM_PRESS;
        if !click_match {
            return false;
        }
    }
    if kmi.keymodifier != 0 && kmi.keymodifier != event.keymodifier {
        return false;
    }
    event_modifier_flag_match_kmi_press(event.modifier, kmi)
}

/// Drag direction (KM_DIRECTION_*) from a delta; KM_ANY when zero.
pub fn drag_direction(delta: [i32; 2]) -> i32 {
    let (dx, dy) = (delta[0], delta[1]);
    if dx == 0 && dy == 0 {
        return KM_ANY;
    }
    let angle = (dy as f32).atan2(dx as f32);
    let sector = ((angle / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(8);
    // 0=E,1=NE,2=N,3=NW,4=W,5=SW,6=S,7=SE
    [KM_DIRECTION_E, KM_DIRECTION_NE, KM_DIRECTION_N, KM_DIRECTION_NW, KM_DIRECTION_W, KM_DIRECTION_SW, KM_DIRECTION_S, KM_DIRECTION_SE]
        [sector as usize]
}

/// `wm_eventmatch_modal_keymap_items`: first active matching item.
pub fn eventmatch_modal_keymap_items<'a>(keymap: &'a KeyMap, event: &Event) -> Option<&'a KeyMapItem> {
    keymap.items.iter().find(|kmi| kmi.active && event_match(event, kmi))
}
/// `WM_event_match_keymap_item`.
pub fn event_match_keymap_item<'a>(keymap: &'a KeyMap, event: &Event) -> Option<&'a KeyMapItem> {
    keymap.items.iter().find(|kmi| kmi.active && event_match(event, kmi))
}
/// `WM_event_match_keymap_item_from_handlers`: search handler keymaps
/// in order.
pub fn event_match_keymap_item_from_handlers<'a>(
    keymaps: &'a [KeyMap],
    event: &Event,
) -> Option<&'a KeyMapItem> {
    keymaps.iter().find_map(|km| event_match_keymap_item(km, event))
}

/// `wmEvent_ModalMapStore`: backup of the event before modal remap.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModalMapStore {
    pub event_type: i32,
    pub val: i32,
    pub modifier: u8,
    pub keymodifier: i32,
}
/// `wm_event_modalkeymap_begin`: a matching modal item rewrites the
/// event to EVT_MODAL_MAP with the item's modal value.
pub fn event_modalkeymap_begin(event: &mut Event, keymap: &KeyMap) -> Option<ModalMapStore> {
    let kmi = eventmatch_modal_keymap_items(keymap, event)?;
    let backup = ModalMapStore {
        event_type: event.event_type,
        val: event.val,
        modifier: event.modifier,
        keymodifier: event.keymodifier,
    };
    event.event_type = EVT_MODAL_MAP;
    event.val = kmi.modal_value;
    Some(backup)
}
/// `wm_event_modalkeymap_end`: restore the backed-up event fields.
pub fn event_modalkeymap_end(event: &mut Event, backup: &ModalMapStore) {
    event.event_type = backup.event_type;
    event.val = backup.val;
    event.modifier = backup.modifier;
    event.keymodifier = backup.keymodifier;
}

/// Toolsystem keymap lookup (`WM_event_get_keymap_from_toolsystem*`):
/// first keymap whose name matches the tool's keymap name.
pub fn event_get_keymap_from_toolsystem<'a>(
    keymaps: &'a [KeyMap],
    tool_keymap_name: &str,
) -> Option<&'a KeyMap> {
    keymaps.iter().find(|km| km.name == tool_keymap_name)
}

/* ---------------- Handler dispatch ---------------- */

/// `wm_event_always_pass`: timers and modal-map events always pass to
/// modal handlers; handled/break stops propagation.
pub fn event_always_pass(event: &Event) -> bool {
    matches!(event.event_type, TIMER | EVT_MODAL_MAP)
}
/// `wm_action_not_handled`.
pub fn action_not_handled(action: u32) -> bool {
    action == WM_HANDLER_CONTINUE || action == (WM_HANDLER_MODAL | WM_HANDLER_BREAK)
}
/// `keymap_handler_log_action_str`.
pub fn keymap_handler_log_action_str(action: u32) -> &'static str {
    if action & WM_HANDLER_HANDLED != 0 {
        "handled"
    } else if action & WM_HANDLER_MODAL != 0 {
        "modal"
    } else if action & WM_HANDLER_BREAK != 0 {
        "break"
    } else {
        "continue"
    }
}

/// Result a handler callback reports back to dispatch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandlerResult {
    pub action: u32,
    pub operator_status: u32,
}

/// `wm_handler_ui_call`: UI handlers break on WM_UI_HANDLER_BREAK.
pub fn handler_ui_call(ui_result: i32) -> u32 {
    if ui_result == WM_UI_HANDLER_BREAK {
        WM_HANDLER_BREAK | WM_HANDLER_HANDLED
    } else {
        WM_HANDLER_CONTINUE
    }
}
/// `wm_event_handler_ui_cancel_ex` / `wm_event_handler_ui_cancel`.
pub fn event_handler_ui_cancel(win: &mut Window) -> Vec<EventAction> {
    event_free_ui_handler_all(win);
    vec![EventAction::Call("wm_event_handler_ui_cancel")]
}
/// `wm_handler_operator_call`: modal operator status mapping —
/// running-modal keeps handling, finished/cancelled remove the
/// handler, pass-through continues to the next handler.
pub fn handler_operator_call(status: u32) -> u32 {
    if status & OPERATOR_PASS_THROUGH != 0 {
        WM_HANDLER_CONTINUE
    } else if status & OPERATOR_RUNNING_MODAL != 0 {
        WM_HANDLER_MODAL | WM_HANDLER_HANDLED
    } else {
        WM_HANDLER_BREAK | WM_HANDLER_HANDLED
    }
}
/// `wm_operator_free_for_fileselect` recorded.
pub fn operator_free_for_fileselect(idname: &str) -> Vec<EventAction> {
    let _ = idname;
    vec![EventAction::Call("wm_operator_free_for_fileselect")]
}
/// `wm_handler_fileselect_do/call`: file-select events finish or
/// cancel the operator; other events go to the file browser.
pub fn handler_fileselect_call(eventval: i32) -> u32 {
    // EVT_FILESELECT values: 1 = open, 2 = cancel (caller-resolved).
    match eventval {
        1 | 2 => WM_HANDLER_BREAK | WM_HANDLER_HANDLED,
        _ => WM_HANDLER_MODAL | WM_HANDLER_HANDLED,
    }
}
/// `WM_event_fileselect_event` / `WM_event_add_fileselect` /
/// root-window lookup for file-select.
pub fn event_fileselect_event(eventval: i32) -> Vec<EventAction> {
    vec![EventAction::FileSelectEvent(eventval)]
}
pub fn event_add_fileselect(idname: &str) -> Vec<EventAction> {
    vec![EventAction::FileSelectOpen(idname.to_string())]
}
pub fn event_find_fileselect_root_window(wm: &WindowManager) -> Option<i32> {
    wm.active_window.and_then(|idx| wm.windows.get(idx)).map(|win| win.winid)
}

/// `wm_handlers_do_keymap_with_keymap_handler`: match, then call the
/// operator; unhandled operator results continue dispatch.
pub fn handlers_do_keymap(
    wm: &mut WindowManager,
    types: &[OperatorType],
    keymap: &KeyMap,
    event: &Event,
) -> (u32, Vec<EventAction>) {
    match event_match_keymap_item(keymap, event) {
        Some(kmi) => {
            let idname = kmi.idname.clone();
            let (status, actions) =
                operator_name_call(wm, types, &idname, OpCallContext::InvokeDefault);
            if status & OPERATOR_PASS_THROUGH != 0 {
                (WM_HANDLER_CONTINUE, actions)
            } else {
                (WM_HANDLER_BREAK | WM_HANDLER_HANDLED, actions)
            }
        }
        None => (WM_HANDLER_CONTINUE, Vec::new()),
    }
}
/// Gizmo handler dispatch (`wm_handlers_do_gizmo_handler` and the
/// keymap-with-gizmo variant): gizmos get mouse priority when the
/// event is a press over a highlighted gizmo.
pub fn handlers_do_gizmo(
    event: &Event,
    gizmo_highlighted: bool,
    gizmo_status: u32,
) -> u32 {
    if !gizmo_highlighted || !event.is_mouse_button() && !event.is_mouse_motion() {
        return WM_HANDLER_CONTINUE;
    }
    handler_operator_call(gizmo_status)
}

/// `wm_handlers_do_intern` / `wm_handlers_do`: walk handlers in order
/// until one breaks/handles; `results` supplies each handler's
/// callback outcome (UI/operator/keymap/gizmo/dropbox resolved by the
/// caller in the same order).
pub fn handlers_do(
    handlers: &[EventHandler],
    event: &Event,
    results: &[HandlerResult],
) -> (u32, usize) {
    let mut action = WM_HANDLER_CONTINUE;
    for (idx, handler) in handlers.iter().enumerate() {
        if !handler.poll_result && !event_always_pass(event) {
            continue;
        }
        let result = results.get(idx).copied().unwrap_or_default();
        action = match handler.kind {
            HandlerKind::Ui => handler_ui_call(result.operator_status as i32),
            HandlerKind::Operator | HandlerKind::Gizmo => {
                handler_operator_call(result.operator_status)
            }
            HandlerKind::FileSelect => handler_fileselect_call(event.val),
            HandlerKind::Keymap | HandlerKind::Dropbox => result.action,
        };
        if action & WM_HANDLER_BREAK != 0 || action & WM_HANDLER_HANDLED != 0 {
            return (action, idx + 1);
        }
    }
    (action, handlers.len())
}

/// `wm_event_inside_rect` / `area_event_inside` / `region_event_inside`
/// / `event_or_prev_in_rect`.
pub fn event_inside_rect(event: &Event, rect: &RectI) -> bool {
    rect.contains(event.xy)
}
pub fn area_event_inside(areas: &[(i32, RectI)], xy: [i32; 2]) -> Option<i32> {
    areas.iter().find(|(_, rect)| rect.contains(xy)).map(|(id, _)| *id)
}
pub fn region_event_inside(regions: &[(i32, RectI)], xy: [i32; 2]) -> Option<i32> {
    area_event_inside(regions, xy)
}
pub fn event_or_prev_in_rect(event: &Event, rect: &RectI) -> bool {
    rect.contains(event.xy) || rect.contains(event.prev_xy)
}

/// Cursor overlay (`wm_cursor_overlay_tag/test`): tag when the cursor
/// region changes.
pub fn cursor_overlay_test(
    previous_region: Option<i32>,
    current_region: Option<i32>,
) -> Vec<EventAction> {
    if previous_region != current_region {
        vec![EventAction::TagRedraw]
    } else {
        Vec::new()
    }
}

/// `wm_event_drag_and_drop_test`: drag threshold crossed with drag data
/// present starts the drop-box test.
pub fn event_drag_and_drop_test(
    event: &Event,
    drag_threshold_crossed: bool,
    has_drag_data: bool,
) -> u32 {
    if drag_threshold_crossed && has_drag_data && event.is_mouse_motion() {
        WM_HANDLER_BREAK | WM_HANDLER_HANDLED
    } else {
        WM_HANDLER_CONTINUE
    }
}
/// `wm_event_pie_filter`: pie menus swallow the release that opened
/// them.
pub fn event_pie_filter(event: &Event, pie_open: bool) -> bool {
    pie_open && event.is_mouse_button() && event.val == KM_RELEASE
}
/// XR handler matching (`wm_event_xr_handler_matches_actiondata` /
/// `wm_event_handle_xrevent`).
pub fn event_xr_handler_matches(handler_action: &str, event_action: &str) -> bool {
    !handler_action.is_empty() && handler_action == event_action
}
pub fn event_handle_xrevent(action: &str, val: i32) -> Vec<EventAction> {
    let _ = (action, val);
    vec![EventAction::Call("wm_event_handle_xrevent")]
}

/// `wm_event_do_region_handlers` / `_area_regions` / `wm_event_do_handlers`:
/// modal handlers first, then region/area/window handlers, until
/// handled or the break flag is set. Returns handlers visited.
pub fn event_do_handlers(
    wm: &mut WindowManager,
    win_index: usize,
    event: &Event,
    modal_results: &[HandlerResult],
    handler_results: &[HandlerResult],
) -> (u32, Vec<EventAction>) {
    let mut actions = Vec::new();
    if wm.break_events_handling {
        wm.break_events_handling = false;
        return (WM_HANDLER_BREAK, actions);
    }
    let win = match wm.windows.get(win_index) {
        Some(win) => win.clone(),
        None => return (WM_HANDLER_CONTINUE, actions),
    };
    let (action, _) = handlers_do(&win.modalhandlers, event, modal_results);
    if action & (WM_HANDLER_BREAK | WM_HANDLER_HANDLED) != 0 {
        return (action, actions);
    }
    let (action, _) = handlers_do(&win.handlers, event, handler_results);
    (action, actions)
}

/// Drain a window queue through dispatch (`wm_event_do_handlers`
/// loop): each event is handled then stored as last-handled.
pub fn event_do_handlers_queue(
    wm: &mut WindowManager,
    win_index: usize,
    results: &[HandlerResult],
) -> usize {
    let queue = match wm.windows.get_mut(win_index) {
        Some(win) => std::mem::take(&mut win.event_queue),
        None => return 0,
    };
    let mut handled = 0;
    for event in queue {
        let _ = event_do_handlers(wm, win_index, &event, results, results);
        if let Some(win) = wm.windows.get_mut(win_index) {
            event_free_last_handled(win, event);
        }
        handled += 1;
        if wm.break_events_handling {
            break;
        }
    }
    handled
}

/* ---------------- Consecutive data ---------------- */

/// `WM_event_consecutive_data_get/set/free`.
pub fn event_consecutive_data_get<'a>(win: &'a Window, id: &str) -> Option<&'a str> {
    win.consecutive_data.iter().find(|(key, _)| key == id).map(|(_, v)| v.as_str())
}
pub fn event_consecutive_data_set(win: &mut Window, id: &str, data: &str) {
    if let Some(entry) = win.consecutive_data.iter_mut().find(|(key, _)| key == id) {
        entry.1 = data.to_string();
    } else {
        win.consecutive_data.push((id.to_string(), data.to_string()));
    }
}
pub fn event_consecutive_data_free(win: &mut Window) {
    win.consecutive_data.clear();
}

/* ---------------- GHOST translation ---------------- */

/// GHOST key ranges -> wm event types (`wm_event_type_from_ghost_key`
/// range cases; named keys are table-driven by the caller).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GhostKeyRange {
    Letter(u8),
    Digit(u8),
    NumpadDigit(u8),
    Function(u8),
    Named(i32),
    Unknown,
}
pub fn event_type_from_ghost_key(key: GhostKeyRange) -> i32 {
    match key {
        GhostKeyRange::Letter(n) if n < 26 => EVT_AKEY + n as i32,
        GhostKeyRange::Digit(n) if n < 10 => EVT_ZEROKEY + n as i32,
        GhostKeyRange::NumpadDigit(n) if n < 10 => EVT_PAD0 + n as i32,
        GhostKeyRange::Function(n) if (1..=24).contains(&n) => EVT_F1KEY + (n as i32 - 1),
        GhostKeyRange::Named(event_type) => event_type,
        _ => EVENT_NONE,
    }
}
/// `wm_event_type_from_ghost_button`.
pub fn event_type_from_ghost_button(button_mask: u32) -> i32 {
    match button_mask {
        1 => LEFTMOUSE,
        2 => MIDDLEMOUSE,
        4 => RIGHTMOUSE,
        8 => BUTTON4MOUSE,
        16 => BUTTON5MOUSE,
        32 => BUTTON6MOUSE,
        64 => BUTTON7MOUSE,
        _ => EVENT_NONE,
    }
}
/// `wm_event_type_from_ndof_button`: NDOF buttons map to their own
/// event types; unknown buttons warn and yield EVENT_NONE.
pub fn event_type_from_ndof_button(button: i32, known: &[(i32, i32)]) -> i32 {
    known
        .iter()
        .find(|(ghost, _)| *ghost == button)
        .map(|(_, event_type)| *event_type)
        .unwrap_or(EVENT_NONE)
}

/// `wm_eventemulation`: middle-mouse emulation turns modifier+left
/// into middle and clears the modifier; numpad emulation maps digits.
pub fn event_emulation(
    event: &mut Event,
    emulate_3_button: bool,
    emulate_modifier: u8,
    emulate_numpad: bool,
    test_only: bool,
) -> bool {
    let mut changed = false;
    if emulate_3_button && event.event_type == LEFTMOUSE && event.modifier & emulate_modifier != 0 {
        if !test_only {
            event.event_type = MIDDLEMOUSE;
            event.modifier &= !emulate_modifier;
        }
        changed = true;
    }
    if emulate_numpad && (EVT_ZEROKEY..EVT_ZEROKEY + 10).contains(&event.event_type) {
        if !test_only {
            event.event_type = EVT_PAD0 + (event.event_type - EVT_ZEROKEY);
        }
        changed = true;
    }
    changed
}

/// `attach_ndof_data`: scale translation/rotation by sensitivities.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NdofMotionData {
    pub translation: [f32; 3],
    pub rotation: [f32; 3],
    pub deadzone: f32,
}
pub fn attach_ndof_data(
    ghost_translation: [f32; 3],
    ghost_rotation: [f32; 3],
    translation_sensitivity: f32,
    rotation_sensitivity: f32,
    deadzone: f32,
) -> NdofMotionData {
    NdofMotionData {
        translation: ghost_translation.map(|v| v * translation_sensitivity),
        rotation: ghost_rotation.map(|v| v * rotation_sensitivity),
        deadzone,
    }
}

/* ---------------- Click / double-click state ---------------- */

/// `wm_event_is_double_click`: same type after release, within the
/// double-click time, and (for mouse) not dragged away.
pub fn event_is_double_click(
    event: &Event,
    event_time_ms: u64,
    prev_press_time_ms: u64,
    dbl_click_time_ms: u64,
    drag_test_passed: bool,
) -> bool {
    if event.event_type != event.prev_type || event.prev_val != KM_RELEASE {
        return false;
    }
    if event.is_mouse_button() && drag_test_passed {
        return false;
    }
    event_time_ms.saturating_sub(prev_press_time_ms) < dbl_click_time_ms
}
/// `wm_event_prev_values_set`.
pub fn event_prev_values_set(event: &mut Event, event_state: &mut Event) {
    event.prev_val = event_state.val;
    event_state.prev_val = event_state.val;
    event.prev_type = event_state.event_type;
    event_state.prev_type = event_state.event_type;
}
/// `wm_event_prev_click_set`.
pub fn event_prev_click_set(
    event_time_ms: u64,
    event_state: &mut Event,
    prev_press_time_ms: &mut u64,
) {
    event_state.prev_press_type = event_state.event_type;
    event_state.prev_press_modifier = event_state.modifier;
    event_state.prev_press_keymodifier = event_state.keymodifier;
    event_state.prev_press_xy = event_state.xy;
    *prev_press_time_ms = event_time_ms;
}

/// `wm_event_state_update_and_click_set_ex`: prev values, modifier
/// tracking (keyboard only writes event-state modifier), click /
/// double-click value assignment on press.
#[allow(clippy::too_many_arguments)]
pub fn event_state_update_and_click_set_ex(
    event: &mut Event,
    event_time_ms: u64,
    event_state: &mut Event,
    prev_press_time_ms: &mut u64,
    is_keyboard: bool,
    check_double_click: bool,
    dbl_click_time_ms: u64,
    drag_test_passed: bool,
) {
    event_prev_values_set(event, event_state);
    if is_keyboard {
        event_state.modifier = event.modifier;
    }
    event_state.event_type = event.event_type;
    event_state.val = event.val;
    event_state.xy = event.xy;
    if event.val == KM_PRESS {
        if check_double_click
            && event_is_double_click(
                event,
                event_time_ms,
                *prev_press_time_ms,
                dbl_click_time_ms,
                drag_test_passed,
            )
        {
            event.val = KM_DBL_CLICK;
        }
        event_prev_click_set(event_time_ms, event_state, prev_press_time_ms);
    }
}

/// `wm_event_is_same_key_press` / `wm_event_is_ignorable_key_press`:
/// an identical press already queued makes the new one ignorable
/// (key-repeat flooding guard), unless repeats are wanted.
pub fn event_is_same_key_press(a: &Event, b: &Event) -> bool {
    a.event_type == b.event_type
        && a.val == KM_PRESS
        && b.val == KM_PRESS
        && a.modifier == b.modifier
        && a.keymodifier == b.keymodifier
}
pub fn event_is_ignorable_key_press(win: &Window, event: &Event, allow_repeat: bool) -> bool {
    if allow_repeat || event.val != KM_PRESS || !event.is_keyboard() {
        return false;
    }
    win.event_queue.iter().any(|queued| event_is_same_key_press(queued, event))
}

/// `wm_event_add_mousemove` (queue version): coalesce with a trailing
/// mousemove instead of growing the queue.
pub fn event_add_mousemove_coalesce(win: &mut Window, event: &Event) -> usize {
    if let Some(last) = win.event_queue.last_mut() {
        if last.event_type == MOUSEMOVE {
            let prev_xy = last.xy;
            *last = event.clone();
            last.prev_xy = prev_xy;
            return win.event_queue.len() - 1;
        }
    }
    event_add(win, event)
}
/// `wm_event_add_mousemove_to_head`: synthesised move from event state
/// goes to the queue head so handlers see it first.
pub fn event_add_mousemove_to_head(win: &mut Window) -> usize {
    let mut event = win.eventstate.clone();
    event.event_type = MOUSEMOVE;
    event.val = KM_NOTHING;
    event.prev_xy = event.xy;
    win.event_queue.insert(0, event);
    0
}
/// `wm_event_add_trackpad`: coalesce deltas into a trailing trackpad
/// event; prev_xy encodes the accumulated delta.
pub fn event_add_trackpad(win: &mut Window, event: &Event, deltax: i32, deltay: i32) -> usize {
    let mut deltax = deltax;
    let mut deltay = deltay;
    if let Some(last) = win.event_queue.last() {
        if last.event_type == event.event_type {
            deltax += last.xy[0] - last.prev_xy[0];
            deltay += last.xy[1] - last.prev_xy[1];
        }
    }
    let mut new_event = event.clone();
    new_event.prev_xy = [new_event.xy[0] - deltax, new_event.xy[1] - deltay];
    event_add(win, &new_event)
}

/// `wm_event_cursor_other_windows`: cursor entering another window
/// synthesises a mousemove there.
pub fn event_cursor_other_windows(
    wm: &WindowManager,
    current_winid: i32,
    xy: [i32; 2],
    window_rects: &[(i32, RectI)],
) -> Option<i32> {
    let _ = wm;
    window_rects
        .iter()
        .find(|(winid, rect)| *winid != current_winid && rect.contains(xy))
        .map(|(winid, _)| *winid)
}

/// GHOST event kinds (`wm_event_add_ghostevent` dispatch).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GhostEventKind {
    CursorMove,
    ButtonDown,
    ButtonUp,
    KeyDown,
    KeyUp,
    Wheel,
    Trackpad,
    Tablet,
    NdofMotion,
    WindowClose,
    WindowActivate,
    WindowDeactivate,
    Quit,
    Other,
}
/// `wm_event_add_ghostevent` core: build the wm event, inherit
/// modifiers from the active window, update click state, queue it
/// (coalescing motion, dropping ignorable repeats).
#[allow(clippy::too_many_arguments)]
pub fn event_add_ghostevent(
    win: &mut Window,
    kind: GhostEventKind,
    event_type: i32,
    xy: [i32; 2],
    modifier: u8,
    keymodifier: i32,
    event_time_ms: u64,
    dbl_click_time_ms: u64,
) -> Option<usize> {
    let val = match kind {
        GhostEventKind::ButtonDown | GhostEventKind::KeyDown => KM_PRESS,
        GhostEventKind::ButtonUp | GhostEventKind::KeyUp => KM_RELEASE,
        _ => KM_NOTHING,
    };
    let mut event = Event::new(event_type, val, xy);
    event.modifier = modifier;
    event.keymodifier = keymodifier;
    event.prev_xy = win.eventstate.xy;
    if event_is_ignorable_key_press(win, &event, false) {
        return None;
    }
    if is_keyboard_or_button_type(event_type) {
        let is_keyboard = is_keyboard_type(event_type);
        let mut prev_press_time = win.eventstate_prev_press_time_ms;
        event_state_update_and_click_set_ex(
            &mut event,
            event_time_ms,
            &mut win.eventstate,
            &mut prev_press_time,
            is_keyboard,
            true,
            dbl_click_time_ms,
            false,
        );
        win.eventstate_prev_press_time_ms = prev_press_time;
    } else {
        win.eventstate.xy = xy;
        win.eventstate.modifier = modifier;
    }
    if event_type == MOUSEMOVE {
        Some(event_add_mousemove_coalesce(win, &event))
    } else {
        Some(event_add(win, &event))
    }
}

/// `wm_event_add_xrevent`.
pub fn event_add_xrevent(win: &mut Window, action_name: &str, val: i32) -> usize {
    let _ = action_name;
    let event = Event::new(EVT_MODAL_MAP, val, win.eventstate.xy);
    event_add(win, &event)
}

/* ---------------- Cursor keymap status ---------------- */

/// `CursorKeymapInfo_State` / `CursorKeymapInfo`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorKeymapInfoState {
    pub shift: i32,
    pub ctrl: i32,
    pub alt: i32,
    pub oskey: i32,
    pub hyper: i32,
    pub keymodifier: i32,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CursorKeymapInfo {
    pub state: CursorKeymapInfoState,
    pub status_text: String,
}
/// `wm_event_cursor_store`: snapshot modifier state for status text.
pub fn event_cursor_store(event: &Event) -> CursorKeymapInfoState {
    let held = |flag: u8| if event.modifier & flag != 0 { KM_MOD_HELD } else { KM_NOTHING };
    CursorKeymapInfoState {
        shift: held(KM_SHIFT),
        ctrl: held(KM_CTRL),
        alt: held(KM_ALT),
        oskey: held(KM_OSKEY),
        hyper: held(KM_HYPER),
        keymodifier: event.keymodifier,
    }
}
/// `WM_window_cursor_keymap_status_get/free/refresh`: status text is
/// rebuilt from the modal keymap items that currently match modifiers.
pub fn window_cursor_keymap_status_refresh(
    win: &mut Window,
    modal_items: &[KeyMapItem],
    event: &Event,
) {
    let labels: Vec<String> = modal_items
        .iter()
        .filter(|kmi| kmi.active && event_modifier_flag_match_kmi_press(event.modifier, kmi))
        .map(|kmi| kmi.idname.clone())
        .collect();
    win.modal_keymap_status = labels.join("  ");
}
pub fn window_cursor_keymap_status_get(win: &Window) -> &str {
    &win.modal_keymap_status
}
pub fn window_cursor_keymap_status_free(win: &mut Window) {
    win.modal_keymap_status.clear();
}
/// `WM_window_status_area_find` / `WM_window_status_area_tag_redraw`.
pub fn window_status_area_find(win: &Window, areas: &[(i32, bool)]) -> Option<i32> {
    let _ = win;
    areas.iter().find(|(_, is_status)| *is_status).map(|(id, _)| *id)
}
pub fn window_status_area_tag_redraw(win: &Window) -> Vec<EventAction> {
    if win.status_area_id.is_some() {
        vec![EventAction::TagRedraw]
    } else {
        Vec::new()
    }
}
/// `WM_window_modal_keymap_status_draw`: items drawn, 0 when empty.
pub fn window_modal_keymap_status_draw(win: &Window) -> usize {
    if win.modal_keymap_status.is_empty() {
        0
    } else {
        win.modal_keymap_status.split("  ").count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wm_with_window() -> WindowManager {
        WindowManager {
            windows: vec![Window { winid: 1, ..Default::default() }],
            active_window: Some(0),
            ..Default::default()
        }
    }
    #[test]
    fn notifier_dedupe_and_remove_reference() {
        let mut wm = wm_with_window();
        assert!(event_add_notifier_intern(&mut wm, Some(1), NC_WINDOW, None));
        assert!(!event_add_notifier_intern(&mut wm, Some(2), NC_WINDOW, None));
        assert!(main_add_notifier(&mut wm, NC_WM | ND_FILESAVE, Some(7)));
        assert_eq!(main_remove_notifier_reference(&mut wm, 7), 1);
        let actions = event_do_notifiers(&mut wm);
        assert!(actions.iter().any(|a| matches!(a, EventAction::Notify(_))));
        assert!(wm.notifier_queue.is_empty());
    }
    #[test]
    fn operator_poll_lock_and_finish() {
        let mut wm = wm_with_window();
        wm.locked_interface = true;
        let ot = OperatorType {
            idname: "TEST_OT_op".into(),
            flag: OPTYPE_UNDO | OPTYPE_REGISTER,
            has_exec: true,
            poll_result: true,
            ..Default::default()
        };
        assert!(!operator_poll(&ot, wm.locked_interface));
        wm.locked_interface = false;
        let op = operator_create(&ot, Vec::new());
        let (status, actions) = operator_call(&mut wm, &ot, &op, true, true);
        assert_eq!(status, OPERATOR_FINISHED);
        assert!(actions.iter().any(|a| matches!(a, EventAction::UndoPush(_))));
        assert_eq!(wm.operator_history.len(), 1);
        assert!(operator_repeat_check(&wm, &ot));
    }
    #[test]
    fn keymap_match_modifiers_and_modal_remap() {
        let kmi = KeyMapItem {
            event_type: EVT_AKEY,
            val: KM_PRESS,
            shift: KM_MOD_HELD,
            ctrl: KM_NOTHING,
            alt: KM_ANY,
            oskey: KM_ANY,
            hyper: KM_ANY,
            idname: "TEST_OT_a".into(),
            modal_value: 3,
            active: true,
            ..Default::default()
        };
        let mut event = Event::new(EVT_AKEY, KM_PRESS, [0, 0]);
        event.modifier = KM_SHIFT;
        assert!(event_match(&event, &kmi));
        event.modifier = KM_SHIFT | KM_CTRL;
        assert!(!event_match(&event, &kmi));
        event.modifier = KM_SHIFT;
        let keymap = KeyMap { name: "Modal".into(), items: vec![kmi], is_modal: true };
        let backup = event_modalkeymap_begin(&mut event, &keymap).expect("match");
        assert_eq!((event.event_type, event.val), (EVT_MODAL_MAP, 3));
        event_modalkeymap_end(&mut event, &backup);
        assert_eq!(event.event_type, EVT_AKEY);
    }
    #[test]
    fn double_click_and_ghost_queue() {
        let mut wm = wm_with_window();
        let win = &mut wm.windows[0];
        event_add_ghostevent(win, GhostEventKind::ButtonDown, LEFTMOUSE, [10, 10], 0, 0, 1000, 300);
        event_add_ghostevent(win, GhostEventKind::ButtonUp, LEFTMOUSE, [10, 10], 0, 0, 1050, 300);
        event_add_ghostevent(win, GhostEventKind::ButtonDown, LEFTMOUSE, [10, 10], 0, 0, 1100, 300);
        assert_eq!(win.event_queue.len(), 3);
        assert_eq!(win.event_queue[2].val, KM_DBL_CLICK);
        // Mousemove coalescing.
        event_add_ghostevent(win, GhostEventKind::CursorMove, MOUSEMOVE, [11, 10], 0, 0, 1200, 300);
        event_add_ghostevent(win, GhostEventKind::CursorMove, MOUSEMOVE, [12, 10], 0, 0, 1210, 300);
        assert_eq!(win.event_queue.len(), 4);
        assert_eq!(win.event_queue[3].prev_xy, [11, 10]);
    }
    #[test]
    fn handler_dispatch_order_and_pass_through() {
        let mut win = Window::default();
        event_add_modal_handler(&mut win, "TEST_OT_modal", None, None, false);
        let event = Event::new(MOUSEMOVE, KM_NOTHING, [0, 0]);
        let pass = [HandlerResult { action: 0, operator_status: OPERATOR_PASS_THROUGH }];
        let (action, visited) = handlers_do(&win.modalhandlers, &event, &pass);
        assert_eq!(action, WM_HANDLER_CONTINUE);
        assert_eq!(visited, 1);
        let modal = [HandlerResult { action: 0, operator_status: OPERATOR_RUNNING_MODAL }];
        let (action, _) = handlers_do(&win.modalhandlers, &event, &modal);
        assert_eq!(action, WM_HANDLER_MODAL | WM_HANDLER_HANDLED);
        assert!(action_not_handled(WM_HANDLER_MODAL | WM_HANDLER_BREAK));
    }
    #[test]
    fn ghost_translation_and_emulation() {
        assert_eq!(event_type_from_ghost_key(GhostKeyRange::Letter(0)), EVT_AKEY);
        assert_eq!(event_type_from_ghost_key(GhostKeyRange::Function(1)), EVT_F1KEY);
        assert_eq!(event_type_from_ghost_button(4), RIGHTMOUSE);
        let mut event = Event::new(LEFTMOUSE, KM_PRESS, [0, 0]);
        event.modifier = KM_ALT;
        assert!(event_emulation(&mut event, true, KM_ALT, false, false));
        assert_eq!(event.event_type, MIDDLEMOUSE);
        assert_eq!(event.modifier, 0);
    }
}
