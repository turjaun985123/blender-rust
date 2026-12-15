//! Internal interface types and cross-file declarations
//! (`blender::ui`): `Button` and its derived kinds, `Block`,
//! `PopupBlockHandle`, `ColorPicker`, `PieMenuData`, flags, radial
//! directions, and the declaration catalog grouped by owning source
//! file.
//!
//! Pointers/callbacks/RNA references become opaque ids or presence
//! flags; declarations whose bodies live in other files are recorded
//! as [`Decl`] entries with their owner, while the pure helpers the
//! header itself defines (flag/bit math, radial tables, geometry and
//! coordinate transforms over stand-ins, HSV circle/cube mapping,
//! block button navigation) are implemented for real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_intern.hh";
pub const ORIGINAL_LINES: u32 = 1959;
pub const STATUS: &str = "written-partial: RNA/WM/GPU/context types are opaque ids, cross-file declarations catalogued not implemented";

pub const RNA_ENUM_VALUE: i32 = -2;
pub const UI_POPOVER_WIDTH_UNITS: i32 = 10;
pub const PIE_CLICK_THRESHOLD_SQ: f32 = 50.0;
pub const PIE_MAX_ITEMS: usize = 8;
pub const UI_TEXT_MARGIN_X: f32 = 0.4;
pub const UI_PIXEL_AA_JITTER: usize = 8;

/// Scale-dependent defines, as functions of the UI scale/unit.
pub fn ui_menu_padding(unit_y: f32) -> i32 {
    (0.2 * unit_y) as i32
}
pub fn ui_menu_width_min(unit_y: f32) -> f32 {
    unit_y * 9.0
}
pub fn ui_menu_submenu_padding(scale_fac: f32) -> f32 {
    6.0 * scale_fac
}
pub fn ui_menu_scroll_arrow(scale_fac: f32) -> f32 {
    12.0 * scale_fac
}
pub fn ui_menu_scroll_mouse(scale_fac: f32) -> f32 {
    ui_menu_scroll_arrow(scale_fac) + 2.0 * scale_fac
}
pub fn ui_menu_scroll_pad(scale_fac: f32) -> f32 {
    4.0 * scale_fac
}
pub fn pnl_header(unit_y: f32) -> f32 {
    unit_y * 1.25
}
pub fn picker_total_w(scale_fac: f32) -> f32 {
    180.0 * scale_fac
}
pub fn ui_popup_margin(scale_fac: f32) -> f32 {
    scale_fac * 12.0
}
pub fn ui_popup_menu_top(scale_fac: f32) -> i32 {
    (10.0 * scale_fac) as i32
}

/// `ui_pixel_jitter` table (defined in interface_widgets.cc).
pub const UI_PIXEL_JITTER: [[f32; 2]; UI_PIXEL_AA_JITTER] = [
    [0.468813, -0.481430],
    [-0.155755, -0.352820],
    [0.219306, -0.238501],
    [-0.393286, -0.110949],
    [-0.024699, 0.013908],
    [0.343805, 0.147431],
    [-0.272855, 0.269918],
    [0.095909, 0.388710],
];

/// Internal `Button.flag` bits (`ButtonFlagInternal`); the rest of
/// the flag space lives in the public interface header.
pub mod button_flag_internal {
    pub const UI_SELECT: i64 = 1 << 0;
    pub const UI_SCROLLED: i64 = 1 << 1;
    pub const UI_HOVER: i64 = 1 << 2;
    pub const UI_HAS_ICON: i64 = 1 << 3;
    pub const UI_HIDDEN: i64 = 1 << 4;
    pub const UI_SELECT_DRAW: i64 = 1 << 5;
    pub const UI_SEARCH_FILTER_NO_MATCH: i64 = 1 << 6;
    pub const BUT_ACTIVE_OVERRIDE: i64 = 1 << 7;
}

/// Bit-button helpers (`UI_BITBUT_*`).
pub fn bitbut_test(value: i32, bit: u32) -> bool {
    value & (1 << bit) != 0
}
pub fn bitbut_value_toggled(value: i32, bit: u32) -> i32 {
    value ^ (1 << bit)
}
pub fn bitbut_value_enabled(value: i32, bit: u32) -> i32 {
    value | (1 << bit)
}
pub fn bitbut_value_disabled(value: i32, bit: u32) -> i32 {
    value & !(1 << bit)
}
/// `UI_BITBUT_ROW(min, max)`: mask of bits min..=max.
pub fn bitbut_row(min: u32, max: u32) -> u32 {
    let hi = if max >= 31 { 0xFFFF_FFFF } else { (1u32 << (max + 1)) - 1 };
    let lo = if min > 0 { (1u32 << min) - 1 } else { 0 };
    hi - lo
}

/// `RadialDirection` (`Button.pie_dir`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum RadialDirection {
    #[default]
    None = -1,
    N = 0,
    Ne = 1,
    E = 2,
    Se = 3,
    S = 4,
    Sw = 5,
    W = 6,
    Nw = 7,
}

impl RadialDirection {
    pub fn from_i8(v: i8) -> Self {
        match v {
            0 => Self::N,
            1 => Self::Ne,
            2 => Self::E,
            3 => Self::Se,
            4 => Self::S,
            5 => Self::Sw,
            6 => Self::W,
            7 => Self::Nw,
            _ => Self::None,
        }
    }
    /// `UI_RADIAL_DIRECTION_NEXT` (clockwise).
    pub fn next(self) -> Self {
        Self::from_i8((self as i8 + 1) % 8)
    }
    /// `UI_RADIAL_DIRECTION_PREV` (counter-clockwise).
    pub fn prev(self) -> Self {
        Self::from_i8((self as i8 + 7) % 8)
    }
    pub fn is_diagonal(self) -> bool {
        matches!(self, Self::Ne | Self::Se | Self::Sw | Self::Nw)
    }
    pub fn is_axis_aligned(self) -> bool {
        matches!(self, Self::N | Self::S | Self::E | Self::W)
    }
    /// Unit vector for the direction (`button_pie_dir`).
    pub fn vec2(self) -> [f32; 2] {
        let angle = self.angle_deg() as f32 * std::f32::consts::PI / 180.0;
        [angle.cos(), angle.sin()]
    }
    pub fn angle_deg(self) -> i16 {
        match self {
            Self::None => 0,
            d => RADIAL_DIR_TO_ANGLE[d as usize],
        }
    }
    pub fn numpad(self) -> i8 {
        match self {
            Self::None => 0,
            d => RADIAL_DIR_TO_NUMPAD[d as usize],
        }
    }
}

pub const RADIAL_MASK_ALL_DIAGONAL: i32 = (1 << 1) | (1 << 3) | (1 << 5) | (1 << 7);
pub const RADIAL_MASK_ALL_AXIS_ALIGNED: i32 = (1 << 0) | (1 << 4) | (1 << 2) | (1 << 6);
/// `radial_dir_order`: order items are placed in a pie.
pub const RADIAL_DIR_ORDER: [RadialDirection; 8] = [
    RadialDirection::W,
    RadialDirection::E,
    RadialDirection::S,
    RadialDirection::N,
    RadialDirection::Nw,
    RadialDirection::Ne,
    RadialDirection::Sw,
    RadialDirection::Se,
];
pub const RADIAL_DIR_TO_NUMPAD: [i8; 8] = [8, 9, 6, 3, 2, 1, 4, 7];
pub const RADIAL_DIR_TO_ANGLE: [i16; 8] = [90, 45, 0, 315, 270, 225, 180, 135];

