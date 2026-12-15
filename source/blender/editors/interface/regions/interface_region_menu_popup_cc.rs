//! Popup-menu region: menu-memory (cursor over last chosen item), popup /
//! pulldown / slide-out block construction, reports menu, menu-type invoke,
//! confirm/cancel template and close helpers over stand-ins. Live block,
//! RNA and handler execution are recorded as actions.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_menu_popup.cc";
pub const ORIGINAL_LINES: u32 = 940;
pub const STATUS: &str = "written-partial: live block/layout creation, RNA enum stepping, modal handlers, workspace status";

pub const UI_UNIT_X: i32 = 20;
pub const UI_UNIT_Y: i32 = 20;
pub const UI_MENU_WIDTH_MIN: i32 = 80;
pub const UI_MENU_PADDING: i32 = 2;
pub const MENU_LAYOUT_WIDTH: i32 = 200;
pub const RETURN_OK: i32 = 1;
pub const RETURN_CANCEL: i32 = 2;
/// Separator between label and hotkey text in button strings.
pub const UI_SEP_CHAR: char = '|';

pub mod block_flags {
    pub const POPUP_MEMORY: u32 = 1 << 0;
    pub const MOVEMOUSE_QUIT: u32 = 1 << 1;
    pub const NUMSELECT: u32 = 1 << 2;
    pub const LOOP: u32 = 1 << 3;
    pub const KEEP_OPEN: u32 = 1 << 4;
    pub const POPOVER: u32 = 1 << 5;
    pub const POPUP_HOLD: u32 = 1 << 6;
}
pub mod but_flags {
    pub const HAS_SEP_CHAR: u32 = 1 << 0;
    pub const ACTIVE_DEFAULT: u32 = 1 << 1;
    pub const SELECT_DRAW: u32 = 1 << 2;
    pub const TEXT_LEFT: u32 = 1 << 3;
}
pub mod ui_dir {
    pub const UP: u32 = 1 << 0;
    pub const DOWN: u32 = 1 << 1;
    pub const LEFT: u32 = 1 << 2;
    pub const RIGHT: u32 = 1 << 3;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl RectF {
    pub fn size_x(&self) -> f32 {
        self.xmax - self.xmin
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Regular,
    Menu,
    Pulldown,
    Label,
    Sepr,
    SeprLine,
    But,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpCallContext {
    #[default]
    ExecRegionWin,
    InvokeRegionWin,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub id: usize,
    pub kind: ButtonKind,
    pub text: String,
    pub draw_text: String,
    pub rect: RectF,
    pub flag: u32,
    pub editable: bool,
    pub has_menu_step_func: bool,
    pub rna_prop_is_enum: bool,
    pub enum_value: i32,
    pub enum_items: Vec<i32>,
    pub has_context: bool,
    pub block_is_menu: bool,
    pub close_callback_set: bool,
}
impl Button {
    pub fn new(id: usize, kind: ButtonKind, text: &str) -> Self {
        Self {
            id,
            kind,
            text: text.into(),
            draw_text: text.into(),
            rect: RectF::default(),
            flag: 0,
            editable: true,
            has_menu_step_func: false,
            rna_prop_is_enum: false,
            enum_value: 0,
            enum_items: Vec::new(),
            has_context: false,
            block_is_menu: false,
            close_callback_set: false,
        }
    }
}

/// Only RNA enum buttons (or custom step callbacks) can be cycled.
pub fn button_menu_step_poll(but: &Button) -> bool {
    debug_assert_eq!(but.kind, ButtonKind::Menu);
    but.has_menu_step_func || but.rna_prop_is_enum
}

/// Step an enum button by `direction`, wrapping over its items.
/// Returns the new value, or 0 when the button cannot cycle.
pub fn button_menu_step(but: &mut Button, direction: i32) -> i32 {
    if !button_menu_step_poll(but) {
        return 0;
    }
    if but.has_menu_step_func {
        but.enum_value += direction;
        return but.enum_value;
    }
    if but.enum_items.is_empty() {
        return but.enum_value;
    }
    let cur = but
        .enum_items
        .iter()
        .position(|v| *v == but.enum_value)
        .unwrap_or(0) as i32;
    let n = but.enum_items.len() as i32;
    let next = (cur + direction).rem_euclid(n) as usize;
    but.enum_value = but.enum_items[next];
    but.enum_value
}

fn fnv1a(bytes: &[u8]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in bytes {
        h ^= *b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Hash of a button string with the hotkey suffix (after the separator)
/// stripped when present, so labels compare with/without hotkeys.
pub fn popup_string_hash(text: &str, use_sep: bool) -> u32 {
    let before = if use_sep {
        match text.find(UI_SEP_CHAR) {
            Some(idx) => &text[..idx],
            None => text,
        }
    } else {
        text
    };
    fnv1a(before.as_bytes())
}
pub fn popup_menu_hash(title: &str) -> u32 {
    fnv1a(title.as_bytes())
}

/// Menu-memory table: 256 slots keyed by `puphash & 255`, storing the hash
/// of the last chosen item label per menu title. `u32::MAX` = empty
/// (upstream memsets to -1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PopupMenuMemory {
    pub slots: [u32; 256],
}
impl Default for PopupMenuMemory {
    fn default() -> Self {
        Self { slots: [u32::MAX; 256] }
    }
}
impl PopupMenuMemory {
    pub fn set(&mut self, puphash: u32, but: &Button) {
        self.slots[(puphash & 255) as usize] =
            popup_string_hash(&but.text, but.flag & but_flags::HAS_SEP_CHAR != 0);
    }
    /// Index of the remembered button; labels/separators never match.
    pub fn get(&self, puphash: u32, buttons: &[Button]) -> Option<usize> {
        let want = self.slots[(puphash & 255) as usize];
        buttons.iter().position(|b| {
            !matches!(b.kind, ButtonKind::Label | ButtonKind::Sepr | ButtonKind::SeprLine)
                && popup_string_hash(&b.text, b.flag & but_flags::HAS_SEP_CHAR != 0) == want
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub name: String,
    pub flag: u32,
    pub puphash: u32,
    pub direction: u32,
    pub minbounds: f32,
    pub buttons: Vec<Button>,
    pub layout_resolved: bool,
    pub theme_popup: bool,
    pub bounds_offset: [i32; 2],
    pub menuretval: i32,
    pub has_handle: bool,
    pub has_active_default: bool,
}
impl Block {
    pub fn is_empty(&self, ignore_labels: bool) -> bool {
        if ignore_labels {
            !self.buttons.iter().any(|b| b.kind != ButtonKind::Label)
        } else {
            self.buttons.is_empty()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopupAction {
    CreateBlock { name: String },
    CreateLayout { width: i32, op_context: OpCallContext },
    CopyButtonContext,
    CallMenuFunc,
    ResolveLayout,
    SetBlockRegion,
    AddPopupHandlers,
    AddMouseMove,
    ActivateButton(usize),
    WorkspaceStatusSearch,
    ReportError(String),
    DrawMenuType(String),
    FreePopupMenu,
    FreeBlock,
    SetRetval(i32),
    CancelCallback,
    CloseBlock,
    RefreshRegions,
    ClearWorkspaceStatus,
    Separator,
    Label { text: String, icon: i32 },
    TitleButton { text: String, icon: i32 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupMenu {
    pub block: Option<Block>,
    pub has_layout: bool,
    pub layout_ui_units_x: f32,
    pub but: Option<Button>,
    pub butregion: Option<usize>,
    pub title: String,
    pub mx: i32,
    pub my: i32,
    pub popup: bool,
    pub slideout: bool,
    pub has_menu_func: bool,
    pub actions: Vec<PopupAction>,
}
impl Default for PopupMenu {
    fn default() -> Self {
        Self {
            block: None,
            has_layout: false,
            layout_ui_units_x: 0.0,
            but: None,
            butregion: None,
            title: String::new(),
            mx: 0,
            my: 0,
            popup: false,
            slideout: false,
            has_menu_func: false,
            actions: Vec::new(),
        }
    }
}

/// `popup_menu_create_block`: POPUP_MEMORY always flagged; puphash only
/// when a title exists. Operator context is Invoke from a button, else
/// Exec (popups often select an option for an operator).
pub fn popup_menu_create_block(pup: &mut PopupMenu, title: &str, block_name: &str) {
    let mut block = Block {
        name: block_name.to_string(),
        ..Default::default()
    };
    block.flag |= block_flags::POPUP_MEMORY;
    if !title.is_empty() {
        block.puphash = popup_menu_hash(title);
    }
    pup.block = Some(block);
    pup.has_layout = true;
    let op_context = if pup.but.is_some() {
        OpCallContext::InvokeRegionWin
    } else {
        OpCallContext::ExecRegionWin
    };
    pup.actions.push(PopupAction::CreateBlock { name: block_name.into() });
    pup.actions.push(PopupAction::CreateLayout {
        width: MENU_LAYOUT_WIDTH,
        op_context,
    });
    if pup.but.as_ref().map_or(false, |b| b.has_context) {
        pup.actions.push(PopupAction::CopyButtonContext);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupPlacement {
    pub refresh: bool,
    pub prev_bounds_offset: [i32; 2],
    pub region_is_header: bool,
    pub header_align_bottom: bool,
    pub region_is_tools: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupBlockResult {
    pub minwidth: i32,
    pub direction: u32,
    pub offset: [i32; 2],
    pub activate_button: Option<usize>,
}

/// `block_func_POPUP`: build contents, minimum width, direction, and for
/// true popups the mouse offset (menu-memory item under the cursor, else
/// first item); pulldowns flip up from a bottom header; slide-outs go right.
pub fn block_func_popup(
    pup: &mut PopupMenu,
    placement: PopupPlacement,
    memory: &PopupMenuMemory,
) -> PopupBlockResult {
    let mut minwidth = 0;
    if !pup.has_layout {
        let title = pup.title.clone();
        popup_menu_create_block(pup, &title, "block_func_POPUP");
        if pup.has_menu_func {
            pup.actions.push(PopupAction::CallMenuFunc);
        }
        if pup.layout_ui_units_x != 0.0 {
            minwidth = (pup.layout_ui_units_x * UI_UNIT_X as f32) as i32;
        }
        pup.has_layout = false;
    }
    if minwidth == 0 {
        minwidth = match &pup.but {
            Some(but) if !but.draw_text.is_empty() => but.rect.size_x() as i32,
            _ => UI_MENU_WIDTH_MIN,
        };
    }
    let mut direction = match &pup.but {
        Some(_) => {
            let existing = pup.block.as_ref().map_or(0, |b| b.direction);
            if existing != 0 {
                existing
            } else {
                ui_dir::DOWN
            }
        }
        None => ui_dir::DOWN,
    };
    let flip = direction == ui_dir::DOWN;
    let mut offset = [0, 0];
    let mut activate = None;
    {
        let block = pup.block.get_or_insert_with(Block::default);
        block.direction = direction;
        block.layout_resolved = true;
        pup.actions.push(PopupAction::ResolveLayout);
        block.flag |= block_flags::MOVEMOUSE_QUIT | block_flags::NUMSELECT;
        if pup.popup {
            block.flag |= block_flags::LOOP;
            block.theme_popup = true;
            if !placement.refresh {
                let remembered = if block.flag & block_flags::POPUP_MEMORY != 0 {
                    memory.get(block.puphash, &block.buttons)
                } else {
                    None
                };
                if let Some(idx) = remembered {
                    let bt = &block.buttons[idx];
                    offset = [
                        -(bt.rect.xmin + 0.8 * bt.rect.size_x()) as i32,
                        -(bt.rect.ymin + 0.5 * UI_UNIT_Y as f32) as i32,
                    ];
                    if bt.editable {
                        activate = Some(bt.id);
                    }
                } else {
                    offset[0] = block
                        .buttons
                        .iter()
                        .map(|b| -(b.rect.xmin + 0.8 * b.rect.size_x()) as i32)
                        .min()
                        .unwrap_or(0)
                        .min(0);
                    offset[1] = (2.1 * UI_UNIT_Y as f32) as i32;
                    activate = block.buttons.iter().find(|b| b.editable).map(|b| b.id);
                }
            } else {
                offset = placement.prev_bounds_offset;
            }
            block.minbounds = minwidth as f32;
            block.bounds_offset = offset;
        } else {
            if !pup.slideout && flip && placement.region_is_header && placement.header_align_bottom
            {
                direction = ui_dir::UP;
                block.direction = direction;
            }
            block.minbounds = minwidth as f32;
        }
        if pup.slideout {
            direction = ui_dir::RIGHT;
            block.direction = direction;
        }
        if let Some(id) = activate {
            if placement.region_is_tools {
                if let Some(b) = block.buttons.iter_mut().find(|b| b.id == id) {
                    b.flag |= but_flags::SELECT_DRAW;
                }
            }
            pup.actions.push(PopupAction::ActivateButton(id));
        }
    }
    PopupBlockResult { minwidth, direction, offset, activate_button: activate }
}

pub fn block_free_func_popup(pup: &mut PopupMenu) {
    pup.actions.push(PopupAction::FreePopupMenu);
    pup.block = None;
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupBlockHandle {
    pub popup: bool,
    pub can_refresh: bool,
    pub menu_idname: String,
    pub srna_owner: Option<String>,
    pub actions: Vec<PopupAction>,
}

/// `popup_menu_create_impl`: no button means a true popup at the mouse;
/// slide-out when the button's block is a menu; pulldowns advertise Search.
pub fn popup_menu_create_impl(
    but: Option<Button>,
    title: &str,
    can_refresh: bool,
    mouse: [i32; 2],
) -> (PopupMenu, PopupBlockHandle) {
    let mut pup = PopupMenu {
        title: title.to_string(),
        has_menu_func: true,
        ..Default::default()
    };
    let mut handle = PopupBlockHandle {
        popup: false,
        can_refresh,
        menu_idname: String::new(),
        srna_owner: None,
        actions: Vec::new(),
    };
    match but {
        Some(but) => {
            pup.slideout = but.block_is_menu;
            if but.kind == ButtonKind::Pulldown {
                handle.actions.push(PopupAction::WorkspaceStatusSearch);
            }
            pup.but = Some(but);
        }
        None => {
            pup.mx = mouse[0];
            pup.my = mouse[1];
            pup.popup = true;
            handle.popup = true;
            handle.actions.push(PopupAction::AddPopupHandlers);
            handle.actions.push(PopupAction::AddMouseMove);
        }
    }
    (pup, handle)
}

pub fn popup_menu_create(
    but: Option<Button>,
    can_refresh: bool,
    mouse: [i32; 2],
) -> (PopupMenu, PopupBlockHandle) {
    popup_menu_create_impl(but, "", can_refresh, mouse)
}

/// Title label (icon-prefixed text when an icon is given) + separator.
pub fn create_title_button(title: &str, icon: i32) -> Vec<PopupAction> {
    let text = if icon != 0 {
        format!(" {title}")
    } else {
        title.to_string()
    };
    vec![
        PopupAction::TitleButton { text, icon },
        PopupAction::Separator,
    ]
}

pub fn popup_menu_begin_ex(title: &str, block_name: &str, icon: i32) -> PopupMenu {
    let mut pup = PopupMenu {
        title: title.to_string(),
        ..Default::default()
    };
    popup_menu_create_block(&mut pup, title, block_name);
    if let Some(block) = &mut pup.block {
        block.has_handle = true;
    }
    if !title.is_empty() {
        let mut acts = create_title_button(title, icon);
        pup.actions.append(&mut acts);
        if let Some(block) = &mut pup.block {
            let mut label = Button::new(usize::MAX, ButtonKind::Label, title);
            if icon == 0 {
                label.flag |= but_flags::TEXT_LEFT;
            }
            block.buttons.push(label);
        }
    }
    pup
}
pub fn popup_menu_begin(title: &str, icon: i32) -> PopupMenu {
    popup_menu_begin_ex(title, "popup_menu_begin", icon)
}

pub fn popup_menu_but_set(pup: &mut PopupMenu, butregion: Option<usize>, but: Option<Button>) {
    pup.but = but;
    pup.butregion = butregion;
}

/// `popup_menu_end`: becomes a popup at the mouse, handlers added.
pub fn popup_menu_end(pup: &mut PopupMenu, mouse: [i32; 2]) -> PopupBlockHandle {
    pup.popup = true;
    pup.mx = mouse[0];
    pup.my = mouse[1];
    PopupBlockHandle {
        popup: true,
        can_refresh: false,
        menu_idname: String::new(),
        srna_owner: None,
        actions: vec![PopupAction::AddPopupHandlers, PopupAction::AddMouseMove],
    }
}

/// End, or cancel (freeing everything) when the menu has no real items.
pub fn popup_menu_end_or_cancel(pup: &mut PopupMenu, mouse: [i32; 2]) -> bool {
    let empty = pup.block.as_ref().map_or(true, |b| b.is_empty(true));
    if !empty {
        popup_menu_end(pup, mouse);
        true
    } else {
        pup.actions.push(PopupAction::ResolveLayout);
        pup.actions.push(PopupAction::FreeBlock);
        pup.actions.push(PopupAction::FreePopupMenu);
        pup.block = None;
        false
    }
}

pub fn popup_menu_layout(pup: &PopupMenu) -> bool {
    pup.has_layout
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub level: i32,
    pub type_name: String,
    pub message: String,
    pub icon: i32,
}

/// `popup_menu_reports`: one popup, title from the first shown report,
/// separators between reports, each message line a label (icon only on
/// the first line). Reports below `print_level` are skipped.
pub fn popup_menu_reports(
    has_window: bool,
    reports: &[Report],
    print_level: i32,
) -> Option<(PopupMenu, Vec<PopupAction>)> {
    if !has_window {
        return None;
    }
    let mut pup: Option<PopupMenu> = None;
    let mut actions = Vec::new();
    for report in reports {
        if report.level < print_level {
            continue;
        }
        if pup.is_none() {
            let title = format!("Report: {}", report.type_name);
            pup = Some(popup_menu_begin_ex(&title, "popup_menu_reports", 0));
        } else {
            actions.push(PopupAction::Separator);
        }
        for (i, line) in report.message.lines().enumerate() {
            actions.push(PopupAction::Label {
                text: line.to_string(),
                icon: if i == 0 { report.icon } else { 0 },
            });
        }
        if report.message.is_empty() {
            actions.push(PopupAction::Label { text: String::new(), icon: report.icon });
        }
    }
    pup.map(|mut p| {
        popup_menu_end(&mut p, [0, 0]);
        (p, actions)
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct MenuType {
    pub idname: String,
    pub label: String,
    pub search_on_key_press: bool,
    pub poll_ok: bool,
    pub srna_owner: Option<String>,
}

pub fn popup_menu_create_from_menutype(
    mt: &MenuType,
    title: &str,
    icon: i32,
    mouse: [i32; 2],
) -> (PopupMenu, PopupBlockHandle) {
    let (mut pup, mut handle) = popup_menu_create_impl(None, title, true, mouse);
    if !title.is_empty() {
        let mut acts = create_title_button(title, icon);
        pup.actions.append(&mut acts);
    }
    pup.actions.push(PopupAction::DrawMenuType(mt.idname.clone()));
    handle.srna_owner = mt.srna_owner.clone();
    handle.menu_idname = mt.idname.clone();
    if mt.search_on_key_press || !mt.idname.is_empty() {
        handle.actions.push(PopupAction::WorkspaceStatusSearch);
    }
    (pup, handle)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    Interface,
    Cancelled,
    CancelledPassThrough,
}

pub fn popup_menu_invoke(
    idname: &str,
    mt: Option<MenuType>,
    mouse: [i32; 2],
) -> (OperatorStatus, Option<PopupMenu>, Vec<PopupAction>) {
    let Some(mt) = mt else {
        return (
            OperatorStatus::Cancelled,
            None,
            vec![PopupAction::ReportError(format!("Menu \"{idname}\" not found"))],
        );
    };
    if !mt.poll_ok {
        return (OperatorStatus::CancelledPassThrough, None, Vec::new());
    }
    let title = mt.label.clone();
    let (pup, _handle) = popup_menu_create_from_menutype(&mt, &title, 0, mouse);
    (OperatorStatus::Interface, Some(pup), Vec::new())
}

/// Generic popup-block invoke (operator dialogs etc.).
#[derive(Clone, Debug, PartialEq)]
pub struct PopupBlockInvoke {
    pub handle: PopupBlockHandle,
    pub has_cancel_func: bool,
    pub has_popup_func: bool,
}
pub fn popup_block_invoke_ex(can_refresh: bool, has_cancel: bool) -> PopupBlockInvoke {
    PopupBlockInvoke {
        handle: PopupBlockHandle {
            popup: true,
            can_refresh,
            menu_idname: String::new(),
            srna_owner: None,
            actions: vec![PopupAction::AddPopupHandlers, PopupAction::AddMouseMove],
        },
        has_cancel_func: has_cancel,
        has_popup_func: false,
    }
}
pub fn popup_block_invoke() -> PopupBlockInvoke {
    popup_block_invoke_ex(true, false)
}
pub fn popup_block_ex(has_cancel: bool) -> PopupBlockInvoke {
    let mut inv = popup_block_invoke_ex(true, has_cancel);
    inv.has_popup_func = true;
    inv
}

/// Close callback for confirm/cancel template buttons.
pub fn popup_block_template_close_cb(block: &mut Block, has_cancel: bool) -> Vec<PopupAction> {
    if !block.has_handle {
        return Vec::new(); // "used outside of a popup"
    }
    block.menuretval = RETURN_CANCEL;
    let mut actions = vec![PopupAction::SetRetval(RETURN_CANCEL)];
    if has_cancel {
        actions.push(PopupAction::CancelCallback);
    }
    actions.push(PopupAction::CloseBlock);
    actions
}

pub fn popup_block_template_confirm_is_supported(block: &Block) -> bool {
    block.flag & (block_flags::KEEP_OPEN | block_flags::POPOVER) != 0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmButton {
    Confirm,
    Cancel,
}
/// Order of confirm/cancel buttons: Windows puts confirm first.
pub fn confirm_button_order(windows_layout: bool) -> [ConfirmButton; 2] {
    if windows_layout {
        [ConfirmButton::Confirm, ConfirmButton::Cancel]
    } else {
        [ConfirmButton::Cancel, ConfirmButton::Confirm]
    }
}

/// `popup_block_template_confirm`: attach close callback unless the block
/// loops (menuretval closes it), and mark the default button active
/// unless one already is.
pub fn popup_block_template_confirm(
    block: &mut Block,
    cancel_default: bool,
    confirm_id: Option<usize>,
    cancel_id: Option<usize>,
    windows_layout: bool,
) {
    for which in confirm_button_order(windows_layout) {
        let (id, is_cancel) = match which {
            ConfirmButton::Confirm => (confirm_id, false),
            ConfirmButton::Cancel => (cancel_id, true),
        };
        let Some(id) = id else { continue };
        if let Some(but) = block.buttons.iter_mut().find(|b| b.id == id) {
            if block.flag & block_flags::LOOP == 0 {
                but.close_callback_set = true;
            }
            if is_cancel == cancel_default && !block.has_active_default {
                but.flag |= but_flags::ACTIVE_DEFAULT;
                block.has_active_default = true;
            }
        }
    }
}

/// Plan for `popup_block_template_confirm_op`: empty text hides a button;
/// both shown means an even split; a lone cancel becomes the default.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmOpPlan {
    pub confirm_text: String,
    pub cancel_text: String,
    pub show_confirm: bool,
    pub show_cancel: bool,
    pub split_half: bool,
    pub cancel_default: bool,
}
pub fn popup_block_template_confirm_op(
    confirm_text: Option<&str>,
    cancel_text: Option<&str>,
    cancel_default: bool,
) -> ConfirmOpPlan {
    let confirm_text = confirm_text.unwrap_or("OK").to_string();
    let cancel_text = cancel_text.unwrap_or("Cancel").to_string();
    let show_confirm = !confirm_text.is_empty();
    let show_cancel = !cancel_text.is_empty();
    ConfirmOpPlan {
        split_half: show_confirm && show_cancel,
        cancel_default: if !show_confirm { true } else { cancel_default },
        confirm_text,
        cancel_text,
        show_confirm,
        show_cancel,
    }
}

/// `popup_block_close`: remove handlers/free, refresh sibling regions for
/// nested popups, clear workspace status. No window (file load) = no-op
/// beyond status clear.
pub fn popup_block_close(block: &Block, has_window: bool) -> Vec<PopupAction> {
    let mut actions = Vec::new();
    if block.has_handle && has_window {
        actions.push(PopupAction::CloseBlock);
        actions.push(PopupAction::RefreshRegions);
    }
    actions.push(PopupAction::ClearWorkspaceStatus);
    actions
}

pub fn popup_block_name_exists(block_names: &[&str], name: &str) -> bool {
    block_names.contains(&name)
}

/// Walk parent popups: true when any ancestor popup belongs to an operator.
pub fn popup_region_from_operator(chain: &[(bool, bool)]) -> bool {
    // (in_screen, has_popup_op) per ancestor, innermost first.
    for (in_screen, has_op) in chain {
        if !in_screen {
            return false;
        }
        if *has_op {
            return true;
        }
    }
    false
}

pub fn popup_menu_close(block: &mut Block, is_cancel: bool) {
    block.menuretval = if is_cancel { RETURN_CANCEL } else { RETURN_OK };
}
pub fn popup_menu_close_from_but(block: &mut Block, is_cancel: bool) {
    popup_menu_close(block, is_cancel);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enum_step_wraps() {
        let mut but = Button::new(1, ButtonKind::Menu, "Mode");
        but.rna_prop_is_enum = true;
        but.enum_items = vec![10, 20, 30];
        but.enum_value = 30;
        assert_eq!(button_menu_step(&mut but, 1), 10);
        assert_eq!(button_menu_step(&mut but, -1), 30);
        let mut plain = Button::new(2, ButtonKind::Menu, "X");
        assert_eq!(button_menu_step(&mut plain, 1), 0);
    }
    #[test]
    fn memory_skips_labels_and_hotkeys() {
        let mut mem = PopupMenuMemory::default();
        let hash = popup_menu_hash("File");
        let mut item = Button::new(2, ButtonKind::Regular, "Open|Ctrl O");
        item.flag |= but_flags::HAS_SEP_CHAR;
        mem.set(hash, &item);
        let mut label = Button::new(1, ButtonKind::Label, "Open");
        label.editable = false;
        let mut plain = Button::new(3, ButtonKind::Regular, "Open");
        plain.flag = 0;
        // Hash stored from "Open" (sep stripped) matches plain "Open",
        // but the label at index 0 is skipped.
        assert_eq!(mem.get(hash, &[label, plain]), Some(1));
    }
    #[test]
    fn popup_offset_uses_memory() {
        let mut pup = popup_menu_begin("File", 0);
        pup.popup = true;
        pup.has_layout = false;
        let mut item = Button::new(5, ButtonKind::Regular, "Open");
        item.rect = RectF { xmin: 0.0, xmax: 100.0, ymin: 40.0, ymax: 60.0 };
        pup.block.as_mut().unwrap().buttons.push(item.clone());
        let mut mem = PopupMenuMemory::default();
        mem.set(popup_menu_hash("File"), &item);
        let r = block_func_popup(&mut pup, PopupPlacement::default(), &mem);
        assert_eq!(r.offset, [-80, -50]);
        assert_eq!(r.activate_button, Some(5));
    }
    #[test]
    fn end_or_cancel_empty() {
        let mut pup = popup_menu_begin("T", 0);
        assert!(!popup_menu_end_or_cancel(&mut pup, [0, 0]));
        let mut pup2 = popup_menu_begin("T", 0);
        pup2.block.as_mut().unwrap().buttons.push(Button::new(1, ButtonKind::Regular, "Go"));
        assert!(popup_menu_end_or_cancel(&mut pup2, [3, 4]));
        assert_eq!((pup2.mx, pup2.my), (3, 4));
    }
    #[test]
    fn confirm_template_defaults() {
        let mut block = Block::default();
        block.buttons = vec![
            Button::new(1, ButtonKind::But, "Cancel"),
            Button::new(2, ButtonKind::But, "OK"),
        ];
        popup_block_template_confirm(&mut block, false, Some(2), Some(1), false);
        assert!(block.buttons[1].flag & but_flags::ACTIVE_DEFAULT != 0);
        assert!(block.buttons[0].close_callback_set);
        let plan = popup_block_template_confirm_op(Some(""), None, false);
        assert!(!plan.show_confirm && plan.cancel_default && !plan.split_half);
    }
    #[test]
    fn reports_filter_and_split() {
        let reports = vec![
            Report { level: 1, type_name: "Info".into(), message: "a\nb".into(), icon: 7 },
            Report { level: 0, type_name: "Debug".into(), message: "x".into(), icon: 0 },
        ];
        let (_pup, actions) = popup_menu_reports(true, &reports, 1).unwrap();
        assert_eq!(actions.len(), 2);
        assert!(popup_menu_reports(false, &reports, 0).is_none());
    }
}
