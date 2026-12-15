//! Button/menu/pie event handling: the active-button state machine,
//! apply/revert dispatch per button type, text and number editing,
//! multi-button drag, drag-toggle, select-context (alt) editing,
//! clipboard copy/paste, menu scrolling/keyboard navigation, pie
//! segment math, tooltips and the after-function queue.
//!
//! This is the largest interface file upstream; RNA/depsgraph/WM
//! execution is recorded as [`Action`]s over stand-in buttons, while
//! state transitions, value/text transformations, snap/drag math,
//! gesture detection and menu geometry are computed for real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_handlers.cc";
pub const ORIGINAL_LINES: u32 = 14044;
pub const STATUS: &str = "written-partial: RNA/depsgraph/WM/timer execution recorded as actions; per-type modal handlers summarized as dispatch, searchbox/IME/color-picker popups not modeled";

pub const BUTTON_FLASH_DELAY: f64 = 0.020;
pub const MENU_SCROLL_INTERVAL: f64 = 0.1;
pub const PIE_MENU_INTERVAL: f64 = 0.01;
pub const BUTTON_AUTO_OPEN_THRESH: f64 = 0.2;
pub const BUTTON_MOUSE_TOWARDS_THRESH: f64 = 1.0;
pub const BUTTON_KEYNAV_PX_LIMIT: i32 = 8;
pub const MENU_TOWARDS_MARGIN: i32 = 20;
pub const MENU_TOWARDS_WIGGLE_ROOM: i32 = 64;
pub const MENU_KEEP_OPEN_DURATION: f64 = 0.4;
pub const DRAG_MULTINUM_THRESHOLD_VERTICAL: f32 = 0.75;

pub fn drag_multinum_threshold(unit_y: f32) -> f32 {
    unit_y / 4.0
}

/// Handler return codes (`WM_UI_HANDLER_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HandlerResult {
    #[default]
    Continue,
    Break,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonActivateType {
    #[default]
    Over,
    Activate,
    Apply,
    TextEditing,
    Open,
}

/// `HandleButtonState`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HandleButtonState {
    #[default]
    Init,
    Highlight,
    WaitFlash,
    WaitRelease,
    WaitKeyEvent,
    NumEditing,
    TextEditing,
    TextSelecting,
    TextBoxScrolling,
    TextBoxResizing,
    MenuOpen,
    WaitDrag,
    Exit,
}

impl HandleButtonState {
    /// `button_modal_state`: states that capture events modally.
    pub fn is_modal(self) -> bool {
        !matches!(self, Self::Init | Self::Highlight | Self::Exit)
    }
    pub fn is_editing(self) -> bool {
        matches!(self, Self::TextEditing | Self::NumEditing)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuScrollType {
    Up,
    Down,
    Top,
    Bottom,
}

/// Modifier bits (`KM_*` subset used by handlers).
pub mod modifier {
    pub const SHIFT: i32 = 1 << 0;
    pub const CTRL: i32 = 1 << 1;
    pub const ALT: i32 = 1 << 2;
    pub const OSKEY: i32 = 1 << 3;
}

/// `wmEvent` stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Event {
    pub event_type: &'static str,
    pub val: &'static str, // KM_PRESS / KM_RELEASE / KM_DBL_CLICK / KM_PRESS_DRAG
    pub modifier: i32,
    pub xy: [i32; 2],
    pub prev_xy: [i32; 2],
    pub utf8: Option<char>,
    pub key_modifier: &'static str,
}

impl Event {
    pub fn new(event_type: &'static str, val: &'static str, xy: [i32; 2]) -> Self {
        Self { event_type, val, xy, prev_xy: xy, ..Default::default() }
    }
    pub fn is_press(&self) -> bool {
        self.val == "KM_PRESS"
    }
    pub fn is_release(&self) -> bool {
        self.val == "KM_RELEASE"
    }
    pub fn delta(&self) -> [i32; 2] {
        [self.xy[0] - self.prev_xy[0], self.xy[1] - self.prev_xy[1]]
    }
}

/// Float rect stand-in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl RectF {
    pub fn new(xmin: f32, xmax: f32, ymin: f32, ymax: f32) -> Self {
        Self { xmin, xmax, ymin, ymax }
    }
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> f32 {
        self.ymax - self.ymin
    }
    pub fn cent(&self) -> [f32; 2] {
        [(self.xmin + self.xmax) * 0.5, (self.ymin + self.ymax) * 0.5]
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn intersects_segment(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let d = [b[0] - a[0], b[1] - a[1]];
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        for (p, q) in [
            (-d[0], a[0] - self.xmin),
            (d[0], self.xmax - a[0]),
            (-d[1], a[1] - self.ymin),
            (d[1], self.ymax - a[1]),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = t0.max(t);
                } else {
                    t1 = t1.min(t);
                }
                if t0 > t1 {
                    return false;
                }
            }
        }
        true
    }
}

/// Button flag bits used by handlers (subset, local numbering).
pub mod but_flag {
    pub const SELECT: i64 = 1 << 0;
    pub const HOVER: i64 = 1 << 1;
    pub const HIDDEN: i64 = 1 << 2;
    pub const DISABLED: i64 = 1 << 3;
    pub const DRAG_MULTI: i64 = 1 << 4;
    pub const NODE_ACTIVE: i64 = 1 << 5;
    pub const DRAG_LOCK: i64 = 1 << 6;
    pub const DRAG_LOCK_X: i64 = 1 << 7;
    pub const TEXTEDIT_UPDATE: i64 = 1 << 8;
    pub const HAS_ICON: i64 = 1 << 9;
}

/// Extra operator icon on a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExtraOpIcon {
    pub icon: &'static str,
    pub highlighted: bool,
    pub disabled: bool,
    pub has_operator: bool,
}

/// Button stand-in with the fields handlers read/write.
#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub id: u64,
    pub button_type: &'static str,
    pub rect: RectF,
    pub flag: i64,
    pub alignnr: i16,
    pub poin: u64,
    pub rna_type: u64,
    pub rnaprop: u64,
    pub rnaindex: i32,
    pub retval: i32,
    pub menu_key: u8,
    pub bit: bool,
    pub bitnr: i8,
    pub value: f64,
    pub vec: [f32; 3],
    pub str_: String,
    pub drawstr: String,
    pub ofs: i32,
    pub pos: i32,
    pub selsta: i32,
    pub selend: i32,
    pub hardmin: f32,
    pub hardmax: f32,
    pub softmin: f32,
    pub softmax: f32,
    pub is_bool: bool,
    pub is_float: bool,
    pub is_unit: bool,
    pub scale_type: &'static str, // PROP_SCALE_LINEAR/CUBIC/LOG
    pub unit_fac: f32,
    pub unit_is_rotation_degrees: bool,
    pub is_decorator: bool,
    pub decorator_toggle_keyframe: bool,
    pub decorator_pushed: bool,
    pub has_func: bool,
    pub has_apply_func: bool,
    pub has_func_n: bool,
    pub has_rename_func: bool,
    pub has_operator: bool,
    pub operator_never_call: bool,
    pub menu_no_hover_open: bool,
    pub extra_op_icons: Vec<ExtraOpIcon>,
    pub pie_dir: i8,
    pub changed: bool,
    pub is_password: bool,
    pub is_utf8: bool,
    pub array_len: i32,
    pub color_gamma: bool,
}

impl Default for Button {
    fn default() -> Self {
        Self {
            id: 0,
            button_type: "But",
            rect: RectF::default(),
            flag: 0,
            alignnr: 0,
            poin: 0,
            rna_type: 0,
            rnaprop: 0,
            rnaindex: 0,
            retval: 0,
            menu_key: 0,
            bit: false,
            bitnr: 0,
            value: 0.0,
            vec: [0.0; 3],
            str_: String::new(),
            drawstr: String::new(),
            ofs: 0,
            pos: 0,
            selsta: 0,
            selend: 0,
            hardmin: 0.0,
            hardmax: 0.0,
            softmin: 0.0,
            softmax: 0.0,
            is_bool: false,
            is_float: false,
            is_unit: false,
            scale_type: "PROP_SCALE_LINEAR",
            unit_fac: 1.0,
            unit_is_rotation_degrees: false,
            is_decorator: false,
            decorator_toggle_keyframe: false,
            decorator_pushed: false,
            has_func: false,
            has_apply_func: false,
            has_func_n: false,
            has_rename_func: false,
            has_operator: false,
            operator_never_call: false,
            menu_no_hover_open: false,
            extra_op_icons: Vec::new(),
            pie_dir: -1,
            changed: false,
            is_password: false,
            is_utf8: true,
            array_len: 0,
            color_gamma: false,
        }
    }
}

impl Button {
    pub fn new(id: u64, button_type: &'static str) -> Self {
        Self { id, button_type, ..Default::default() }
    }
    pub fn is_disabled(&self) -> bool {
        self.flag & but_flag::DISABLED != 0
    }
    pub fn is_pushed(&self) -> bool {
        if self.bit {
            (self.value as i32) & (1 << self.bitnr) != 0
        } else {
            self.value != 0.0
        }
    }
    pub fn contains(&self, xy: [f32; 2]) -> bool {
        self.rect.contains(xy[0], xy[1])
    }
}

/// Block stand-in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub id: u64,
    pub buttons: Vec<Button>,
    pub rect: RectF,
    pub aspect: f32,
    pub clip_top: bool,
    pub clip_bottom: bool,
    pub is_menu: bool,
    pub is_popup: bool,
    pub has_handle_func: bool,
    pub has_popup_op: bool,
    pub scrolloffset: f32,
    pub scrollmin: f32,
    pub scrollmax: f32,
    pub pie: Option<PieData>,
}