/// `PieMenuData.flags` bits.
pub mod pie_flags {
    pub const PIE_INITIAL_DIRECTION: i32 = 1 << 1;
    pub const PIE_DRAG_STYLE: i32 = 1 << 2;
    pub const PIE_INVALID_DIR: i32 = 1 << 3;
    pub const PIE_CLICK_STYLE: i32 = 1 << 4;
    pub const PIE_ANIMATION_FINISHED: i32 = 1 << 5;
    pub const PIE_GESTURE_END_WAIT: i32 = 1 << 6;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextDirection {
    #[default]
    Default,
    Down,
    Up,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmbossType {
    #[default]
    Emboss,
    Pulldown,
    None,
    NoneOrStatus,
}

/// Float rect (`rctf`).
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
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn pad(&mut self, pad_x: f32, pad_y: f32) {
        self.xmin -= pad_x;
        self.xmax += pad_x;
        self.ymin -= pad_y;
        self.ymax += pad_y;
    }
    /// Segment intersection (Liang-Barsky), for drag-toggle sweeps.
    pub fn intersects_segment(&self, a: [f32; 2], b: [f32; 2]) -> bool {
        let d = [b[0] - a[0], b[1] - a[1]];
        let mut t0 = 0.0f32;
        let mut t1 = 1.0f32;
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

/// Int rect (`rcti`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl RectI {
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn cent_x_fl(&self) -> f32 {
        (self.xmin + self.xmax) as f32 * 0.5
    }
    pub fn cent_y_fl(&self) -> f32 {
        (self.ymin + self.ymax) as f32 * 0.5
    }
}

/// RNA pointer stand-in: owner + type identity, no live data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RnaPointer {
    pub owner_id: u64,
    pub type_id: u64,
    pub data_id: u64,
}

impl RnaPointer {
    pub fn is_null(&self) -> bool {
        self.data_id == 0 && self.owner_id == 0
    }
}

/// `IconTextOverlay`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IconTextOverlay {
    pub text: String,
    pub color: [u8; 4],
}

/// Derived-button payloads: the extra fields of each `Button*`
/// subclass, keyed by the same `ButtonType` distinction.
#[derive(Clone, Debug, PartialEq)]
pub enum ButtonKind {
    Plain,
    Text {
        has_rename_func: bool,
        rename_orig: Option<String>,
        has_rename_full_func: bool,
        rename_full_new: String,
        use_label_style: bool,
    },
    TextBox {
        last_total_lines: i32,
        line_scroll: i32,
        visible_lines: i32,
        has_wrap_cache: bool,
        has_placeholder_wrap_cache: bool,
    },
    Push {
        draw_as_link: bool,
        draw_as_overlay: bool,
    },
    Number {
        step_size: f32,
        precision: f32,
    },
    NumberSlider {
        step_size: f32,
        precision: f32,
    },
    Color {
        is_palette_color: bool,
        palette_color_index: i32,
    },
    Tab {
        menu_type: Option<&'static str>,
    },
    Search {
        has_popup_create_fn: bool,
        has_items_update_fn: bool,
        has_listen_fn: bool,
        item_active: u64,
        item_active_str: Option<String>,
        has_item_context_menu_fn: bool,
        has_item_tooltip_fn: bool,
        item_sep_string: Option<&'static str>,
        rnasearchpoin: RnaPointer,
        rnasearchprop: u64,
        preview_rows: i32,
        preview_cols: i32,
        results_are_suggestions: bool,
    },
    Decorator {
        decorated_rnapoin: RnaPointer,
        decorated_rnaprop: u64,
        decorated_rnaindex: i32,
        toggle_keyframe_on_click: bool,
    },
    Progress {
        progress_factor: f32,
        progress_type: &'static str,
    },
    SeparatorLine {
        is_vertical: bool,
    },
    Label {
        alpha_factor: f32,
        draw_icon_border: bool,
        label_type: ButtonLabelType,
        max_lines: i32,
        text_align: i32,
    },
    Image {
        key: String,
    },
    ScrollBar {
        visual_height: f32,
    },
    ViewItem {
        view_item: u64,
        draw_width: i32,
        draw_height: i32,
    },
    HsvCube {
        gradient_type: &'static str,
    },
    ColorBand {
        edit_coba: u64,
        is_preview: bool,
        has_preview_on_click: bool,
    },
    CurveProfile {
        edit_profile: u64,
    },
    CurveMapping {
        edit_cumap: u64,
        gradient_type: &'static str,
        is_preview: bool,
        preview_labels: &'static str,
        has_preview_on_click: bool,
    },
    HotkeyEvent {
        modifier_key: i32,
    },
    Menu {
        popup_attach_direction: &'static str,
    },
}

impl Default for ButtonKind {
    fn default() -> Self {
        ButtonKind::Plain
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonLabelType {
    #[default]
    Standard,
    Multiline,
    Markdown,
}

/// `ButtonExtraOpIcon`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonExtraOpIcon {
    pub icon: &'static str,
    pub optype_params: u64,
    pub highlighted: bool,
    pub disabled: bool,
}

/// `Button`: the full field set, with pointers/callbacks as ids or
/// presence flags. `id` is this port's identity for navigation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub id: u64,
    pub layout: u64,
    pub flag: i64,
    pub drawflag: i32,
    pub text_direction: TextDirection,
    pub button_type: &'static str,
    pub pointype: &'static str,
    pub bit: bool,
    pub bitnr: i8,
    pub menu_key: u8,
    pub retval: i32,
    pub strwidth: i16,
    pub alignnr: i16,
    pub ofs: i32,
    pub pos: i32,
    pub selsta: i32,
    pub selend: i32,
    pub col: [u8; 4],
    pub str_: String,
    pub drawstr: String,
    pub placeholder: Option<String>,
    pub rect: RectF,
    pub poin: u64,
    pub hardmin: f32,
    pub hardmax: f32,
    pub softmin: f32,
    pub softmax: f32,
    pub has_identity_cmp_func: bool,
    pub has_func: bool,
    pub func_arg1: u64,
    pub func_arg2: u64,
    pub has_apply_func: bool,
    pub has_func_n: bool,
    pub func_arg_n: u64,
    pub has_context: bool,
    pub has_autocomplete_func: bool,
    pub has_hold_func: bool,
    pub hold_arg: Option<String>,
    pub tip: String,
    pub has_tip_func: bool,
    pub has_tip_quick_func: bool,
    pub has_tip_custom_func: bool,
    pub disabled_info: Option<&'static str>,
    pub icon_overlay_text: IconTextOverlay,
    pub emboss: EmbossType,
    pub pie_dir: RadialDirection,
    pub changed: bool,
    pub icon: &'static str,
    pub icon_scale: f32,
    pub search_weight: f32,
    pub iconadd: i16,
    pub unit_type: u8,
    pub menu_no_hover_open: bool,
    pub has_block_create_func: bool,
    pub has_menu_create_func: bool,
    pub has_menu_step_func: bool,
    pub override_status: i32,
    pub rnapoin: RnaPointer,
    pub rnaprop: u64,
    pub rnaindex: i32,
    pub dynoverride_rnapoin: RnaPointer,
    pub dynoverride_rnaprop: u64,
    pub dynoverride_rnaindex: i32,
    pub drag_preview_icon_id: &'static str,
    pub dragpoin: u64,
    pub imb: u64,
    pub imb_scale: f32,
    pub dragtype: i32,
    pub dragflag: i8,
    pub operator_never_call: bool,
    pub opcontext: &'static str,
    pub optype: u64,
    pub opptr: u64,
    pub extra_op_icons: Vec<ButtonExtraOpIcon>,
    pub active: u64,
    pub semi_modal_state: u64,
    pub custom_data: u64,
    pub editstr: Option<String>,
    pub has_editval: bool,
    pub has_editvec: bool,
    pub has_pushed_state_func: bool,
    pub block: u64,
    pub kind: ButtonKind,
}

