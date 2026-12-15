//! UI interface core (C API side): constants and direction/emboss/
//! button-type/flag enums, button and block models with hit testing
//! and state, layout cursor math, popup menus / popovers / pie
//! menus, panels and categories, tooltips, search items, UI lists,
//! styles/fonts, button sections, and block bounds calculation.
//! Geometry/state logic is real over stand-in records; GPU drawing,
//! RNA binding and operator execution are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_interface_c.hh";
pub const ORIGINAL_LINES: u32 = 3428;
pub const STATUS: &str = "written-partial: GPU drawing, RNA binding and operator execution recorded as actions";

pub const UI_SEP_CHAR: char = '|';
pub const UI_VALUE_INDETERMINATE_CHAR: &str = "\u{2014}";
pub const UI_MENU_ARROW_SEP: &str = "\u{25b8}";
pub const UI_SCREEN_MARGIN: i32 = 10;
pub const UI_DEFAULT_TEXT_POINTS: f32 = 11.0;
pub const UI_DEFAULT_TITLE_POINTS: f32 = 11.0;
pub const UI_DEFAULT_TOOLTIP_POINTS: f32 = 11.0;
pub const UI_PANEL_WIDTH: i32 = 340;
pub const UI_COMPACT_PANEL_WIDTH: i32 = 160;
pub const UI_SIDEBAR_PANEL_WIDTH: i32 = 280;
pub const UI_NAVIGATION_REGION_WIDTH: i32 = UI_COMPACT_PANEL_WIDTH;
pub const UI_NARROW_NAVIGATION_REGION_WIDTH: i32 = 100;
pub const UI_PANEL_CATEGORY_MIN_SNAP_WIDTH: f32 = 90.0;
pub fn ui_region_overlap_margin(widget_unit: i32) -> i32 { widget_unit / 3 }
pub fn ui_toolbar_column(icon_toolbar_height: f32) -> f32 {
    1.25 * icon_toolbar_height
}
pub fn ui_toolbar_margin(icon_toolbar_height: f32) -> f32 {
    0.5 * icon_toolbar_height
}
pub fn ui_toolbar_width(icon_toolbar_height: f32) -> f32 {
    ui_toolbar_margin(icon_toolbar_height)
        + ui_toolbar_column(icon_toolbar_height)
}
pub fn ui_panel_margin_x(widget_unit: f32) -> f32 { widget_unit * 0.4 }
pub fn ui_panel_margin_y(widget_unit: f32) -> f32 { widget_unit * 0.1 }
pub fn ui_panel_category_min_width(compact_tabs: bool) -> f32 {
    if compact_tabs { 32.0 } else { 26.0 }
}
pub fn ui_panel_search_block_margin_height(ui_unit_y: f32) -> f32 {
    1.25 * ui_unit_y
}
pub fn ui_button_section_merge_distance(ui_unit_x: f32) -> f32 {
    ui_unit_x * 3.0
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum EmbossType {
    Emboss = 0, None = 1, Pulldown = 2, PieMenu = 3,
    NoneOrStatus = 4, Undefined = 255,
}

pub mod block_flag {
    pub const LOOP: u32 = 1 << 0;
    pub const MOVEMOUSE_QUIT: u32 = 1 << 1;
    pub const PUPMENU: u32 = 1 << 2;
    pub const NUMSELECT: u32 = 1 << 3;
    pub const POPUP: u32 = 1 << 4;
    pub const POPUP_MEMORY: u32 = 1 << 5;
    pub const NO_WIN_CLIP: u32 = 1 << 6;
    pub const KEEP_OPEN: u32 = 1 << 7;
    pub const POPOVER: u32 = 1 << 8;
    pub const SEARCH_MENU: u32 = 1 << 9;
    pub const NO_FLIP: u32 = 1 << 10;
    pub const CLIPBOTTOM: u32 = 1 << 11;
    pub const CLIPTOP: u32 = 1 << 12;
}

pub mod return_flag {
    pub const CANCEL: u32 = 1 << 0;
    pub const OK: u32 = 1 << 1;
    pub const OUT: u32 = 1 << 2;
    pub const OUT_PARENT: u32 = 1 << 3;
    pub const UPDATE: u32 = 1 << 4;
    pub const POPUP_OK: u32 = 1 << 5;
}

pub mod but_flag {
    pub const ICON_SUBMENU: i64 = 1 << 8;
    pub const ICON_PREVIEW: i64 = 1 << 9;
    pub const NODE_LINK: i64 = 1 << 10;
    pub const NODE_ACTIVE: i64 = 1 << 11;
    pub const DRAG_LOCK: i64 = 1 << 12;
    pub const DRAG_LOCK_X: i64 = DRAG_LOCK | (1 << 13);
    pub const DISABLED: i64 = 1 << 14;
    pub const ANIMATED: i64 = 1 << 15;
    pub const ANIMATED_KEY: i64 = 1 << 16;
    pub const DRIVEN: i64 = 1 << 17;
    pub const REDALERT: i64 = 1 << 18;
    pub const INACTIVE: i64 = 1 << 19;
    pub const LAST_ACTIVE: i64 = 1 << 20;
    pub const UNDO: i64 = 1 << 21;
    pub const NO_UTF8: i64 = 1 << 22;
    pub const ACTIVE_DEFAULT: i64 = 1 << 23;
    pub const LIST_ITEM: i64 = 1 << 24;
    pub const DRAG_MULTI: i64 = 1 << 25;
    pub const ACTIVATE_ON_INIT: i64 = 1 << 26;
    pub const HAS_SEP_CHAR: i64 = 1 << 27;
    pub const UPDATE_DELAY: i64 = 1 << 28;
    pub const TEXTEDIT_UPDATE: i64 = 1 << 29;
    pub const VALUE_CLEAR: i64 = 1 << 30;
    pub const OVERRIDDEN: i64 = 1 << 31;
    pub const DYNAMIC_OVERRIDDEN: i64 = 1 << 32;
    pub const ACTIVATE_ON_INIT_NO_SELECT: i64 = 1 << 33;
    pub const FORCE_SEMI_MODAL_ACTIVE: i64 = 1 << 34;
    pub const TEXTEDIT_AUTOCOMPLETE_KEEP_ACTIVE: i64 = 1 << 35;
}

pub mod but_drawflag {
    pub const TEXT_LEFT: u32 = 1 << 1;
    pub const ICON_LEFT: u32 = 1 << 2;
    pub const TEXT_RIGHT: u32 = 1 << 3;
    pub const NO_TOOLTIP: u32 = 1 << 4;
    pub const HAS_QUICK_TOOLTIP: u32 = 1 << 5;
    pub const NO_TEXT_PADDING: u32 = 1 << 6;
    pub const NO_PREVIEW_PADDING: u32 = 1 << 7;
    pub const ALIGN_TOP: u32 = 1 << 14;
    pub const ALIGN_LEFT: u32 = 1 << 15;
    pub const ALIGN_RIGHT: u32 = 1 << 16;
    pub const ALIGN_DOWN: u32 = 1 << 17;
    pub const ALIGN: u32 = ALIGN_TOP | ALIGN_LEFT | ALIGN_RIGHT | ALIGN_DOWN;
    pub const ALIGN_STITCH_TOP: u32 = 1 << 18;
    pub const ALIGN_STITCH_LEFT: u32 = 1 << 19;
    pub const ALIGN_ALL: u32 = ALIGN | ALIGN_STITCH_TOP | ALIGN_STITCH_LEFT;
    pub const BOX_ITEM: u32 = 1 << 20;
    pub const HOVER_LEFT: u32 = 1 << 21;
    pub const HOVER_RIGHT: u32 = 1 << 22;
    pub const ICON_REVERSE: u32 = 1 << 23;
    pub const ANIMATED_CHANGED: u32 = 1 << 24;
    pub const CHECKBOX_INVERT: u32 = 1 << 25;
    pub const INDETERMINATE: u32 = 1 << 26;
    pub const ICON_INVERT: u32 = 1 << 27;
}

pub mod but_dragflag {
    pub const DRAG_FULL_BUT: u32 = 1 << 0;
    pub const DRAGPOIN_FREE: u32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ButPointerType {
    None = 0, Char = 1, Short = 2, Int = 3, Float = 4, Bit = 1 << 7,
}
pub fn but_pointer_bit_max_index(pointer_type: u8) -> Option<u8> {
    if pointer_type & (ButPointerType::Bit as u8) != 0 {
        Some(pointer_type & 0x7f)
    } else { None }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ButtonType {
    But = 1, Row, Text, TextBox, Menu, ButMenu, Num, NumSlider,
    Toggle, ToggleN, IconToggle, IconToggleN, ButToggle, Checkbox,
    CheckboxN, Color, Tab, Popover, Scroll, Block, Label, KeyEvent,
    HsvCube, Pulldown, Roundbox, ColorBand, Unitvec, Curve,
    CurveProfile, ListBox, ListRow, HsvCircle, TrackPreview,
    SearchMenu, Extra, PreviewTile, HotkeyEvent, Image, Histogram,
    Waveform, Vectorscope, Progress, NodeSocket, Sepr, SeprLine,
    SeprSpacer, Grip, Decorator, ViewItem,
}
impl ButtonType {
    pub fn is_toggle(self) -> bool {
        matches!(self, Self::Toggle | Self::ToggleN | Self::IconToggle
            | Self::IconToggleN | Self::ButToggle | Self::Checkbox
            | Self::CheckboxN)
    }
    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Num | Self::NumSlider | Self::Unitvec)
    }
    pub fn is_text(self) -> bool {
        matches!(self, Self::Text | Self::TextBox | Self::SearchMenu)
    }
    pub fn is_separator(self) -> bool {
        matches!(self, Self::Sepr | Self::SeprLine | Self::SeprSpacer)
    }
    pub fn is_decorator(self) -> bool { self == Self::Decorator }
    pub fn pointer_type(self) -> ButPointerType {
        match self {
            Self::Num | Self::NumSlider | Self::Color | Self::Unitvec
            | Self::HsvCube | Self::HsvCircle | Self::Progress =>
                ButPointerType::Float,
            Self::Toggle | Self::Checkbox | Self::Tab | Self::Menu
            | Self::ButMenu | Self::Pulldown | Self::ListRow =>
                ButPointerType::Int,
            _ => ButPointerType::None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonTypeWithPointerType {
    pub but_type: ButtonType,
    pub pointer_type: ButPointerType,
}
impl ButtonTypeWithPointerType {
    pub fn from_type(but_type: ButtonType) -> Self {
        Self { but_type, pointer_type: but_type.pointer_type() }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ButGradientType {
    None = -1, Sv = 0, Hv = 1, Hs = 2, H = 3, S = 4, V = 5,
    VAlt = 9, LAlt = 10,
}
pub mod scroll_flag {
    pub const PRESSED: u32 = 1 << 0;
    pub const ARROWS: u32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rctf {
    pub fn new(xmin: f32, xmax: f32, ymin: f32, ymax: f32) -> Self {
        Self { xmin, xmax, ymin, ymax }
    }
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn center(&self) -> (f32, f32) {
        ((self.xmin + self.xmax) / 2.0, (self.ymin + self.ymax) / 2.0)
    }
    pub fn union(&self, other: &Rctf) -> Rctf {
        Rctf { xmin: self.xmin.min(other.xmin), xmax: self.xmax.max(other.xmax),
            ymin: self.ymin.min(other.ymin), ymax: self.ymax.max(other.ymax) }
    }
    pub fn clamp_inside(&self, outer: &Rctf) -> Rctf {
        let mut rect = *self;
        if rect.xmin < outer.xmin {
            rect.xmax += outer.xmin - rect.xmin;
            rect.xmin = outer.xmin;
        }
        if rect.xmax > outer.xmax {
            rect.xmin -= rect.xmax - outer.xmax;
            rect.xmax = outer.xmax;
        }
        if rect.ymin < outer.ymin {
            rect.ymax += outer.ymin - rect.ymin;
            rect.ymin = outer.ymin;
        }
        if rect.ymax > outer.ymax {
            rect.ymin -= rect.ymax - outer.ymax;
            rect.ymax = outer.ymax;
        }
        rect
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UiAction {
    DrawButton { id: u64 },
    DrawBlock { name: String },
    InvokeOperator { idname: String },
    OpenPopup { name: String },
    ClosePopup,
    OpenPopover { idname: String },
    OpenPieMenu { idname: String },
    TooltipShow { text: String },
    TooltipFree,
    SearchSelect { identifier: String },
    PanelDraw { idname: String },
    MenuDraw { idname: String },
    DragStart { button: u64 },
    TextEditBegin { button: u64 },
    ValueChanged { button: u64 },
}

#[derive(Clone, Debug)]
pub struct Button {
    pub id: u64,
    pub but_type: ButtonType,
    pub rect: Rctf,
    pub text: String,
    pub icon: i32,
    pub flag: i64,
    pub drawflag: u32,
    pub emboss: EmbossType,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub soft_min: f64,
    pub soft_max: f64,
    pub step: f64,
    pub precision: i32,
    pub tooltip: String,
    pub operator_idname: Option<String>,
    pub is_active: bool,
    pub is_hovered: bool,
    pub extra_icons: Vec<ButtonExtraOpIcon>,
}
#[derive(Clone, Debug)]
pub struct ButtonExtraOpIcon {
    pub icon: i32,
    pub operator_idname: String,
    pub tooltip: String,
}
impl Button {
    pub fn new(id: u64, but_type: ButtonType, rect: Rctf, text: &str) -> Self {
        Self { id, but_type, rect, text: text.into(), icon: 0, flag: 0,
            drawflag: 0, emboss: EmbossType::Emboss, value: 0.0,
            min: 0.0, max: 1.0, soft_min: 0.0, soft_max: 1.0,
            step: 0.01, precision: 3, tooltip: String::new(),
            operator_idname: None, is_active: false, is_hovered: false,
            extra_icons: Vec::new() }
    }
    pub fn is_disabled(&self) -> bool {
        self.flag & but_flag::DISABLED != 0
            || self.flag & but_flag::INACTIVE != 0
    }
    pub fn is_animated(&self) -> bool {
        self.flag & (but_flag::ANIMATED | but_flag::ANIMATED_KEY) != 0
    }
    pub fn is_driven(&self) -> bool { self.flag & but_flag::DRIVEN != 0 }
    pub fn has_sep_char(&self) -> bool {
        self.flag & but_flag::HAS_SEP_CHAR != 0 || self.text.contains(UI_SEP_CHAR)
    }
    /// Label before the separator char (menu accelerator split).
    pub fn label_part(&self) -> &str {
        self.text.split(UI_SEP_CHAR).next().unwrap_or(&self.text)
    }
    pub fn value_clamped(&self) -> f64 {
        self.value.clamp(self.min.min(self.max), self.min.max(self.max))
    }
    pub fn value_set(&mut self, value: f64) -> UiAction {
        self.value = value.clamp(self.soft_min.min(self.soft_max),
            self.soft_min.max(self.soft_max));
        UiAction::ValueChanged { button: self.id }
    }
    pub fn toggle(&mut self) -> Option<UiAction> {
        if !self.but_type.is_toggle() || self.is_disabled() { return None; }
        self.value = if self.value != 0.0 { 0.0 } else { 1.0 };
        Some(UiAction::ValueChanged { button: self.id })
    }
    pub fn format_value(&self) -> String {
        if self.drawflag & but_drawflag::INDETERMINATE != 0 {
            return UI_VALUE_INDETERMINATE_CHAR.to_string();
        }
        format!("{:.*}", self.precision.max(0) as usize, self.value)
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        self.rect.contains(x, y)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Block {
    pub name: String,
    pub buttons: Vec<Button>,
    pub rect: Rctf,
    pub flag: u32,
    pub direction: u32,
    pub active_button: Option<u64>,
    pub bounds_calc: BlockBoundsCalc,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlockBoundsCalc {
    #[default]
    None,
    Text,
    Popup,
    PopupCenter,
}
impl Block {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), ..Default::default() }
    }
    pub fn add_button(&mut self, button: Button) -> u64 {
        let id = button.id;
        self.rect = if self.buttons.is_empty() {
            button.rect
        } else { self.rect.union(&button.rect) };
        self.buttons.push(button);
        id
    }
    pub fn find_mouse_over(&self, x: f32, y: f32) -> Option<&Button> {
        // Topmost (last added) enabled button under the cursor.
        self.buttons.iter().rev()
            .find(|b| b.contains(x, y) && !b.but_type.is_separator())
    }
    pub fn set_active(&mut self, id: Option<u64>) {
        self.active_button = id;
        for button in &mut self.buttons {
            button.is_active = Some(button.id) == id;
        }
    }
    pub fn bounds_calc_apply(&mut self, padding: f32) -> Rctf {
        if self.buttons.is_empty() { return self.rect; }
        let mut rect = self.buttons[0].rect;
        for button in &self.buttons[1..] {
            rect = rect.union(&button.rect);
        }
        rect.xmin -= padding;
        rect.xmax += padding;
        rect.ymin -= padding;
        rect.ymax += padding;
        self.rect = rect;
        rect
    }
    pub fn is_popup(&self) -> bool {
        self.flag & (block_flag::POPUP | block_flag::PUPMENU
            | block_flag::POPOVER) != 0
    }
    pub fn keep_open(&self) -> bool {
        self.flag & block_flag::KEEP_OPEN != 0
    }
}

/// Block interaction parameters / callback data.
#[derive(Clone, Debug, Default)]
pub struct BlockInteractionParams {
    pub is_frozen: bool,
    pub is_semi_modal: bool,
    pub is_popup: bool,
    pub is_menu: bool,
    pub is_pie_menu: bool,
}
#[derive(Clone, Debug, Default)]
pub struct BlockInteractionCallbackData {
    pub retval: u32,
    pub button_id: Option<u64>,
    pub cancelled: bool,
}
impl BlockInteractionCallbackData {
    pub fn is_ok(&self) -> bool {
        self.retval & (return_flag::OK | return_flag::POPUP_OK) != 0
            && !self.cancelled
    }
}

// ------------------------------------------------------------ popup / pie
#[derive(Clone, Debug, Default)]
pub struct PopupMenu {
    pub block: Block,
    pub title: String,
    pub retval: u32,
    pub is_open: bool,
    pub reports: Vec<String>,
}
impl PopupMenu {
    pub fn begin(title: &str) -> Self {
        let mut block = Block::new("popup_menu");
        block.flag |= block_flag::PUPMENU | block_flag::POPUP;
        Self { block, title: title.into(), retval: 0,
            is_open: true, reports: Vec::new() }
    }
    pub fn layout(&self) -> &Block { &self.block }
    pub fn retval_set(&mut self, retval: u32) { self.retval = retval; }
    pub fn end(&mut self) -> UiAction {
        self.is_open = false;
        UiAction::ClosePopup
    }
    pub fn end_or_cancel(&mut self, cancelled: bool) -> UiAction {
        if cancelled { self.retval |= return_flag::CANCEL; }
        self.end()
    }
    pub fn close_from_button(&mut self, button: &Button) -> UiAction {
        if let Some(idname) = &button.operator_idname {
            self.reports.push(idname.clone());
        }
        self.retval |= return_flag::POPUP_OK;
        self.end()
    }
}
pub fn popup_menu_invoke(title: &str) -> (PopupMenu, UiAction) {
    (PopupMenu::begin(title), UiAction::OpenPopup { name: title.into() })
}
pub fn popup_block_template_confirm_supported(operator_idname: &str) -> bool {
    !operator_idname.is_empty()
}
pub fn popup_block_template_confirm(operator_idname: &str,
                                    title: &str) -> Option<UiAction> {
    popup_block_template_confirm_supported(operator_idname)
        .then(|| UiAction::OpenPopup {
            name: format!("{title}:{operator_idname}") })
}

#[derive(Clone, Debug, Default)]
pub struct Popover {
    pub block: Block,
    pub idname: String,
    pub is_open: bool,
}
impl Popover {
    pub fn begin(idname: &str) -> (Self, UiAction) {
        let mut block = Block::new("popover");
        block.flag |= block_flag::POPOVER | block_flag::POPUP;
        (Self { block, idname: idname.into(), is_open: true },
         UiAction::OpenPopover { idname: idname.into() })
    }
}

#[derive(Clone, Debug, Default)]
pub struct PieMenu {
    pub idname: String,
    pub title: String,
    pub items: Vec<String>,
    pub center: (f32, f32),
    pub radius: f32,
}
impl PieMenu {
    pub fn new(idname: &str, title: &str) -> Self {
        Self { idname: idname.into(), title: title.into(),
            items: Vec::new(), center: (0.0, 0.0), radius: 100.0 }
    }
    /// Pie item index for a mouse position: sectors start at the top
    /// and go clockwise; `None` inside the dead zone.
    pub fn item_at(&self, x: f32, y: f32) -> Option<usize> {
        if self.items.is_empty() { return None; }
        let dx = x - self.center.0;
        let dy = y - self.center.1;
        if (dx * dx + dy * dy).sqrt() < self.radius * 0.25 {
            return None;
        }
        let mut angle = dx.atan2(dy); // 0 at top, clockwise positive
        if angle < 0.0 { angle += std::f32::consts::TAU; }
        let sector = std::f32::consts::TAU / self.items.len() as f32;
        let index = ((angle + sector / 2.0) / sector) as usize
            % self.items.len();
        Some(index)
    }
    pub fn item_position(&self, index: usize) -> (f32, f32) {
        let sector = std::f32::consts::TAU
            / self.items.len().max(1) as f32;
        let angle = index as f32 * sector;
        (self.center.0 + angle.sin() * self.radius,
         self.center.1 + angle.cos() * self.radius)
    }
}

// ------------------------------------------------------- panels / menus
#[derive(Clone, Debug)]
pub struct PanelType {
    pub idname: String,
    pub label: String,
    pub category: String,
    pub context: String,
    pub flag_default_closed: bool,
    pub flag_header_expand: bool,
    pub order: i32,
}
#[derive(Clone, Debug)]
pub struct Panel {
    pub panel_type: String,
    pub label: String,
    pub is_open: bool,
    pub is_pinned: bool,
    pub rect: Rctf,
    pub category: String,
}
impl Panel {
    pub fn should_show_background(&self, show_background: bool) -> bool {
        show_background && self.is_open
    }
    pub fn toggle_open(&mut self) { self.is_open = !self.is_open; }
}

#[derive(Clone, Debug, Default)]
pub struct PanelCategoryStack {
    pub categories: Vec<String>,
    pub active: Option<String>,
}
impl PanelCategoryStack {
    pub fn ensure_category(&mut self, category: &str) {
        if !self.categories.iter().any(|c| c == category) {
            self.categories.push(category.into());
        }
        if self.active.is_none() {
            self.active = Some(category.into());
        }
    }
    pub fn set_active(&mut self, category: &str) -> bool {
        if self.categories.iter().any(|c| c == category) {
            self.active = Some(category.into());
            true
        } else { false }
    }
    pub fn panels_in_active<'a>(&self, panels: &'a [Panel]) -> Vec<&'a Panel> {
        match &self.active {
            Some(active) => panels.iter()
                .filter(|p| &p.category == active).collect(),
            None => panels.iter().collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct MenuType {
    pub idname: String,
    pub label: String,
    pub description: String,
}
#[derive(Clone, Debug, Default)]
pub struct MenuRegistry {
    pub menus: Vec<MenuType>,
    pub panels: Vec<PanelType>,
}
impl MenuRegistry {
    pub fn register_menu(&mut self, menu: MenuType) -> bool {
        if self.menus.iter().any(|m| m.idname == menu.idname) {
            return false;
        }
        self.menus.push(menu);
        true
    }
    pub fn register_panel(&mut self, panel: PanelType) -> bool {
        if self.panels.iter().any(|p| p.idname == panel.idname) {
            return false;
        }
        self.panels.push(panel);
        self.panels.sort_by_key(|p| p.order);
        true
    }
    pub fn panels_for_category(&self, category: &str) -> Vec<&PanelType> {
        self.panels.iter().filter(|p| p.category == category).collect()
    }
    pub fn draw_menu(&self, idname: &str) -> Option<UiAction> {
        self.menus.iter().find(|m| m.idname == idname)
            .map(|_| UiAction::MenuDraw { idname: idname.into() })
    }
}

// ---------------------------------------------------------------- tooltip
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TooltipField {
    pub text: String,
    pub is_python: bool,
    pub is_color: bool,
    pub is_image: bool,
    pub color: [f32; 4],
}
#[derive(Clone, Debug, Default)]
pub struct TooltipData {
    pub fields: Vec<TooltipField>,
    pub width: i32,
    pub height: i32,
}
impl TooltipData {
    pub fn text_field_add(&mut self, text: &str) {
        self.fields.push(TooltipField {
            text: text.into(), ..Default::default() });
        self.recompute_size();
    }
    pub fn python_field_add(&mut self, text: &str) {
        self.fields.push(TooltipField {
            text: text.into(), is_python: true, ..Default::default() });
        self.recompute_size();
    }
    pub fn color_field_add(&mut self, color: [f32; 4]) {
        self.fields.push(TooltipField {
            text: format!("{:.3}, {:.3}, {:.3}",
                color[0], color[1], color[2]),
            is_color: true, color, ..Default::default() });
        self.recompute_size();
    }
    pub fn image_field_add(&mut self, width: i32, height: i32) {
        self.fields.push(TooltipField {
            text: format!("{width}x{height}"), is_image: true,
            ..Default::default() });
        self.width = self.width.max(width);
        self.height += height;
    }
    fn recompute_size(&mut self) {
        let longest = self.fields.iter()
            .map(|f| f.text.chars().count()).max().unwrap_or(0) as i32;
        self.width = self.width.max(longest * 7 + 16);
        self.height = self.fields.len() as i32 * 18 + 12;
    }
    pub fn show(&self) -> UiAction {
        UiAction::TooltipShow {
            text: self.fields.iter().map(|f| f.text.as_str())
                .collect::<Vec<_>>().join("\n") }
    }
    pub fn free(&mut self) -> UiAction {
        self.fields.clear();
        self.width = 0;
        self.height = 0;
        UiAction::TooltipFree
    }
}
pub fn tooltip_create_from_button(button: &Button) -> TooltipData {
    let mut tooltip = TooltipData::default();
    if !button.tooltip.is_empty() {
        tooltip.text_field_add(&button.tooltip);
    } else if !button.label_part().is_empty() {
        tooltip.text_field_add(button.label_part());
    }
    if let Some(idname) = &button.operator_idname {
        tooltip.python_field_add(&format!("bpy.ops.{}", idname
            .replace("_OT_", ".").to_ascii_lowercase()));
    }
    tooltip
}

// ----------------------------------------------------------------- search
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchItem {
    pub name: String,
    pub identifier: String,
    pub icon: i32,
}
#[derive(Clone, Debug, Default)]
pub struct SearchItems {
    pub items: Vec<SearchItem>,
    pub active_index: i32,
}
impl SearchItems {
    pub fn add(&mut self, name: &str, identifier: &str, icon: i32) {
        self.items.push(SearchItem {
            name: name.into(), identifier: identifier.into(), icon });
    }
    pub fn find_index(&self, identifier: &str) -> Option<usize> {
        self.items.iter().position(|i| i.identifier == identifier)
    }
    pub fn filter(&self, filter: &str) -> Vec<&SearchItem> {
        let needle = filter.to_ascii_lowercase();
        self.items.iter()
            .filter(|i| needle.is_empty()
                || i.name.to_ascii_lowercase().contains(&needle))
            .collect()
    }
    pub fn move_active(&mut self, delta: i32, filter: &str) {
        let count = self.filter(filter).len() as i32;
        if count == 0 { self.active_index = -1; return; }
        self.active_index = (self.active_index + delta).rem_euclid(count);
    }
    pub fn select_active(&self, filter: &str) -> Option<UiAction> {
        let items = self.filter(filter);
        items.get(self.active_index.max(0) as usize)
            .map(|item| UiAction::SearchSelect {
                identifier: item.identifier.clone() })
    }
}
#[derive(Clone, Debug, Default)]
pub struct ButtonSearch {
    pub text: String,
    pub items: SearchItems,
    pub is_active: bool,
}
impl ButtonSearch {
    pub fn begin(&mut self) { self.is_active = true; }
    pub fn end(&mut self) { self.is_active = false; }
}

// ------------------------------------------------------------------ style
#[derive(Clone, Copy, Debug)]
pub struct WidgetColors {
    pub inner: [u8; 4],
    pub inner_sel: [u8; 4],
    pub text: [u8; 4],
    pub text_sel: [u8; 4],
    pub outline: [u8; 4],
    pub roundness: f32,
}
impl Default for WidgetColors {
    fn default() -> Self {
        Self { inner: [80, 80, 80, 255], inner_sel: [71, 114, 179, 255],
            text: [230, 230, 230, 255], text_sel: [255, 255, 255, 255],
            outline: [40, 40, 40, 255], roundness: 0.4 }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct FontStyle {
    pub points: f32,
    pub shadow: i32,
    pub shadow_offset: [i32; 2],
    pub kerning: i32,
}
impl Default for FontStyle {
    fn default() -> Self {
        Self { points: UI_DEFAULT_TEXT_POINTS, shadow: 1,
            shadow_offset: [0, -1], kerning: 1 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct UiStyle {
    pub widget: FontStyle,
    pub title: FontStyle,
    pub tooltip: FontStyle,
    pub panel_title: FontStyle,
    pub button_colors: WidgetColors,
    pub menu_colors: WidgetColors,
    pub text_colors: WidgetColors,
}
impl UiStyle {
    pub fn new() -> Self {
        Self {
            widget: FontStyle::default(),
            title: FontStyle { points: UI_DEFAULT_TITLE_POINTS,
                ..Default::default() },
            tooltip: FontStyle { points: UI_DEFAULT_TOOLTIP_POINTS,
                ..Default::default() },
            panel_title: FontStyle::default(),
            ..Default::default()
        }
    }
    /// Approximate text width for layout (average glyph advance).
    pub fn text_width(&self, text: &str, style: &FontStyle) -> f32 {
        text.chars().count() as f32 * style.points * 0.55
    }
}

// ---------------------------------------------------------- button sections
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ButtonSectionsAlign { None = 1, Top = 2, Bottom = 3 }

#[derive(Clone, Debug, Default)]
pub struct ButtonSection {
    pub buttons: Vec<u64>,
    pub rect: Rctf,
}
/// Group buttons into sections separated by gaps larger than the
/// merge distance.
pub fn button_sections_calc(buttons: &[Button], merge_distance: f32)
                            -> Vec<ButtonSection> {
    let mut sorted: Vec<&Button> = buttons.iter().collect();
    sorted.sort_by(|a, b| a.rect.xmin.partial_cmp(&b.rect.xmin)
        .unwrap_or(std::cmp::Ordering::Equal));
    let mut sections: Vec<ButtonSection> = Vec::new();
    for button in sorted {
        match sections.last_mut() {
            Some(section)
                if button.rect.xmin - section.rect.xmax <= merge_distance => {
                section.buttons.push(button.id);
                section.rect = section.rect.union(&button.rect);
            }
            _ => sections.push(ButtonSection {
                buttons: vec![button.id], rect: button.rect }),
        }
    }
    sections
}

// -------------------------------------------------------------- UI list
#[derive(Clone, Debug, Default)]
pub struct UiList {
    pub idname: String,
    pub active_index: i32,
    pub item_count: i32,
    pub scroll_offset: i32,
    pub rows_visible: i32,
    pub filter_string: String,
    pub use_filter_invert: bool,
    pub use_filter_sort_alpha: bool,
}
impl UiList {
    pub fn new(idname: &str, rows_visible: i32) -> Self {
        Self { idname: idname.into(), rows_visible: rows_visible.max(1),
            ..Default::default() }
    }
    pub fn set_active(&mut self, index: i32) {
        self.active_index = index.clamp(0, (self.item_count - 1).max(0));
        self.scroll_to_active();
    }
    pub fn scroll_to_active(&mut self) {
        if self.active_index < self.scroll_offset {
            self.scroll_offset = self.active_index;
        } else if self.active_index
            >= self.scroll_offset + self.rows_visible {
            self.scroll_offset = self.active_index - self.rows_visible + 1;
        }
        self.scroll_offset = self.scroll_offset.clamp(0,
            (self.item_count - self.rows_visible).max(0));
    }
    pub fn visible_range(&self) -> (i32, i32) {
        (self.scroll_offset,
         (self.scroll_offset + self.rows_visible).min(self.item_count))
    }
}

// ------------------------------------------------------------ textbox etc
#[derive(Clone, Debug, Default)]
pub struct TextboxState {
    pub text: String,
    pub cursor: usize,
    pub selection_start: Option<usize>,
    pub is_editing: bool,
}
impl TextboxState {
    pub fn begin(&mut self, text: &str) {
        self.text = text.into();
        self.cursor = self.text.chars().count();
        self.selection_start = None;
        self.is_editing = true;
    }
    pub fn insert(&mut self, insert: &str) {
        let byte = char_to_byte(&self.text, self.cursor);
        self.text.insert_str(byte, insert);
        self.cursor += insert.chars().count();
    }
    pub fn backspace(&mut self) {
        if self.cursor == 0 { return; }
        let end = char_to_byte(&self.text, self.cursor);
        let start = char_to_byte(&self.text, self.cursor - 1);
        self.text.replace_range(start..end, "");
        self.cursor -= 1;
    }
    pub fn delete(&mut self) {
        let start = char_to_byte(&self.text, self.cursor);
        if start >= self.text.len() { return; }
        let end = char_to_byte(&self.text, self.cursor + 1);
        self.text.replace_range(start..end, "");
    }
    pub fn end(&mut self) -> String {
        self.is_editing = false;
        self.text.clone()
    }
}
fn char_to_byte(text: &str, char_index: usize) -> usize {
    text.char_indices().nth(char_index)
        .map(|(byte, _)| byte).unwrap_or(text.len())
}

#[derive(Clone, Debug, Default)]
pub struct AssetFilterSettings {
    pub id_types: Vec<String>,
    pub search_string: String,
    pub only_current_file: bool,
}
impl AssetFilterSettings {
    pub fn matches(&self, id_type: &str, name: &str) -> bool {
        (self.id_types.is_empty()
            || self.id_types.iter().any(|t| t == id_type))
            && (self.search_string.is_empty()
                || name.to_ascii_lowercase()
                    .contains(&self.search_string.to_ascii_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn button_and_block() {
        let mut block = Block::new("test");
        let mut toggle = Button::new(1, ButtonType::Checkbox,
            Rctf::new(0.0, 100.0, 0.0, 20.0), "Enabled");
        toggle.tooltip = "Toggle it".into();
        block.add_button(toggle);
        block.add_button(Button::new(2, ButtonType::Label,
            Rctf::new(0.0, 100.0, 24.0, 44.0), "Name|Ctrl+N"));
        assert_eq!(block.find_mouse_over(50.0, 10.0).map(|b| b.id), Some(1));
        assert_eq!(block.buttons[1].label_part(), "Name");
        let tooltip = tooltip_create_from_button(&block.buttons[0]);
        assert_eq!(tooltip.fields[0].text, "Toggle it");
        assert!(block.buttons[0].toggle().is_some());
        assert_eq!(block.buttons[0].value, 1.0);
    }
    #[test]
    fn pie_and_sections() {
        let mut pie = PieMenu::new("VIEW3D_MT_pie", "View");
        pie.items = vec!["Top".into(), "Right".into(),
            "Bottom".into(), "Left".into()];
        pie.center = (100.0, 100.0);
        assert_eq!(pie.item_at(100.0, 190.0), Some(0));
        assert_eq!(pie.item_at(190.0, 100.0), Some(1));
        assert_eq!(pie.item_at(100.0, 100.0), None);
        let buttons = vec![
            Button::new(1, ButtonType::But, Rctf::new(0.0, 50.0, 0.0, 20.0), "A"),
            Button::new(2, ButtonType::But, Rctf::new(52.0, 100.0, 0.0, 20.0), "B"),
            Button::new(3, ButtonType::But, Rctf::new(200.0, 250.0, 0.0, 20.0), "C"),
        ];
        assert_eq!(button_sections_calc(&buttons, 10.0).len(), 2);
    }
    #[test]
    fn search_list_textbox() {
        let mut search = SearchItems::default();
        search.add("Cube", "cube", 1);
        search.add("Camera", "camera", 2);
        assert_eq!(search.find_index("camera"), Some(1));
        search.move_active(1, "c");
        assert!(search.select_active("c").is_some());
        let mut list = UiList::new("list", 3);
        list.item_count = 10;
        list.set_active(9);
        assert_eq!(list.visible_range(), (7, 10));
        let mut textbox = TextboxState::default();
        textbox.begin("hello");
        textbox.backspace();
        textbox.insert("p");
        assert_eq!(textbox.end(), "hellp");
    }
}