impl Block {
    pub fn but_index(&self, id: u64) -> Option<usize> {
        self.buttons.iter().position(|b| b.id == id)
    }
    pub fn but(&self, id: u64) -> Option<&Button> {
        self.buttons.iter().find(|b| b.id == id)
    }
    pub fn but_mut(&mut self, id: u64) -> Option<&mut Button> {
        self.buttons.iter_mut().find(|b| b.id == id)
    }
}

/// Pie state subset used by handlers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PieData {
    pub flags: i32,
    pub pie_dir: [f32; 2],
    pub pie_center_init: [f32; 2],
    pub pie_center_spawned: [f32; 2],
    pub alphafac: f32,
}

pub mod pie_flags {
    pub const INITIAL_DIRECTION: i32 = 1 << 1;
    pub const DRAG_STYLE: i32 = 1 << 2;
    pub const INVALID_DIR: i32 = 1 << 3;
    pub const CLICK_STYLE: i32 = 1 << 4;
    pub const ANIMATION_FINISHED: i32 = 1 << 5;
    pub const GESTURE_END_WAIT: i32 = 1 << 6;
}

/// Recorded side effect (RNA/WM/depsgraph execution).
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    ApplyFunc { but: u64 },
    UpdateEdited { but: u64 },
    UndoPush { label: String, grouped: bool },
    Autokey { but: u64 },
    Operator { but: u64 },
    BlockHandleFunc { retval: i32 },
    Rename { but: u64, orig: Option<String> },
    RecentSearch { text: String },
    PreferencesDirty,
    NotifierWindow,
    TagRedraw,
    TagRefreshUi,
    TooltipShow { but: u64 },
    TooltipRemove,
    TimerAdd { kind: &'static str, delay: f64 },
    TimerRemove { kind: &'static str },
    CursorWarp { xy: [i32; 2] },
    ClipboardSet { text: String },
    ReportError { message: &'static str },
    OpenMenu { but: u64 },
    CloseMenu { retval: i32 },
    SearchUpdate { but: u64 },
    DragStart { but: u64 },
    ValueSet { but: u64, value: f64 },
    StringSet { but: u64, text: String },
}

/// `TextEdit` state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEdit {
    pub edit_string: Option<String>,
    pub max_string_size: i32,
    pub is_str_dynamic: bool,
    pub original_string: Option<String>,
    pub sel_pos_init: i32,
    pub undo_stack: Vec<(String, i32)>,
    pub undo_index: Option<usize>,
}

impl TextEdit {
    pub fn undo_push(&mut self, text: &str, cursor: i32) {
        if let Some(i) = self.undo_index {
            self.undo_stack.truncate(i + 1);
        }
        self.undo_stack.push((text.to_string(), cursor));
        self.undo_index = Some(self.undo_stack.len() - 1);
    }
    pub fn undo(&mut self, direction: i32) -> Option<(String, i32)> {
        let i = self.undo_index?;
        let next = if direction < 0 {
            i.checked_sub(1)?
        } else if i + 1 < self.undo_stack.len() {
            i + 1
        } else {
            return None;
        };
        self.undo_index = Some(next);
        Some(self.undo_stack[next].clone())
    }
}

/// Select-context (alt-held) multi-edit store.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectContextStore {
    pub elems: Vec<(u64, f64)>, // (target id, original value)
    pub do_free: bool,
    pub is_enabled: bool,
    pub is_copy: bool,
}

impl SelectContextStore {
    /// `selectcontext_apply`: copy assigns, otherwise delta applies.
    pub fn apply(&self, value: f64, value_orig: f64) -> Vec<(u64, f64)> {
        self.elems
            .iter()
            .map(|(id, orig)| {
                let v = if self.is_copy { value } else { orig + (value - value_orig) };
                (*id, v)
            })
            .collect()
    }
    pub fn end(&mut self) {
        self.elems.clear();
        self.is_enabled = false;
        self.do_free = true;
    }
}

/// Multi-button drag state (`HandleButtonMulti`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HandleButtonMulti {
    pub init: MultiInit,
    pub has_mbuts: bool,
    pub mbuts: Vec<u64>,
    pub is_proportional: bool,
    pub skip: bool,
    pub drag_dir: [f32; 2],
    pub drag_dir_prev: [i32; 2],
    pub drag_start: [i32; 2],
    pub drag_lock_x: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MultiInit {
    #[default]
    Unset,
    Setup,
    Enable,
    Disable,
}

/// One multi-button original value (`ButtonMultiState`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ButtonMultiState {
    pub origvalue: f64,
    pub but: u64,
    pub select_others: SelectContextStore,
}

/// Custom block interaction handle with shared user count: the last
/// user runs the end callback.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockInteractionHandle {
    pub unique_retval_ids: Vec<i32>,
    pub user_count: i32,
    pub ended: bool,
}

impl BlockInteractionHandle {
    pub fn begin(&mut self) {
        self.user_count += 1;
    }
    /// Returns true when this was the last user (run end callback).
    pub fn end(&mut self) -> bool {
        self.user_count -= 1;
        if self.user_count <= 0 && !self.ended {
            self.ended = true;
            return true;
        }
        false
    }
}

/// `HandleButtonData`: active-button interaction state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HandleButtonData {
    pub interactive: bool,
    pub state: HandleButtonState,
    pub retval: i32,
    pub cancel: bool,
    pub escapecancel: bool,
    pub applied: bool,
    pub applied_interactive: bool,
    pub apply_through_extra_icon: bool,
    pub changed_cursor: bool,
    pub has_flashtimer: bool,
    pub text_edit: TextEdit,
    pub text_edit_unit_hint: String,
    pub value: f64,
    pub origvalue: f64,
    pub startvalue: f64,
    pub vec: [f32; 3],
    pub origvec: [f32; 3],
    pub tooltip_force: bool,
    pub disable_force: bool,
    pub is_semi_modal: bool,
    pub used_mouse: bool,
    pub has_autoopentimer: bool,
    pub has_hold_action_timer: bool,
    pub draglastx: i32,
    pub draglasty: i32,
    pub dragstartx: i32,
    pub dragstarty: i32,
    pub relative_drag: [f32; 2],
    pub dragchange: bool,
    pub draglock: bool,
    pub dragsel: i32,
    pub dragf: f32,
    pub dragfstart: f32,
    pub drag_map_soft_min: f32,
    pub drag_map_soft_max: f32,
    pub has_menu: bool,
    pub has_searchbox: bool,
    pub multi_data: HandleButtonMulti,
    pub multi_states: Vec<ButtonMultiState>,
    pub select_others: SelectContextStore,
    pub posttype: ButtonActivateType,
    pub postbut: u64,
}

impl HandleButtonData {
    pub fn is_editing(&self) -> bool {
        self.state.is_editing()
    }
}

/// `button_is_editing`.
pub fn button_is_editing(data: Option<&HandleButtonData>) -> bool {
    data.map(|d| d.is_editing()).unwrap_or(false)
}

/// `pan_to_scroll` accumulator (upstream function-static `lastdy`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PanToScroll {
    pub lastdy: i32,
}

impl PanToScroll {
    /// Convert accumulated pan delta to a wheel event once it passes
    /// one UI unit; sign change resets accumulation.
    pub fn pan_to_scroll(&mut self, dy: i32, unit_y: f32) -> Option<(&'static str, &'static str)> {
        if (dy > 0 && self.lastdy < 0) || (dy < 0 && self.lastdy > 0) {
            self.lastdy = dy;
            return None;
        }
        self.lastdy += dy;
        if self.lastdy.abs() > unit_y as i32 {
            let ty = if dy > 0 { "WHEELUPMOUSE" } else { "WHEELDOWNMOUSE" };
            self.lastdy = 0;
            return Some((ty, "KM_PRESS"));
        }
        None
    }
}

/// `but_find_select_in_enum__cmp`.
pub fn but_find_select_in_enum_cmp(a: &Button, b: &Button) -> bool {
    a.button_type == b.button_type
        && a.alignnr == b.alignnr
        && a.poin == b.poin
        && a.rna_type == b.rna_type
        && a.rnaprop == b.rnaprop
}

/// `button_find_select_in_enum`: selected button in the aligned enum
/// group; direction 1 takes the first, -1 the last.
pub fn button_find_select_in_enum(block: &Block, but_id: u64, direction: i32) -> Option<u64> {
    let but = block.but(but_id)?;
    let mut i = block.but_index(but_id)?;
    while i > 0 && but_find_select_in_enum_cmp(&block.buttons[i - 1], but) {
        i -= 1;
    }
    let mut found = None;
    while i < block.buttons.len() && but_find_select_in_enum_cmp(&block.buttons[i], but) {
        if block.buttons[i].flag & but_flag::SELECT != 0 {
            found = Some(block.buttons[i].id);
            if direction == 1 {
                break;
            }
        }
        i += 1;
    }
    found
}

pub fn mouse_scale_warp_factor(shift: bool) -> f32 {
    if shift { 0.05 } else { 1.0 }
}

/// `mouse_scale_warp`: slow the drag around its start with shift.
pub fn mouse_scale_warp(data: &HandleButtonData, mx: f32, my: f32, shift: bool) -> (f32, f32) {
    let fac = mouse_scale_warp_factor(shift);
    (
        data.dragstartx as f32 * (1.0 - fac) + mx * fac,
        data.dragstarty as f32 * (1.0 - fac) + my * fac,
    )
}