impl Button {
    pub fn new(id: u64, button_type: &'static str) -> Self {
        Self {
            id,
            button_type,
            icon: "ICON_NONE",
            icon_scale: 1.0,
            ..Default::default()
        }
    }
    pub fn has_flag(&self, flag: i64) -> bool {
        self.flag & flag != 0
    }
    pub fn contains_pt(&self, mx: f32, my: f32) -> bool {
        self.rect.contains(mx, my)
    }
    /// Draw string without the separator char and everything after it
    /// (`button_drawstr_without_sep_char` shape).
    pub fn drawstr_without_sep(&self) -> &str {
        match self.drawstr.find('\u{1f}') {
            Some(i) => &self.drawstr[..i],
            None => &self.drawstr,
        }
    }
    pub fn tip_first_line_len(&self) -> usize {
        self.tip.find('\n').unwrap_or(self.tip.len())
    }
}

/// `TextWrapCache`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextWrapCache {
    pub wrap_width: i32,
    pub aspect: f32,
    pub text: String,
    pub wrapped_lines: Vec<String>,
}

impl TextWrapCache {
    /// Cache validity for a width/aspect/text triple.
    pub fn is_valid_for(&self, wrap_width: i32, aspect: f32, text: &str) -> bool {
        self.wrap_width == wrap_width && self.aspect == aspect && self.text == text
    }
}

/// `ColorPicker`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorPicker {
    pub hsv_perceptual: [f32; 3],
    pub hsv_perceptual_init: [f32; 3],
    pub is_init: bool,
    pub hsv_perceptual_slider: [f32; 3],
    pub hsv_linear_slider: [f32; 3],
    pub rgb_perceptual_slider: [f32; 3],
    pub hexcol: String,
    pub tooltip_area: String,
    pub use_color_cubic: bool,
    pub use_color_lock: bool,
    pub use_luminosity_lock: bool,
    pub luminosity_lock_value: f32,
    pub has_alpha: bool,
}

/// `ColorPickerData`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorPickerData {
    pub list: Vec<ColorPicker>,
}

/// `PieMenuData`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PieMenuData {
    pub title: Option<&'static str>,
    pub icon: i32,
    pub pie_dir_mask: i32,
    pub pie_dir: [f32; 2],
    pub pie_center_init: [f32; 2],
    pub pie_center_spawned: [f32; 2],
    pub last_pos: [f32; 2],
    pub duration_gesture: f64,
    pub flags: i32,
    pub event_type: i16,
    pub alphafac: f32,
}

impl PieMenuData {
    pub fn has_flag(&self, flag: i32) -> bool {
        self.flags & flag != 0
    }
    pub fn set_flag(&mut self, flag: i32, on: bool) {
        if on {
            self.flags |= flag;
        } else {
            self.flags &= !flag;
        }
    }
}

/// `eBlockContentHints`.
pub const BLOCK_CONTAINS_SUBMENU_BUT: i16 = 1 << 0;

/// `ButtonGroupFlag`.
pub mod button_group_flag {
    pub const UI_BUTTON_GROUP_LOCK: i32 = 1 << 0;
    pub const UI_BUTTON_GROUP_PANEL_HEADER: i32 = 1 << 1;
}

/// `ButtonGroup`: button ids searched/highlighted together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ButtonGroup {
    pub buttons: Vec<u64>,
    pub flag: i32,
}

/// `BlockDynamicListener` (callback as id).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlockDynamicListener {
    pub listener_func: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlockAlertLevel {
    #[default]
    None,
    Info,
    Success,
    Warning,
    Error,
}

/// `SafetyRect`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SafetyRect {
    pub parent: RectF,
    pub safety: RectF,
}

/// `Block`: button container plus popup/layout state. Buttons are
/// owned here (upstream `buttons_ptrs`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub id: u64,
    pub buttons: Vec<Button>,
    pub text_wrap_cache_count: usize,
    pub markdown_layout_cache_count: usize,
    pub panel: u64,
    pub oldblock: u64,
    pub butstore_count: usize,
    pub button_groups: Vec<ButtonGroup>,
    pub layout_count: usize,
    pub curlayout: u64,
    pub context_count: usize,
    pub view_count: usize,
    pub dynamic_listeners: Vec<BlockDynamicListener>,
    pub name: String,
    pub winmat: [[f32; 4]; 4],
    pub rect: RectF,
    pub aspect: f32,
    pub alert_level: BlockAlertLevel,
    pub puphash: u32,
    pub has_func: bool,
    pub func_arg1: u64,
    pub func_arg2: u64,
    pub has_func_n: bool,
    pub has_handle_func: bool,
    pub handle_func_arg: u64,
    pub has_custom_interaction: bool,
    pub has_block_event_func: bool,
    pub has_drawextra: bool,
    pub flag: i32,
    pub alignnr: i16,
    pub content_hints: i16,
    pub direction: i8,
    pub theme_style: i8,
    pub emboss: EmbossType,
    pub auto_open: bool,
    pub auto_open_last: f64,
    pub lockstr: Option<&'static str>,
    pub lock: bool,
    pub active: bool,
    pub tooltipdisabled: bool,
    pub endblock: bool,
    pub post_block_layout_fns_pending: bool,
    pub bounds_type: &'static str,
    pub bounds_offset: [i32; 2],
    pub bounds: i32,
    pub minbounds: i32,
    pub safety: RectF,
    pub saferct: Vec<SafetyRect>,
    pub handle: u64,
    pub ui_operator: u64,
    pub ui_operator_free: bool,
    pub unit: u64,
    pub color_pickers: ColorPickerData,
    pub is_color_gamma_picker: bool,
    pub display_device: String,
    pub pie_data: Option<PieMenuData>,
}

