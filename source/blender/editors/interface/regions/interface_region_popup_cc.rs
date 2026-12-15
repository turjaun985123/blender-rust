//! Popup block region: positioning relative to the invoking button
//! (direction flipping, safety rects), window clipping, scrolling,
//! refresh/create/free lifecycle, persistent layout-panel states and
//! alert dialogs over stand-ins. Live region/block execution is recorded
//! as actions; geometry is computed for real.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_popup.cc";
pub const ORIGINAL_LINES: u32 = 1203;
pub const STATUS: &str = "written-partial: live temporary-region/block creation, modal handlers/timers, drawing";

pub const UI_UNIT_X: f32 = 20.0;
pub const UI_UNIT_Y: f32 = 20.0;
pub const UI_POPUP_MARGIN: i32 = 10;
pub const UI_POPUP_MENU_TOP: i32 = 10;
pub const UI_SCREEN_MARGIN: i32 = 2;
pub const UI_MENU_PADDING: f32 = 2.0;
pub const UI_MENU_SUBMENU_PADDING: f32 = 8.0;
pub const UI_MENU_SCROLL_MOUSE: f32 = 14.0;
pub const RETURN_OK: i32 = 1;
pub const RETURN_CANCEL: i32 = 2;
pub const NC_WINDOW: u32 = 2;
pub const NA_EDITED: u32 = 1;