/// `multibut_drag_wait`.
pub fn multibut_drag_wait(multi: &HandleButtonMulti) -> bool {
    let initializing = matches!(multi.init, MultiInit::Unset | MultiInit::Setup);
    let vertical = multi.drag_dir[1].abs() > multi.drag_dir[0].abs();
    initializing && vertical
}

/// `but_dragedit_update_mval`: drag-lock threshold gate.
pub fn but_dragedit_update_mval(
    data: &mut HandleButtonData,
    mx: i32,
    drag_threshold: i32,
) -> bool {
    if data.draglock {
        if (mx - data.dragstartx).abs() < drag_threshold {
            return false;
        }
        if multibut_drag_wait(&data.multi_data) {
            return false;
        }
        data.draglock = false;
        data.dragstartx = mx;
    }
    true
}

/// Inputs for `rna_is_userdef`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RnaUserdefInfo {
    pub has_prop: bool,
    pub prop_no_deg_update: bool,
    pub is_project_asset_library: bool,
    /// Base struct name (`RNA_*`).
    pub base_type: &'static str,
    pub owner_is_window_manager: bool,
    pub has_owner: bool,
    pub ancestor_is_keyconfig_prefs: bool,
    pub ancestor_is_addon_prefs: bool,
}

/// `rna_is_userdef`: preference-backed properties dirty the userdef.
pub fn rna_is_userdef(info: &RnaUserdefInfo) -> bool {
    if !info.has_prop || info.prop_no_deg_update || info.is_project_asset_library {
        return false;
    }
    if matches!(
        info.base_type,
        "RNA_AddonPreferences"
            | "RNA_KeyConfigPreferences"
            | "RNA_KeyMapItem"
            | "RNA_UserAssetLibrary"
    ) {
        return true;
    }
    if info.has_owner {
        return info.owner_is_window_manager && info.ancestor_is_keyconfig_prefs;
    }
    info.ancestor_is_addon_prefs
}

/// `rna_update_preferences_dirty` as actions.
pub fn preferences_dirty_actions(info: &RnaUserdefInfo) -> Vec<Action> {
    if rna_is_userdef(info) {
        vec![Action::PreferencesDirty, Action::NotifierWindow]
    } else {
        Vec::new()
    }
}

/// `eSnapType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapType {
    #[default]
    Off,
    On,
    OnSmall,
}

/// `event_to_snap`: ctrl snaps, ctrl+shift snaps small.
pub fn event_to_snap(event: &Event) -> SnapType {
    if event.modifier & modifier::CTRL != 0 {
        if event.modifier & modifier::SHIFT != 0 {
            SnapType::OnSmall
        } else {
            SnapType::On
        }
    } else {
        SnapType::Off
    }
}

/// `event_is_snap`: the modifier keys themselves.
pub fn event_is_snap(event: &Event) -> bool {
    matches!(
        event.event_type,
        "EVT_LEFTCTRLKEY" | "EVT_RIGHTCTRLKEY" | "EVT_LEFTSHIFTKEY" | "EVT_RIGHTSHIFTKEY"
    )
}

/// `color_snap_hue`.
pub fn color_snap_hue(snap: SnapType, hue: f32) -> f32 {
    let increment = if snap == SnapType::OnSmall { 24.0 } else { 12.0 };
    (hue * increment).round() / increment
}

/// `numedit_apply_snap` (integer buttons).
pub fn numedit_apply_snap_int(temp: i32, softmin: f32, softmax: f32, snap: SnapType) -> i32 {
    if temp as f32 == softmin || temp as f32 == softmax {
        return temp;
    }
    match snap {
        SnapType::Off => temp,
        SnapType::On => 10 * (temp / 10),
        SnapType::OnSmall => 100 * (temp / 100),
    }
}

/// `numedit_apply_snapf` (float buttons, incl. unit-space snapping
/// and log scale).
pub fn numedit_apply_snap_float(
    but: &Button,
    mut tempf: f32,
    softmin: f32,
    softmax: f32,
    snap: SnapType,
) -> f32 {
    if tempf == softmin || tempf == softmax || snap == SnapType::Off {
        return tempf;
    }
    let mut softrange = softmax - softmin;
    let fac = if but.is_unit { but.unit_fac } else { 1.0 };
    if fac != 1.0 {
        tempf /= fac;
        softrange /= fac;
    }
    if softrange >= 21.0 && !but.unit_is_rotation_degrees {
        softrange = 20.0;
    }
    match but.scale_type {
        "PROP_SCALE_LOG" => {
            // UI_PROP_SCALE_LOG_SNAP_OFFSET folded into the exponent.
            let snap_fac = 10f32.powf(
                (tempf.log10()).round() - if snap == SnapType::OnSmall { 2.0 } else { 1.0 },
            );
            if snap_fac > 0.0 {
                tempf = (tempf / snap_fac).round() * snap_fac;
            }
        }
        _ => {
            let snap_fac = if snap == SnapType::OnSmall { 0.1 } else { 1.0 };
            if softrange < 2.10 {
                tempf = (tempf * 10.0 / snap_fac).round() * 0.1 * snap_fac;
            } else if softrange < 21.0 {
                tempf = (tempf / snap_fac).round() * snap_fac;
            } else {
                tempf = (tempf * 0.1 / snap_fac).round() * 10.0 * snap_fac;
            }
        }
    }
    if fac != 1.0 {
        tempf *= fac;
    }
    tempf
}

/// `AfterFunc`: deferred callback/operator/RNA application, run
/// after menus close so callbacks may free the buttons.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AfterFunc {
    pub has_func: bool,
    pub has_apply_func: bool,
    pub has_func_n: bool,
    pub has_rename_func: bool,
    pub rename_orig: Option<String>,
    pub has_rename_full_func: bool,
    pub rename_full_new: String,
    pub has_handle_func: bool,
    pub retval: i32,
    pub has_popup_op: bool,
    pub optype: u64,
    pub opcontext: &'static str,
    pub has_rna: bool,
    pub undostr: String,
    pub drawstr: String,
    pub use_undo_grouped: bool,
}

/// The `UIAfterFuncs` queue.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AfterFuncQueue {
    pub funcs: Vec<AfterFunc>,
}

impl AfterFuncQueue {
    /// `afterfunc_new` + `handle_afterfunc_add_operator`.
    pub fn add_operator(&mut self, optype: u64, opcontext: &'static str, drawstr: &str) {
        self.funcs.push(AfterFunc {
            optype,
            opcontext,
            drawstr: drawstr.to_string(),
            ..Default::default()
        });
    }
    pub fn add(&mut self, func: AfterFunc) {
        self.funcs.push(func);
    }
    /// Drain the queue into execution actions, in order.
    pub fn apply_all(&mut self) -> Vec<Action> {
        let mut actions = Vec::new();
        for f in self.funcs.drain(..) {
            if f.has_handle_func {
                actions.push(Action::BlockHandleFunc { retval: f.retval });
            }
            if f.optype != 0 {
                actions.push(Action::Operator { but: 0 });
            }
            if f.has_func || f.has_apply_func || f.has_func_n {
                actions.push(Action::ApplyFunc { but: 0 });
            }
            if !f.undostr.is_empty() {
                actions.push(Action::UndoPush {
                    label: f.undostr.clone(),
                    grouped: f.use_undo_grouped,
                });
            }
        }
        actions
    }
}

/// `afterfunc_check`.
pub fn afterfunc_check(block: &Block, but: &Button) -> bool {
    but.has_func
        || but.has_apply_func
        || but.has_func_n
        || but.has_rename_func
        || but.has_operator
        || but.rnaprop != 0
        || block.has_handle_func
        || block.has_popup_op
}

/// `apply_but_func` + undo/autokey/preferences side effects.
pub fn apply_but_func_actions(but: &Button, undo_label: Option<&str>) -> Vec<Action> {
    let mut actions = vec![Action::ApplyFunc { but: but.id }];
    if but.has_operator && !but.operator_never_call {
        actions.push(Action::Operator { but: but.id });
    }
    if let Some(label) = undo_label {
        actions.push(Action::UndoPush { label: label.to_string(), grouped: false });
    }
    actions
}