impl Block {
    pub fn new(id: u64, name: &str) -> Self {
        Self {
            id,
            name: name.to_string(),
            bounds_type: "BLOCK_BOUNDS_NONE",
            ..Default::default()
        }
    }
    /// `Block::remove_but`.
    pub fn remove_but(&mut self, but_id: u64) -> bool {
        if let Some(i) = self.buttons.iter().position(|b| b.id == but_id) {
            self.buttons.remove(i);
            true
        } else {
            false
        }
    }
    pub fn first_but(&self) -> Option<&Button> {
        self.buttons.first()
    }
    pub fn last_but(&self) -> Option<&Button> {
        self.buttons.last()
    }
    /// `Block::but_index`; -1 when absent.
    pub fn but_index(&self, but_id: u64) -> i32 {
        self.buttons
            .iter()
            .position(|b| b.id == but_id)
            .map(|i| i as i32)
            .unwrap_or(-1)
    }
    pub fn next_but(&self, but_id: u64) -> Option<&Button> {
        let i = self.but_index(but_id);
        if i < 0 {
            None
        } else {
            self.buttons.get(i as usize + 1)
        }
    }
    pub fn prev_but(&self, but_id: u64) -> Option<&Button> {
        let i = self.but_index(but_id);
        if i <= 0 {
            None
        } else {
            self.buttons.get(i as usize - 1)
        }
    }
    pub fn but(&self, but_id: u64) -> Option<&Button> {
        self.buttons.iter().find(|b| b.id == but_id)
    }
    pub fn but_mut(&mut self, but_id: u64) -> Option<&mut Button> {
        self.buttons.iter_mut().find(|b| b.id == but_id)
    }
    /// `block_new_button_group` + `button_group_add_but`.
    pub fn new_button_group(&mut self, flag: i32) {
        self.button_groups.push(ButtonGroup { buttons: Vec::new(), flag });
    }
    pub fn button_group_add_but(&mut self, but_id: u64) {
        if self.button_groups.is_empty() {
            self.new_button_group(0);
        }
        if let Some(group) = self.button_groups.last_mut() {
            group.buttons.push(but_id);
        }
    }
    pub fn button_group_replace_but_ptr(&mut self, old_id: u64, new_id: u64) {
        for group in &mut self.button_groups {
            for b in &mut group.buttons {
                if *b == old_id {
                    *b = new_id;
                }
            }
        }
    }
    /// `block_add_dynamic_listener`.
    pub fn add_dynamic_listener(&mut self, listener_func: u64) {
        self.dynamic_listeners.push(BlockDynamicListener { listener_func });
    }
    pub fn is_menu(&self, flag_menu: i32) -> bool {
        self.flag & flag_menu != 0
    }
    pub fn active_but(&self) -> Option<&Button> {
        self.buttons.iter().find(|b| b.active != 0)
    }
}

/// Region stand-in for coordinate transforms: window rect plus the
/// popup shadow margin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Region {
    pub winrct: RectI,
    pub shadow_margin: i32,
}

/// `fontscale`: points divided by aspect.
pub fn fontscale(points: f32, aspect: f32) -> f32 {
    if aspect != 0.0 {
        points / aspect
    } else {
        points
    }
}

/// Block<->region/window transforms. Upstream uses the block window
/// matrix; the stand-in model is the uniform `aspect` scale about
/// the region origin, which is the part these helpers expose.
pub fn block_to_region_fl(region: &Region, block: &Block, x: f32, y: f32) -> (f32, f32) {
    let _ = region;
    (x / block.aspect.max(f32::EPSILON), y / block.aspect.max(f32::EPSILON))
}
pub fn block_to_window_fl(region: &Region, block: &Block, x: f32, y: f32) -> (f32, f32) {
    let (rx, ry) = block_to_region_fl(region, block, x, y);
    (rx + region.winrct.xmin as f32, ry + region.winrct.ymin as f32)
}
pub fn block_to_window(region: &Region, block: &Block, x: i32, y: i32) -> (i32, i32) {
    let (fx, fy) = block_to_window_fl(region, block, x as f32, y as f32);
    (fx as i32, fy as i32)
}
pub fn window_to_block_fl(region: &Region, block: &Block, x: f32, y: f32) -> (f32, f32) {
    (
        (x - region.winrct.xmin as f32) * block.aspect,
        (y - region.winrct.ymin as f32) * block.aspect,
    )
}
pub fn window_to_block(region: &Region, block: &Block, x: i32, y: i32) -> (i32, i32) {
    let (fx, fy) = window_to_block_fl(region, block, x as f32, y as f32);
    (fx as i32, fy as i32)
}
pub fn block_to_window_scale(block: &Block) -> f32 {
    if block.aspect != 0.0 {
        1.0 / block.aspect
    } else {
        1.0
    }
}
pub fn block_to_region_rctf(region: &Region, block: &Block, src: &RectF) -> RectF {
    let (xmin, ymin) = block_to_region_fl(region, block, src.xmin, src.ymin);
    let (xmax, ymax) = block_to_region_fl(region, block, src.xmax, src.ymax);
    RectF::new(xmin, xmax, ymin, ymax)
}
pub fn block_to_window_rctf(region: &Region, block: &Block, src: &RectF) -> RectF {
    let (xmin, ymin) = block_to_window_fl(region, block, src.xmin, src.ymin);
    let (xmax, ymax) = block_to_window_fl(region, block, src.xmax, src.ymax);
    RectF::new(xmin, xmax, ymin, ymax)
}
pub fn window_to_block_rctf(region: &Region, block: &Block, src: &RectF) -> RectF {
    let (xmin, ymin) = window_to_block_fl(region, block, src.xmin, src.ymin);
    let (xmax, ymax) = window_to_block_fl(region, block, src.xmax, src.ymax);
    RectF::new(xmin, xmax, ymin, ymax)
}
pub fn window_to_region(region: &Region, x: i32, y: i32) -> (i32, i32) {
    (x - region.winrct.xmin, y - region.winrct.ymin)
}
pub fn region_to_window(region: &Region, x: i32, y: i32) -> (i32, i32) {
    (x + region.winrct.xmin, y + region.winrct.ymin)
}
pub fn window_to_region_rcti(region: &Region, src: &RectI) -> RectI {
    RectI {
        xmin: src.xmin - region.winrct.xmin,
        xmax: src.xmax - region.winrct.xmin,
        ymin: src.ymin - region.winrct.ymin,
        ymax: src.ymax - region.winrct.ymin,
    }
}
pub fn window_to_region_rctf(region: &Region, src: &RectF) -> RectF {
    RectF::new(
        src.xmin - region.winrct.xmin as f32,
        src.xmax - region.winrct.xmin as f32,
        src.ymin - region.winrct.ymin as f32,
        src.ymax - region.winrct.ymin as f32,
    )
}
/// `region_winrct_get_no_margin`.
pub fn region_winrct_no_margin(region: &Region) -> RectI {
    let m = region.shadow_margin;
    RectI {
        xmin: region.winrct.xmin + m,
        xmax: region.winrct.xmax - m,
        ymin: region.winrct.ymin + m,
        ymax: region.winrct.ymax - m,
    }
}
/// `button_to_pixelrect` / `rect_to_pixelrect` (region space).
pub fn rect_to_pixelrect(region: &Region, block: &Block, src: &RectF) -> RectI {
    let r = block_to_region_rctf(region, block, src);
    RectI {
        xmin: r.xmin as i32,
        xmax: r.xmax as i32,
        ymin: r.ymin as i32,
        ymax: r.ymax as i32,
    }
}
pub fn button_to_pixelrect(region: &Region, block: &Block, but: Option<&Button>) -> RectI {
    match but {
        Some(but) => rect_to_pixelrect(region, block, &but.rect),
        None => rect_to_pixelrect(region, block, &block.rect),
    }
}
/// `region_contains_point_px` (window coords, no-margin rect).
pub fn region_contains_point_px(region: &Region, xy: [i32; 2]) -> bool {
    let r = region_winrct_no_margin(region);
    xy[0] >= r.xmin && xy[0] < r.xmax && xy[1] >= r.ymin && xy[1] < r.ymax
}
pub fn region_contains_rect_px(region: &Region, rect: &RectI) -> bool {
    region_contains_point_px(region, [rect.xmin, rect.ymin])
        && region_contains_point_px(region, [rect.xmax - 1, rect.ymax - 1])
}

