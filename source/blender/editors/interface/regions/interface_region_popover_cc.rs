//! Popover region: panel popovers attached to a button (or free-floating),
//! direction/bounds resolution, keymap handling and begin/end API over
//! stand-ins. Live block creation/handlers are recorded as actions.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_popover.cc";
pub const ORIGINAL_LINES: u32 = 469;
pub const STATUS: &str = "written-partial: live block/layout creation, modal/keymap handlers, panel draw callbacks";

pub const UI_POPOVER_WIDTH_UNITS: i32 = 12;
pub const UI_MENU_WIDTH_MIN: i32 = 80;
pub const UI_UNIT_X: i32 = 20;
pub const UI_UNIT_Y: i32 = 20;
pub const UI_DEFAULT_TEXT_POINTS: f32 = 11.0;
pub const RETURN_OK: i32 = 1;

pub mod block_flags {
    pub const KEEP_OPEN: u32 = 1 << 0;
    pub const POPOVER: u32 = 1 << 1;
    pub const POPOVER_ONCE: u32 = 1 << 2;
    pub const NUMSELECT: u32 = 1 << 3;
    pub const LOOP: u32 = 1 << 4;
    pub const SHOW_SHORTCUT_ALWAYS: u32 = 1 << 5;
}
pub mod ui_dir {
    pub const UP: u32 = 1 << 0;
    pub const DOWN: u32 = 1 << 1;
    pub const LEFT: u32 = 1 << 2;
    pub const RIGHT: u32 = 1 << 3;
    pub const CENTER_X: u32 = 1 << 4;
    pub const CENTER_Y: u32 = 1 << 5;
}
pub mod but_flags {
    pub const SELECT: u32 = 1 << 0;
    pub const SELECT_DRAW: u32 = 1 << 1;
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
    pub fn cent_x(&self) -> f32 {
        (self.xmin + self.xmax) * 0.5
    }
    pub fn cent_y(&self) -> f32 {
        (self.ymin + self.ymax) * 0.5
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpCallContext {
    #[default]
    ExecRegionWin,
    InvokeRegionWin,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupAttachDirection {
    #[default]
    Vertical,
    Horizontal,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Regular,
    Popover,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub id: usize,
    pub kind: ButtonKind,
    pub rect: RectF,
    pub flag: u32,
    pub editable: bool,
    pub attach_direction: PopupAttachDirection,
    pub has_context: bool,
    /// Whether the button's owning block is itself a menu (slide-out).
    pub block_is_menu: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub flag: u32,
    pub direction: u32,
    pub minbounds: f32,
    pub bounds_offset: [i32; 2],
    pub bounds_margin: i32,
    pub bounds_popup: bool,
    pub theme_popup: bool,
    pub buttons: Vec<Button>,
    pub layout_resolved: bool,
    pub region_set: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelType {
    pub idname: String,
    pub ui_units_x: i32,
    pub offset_units_xy: [f32; 2],
    pub has_poll: bool,
    pub poll_ok: bool,
    pub srna_owner: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopoverAction {
    CreateBlock,
    CreateLayout { width: i32, op_context: OpCallContext },
    CopyButtonContext,
    CallPopoverFunc,
    ResolveLayout,
    SetBlockRegion,
    AddPopupHandlers,
    AddMouseMove,
    RemoveKeymapHandler,
    AddKeymapHandlerPriority,
    ReprioritizeKeymapHandler,
    TagRefreshUi,
    ActiveOnlyFlaggedButtons,
    DrawPanelType(String),
    ReportError(String),
    FreePopover,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Popover {
    pub block: Option<Block>,
    pub has_layout: bool,
    pub but: Option<Button>,
    pub butregion: Option<usize>,
    pub window: Option<usize>,
    pub keymap: Option<String>,
    pub keymap_handler: bool,
    pub has_popover_func: bool,
    pub panel_type: Option<PanelType>,
    pub ui_size_x: i32,
    pub use_numselect: bool,
    pub is_once: bool,
    pub menuretval: i32,
    pub actions: Vec<PopoverAction>,
}
impl Default for Popover {
    fn default() -> Self {
        Self {
            block: None,
            has_layout: false,
            but: None,
            butregion: None,
            window: None,
            keymap: None,
            keymap_handler: false,
            has_popover_func: false,
            panel_type: None,
            ui_size_x: 0,
            use_numselect: false,
            is_once: false,
            menuretval: 0,
            actions: Vec::new(),
        }
    }
}

/// Popover pixel width from panel units, widget unit and text point size.
pub fn popover_ui_size_x(panel_units_x: i32, widget_unit: i32, text_points: f32) -> i32 {
    let units = if panel_units_x == 0 {
        UI_POPOVER_WIDTH_UNITS
    } else {
        panel_units_x
    };
    (units as f32 * widget_unit as f32 * (text_points / UI_DEFAULT_TEXT_POINTS)) as i32
}

/// `popover_create_block`: KEEP_OPEN|POPOVER block with vertical panel
/// layout; copies the button's context when present.
pub fn popover_create_block(pup: &mut Popover, op_context: OpCallContext) {
    debug_assert!(pup.ui_size_x != 0);
    let mut block = Block::default();
    block.flag |= block_flags::KEEP_OPEN | block_flags::POPOVER;
    if pup.is_once {
        block.flag |= block_flags::POPOVER_ONCE;
    }
    pup.block = Some(block);
    pup.has_layout = true;
    pup.actions.push(PopoverAction::CreateBlock);
    pup.actions.push(PopoverAction::CreateLayout {
        width: pup.ui_size_x,
        op_context,
    });
    if pup.but.as_ref().map_or(false, |b| b.has_context) {
        pup.actions.push(PopoverAction::CopyButtonContext);
    }
}

/// Inputs describing where the popover is being opened from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopoverPlacement {
    pub refresh: bool,
    pub region_has_panels: bool,
    pub region_is_header: bool,
    pub header_align_bottom: bool,
    pub prev_bounds_offset: [i32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PopoverBlockResult {
    pub direction: u32,
    pub max_size_y: Option<f32>,
    pub bounds_offset: [i32; 2],
}

/// `block_func_POPOVER`: create contents if needed, then resolve
/// direction/bounds for button-attached, offset-panel and free cases.
pub fn block_func_popover(
    pup: &mut Popover,
    placement: PopoverPlacement,
    widget_unit: i32,
) -> PopoverBlockResult {
    if !pup.has_layout {
        popover_create_block(pup, OpCallContext::InvokeRegionWin);
        if pup.has_popover_func {
            pup.actions.push(PopoverAction::CallPopoverFunc);
        }
        pup.has_layout = false;
    }
    let block_margin = widget_unit / 2;
    let mut max_size_y = None;
    let direction;
    {
        let block = pup.block.get_or_insert_with(Block::default);
        if pup.use_numselect {
            block.flag |= block_flags::NUMSELECT;
        }
        if !block.region_set {
            block.region_set = true;
            pup.actions.push(PopoverAction::SetBlockRegion);
        }
        block.layout_resolved = true;
        pup.actions.push(PopoverAction::ResolveLayout);

        let horizontal = pup.but.as_ref().map_or(false, |b| {
            b.kind == ButtonKind::Popover
                && b.attach_direction == PopupAttachDirection::Horizontal
        });
        let mut dir = if horizontal {
            ui_dir::LEFT
        } else {
            ui_dir::DOWN | ui_dir::CENTER_X
        };

        if let Some(but) = &pup.but {
            block.minbounds = but.rect.size_x();
            block.bounds_margin = block_margin;
            block.bounds_popup = false;
            let slideout = but.block_is_menu;
            if slideout {
                dir = ui_dir::RIGHT;
            }
            if !placement.refresh {
                block.bounds_offset = [but.rect.cent_x() as i32, but.rect.cent_y() as i32];
            } else {
                block.bounds_offset = placement.prev_bounds_offset;
            }
            if !slideout {
                if placement.region_has_panels && dir & ui_dir::DOWN != 0 {
                    // Open upward so values below stay visible.
                    dir = ui_dir::UP | ui_dir::CENTER_X;
                } else if placement.region_is_header && placement.header_align_bottom {
                    dir = ui_dir::UP | ui_dir::CENTER_X;
                }
            }
            // Cap height so refreshes near the window bottom stay on-screen.
            max_size_y = Some(UI_UNIT_Y as f32 * 16.0);
        } else if pup
            .panel_type
            .as_ref()
            .map_or(false, |pt| pt.offset_units_xy != [0.0, 0.0])
        {
            let pt = pup.panel_type.as_ref().unwrap();
            block.flag |= block_flags::LOOP;
            block.theme_popup = true;
            block.minbounds = UI_MENU_WIDTH_MIN as f32;
            block.bounds_margin = block_margin;
            block.bounds_popup = true;
            block.bounds_offset = [
                (pt.offset_units_xy[0] * UI_UNIT_X as f32) as i32,
                (pt.offset_units_xy[1] * UI_UNIT_Y as f32) as i32,
            ];
        } else {
            block.flag |= block_flags::LOOP;
            block.theme_popup = true;
            block.minbounds = UI_MENU_WIDTH_MIN as f32;
            block.bounds_margin = block_margin;
            block.bounds_popup = true;
            if !placement.refresh {
                let selected = block
                    .buttons
                    .iter()
                    .find(|b| b.flag & (but_flags::SELECT | but_flags::SELECT_DRAW) != 0);
                let first_editable = block.buttons.iter().find(|b| b.editable);
                block.bounds_offset = if let Some(but) = selected {
                    [
                        -(but.rect.xmin + 0.8 * but.rect.size_x()) as i32,
                        -but.rect.cent_y() as i32,
                    ]
                } else {
                    [
                        -(pup.ui_size_x / 2),
                        first_editable
                            .map(|b| -b.rect.cent_y() as i32)
                            .unwrap_or(UI_UNIT_Y / 2),
                    ]
                };
            } else {
                block.bounds_offset = placement.prev_bounds_offset;
            }
        }
        block.direction = dir;
        direction = dir;
    }
    PopoverBlockResult {
        direction,
        max_size_y,
        bounds_offset: pup.block.as_ref().map_or([0, 0], |b| b.bounds_offset),
    }
}

pub fn block_free_func_popover(pup: &mut Popover) {
    if pup.keymap.is_some() {
        pup.actions.push(PopoverAction::RemoveKeymapHandler);
        pup.keymap = None;
        pup.keymap_handler = false;
    }
    pup.actions.push(PopoverAction::FreePopover);
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupBlockHandle {
    pub popup: bool,
    pub can_refresh: bool,
    pub srna_owner: Option<String>,
    pub actions: Vec<PopoverAction>,
}

/// `popover_panel_create`: size from panel type; handlers only when not
/// attached to a button (the button forwards events itself).
pub fn popover_panel_create(
    but: Option<Button>,
    panel_type: PanelType,
    widget_unit: i32,
    text_points: f32,
    leftmouse_press: bool,
) -> (Popover, PopupBlockHandle) {
    let mut pup = Popover {
        ui_size_x: popover_ui_size_x(panel_type.ui_units_x, widget_unit, text_points),
        has_popover_func: true,
        is_once: leftmouse_press,
        but,
        ..Default::default()
    };
    let srna_owner = panel_type.srna_owner.clone();
    pup.panel_type = Some(panel_type);
    let mut handle = PopupBlockHandle {
        popup: false,
        can_refresh: true,
        srna_owner,
        actions: Vec::new(),
    };
    if pup.but.is_none() {
        handle.actions.push(PopoverAction::AddPopupHandlers);
        handle.actions.push(PopoverAction::AddMouseMove);
        handle.popup = true;
    }
    (pup, handle)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    Interface,
    Cancelled,
    CancelledPassThrough,
}

/// `popover_panel_invoke`: missing panel reports, failed poll passes the
/// event through; keep-open uses refreshable panel create, otherwise the
/// begin/draw/end path.
pub fn popover_panel_invoke(
    idname: &str,
    panel_type: Option<PanelType>,
    keep_open: bool,
    use_numselect: bool,
    widget_unit: i32,
) -> (OperatorStatus, Option<Popover>, Vec<PopoverAction>) {
    let Some(pt) = panel_type else {
        return (
            OperatorStatus::Cancelled,
            None,
            vec![PopoverAction::ReportError(format!("Panel \"{idname}\" not found"))],
        );
    };
    if pt.has_poll && !pt.poll_ok {
        return (OperatorStatus::CancelledPassThrough, None, Vec::new());
    }
    let mut actions = Vec::new();
    let pup = if keep_open {
        let (mut pup, _handle) =
            popover_panel_create(None, pt, widget_unit, UI_DEFAULT_TEXT_POINTS, false);
        pup.use_numselect = use_numselect;
        // Refresh recreates the block with the region visible so
        // numselect/confirm callbacks attach correctly.
        actions.push(PopoverAction::TagRefreshUi);
        pup
    } else {
        let mut pup = popover_begin(widget_unit * pt.ui_units_x, None, use_numselect, widget_unit);
        actions.push(PopoverAction::DrawPanelType(pt.idname.clone()));
        pup.panel_type = Some(pt);
        popover_end(&mut pup, None);
        pup
    };
    actions.push(PopoverAction::ActiveOnlyFlaggedButtons);
    (OperatorStatus::Interface, Some(pup), actions)
}

/// `popover_begin`: width 0 means the default popover width; optionally
/// attaches to the active button. Block/handle are pre-created so buttons
/// can point at return values.
pub fn popover_begin(
    ui_menu_width: i32,
    active_button: Option<Button>,
    use_numselect: bool,
    widget_unit: i32,
) -> Popover {
    let width = if ui_menu_width == 0 {
        widget_unit * UI_POPOVER_WIDTH_UNITS
    } else {
        ui_menu_width
    };
    let mut pup = Popover {
        ui_size_x: width,
        use_numselect,
        but: active_button,
        ..Default::default()
    };
    if pup.but.is_some() {
        pup.butregion = Some(0);
    }
    popover_create_block(&mut pup, OpCallContext::ExecRegionWin);
    pup
}

/// Keymap post-callback: any keymap item confirms the popover.
pub fn popover_keymap_fn(pup: &mut Popover) {
    pup.menuretval = RETURN_OK;
}

/// `popover_end`: optional keymap (shown shortcuts, priority handler),
/// popup handlers, and KEEP_OPEN cleared for begin/end popovers.
pub fn popover_end(pup: &mut Popover, keymap: Option<String>) -> PopupBlockHandle {
    if let Some(km) = keymap {
        if let Some(block) = &mut pup.block {
            block.flag |= block_flags::SHOW_SHORTCUT_ALWAYS;
        }
        pup.keymap = Some(km);
        pup.keymap_handler = true;
        pup.actions.push(PopoverAction::AddKeymapHandlerPriority);
    }
    let mut handle = PopupBlockHandle {
        popup: true,
        can_refresh: false,
        srna_owner: None,
        actions: vec![PopoverAction::AddPopupHandlers, PopoverAction::AddMouseMove],
    };
    if pup.keymap.is_some() {
        // Re-add at head so the keymap handler gets priority.
        handle.actions.push(PopoverAction::ReprioritizeKeymapHandler);
    }
    if let Some(block) = &mut pup.block {
        block.flag &= !block_flags::KEEP_OPEN;
    }
    handle
}

pub fn popover_layout(pup: &Popover) -> bool {
    pup.has_layout
}

pub fn popover_once_clear(pup: &mut Popover) {
    pup.is_once = false;
    if let Some(block) = &mut pup.block {
        block.flag &= !block_flags::POPOVER_ONCE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn but(kind: ButtonKind) -> Button {
        Button {
            id: 1,
            kind,
            rect: RectF { xmin: 10.0, xmax: 110.0, ymin: 0.0, ymax: 20.0 },
            flag: 0,
            editable: false,
            attach_direction: PopupAttachDirection::Vertical,
            has_context: false,
            block_is_menu: false,
        }
    }
    #[test]
    fn width_defaults_and_scaling() {
        assert_eq!(popover_ui_size_x(0, 20, 11.0), 12 * 20);
        assert_eq!(popover_ui_size_x(10, 20, 22.0), 400);
    }
    #[test]
    fn direction_rules() {
        let mut pup = popover_begin(0, Some(but(ButtonKind::Popover)), false, 20);
        let r = block_func_popover(&mut pup, PopoverPlacement::default(), 20);
        assert_eq!(r.direction, ui_dir::DOWN | ui_dir::CENTER_X);
        assert_eq!(r.max_size_y, Some(320.0));
        let mut pup2 = popover_begin(0, Some(but(ButtonKind::Popover)), false, 20);
        let r2 = block_func_popover(
            &mut pup2,
            PopoverPlacement { region_has_panels: true, ..Default::default() },
            20,
        );
        assert_eq!(r2.direction, ui_dir::UP | ui_dir::CENTER_X);
        let mut b = but(ButtonKind::Popover);
        b.attach_direction = PopupAttachDirection::Horizontal;
        let mut pup3 = popover_begin(0, Some(b), false, 20);
        assert_eq!(
            block_func_popover(&mut pup3, PopoverPlacement::default(), 20).direction,
            ui_dir::LEFT
        );
    }
    #[test]
    fn slideout_goes_right() {
        let mut b = but(ButtonKind::Regular);
        b.block_is_menu = true;
        let mut pup = popover_begin(0, Some(b), true, 20);
        let r = block_func_popover(&mut pup, PopoverPlacement::default(), 20);
        assert_eq!(r.direction, ui_dir::RIGHT);
        assert!(pup.block.unwrap().flag & block_flags::NUMSELECT != 0);
    }
    #[test]
    fn invoke_missing_and_poll() {
        assert_eq!(
            popover_panel_invoke("X", None, true, false, 20).0,
            OperatorStatus::Cancelled
        );
        let pt = PanelType {
            idname: "P".into(),
            ui_units_x: 0,
            offset_units_xy: [0.0, 0.0],
            has_poll: true,
            poll_ok: false,
            srna_owner: None,
        };
        assert_eq!(
            popover_panel_invoke("P", Some(pt), true, false, 20).0,
            OperatorStatus::CancelledPassThrough
        );
    }
    #[test]
    fn end_clears_keep_open_and_keymap_confirms() {
        let mut pup = popover_begin(0, None, false, 20);
        assert!(pup.block.as_ref().unwrap().flag & block_flags::KEEP_OPEN != 0);
        popover_end(&mut pup, Some("km".into()));
        assert_eq!(pup.block.as_ref().unwrap().flag & block_flags::KEEP_OPEN, 0);
        popover_keymap_fn(&mut pup);
        assert_eq!(pup.menuretval, RETURN_OK);
        block_free_func_popover(&mut pup);
        assert!(pup.keymap.is_none());
    }
}