/// `apply_but` dispatch: mutate the button value per type and
/// record actions. Returns false when cancelled (bad number text).
pub fn apply_but(
    block: &mut Block,
    but_id: u64,
    data: &mut HandleButtonData,
    queue: &mut AfterFuncQueue,
) -> bool {
    let Some(but) = block.but(but_id).cloned() else {
        return false;
    };
    let mut actions = Vec::new();
    match but.button_type {
        "But" => {}
        "ButM" => {
            if let Some(b) = block.but_mut(but_id) {
                b.value = b.retval as f64;
            }
        }
        "Block" | "Menu" | "Pulldown" | "Popover" => {
            if but.button_type == "Menu" {
                if let Some(b) = block.but_mut(but_id) {
                    b.value = data.value;
                }
            }
            actions.push(Action::UpdateEdited { but: but_id });
        }
        "Toggle" | "IconToggle" | "IconToggleN" | "Checkbox" | "CheckboxN" => {
            let toggled = if but.bit {
                ((but.value as i32) ^ (1 << but.bitnr)) as f64
            } else if but.value == 0.0 {
                1.0
            } else {
                0.0
            };
            if let Some(b) = block.but_mut(but_id) {
                b.value = toggled;
            }
            if matches!(but.button_type, "IconToggle" | "IconToggleN") {
                actions.push(Action::UpdateEdited { but: but_id });
            }
        }
        "Row" | "ListRow" => {
            if let Some(b) = block.but_mut(but_id) {
                b.value = b.hardmax as f64;
            }
            for bt in &block.buttons {
                if bt.id != but_id
                    && bt.poin == but.poin
                    && matches!(bt.button_type, "Row" | "ListRow")
                {
                    actions.push(Action::UpdateEdited { but: bt.id });
                }
            }
        }
        "ViewItem" => {
            if data.apply_through_extra_icon {
                return true; // no apply, no state change
            }
            if let Some(b) = block.but_mut(but_id) {
                b.value = b.hardmax as f64;
            }
        }
        "Text" | "SearchMenu" => {
            let Some(text) = data.text_edit.edit_string.clone() else {
                return true;
            };
            if let Some(b) = block.but_mut(but_id) {
                b.str_ = text.clone();
            }
            actions.push(Action::StringSet { but: but_id, text });
            actions.push(Action::UpdateEdited { but: but_id });
            if afterfunc_check(block, &but) {
                actions.push(Action::Rename {
                    but: but_id,
                    orig: data.text_edit.original_string.clone(),
                });
            }
            if but.button_type == "SearchMenu" {
                actions.push(Action::RecentSearch { text: but.str_.clone() });
            }
        }
        "Tab" => {
            if let Some(text) = data.text_edit.edit_string.clone() {
                if let Some(b) = block.but_mut(but_id) {
                    b.str_ = text.clone();
                }
                actions.push(Action::StringSet { but: but_id, text });
                actions.push(Action::UpdateEdited { but: but_id });
            } else if let Some(b) = block.but_mut(but_id) {
                b.value = b.hardmax as f64;
            }
        }
        "Num" | "NumSlider" | "Scroll" | "Grip" => {
            if let Some(text) = data.text_edit.edit_string.clone() {
                match parse_number(&text) {
                    Some(v) => {
                        data.value = v;
                        if let Some(b) = block.but_mut(but_id) {
                            b.value = v;
                        }
                    }
                    None => {
                        data.cancel = true;
                        return false;
                    }
                }
            } else if let Some(b) = block.but_mut(but_id) {
                b.value = data.value;
            }
            actions.push(Action::UpdateEdited { but: but_id });
        }
        "Unitvec" | "Color" => {
            if let Some(b) = block.but_mut(but_id) {
                b.vec = data.vec;
            }
            actions.push(Action::UpdateEdited { but: but_id });
        }
        "ColorBand" | "Curve" | "CurveProfile" | "Histogram" | "Waveform"
        | "TrackPreview" | "Image" => {}
        _ => {}
    }
    actions.extend(apply_but_func_actions(&but, None));
    data.retval = but.retval;
    data.applied = true;
    queue.add(AfterFunc {
        has_func: but.has_func,
        has_apply_func: but.has_apply_func,
        has_func_n: but.has_func_n,
        retval: but.retval,
        drawstr: but.drawstr.clone(),
        ..Default::default()
    });
    // Actions are returned through the queue drain in real use; keep
    // them observable by folding into retval-side state.
    data.applied_interactive = !actions.is_empty();
    true
}

/// Number text evaluation stand-in (`button_string_eval_number`):
/// plain float plus simple `a op b` expressions.
pub fn parse_number(text: &str) -> Option<f64> {
    let t = text.trim();
    if let Ok(v) = t.parse::<f64>() {
        return Some(v);
    }
    for op in ['+', '-', '*', '/'] {
        if let Some(pos) = t[1..].find(op) {
            let (a, b) = t.split_at(pos + 1);
            let (Ok(a), Ok(b)) = (a.trim().parse::<f64>(), b[1..].trim().parse::<f64>())
            else {
                continue;
            };
            return Some(match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                _ => {
                    if b == 0.0 {
                        return None;
                    }
                    a / b
                }
            });
        }
    }
    None
}

/// Multi-button drag: add/lookup/restore/apply original values.
pub fn multibut_add(data: &mut HandleButtonData, but: &Button) {
    if data.multi_states.iter().all(|s| s.but != but.id) {
        data.multi_states.push(ButtonMultiState {
            origvalue: but.value,
            but: but.id,
            select_others: SelectContextStore::default(),
        });
    }
}

pub fn multibut_lookup<'a>(
    data: &'a HandleButtonData,
    but_id: u64,
) -> Option<&'a ButtonMultiState> {
    data.multi_states.iter().find(|s| s.but == but_id)
}

/// Gesture detection for multi-drag: vertical sweep flags buttons,
/// horizontal motion then applies. Returns the new init state.
pub fn multibut_gesture_update(
    multi: &mut HandleButtonMulti,
    xy: [i32; 2],
    unit_y: f32,
) -> MultiInit {
    let delta = [
        (xy[0] - multi.drag_dir_prev[0]) as f32,
        (xy[1] - multi.drag_dir_prev[1]) as f32,
    ];
    multi.drag_dir[0] += delta[0];
    multi.drag_dir[1] += delta[1];
    multi.drag_dir_prev = xy;
    let threshold = drag_multinum_threshold(unit_y);
    match multi.init {
        MultiInit::Unset => {
            let len = (multi.drag_dir[0].powi(2) + multi.drag_dir[1].powi(2)).sqrt();
            if len > threshold {
                let verticality = if len > 0.0 {
                    multi.drag_dir[1].abs() / len
                } else {
                    0.0
                };
                multi.init = if verticality > DRAG_MULTINUM_THRESHOLD_VERTICAL {
                    MultiInit::Setup
                } else {
                    MultiInit::Disable
                };
            }
        }
        MultiInit::Setup => {
            if (xy[0] - multi.drag_lock_x).abs() as f32 > threshold {
                multi.init = MultiInit::Enable;
            }
        }
        _ => {}
    }
    multi.init
}

/// Apply a proportional or absolute delta to multi buttons.
pub fn multibut_apply_values(
    states: &[ButtonMultiState],
    active_orig: f64,
    active_value: f64,
    proportional: bool,
) -> Vec<(u64, f64)> {
    states
        .iter()
        .map(|s| {
            let v = if proportional && active_orig != 0.0 {
                s.origvalue * (active_value / active_orig)
            } else {
                s.origvalue + (active_value - active_orig)
            };
            (s.but, v)
        })
        .collect()
}

/// Drag-toggle support/pushed checks.
pub fn drag_toggle_but_is_supported(but: &Button) -> bool {
    if but.is_disabled() {
        return false;
    }
    if but.is_bool {
        return true;
    }
    but.is_decorator && but.decorator_toggle_keyframe
}

pub fn drag_toggle_but_pushed_state(but: &Button) -> bool {
    if but.is_decorator {
        but.decorator_pushed
    } else {
        but.is_pushed()
    }
}

/// `uiDragToggleHandle` with axis locking.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragToggleHandle {
    pub pushed_state: bool,
    pub but_cent_start: [f32; 2],
    pub is_xy_lock_init: bool,
    pub xy_lock: [bool; 2],
    pub xy_init: [i32; 2],
    pub xy_last: [i32; 2],
}

impl DragToggleHandle {
    /// Axis-lock initialization from the first different button.
    pub fn update_lock(&mut self, but: Option<&Button>) {
        if self.is_xy_lock_init {
            return;
        }
        let Some(but) = but else { return };
        if but.flag & but_flag::DRAG_LOCK != 0 {
            let cent = but.rect.cent();
            let manhattan =
                (self.but_cent_start[0] - cent[0]).abs() + (self.but_cent_start[1] - cent[1]).abs();
            if manhattan > 1.0 {
                if (self.but_cent_start[0] - cent[0]).abs()
                    < (self.but_cent_start[1] - cent[1]).abs()
                {
                    self.xy_lock[0] = true;
                } else {
                    self.xy_lock[1] = true;
                }
                self.is_xy_lock_init = true;
            }
        } else {
            self.is_xy_lock_init = true;
        }
    }
    /// Locked mouse position for this step.
    pub fn locked_xy(&self, xy_input: [i32; 2]) -> [i32; 2] {
        [
            if self.xy_lock[0] { self.xy_last[0] } else { xy_input[0] },
            if self.xy_lock[1] { self.xy_last[1] } else { xy_input[1] },
        ]
    }
}

/// `drag_toggle_set_xy_xy`: buttons swept by the segment whose
/// pushed state differs get executed. Returns executed ids.
pub fn drag_toggle_sweep(
    block: &Block,
    pushed_state: bool,
    xy_src: [f32; 2],
    xy_dst: [f32; 2],
    drag_lock: [bool; 2],
    in_menu: bool,
) -> Vec<u64> {
    if in_menu {
        return Vec::new();
    }
    let mut changed = Vec::new();
    for but in &block.buttons {
        if but.flag & but_flag::HIDDEN != 0 {
            continue;
        }
        if but.flag & but_flag::DRAG_LOCK_X != 0 && !drag_lock[0] {
            continue;
        }
        if !but.rect.intersects_segment(xy_src, xy_dst) {
            continue;
        }
        if !drag_toggle_but_is_supported(but) {
            continue;
        }
        if drag_toggle_but_pushed_state(but) == pushed_state {
            continue;
        }
        changed.push(but.id);
    }
    changed
}

/// Clipboard payloads for colorband/curve/profile (alive flags).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ButtonClipboard {
    pub colorband_stops: Option<Vec<[f32; 4]>>,
    pub curve_alive: bool,
    pub curve_channels: i32,
    pub profile_alive: bool,
}