/// `hsvcircle_vals_from_pos`: (hue angle 0..1, saturation dist 0..1).
pub fn hsvcircle_vals_from_pos(rect: &RectI, mx: f32, my: f32) -> (f32, f32) {
    let centx = rect.cent_x_fl();
    let centy = rect.cent_y_fl();
    let radius = rect.size_x().min(rect.size_y()) as f32 / 2.0;
    let delta = [mx - centx, my - centy];
    let dist_sq = delta[0] * delta[0] + delta[1] * delta[1];
    let dist = if dist_sq < radius * radius && radius > 0.0 {
        dist_sq.sqrt() / radius
    } else {
        1.0
    };
    let rad = delta[0].atan2(delta[1]) / (2.0 * std::f32::consts::PI) + 0.5;
    (rad, dist)
}

/// `hsvcircle_pos_from_vals` (cubic saturation handled by caller
/// flag on the picker).
pub fn hsvcircle_pos_from_vals(
    use_color_cubic: bool,
    rect: &RectI,
    hsv: [f32; 3],
) -> (f32, f32) {
    let centx = rect.cent_x_fl();
    let centy = rect.cent_y_fl();
    let radius = rect.size_x().min(rect.size_y()) as f32 / 2.0;
    let ang = 2.0 * std::f32::consts::PI * hsv[0] + std::f32::consts::FRAC_PI_2;
    let mut sat = hsv[1];
    if use_color_cubic {
        sat = 1.0 - (1.0 - sat).cbrt();
    }
    (
        centx + ang.cos() * radius * sat,
        centy + ang.sin() * radius * sat,
    )
}

/// `hsvcube_pos_from_vals`: gradient type selects which two HSV
/// components map to x/y (SV, HS, HV style cubes).
pub fn hsvcube_pos_from_vals(gradient_type: &str, rect: &RectI, hsv: [f32; 3]) -> (f32, f32) {
    let (fx, fy) = match gradient_type {
        "GRAD_HS" => (hsv[0], hsv[1]),
        "GRAD_HV" => (hsv[0], hsv[2]),
        _ => (hsv[1], hsv[2]), // GRAD_SV default
    };
    (
        rect.xmin as f32 + fx * rect.size_x() as f32,
        rect.ymin as f32 + fy * rect.size_y() as f32,
    )
}

/// `KeyNavLock`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyNavLock {
    pub is_keynav: bool,
    pub event_xy: [i32; 2],
}

/// `PopupBlockCreate`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopupBlockCreate {
    pub has_create_func: bool,
    pub has_handle_create_func: bool,
    pub arg: u64,
    pub has_arg_free: bool,
    pub event_xy: [i32; 2],
    pub butregion: u64,
    pub but: u64,
}

/// `PopupBlockHandle`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopupBlockHandle {
    pub region: u64,
    pub towards_xy: [f32; 2],
    pub towardstime: f64,
    pub dotowards: bool,
    pub popup: bool,
    pub has_popup_func: bool,
    pub has_cancel_func: bool,
    pub popup_arg: u64,
    pub srna_owner: u64,
    pub popup_create_vars: PopupBlockCreate,
    pub can_refresh: bool,
    pub refresh: bool,
    pub scrolltimer: u64,
    pub scrolloffset: f32,
    pub scrollmin: f32,
    pub scrollmax: f32,
    pub keynav_state: KeyNavLock,
    pub popup_op: u64,
    pub ctx_area: u64,
    pub ctx_region: u64,
    pub ctx_region_popup: u64,
    pub menuretval: i32,
    pub retvalue: i32,
    pub retvec: [f32; 4],
    pub direction: i32,
    pub prev_block_rect: RectF,
    pub prev_butrct: RectF,
    pub prev_dir1: i16,
    pub prev_dir2: i16,
    pub prev_bounds_offset: [i32; 2],
    pub max_size_x: f32,
    pub max_size_y: f32,
    pub is_grab: bool,
    pub grab_xy_prev: [i32; 2],
    pub menu_idname: String,
    pub mmb_panning: bool,
    pub mmb_panning_last_y: i32,
    pub keep_open_timer: u64,
}

impl PopupBlockHandle {
    /// Clamp a proposed scroll offset to [scrollmin, scrollmax].
    pub fn clamp_scroll(&self, offset: f32) -> f32 {
        offset.clamp(self.scrollmin, self.scrollmax)
    }
}

/// `WidgetBaseParameters` (shader layout mirror).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WidgetBaseParameters {
    pub recti: RectF,
    pub rect: RectF,
    pub radi: f32,
    pub rad: f32,
    pub facxi: f32,
    pub facyi: f32,
    pub round_corners: [f32; 4],
    pub color_inner1: [f32; 4],
    pub color_inner2: [f32; 4],
    pub color_outline: [f32; 4],
    pub color_emboss: [f32; 4],
    pub color_tria: [f32; 4],
    pub tria1_center: [f32; 2],
    pub tria2_center: [f32; 2],
    pub tria1_size: f32,
    pub tria2_size: f32,
    pub shade_dir: f32,
    pub alpha_discard: f32,
    pub tria_type: f32,
    pub pad: [f32; 3],
}

/// Roundbox triangle kinds.
pub mod roundbox_tria {
    pub const NONE: i32 = 0;
    pub const ARROWS: i32 = 1;
    pub const SCROLL: i32 = 2;
    pub const MENU: i32 = 3;
    pub const CHECK: i32 = 4;
    pub const HOLD_ACTION_ARROW: i32 = 5;
    pub const DASH: i32 = 6;
    pub const MAX: i32 = 7;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuItemSeparatorType {
    #[default]
    None,
    Shortcut,
    Hint,
}

/// `RNACollectionSearch`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RnaCollectionSearch {
    pub target_ptr: RnaPointer,
    pub target_prop: u64,
    pub search_ptr: RnaPointer,
    pub search_prop: u64,
    pub item_search_prop: u64,
    pub search_but: u64,
    pub butstore: u64,
    pub butstore_block: u64,
}

/// One cross-file declaration from the header: name plus the source
/// file section it was declared under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decl {
    pub name: &'static str,
    pub owner: &'static str,
}

const fn decl(name: &'static str, owner: &'static str) -> Decl {
    Decl { name, owner }
}

