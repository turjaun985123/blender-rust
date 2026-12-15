//! Core interface: blocks and buttons — coordinate transforms,
//! block bounds, old-block button matching, shortcut/extra-icon
//! handling, value get/set and string formatting/parsing, ranges,
//! button construction (`uiDefBut*` family), autocomplete, preview
//! tiles, context store, labels/tooltips and init/exit.
//!
//! RNA, layout, font and GPU execution are stand-ins: buttons and
//! blocks are owned values, RNA properties are resolved snapshots,
//! and side effects (draw, callbacks, message subscription) are
//! recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface.cc";
pub const ORIGINAL_LINES: u32 = 7093;
pub const STATUS: &str = "written-partial: live RNA/layout/font/GPU execution, menu/panel type drawing and handler state transfer recorded as actions; full def_but_rna enum/menu construction summarized";

use std::collections::HashMap;

pub const UI_UNIT_X: f32 = 20.0;
pub const UI_UNIT_Y: f32 = 20.0;
pub const UI_PRECISION_FLOAT_MAX: i32 = 6;
pub const UI_PRECISION_FLOAT_SCALE: f32 = 0.01;
pub const SEP_CHAR: char = '\x1f';
pub const ICON_NONE: i32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RectF {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}
impl RectF {
    pub fn new(xmin: f32, ymin: f32, xmax: f32, ymax: f32) -> Self {
        Self { xmin, ymin, xmax, ymax }
    }
    pub fn width(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn height(&self) -> f32 {
        self.ymax - self.ymin
    }
    pub fn translate(&mut self, x: f32, y: f32) {
        self.xmin += x;
        self.xmax += x;
        self.ymin += y;
        self.ymax += y;
    }
    pub fn union(&self, other: &RectF) -> RectF {
        RectF::new(
            self.xmin.min(other.xmin),
            self.ymin.min(other.ymin),
            self.xmax.max(other.xmax),
            self.ymax.max(other.ymax),
        )
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RectI {
    pub xmin: i32,
    pub ymin: i32,
    pub xmax: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn width(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn height(&self) -> i32 {
        self.ymax - self.ymin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonType {
    But,
    ButToggle,
    Toggle,
    ToggleN,
    IconToggle,
    IconToggleN,
    Checkbox,
    CheckboxN,
    Tab,
    Row,
    Label,
    Image,
    Sepr,
    SeprLine,
    SeprSpacer,
    Roundbox,
    ListBox,
    ListRow,
    Progress,
    Text,
    TextBox,
    Num,
    NumSlider,
    SearchMenu,
    PreviewTile,
    ViewItem,
    Menu,
    ButMenu,
    Block,
    PullDown,
    Color,
    Decorator,
    Alert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbossType {
    Normal,
    None,
    NoneOrStatus,
    Pulldown,
    RadialMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerType {
    None,
    Char,
    Short,
    Int,
    Float,
    Function,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyType {
    Boolean,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertySubType {
    None,
    Percentage,
    Factor,
    Angle,
    Time,
    Color,
    FilePath,
    DirPath,
    Other,
}

/// Unit types (`PROP_UNIT_*` subset).
pub mod unit_type {
    pub const NONE: i32 = 0;
    pub const LENGTH: i32 = 1;
    pub const AREA: i32 = 2;
    pub const VOLUME: i32 = 3;
    pub const ROTATION: i32 = 4;
    pub const TIME: i32 = 5;
    pub const VELOCITY: i32 = 6;
}

pub mod but_flag {
    pub const HIDDEN: u64 = 1 << 0;
    pub const DISABLED: u64 = 1 << 1;
    pub const ACTIVE_DEFAULT: u64 = 1 << 2;
    pub const HAS_ICON: u64 = 1 << 3;
    pub const ICON_PREVIEW: u64 = 1 << 4;
    pub const HAS_SEP_CHAR: u64 = 1 << 5;
    pub const ANIMATED: u64 = 1 << 6;
    pub const ANIMATED_KEY: u64 = 1 << 7;
    pub const DRIVEN: u64 = 1 << 8;
    pub const OVERRIDDEN: u64 = 1 << 9;
    pub const SCROLLED: u64 = 1 << 10;
    pub const NO_UTF8: u64 = 1 << 11;
    pub const TEXT_LEFT: u64 = 1 << 12;
}

pub mod block_flag {
    pub const LOOP: u32 = 1 << 0;
    pub const KEEP_OPEN: u32 = 1 << 1;
    pub const POPOVER: u32 = 1 << 2;
    pub const PIE_MENU: u32 = 1 << 3;
    pub const POPUP: u32 = 1 << 4;
    pub const CLIP_EVENTS: u32 = 1 << 5;
    pub const SEARCH_ONLY: u32 = 1 << 6;
    pub const NO_WIN_CLIP: u32 = 1 << 7;
}

/// Scene unit settings relevant to buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitSettings {
    /// `USER_UNIT_*`: 0 none, 1 metric, 2 imperial.
    pub system: i32,
    /// Rotation display: degrees or radians.
    pub rotation_radians: bool,
}
impl Default for UnitSettings {
    fn default() -> Self {
        Self { system: 1, rotation_radians: false }
    }
}

/// Resolved RNA property snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct RnaProperty {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub property_type: PropertyType,
    pub subtype: PropertySubType,
    pub unit_type: i32,
    pub is_array: bool,
    pub array_length: usize,
    pub editable: bool,
    pub is_idprop: bool,
    pub hard_range: (f64, f64),
    pub ui_range: (f64, f64),
    pub step: f64,
    pub precision: f64,
    pub default_value: f64,
    pub scale_type: PropertyScaleType,
    pub enum_items: Vec<EnumItem>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyScaleType {
    Linear,
    Logarithmic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub icon: i32,
}

/// Extra operator icon on a button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonExtraOpIcon {
    pub operator: String,
    pub icon: i32,
    pub predefined: Option<PredefinedExtraOpIconType>,
    pub visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredefinedExtraOpIconType {
    Clear,
    SearchUnlink,
    SearchEyedropper,
    BoneEyedropper,
}

/// Recorded side effects.
#[derive(Debug, Clone, PartialEq)]
pub enum UiAction {
    DrawButton(usize),
    ExecuteButton(usize),
    SubscribeMessages(String),
    FreeButton(String),
    PostLayoutCallback(String),
    TagRedraw,
    UndoPush(String),
}

/// A button (`Button` + type-specific fields flattened).
#[derive(Debug, Clone)]
pub struct Button {
    pub button_type: ButtonType,
    pub rect: RectF,
    pub draw_string: String,
    pub tip: String,
    pub icon: i32,
    pub flag: u64,
    pub draw_flag: u32,
    pub drag_flag: u32,
    pub emboss: EmbossType,
    pub retval: i32,
    pub align_nr: i32,
    pub pointer_type: PointerType,
    /// Direct value for poin buttons; `None` = null poin.
    pub poin_value: Option<f64>,
    pub poin_string: Option<String>,
    /// Edit value overriding the real value while dragging/typing.
    pub edit_value: Option<f64>,
    pub rna_data: Option<u64>,
    pub rna_property: Option<RnaProperty>,
    pub rna_index: i32,
    pub rna_values: Vec<f64>,
    pub operator: Option<String>,
    pub operator_props: Vec<(String, String)>,
    pub menu_type: Option<String>,
    pub panel_type: Option<String>,
    pub hard_min: f32,
    pub hard_max: f32,
    pub soft_min: f32,
    pub soft_max: f32,
    pub precision: f32,
    pub step_size: f32,
    pub unit_type_override: Option<i32>,
    pub extra_icons: Vec<ButtonExtraOpIcon>,
    pub context: HashMap<String, ContextValue>,
    pub placeholder: String,
    pub disabled_hint: String,
    pub color: [u8; 4],
    pub icon_scale: f32,
    pub indicator_number: i32,
    pub indicator_string: String,
    pub label_alpha: f32,
    pub search_preview_grid: (i32, i32),
    pub hold_arg: Option<String>,
    pub menu_disable_hover_open: bool,
    pub is_palette_color: bool,
    pub has_menu_step: bool,
    pub shortcut: Option<String>,
    pub key_accel: Option<char>,
    pub pie_direction: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ContextValue {
    Pointer(u64),
    Int(i64),
    String(String),
}

impl Button {
    pub fn new(button_type: ButtonType, rect: RectF, draw_string: &str) -> Self {
        Self {
            button_type,
            rect,
            draw_string: draw_string.to_string(),
            tip: String::new(),
            icon: ICON_NONE,
            flag: 0,
            draw_flag: 0,
            drag_flag: 0,
            emboss: EmbossType::Normal,
            retval: 0,
            align_nr: 0,
            pointer_type: PointerType::None,
            poin_value: None,
            poin_string: None,
            edit_value: None,
            rna_data: None,
            rna_property: None,
            rna_index: -1,
            rna_values: Vec::new(),
            operator: None,
            operator_props: Vec::new(),
            menu_type: None,
            panel_type: None,
            hard_min: 0.0,
            hard_max: 0.0,
            soft_min: 0.0,
            soft_max: 0.0,
            precision: -1.0,
            step_size: 1.0,
            unit_type_override: None,
            extra_icons: Vec::new(),
            context: HashMap::new(),
            placeholder: String::new(),
            disabled_hint: String::new(),
            color: [0; 4],
            icon_scale: 1.0,
            indicator_number: 0,
            indicator_string: String::new(),
            label_alpha: 1.0,
            search_preview_grid: (0, 0),
            hold_arg: None,
            menu_disable_hover_open: false,
            is_palette_color: false,
            has_menu_step: false,
            shortcut: None,
            key_accel: None,
            pie_direction: None,
        }
    }
    pub fn flag_is_set(&self, f: u64) -> bool {
        self.flag & f != 0
    }
}

/// A block of buttons (`Block`).
#[derive(Debug, Clone)]
pub struct Block {
    pub name: String,
    pub buttons: Vec<Button>,
    pub rect: RectF,
    pub flag: u32,
    pub emboss: EmbossType,
    pub theme_style: u8,
    /// Window matrix (column-major 4x4, relevant entries used).
    pub winmat: [[f32; 4]; 4],
    pub aspect: f32,
    pub panel_offset: Option<(f32, f32)>,
    pub unit: UnitSettings,
    pub direction: u8,
    pub lock_string: Option<String>,
    pub active_operator: Option<String>,
    pub bounds_type: BoundsType,
    pub bounds_offset: [i32; 2],
    pub align_begin: Option<usize>,
    pub post_layout_callbacks: Vec<String>,
    pub actions: Vec<UiAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundsType {
    Normal,
    Text,
    Popup,
    Menu,
    Centered,
    Explicit,
}

impl Block {
    pub fn new(name: &str, emboss: EmbossType) -> Self {
        Self {
            name: name.to_string(),
            buttons: Vec::new(),
            rect: RectF::default(),
            flag: 0,
            emboss,
            theme_style: 0,
            winmat: [[0.0; 4]; 4],
            aspect: 1.0,
            panel_offset: None,
            unit: UnitSettings::default(),
            direction: 0,
            lock_string: None,
            active_operator: None,
            bounds_type: BoundsType::Normal,
            bounds_offset: [0, 0],
            align_begin: None,
            post_layout_callbacks: Vec::new(),
            actions: Vec::new(),
        }
    }
    pub fn but_index(&self, index: usize) -> Option<usize> {
        (index < self.buttons.len()).then_some(index)
    }
    pub fn next_but(&self, index: usize) -> Option<usize> {
        (index + 1 < self.buttons.len()).then_some(index + 1)
    }
    pub fn prev_but(&self, index: usize) -> Option<usize> {
        index.checked_sub(1)
    }
    pub fn remove_but(&mut self, index: usize) -> Option<Button> {
        (index < self.buttons.len()).then(|| self.buttons.remove(index))
    }
    pub fn first_but(&self) -> Option<&Button> {
        self.buttons.first()
    }
    pub fn last_but(&self) -> Option<&Button> {
        self.buttons.last()
    }
}

/// Region stand-in.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub winrct: RectI,
    pub winx: i32,
    pub winy: i32,
    pub visible: bool,
    pub view_scale_x: f32,
}

pub fn but_is_unit_radians_ex(unit: &UnitSettings, unit_ty: i32) -> bool {
    unit.rotation_radians && unit_ty == unit_type::ROTATION
}
pub fn button_unit_type_get(but: &Button) -> i32 {
    but.unit_type_override
        .unwrap_or_else(|| but.rna_property.as_ref().map(|p| p.unit_type).unwrap_or(unit_type::NONE))
}
pub fn but_is_unit_radians(block: &Block, but: &Button) -> bool {
    but_is_unit_radians_ex(&block.unit, button_unit_type_get(but))
}

/* Window matrix transforms */

pub fn block_to_region_fl(region: &Region, block: &Block, x: f32, y: f32) -> (f32, f32) {
    let getsizex = (region.winrct.width() + 1) as f32;
    let getsizey = (region.winrct.height() + 1) as f32;
    let (mut gx, mut gy) = (x, y);
    if let Some((ofsx, ofsy)) = block.panel_offset {
        gx += ofsx;
        gy += ofsy;
    }
    (
        getsizex * (0.5 + 0.5 * (gx * block.winmat[0][0] + gy * block.winmat[1][0] + block.winmat[3][0])),
        getsizey * (0.5 + 0.5 * (gx * block.winmat[0][1] + gy * block.winmat[1][1] + block.winmat[3][1])),
    )
}
pub fn block_to_window_fl(region: &Region, block: &Block, x: f32, y: f32) -> (f32, f32) {
    let (x, y) = block_to_region_fl(region, block, x, y);
    (x + region.winrct.xmin as f32, y + region.winrct.ymin as f32)
}
pub fn block_to_window(region: &Region, block: &Block, x: i32, y: i32) -> (i32, i32) {
    let (fx, fy) = block_to_window_fl(region, block, x as f32, y as f32);
    (fx.round() as i32, fy.round() as i32)
}
pub fn block_to_region_rctf(region: &Region, block: &Block, src: &RectF) -> RectF {
    let (xmin, ymin) = block_to_region_fl(region, block, src.xmin, src.ymin);
    let (xmax, ymax) = block_to_region_fl(region, block, src.xmax, src.ymax);
    RectF::new(xmin, ymin, xmax, ymax)
}
pub fn block_to_window_rctf(region: &Region, block: &Block, src: &RectF) -> RectF {
    let (xmin, ymin) = block_to_window_fl(region, block, src.xmin, src.ymin);
    let (xmax, ymax) = block_to_window_fl(region, block, src.xmax, src.ymax);
    RectF::new(xmin, ymin, xmax, ymax)
}
pub fn block_to_window_scale(region: &Region, block: &Block) -> f32 {
    let (_, min_y) = block_to_window_fl(region, block, 0.0, 0.0);
    let (_, max_y) = block_to_window_fl(region, block, 0.0, 1.0);
    max_y - min_y
}
pub fn window_to_block_fl(region: &Region, block: &Block, x: f32, y: f32) -> (f32, f32) {
    let getsizex = (region.winrct.width() + 1) as f32;
    let getsizey = (region.winrct.height() + 1) as f32;
    let a = 0.5 * getsizex * block.winmat[0][0];
    let b = 0.5 * getsizex * block.winmat[1][0];
    let c = 0.5 * getsizex * (1.0 + block.winmat[3][0]);
    let d = 0.5 * getsizey * block.winmat[0][1];
    let e = 0.5 * getsizey * block.winmat[1][1];
    let f = 0.5 * getsizey * (1.0 + block.winmat[3][1]);
    let px = x - region.winrct.xmin as f32;
    let py = y - region.winrct.ymin as f32;
    let by = (a * (py - f) + d * (c - px)) / (a * e - d * b);
    let bx = (px - b * by - c) / a;
    match block.panel_offset {
        Some((ofsx, ofsy)) => (bx - ofsx, by - ofsy),
        None => (bx, by),
    }
}
pub fn window_to_block_rctf(region: &Region, block: &Block, src: &RectF) -> RectF {
    let (xmin, ymin) = window_to_block_fl(region, block, src.xmin, src.ymin);
    let (xmax, ymax) = window_to_block_fl(region, block, src.xmax, src.ymax);
    RectF::new(xmin, ymin, xmax, ymax)
}
pub fn window_to_block(region: &Region, block: &Block, x: i32, y: i32) -> (i32, i32) {
    let (fx, fy) = window_to_block_fl(region, block, x as f32, y as f32);
    (fx.round() as i32, fy.round() as i32)
}
pub fn window_to_region(region: &Region, x: i32, y: i32) -> (i32, i32) {
    (x - region.winrct.xmin, y - region.winrct.ymin)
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
        src.ymin - region.winrct.ymin as f32,
        src.xmax - region.winrct.xmin as f32,
        src.ymax - region.winrct.ymin as f32,
    )
}
pub fn region_to_window(region: &Region, x: i32, y: i32) -> (i32, i32) {
    (x + region.winrct.xmin, y + region.winrct.ymin)
}

/// Aspect from projection: `2 / |winx * winmat[0][0]|`.
pub fn update_window_matrix(block: &mut Block, region: Option<&Region>, window_size: [i32; 2], projection: [[f32; 4]; 4]) {
    block.winmat = projection;
    let winx = match region {
        Some(r) if r.visible => r.winx,
        _ => window_size[0],
    };
    block.aspect = 2.0 / (winx as f32 * block.winmat[0][0]).abs();
}

/// Loop (popup) blocks report their own rect, offset to window.
pub fn region_winrct_get_no_margin(region: &Region, block: Option<&Block>) -> RectI {
    if let Some(block) = block {
        if block.flag & block_flag::LOOP != 0 && block.flag & block_flag::PIE_MENU == 0 {
            return RectI {
                xmin: block.rect.xmin.floor() as i32 + region.winrct.xmin,
                ymin: block.rect.ymin.floor() as i32 + region.winrct.ymin,
                xmax: block.rect.xmax.floor() as i32 + region.winrct.xmin,
                ymax: block.rect.ymax.floor() as i32 + region.winrct.ymin,
            };
        }
    }
    region.winrct
}

pub fn block_translate(block: &mut Block, x: f32, y: f32) {
    for but in &mut block.buttons {
        but.rect.translate(x, y);
    }
    block.rect.translate(x, y);
}

pub fn but_is_row_alignment_group(left: &Button, right: &Button) -> bool {
    left.align_nr != 0 && left.align_nr == right.align_nr && left.rect.xmin < right.rect.xmin
}

/// Flexible spacers distribute leftover region width across
/// segments; returns per-button x offsets applied.
pub fn update_flexible_spacing(region: &Region, block: &mut Block, ui_scale: f32) -> Vec<f32> {
    let spacers: Vec<usize> = block
        .buttons
        .iter()
        .enumerate()
        .filter(|(_, b)| b.button_type == ButtonType::SeprSpacer)
        .map(|(i, _)| i)
        .collect();
    let mut offsets = vec![0.0; block.buttons.len()];
    if spacers.is_empty() || block.buttons.is_empty() {
        return offsets;
    }
    let buttons_width = (block.buttons.last().unwrap().rect.xmax + 8.0 * ui_scale).ceil();
    let region_width = region.winx as f32;
    if region_width <= buttons_width {
        return offsets;
    }
    let spacer_pos: Vec<f32> = spacers
        .iter()
        .map(|&i| block.buttons[i].rect.xmax + 8.0 * ui_scale)
        .collect();
    let segment_width = region_width / spacers.len() as f32;
    let mut offset = 0.0f32;
    let mut remaining = region_width - buttons_width;
    let mut spacer_i = 0usize;
    for (i, but) in block.buttons.iter_mut().enumerate() {
        let shift = (offset / region.view_scale_x.max(f32::EPSILON)).floor();
        but.rect.translate(shift, 0.0);
        offsets[i] = shift;
        if but.button_type == ButtonType::SeprSpacer {
            let overlap = if spacer_i == spacers.len() - 1 {
                buttons_width - spacer_pos[spacer_i]
            } else {
                (spacer_pos[spacer_i + 1] - spacer_pos[spacer_i]) / 2.0
            };
            let segment_end = segment_width * (spacer_i + 1) as f32;
            let spacer_end = segment_end - overlap;
            let spacer_sta = spacer_pos[spacer_i] + offset;
            if spacer_end > spacer_sta {
                let step = remaining.min(spacer_end - spacer_sta);
                remaining -= step;
                offset += step;
            }
            spacer_i += 1;
        }
    }
    block_bounds_calc(block);
    offsets
}

/* Block bounds */

/// Text bounds: width from longest draw string (char-width model),
/// height from button rows.
pub fn block_bounds_calc_text(block: &mut Block, offset: f32, char_width: f32) {
    if block.buttons.is_empty() {
        return;
    }
    let mut rect = block.buttons[0].rect;
    for but in &block.buttons {
        rect = rect.union(&but.rect);
        let text_w = but.draw_string.chars().count() as f32 * char_width + offset;
        rect.xmax = rect.xmax.max(but.rect.xmin + text_w);
    }
    block.rect = rect;
}

pub fn block_bounds_calc(block: &mut Block) {
    if block.buttons.is_empty() {
        block.rect = RectF::default();
        return;
    }
    let mut rect = block.buttons[0].rect;
    for but in &block.buttons[1..] {
        rect = rect.union(&but.rect);
    }
    block.rect = rect;
}

/// Center block rect in the window, clamped inside.
pub fn block_bounds_calc_centered(window_size: [i32; 2], block: &mut Block) {
    let (w, h) = (block.rect.width(), block.rect.height());
    let x = ((window_size[0] as f32 - w) * 0.5).max(0.0);
    let y = ((window_size[1] as f32 - h) * 0.5).max(0.0);
    let dx = x - block.rect.xmin;
    let dy = y - block.rect.ymin;
    block_translate(block, dx, dy);
}

/// Pie block: square bounds around the center, radius from the
/// farthest button.
pub fn block_bounds_calc_centered_pie(block: &mut Block) {
    if block.buttons.is_empty() {
        return;
    }
    let center = (
        (block.rect.xmin + block.rect.xmax) * 0.5,
        (block.rect.ymin + block.rect.ymax) * 0.5,
    );
    let radius = block
        .buttons
        .iter()
        .map(|b| {
            let cx = (b.rect.xmin + b.rect.xmax) * 0.5 - center.0;
            let cy = (b.rect.ymin + b.rect.ymax) * 0.5 - center.1;
            (cx * cx + cy * cy).sqrt() + b.rect.width().max(b.rect.height()) * 0.5
        })
        .fold(0.0f32, f32::max);
    block.rect = RectF::new(center.0 - radius, center.1 - radius, center.0 + radius, center.1 + radius);
}

/// Popup bounds: grow by `addval`, keep inside window with margin,
/// flipping direction when it would overflow.
pub fn block_bounds_calc_popup(block: &mut Block, window_size: [i32; 2], margin: f32) {
    block_bounds_calc(block);
    let mut dx = 0.0;
    let mut dy = 0.0;
    if block.rect.xmax > window_size[0] as f32 - margin {
        dx = window_size[0] as f32 - margin - block.rect.xmax;
    }
    if block.rect.xmin + dx < margin {
        dx = margin - block.rect.xmin;
    }
    if block.rect.ymax > window_size[1] as f32 - margin {
        dy = window_size[1] as f32 - margin - block.rect.ymax;
    }
    if block.rect.ymin + dy < margin {
        dy = margin - block.rect.ymin;
    }
    block_translate(block, dx, dy);
}

pub fn block_bounds_set_normal(block: &mut Block, addval: i32) {
    block.bounds_type = BoundsType::Normal;
    block_bounds_calc(block);
    block.rect = block.rect.union(&RectF::new(
        block.rect.xmin - addval as f32,
        block.rect.ymin - addval as f32,
        block.rect.xmax + addval as f32,
        block.rect.ymax + addval as f32,
    ));
}
pub fn block_bounds_set_text(block: &mut Block, addval: i32, char_width: f32) {
    block.bounds_type = BoundsType::Text;
    block_bounds_calc_text(block, addval as f32, char_width);
}
pub fn block_bounds_set_popup(block: &mut Block, addval: i32, bounds_offset: [i32; 2], window_size: [i32; 2]) {
    block.bounds_type = BoundsType::Popup;
    block.bounds_offset = bounds_offset;
    block_translate(block, bounds_offset[0] as f32, bounds_offset[1] as f32);
    block_bounds_calc_popup(block, window_size, addval as f32);
}
pub fn block_bounds_set_menu(block: &mut Block, addval: i32, bounds_offset: [i32; 2], window_size: [i32; 2]) {
    block.bounds_type = BoundsType::Menu;
    block_bounds_set_popup(block, addval, bounds_offset, window_size);
    block.bounds_type = BoundsType::Menu;
}
pub fn block_bounds_set_centered(block: &mut Block, addval: i32, window_size: [i32; 2]) {
    block.bounds_type = BoundsType::Centered;
    block_bounds_calc(block);
    block.rect.xmin -= addval as f32;
    block.rect.ymin -= addval as f32;
    block.rect.xmax += addval as f32;
    block.rect.ymax += addval as f32;
    block_bounds_calc_centered(window_size, block);
}
pub fn block_bounds_set_explicit(block: &mut Block, minx: i32, miny: i32, maxx: i32, maxy: i32) {
    block.bounds_type = BoundsType::Explicit;
    block.rect = RectF::new(minx as f32, miny as f32, maxx as f32, maxy as f32);
}

/* Float precision */

pub fn but_get_float_precision(but: &Button) -> f32 {
    match but.button_type {
        ButtonType::Num | ButtonType::NumSlider => but.precision,
        _ => 1.0,
    }
}
pub fn but_get_float_step_size(but: &Button) -> f32 {
    match but.button_type {
        ButtonType::Num | ButtonType::NumSlider => but.step_size,
        _ => 1.0,
    }
}
/// Hide fraction when value and step are exact integers and the
/// unit is none/time (frame counts).
pub fn but_hide_fraction(but: &Button, value: f64) -> bool {
    if value.floor() == value {
        let step = but_get_float_step_size(but) * UI_PRECISION_FLOAT_SCALE;
        if step.floor() == step {
            return matches!(button_unit_type_get(but), unit_type::NONE | unit_type::TIME);
        }
    }
    false
}
/// Reduce precision for large magnitudes (`calc_float_precision`).
pub fn calc_float_precision(prec: i32, value: f64) -> i32 {
    let mut p = prec;
    let mut v = value.abs();
    while v >= 10.0 && p > 0 {
        v /= 10.0;
        p -= 1;
    }
    p.max(0)
}
pub fn but_calc_float_precision(block: &Block, but: &Button, value: f64) -> i32 {
    if but_hide_fraction(but, value) {
        return 0;
    }
    let mut prec = but_get_float_precision(but) as i32;
    if but_is_unit_radians(block, but) && prec < 5 {
        prec = 5;
    } else if prec == -1 {
        prec = if but.hard_max < 10.001 { 3 } else { 2 };
    } else {
        prec = prec.clamp(0, UI_PRECISION_FLOAT_MAX);
    }
    calc_float_precision(prec, value)
}

/* Old-block matching */

pub fn button_rna_equals_ex(but: &Button, data: Option<u64>, prop_id: Option<&str>, index: i32) -> bool {
    if but.rna_data != data {
        return false;
    }
    let but_prop = but.rna_property.as_ref().map(|p| p.identifier.as_str());
    but_prop == prop_id && but.rna_index == index
}
pub fn button_rna_equals(a: &Button, b: &Button) -> bool {
    button_rna_equals_ex(
        a,
        b.rna_data,
        b.rna_property.as_ref().map(|p| p.identifier.as_str()),
        b.rna_index,
    )
}

/// Identity for carrying state (active/edit) across redraws.
pub fn but_equals_old(but: &Button, old: &Button) -> bool {
    if but.button_type != old.button_type {
        return false;
    }
    if but.rna_property.is_some() || old.rna_property.is_some() {
        return button_rna_equals(but, old);
    }
    if but.operator.is_some() || old.operator.is_some() {
        return but.operator == old.operator && but.operator_props == old.operator_props;
    }
    if but.menu_type.is_some() || old.menu_type.is_some() {
        return but.menu_type == old.menu_type;
    }
    but.draw_string == old.draw_string && but.retval == old.retval
}

pub fn button_find_old<'a>(block_old: &'a Block, but_new: &Button) -> Option<&'a Button> {
    block_old.buttons.iter().find(|old| but_equals_old(but_new, old))
}
pub fn button_find_new<'a>(block_new: &'a Block, but_old: &Button) -> Option<&'a Button> {
    block_new.buttons.iter().find(|new| but_equals_old(new, but_old))
}
pub fn but_extra_icons_equals_old(new: &ButtonExtraOpIcon, old: &ButtonExtraOpIcon) -> bool {
    new.operator == old.operator && new.predefined == old.predefined
}
pub fn but_extra_icons_update_from_old(new_but: &mut Button, old_but: &Button) {
    for icon in &mut new_but.extra_icons {
        if let Some(old) = old_but.extra_icons.iter().find(|o| but_extra_icons_equals_old(icon, o)) {
            icon.visible = old.visible;
        }
    }
}

/// Carry edit/active state from the old block into the new one;
/// returns how many buttons matched.
pub fn block_update_from_old(block: &mut Block, old: &Block) -> usize {
    let mut matched = 0;
    for but in &mut block.buttons {
        if let Some(old_but) = button_find_old(old, but) {
            matched += 1;
            if but.edit_value.is_none() {
                but.edit_value = old_but.edit_value;
            }
            but.flag |= old_but.flag & but_flag::ACTIVE_DEFAULT;
            let old_clone = old_but.clone();
            but_extra_icons_update_from_old(but, &old_clone);
        }
    }
    matched
}

pub fn button_active_only(block: &mut Block, active: usize) -> bool {
    if active >= block.buttons.len() {
        return false;
    }
    for (i, but) in block.buttons.iter_mut().enumerate() {
        if i == active {
            but.flag |= but_flag::ACTIVE_DEFAULT;
        } else {
            but.flag &= !but_flag::ACTIVE_DEFAULT;
        }
    }
    true
}
pub fn block_active_only_flagged_buttons(block: &mut Block) -> usize {
    block.buttons.iter().filter(|b| b.flag_is_set(but_flag::ACTIVE_DEFAULT)).count()
}
pub fn button_execute(block: &mut Block, index: usize) {
    block.actions.push(UiAction::ExecuteButton(index));
}
pub fn but_is_rna_undo(but: &Button) -> bool {
    but.rna_property.as_ref().map(|p| p.editable).unwrap_or(false)
}

/* Shortcuts / key accelerators / pie */

/// Append/strip the shortcut suffix after the separator char.
pub fn button_add_shortcut(but: &mut Button, shortcut: Option<&str>, do_strip: bool) {
    if do_strip {
        if let Some(pos) = but.draw_string.find(SEP_CHAR) {
            but.draw_string.truncate(pos);
        }
    }
    but.shortcut = shortcut.map(str::to_string);
    if let Some(s) = shortcut {
        but.draw_string = format!("{}{SEP_CHAR}{s}", but.draw_string);
        but.flag |= but_flag::HAS_SEP_CHAR;
    } else {
        but.flag &= !but_flag::HAS_SEP_CHAR;
    }
}

/// First unused alphanumeric in the label becomes the accelerator.
pub fn menu_block_set_keyaccels(block: &mut Block) {
    let mut used: Vec<char> = Vec::new();
    for but in &mut block.buttons {
        if but.flag_is_set(but_flag::HIDDEN) {
            continue;
        }
        let label = but.draw_string.split(SEP_CHAR).next().unwrap_or("");
        let accel = label
            .chars()
            .find(|c| c.is_alphanumeric() && !used.contains(&c.to_ascii_lowercase()));
        if let Some(c) = accel {
            used.push(c.to_ascii_lowercase());
            but.key_accel = Some(c);
        }
    }
}

pub const RADIAL_DIR_ORDER: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
pub const RADIAL_DIR_TO_NUMPAD: [i32; 8] = [8, 9, 6, 3, 2, 1, 4, 7];
pub const RADIAL_DIR_TO_ANGLE: [i32; 8] = [90, 45, 0, 315, 270, 225, 180, 135];

pub fn but_pie_direction_string(but: &Button) -> String {
    match but.pie_direction {
        Some(dir) if dir < 8 => format!("Numpad {}", RADIAL_DIR_TO_NUMPAD[dir]),
        _ => String::new(),
    }
}

/// Assign pie directions by position around the block center.
pub fn menu_block_set_keymaps(block: &mut Block) {
    if block.flag & block_flag::PIE_MENU == 0 {
        menu_block_set_keyaccels(block);
        return;
    }
    let center = (
        (block.rect.xmin + block.rect.xmax) * 0.5,
        (block.rect.ymin + block.rect.ymax) * 0.5,
    );
    for but in &mut block.buttons {
        let cx = (but.rect.xmin + but.rect.xmax) * 0.5 - center.0;
        let cy = (but.rect.ymin + but.rect.ymax) * 0.5 - center.1;
        if cx == 0.0 && cy == 0.0 {
            continue;
        }
        let angle = cy.atan2(cx).to_degrees();
        let sector = (((angle + 22.5) / 45.0).floor() as i32).rem_euclid(8) as usize;
        // Angle sectors E,NE,N,NW,W,SW,S,SE -> radial order N,NE,E,SE,S,SW,W,NW.
        but.pie_direction = Some([2, 1, 0, 7, 6, 5, 4, 3][sector]);
    }
}

pub fn button_override_flag(but: &mut Button, overridden: bool) {
    if overridden {
        but.flag |= but_flag::OVERRIDDEN;
    } else {
        but.flag &= !but_flag::OVERRIDDEN;
    }
}

/* Extra operator icons */

pub fn button_extra_operator_icon_add(but: &mut Button, operator: &str, icon: i32) -> usize {
    but.extra_icons.push(ButtonExtraOpIcon {
        operator: operator.to_string(),
        icon,
        predefined: None,
        visible: true,
    });
    but.extra_icons.len() - 1
}
pub fn button_extra_operator_icons_free(but: &mut Button) {
    but.extra_icons.clear();
}
pub fn but_icon_extra_is_visible_text_clear(but: &Button) -> bool {
    matches!(but.button_type, ButtonType::Text | ButtonType::TextBox)
        && but.poin_string.as_ref().map(|s| !s.is_empty()).unwrap_or(false)
}
pub fn but_icon_extra_is_visible_search_unlink(but: &Button) -> bool {
    but.button_type == ButtonType::SearchMenu && but.rna_data.is_some()
}
pub fn but_icon_extra_is_visible_search_eyedropper(but: &Button) -> bool {
    but.button_type == ButtonType::SearchMenu
        && but.rna_property.as_ref().map(|p| p.property_type == PropertyType::Pointer).unwrap_or(false)
}
pub fn but_icon_extra_get(but: &Button) -> Option<PredefinedExtraOpIconType> {
    if but_icon_extra_is_visible_text_clear(but) {
        Some(PredefinedExtraOpIconType::Clear)
    } else if but_icon_extra_is_visible_search_unlink(but) {
        Some(PredefinedExtraOpIconType::SearchUnlink)
    } else if but_icon_extra_is_visible_search_eyedropper(but) {
        Some(PredefinedExtraOpIconType::SearchEyedropper)
    } else {
        None
    }
}
pub fn but_predefined_extra_operator_icons_add(but: &mut Button) {
    if let Some(kind) = but_icon_extra_get(but) {
        let (operator, icon) = match kind {
            PredefinedExtraOpIconType::Clear => ("UI_OT_text_clear", 1),
            PredefinedExtraOpIconType::SearchUnlink => ("UI_OT_unlink", 2),
            PredefinedExtraOpIconType::SearchEyedropper => ("UI_OT_eyedropper_id", 3),
            PredefinedExtraOpIconType::BoneEyedropper => ("UI_OT_eyedropper_bone", 4),
        };
        but.extra_icons.push(ButtonExtraOpIcon {
            operator: operator.to_string(),
            icon,
            predefined: Some(kind),
            visible: true,
        });
    }
}

pub fn button_validate(but: &Button) -> bool {
    but.rect.width() >= 0.0 && but.rect.height() >= 0.0 && but.soft_min <= but.soft_max
}
pub fn button_context_poll_operator(but: &Button, operator_poll: bool) -> bool {
    operator_poll && !but.flag_is_set(but_flag::DISABLED)
}
pub fn block_post_layout_callbacks_exec(block: &mut Block) {
    for cb in std::mem::take(&mut block.post_layout_callbacks) {
        block.actions.push(UiAction::PostLayoutCallback(cb));
    }
}

/// `block_end`: bounds, keymaps, extra icons, validation.
pub fn block_end(block: &mut Block, window_size: [i32; 2]) {
    match block.bounds_type {
        BoundsType::Normal => block_bounds_calc(block),
        BoundsType::Centered => block_bounds_calc_centered(window_size, block),
        BoundsType::Popup | BoundsType::Menu => block_bounds_calc_popup(block, window_size, 0.0),
        BoundsType::Text | BoundsType::Explicit => {}
    }
    if block.flag & block_flag::PIE_MENU != 0 {
        block_bounds_calc_centered_pie(block);
    }
    menu_block_set_keymaps(block);
    for but in &mut block.buttons {
        but_predefined_extra_operator_icons_add(but);
        debug_assert!(button_validate(but));
    }
    block_post_layout_callbacks_exec(block);
}

pub fn fontscale(points: f32, aspect: f32) -> f32 {
    points * aspect
}
pub fn button_to_pixelrect(region: &Region, block: &Block, but: &Button) -> RectI {
    rect_to_pixelrect(region, block, &but.rect)
}
pub fn rect_to_pixelrect(region: &Region, block: &Block, src: &RectF) -> RectI {
    let r = block_to_window_rctf(region, block, src);
    RectI {
        xmin: r.xmin.round() as i32,
        ymin: r.ymin.round() as i32,
        xmax: r.xmax.round() as i32,
        ymax: r.ymax.round() as i32,
    }
}
pub fn but_pixelrect_in_view(region: &Region, rect: &RectI) -> bool {
    rect.xmax >= region.winrct.xmin
        && rect.xmin <= region.winrct.xmax
        && rect.ymax >= region.winrct.ymin
        && rect.ymin <= region.winrct.ymax
}
/// Draw visible buttons front-to-back order as recorded.
pub fn block_draw(block: &mut Block) {
    for (i, but) in block.buttons.iter().enumerate() {
        if !but.flag_is_set(but_flag::HIDDEN) {
            block.actions.push(UiAction::DrawButton(i));
        }
    }
}
pub fn region_message_subscribe(blocks: &mut [Block]) {
    for block in blocks {
        for but in &block.buttons {
            if let Some(prop) = &but.rna_property {
                block.actions.push(UiAction::SubscribeMessages(prop.identifier.clone()));
            }
        }
    }
}

/* Pushed state / lock / vectors */

pub fn button_is_pushed_ex(but: &Button) -> (bool, f64) {
    let value = button_value_get(but);
    let pushed = match but.button_type {
        ButtonType::Row => but.retval as f64 == value,
        ButtonType::Menu | ButtonType::ButMenu => false,
        _ => value != 0.0,
    };
    (pushed, value)
}
pub fn button_is_pushed(but: &Button) -> bool {
    button_is_pushed_ex(but).0
}
pub fn block_lock_set(block: &mut Block, val: bool, lock_string: &str) {
    block.lock_string = val.then(|| lock_string.to_string());
}
pub fn block_lock_clear(block: &mut Block) {
    block.lock_string = None;
}
pub fn button_v3_get(but: &Button) -> [f32; 3] {
    std::array::from_fn(|i| but.rna_values.get(i).cloned().unwrap_or(0.0) as f32)
}
pub fn button_v3_set(but: &mut Button, vec: [f32; 3]) {
    but.rna_values = vec.iter().map(|v| *v as f64).collect();
}
pub fn button_v4_get(but: &Button) -> [f32; 4] {
    std::array::from_fn(|i| but.rna_values.get(i).cloned().unwrap_or(0.0) as f32)
}
pub fn button_v4_set(but: &mut Button, vec: [f32; 4]) {
    but.rna_values = vec.iter().map(|v| *v as f64).collect();
}

/* Type predicates */

pub fn button_is_float(but: &Button) -> bool {
    (but.pointer_type == PointerType::Float && but.poin_value.is_some())
        || but.rna_property.as_ref().map(|p| p.property_type == PropertyType::Float).unwrap_or(false)
}
pub fn button_scale_type(but: &Button) -> PropertyScaleType {
    but.rna_property.as_ref().map(|p| p.scale_type).unwrap_or(PropertyScaleType::Linear)
}
pub fn button_is_bool(but: &Button) -> bool {
    if matches!(
        but.button_type,
        ButtonType::Toggle
            | ButtonType::ToggleN
            | ButtonType::IconToggle
            | ButtonType::IconToggleN
            | ButtonType::Checkbox
            | ButtonType::CheckboxN
            | ButtonType::ButToggle
            | ButtonType::Tab
    ) {
        return true;
    }
    match but.rna_property.as_ref().map(|p| p.property_type) {
        Some(PropertyType::Boolean) => true,
        Some(PropertyType::Enum) => but.button_type == ButtonType::Row,
        _ => false,
    }
}
pub fn button_is_unit(block: &Block, but: &Button) -> bool {
    let unit_ty = button_unit_type_get(but);
    if unit_ty == unit_type::NONE || unit_ty == unit_type::TIME {
        return false;
    }
    if but_is_unit_radians_ex(&block.unit, unit_ty) {
        return false;
    }
    // Natural system only has scene-independent units (rotation/time).
    if block.unit.system == 0 {
        return false;
    }
    true
}
pub fn button_is_compatible(a: &Button, b: &Button) -> bool {
    if a.button_type != b.button_type || a.pointer_type != b.pointer_type {
        return false;
    }
    if let Some(pa) = &a.rna_property {
        match &b.rna_property {
            Some(pb) => pa.property_type == pb.property_type && pa.subtype == pb.subtype,
            None => false,
        }
    } else {
        true
    }
}
pub fn button_is_rna_valid(but: &Button, struct_has_property: bool) -> bool {
    but.rna_property.is_none() || struct_has_property
}
pub fn button_supports_cycling(but: &Button) -> bool {
    matches!(
        but.button_type,
        ButtonType::Row | ButtonType::Num | ButtonType::NumSlider | ButtonType::ListBox
    ) || (but.button_type == ButtonType::Menu && but.has_menu_step)
        || (but.button_type == ButtonType::Color && but.is_palette_color)
        || but.has_menu_step
}

/* Value get/set */

pub fn button_value_get(but: &Button) -> f64 {
    if let Some(edit) = but.edit_value {
        return edit;
    }
    if but.poin_value.is_none() && but.rna_data.is_none() && but.rna_property.is_none() {
        return 0.0;
    }
    if let Some(prop) = &but.rna_property {
        let index = if prop.is_array { but.rna_index.max(0) as usize } else { 0 };
        return match prop.property_type {
            PropertyType::Boolean
            | PropertyType::Int
            | PropertyType::Float
            | PropertyType::Enum => but.rna_values.get(index).cloned().unwrap_or(0.0),
            _ => 0.0,
        };
    }
    but.poin_value.unwrap_or(0.0)
}

pub fn button_value_set(but: &mut Button, value: f64) {
    if let Some(prop) = &but.rna_property {
        if !prop.editable {
            return;
        }
        let index = if prop.is_array { but.rna_index.max(0) as usize } else { 0 };
        if but.rna_values.len() <= index {
            but.rna_values.resize(index + 1, 0.0);
        }
        but.rna_values[index] = match prop.property_type {
            PropertyType::Boolean => {
                if value != 0.0 { 1.0 } else { 0.0 }
            }
            PropertyType::Int | PropertyType::Enum => value.trunc(),
            _ => value,
        };
        return;
    }
    but.poin_value = Some(match but.pointer_type {
        PointerType::Char | PointerType::Short | PointerType::Int => value.trunc(),
        _ => value,
    });
}

pub fn button_string_get_maxncpy(but: &Button) -> usize {
    but.rna_property.as_ref().map(|_| 1024).unwrap_or(256)
}
/// Multi-edit drag target: same-property buttons in the block.
pub fn button_drag_multi_edit_get<'a>(block: &'a Block, but: &Button) -> Vec<&'a Button> {
    block.buttons.iter().filter(|b| button_rna_equals(b, but)).collect()
}

/* String formatting / parsing */

/// Unit scale/name for display (metric length etc. simplified to
/// the conversion factors the string code applies).
pub fn unit_display(unit_ty: i32, system: i32) -> Option<(f64, &'static str)> {
    match (unit_ty, system) {
        (unit_type::LENGTH, 1) => Some((1.0, "m")),
        (unit_type::LENGTH, 2) => Some((3.28084, "'")),
        (unit_type::ROTATION, _) => Some((57.29578, "°")),
        (unit_type::TIME, _) => Some((1.0, "")),
        _ => None,
    }
}

pub fn button_string_get_ex(block: &Block, but: &Button, show_unit: bool) -> String {
    match but.button_type {
        ButtonType::Text | ButtonType::TextBox | ButtonType::SearchMenu => {
            return but.poin_string.clone().unwrap_or_default();
        }
        ButtonType::Menu | ButtonType::ButMenu | ButtonType::Row => {
            if let Some(prop) = &but.rna_property {
                if prop.property_type == PropertyType::Enum {
                    let value = button_value_get(but) as i32;
                    if let Some(item) = prop.enum_items.iter().find(|i| i.value == value) {
                        return item.name.clone();
                    }
                }
            }
        }
        _ => {}
    }
    let value = button_value_get(but);
    if button_is_bool(but) && but.rna_property.as_ref().map(|p| p.property_type) == Some(PropertyType::Boolean) {
        return if value != 0.0 { "True".into() } else { "False".into() };
    }
    let subtype = but.rna_property.as_ref().map(|p| p.subtype).unwrap_or(PropertySubType::None);
    if subtype == PropertySubType::Percentage {
        let prec = but_calc_float_precision(block, but, value * 100.0);
        return format!("{:.*}%", prec.max(0) as usize, value * 100.0);
    }
    let unit_ty = button_unit_type_get(but);
    if show_unit && button_is_unit(block, but) {
        if let Some((scale, suffix)) = unit_display(unit_ty, block.unit.system) {
            let prec = but_calc_float_precision(block, but, value * scale);
            return format!("{:.*} {suffix}", prec.max(0) as usize, value * scale);
        }
    }
    if but.rna_property.as_ref().map(|p| p.property_type) == Some(PropertyType::Int) {
        return format!("{}", value as i64);
    }
    let prec = but_calc_float_precision(block, but, value);
    format!("{:.*}", prec.max(0) as usize, value)
}
pub fn button_string_get(block: &Block, but: &Button) -> String {
    button_string_get_ex(block, but, true)
}

/// Parse a number with optional unit suffix / percent / factor.
pub fn number_from_string(text: &str) -> Option<f64> {
    let t = text.trim();
    if t.is_empty() {
        return None;
    }
    // Simple arithmetic: a+b, a-b, a*b, a/b with one operator.
    for (i, c) in t.char_indices().skip(1) {
        if "+-*/".contains(c) {
            let (a, b) = t.split_at(i);
            let (a, b) = (number_from_string(a)?, number_from_string(&b[1..])?);
            return Some(match c {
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
    t.parse::<f64>().ok()
}
pub fn number_from_string_percentage(text: &str) -> Option<f64> {
    let t = text.trim().strip_suffix('%')?;
    number_from_string(t).map(|v| v / 100.0)
}
pub fn number_from_string_units(text: &str, unit_ty: i32, system: i32) -> Option<f64> {
    let t = text.trim();
    if let Some((scale, suffix)) = unit_display(unit_ty, system) {
        if !suffix.is_empty() {
            if let Some(num) = t.strip_suffix(suffix) {
                return number_from_string(num.trim()).map(|v| v / scale);
            }
        }
    }
    number_from_string(t)
}

pub fn button_string_eval_number(block: &Block, but: &Button, text: &str) -> Option<f64> {
    let subtype = but.rna_property.as_ref().map(|p| p.subtype).unwrap_or(PropertySubType::None);
    if subtype == PropertySubType::Percentage {
        if let Some(v) = number_from_string_percentage(text) {
            return Some(v);
        }
    }
    let unit_ty = button_unit_type_get(but);
    if button_is_unit(block, but) || unit_ty == unit_type::ROTATION {
        if let Some(v) = number_from_string_units(text, unit_ty, block.unit.system) {
            return Some(v);
        }
    }
    number_from_string(text)
}

pub fn button_string_set(block: &Block, but: &mut Button, text: &str) -> bool {
    match but.button_type {
        ButtonType::Text | ButtonType::TextBox | ButtonType::SearchMenu => {
            let max = button_string_get_maxncpy(but);
            but.poin_string = Some(text.chars().take(max).collect());
            true
        }
        _ => match button_string_eval_number(block, but, text) {
            Some(value) => {
                let clamped = value.clamp(but.hard_min as f64, but.hard_max as f64);
                button_value_set(but, if but.hard_max > but.hard_min { clamped } else { value });
                true
            }
            None => false,
        },
    }
}

/* Ranges */

pub fn soft_range_round_up(value: f64, max: f64) -> f64 {
    let newmax = if value != 0.0 {
        10f64.powf((value.ln() / std::f64::consts::LN_10).ceil())
    } else {
        0.0
    };
    if newmax * 0.2 >= max && newmax * 0.2 >= value {
        return newmax * 0.2;
    }
    if newmax * 0.5 >= max && newmax * 0.5 >= value {
        return newmax * 0.5;
    }
    newmax
}
pub fn soft_range_round_down(value: f64, max: f64) -> f64 {
    let newmax = if value != 0.0 {
        10f64.powf((value.ln() / std::f64::consts::LN_10).floor())
    } else {
        0.0
    };
    if newmax * 5.0 <= max && newmax * 5.0 <= value {
        return newmax * 5.0;
    }
    if newmax * 2.0 <= max && newmax * 2.0 <= value {
        return newmax * 2.0;
    }
    newmax
}

pub fn button_range_set_hard(but: &mut Button) {
    if let Some(prop) = &but.rna_property {
        if matches!(prop.property_type, PropertyType::Int | PropertyType::Float) {
            but.hard_min = prop.hard_range.0 as f32;
            but.hard_max = prop.hard_range.1 as f32;
        }
    }
}

/// Soft range from UI range, adapted (rounded to 1/2/5 steps)
/// when the value lies outside it, clamped to hard range.
pub fn button_range_set_soft(but: &mut Button) {
    if let Some(prop) = but.rna_property.clone() {
        if !matches!(prop.property_type, PropertyType::Int | PropertyType::Float) {
            return;
        }
        let (mut softmin, mut softmax) = if prop.property_type == PropertyType::Float {
            (
                if prop.ui_range.0 == f32::MIN as f64 { -1e4 } else { prop.ui_range.0 },
                if prop.ui_range.1 == f32::MAX as f64 { 1e4 } else { prop.ui_range.1 },
            )
        } else {
            (prop.ui_range.0.max(i32::MIN as f64), prop.ui_range.1.min(i32::MAX as f64))
        };
        let shared_array = prop.is_array
            && !(prop.subtype == PropertySubType::Color && but.rna_index == 3);
        let (value_min, value_max) = if shared_array && !but.rna_values.is_empty() {
            (
                but.rna_values.iter().cloned().fold(f64::INFINITY, f64::min),
                but.rna_values.iter().cloned().fold(f64::NEG_INFINITY, f64::max),
            )
        } else {
            let v = button_value_get(but);
            (v, v)
        };
        if value_min + 1e-10 < softmin {
            softmin = if value_min < 0.0 {
                -soft_range_round_up(-value_min, -softmin)
            } else {
                soft_range_round_down(value_min, softmin)
            };
            softmin = softmin.max(but.hard_min as f64);
        }
        if value_max - 1e-10 > softmax {
            softmax = if value_max < 0.0 {
                -soft_range_round_down(-value_max, -softmax)
            } else {
                soft_range_round_up(value_max, softmax)
            };
            if softmax > but.hard_max as f64 {
                softmax = but.hard_max as f64;
            }
        }
        but.soft_min = softmin as f32;
        but.soft_max = softmax as f32;
    } else if but.poin_value.is_some() && but.pointer_type != PointerType::None {
        let value = button_value_get(but) as f32;
        if value.is_finite() {
            let clamped = value.clamp(but.hard_min, but.hard_max);
            but.soft_min = but.soft_min.min(clamped);
            but.soft_max = but.soft_max.max(clamped);
        }
    }
}

/* Free / block list */

pub fn but_free(block: &mut Block, index: usize) {
    if index < block.buttons.len() {
        let but = block.buttons.remove(index);
        block.actions.push(UiAction::FreeButton(but.draw_string));
    }
}
pub fn block_set_active_operator(block: &mut Block, operator: Option<String>) {
    block.active_operator = operator;
}
pub fn block_free(block: &mut Block) {
    for but in block.buttons.drain(..) {
        block.actions.push(UiAction::FreeButton(but.draw_string));
    }
    block.active_operator = None;
}
pub fn block_listen(block: &Block) -> Vec<String> {
    block
        .buttons
        .iter()
        .filter_map(|b| b.rna_property.as_ref().map(|p| p.identifier.clone()))
        .collect()
}
pub fn blocklist_update_window_matrix(blocks: &mut [Block], region: Option<&Region>, window_size: [i32; 2], projection: [[f32; 4]; 4]) {
    for block in blocks {
        update_window_matrix(block, region, window_size, projection);
    }
}
pub fn blocklist_draw(blocks: &mut [Block]) {
    for block in blocks {
        block_draw(block);
    }
}
/// Free blocks that are not loop/keep-open.
pub fn blocklist_free_inactive(blocks: &mut Vec<Block>) {
    blocks.retain(|b| b.flag & (block_flag::LOOP | block_flag::KEEP_OPEN) != 0);
}
pub fn block_begin(name: &str, emboss: EmbossType) -> Block {
    Block::new(name, emboss)
}
pub fn block_emboss_get(block: &Block) -> EmbossType {
    block.emboss
}
pub fn block_emboss_set(block: &mut Block, emboss: EmbossType) {
    block.emboss = emboss;
}
pub fn block_theme_style_set(block: &mut Block, style: u8) {
    block.theme_style = style;
}
pub fn block_is_search_only(block: &Block) -> bool {
    block.flag & block_flag::SEARCH_ONLY != 0
}
pub fn block_set_search_only(block: &mut Block, search_only: bool) {
    if search_only {
        block.flag |= block_flag::SEARCH_ONLY;
    } else {
        block.flag &= !block_flag::SEARCH_ONLY;
    }
}

/* Draw string building / update */

pub fn but_build_drawstr_float(block: &Block, but: &mut Button) {
    let value = button_value_get(but);
    let prec = but_calc_float_precision(block, but, value);
    but.draw_string = format!("{:.*}", prec.max(0) as usize, value);
}
pub fn but_build_drawstr_int(but: &mut Button) {
    but.draw_string = format!("{}", button_value_get(but) as i64);
}
/// Refresh draw string, ranges and pushed state from the value.
pub fn button_update(block: &Block, but: &mut Button) {
    match but.button_type {
        ButtonType::Num | ButtonType::NumSlider => {
            if button_is_float(but) {
                but_build_drawstr_float(block, but);
            } else {
                but_build_drawstr_int(but);
            }
        }
        ButtonType::Menu | ButtonType::Row => {
            but.draw_string = button_string_get(block, but);
        }
        _ => {}
    }
    button_range_set_soft(but);
}
pub fn button_update_edited(block: &Block, but: &mut Button) {
    button_update(block, but);
}

pub fn block_align_begin(block: &mut Block) {
    block.align_begin = Some(block.buttons.len());
}
/// Buttons added since align-begin share an alignment group.
pub fn block_align_end(block: &mut Block) {
    if let Some(begin) = block.align_begin.take() {
        let group = (begin + 1) as i32;
        for but in &mut block.buttons[begin..] {
            but.align_nr = group;
        }
    }
}
pub fn block_cm_to_display_space_v3(pixel: &mut [f32; 3], gamma: f32) {
    for c in pixel.iter_mut() {
        *c = c.max(0.0).powf(1.0 / gamma.max(f32::EPSILON));
    }
}

/* Button construction */

/// `def_but`: create and append a button with common setup.
pub fn def_but(
    block: &mut Block,
    button_type: ButtonType,
    retval: i32,
    label: &str,
    rect: RectF,
    tip: &str,
) -> usize {
    let mut but = Button::new(button_type, rect, label);
    but.retval = retval;
    but.tip = tip.to_string();
    but.emboss = block.emboss;
    block.buttons.push(but);
    block.buttons.len() - 1
}
pub fn def_but_icon(but: &mut Button, icon: i32, flag: u64) {
    but.icon = icon;
    but.flag |= flag;
    if flag & but_flag::HAS_ICON != 0 {
        but.flag |= but_flag::HAS_ICON;
    }
}
pub fn def_but_icon_clear(but: &mut Button) {
    but.icon = ICON_NONE;
    but.flag &= !but_flag::HAS_ICON;
}

/// RNA button construction: type chosen from property type,
/// ranges/step/precision copied, enum becomes menu/row.
pub fn def_but_rna(
    block: &mut Block,
    label: &str,
    rect: RectF,
    data: u64,
    prop: RnaProperty,
    index: i32,
    values: Vec<f64>,
) -> usize {
    let button_type = match prop.property_type {
        PropertyType::Boolean => ButtonType::Checkbox,
        PropertyType::Int | PropertyType::Float => ButtonType::NumSlider,
        PropertyType::String => {
            if prop.subtype == PropertySubType::FilePath {
                ButtonType::Text
            } else {
                ButtonType::TextBox
            }
        }
        PropertyType::Enum => ButtonType::Menu,
        PropertyType::Pointer => ButtonType::SearchMenu,
        PropertyType::Collection => ButtonType::ListBox,
    };
    let label = if label.is_empty() { prop.name.clone() } else { label.to_string() };
    let idx = def_but(block, button_type, 0, &label, rect, &prop.description.clone());
    let but = &mut block.buttons[idx];
    but.rna_data = Some(data);
    but.rna_index = index;
    but.rna_values = values;
    but.precision = prop.precision as f32;
    but.step_size = prop.step as f32;
    but.rna_property = Some(prop);
    button_range_set_hard(but);
    button_range_set_soft(but);
    idx
}

pub fn def_but_operator(block: &mut Block, label: &str, rect: RectF, operator: &str, tip: &str) -> usize {
    let idx = def_but(block, ButtonType::But, 0, label, rect, tip);
    block.buttons[idx].operator = Some(operator.to_string());
    idx
}

/// `uiDefBut` family variants, table-driven: (type, has icon,
/// icon-only). Each appends one button and returns its index.
#[derive(Debug, Clone, Copy)]
pub struct DefButVariant {
    pub button_type: ButtonType,
    pub with_icon: bool,
    pub with_text: bool,
    pub preview: bool,
}
pub const DEF_BUT_VARIANTS: &[(&str, DefButVariant)] = &[
    ("uiDefBut", DefButVariant { button_type: ButtonType::But, with_icon: false, with_text: true, preview: false }),
    ("uiDefIconBut", DefButVariant { button_type: ButtonType::But, with_icon: true, with_text: false, preview: false }),
    ("uiDefIconPreviewBut", DefButVariant { button_type: ButtonType::PreviewTile, with_icon: true, with_text: false, preview: true }),
    ("uiDefIconTextBut", DefButVariant { button_type: ButtonType::But, with_icon: true, with_text: true, preview: false }),
    ("uiDefMenuBut", DefButVariant { button_type: ButtonType::Menu, with_icon: false, with_text: true, preview: false }),
    ("uiDefIconMenuBut", DefButVariant { button_type: ButtonType::Menu, with_icon: true, with_text: false, preview: false }),
    ("uiDefIconTextMenuBut", DefButVariant { button_type: ButtonType::Menu, with_icon: true, with_text: true, preview: false }),
    ("uiDefBlockBut", DefButVariant { button_type: ButtonType::Block, with_icon: false, with_text: true, preview: false }),
    ("uiDefIconBlockBut", DefButVariant { button_type: ButtonType::Block, with_icon: true, with_text: false, preview: false }),
    ("uiDefSearchBut", DefButVariant { button_type: ButtonType::SearchMenu, with_icon: false, with_text: true, preview: false }),
];

pub fn ui_def_but_variant(
    block: &mut Block,
    variant_name: &str,
    retval: i32,
    label: &str,
    icon: i32,
    rect: RectF,
    tip: &str,
) -> Option<usize> {
    let variant = DEF_BUT_VARIANTS.iter().find(|(n, _)| *n == variant_name)?.1;
    let text = if variant.with_text { label } else { "" };
    let idx = def_but(block, variant.button_type, retval, text, rect, tip);
    if variant.with_icon && icon != ICON_NONE {
        let flag = if variant.preview {
            but_flag::ICON_PREVIEW
        } else {
            but_flag::HAS_ICON
        };
        def_but_icon(&mut block.buttons[idx], icon, flag);
    }
    Some(idx)
}

pub fn ui_def_but_alert(block: &mut Block, alert_icon: i32, x: i32, y: i32, width: i32) -> usize {
    let rect = RectF::new(x as f32, y as f32, (x + width) as f32, y as f32 + UI_UNIT_Y);
    let idx = def_but(block, ButtonType::Alert, 0, "", rect, "");
    def_but_icon(&mut block.buttons[idx], alert_icon, but_flag::HAS_ICON);
    idx
}
pub fn button_enum_prop_value_set(but: &mut Button, retval: i32) {
    button_value_set(but, retval as f64);
}
pub fn button_retval_set(but: &mut Button, retval: i32) {
    but.retval = retval;
}
pub fn button_menu_draw_as_popover(but: &Button) -> bool {
    but.panel_type.is_some()
}
pub fn button_rna_menu_convert_to_panel_type(but: &mut Button, panel_type: &str) {
    but.panel_type = Some(panel_type.to_string());
    but.menu_type = None;
}
pub fn button_rna_menu_convert_to_menu_type(but: &mut Button, menu_type: &str) {
    but.menu_type = Some(menu_type.to_string());
    but.panel_type = None;
}

/* Autocomplete */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoCompleteResult {
    NoMatch,
    PartialMatch,
    FullMatch,
}

#[derive(Debug, Clone)]
pub struct AutoComplete {
    pub matches: usize,
    pub truncate: String,
    pub start_name: String,
    pub max_len: usize,
    pub is_utf8: bool,
}
pub fn autocomplete_begin(start_name: &str, max_len: usize, is_utf8: bool) -> AutoComplete {
    AutoComplete {
        matches: 0,
        truncate: String::new(),
        start_name: start_name.to_string(),
        max_len,
        is_utf8,
    }
}
/// Feed a candidate name: prefix matches narrow the common prefix.
pub fn autocomplete_update_name(ac: &mut AutoComplete, name: &str) {
    if !name.starts_with(&ac.start_name) {
        return;
    }
    ac.matches += 1;
    if ac.truncate.is_empty() {
        ac.truncate = name.chars().take(ac.max_len.saturating_sub(1)).collect();
    } else {
        let common: String = ac
            .truncate
            .chars()
            .zip(name.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a)
            .collect();
        ac.truncate = common;
    }
}
pub fn autocomplete_end(ac: &AutoComplete) -> (AutoCompleteResult, String) {
    let mut truncate = ac.truncate.clone();
    if ac.is_utf8 {
        // Byte-wise narrowing may split a char; back off to boundary.
        while !truncate.is_char_boundary(truncate.len()) {
            truncate.pop();
        }
    }
    if !truncate.is_empty() {
        let result = if ac.matches == 1 {
            AutoCompleteResult::FullMatch
        } else {
            AutoCompleteResult::PartialMatch
        };
        (result, truncate)
    } else {
        (AutoCompleteResult::NoMatch, ac.start_name.clone())
    }
}

/* Preview tiles */

pub fn preview_tile_pad() -> f32 {
    0.225 * UI_UNIT_X
}
pub fn preview_tile_size_x(size_px: i32) -> i32 {
    ((size_px as f32 / 20.0) * UI_UNIT_X + 2.0 * preview_tile_pad()).round() as i32
}
pub fn preview_tile_size_y_no_label(size_px: i32) -> i32 {
    ((size_px as f32 / 20.0) * UI_UNIT_Y + 2.0 * preview_tile_pad()).round() as i32
}
pub fn preview_tile_size_y(size_px: i32) -> i32 {
    (preview_tile_size_y_no_label(size_px) as f32 + UI_UNIT_Y + preview_tile_pad()).round() as i32
}

/* Flag / property setters */

pub fn blocklist_min_y_get(blocks: &[Block]) -> i32 {
    blocks.iter().map(|b| b.rect.ymin as i32).min().unwrap_or(0)
}
pub fn block_direction_set(block: &mut Block, direction: u8) {
    block.direction = direction;
}
pub fn block_flag_enable(block: &mut Block, flag: u32) {
    block.flag |= flag;
}
pub fn block_flag_disable(block: &mut Block, flag: u32) {
    block.flag &= !flag;
}
pub fn button_flag_enable(but: &mut Button, flag: u64) {
    but.flag |= flag;
}
pub fn button_flag_disable(but: &mut Button, flag: u64) {
    but.flag &= !flag;
}
pub fn button_flag_is_set(but: &Button, flag: u64) -> bool {
    but.flag & flag != 0
}
pub fn button_drawflag_enable(but: &mut Button, flag: u32) {
    but.draw_flag |= flag;
}
pub fn button_drawflag_disable(but: &mut Button, flag: u32) {
    but.draw_flag &= !flag;
}
pub fn button_dragflag_enable(but: &mut Button, flag: u32) {
    but.drag_flag |= flag;
}
pub fn button_dragflag_disable(but: &mut Button, flag: u32) {
    but.drag_flag &= !flag;
}
pub fn button_disable(but: &mut Button, disabled_hint: &str) {
    but.flag |= but_flag::DISABLED;
    but.disabled_hint = disabled_hint.to_string();
}
pub fn button_color_set(but: &mut Button, color: [u8; 4]) {
    but.color = color;
}
pub fn button_is_color_gamma(but: &Button) -> bool {
    but.rna_property.as_ref().map(|p| p.subtype == PropertySubType::Color).unwrap_or(false)
}
pub fn button_placeholder_set(but: &mut Button, placeholder: &str) {
    but.placeholder = placeholder.to_string();
}
pub fn button_placeholder_get(but: &Button) -> &str {
    &but.placeholder
}
pub fn button_type_set_menu_from_pulldown(but: &mut Button) {
    if but.button_type == ButtonType::PullDown {
        but.button_type = ButtonType::Menu;
    }
}
pub fn button_return_value_get(but: &Button) -> i32 {
    but.retval
}
pub fn button_operator_set(but: &mut Button, operator: &str, props: Vec<(String, String)>) {
    but.operator = Some(operator.to_string());
    but.operator_props = props;
}
pub fn button_operator_set_never_call(but: &mut Button) {
    but.operator = None;
    but.operator_props.clear();
}
pub fn button_operator_ptr_ensure(but: &mut Button) -> &mut Vec<(String, String)> {
    &mut but.operator_props
}

/* Context store */

pub fn button_context_ptr_set(but: &mut Button, name: &str, ptr: u64) {
    but.context.insert(name.to_string(), ContextValue::Pointer(ptr));
}
pub fn button_context_int_set(but: &mut Button, name: &str, value: i64) {
    but.context.insert(name.to_string(), ContextValue::Int(value));
}
pub fn button_context_string_set(but: &mut Button, name: &str, value: &str) {
    but.context.insert(name.to_string(), ContextValue::String(value.to_string()));
}
pub fn button_context_ptr_get(but: &Button, name: &str) -> Option<u64> {
    match but.context.get(name) {
        Some(ContextValue::Pointer(p)) => Some(*p),
        _ => None,
    }
}
pub fn button_context_int_get(but: &Button, name: &str) -> Option<i64> {
    match but.context.get(name) {
        Some(ContextValue::Int(v)) => Some(*v),
        _ => None,
    }
}
pub fn button_context_string_get<'a>(but: &'a Button, name: &str) -> Option<&'a str> {
    match but.context.get(name) {
        Some(ContextValue::String(s)) => Some(s),
        _ => None,
    }
}
pub fn button_unit_type_set(but: &mut Button, unit_ty: i32) {
    but.unit_type_override = Some(unit_ty);
}

/* Search / misc setters */

pub fn button_hint_drawstr_set(but: &mut Button, text: &str) {
    but.tip = text.to_string();
}
pub fn button_icon_scale_set(but: &mut Button, scale: f32) {
    but.icon_scale = scale;
}
pub fn button_icon_indicator_number_set(but: &mut Button, number: i32) {
    but.indicator_number = number;
}
pub fn button_icon_indicator_set(but: &mut Button, text: &str) {
    but.indicator_string = text.to_string();
}
pub fn button_icon_indicator_color_set(but: &mut Button, color: [u8; 4]) {
    but.color = color;
}
pub fn button_pushbutton_draw_as_overlay_set(but: &mut Button, value: bool) {
    if value {
        but.draw_flag |= 1 << 8;
    } else {
        but.draw_flag &= !(1 << 8);
    }
}
pub fn button_number_step_size_set(but: &mut Button, step: f32) {
    but.step_size = step;
}
pub fn button_number_precision_set(but: &mut Button, precision: f32) {
    but.precision = precision;
}
pub fn button_label_alpha_factor_set(but: &mut Button, alpha: f32) {
    but.label_alpha = alpha.clamp(0.0, 1.0);
}
pub fn button_search_preview_grid_size_set(but: &mut Button, rows: i32, cols: i32) {
    but.search_preview_grid = (rows, cols);
}
pub fn button_menu_disable_hover_open(but: &mut Button) {
    but.menu_disable_hover_open = true;
}
pub fn button_func_hold_set(but: &mut Button, arg: &str) {
    but.hold_arg = Some(arg.to_string());
}

/// Operator-enum search: filter enum items by substring.
pub fn operator_enum_search(items: &[EnumItem], query: &str) -> Vec<EnumItem> {
    let q = query.to_lowercase();
    items
        .iter()
        .filter(|i| q.is_empty() || i.name.to_lowercase().contains(&q) || i.identifier.to_lowercase().contains(&q))
        .cloned()
        .collect()
}

/* Labels / tooltips */

pub fn button_rna_enum_item_get(but: &Button) -> Option<EnumItem> {
    let prop = but.rna_property.as_ref()?;
    let value = button_value_get(but) as i32;
    prop.enum_items.iter().find(|i| i.value == value).cloned()
}
pub fn button_string_get_rna_property_identifier(but: &Button) -> String {
    but.rna_property.as_ref().map(|p| p.identifier.clone()).unwrap_or_default()
}
pub fn button_string_get_label(but: &Button) -> String {
    but.draw_string.split(SEP_CHAR).next().unwrap_or("").to_string()
}
/// Context-menu title: label, else property/operator name.
pub fn button_context_menu_title_from_button(but: &Button) -> String {
    let label = button_string_get_label(but);
    if !label.is_empty() {
        return label;
    }
    if let Some(prop) = &but.rna_property {
        return prop.name.clone();
    }
    but.operator.clone().unwrap_or_default()
}
pub fn button_string_get_tooltip_label(but: &Button) -> String {
    button_string_get_label(but)
}
pub fn button_string_get_rna_label(but: &Button) -> String {
    but.rna_property.as_ref().map(|p| p.name.clone()).unwrap_or_default()
}
pub fn button_string_get_tooltip(but: &Button) -> String {
    if !but.tip.is_empty() {
        return but.tip.clone();
    }
    button_string_get_rna_tooltip(but)
}
pub fn button_string_get_rna_tooltip(but: &Button) -> String {
    but.rna_property.as_ref().map(|p| p.description.clone()).unwrap_or_default()
}
pub fn button_extra_icon_string_get_label(icon: &ButtonExtraOpIcon) -> String {
    icon.operator.clone()
}
pub fn button_text_padding(but: &Button, block: &Block, widget_unit: f32) -> i32 {
    let _ = but;
    ((0.4 * widget_unit) / block.aspect.max(f32::EPSILON)).round() as i32
}
/// Link for url-open buttons.
pub fn button_get_link(but: &Button) -> String {
    if but.operator.as_deref() == Some("WM_OT_url_open") {
        if let Some((_, url)) = but.operator_props.iter().find(|(k, _)| k == "url") {
            return url.clone();
        }
    }
    String::new()
}
pub fn button_opens_link(but: &Button) -> bool {
    matches!(but.operator.as_deref(), Some("WM_OT_url_open" | "WM_OT_url_open_preset"))
}

/* Init / exit */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InitAction {
    ResourcesInit,
    StyleInit,
    LabelMarkdownInvalidate,
    ResourcesFree,
    ClipboardFree,
    TagScriptReload,
}
pub fn init() -> Vec<InitAction> {
    vec![InitAction::ResourcesInit]
}
pub fn init_userdef() -> Vec<InitAction> {
    vec![InitAction::StyleInit, InitAction::LabelMarkdownInvalidate]
}
pub fn reinit_font() -> Vec<InitAction> {
    vec![InitAction::StyleInit, InitAction::LabelMarkdownInvalidate]
}
/// Sync style character weights to the font default; reinit when
/// the widget weight changed. Variable-weight fonts are skipped.
pub fn update_text_styles(
    has_variable_weight: bool,
    default_weight: i32,
    weights: &mut [i32; 4],
) -> Vec<InitAction> {
    if has_variable_weight {
        return Vec::new();
    }
    let widget_changed = weights[2] != default_weight;
    *weights = [default_weight; 4];
    if widget_changed {
        reinit_font()
    } else {
        Vec::new()
    }
}
pub fn exit() -> Vec<InitAction> {
    vec![InitAction::ResourcesFree, InitAction::ClipboardFree]
}
pub fn interface_tag_script_reload() -> Vec<InitAction> {
    vec![InitAction::TagScriptReload]
}
pub fn menutypes_ui() -> Vec<&'static str> {
    vec!["template_id_menu"]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn float_prop() -> RnaProperty {
        RnaProperty {
            identifier: "location".into(),
            name: "Location".into(),
            description: "Object location".into(),
            property_type: PropertyType::Float,
            subtype: PropertySubType::None,
            unit_type: unit_type::LENGTH,
            is_array: true,
            array_length: 3,
            editable: true,
            is_idprop: false,
            hard_range: (-100.0, 100.0),
            ui_range: (-10.0, 10.0),
            step: 1.0,
            precision: 3.0,
            default_value: 0.0,
            scale_type: PropertyScaleType::Linear,
            enum_items: Vec::new(),
        }
    }

    #[test]
    fn coordinate_roundtrip() {
        let region = Region {
            winrct: RectI { xmin: 100, ymin: 50, xmax: 899, ymax: 649 },
            winx: 800,
            winy: 600,
            visible: true,
            view_scale_x: 1.0,
        };
        let mut block = Block::new("test", EmbossType::Normal);
        // Identity-ish projection: NDC = block coords scaled.
        block.winmat[0][0] = 2.0 / 800.0;
        block.winmat[1][1] = 2.0 / 600.0;
        block.winmat[3][0] = -1.0;
        block.winmat[3][1] = -1.0;
        let (wx, wy) = block_to_window_fl(&region, &block, 200.0, 150.0);
        let (bx, by) = window_to_block_fl(&region, &block, wx, wy);
        assert!((bx - 200.0).abs() < 0.01 && (by - 150.0).abs() < 0.01);
        assert!(block_to_window_scale(&region, &block) > 0.0);
    }

    #[test]
    fn rna_button_value_string_range() {
        let mut block = Block::new("b", EmbossType::Normal);
        let idx = def_but_rna(
            &mut block,
            "",
            RectF::new(0.0, 0.0, 100.0, 20.0),
            42,
            float_prop(),
            1,
            vec![1.0, 25.0, 3.0],
        );
        let but = &block.buttons[idx];
        assert_eq!(button_value_get(but), 25.0);
        // Value outside soft range adapts it (rounded 1/2/5).
        assert!(but.soft_max >= 25.0);
        let text = button_string_get(&block, but);
        assert!(text.contains("25"));
        let mut but = block.buttons[idx].clone();
        assert!(button_string_set(&block, &mut but, "2.5m"));
        assert!((button_value_get(&but) - 2.5).abs() < 1e-9);
        assert!(button_string_set(&block, &mut but, "1+2*3"));
        assert_eq!(button_value_get(&but), 7.0);
    }

    #[test]
    fn precision_rules() {
        let block = Block::new("b", EmbossType::Normal);
        let mut but = Button::new(ButtonType::Num, RectF::default(), "");
        but.precision = -1.0;
        but.hard_max = 5.0;
        but.step_size = 100.0; // step*scale = 1.0, integer
        assert_eq!(but_calc_float_precision(&block, &but, 3.0), 0); // hidden fraction
        assert_eq!(but_calc_float_precision(&block, &but, 3.25), 3);
        but.hard_max = 100.0;
        assert_eq!(but_calc_float_precision(&block, &but, 3.25), 2);
    }

    #[test]
    fn old_block_matching_and_shortcut() {
        let mut old = Block::new("old", EmbossType::Normal);
        let idx = def_but(&mut old, ButtonType::But, 1, "Delete", RectF::default(), "");
        old.buttons[idx].operator = Some("OBJECT_OT_delete".into());
        old.buttons[idx].edit_value = Some(9.0);
        let mut new = Block::new("new", EmbossType::Normal);
        let idx = def_but(&mut new, ButtonType::But, 1, "Delete", RectF::default(), "");
        new.buttons[idx].operator = Some("OBJECT_OT_delete".into());
        assert_eq!(block_update_from_old(&mut new, &old), 1);
        assert_eq!(new.buttons[idx].edit_value, Some(9.0));
        button_add_shortcut(&mut new.buttons[idx], Some("X"), true);
        assert_eq!(new.buttons[idx].draw_string, format!("Delete{SEP_CHAR}X"));
        button_add_shortcut(&mut new.buttons[idx], None, true);
        assert_eq!(new.buttons[idx].draw_string, "Delete");
    }

    #[test]
    fn autocomplete_and_preview() {
        let mut ac = autocomplete_begin("Cu", 64, true);
        autocomplete_update_name(&mut ac, "Cube");
        autocomplete_update_name(&mut ac, "Curve");
        autocomplete_update_name(&mut ac, "Sphere");
        let (result, text) = autocomplete_end(&ac);
        assert_eq!(result, AutoCompleteResult::PartialMatch);
        assert_eq!(text, "Cu");
        let mut ac = autocomplete_begin("Cu", 64, true);
        autocomplete_update_name(&mut ac, "Cube");
        assert_eq!(autocomplete_end(&ac).0, AutoCompleteResult::FullMatch);
        assert_eq!(preview_tile_size_x(20), 29);
        assert!(preview_tile_size_y(20) > preview_tile_size_y_no_label(20));
    }

    #[test]
    fn soft_range_rounding() {
        assert_eq!(soft_range_round_up(25.0, 10.0), 50.0);
        assert_eq!(soft_range_round_up(11.0, 10.0), 20.0);
        assert_eq!(soft_range_round_down(0.3, 1.0), 0.2);
        assert_eq!(soft_range_round_up(0.0, 1.0), 0.0);
    }
}