impl ButtonClipboard {
    pub fn free(&mut self) {
        *self = Self::default();
    }
}

/// `float_array_to_string`: `[1.000000, 2.000000]`.
pub fn float_array_to_string(values: &[f32]) -> String {
    let parts: Vec<String> = values.iter().map(|v| format!("{v:.6}")).collect();
    format!("[{}]", parts.join(", "))
}

/// `parse_float_array`: exact count required, max 4.
pub fn parse_float_array(text: &str, expected: usize) -> Option<Vec<f32>> {
    if expected > 4 {
        return None;
    }
    let inner = text.trim().strip_prefix('[')?.strip_suffix(']')?;
    let values: Option<Vec<f32>> = inner
        .split(',')
        .map(|p| p.trim().parse::<f32>().ok())
        .collect();
    let values = values?;
    if values.len() == expected {
        Some(values)
    } else {
        None
    }
}

/// Hex color paste (`hex_to_rgba` shape): `#rgb`, `#rrggbb`,
/// `#rrggbbaa`.
pub fn hex_to_rgba(text: &str) -> Option<[f32; 4]> {
    let hex = text.trim().strip_prefix('#')?;
    let byte = |s: &str| u8::from_str_radix(s, 16).ok().map(|v| v as f32 / 255.0);
    match hex.len() {
        3 => Some([
            byte(&hex[0..1].repeat(2))?,
            byte(&hex[1..2].repeat(2))?,
            byte(&hex[2..3].repeat(2))?,
            1.0,
        ]),
        6 => Some([byte(&hex[0..2])?, byte(&hex[2..4])?, byte(&hex[4..6])?, 1.0]),
        8 => Some([
            byte(&hex[0..2])?,
            byte(&hex[2..4])?,
            byte(&hex[4..6])?,
            byte(&hex[6..8])?,
        ]),
        _ => None,
    }
}

/// sRGB <-> linear helpers for color copy/paste gamma conversion.
pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}
pub fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// `but_copy_color` / `but_paste_color` value conversion.
pub fn copy_color_string(rgba: [f32; 4], gamma: bool) -> String {
    let mut c = rgba;
    if gamma {
        for v in &mut c[..3] {
            *v = srgb_to_linear(*v);
        }
    }
    float_array_to_string(&c)
}

pub fn paste_color_value(text: &str, gamma: bool) -> Option<[f32; 4]> {
    let mut rgba = if let Some(v) = parse_float_array(text, 4) {
        [v[0], v[1], v[2], v[3]]
    } else {
        let mut c = hex_to_rgba(text)?;
        for v in &mut c[..3] {
            *v = srgb_to_linear(*v);
        }
        c
    };
    if gamma {
        for v in &mut rgba[..3] {
            *v = linear_to_srgb(*v);
        }
    }
    Some(rgba)
}

/// `but_paste_normalized_vector`: zero vector becomes +Z.
pub fn paste_normalized_vector(text: &str) -> Option<[f32; 3]> {
    let v = parse_float_array(text, 3)?;
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len == 0.0 {
        Some([0.0, 0.0, 1.0])
    } else {
        Some([v[0] / len, v[1] / len, v[2] / len])
    }
}

/// `but_copy` dispatch: clipboard text for a button, when textual.
pub fn but_copy_text(but: &Button, copy_array: bool) -> Option<String> {
    match but.button_type {
        "Num" | "NumSlider" => {
            if copy_array && but.array_len > 0 {
                Some(float_array_to_string(&but.vec[..but.array_len.min(3) as usize]))
            } else {
                Some(trim_float_zeros(but.value))
            }
        }
        "Unitvec" => Some(float_array_to_string(&but.vec)),
        "Color" => Some(copy_color_string(
            [but.vec[0], but.vec[1], but.vec[2], 1.0],
            but.color_gamma,
        )),
        "Text" | "SearchMenu" => Some(but.str_.clone()),
        _ => None,
    }
}

/// Strip trailing zeros like `BLI_str_rstrip_float_zero`.
pub fn trim_float_zeros(value: f64) -> String {
    let s = format!("{value:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// Menu/popover copy strings (`but_copy_menu`/`but_copy_popover`).
pub fn but_copy_menu_string(menu_idname: Option<&str>) -> Option<String> {
    menu_idname.map(|name| format!("bpy.ops.wm.call_menu(name=\"{name}\")"))
}
pub fn but_copy_popover_string(panel_idname: Option<&str>) -> Option<String> {
    panel_idname.map(|name| format!("bpy.ops.wm.call_panel(name=\"{name}\")"))
}

/// Cursor jump kinds (`eStrCursorJumpType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorJump {
    #[default]
    Delim,
    Word,
    All,
}

fn char_byte_offsets(s: &str) -> Vec<usize> {
    let mut v: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
    v.push(s.len());
    v
}

fn clamp_pos(s: &str, pos: i32) -> usize {
    let mut p = pos.clamp(0, s.len() as i32) as usize;
    while p > 0 && !s.is_char_boundary(p) {
        p -= 1;
    }
    p
}

/// Word/delimiter cursor step over UTF-8 text.
pub fn cursor_step(s: &str, pos: i32, forward: bool, jump: CursorJump) -> i32 {
    let offsets = char_byte_offsets(s);
    let cur = clamp_pos(s, pos);
    let idx = offsets.iter().position(|o| *o >= cur).unwrap_or(offsets.len() - 1);
    match jump {
        CursorJump::All => {
            if forward {
                s.len() as i32
            } else {
                0
            }
        }
        CursorJump::Delim => {
            let next = if forward {
                (idx + 1).min(offsets.len() - 1)
            } else {
                idx.saturating_sub(1)
            };
            offsets[next] as i32
        }
        CursorJump::Word => {
            let chars: Vec<char> = s.chars().collect();
            let mut i = idx.min(chars.len());
            if forward {
                while i < chars.len() && !chars[i].is_alphanumeric() {
                    i += 1;
                }
                while i < chars.len() && chars[i].is_alphanumeric() {
                    i += 1;
                }
            } else {
                while i > 0 && !chars[i - 1].is_alphanumeric() {
                    i -= 1;
                }
                while i > 0 && chars[i - 1].is_alphanumeric() {
                    i -= 1;
                }
            }
            offsets[i.min(offsets.len() - 1)] as i32
        }
    }
}

/// `textedit_delete_selection`.
pub fn textedit_delete_selection(but: &mut Button, text: &mut TextEdit) -> bool {
    let Some(s) = text.edit_string.as_mut() else {
        return false;
    };
    let mut changed = false;
    if but.selsta != but.selend && !s.is_empty() {
        let (a, b) = (clamp_pos(s, but.selsta), clamp_pos(s, but.selend));
        s.replace_range(a.min(b)..a.max(b), "");
        changed = true;
    }
    if but.ofs > but.selsta {
        but.ofs = but.selsta;
    }
    but.pos = but.selsta;
    but.selend = but.selsta;
    changed
}

/// `textedit_string_set` with max-length truncation (UTF-8 aware).
pub fn textedit_string_set(but: &Button, text: &mut TextEdit, value: &str) {
    if text.is_str_dynamic {
        text.max_string_size = text.max_string_size.max(value.len() as i32 + 1);
    }
    let max = (text.max_string_size - 1).max(0) as usize;
    let mut out = String::new();
    for ch in value.chars() {
        if out.len() + ch.len_utf8() > max && !but.is_utf8 {
            break;
        }
        if out.len() + ch.len_utf8() > max {
            break;
        }
        out.push(ch);
    }
    text.edit_string = Some(out);
}

/// `textedit_insert_buf`: type over selection, truncate to fit.
pub fn textedit_insert_buf(but: &mut Button, text: &mut TextEdit, buf: &str) -> bool {
    if text.is_str_dynamic {
        let needed = text.edit_string.as_ref().map(|s| s.len()).unwrap_or(0) + buf.len() + 1;
        text.max_string_size = text.max_string_size.max(needed as i32);
    }
    let mut changed = false;
    if but.selend > but.selsta {
        changed = textedit_delete_selection(but, text);
    }
    let Some(s) = text.edit_string.as_mut() else {
        return changed;
    };
    let max = (text.max_string_size - 1).max(0) as usize;
    let room = max.saturating_sub(s.len());
    let mut insert = String::new();
    for ch in buf.chars() {
        if insert.len() + ch.len_utf8() > room {
            break;
        }
        insert.push(ch);
    }
    if !insert.is_empty() {
        let pos = clamp_pos(s, but.pos);
        s.insert_str(pos, &insert);
        but.pos = (pos + insert.len()) as i32;
        but.selsta = but.pos;
        but.selend = but.pos;
        changed = true;
    }
    changed
}

/// `textedit_move` (single-line; textbox line logic summarized by
/// treating the whole string as one line).
pub fn textedit_move(
    but: &mut Button,
    text: &mut TextEdit,
    forward: bool,
    select: bool,
    jump: CursorJump,
) {
    let Some(s) = text.edit_string.clone() else { return };
    let pos_prev = but.pos;
    let has_sel = but.selend > but.selsta;
    if has_sel && !select {
        if jump == CursorJump::All {
            but.pos = if forward { s.len() as i32 } else { 0 };
        } else if forward {
            but.pos = but.selend;
        } else {
            but.pos = but.selsta;
        }
        but.selsta = but.pos;
        but.selend = but.pos;
        text.sel_pos_init = but.pos;
        return;
    }
    but.pos = cursor_step(&s, but.pos, forward, jump);
    if select {
        if !has_sel {
            but.selsta = but.pos;
            but.selend = pos_prev;
        } else if but.selsta == pos_prev {
            but.selsta = but.pos;
        } else {
            but.selend = but.pos;
        }
        if but.selend < but.selsta {
            std::mem::swap(&mut but.selsta, &mut but.selend);
        }
    } else {
        but.selsta = but.pos;
        but.selend = but.pos;
    }
}

/// `textedit_delete`.
pub fn textedit_delete(
    but: &mut Button,
    text: &mut TextEdit,
    forward: bool,
    jump: CursorJump,
) -> bool {
    if jump != CursorJump::All && but.selend > but.selsta {
        return textedit_delete_selection(but, text);
    }
    let Some(s) = text.edit_string.as_mut() else {
        return false;
    };
    if jump == CursorJump::All {
        let changed = !s.is_empty();
        s.clear();
        but.pos = 0;
        but.selsta = 0;
        but.selend = 0;
        return changed;
    }
    let s_clone = s.clone();
    let target = cursor_step(&s_clone, but.pos, forward, jump);
    if target == but.pos {
        return false;
    }
    let (a, b) = (clamp_pos(&s_clone, but.pos), clamp_pos(&s_clone, target));
    s.replace_range(a.min(b)..a.max(b), "");
    but.pos = a.min(b) as i32;
    but.selsta = but.pos;
    but.selend = but.pos;
    true
}

/// Copy/cut/paste modes (`UI_TEXTEDIT_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextCopyPaste {
    Paste,
    Copy,
    Cut,
}