/// Declaration catalog, grouped as in the header. Bodies live in the
/// owning files; this is the interface surface other files link
/// against.
pub const DECLARATIONS: &[Decl] = &[
    // interface.cc
    decl("fontscale", "interface.cc"),
    decl("button_to_pixelrect", "interface.cc"),
    decl("rect_to_pixelrect", "interface.cc"),
    decl("block_to_region_fl", "interface.cc"),
    decl("block_to_window_fl", "interface.cc"),
    decl("block_to_window", "interface.cc"),
    decl("block_to_region_rctf", "interface.cc"),
    decl("block_to_window_rctf", "interface.cc"),
    decl("block_to_window_scale", "interface.cc"),
    decl("window_to_block_fl", "interface.cc"),
    decl("window_to_block", "interface.cc"),
    decl("window_to_block_rctf", "interface.cc"),
    decl("window_to_region", "interface.cc"),
    decl("window_to_region_rcti", "interface.cc"),
    decl("window_to_region_rctf", "interface.cc"),
    decl("region_to_window", "interface.cc"),
    decl("region_winrct_get_no_margin", "interface.cc"),
    decl("block_add_dynamic_listener", "interface.cc"),
    decl("button_value_get", "interface.cc"),
    decl("button_value_set", "interface.cc"),
    decl("button_hsv_set", "interface.cc"),
    decl("button_v3_get", "interface.cc"),
    decl("button_v3_set", "interface.cc"),
    decl("button_v4_get", "interface.cc"),
    decl("button_v4_set", "interface.cc"),
    decl("hsvcircle_vals_from_pos", "interface_widgets.cc"),
    decl("hsvcircle_pos_from_vals", "interface_widgets.cc"),
    decl("hsvcube_pos_from_vals", "interface_widgets.cc"),
    decl("button_string_get_ex", "interface.cc"),
    decl("button_string_get", "interface.cc"),
    decl("button_string_get_dynamic", "interface.cc"),
    decl("button_convert_to_unit_alt_name", "interface.cc"),
    decl("button_string_set", "interface.cc"),
    decl("button_string_eval_number", "interface.cc"),
    decl("button_string_get_maxncpy", "interface.cc"),
    decl("button_active_string_clear_and_exit", "interface_handlers.cc"),
    decl("button_set_string_interactive", "interface_handlers.cc"),
    decl("button_drag_multi_edit_get", "interface.cc"),
    decl("button_placeholder_get", "interface.cc"),
    decl("button_edit_unit_hint_get", "interface_handlers.cc"),
    decl("def_but_icon", "interface.cc"),
    decl("def_but_icon_clear", "interface.cc"),
    decl("button_extra_operator_icons_free", "interface.cc"),
    decl("button_rna_menu_convert_to_panel_type", "interface.cc"),
    decl("button_rna_menu_convert_to_menu_type", "interface.cc"),
    decl("button_menu_draw_as_popover", "interface.cc"),
    decl("button_range_set_hard", "interface.cc"),
    decl("button_range_set_soft", "interface.cc"),
    decl("button_context_poll_operator", "interface.cc"),
    decl("button_context_poll_operator_ex", "interface.cc"),
    decl("button_update", "interface.cc"),
    decl("button_update_edited", "interface.cc"),
    decl("button_scale_type", "interface.cc"),
    decl("button_is_float", "interface.cc"),
    decl("button_is_bool", "interface.cc"),
    decl("button_is_unit", "interface.cc"),
    decl("button_is_compatible", "interface.cc"),
    decl("button_is_rna_valid", "interface.cc"),
    decl("button_supports_cycling", "interface.cc"),
    decl("button_is_pushed_ex", "interface.cc"),
    decl("button_is_pushed", "interface.cc"),
    decl("button_override_flag", "interface.cc"),
    decl("block_bounds_calc", "interface.cc"),
    decl("block_cm_display_get", "interface.cc"),
    decl("block_cm_to_display_space_v3", "interface.cc"),
    // regions: color picker / search / menu popup / popover / pie / popup
    decl("color_picker_rgb_to_hsv_compat", "regions/interface_region_color_picker.cc"),
    decl("color_picker_rgb_to_hsv", "regions/interface_region_color_picker.cc"),
    decl("color_picker_hsv_to_rgb", "regions/interface_region_color_picker.cc"),
    decl("button_is_color_gamma", "regions/interface_region_color_picker.cc"),
    decl("button_color_has_alpha", "regions/interface_region_color_picker.cc"),
    decl("scene_linear_to_perceptual_space", "regions/interface_region_color_picker.cc"),
    decl("perceptual_to_scene_linear_space", "regions/interface_region_color_picker.cc"),
    decl("block_func_COLOR", "regions/interface_region_color_picker.cc"),
    decl("block_colorpicker_create", "regions/interface_region_color_picker.cc"),
    decl("searchbox_create_generic", "regions/interface_region_search.cc"),
    decl("searchbox_create_operator", "regions/interface_region_search.cc"),
    decl("searchbox_create_menu", "regions/interface_region_search.cc"),
    decl("searchbox_inside", "regions/interface_region_search.cc"),
    decl("searchbox_find_index", "regions/interface_region_search.cc"),
    decl("searchbox_update", "regions/interface_region_search.cc"),
    decl("searchbox_autocomplete", "regions/interface_region_search.cc"),
    decl("searchbox_event", "regions/interface_region_search.cc"),
    decl("searchbox_apply", "regions/interface_region_search.cc"),
    decl("searchbox_free", "regions/interface_region_search.cc"),
    decl("button_search_refresh", "regions/interface_region_search.cc"),
    decl("button_menu_step", "regions/interface_region_menu_popup.cc"),
    decl("button_menu_step_poll", "regions/interface_region_menu_popup.cc"),
    decl("popup_menu_memory_get", "regions/interface_region_menu_popup.cc"),
    decl("popup_menu_memory_set", "regions/interface_region_menu_popup.cc"),
    decl("popup_block_refresh", "regions/interface_region_menu_popup.cc"),
    decl("popup_block_create", "regions/interface_region_menu_popup.cc"),
    decl("popup_menu_create", "regions/interface_region_menu_popup.cc"),
    decl("popover_panel_create", "regions/interface_region_popover.cc"),
    decl("pie_menu_level_create", "regions/interface_region_menu_pie.cc"),
    decl("popup_translate", "regions/interface_region_popup.cc"),
    decl("popup_block_free", "regions/interface_region_popup.cc"),
    decl("popup_block_scrolltest", "regions/interface_region_popup.cc"),
    // interface_panel.cc
    decl("handler_panel_region", "interface_panel.cc"),
    decl("draw_aligned_panel", "interface_panel.cc"),
    decl("draw_layout_panels_backdrop", "interface_panel.cc"),
    decl("panel_drag_collapse_handler_add", "interface_panel.cc"),
    decl("panel_tag_search_filter_match", "interface_panel.cc"),
    decl("layout_panel_toggle_open", "interface_panel.cc"),
    decl("layout_panel_header_under_mouse", "interface_panel.cc"),
    decl("layout_panel_popup_scroll_apply", "interface_panel.cc"),
    decl("draw_gradient", "interface_panel.cc"),
    decl("draw_rounded_corners_inverted", "interface_panel.cc"),
    decl("draw_but_TAB_outline", "interface_widgets.cc"),
    decl("draw_but_HISTOGRAM", "interface_widgets.cc"),
    decl("draw_but_WAVEFORM", "interface_widgets.cc"),
    decl("draw_but_VECTORSCOPE", "interface_widgets.cc"),
    decl("draw_but_COLORBAND", "interface_widgets.cc"),
    decl("draw_but_UNITVEC", "interface_widgets.cc"),
    decl("draw_but_CURVE", "interface_widgets.cc"),
    decl("draw_but_CURVEPROFILE", "interface_widgets.cc"),
    decl("draw_but_IMAGE", "interface_widgets.cc"),
    decl("draw_but_TRACKPREVIEW", "interface_widgets.cc"),
    // interface_undo.cc
    decl("textedit_undo_stack_create", "interface_undo.cc"),
    decl("textedit_undo_stack_destroy", "interface_undo.cc"),
    decl("textedit_undo_push", "interface_undo.cc"),
    decl("textedit_undo", "interface_undo.cc"),
    // interface_handlers.cc
    decl("but_handle_data_free", "interface_handlers.cc"),
    decl("handle_afterfunc_add_operator", "interface_handlers.cc"),
    decl("pan_to_scroll", "interface_handlers.cc"),
    decl("button_activate_event", "interface_handlers.cc"),
    decl("button_activate_over", "interface_handlers.cc"),
    decl("button_execute_begin", "interface_handlers.cc"),
    decl("button_execute_end", "interface_handlers.cc"),
    decl("button_active_free", "interface_handlers.cc"),
    decl("button_semi_modal_state_free", "interface_handlers.cc"),
    decl("button_update_view_for_active", "interface_handlers.cc"),
    decl("button_menu_direction", "interface_handlers.cc"),
    decl("button_text_password_hide", "interface_handlers.cc"),
    decl("button_find_select_in_enum", "interface_handlers.cc"),
    decl("button_is_editing", "interface_handlers.cc"),
    decl("block_calc_pie_segment", "interface_handlers.cc"),
    decl("button_add_shortcut", "interface_handlers.cc"),
    decl("button_clipboard_free", "interface_handlers.cc"),
    decl("button_rna_equals", "interface_handlers.cc"),
    decl("button_rna_equals_ex", "interface_handlers.cc"),
    decl("button_find_old", "interface_handlers.cc"),
    decl("button_find_new", "interface_handlers.cc"),
    decl("button_text_padding", "interface_handlers.cc"),
    decl("button_ime_reposition", "interface_handlers.cc"),
    decl("button_ime_data_get", "interface_handlers.cc"),
    // interface_widgets.cc
    decl("batch_roundbox_widget_get", "interface_widgets.cc"),
    decl("batch_roundbox_shadow_get", "interface_widgets.cc"),
    decl("draw_menu_back", "interface_widgets.cc"),
    decl("draw_popover_back", "interface_widgets.cc"),
    decl("draw_pie_center", "interface_widgets.cc"),
    decl("tooltip_get_theme", "interface_widgets.cc"),
    decl("draw_widget_menu_back_color", "interface_widgets.cc"),
    decl("draw_widget_menu_back", "interface_widgets.cc"),
    decl("draw_tooltip_background", "interface_widgets.cc"),
    decl("widget_color_hover", "interface_widgets.cc"),
    decl("draw_button", "interface_widgets.cc"),
    decl("draw_menu_item", "interface_widgets.cc"),
    decl("draw_preview_item", "interface_widgets.cc"),
    decl("draw_preview_item_stateless", "interface_widgets.cc"),
    // style / icons / resources
    decl("style_init", "interface_style.cc"),
    decl("icon_is_preview_deferred_loading", "interface_icons.cc"),
    decl("id_icon_get", "interface_icons.cc"),
    decl("event_icon_offset", "interface_icons_event.cc"),
    decl("icon_draw_rect_input", "interface_icons_event.cc"),
    decl("resources_init", "resources.cc"),
    decl("resources_free", "resources.cc"),
    // layout / button group / drag / align / anim
    decl("layout_add_but", "interface_layout.cc"),
    decl("layout_remove_but", "interface_layout.cc"),
    decl("layout_replace_but_ptr", "interface_layout.cc"),
    decl("button_configure_search", "interface_layout.cc"),
    decl("layout_list_set_labels_active", "interface_layout.cc"),
    decl("item_menutype_func", "interface_layout.cc"),
    decl("item_paneltype_func", "interface_layout.cc"),
    decl("block_new_button_group", "interface_button_group.cc"),
    decl("button_group_add_but", "interface_button_group.cc"),
    decl("button_group_replace_but_ptr", "interface_button_group.cc"),
    decl("button_drag_free", "interface_drag.cc"),
    decl("button_drag_is_draggable", "interface_drag.cc"),
    decl("button_drag_start", "interface_drag.cc"),
    decl("button_can_align", "interface_align.cc"),
    decl("button_align_opposite_to_area_align_get", "interface_align.cc"),
    decl("block_align_calc", "interface_align.cc"),
    decl("button_anim_flag", "interface_anim.cc"),
    decl("button_anim_copy_driver", "interface_anim.cc"),
    decl("button_anim_paste_driver", "interface_anim.cc"),
    decl("button_anim_expression_get", "interface_anim.cc"),
    decl("button_anim_expression_set", "interface_anim.cc"),
    decl("button_anim_expression_create", "interface_anim.cc"),
    decl("button_anim_autokey", "interface_anim.cc"),
    decl("button_anim_decorate_cb", "interface_anim.cc"),
    decl("button_anim_decorate_update_from_flag", "interface_anim.cc"),
    decl("button_anim_decorate_pushed_state", "interface_anim.cc"),
    // interface_query.cc
    decl("button_is_editable", "interface_query.cc"),
    decl("button_is_editable_as_text", "interface_query.cc"),
    decl("button_is_toggle", "interface_query.cc"),
    decl("button_is_interactive_ex", "interface_query.cc"),
    decl("button_is_interactive", "interface_query.cc"),
    decl("button_is_popover_once_compat", "interface_query.cc"),
    decl("button_has_array_value", "interface_query.cc"),
    decl("button_icon", "interface_query.cc"),
    decl("button_pie_dir", "interface_query.cc"),
    decl("button_is_cursor_warp", "interface_query.cc"),
    decl("button_contains_pt", "interface_query.cc"),
    decl("button_contains_rect", "interface_query.cc"),
    decl("but_contains_point_px_icon", "interface_query.cc"),
    decl("button_contains_point_px", "interface_query.cc"),
    decl("listbox_find_mouse_over", "interface_query.cc"),
    decl("listrow_find_mouse_over", "interface_query.cc"),
    decl("listrow_find_index", "interface_query.cc"),
    decl("view_item_find_mouse_over", "interface_query.cc"),
    decl("view_item_find_active", "interface_query.cc"),
    decl("view_item_find_search_highlight", "interface_query.cc"),
    decl("button_find_mouse_over_ex", "interface_query.cc"),
    decl("button_find_rect_over", "interface_query.cc"),
    decl("listbox_find_mouse_over_ex", "interface_query.cc"),
    decl("but_contains_password", "interface_query.cc"),
    decl("button_drawstr_without_sep_char", "interface_query.cc"),
    decl("button_drawstr_len_without_sep_char", "interface_query.cc"),
    decl("button_tip_len_only_first_line", "interface_query.cc"),
    decl("button_prev", "interface_query.cc"),
    decl("button_next", "interface_query.cc"),
    decl("button_first", "interface_query.cc"),
    decl("button_last", "interface_query.cc"),
    decl("button_opens_link", "interface_query.cc"),
    decl("button_get_link", "interface_query.cc"),
    decl("button_draw_as_link", "interface_query.cc"),
    decl("block_active_but_get", "interface_query.cc"),
    decl("block_is_menu", "interface_query.cc"),
    decl("block_is_popover", "interface_query.cc"),
    decl("block_is_pie_menu", "interface_query.cc"),
    decl("block_is_popup_any", "interface_query.cc"),
    decl("block_find_mouse_over_ex", "interface_query.cc"),
    decl("block_find_mouse_over", "interface_query.cc"),
    decl("region_find_first_but_test_flag", "interface_query.cc"),
    decl("region_find_active_but", "interface_query.cc"),
    decl("region_contains_point_px", "interface_query.cc"),
    decl("region_contains_rect_px", "interface_query.cc"),
    decl("screen_region_find_mouse_over_ex", "interface_query.cc"),
    decl("screen_region_find_mouse_over", "interface_query.cc"),
    // context menu / eyedroppers / ops color / templates
    decl("popup_context_menu_for_button", "interface_context_menu.cc"),
    decl("popup_context_menu_for_panel", "interface_context_menu.cc"),
    decl("eyedropper_modal_keymap", "eyedroppers/interface_eyedropper.cc"),
    decl("eyedropper_colorband_modal_keymap", "eyedroppers/interface_eyedropper.cc"),
    decl("UI_OT_eyedropper_color", "eyedroppers/eyedropper_color.cc"),
    decl("UI_OT_eyedropper_colorramp", "eyedroppers/interface_eyedropper_colorband.cc"),
    decl("UI_OT_eyedropper_colorramp_point", "eyedroppers/interface_eyedropper_colorband.cc"),
    decl("UI_OT_eyedropper_bone", "eyedroppers/interface_eyedropper_bone.cc"),
    decl("UI_OT_eyedropper_id", "eyedroppers/interface_eyedropper_datablock.cc"),
    decl("UI_OT_eyedropper_depth", "eyedroppers/interface_eyedropper_depth.cc"),
    decl("UI_OT_eyedropper_driver", "eyedroppers/interface_eyedropper_driver.cc"),
    decl("UI_OT_eyedropper_grease_pencil_color", "eyedroppers/interface_eyedropper_grease_pencil_colorr.cc"),
    decl("UI_MT_color_space_select", "interface_ops_color.cc"),
    decl("asset_shelf_idname_from_button_context", "templates/interface_template_asset_shelf_popover.cc"),
    decl("rna_collection_search_update_fn", "interface_layout.cc"),
    decl("jump_to_target_button_poll", "interface_ops.cc"),
    decl("interface_tag_script_reload_queries", "interface_query.cc"),
    // views
    decl("block_free_views", "views/interface_view.cc"),
    decl("block_views_end", "views/interface_view.cc"),
    decl("block_view_persistent_active_item_apply", "views/interface_view.cc"),
    decl("region_active_item_state_region", "views/interface_view.cc"),
    decl("block_view_persistent_state_restore", "views/interface_view.cc"),
    decl("block_views_listen", "views/interface_view.cc"),
    decl("block_views_draw_overlays", "views/interface_view.cc"),
    decl("block_view_find_matching_in_old_block", "views/interface_view.cc"),
    decl("block_view_find_matching_view_item_but_in_old_block", "views/interface_view.cc"),
    decl("view_item_swap_button_pointers", "views/abstract_view_item.cc"),
    decl("UI_UL_cache_file_layers", "views/interface_templates.cc"),
    decl("template_id_liboverride_hierarchy_make", "views/interface_templates.cc"),
    decl("get_property_drivers", "interface_anim.cc"),
    decl("paste_property_drivers", "interface_anim.cc"),
    decl("panel_region_width_set", "interface_panel.cc"),
    decl("region_panels_sort_for_search_filter_visibility_change", "interface_panel.cc"),
    decl("template_id_menu", "templates/interface_templates.cc"),
];