pub mod block_flags {
    pub const NO_WIN_CLIP: u32 = 1 << 0;
    pub const CLIPBOTTOM: u32 = 1 << 1;
    pub const CLIPTOP: u32 = 1 << 2;
    pub const POPUP: u32 = 1 << 3;
    pub const LOOP: u32 = 1 << 4;
    pub const PIE_MENU: u32 = 1 << 5;
    pub const POPOVER: u32 = 1 << 6;
    pub const KEEP_OPEN: u32 = 1 << 7;
    pub const NUMSELECT: u32 = 1 << 8;
    pub const MOVEMOUSE_QUIT: u32 = 1 << 9;
    pub const NO_ACCELERATOR_KEYS: u32 = 1 << 10;
    pub const CONTAINS_SUBMENU_BUT: u32 = 1 << 11;
}
pub mod but_flags {
    pub const SCROLLED: u32 = 1 << 0;
    pub const ALIGN_TOP: u32 = 1 << 1;
    pub const ALIGN_LEFT: u32 = 1 << 2;
}
pub mod ui_dir {
    pub const UP: u32 = 1 << 0;
    pub const DOWN: u32 = 1 << 1;
    pub const LEFT: u32 = 1 << 2;
    pub const RIGHT: u32 = 1 << 3;
    pub const CENTER_X: u32 = 1 << 4;
    pub const CENTER_Y: u32 = 1 << 5;
    pub const ALL: u32 = UP | DOWN | LEFT | RIGHT;
}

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
    pub fn cent_x(&self) -> f32 {
        (self.xmin + self.xmax) * 0.5
    }
    pub fn cent_y(&self) -> f32 {
        (self.ymin + self.ymax) * 0.5
    }
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.xmin += dx;
        self.xmax += dx;
        self.ymin += dy;
        self.ymax += dy;
    }
    pub fn union(&mut self, other: &RectF) {
        self.xmin = self.xmin.min(other.xmin);
        self.xmax = self.xmax.max(other.xmax);
        self.ymin = self.ymin.min(other.ymin);
        self.ymax = self.ymax.max(other.ymax);
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn translate(&mut self, dx: i32, dy: i32) {
        self.xmin += dx;
        self.xmax += dx;
        self.ymin += dy;
        self.ymax += dy;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Regular,
    Pulldown,
    Color,
    Popover,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoundsType {
    #[default]
    None,
    PopupCenter,
    PieCenter,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub id: usize,
    pub kind: ButtonKind,
    pub rect: RectF,
    pub flag: u32,
    pub draw_as_popover: bool,
    pub pie_dir: i32,
}
impl Button {
    pub fn new(id: usize, rect: RectF) -> Self {
        Self {
            id,
            kind: ButtonKind::Regular,
            rect,
            flag: 0,
            draw_as_popover: false,
            pie_dir: -1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafetyRect {
    pub parent: RectF,
    pub safety: RectF,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub flag: u32,
    pub content_hints: u32,
    pub rect: RectF,
    pub safety: RectF,
    pub saferct: Vec<SafetyRect>,
    pub buttons: Vec<Button>,
    pub direction: u32,
    pub aspect: f32,
    pub bounds: f32,
    pub bounds_type: BoundsType,
    pub theme_popup: bool,
    pub endblock: bool,
    pub menuretval: i32,
    pub pie_center_spawned: [i32; 2],
    pub pie_center_init: [i32; 2],
    pub pie_initial_direction: bool,
}
impl Default for Block {
    fn default() -> Self {
        Self {
            flag: 0,
            content_hints: 0,
            rect: RectF::default(),
            safety: RectF::default(),
            saferct: Vec::new(),
            buttons: Vec::new(),
            direction: 0,
            aspect: 1.0,
            bounds: 0.0,
            bounds_type: BoundsType::None,
            theme_popup: false,
            endblock: false,
            menuretval: 0,
            pie_center_spawned: [0, 0],
            pie_center_init: [0, 0],
            pie_initial_direction: false,
        }
    }
}
impl Block {
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.rect.translate(dx, dy);
        for b in &mut self.buttons {
            b.rect.translate(dx, dy);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopupBlockHandle {
    pub refresh: bool,
    pub can_refresh: bool,
    pub popup: bool,
    pub prev_butrct: RectF,
    pub prev_block_rect: RectF,
    pub prev_dir1: u32,
    pub prev_dir2: u32,
    pub prev_bounds_offset: [i32; 2],
    pub max_size_x: f32,
    pub max_size_y: f32,
    pub direction: u32,
    pub scrolloffset: f32,
    pub scrollmin: f32,
    pub scrollmax: f32,
    pub has_scrolltimer: bool,
    pub has_keep_open_timer: bool,
    pub mmb_panning: bool,
    pub event_xy: [i32; 2],
    pub has_popup_op: bool,
    pub has_cancel_func: bool,
    pub has_arg_free: bool,
    pub retvalue: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PopupAction {
    UpdateRegionRect,
    TagRedraw,
    TagRefreshUi,
    DrawBlock(usize),
    RefreshBlock,
    RestoreContext,
    RemoveTempRegion,
    TagCursorRefresh,
    RemoveTimer(&'static str),
    CursorDefaultUngrab,
    BlockEnd { event_xy: [i32; 2] },
    CalcPieSegment,
    RecenterPieButtons,
    FreeArg,
    FreeDummyPanel,
    SetRetval(i32),
    ClosePopup,
    AlertOkCallback,
    AlertCancelCallback,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Region {
    pub winrct: RectI,
    pub blocks: Vec<Block>,
    pub redraw_tagged: bool,
    pub refresh_ui_tagged: bool,
    pub has_dummy_panel: bool,
}

/// `popup_translate`: move region + safety rects; prev block rect reset
/// so it re-initializes on next use.
pub fn popup_translate(
    region: &mut Region,
    handle: &mut PopupBlockHandle,
    mdiff: [i32; 2],
) -> Vec<PopupAction> {
    region.winrct.translate(mdiff[0], mdiff[1]);
    region.redraw_tagged = true;
    handle.prev_block_rect = RectF::default();
    for block in &mut region.blocks {
        for sr in &mut block.saferct {
            sr.parent.translate(mdiff[0] as f32, mdiff[1] as f32);
            sr.safety.translate(mdiff[0] as f32, mdiff[1] as f32);
        }
    }
    vec![PopupAction::UpdateRegionRect, PopupAction::TagRedraw]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionInputs {
    pub win_size: [i32; 2],
    pub pixelsize: f32,
    pub widget_unit: f32,
    pub ui_scale: f32,
    pub menu_close_leave: bool,
}
impl Default for PositionInputs {
    fn default() -> Self {
        Self {
            win_size: [1920, 1080],
            pixelsize: 1.0,
            widget_unit: 20.0,
            ui_scale: 1.0,
            menu_close_leave: false,
        }
    }
}

/// Union of button rects (empty block = 20x20), with submenu padding.
pub fn block_rect_from_buttons(block: &mut Block) {
    if block.rect.xmin != 0.0 || block.rect.xmax != 0.0 {
        return;
    }
    if block.buttons.is_empty() {
        block.rect = RectF::new(0.0, 20.0, 0.0, 20.0);
        return;
    }
    let submenu = block.content_hints & block_flags::CONTAINS_SUBMENU_BUT != 0;
    let mut rect = RectF::new(f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for bt in &mut block.buttons {
        if submenu {
            bt.rect.xmax += UI_MENU_SUBMENU_PADDING;
        }
        rect.union(&bt.rect);
    }
    block.rect = rect;
}

/// Trim a popup barely wider than its button down to the button width so
/// the rounded corner does not clip underneath it.
pub fn trim_to_button_width(block: &mut Block, butrct: &RectF, widget_unit: f32) {
    let delta = block.rect.size_x() - butrct.size_x();
    let max_radius = 0.5 * widget_unit;
    if delta >= 0.0 && delta < max_radius {
        let xmax = block.rect.xmax;
        for bt in &mut block.buttons {
            if bt.rect.xmax == xmax {
                bt.rect.xmax -= delta;
            }
        }
        block.rect.xmax -= delta;
    }
}

/// `popup_block_position`: direction flipping by available space (kept
/// stable across refreshes), offset with 1px overlap, color-picker
/// window-edge shift, safety rect and final direction. Button/block
/// rects are already in window space in this stand-in.
pub fn popup_block_position(
    handle: &mut PopupBlockHandle,
    but: &Button,
    block: &mut Block,
    inputs: PositionInputs,
) {
    let mut butrct = if !handle.refresh {
        let mut r = but.rect;
        if but.kind != ButtonKind::Pulldown {
            if but.flag & but_flags::ALIGN_TOP != 0 {
                r.ymax += inputs.pixelsize;
            }
            if but.flag & but_flags::ALIGN_LEFT != 0 {
                r.xmin -= inputs.pixelsize;
            }
        }
        handle.prev_butrct = r;
        r
    } else {
        handle.prev_butrct
    };
    let _ = &mut butrct;
    block_rect_from_buttons(block);
    trim_to_button_width(block, &butrct, inputs.widget_unit);

    let size_x = block.rect.size_x() + 0.2 * UI_UNIT_X;
    let size_y = block.rect.size_y() + 0.2 * UI_UNIT_Y;
    let center_x = if block.direction & ui_dir::CENTER_X != 0 { size_x / 2.0 } else { 0.0 };
    let center_y = if block.direction & ui_dir::CENTER_Y != 0 { size_y / 2.0 } else { 0.0 };
    let max_size = [size_x.max(handle.max_size_x), size_y.max(handle.max_size_y)];
    let win = inputs.win_size;

    let (mut dir1, mut dir2);
    if !handle.refresh {
        let mut left = butrct.xmin - max_size[0] + center_x > 0.0;
        let mut right = butrct.xmax + max_size[0] - center_x < win[0] as f32;
        let mut down = butrct.ymin - max_size[1] + center_y > 0.0;
        let mut top = butrct.ymax + max_size[1] - center_y < win[1] as f32;
        if !top && !down {
            if butrct.ymin - max_size[1] < win[1] as f32 - butrct.ymax - max_size[1] {
                top = true;
            } else {
                down = true;
            }
        }
        dir1 = block.direction & ui_dir::ALL;
        dir2 = 0;
        if dir1 & (ui_dir::UP | ui_dir::DOWN) != 0 {
            if dir1 & ui_dir::LEFT != 0 {
                dir2 = ui_dir::LEFT;
            } else if dir1 & ui_dir::RIGHT != 0 {
                dir2 = ui_dir::RIGHT;
            }
            dir1 &= ui_dir::UP | ui_dir::DOWN;
        }
        if dir2 == 0 && (dir1 == ui_dir::LEFT || dir1 == ui_dir::RIGHT) {
            dir2 = ui_dir::DOWN;
        }
        if dir2 == 0 && (dir1 == ui_dir::UP || dir1 == ui_dir::DOWN) {
            dir2 = ui_dir::LEFT;
        }
        if left || right {
            if dir1 == ui_dir::LEFT && !left {
                dir1 = ui_dir::RIGHT;
            }
            if dir1 == ui_dir::RIGHT && !right {
                dir1 = ui_dir::LEFT;
            }
            if dir2 == ui_dir::LEFT && !right {
                dir2 = ui_dir::RIGHT;
            }
            if dir2 == ui_dir::RIGHT && !left {
                dir2 = ui_dir::LEFT;
            }
        }
        let _ = (&mut left, &mut right);
        if down || top {
            if dir1 == ui_dir::UP && !top {
                dir1 = ui_dir::DOWN;
            }
            if dir1 == ui_dir::DOWN && !down {
                dir1 = ui_dir::UP;
            }
            if dir2 == ui_dir::DOWN && !down {
                dir2 = ui_dir::UP;
            }
        }
        handle.prev_dir1 = dir1;
        handle.prev_dir2 = dir2;
    } else {
        dir1 = handle.prev_dir1;
        dir2 = handle.prev_dir2;
    }

    let overlap = inputs.pixelsize.max(1.0);
    let (mut offset_x, mut offset_y) = (0.0f32, 0.0f32);
    if dir1 == ui_dir::LEFT {
        offset_x = butrct.xmin - block.rect.xmax + overlap;
        offset_y = if dir2 == ui_dir::UP {
            butrct.ymin - block.rect.ymin - center_y - UI_MENU_PADDING
        } else {
            butrct.ymax - block.rect.ymax + center_y + UI_MENU_PADDING
        };
    } else if dir1 == ui_dir::RIGHT {
        offset_x = butrct.xmax - block.rect.xmin - overlap;
        offset_y = if dir2 == ui_dir::UP {
            butrct.ymin - block.rect.ymin - center_y - UI_MENU_PADDING
        } else {
            butrct.ymax - block.rect.ymax + center_y + UI_MENU_PADDING
        };
    } else if dir1 == ui_dir::UP {
        offset_y = butrct.ymax - block.rect.ymin - overlap;
        if but.kind == ButtonKind::Color
            && block.rect.ymax + offset_y > win[1] as f32 - UI_POPUP_MENU_TOP as f32
        {
            offset_y = win[1] as f32 - block.rect.ymax - UI_POPUP_MENU_TOP as f32;
            block.direction = ui_dir::CENTER_Y;
            dir1 = ui_dir::CENTER_Y;
        }
        offset_x = if dir2 == ui_dir::RIGHT {
            butrct.xmax - block.rect.xmax + center_x
        } else {
            butrct.xmin - block.rect.xmin - center_x
        };
    } else if dir1 == ui_dir::DOWN {
        offset_y = butrct.ymin - block.rect.ymax + overlap;
        if but.kind == ButtonKind::Color
            && block.rect.ymin + offset_y < UI_SCREEN_MARGIN as f32
        {
            offset_y = -block.rect.ymin + UI_SCREEN_MARGIN as f32;
            block.direction = ui_dir::CENTER_Y;
            dir1 = ui_dir::CENTER_Y;
        }
        offset_x = if dir2 == ui_dir::RIGHT {
            butrct.xmax - block.rect.xmax + center_x
        } else {
            butrct.xmin - block.rect.xmin - center_x
        };
    }
    if block.direction & ui_dir::CENTER_X != 0 {
        offset_x += butrct.size_x() / if dir2 == ui_dir::LEFT { 2.0 } else { -2.0 };
    }
    block.translate(offset_x, offset_y);

    // Safety rect: generous on the side away from the parent button,
    // tight (3px) on the side the button is on.
    let (midx, midy) = (butrct.cent_x(), butrct.cent_y());
    let s1 = if inputs.menu_close_leave {
        40.0 * inputs.ui_scale
    } else {
        win[0] as f32
    };
    let s2 = 3.0 * inputs.ui_scale;
    block.safety.xmin = block.rect.xmin - if midx < block.rect.xmin { s2 } else { s1 };
    block.safety.xmax = block.rect.xmax + if midx > block.rect.xmax { s2 } else { s1 };
    block.safety.ymin = block.rect.ymin - if midy < block.rect.ymin { s2 } else { s1 };
    block.safety.ymax = block.rect.ymax + if midy > block.rect.ymax { s2 } else { s1 };
    if dir1 != 0 && dir1 & block.direction == 0 {
        if dir2 == ui_dir::RIGHT {
            block.safety.xmax = block.rect.xmax + s2;
        }
        if dir2 == ui_dir::LEFT {
            block.safety.xmin = block.rect.xmin - s2;
        }
    }
    let fully_aligned = block.rect.size_x() <= butrct.size_x() + 1.0;
    if fully_aligned {
        dir2 &= !(ui_dir::LEFT | ui_dir::RIGHT);
    } else if block.rect.xmin < 0.0 || block.rect.xmax > win[0] as f32 {
        dir2 |= ui_dir::LEFT | ui_dir::RIGHT;
    }
    let no_2nd_dir = but.kind == ButtonKind::Popover
        || but.draw_as_popover
        || dir1 & (ui_dir::RIGHT | ui_dir::LEFT) != 0;
    block.direction = if no_2nd_dir { dir1 } else { dir1 | dir2 };
    block.saferct.insert(
        0,
        SafetyRect { parent: butrct, safety: block.safety },
    );
}

/// Refresh temporary region blocks that support it, in their own context.
pub fn block_region_refresh(region: &mut Region, can_refresh: &[bool]) -> Vec<PopupAction> {
    let mut actions = Vec::new();
    if region.refresh_ui_tagged {
        region.refresh_ui_tagged = false;
        for (i, _) in region.blocks.iter().enumerate() {
            if can_refresh.get(i).copied().unwrap_or(false) {
                actions.push(PopupAction::RefreshBlock);
            }
        }
    }
    actions.push(PopupAction::RestoreContext);
    actions
}

pub fn block_region_draw(region: &Region) -> Vec<PopupAction> {
    (0..region.blocks.len()).map(PopupAction::DrawBlock).collect()
}

/// Centered popups refresh on window resize.
pub fn block_region_popup_window_listener(
    region: &mut Region,
    category: u32,
    action: u32,
) -> Vec<PopupAction> {
    if category == NC_WINDOW && action == NA_EDITED {
        region.refresh_ui_tagged = true;
        return vec![PopupAction::TagRefreshUi];
    }
    Vec::new()
}

/// `popup_block_clip`: shift inside window margins, clamp vertically,
/// buttons follow the horizontal shift.
pub fn popup_block_clip(block: &mut Block, win_size: [i32; 2]) {
    if block.flag & block_flags::NO_WIN_CLIP != 0 {
        return;
    }
    let margin = UI_SCREEN_MARGIN as f32;
    let xmin_orig = block.rect.xmin;
    if block.rect.xmax > win_size[0] as f32 - margin {
        let xofs = win_size[0] as f32 - margin - block.rect.xmax;
        block.rect.xmin += xofs;
        block.rect.xmax += xofs;
    }
    if block.rect.xmin < margin {
        let xofs = margin - block.rect.xmin;
        block.rect.xmin += xofs;
        block.rect.xmax += xofs;
    }
    block.rect.ymin = block.rect.ymin.max(margin);
    block.rect.ymax = block.rect.ymax.min(win_size[1] as f32 - UI_POPUP_MENU_TOP as f32);
    let xofs = block.rect.xmin - xmin_orig;
    for bt in &mut block.buttons {
        bt.rect.xmin += xofs;
        bt.rect.xmax += xofs;
    }
}

/// `popup_block_scrolltest`: clip flags from scroll offset vs limits and
/// SCROLLED tags for buttons outside (or under the scroll arrows).
pub fn popup_block_scrolltest(block: &mut Block, handle: &PopupBlockHandle) {
    block.flag &= !(block_flags::CLIPBOTTOM | block_flags::CLIPTOP);
    for bt in &mut block.buttons {
        bt.flag &= !but_flags::SCROLLED;
    }
    if block.buttons.len() < 2 {
        return;
    }
    if handle.scrolloffset != handle.scrollmin {
        block.flag |= block_flags::CLIPTOP;
    }
    if handle.scrolloffset != handle.scrollmax {
        block.flag |= block_flags::CLIPBOTTOM;
    }
    let aspect = if block.aspect == 0.0 { 1.0 } else { block.aspect };
    for bt in &mut block.buttons {
        if bt.rect.ymax < block.rect.ymin || bt.rect.ymin > block.rect.ymax {
            bt.flag |= but_flags::SCROLLED;
        }
        if block.flag & block_flags::CLIPBOTTOM != 0
            && bt.rect.ymax < block.rect.ymin + UI_MENU_SCROLL_MOUSE / aspect
        {
            bt.flag |= but_flags::SCROLLED;
        }
        if block.flag & block_flags::CLIPTOP != 0
            && bt.rect.ymin > block.rect.ymax - UI_MENU_SCROLL_MOUSE / aspect
        {
            bt.flag |= but_flags::SCROLLED;
        }
    }
}

/// `popup_block_remove` plan: remove temp region, restore context, cursor
/// refresh when no menus remain, drop timers, ungrab MMB panning.
pub fn popup_block_remove(
    handle: &PopupBlockHandle,
    screen_regions_empty_after: bool,
) -> Vec<PopupAction> {
    let mut actions = vec![PopupAction::RemoveTempRegion, PopupAction::RestoreContext];
    if screen_regions_empty_after {
        actions.push(PopupAction::TagCursorRefresh);
    }
    if handle.has_scrolltimer {
        actions.push(PopupAction::RemoveTimer("scroll"));
    }
    if handle.has_keep_open_timer {
        actions.push(PopupAction::RemoveTimer("keep_open"));
    }
    if handle.mmb_panning {
        actions.push(PopupAction::CursorDefaultUngrab);
    }
    actions
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutPanelSpan {
    pub start_y: f32,
    pub end_y: f32,
}
pub fn layout_panel_popup_scroll_apply(spans: &mut [LayoutPanelSpan], dy: f32) {
    if dy == 0.0 {
        return;
    }
    for s in spans {
        s.start_y += dy;
        s.end_y += dy;
    }
}

/// Persistent open/close state of layout panels in popups, keyed by
/// panel/operator idname (popup regions are temporary, so state would
/// otherwise be lost on close).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopupLayoutPanelStates {
    pub idname: String,
    pub states: Vec<(String, bool)>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopupPanelStateStore {
    pub entries: Vec<PopupLayoutPanelStates>,
}
impl PopupPanelStateStore {
    pub fn states_for(&mut self, idname: &str) -> &mut Vec<(String, bool)> {
        if !self.entries.iter().any(|e| e.idname == idname) {
            self.entries.push(PopupLayoutPanelStates {
                idname: idname.to_string(),
                states: Vec::new(),
            });
        }
        &mut self
            .entries
            .iter_mut()
            .find(|e| e.idname == idname)
            .unwrap()
            .states
    }
    pub fn set_open(&mut self, idname: &str, panel: &str, open: bool) {
        let states = self.states_for(idname);
        if let Some(s) = states.iter_mut().find(|(n, _)| n == panel) {
            s.1 = open;
        } else {
            states.push((panel.to_string(), open));
        }
    }
    pub fn is_open(&mut self, idname: &str, panel: &str, default: bool) -> bool {
        self.states_for(idname)
            .iter()
            .find(|(n, _)| n == panel)
            .map_or(default, |(_, open)| *open)
    }
}
pub fn popup_persistent_layout_panel_states<'a>(
    store: &'a mut PopupPanelStateStore,
    idname: &str,
) -> &'a mut Vec<(String, bool)> {
    store.states_for(idname)
}

/// Dummy no-header panel hosting layout panels for a popup block.
pub fn popup_dummy_panel_set(region: &mut Region, store: &mut PopupPanelStateStore, idname: &str) {
    region.has_dummy_panel = true;
    let _ = store.states_for(idname);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefreshInputs {
    pub win_size: [i32; 2],
    pub widget_unit: f32,
    pub pie_initial_timeout: i32,
    pub pie_animation_timeout: i32,
    pub parent_no_accelerator_keys: bool,
}
impl Default for RefreshInputs {
    fn default() -> Self {
        Self {
            win_size: [1920, 1080],
            widget_unit: 20.0,
            pie_initial_timeout: 0,
            pie_animation_timeout: 0,
            parent_no_accelerator_keys: false,
        }
    }
}

/// Scroll limits from button extents vs block rect; offset clamped.
pub fn popup_scroll_limits(block: &Block, handle: &mut PopupBlockHandle) {
    let mut ymin = f32::MAX;
    let mut ymax = f32::MIN;
    for bt in &block.buttons {
        ymin = ymin.min(bt.rect.ymin);
        ymax = ymax.max(bt.rect.ymax);
    }
    if block.buttons.is_empty() {
        ymin = block.rect.ymin;
        ymax = block.rect.ymax;
    }
    let aspect = if block.aspect == 0.0 { 1.0 } else { block.aspect };
    let bounds = block.bounds / aspect;
    handle.scrollmin = (block.rect.ymax - (ymax + bounds)).min(0.0).round();
    handle.scrollmax = (block.rect.ymin - (ymin - bounds)).max(0.0).round();
    handle.scrolloffset = handle.scrolloffset.clamp(handle.scrollmin, handle.scrollmax);
}

/// Pie blocks are translated back inside the window when they fit;
/// returns the applied offset.
pub fn pie_window_offset(block: &Block, win_size: [i32; 2]) -> [i32; 2] {
    let margin = UI_SCREEN_MARGIN as f32;
    let mut x_offset = 0;
    if block.rect.size_x() < win_size[0] as f32 - 2.0 * margin {
        if block.rect.xmin < margin {
            x_offset += (margin - block.rect.xmin) as i32;
        }
        if block.rect.xmax > win_size[0] as f32 - margin {
            x_offset += (win_size[0] as f32 - margin - block.rect.xmax) as i32;
        }
    }
    let mut y_offset = 0;
    if block.rect.size_y() < win_size[1] as f32 - 2.0 * margin {
        if block.rect.ymin < margin {
            y_offset += (margin - block.rect.ymin) as i32;
        }
        if block.rect.ymax > win_size[1] as f32 - margin {
            y_offset += (win_size[1] as f32 - margin - block.rect.ymax) as i32;
        }
    }
    [x_offset, y_offset]
}

/// `popup_block_refresh` (non-button/pie core): flags, block_end with the
/// stored event position, popover-arrow offset, clip, keep-height on
/// refresh, region rect from block rect + margins, scroll application.
pub fn popup_block_refresh(
    region: &mut Region,
    handle: &mut PopupBlockHandle,
    block: &mut Block,
    has_button: bool,
    inputs: RefreshInputs,
) -> Vec<PopupAction> {
    handle.refresh = !region.blocks.is_empty();
    let mut actions = Vec::new();
    if inputs.parent_no_accelerator_keys {
        block.flag |= block_flags::NO_ACCELERATOR_KEYS;
    }
    if !has_button {
        block.flag |= block_flags::POPUP;
    }
    block.flag |= block_flags::LOOP;
    block.theme_popup = true;
    if !block.endblock {
        actions.push(PopupAction::BlockEnd { event_xy: handle.event_xy });
        block.endblock = true;
    }
    if block.flag & block_flags::PIE_MENU != 0 {
        block.pie_center_init = block.pie_center_spawned;
        let [x_offset, y_offset] = pie_window_offset(block, inputs.win_size);
        if x_offset != 0 || y_offset != 0 {
            block.pie_center_spawned[0] += x_offset;
            block.pie_center_spawned[1] += y_offset;
            block.translate(x_offset as f32, y_offset as f32);
            if inputs.pie_initial_timeout > 0 {
                block.pie_initial_direction = true;
            }
        }
        region.winrct = RectI {
            xmin: 0,
            xmax: inputs.win_size[0],
            ymin: 0,
            ymax: inputs.win_size[1],
        };
        actions.push(PopupAction::CalcPieSegment);
        if inputs.pie_animation_timeout > 0 {
            let center = block.pie_center_spawned;
            for bt in &mut block.buttons {
                if bt.pie_dir >= 0 {
                    let (w, h) = (bt.rect.size_x(), bt.rect.size_y());
                    bt.rect = RectF::new(
                        center[0] as f32 - w / 2.0,
                        center[0] as f32 + w / 2.0,
                        center[1] as f32 - h / 2.0,
                        center[1] as f32 + h / 2.0,
                    );
                }
            }
            actions.push(PopupAction::RecenterPieButtons);
        }
        return actions;
    }
    if block.flag & block_flags::POPOVER != 0
        && (block.direction == ui_dir::UP || block.direction == ui_dir::DOWN)
    {
        let aspect = if block.aspect == 0.0 { 1.0 } else { block.aspect };
        let unit_size = inputs.widget_unit / aspect;
        let unit_half = unit_size * if block.direction == ui_dir::DOWN { 0.5 } else { -0.5 };
        block.translate(0.0, -unit_half);
    }
    popup_block_clip(block, inputs.win_size);
    if handle.refresh && handle.prev_block_rect.ymax - block.rect.ymax > 1.0 {
        if block.bounds_type != BoundsType::PopupCenter {
            let offset = handle.prev_block_rect.ymax - block.rect.ymax;
            block.translate(0.0, offset);
            block.rect.ymin = handle.prev_block_rect.ymin;
        }
    }
    handle.prev_block_rect = block.rect;
    region.winrct = RectI {
        xmin: block.rect.xmin as i32 - UI_POPUP_MARGIN,
        xmax: block.rect.xmax as i32 + UI_POPUP_MARGIN,
        ymin: block.rect.ymin as i32 - UI_POPUP_MARGIN,
        ymax: block.rect.ymax as i32 + UI_POPUP_MENU_TOP,
    };
    let (dx, dy) = (-region.winrct.xmin as f32, -region.winrct.ymin as f32);
    block.translate(dx, dy);
    popup_scroll_limits(block, handle);
    if handle.scrolloffset != 0.0 {
        for bt in &mut block.buttons {
            bt.rect.ymin += handle.scrolloffset;
            bt.rect.ymax += handle.scrolloffset;
        }
    }
    popup_block_scrolltest(block, handle);
    actions
}

/// `popup_block_create`: handle + first refresh; centered popups get the
/// window-resize listener.
pub fn popup_block_create(
    region: &mut Region,
    block: &mut Block,
    has_button: bool,
    can_refresh: bool,
    event_xy: [i32; 2],
    inputs: RefreshInputs,
) -> (PopupBlockHandle, Vec<PopupAction>) {
    let mut handle = PopupBlockHandle {
        can_refresh,
        event_xy,
        ..Default::default()
    };
    let actions = popup_block_refresh(region, &mut handle, block, has_button, inputs);
    (handle, actions)
}

/// `popup_block_free`: keep-open popovers of nested blocks are closed,
/// arg/dummy panel freed, region removed.
pub fn popup_block_free(
    handle: &PopupBlockHandle,
    nested_keep_open_popovers: usize,
) -> Vec<PopupAction> {
    let mut actions = Vec::new();
    for _ in 0..nested_keep_open_popovers {
        actions.push(PopupAction::ClosePopup);
    }
    if handle.has_arg_free {
        actions.push(PopupAction::FreeArg);
    }
    actions.push(PopupAction::FreeDummyPanel);
    actions.extend(popup_block_remove(handle, true));
    actions
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertIcon {
    #[default]
    None,
    Info,
    Warning,
    Error,
    Question,
}
#[derive(Clone, Debug, PartialEq)]
pub struct AlertData {
    pub icon: AlertIcon,
    pub title: String,
    pub message: String,
    pub confirm_text: String,
    pub has_ok_callback: bool,
    pub has_cancel_callback: bool,
    pub move_mouse_quit: bool,
    pub dialog_width: i32,
    pub icon_size: i32,
}
impl AlertData {
    pub fn new(title: &str, message: &str, icon: AlertIcon) -> Self {
        Self {
            icon,
            title: title.into(),
            message: message.into(),
            confirm_text: "OK".into(),
            has_ok_callback: false,
            has_cancel_callback: false,
            move_mouse_quit: false,
            dialog_width: 300,
            icon_size: 32,
        }
    }
    pub fn total_width(&self) -> i32 {
        self.dialog_width + if self.icon == AlertIcon::None { 0 } else { self.icon_size }
    }
}

pub fn alert_ok_cb(block: &mut Block) -> Vec<PopupAction> {
    block.menuretval = RETURN_OK;
    vec![
        PopupAction::SetRetval(RETURN_OK),
        PopupAction::AlertOkCallback,
        PopupAction::ClosePopup,
    ]
}
pub fn alert_ok(data: &AlertData) -> Vec<PopupAction> {
    if data.has_ok_callback {
        vec![PopupAction::AlertOkCallback]
    } else {
        Vec::new()
    }
}
pub fn alert_cancel(data: &AlertData) -> Vec<PopupAction> {
    if data.has_cancel_callback {
        vec![PopupAction::AlertCancelCallback]
    } else {
        Vec::new()
    }
}

/// `alert_create`: popup-themed, non-looping, KEEP_OPEN|NUMSELECT block
/// with a dummy panel keyed by title; optional move-mouse-quit.
pub fn alert_create(data: &AlertData) -> Block {
    let mut block = Block::default();
    block.theme_popup = true;
    block.flag &= !block_flags::LOOP;
    block.flag |= block_flags::KEEP_OPEN | block_flags::NUMSELECT;
    if data.move_mouse_quit {
        block.flag |= block_flags::MOVEMOUSE_QUIT;
    }
    block.rect = RectF::new(0.0, data.total_width() as f32, 0.0, 100.0);
    block
}

/// `alert`: create data and open via popup_block_ex (ok/cancel callbacks).
pub fn alert(title: &str, message: &str, icon: AlertIcon) -> (AlertData, Block) {
    let data = AlertData::new(title, message, icon);
    let block = alert_create(&data);
    (data, block)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn position_down_and_flip_up() {
        let but = Button::new(1, RectF::new(100.0, 200.0, 500.0, 520.0));
        let mut block = Block {
            direction: ui_dir::DOWN,
            rect: RectF::new(0.0, 100.0, 0.0, 80.0),
            ..Default::default()
        };
        let mut handle = PopupBlockHandle::default();
        popup_block_position(&mut handle, &but, &mut block, PositionInputs::default());
        // Below button: ymax just under button ymin (+1 overlap).
        assert!((block.rect.ymax - 501.0).abs() < 0.01);
        assert_eq!(block.direction & ui_dir::DOWN, ui_dir::DOWN);
        // Button near bottom: flips up.
        let but2 = Button::new(1, RectF::new(100.0, 200.0, 30.0, 50.0));
        let mut block2 = Block {
            direction: ui_dir::DOWN,
            rect: RectF::new(0.0, 100.0, 0.0, 80.0),
            ..Default::default()
        };
        let mut handle2 = PopupBlockHandle::default();
        popup_block_position(&mut handle2, &but2, &mut block2, PositionInputs::default());
        assert_eq!(block2.direction & ui_dir::UP, ui_dir::UP);
        assert!(block2.rect.ymin >= 49.0);
    }
    #[test]
    fn clip_and_scrolltest() {
        let mut block = Block {
            rect: RectF::new(1900.0, 2000.0, -5.0, 2000.0),
            buttons: vec![
                Button::new(1, RectF::new(1900.0, 2000.0, 0.0, 20.0)),
                Button::new(2, RectF::new(1900.0, 2000.0, 30.0, 50.0)),
            ],
            ..Default::default()
        };
        popup_block_clip(&mut block, [1920, 1080]);
        assert_eq!(block.rect.xmax, 1918.0);
        assert_eq!(block.rect.ymin, 2.0);
        assert_eq!(block.buttons[0].rect.xmax, 1918.0);
        let handle = PopupBlockHandle {
            scrolloffset: 0.0,
            scrollmin: -10.0,
            scrollmax: 10.0,
            ..Default::default()
        };
        popup_block_scrolltest(&mut block, &handle);
        assert!(block.flag & block_flags::CLIPTOP != 0);
        assert!(block.flag & block_flags::CLIPBOTTOM != 0);
    }
    #[test]
    fn refresh_region_rect_and_scroll_clamp() {
        let mut region = Region::default();
        let mut block = Block {
            rect: RectF::new(100.0, 300.0, 100.0, 200.0),
            buttons: vec![Button::new(1, RectF::new(100.0, 300.0, 50.0, 200.0))],
            ..Default::default()
        };
        let mut handle = PopupBlockHandle { scrolloffset: 999.0, ..Default::default() };
        popup_block_refresh(&mut region, &mut handle, &mut block, false, RefreshInputs::default());
        assert_eq!(region.winrct.xmin, 90);
        assert_eq!(region.winrct.ymax, 210);
        assert!(handle.scrolloffset <= handle.scrollmax);
        assert!(block.flag & block_flags::POPUP != 0);
    }
    #[test]
    fn panel_states_persist() {
        let mut store = PopupPanelStateStore::default();
        store.set_open("OP_x", "Advanced", true);
        assert!(store.is_open("OP_x", "Advanced", false));
        assert!(!store.is_open("OP_y", "Advanced", false));
    }
    #[test]
    fn alert_block_flags() {
        let (data, block) = alert("Delete?", "Sure?", AlertIcon::Warning);
        assert_eq!(data.total_width(), 332);
        assert!(block.flag & block_flags::KEEP_OPEN != 0);
        assert_eq!(block.flag & block_flags::LOOP, 0);
    }
    #[test]
    fn translate_moves_safety() {
        let mut region = Region {
            winrct: RectI { xmin: 0, xmax: 10, ymin: 0, ymax: 10 },
            blocks: vec![Block {
                saferct: vec![SafetyRect {
                    parent: RectF::new(0.0, 1.0, 0.0, 1.0),
                    safety: RectF::new(0.0, 2.0, 0.0, 2.0),
                }],
                ..Default::default()
            }],
            ..Default::default()
        };
        let mut handle = PopupBlockHandle {
            prev_block_rect: RectF::new(0.0, 5.0, 0.0, 5.0),
            ..Default::default()
        };
        popup_translate(&mut region, &mut handle, [3, -2]);
        assert_eq!(region.winrct.xmin, 3);
        assert_eq!(region.blocks[0].saferct[0].safety.xmax, 5.0);
        assert_eq!(handle.prev_block_rect, RectF::default());
    }
}