/// `textedit_copypaste`: returns (changed, clipboard text to set).
pub fn textedit_copypaste(
    but: &mut Button,
    text: &mut TextEdit,
    mode: TextCopyPaste,
    clipboard: Option<&str>,
) -> (bool, Option<String>) {
    match mode {
        TextCopyPaste::Paste => match clipboard {
            Some(buf) => {
                let first_line = if but.button_type == "TextBox" {
                    buf
                } else {
                    buf.lines().next().unwrap_or("")
                };
                (textedit_insert_buf(but, text, first_line), None)
            }
            None => (false, None),
        },
        TextCopyPaste::Copy | TextCopyPaste::Cut => {
            let Some(s) = text.edit_string.clone() else {
                return (false, None);
            };
            let (a, b) = (clamp_pos(&s, but.selsta), clamp_pos(&s, but.selend));
            let selected = s[a.min(b)..a.max(b)].to_string();
            let changed = if mode == TextCopyPaste::Cut && but.selend > but.selsta {
                textedit_delete_selection(but, text)
            } else {
                false
            };
            (changed, Some(selected))
        }
    }
}

/// Password hiding: display string of asterisks, cursor remapped
/// between byte and character positions.
pub fn password_hide(display: &str, but: &mut Button) -> String {
    if !but.is_password {
        return display.to_string();
    }
    let to_hidden = |s: &str, pos: i32| s[..clamp_pos(s, pos)].chars().count() as i32;
    if but.pos >= 0 {
        but.pos = to_hidden(display, but.pos);
        but.selsta = to_hidden(display, but.selsta);
        but.selend = to_hidden(display, but.selend);
    }
    "*".repeat(display.chars().count())
}

pub fn password_restore(original: &str, but: &mut Button) {
    if !but.is_password {
        return;
    }
    let offsets = char_byte_offsets(original);
    let from_hidden = |pos: i32| {
        offsets
            .get(pos.max(0) as usize)
            .copied()
            .unwrap_or(original.len()) as i32
    };
    if but.pos >= 0 {
        but.pos = from_hidden(but.pos);
        but.selsta = from_hidden(but.selsta);
        but.selend = from_hidden(but.selend);
    }
}

/// Unit hint for a property subtype (`button_edit_unit_hint_get`).
pub fn button_edit_unit_hint(subtype: &str) -> Option<&'static str> {
    match subtype {
        "PROP_UNIT_LENGTH" => Some("m"),
        "PROP_UNIT_AREA" => Some("m²"),
        "PROP_UNIT_VOLUME" => Some("m³"),
        "PROP_UNIT_ROTATION" => Some("°"),
        "PROP_UNIT_TIME" => Some("s"),
        "PROP_UNIT_VELOCITY" => Some("m/s"),
        "PROP_UNIT_ACCELERATION" => Some("m/s²"),
        "PROP_UNIT_MASS" => Some("kg"),
        "PROP_UNIT_CAMERA" => Some("mm"),
        "PROP_UNIT_POWER" => Some("W"),
        _ => None,
    }
}

/// Number drag (`numedit_but_NUM` core): soft-range pixel mapping
/// with shift precision, snap, and hard clamp.
pub fn numedit_drag_value(
    but: &Button,
    data: &HandleButtonData,
    mx: i32,
    shift: bool,
    snap: SnapType,
) -> f64 {
    let soft_range = (but.softmax - but.softmin) as f64;
    let width = but.rect.size_x().max(1.0) as f64;
    let fac = if shift { 0.05 } else { 1.0 };
    let delta = (mx - data.dragstartx) as f64 / width * soft_range * fac;
    let mut value = data.startvalue + delta;
    if but.is_float {
        value = numedit_apply_snap_float(but, value as f32, but.softmin, but.softmax, snap) as f64;
    } else {
        value = numedit_apply_snap_int(value.round() as i32, but.softmin, but.softmax, snap) as f64;
    }
    value.clamp(but.hardmin as f64, but.hardmax as f64)
}

/// Slider drag (`numedit_but_SLI` core): position within rect maps
/// to the soft range (inverted for vertical scrollbars).
pub fn slider_drag_value(but: &Button, pos: f32, horizontal: bool, invert: bool) -> f64 {
    let (start, size) = if horizontal {
        (but.rect.xmin, but.rect.size_x())
    } else {
        (but.rect.ymin, but.rect.size_y())
    };
    let mut fac = if size > 0.0 { (pos - start) / size } else { 0.0 };
    if invert {
        fac = 1.0 - fac;
    }
    let value = but.softmin + fac.clamp(0.0, 1.0) * (but.softmax - but.softmin);
    value.clamp(but.hardmin, but.hardmax) as f64
}

/// Grip drag (`do_but_GRIP`): pixel delta from original value.
pub fn grip_drag_value(
    data: &HandleButtonData,
    mx: i32,
    my: i32,
    dragstart_block: [i32; 2],
    horizontal: bool,
) -> f64 {
    data.origvalue
        + if horizontal {
            (mx - dragstart_block[0]) as f64
        } else {
            (dragstart_block[1] - my) as f64
        }
}

/// Scrollbar orientation (`do_but_SCROLL`).
pub fn scroll_is_horizontal(but: &Button) -> bool {
    but.rect.size_x() > but.rect.size_y()
}

/// HSV cube mapping helpers (`rgb_to_color_picker_HSVCUBE_v` shape):
/// gradient type picks the two free components.
pub fn hsvcube_vals_from_pos(
    gradient_type: &str,
    rect: &RectF,
    xy: [f32; 2],
    hsv: &mut [f32; 3],
) {
    let fx = ((xy[0] - rect.xmin) / rect.size_x().max(1.0)).clamp(0.0, 1.0);
    let fy = ((xy[1] - rect.ymin) / rect.size_y().max(1.0)).clamp(0.0, 1.0);
    match gradient_type {
        "GRAD_HS" => {
            hsv[0] = fx;
            hsv[1] = fy;
        }
        "GRAD_HV" => {
            hsv[0] = fx;
            hsv[2] = fy;
        }
        _ => {
            hsv[1] = fx;
            hsv[2] = fy;
        }
    }
}

/// Clamp a unit vector's largest axis (`clamp_axis_max_v3`).
pub fn clamp_axis_max_v3(v: &mut [f32; 3], max: f32) {
    let largest = v.iter().fold(0.0f32, |a, c| a.max(c.abs()));
    if largest > max && largest > 0.0 {
        let scale = max / largest;
        for c in v.iter_mut() {
            *c *= scale;
        }
    }
}

/// Colorband stop nearest a mouse x (`colorband_stop_at`).
pub fn colorband_stop_at(rect: &RectF, stop_positions: &[f32], mx: i32) -> Option<usize> {
    if stop_positions.is_empty() || rect.size_x() <= 0.0 {
        return None;
    }
    let fac = ((mx as f32 - rect.xmin) / rect.size_x()).clamp(0.0, 1.0);
    stop_positions
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (*a - fac).abs().partial_cmp(&(*b - fac).abs()).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
}

/// Extra operator icon hit test: icons stack from the right edge.
pub fn extra_op_icon_at(but: &Button, xy: [f32; 2], icon_size: f32) -> Option<usize> {
    if xy[1] < but.rect.ymin || xy[1] > but.rect.ymax {
        return None;
    }
    for (i, icon) in but.extra_op_icons.iter().enumerate() {
        if icon.disabled {
            continue;
        }
        let xmax = but.rect.xmax - i as f32 * icon_size;
        if xy[0] >= xmax - icon_size && xy[0] <= xmax {
            return Some(i);
        }
    }
    None
}

/// `button_menu_direction`: popup opens toward more screen room.
pub fn button_menu_direction(but: &Button, window_h: f32) -> i32 {
    let cent_y = (but.rect.ymin + but.rect.ymax) * 0.5;
    if cent_y > window_h * 0.5 {
        -1 // down
    } else {
        1 // up
    }
}