/// Look up a declaration's owning file.
pub fn declaration_owner(name: &str) -> Option<&'static str> {
    DECLARATIONS.iter().find(|d| d.name == name).map(|d| d.owner)
}

/// Declarations owned by one source file.
pub fn declarations_of(owner: &str) -> Vec<&'static str> {
    DECLARATIONS
        .iter()
        .filter(|d| d.owner == owner)
        .map(|d| d.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radial_tables() {
        assert_eq!(RadialDirection::N.next(), RadialDirection::Ne);
        assert_eq!(RadialDirection::N.prev(), RadialDirection::Nw);
        assert_eq!(RadialDirection::E.numpad(), 6);
        assert_eq!(RadialDirection::S.angle_deg(), 270);
        assert!(RadialDirection::Ne.is_diagonal());
        assert_eq!(RADIAL_DIR_ORDER[0], RadialDirection::W);
    }

    #[test]
    fn bitbut_math() {
        assert!(bitbut_test(0b1010, 1));
        assert_eq!(bitbut_value_toggled(0b1010, 1), 0b1000);
        assert_eq!(bitbut_row(2, 4), 0b11100);
        assert_eq!(bitbut_row(0, 31), 0xFFFF_FFFF);
    }

    #[test]
    fn block_navigation() {
        let mut block = Block::new(1, "test");
        for id in [10, 11, 12] {
            block.buttons.push(Button::new(id, "But"));
        }
        assert_eq!(block.but_index(11), 1);
        assert_eq!(block.next_but(11).map(|b| b.id), Some(12));
        assert_eq!(block.prev_but(10), None);
        assert!(block.remove_but(11));
        assert_eq!(block.last_but().map(|b| b.id), Some(12));
        block.new_button_group(0);
        block.button_group_add_but(10);
        block.button_group_replace_but_ptr(10, 99);
        assert_eq!(block.button_groups[0].buttons, [99]);
    }

    #[test]
    fn transforms_round_trip() {
        let region = Region {
            winrct: RectI { xmin: 100, xmax: 500, ymin: 50, ymax: 450 },
            shadow_margin: 10,
        };
        let mut block = Block::new(1, "b");
        block.aspect = 2.0;
        let (wx, wy) = block_to_window_fl(&region, &block, 40.0, 60.0);
        assert_eq!((wx, wy), (120.0, 80.0));
        assert_eq!(window_to_block_fl(&region, &block, wx, wy), (40.0, 60.0));
        assert!(region_contains_point_px(&region, [200, 200]));
        assert!(!region_contains_point_px(&region, [105, 200]));
    }

    #[test]
    fn hsv_circle_round_trip() {
        let rect = RectI { xmin: 0, xmax: 100, ymin: 0, ymax: 100 };
        let (x, y) = hsvcircle_pos_from_vals(false, &rect, [0.25, 0.5, 1.0]);
        let (hue, sat) = hsvcircle_vals_from_pos(&rect, x, y);
        assert!((hue - 0.25).abs() < 0.01, "{hue}");
        assert!((sat - 0.5).abs() < 0.01, "{sat}");
    }

    #[test]
    fn declaration_catalog() {
        assert_eq!(declaration_owner("pan_to_scroll"), Some("interface_handlers.cc"));
        assert!(declarations_of("interface_icons.cc").contains(&"id_icon_get"));
        assert!(DECLARATIONS.len() > 200);
    }
}