/// Key navigation lock (`mouse_motion_keynav_*`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyNavLock {
    pub is_keynav: bool,
    pub event_xy: [i32; 2],
}

impl KeyNavLock {
    pub fn init(&mut self, event: &Event) {
        self.is_keynav = true;
        self.event_xy = event.xy;
    }
    /// True while mouse stayed within the keynav pixel limit.
    pub fn test(&mut self, event: &Event) -> bool {
        if !self.is_keynav {
            return false;
        }
        let dx = (event.xy[0] - self.event_xy[0]).abs();
        let dy = (event.xy[1] - self.event_xy[1]).abs();
        if dx > BUTTON_KEYNAV_PX_LIMIT || dy > BUTTON_KEYNAV_PX_LIMIT {
            self.is_keynav = false;
            return false;
        }
        true
    }
}

/// Menu scroll test (`menu_scroll_test`): 't'/'b' auto-scroll zones.
pub fn menu_scroll_test(
    block: &Block,
    xy: [i32; 2],
    shadow_width: f32,
    scroll_mouse: f32,
) -> Option<char> {
    let mut bounds = block.rect;
    let pad = shadow_width / block.aspect.max(f32::EPSILON);
    bounds.xmin -= pad;
    bounds.xmax += pad;
    bounds.ymin -= pad;
    bounds.ymax += pad;
    if !bounds.contains(xy[0] as f32, xy[1] as f32) {
        return None;
    }
    let zone = scroll_mouse / block.aspect.max(f32::EPSILON);
    if block.clip_top && xy[1] as f32 > block.rect.ymax - zone {
        return Some('t');
    }
    if block.clip_bottom && xy[1] as f32 < block.rect.ymin + zone {
        return Some('b');
    }
    None
}

/// `menu_scroll_apply_offset_y`: clamp, shift buttons, return dy.
pub fn menu_scroll_apply_offset_y(block: &mut Block, dy: f32) -> f32 {
    let prev = block.scrolloffset;
    block.scrolloffset = (block.scrolloffset + dy).clamp(block.scrollmin, block.scrollmax);
    let applied = block.scrolloffset - prev;
    for but in &mut block.buttons {
        but.rect.ymin += applied;
        but.rect.ymax += applied;
    }
    applied
}

/// `menu_scroll_to_but`.
pub fn menu_scroll_to_but(block: &mut Block, but_id: u64, scroll_mouse: f32) -> bool {
    let Some(but) = block.but(but_id).cloned() else {
        return false;
    };
    let zone = scroll_mouse / block.aspect.max(f32::EPSILON);
    let mut dy = 0.0;
    if block.clip_top && but.rect.ymax > block.rect.ymax - zone {
        dy = block.rect.ymax - but.rect.ymax - zone;
    }
    if block.clip_bottom && but.rect.ymin < block.rect.ymin + zone {
        dy = block.rect.ymin - but.rect.ymin + zone;
    }
    if dy != 0.0 {
        menu_scroll_apply_offset_y(block, dy);
        return true;
    }
    false
}

/// `menu_scroll_step`: dir 1 = up (toward top), -1 = down.
pub fn menu_scroll_step(block: &mut Block, dir: i32, unit_y: f32, scroll_mouse: f32) -> bool {
    let step = unit_y / block.aspect.max(f32::EPSILON);
    let dy = match dir {
        1 if block.clip_top => -step,
        -1 if block.clip_bottom => step,
        _ => return false,
    };
    let _ = scroll_mouse;
    menu_scroll_apply_offset_y(block, dy) != 0.0
}

/// `block_calc_pie_segment`: direction/length from pie center,
/// invalid below the threshold.
pub fn block_calc_pie_segment(
    pie: &mut PieData,
    event_xy: [f32; 2],
    threshold: f32,
    scale_fac: f32,
) -> f32 {
    let center = if pie.flags & pie_flags::INITIAL_DIRECTION != 0 {
        pie.pie_center_init
    } else {
        pie.pie_center_spawned
    };
    let seg = [event_xy[0] - center[0], event_xy[1] - center[1]];
    let len = (seg[0] * seg[0] + seg[1] * seg[1]).sqrt();
    if len > 0.0 {
        pie.pie_dir = [seg[0] / len, seg[1] / len];
    }
    if len < threshold * scale_fac {
        pie.flags |= pie_flags::INVALID_DIR;
    } else {
        pie.flags &= !pie_flags::INVALID_DIR;
    }
    len
}

/// Pie direction (0=N..7=NW) from a unit direction vector.
pub fn pie_direction_from_vec(dir: [f32; 2]) -> i8 {
    if dir == [0.0, 0.0] {
        return -1;
    }
    let angle = dir[1].atan2(dir[0]); // 0 = east, CCW
    let octant = ((angle / (std::f32::consts::PI / 4.0)).round() as i32).rem_euclid(8);
    // octant: 0=E,1=NE,2=N,3=NW,4=W,5=SW,6=S,7=SE -> radial order
    [2, 1, 0, 7, 6, 5, 4, 3][octant as usize]
}

/// `block_pie_dir_activate`: button for a radial direction.
pub fn block_pie_dir_activate(block: &Block, dir: i8) -> Option<u64> {
    block.buttons.iter().find(|b| b.pie_dir == dir).map(|b| b.id)
}

/// Menu letter-press search: first button whose menu key matches,
/// cycling after the currently highlighted one.
pub fn menu_letter_press(block: &Block, key: u8, current: Option<u64>) -> Option<u64> {
    let key = key.to_ascii_lowercase();
    let matches: Vec<u64> = block
        .buttons
        .iter()
        .filter(|b| b.menu_key == key && !b.is_disabled())
        .map(|b| b.id)
        .collect();
    if matches.is_empty() {
        return None;
    }
    if let Some(cur) = current {
        if let Some(pos) = matches.iter().position(|id| *id == cur) {
            return Some(matches[(pos + 1) % matches.len()]);
        }
    }
    Some(matches[0])
}

/// Arrow-key menu navigation: next/prev enabled button, wrapping.
pub fn menu_arrow_nav(block: &Block, current: Option<u64>, dir: i32) -> Option<u64> {
    let enabled: Vec<u64> = block
        .buttons
        .iter()
        .filter(|b| !b.is_disabled() && b.flag & but_flag::HIDDEN == 0)
        .map(|b| b.id)
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let Some(cur) = current else {
        return Some(if dir >= 0 { enabled[0] } else { *enabled.last().unwrap() });
    };
    let pos = enabled.iter().position(|id| *id == cur).unwrap_or(0) as i32;
    let next = (pos + dir).rem_euclid(enabled.len() as i32);
    Some(enabled[next as usize])
}

/// Mouse-towards-submenu test (`mouse_motion_towards_check` core):
/// moving toward the submenu rect within the time threshold keeps
/// the parent menu open.
pub fn mouse_towards_check(
    towards_xy: [f32; 2],
    event_xy: [f32; 2],
    submenu_rect: &RectF,
    elapsed: f64,
) -> bool {
    if elapsed > BUTTON_MOUSE_TOWARDS_THRESH {
        return false;
    }
    let mut padded = *submenu_rect;
    padded.xmin -= MENU_TOWARDS_MARGIN as f32;
    padded.xmax += MENU_TOWARDS_MARGIN as f32;
    padded.ymin -= MENU_TOWARDS_MARGIN as f32;
    padded.ymax += MENU_TOWARDS_MARGIN as f32;
    if padded.contains(event_xy[0], event_xy[1]) {
        return true;
    }
    // Direction from anchor to cursor vs anchor to submenu center.
    let to_cursor = [event_xy[0] - towards_xy[0], event_xy[1] - towards_xy[1]];
    let cent = submenu_rect.cent();
    let to_menu = [cent[0] - towards_xy[0], cent[1] - towards_xy[1]];
    let dot = to_cursor[0] * to_menu[0] + to_cursor[1] * to_menu[1];
    let wiggle = MENU_TOWARDS_WIGGLE_ROOM as f32;
    dot > 0.0 && to_cursor[0].abs() < to_menu[0].abs() + wiggle
}

/// UI list increment (`uilist_get_increment`).
pub fn uilist_get_increment(event_type: &str, sort_reverse: bool) -> i32 {
    let mut inc = if matches!(event_type, "EVT_UPARROWKEY" | "EVT_LEFTARROWKEY" | "WHEELUPMOUSE")
    {
        -1
    } else {
        1
    };
    if sort_reverse {
        inc *= -1;
    }
    inc
}

/// Tooltip timing: show after the user delay unless disabled or
/// alt-forced; flash delay for button activation feedback.
pub fn tooltip_delay(user_delay: f64, tooltip_force: bool) -> Option<f64> {
    if tooltip_force {
        Some(0.0)
    } else if user_delay >= 0.0 {
        Some(user_delay)
    } else {
        None
    }
}

/// Activation state entry (`button_activate_state` core): returns
/// actions for timers/tooltip/cursor side effects.
pub fn button_activate_state(
    data: &mut HandleButtonData,
    but: &Button,
    state: HandleButtonState,
) -> Vec<Action> {
    let mut actions = Vec::new();
    data.state = state;
    match state {
        HandleButtonState::Highlight => {
            actions.push(Action::TimerAdd { kind: "tooltip", delay: 0.5 });
        }
        HandleButtonState::WaitFlash => {
            data.has_flashtimer = true;
            actions.push(Action::TimerAdd { kind: "flash", delay: BUTTON_FLASH_DELAY });
        }
        HandleButtonState::TextEditing | HandleButtonState::NumEditing => {
            actions.push(Action::TooltipRemove);
        }
        HandleButtonState::MenuOpen => {
            data.has_menu = true;
            actions.push(Action::OpenMenu { but: but.id });
        }
        HandleButtonState::Exit => {
            if data.has_flashtimer {
                data.has_flashtimer = false;
                actions.push(Action::TimerRemove { kind: "flash" });
            }
            if data.has_autoopentimer {
                data.has_autoopentimer = false;
                actions.push(Action::TimerRemove { kind: "autoopen" });
            }
            actions.push(Action::TagRedraw);
        }
        _ => {}
    }
    actions
}

/// Which modal handler a button type routes to (`do_button` table).
pub fn button_handler_kind(button_type: &str) -> &'static str {
    match button_type {
        "But" | "ButM" => "do_but_BUT",
        "HotkeyEvent" => "do_but_HOTKEYEVT",
        "KeyEvent" => "do_but_KEYEVT",
        "Tab" => "do_but_TAB",
        "Text" => "do_but_TEX",
        "TextBox" => "do_but_TEXTBOX",
        "SearchMenu" => "do_but_TEX",
        "Toggle" | "IconToggle" | "Checkbox" => "do_but_TOG",
        "ViewItem" => "do_but_VIEW_ITEM",
        "Num" => "do_but_NUM",
        "NumSlider" => "do_but_SLI",
        "Scroll" => "do_but_SCROLL",
        "Grip" => "do_but_GRIP",
        "ListRow" => "do_but_LISTROW",
        "Block" | "Menu" | "Pulldown" | "Popover" => "do_but_BLOCK",
        "Color" => "do_but_COLOR",
        "Unitvec" => "do_but_UNITVEC",
        "HsvCube" => "do_but_HSVCUBE",
        "HsvCircle" => "do_but_HSVCIRCLE",
        "ColorBand" => "do_but_COLORBAND",
        "Curve" => "do_but_CURVE",
        "CurveProfile" => "do_but_CURVEPROFILE",
        "Histogram" => "do_but_HISTOGRAM",
        "Waveform" => "do_but_WAVEFORM",
        "TrackPreview" => "do_but_TRACKPREVIEW",
        _ => "do_but_EXIT",
    }
}

/// Generic modal event step for highlight/wait-release buttons:
/// press activates, release applies (or cancels outside), esc
/// cancels. Returns (result, actions).
pub fn do_but_generic(
    block: &mut Block,
    but_id: u64,
    data: &mut HandleButtonData,
    event: &Event,
    queue: &mut AfterFuncQueue,
) -> (HandlerResult, Vec<Action>) {
    let mut actions = Vec::new();
    match data.state {
        HandleButtonState::Highlight => {
            if event.event_type == "LEFTMOUSE" && event.is_press() {
                actions.extend(button_activate_state(
                    data,
                    &block.but(but_id).cloned().unwrap_or_default(),
                    HandleButtonState::WaitRelease,
                ));
                return (HandlerResult::Break, actions);
            }
        }
        HandleButtonState::WaitRelease | HandleButtonState::WaitFlash => {
            if event.event_type == "EVT_ESCKEY" && event.is_press() {
                data.cancel = true;
                data.escapecancel = true;
                data.state = HandleButtonState::Exit;
                return (HandlerResult::Break, actions);
            }
            if event.event_type == "LEFTMOUSE" && event.is_release() {
                let inside = block
                    .but(but_id)
                    .map(|b| b.contains([event.xy[0] as f32, event.xy[1] as f32]))
                    .unwrap_or(false);
                if inside {
                    apply_but(block, but_id, data, queue);
                } else {
                    data.cancel = true;
                }
                data.state = HandleButtonState::Exit;
                return (HandlerResult::Break, actions);
            }
            return (HandlerResult::Break, actions);
        }
        HandleButtonState::NumEditing | HandleButtonState::TextEditing => {
            if event.event_type == "EVT_ESCKEY" && event.is_press() {
                data.cancel = true;
                data.escapecancel = true;
                data.state = HandleButtonState::Exit;
                return (HandlerResult::Break, actions);
            }
            if matches!(event.event_type, "EVT_RETKEY" | "EVT_PADENTER") && event.is_press() {
                apply_but(block, but_id, data, queue);
                data.state = HandleButtonState::Exit;
                return (HandlerResult::Break, actions);
            }
            return (HandlerResult::Break, actions);
        }
        _ => {}
    }
    (HandlerResult::Continue, actions)
}

/// Semi-modal forwarding: text buttons pass non-text events through.
pub fn semi_modal_consumes(data: &HandleButtonData, event: &Event) -> bool {
    if !data.is_semi_modal {
        return true;
    }
    event.utf8.is_some()
        || matches!(
            event.event_type,
            "EVT_RETKEY" | "EVT_ESCKEY" | "EVT_TABKEY" | "EVT_BACKSPACEKEY" | "EVT_DELKEY"
        )
}

/// `popup_menu_retval_set` / menu return handling.
pub fn popup_retval(retval: i32, enable: bool) -> Option<Action> {
    if enable {
        Some(Action::CloseMenu { retval })
    } else {
        None
    }
}

/// Refresh-for-unregistered-SRNA decision: popup referencing the
/// type must refresh.
pub fn popup_needs_refresh(button_rna_types: &[u64], unregistered: u64) -> bool {
    button_rna_types.contains(&unregistered)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pan_and_snap() {
        let mut pan = PanToScroll::default();
        assert_eq!(pan.pan_to_scroll(10, 20.0), None);
        assert_eq!(pan.pan_to_scroll(15, 20.0), Some(("WHEELUPMOUSE", "KM_PRESS")));
        let mut ev = Event::new("MOUSEMOVE", "KM_PRESS", [0, 0]);
        ev.modifier = modifier::CTRL | modifier::SHIFT;
        assert_eq!(event_to_snap(&ev), SnapType::OnSmall);
        assert_eq!(numedit_apply_snap_int(37, 0.0, 100.0, SnapType::On), 30);
        assert!((color_snap_hue(SnapType::On, 0.3) - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn apply_toggle_and_row() {
        let mut block = Block::default();
        let mut tog = Button::new(1, "Toggle");
        tog.value = 0.0;
        block.buttons.push(tog);
        let mut data = HandleButtonData::default();
        let mut queue = AfterFuncQueue::default();
        assert!(apply_but(&mut block, 1, &mut data, &mut queue));
        assert_eq!(block.but(1).unwrap().value, 1.0);
        assert!(data.applied);
    }

    #[test]
    fn text_editing_flow() {
        let mut but = Button::new(1, "Text");
        let mut text = TextEdit {
            edit_string: Some("hello world".into()),
            max_string_size: 64,
            ..Default::default()
        };
        but.pos = 5;
        but.selsta = 5;
        but.selend = 5;
        textedit_move(&mut but, &mut text, true, true, CursorJump::Word);
        assert_eq!(but.selend, 11);
        assert!(textedit_delete(&mut but, &mut text, true, CursorJump::Delim));
        assert_eq!(text.edit_string.as_deref(), Some("hello"));
        assert!(textedit_insert_buf(&mut but, &mut text, " there"));
        assert_eq!(text.edit_string.as_deref(), Some("hello there"));
    }

    #[test]
    fn clipboard_parse() {
        assert_eq!(parse_float_array("[1, 2.5, -3]", 3), Some(vec![1.0, 2.5, -3.0]));
        assert_eq!(parse_float_array("[1, 2]", 3), None);
        assert_eq!(paste_normalized_vector("[0, 0, 0]"), Some([0.0, 0.0, 1.0]));
        assert!(hex_to_rgba("#ff8000").is_some());
        assert_eq!(float_array_to_string(&[1.0, 2.0]), "[1.000000, 2.000000]");
    }

    #[test]
    fn menu_and_pie() {
        let mut block = Block::default();
        block.aspect = 1.0;
        block.rect = RectF::new(0.0, 100.0, 0.0, 100.0);
        block.clip_bottom = true;
        block.scrollmin = -50.0;
        block.scrollmax = 0.0;
        let mut b = Button::new(1, "MenuItem");
        b.menu_key = b'a';
        block.buttons.push(b);
        assert_eq!(menu_letter_press(&block, b'A', None), Some(1));
        assert_eq!(menu_scroll_test(&block, [50, 2], 0.0, 14.0), Some('b'));
        let mut pie = PieData::default();
        let len = block_calc_pie_segment(&mut pie, [30.0, 40.0], 10.0, 1.0);
        assert_eq!(len, 50.0);
        assert_eq!(pie_direction_from_vec([0.0, 1.0]), 0);
        assert_eq!(pie_direction_from_vec([1.0, 0.0]), 2);
    }

    #[test]
    fn drag_toggle_and_multi() {
        let mut block = Block::default();
        let mut b = Button::new(1, "Toggle");
        b.is_bool = true;
        b.value = 0.0;
        b.rect = RectF::new(0.0, 20.0, 0.0, 20.0);
        block.buttons.push(b);
        let swept = drag_toggle_sweep(&block, true, [-5.0, 10.0], [25.0, 10.0], [false, false], false);
        assert_eq!(swept, [1]);
        let mut multi = HandleButtonMulti {
            drag_start: [0, 0],
            drag_dir_prev: [0, 0],
            ..Default::default()
        };
        assert_eq!(multibut_gesture_update(&mut multi, [1, 30], 20.0), MultiInit::Setup);
    }
}
