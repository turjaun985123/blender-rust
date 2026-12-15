//! Interface inspection queries: button/block/region state and
//! spatial hit-testing (`button_is_*`, `*_find_mouse_over`, ...).
//!
//! Buttons, blocks and regions are stand-ins carrying the fields the
//! queries read. Coordinate conversion between window, region and
//! block space is represented by per-block offsets and a region
//! window rect plus View2D mask/scroller state, so the hit-testing
//! order (blocks front to back, buttons in reverse) and the pie-menu
//! segment math match upstream.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_query.cc";
pub const ORIGINAL_LINES: u32 = 925;
pub const STATUS: &str =
    "written-partial: live block/region pointers, window-to-block transforms and View2D scroller internals";

/// Button types referenced by the queries (`ButtonType` subset).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonType {
    But,
    ButToggle,
    Toggle,
    IconToggle,
    IconToggleN,
    ToggleN,
    Checkbox,
    CheckboxN,
    Row,
    Label,
    Sepr,
    SeprLine,
    Roundbox,
    ListBox,
    ListRow,
    Progress,
    TextBox,
    Text,
    Num,
    NumSlider,
    SearchMenu,
    PreviewTile,
    ViewItem,
    Curve,
    CurveProfile,
    TrackPreview,
    HsvCube,
    HsvCircle,
    ColorBand,
    Decorator,
    Menu,
    Color,
}

/// Emboss styles relevant to interactivity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbossType {
    Normal,
    None,
    NoneOrStatus,
}

/// Button flag bits (`UI_*` / `BUT_*` stand-ins).
pub mod but_flag {
    pub const HIDDEN: u64 = 1 << 0;
    pub const SCROLLED: u64 = 1 << 1;
    pub const HAS_ICON: u64 = 1 << 2;
    pub const ICON_PREVIEW: u64 = 1 << 3;
    pub const NO_UTF8: u64 = 1 << 4;
    pub const HAS_SEP_CHAR: u64 = 1 << 5;
    pub const ACTIVE_DEFAULT: u64 = 1 << 6;
}

/// Button draw-flag bits.
pub mod but_drawflag {
    pub const HAS_QUICK_TOOLTIP: u32 = 1 << 0;
    pub const ICON_REVERSE: u32 = 1 << 1;
    pub const ICON_LEFT: u32 = 1 << 2;
}

/// Drag flag bits.
pub mod but_dragflag {
    pub const FULL_BUT: u32 = 1 << 0;
}

/// Block flag bits (`BLOCK_*` stand-ins).
pub mod block_flag {
    pub const LOOP: u32 = 1 << 0;
    pub const KEEP_OPEN: u32 = 1 << 1;
    pub const POPOVER: u32 = 1 << 2;
    pub const PIE_MENU: u32 = 1 << 3;
    pub const POPUP: u32 = 1 << 4;
    pub const CLIP_EVENTS: u32 = 1 << 5;
    pub const CLIPTOP: u32 = 1 << 6;
    pub const CLIPBOTTOM: u32 = 1 << 7;
}

/// Separator character embedded in draw strings (`UI_SEP_CHAR`).
pub const SEP_CHAR: char = '\x1f';
/// Icon id for "no icon".
pub const ICON_NONE: i32 = 0;
/// Icon shown while a preview icon is still loading.
pub const ICON_PREVIEW_LOADING: i32 = 1;
/// Menu auto-scroll mouse margin (`UI_MENU_SCROLL_MOUSE`).
pub const MENU_SCROLL_MOUSE: f32 = 14.0;

/// Pie-menu direction (`RadialDirection`); angles in degrees,
/// counter-clockwise from east, in 45-degree steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadialDirection {
    None,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
    NorthWest,
}

impl RadialDirection {
    pub fn angle_degrees(self) -> Option<f32> {
        match self {
            RadialDirection::None => None,
            RadialDirection::East => Some(0.0),
            RadialDirection::NorthEast => Some(45.0),
            RadialDirection::North => Some(90.0),
            RadialDirection::NorthWest => Some(135.0),
            RadialDirection::West => Some(180.0),
            RadialDirection::SouthWest => Some(225.0),
            RadialDirection::South => Some(270.0),
            RadialDirection::SouthEast => Some(315.0),
        }
    }

    /// Next direction counter-clockwise (wrapping, skipping None).
    pub fn next(self) -> RadialDirection {
        use RadialDirection::*;
        match self {
            None => None,
            East => NorthEast,
            NorthEast => North,
            North => NorthWest,
            NorthWest => West,
            West => SouthWest,
            SouthWest => South,
            South => SouthEast,
            SouthEast => East,
        }
    }

    /// Previous direction clockwise (wrapping, skipping None).
    pub fn prev(self) -> RadialDirection {
        use RadialDirection::*;
        match self {
            None => None,
            East => SouthEast,
            SouthEast => South,
            South => SouthWest,
            SouthWest => West,
            West => NorthWest,
            NorthWest => North,
            North => NorthEast,
            NorthEast => East,
        }
    }

    /// Bit for direction masks (`1 << int(dir)` upstream; here an
    /// explicit stable bit per direction).
    pub fn mask_bit(self) -> u32 {
        match self {
            RadialDirection::None => 0,
            RadialDirection::East => 1 << 0,
            RadialDirection::NorthEast => 1 << 1,
            RadialDirection::North => 1 << 2,
            RadialDirection::NorthWest => 1 << 3,
            RadialDirection::West => 1 << 4,
            RadialDirection::SouthWest => 1 << 5,
            RadialDirection::South => 1 << 6,
            RadialDirection::SouthEast => 1 << 7,
        }
    }
}

/// `button_pie_dir`: unit vector for a pie direction.
pub fn button_pie_dir(dir: RadialDirection) -> Option<[f32; 2]> {
    let angle = dir.angle_degrees()?.to_radians();
    Some([angle.cos(), angle.sin()])
}

/// Float rectangle (`rctf` stand-in).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

impl RectF {
    pub fn new(xmin: f32, xmax: f32, ymin: f32, ymax: f32) -> Self {
        Self {
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }
    pub fn contains_pt(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn intersects(&self, other: &RectF) -> bool {
        self.xmin <= other.xmax
            && self.xmax >= other.xmin
            && self.ymin <= other.ymax
            && self.ymax >= other.ymin
    }
    pub fn pad(&mut self, pad_x: f32, pad_y: f32) {
        self.xmin -= pad_x;
        self.xmax += pad_x;
        self.ymin -= pad_y;
        self.ymax += pad_y;
    }
}

/// Integer rectangle (`rcti` stand-in).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl RectI {
    pub fn new(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> Self {
        Self {
            xmin,
            xmax,
            ymin,
            ymax,
        }
    }
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn contains_pt(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn intersects(&self, other: &RectI) -> bool {
        self.xmin <= other.xmax
            && self.xmax >= other.xmin
            && self.ymin <= other.ymax
            && self.ymax >= other.ymin
    }
}

/// RNA binding summary a query may need.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RnaBinding {
    /// Identity of the bound data (owner + path), for equality tests.
    pub data_id: String,
    pub property: String,
    pub is_array: bool,
    pub is_utf8: bool,
    pub is_password: bool,
}

/// View-item state for `ButtonType::ViewItem` buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewItemState {
    pub view_id: u64,
    pub interactive: bool,
    pub active: bool,
    pub search_highlight: bool,
}

/// Button stand-in with the fields the queries inspect.
#[derive(Debug, Clone, PartialEq)]
pub struct Button {
    pub button_type: ButtonType,
    pub rect: RectF,
    pub flag: u64,
    pub drawflag: u32,
    pub dragflag: u32,
    pub emboss: EmbossType,
    pub active: bool,
    pub icon: i32,
    pub iconadd: i32,
    pub icon_preview_loading: bool,
    pub drawstr: String,
    pub tip: Option<String>,
    pub has_tip_func: bool,
    pub draggable: bool,
    /// Text buttons using label style stay interactive without emboss.
    pub use_label_style: bool,
    pub pie_dir: RadialDirection,
    pub rna: Option<RnaBinding>,
    /// Operator idname bound to the button, if any.
    pub operator_idname: Option<String>,
    pub has_operator_properties: bool,
    /// Raw pointer identity stand-in (`but->poin`), for list rows
    /// bound to a plain index.
    pub poin_id: Option<u64>,
    /// List-row index is stored in `hardmax` upstream.
    pub hardmax: f32,
    pub view_item: Option<ViewItemState>,
    /// uiList identity for list-box buttons.
    pub list_id: Option<u64>,
}

impl Button {
    pub fn new(button_type: ButtonType, rect: RectF) -> Self {
        Self {
            button_type,
            rect,
            flag: 0,
            drawflag: 0,
            dragflag: 0,
            emboss: EmbossType::Normal,
            active: false,
            icon: ICON_NONE,
            iconadd: 0,
            icon_preview_loading: false,
            drawstr: String::new(),
            tip: None,
            has_tip_func: false,
            draggable: false,
            use_label_style: false,
            pie_dir: RadialDirection::None,
            rna: None,
            operator_idname: None,
            has_operator_properties: false,
            poin_id: None,
            hardmax: 0.0,
            view_item: None,
            list_id: None,
        }
    }
}

/// Pie-menu runtime data of a block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PieData {
    /// Current mouse direction as a unit vector.
    pub pie_dir: [f32; 2],
    /// Mask of directions that have buttons.
    pub pie_dir_mask: u32,
    /// Invalid direction (mouse too close to center).
    pub invalid_dir: bool,
}

/// Block stand-in: buttons plus window-space offset of block origin.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub buttons: Vec<Button>,
    pub flag: u32,
    pub rect: RectF,
    /// Window -> block translation: block = window - offset.
    pub window_offset: [f32; 2],
    pub pie_data: Option<PieData>,
}

impl Block {
    pub fn new(rect: RectF) -> Self {
        Self {
            buttons: Vec::new(),
            flag: 0,
            rect,
            window_offset: [0.0, 0.0],
            pie_data: None,
        }
    }

    pub fn window_to_block(&self, xy: [f32; 2]) -> [f32; 2] {
        [xy[0] - self.window_offset[0], xy[1] - self.window_offset[1]]
    }
}

/// Region stand-in.
#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub blocks: Vec<Block>,
    /// Window rect without margin.
    pub winrct: RectI,
    /// View2D mask in region space; empty (xmin == xmax) when unused.
    pub v2d_mask: RectI,
    /// Whether the point/rect is over the scroll bars.
    pub point_in_scrollers: bool,
    pub rect_in_scrollers: bool,
}

impl Region {
    pub fn new(winrct: RectI) -> Self {
        Self {
            blocks: Vec::new(),
            winrct,
            v2d_mask: RectI::new(0, 0, 0, 0),
            point_in_scrollers: false,
            rect_in_scrollers: false,
        }
    }
}

/* ------------------------------------------------------------------ */
/* Button state                                                        */

/// `button_is_editable`: everything except purely decorative types.
pub fn button_is_editable(but: &Button) -> bool {
    !matches!(
        but.button_type,
        ButtonType::Label
            | ButtonType::Sepr
            | ButtonType::SeprLine
            | ButtonType::Roundbox
            | ButtonType::ListBox
            | ButtonType::Progress
    )
}

/// `button_is_editable_as_text`.
pub fn button_is_editable_as_text(but: &Button) -> bool {
    matches!(
        but.button_type,
        ButtonType::TextBox
            | ButtonType::Text
            | ButtonType::Num
            | ButtonType::NumSlider
            | ButtonType::SearchMenu
    )
}

/// `button_is_toggle`.
pub fn button_is_toggle(but: &Button) -> bool {
    matches!(
        but.button_type,
        ButtonType::ButToggle
            | ButtonType::Toggle
            | ButtonType::IconToggle
            | ButtonType::IconToggleN
            | ButtonType::ToggleN
            | ButtonType::Checkbox
            | ButtonType::CheckboxN
            | ButtonType::Row
    )
}

/// `button_is_interactive_ex`. Labels/preview tiles count only when
/// draggable (or, for tooltips, when they have a tooltip); decorative
/// types, hidden and scrolled-out buttons never count; emboss-less
/// text needs label style or label-edit mode; list rows are excluded
/// in label-edit mode; view items defer to the item itself.
pub fn button_is_interactive_ex(but: &Button, labeledit: bool, for_tooltip: bool) -> bool {
    if matches!(but.button_type, ButtonType::Label | ButtonType::PreviewTile) {
        if for_tooltip {
            let has_tip = but.has_tip_func
                || but.tip.as_deref().is_some_and(|tip| !tip.is_empty());
            if !but.draggable && !has_tip {
                return false;
            }
        } else if !but.draggable {
            return false;
        }
    }
    if matches!(
        but.button_type,
        ButtonType::Roundbox | ButtonType::Sepr | ButtonType::SeprLine | ButtonType::ListBox
    ) {
        return false;
    }
    if but.flag & but_flag::HIDDEN != 0 {
        return false;
    }
    if but.flag & but_flag::SCROLLED != 0 {
        return false;
    }
    if but.button_type == ButtonType::Text
        && matches!(but.emboss, EmbossType::None | EmbossType::NoneOrStatus)
        && !labeledit
        && !but.use_label_style
    {
        return false;
    }
    if but.button_type == ButtonType::ListRow && labeledit {
        return false;
    }
    if but.button_type == ButtonType::ViewItem {
        return but.view_item.is_some_and(|item| item.interactive);
    }
    true
}

/// `button_is_interactive`.
pub fn button_is_interactive(but: &Button, labeledit: bool) -> bool {
    button_is_interactive_ex(but, labeledit, false)
}

/// `but_is_utf8`: RNA string property decides, else the flag.
pub fn but_is_utf8(but: &Button) -> bool {
    match &but.rna {
        Some(rna) => rna.is_utf8,
        None => but.flag & but_flag::NO_UTF8 == 0,
    }
}

/// `button_is_popover_once_compat` (behind `USE_UI_POPOVER_ONCE`).
pub fn button_is_popover_once_compat(but: &Button) -> bool {
    matches!(but.button_type, ButtonType::But | ButtonType::Decorator) || button_is_toggle(but)
}

/// `button_has_array_value`.
pub fn button_has_array_value(but: &Button) -> bool {
    but.rna.as_ref().is_some_and(|rna| rna.is_array)
}

/// Cached tool operator idname lookup (`but_is_tool`); the cache is
/// invalidated by `interface_tag_script_reload_queries`.
#[derive(Debug, Clone, Default)]
pub struct ToolOperatorCache {
    pub resolved_idname: Option<String>,
}

impl ToolOperatorCache {
    pub fn tag_script_reload(&mut self) {
        self.resolved_idname = None;
    }
}

/// `but_is_tool`: the button runs `WM_OT_tool_set_by_id`.
pub fn but_is_tool(but: &Button, cache: &mut ToolOperatorCache) -> bool {
    match &but.operator_idname {
        Some(idname) => {
            if cache.resolved_idname.is_none() {
                cache.resolved_idname = Some("WM_OT_tool_set_by_id".to_string());
            }
            cache.resolved_idname.as_deref() == Some(idname.as_str())
        }
        None => false,
    }
}

/// `but_has_quick_tooltip`.
pub fn but_has_quick_tooltip(but: &Button) -> bool {
    but.drawflag & but_drawflag::HAS_QUICK_TOOLTIP != 0
}

/// `button_icon`: none without the icon flag, a loading icon while a
/// preview loads, otherwise icon +/- iconadd (reverse toggles).
pub fn button_icon(but: &Button) -> i32 {
    if but.flag & but_flag::HAS_ICON == 0 {
        return ICON_NONE;
    }
    if but.icon_preview_loading {
        return ICON_PREVIEW_LOADING;
    }
    if but.drawflag & but_drawflag::ICON_REVERSE != 0 {
        but.icon - but.iconadd
    } else {
        but.icon + but.iconadd
    }
}

/// `button_is_cursor_warp`: continuous-mouse drag types.
pub fn button_is_cursor_warp(but: &Button, continuous_mouse: bool) -> bool {
    continuous_mouse
        && matches!(
            but.button_type,
            ButtonType::Num
                | ButtonType::NumSlider
                | ButtonType::TrackPreview
                | ButtonType::HsvCube
                | ButtonType::HsvCircle
                | ButtonType::Curve
                | ButtonType::CurveProfile
                | ButtonType::ColorBand
        )
}

/// `but_contains_password`.
pub fn but_contains_password(but: &Button) -> bool {
    but.rna.as_ref().is_some_and(|rna| rna.is_password)
}

/// `button_opens_link`.
pub fn button_opens_link(but: &Button) -> bool {
    but.has_operator_properties
        && matches!(
            but.operator_idname.as_deref(),
            Some("WM_OT_url_open") | Some("WM_OT_url_open_preset")
        )
}

/* ------------------------------------------------------------------ */
/* Button text                                                         */

/// `button_drawstr_len_without_sep_char` (byte length).
pub fn button_drawstr_len_without_sep_char(but: &Button) -> usize {
    if but.flag & but_flag::HAS_SEP_CHAR != 0 {
        if let Some(index) = but.drawstr.find(SEP_CHAR) {
            return index;
        }
    }
    but.drawstr.len()
}

/// `button_drawstr_without_sep_char`.
pub fn button_drawstr_without_sep_char(but: &Button) -> &str {
    &but.drawstr[..button_drawstr_len_without_sep_char(but)]
}

/// `button_tip_len_only_first_line` (byte length).
pub fn button_tip_len_only_first_line(but: &Button) -> usize {
    match &but.tip {
        None => 0,
        Some(tip) => tip.find('\n').unwrap_or(tip.len()),
    }
}

/* ------------------------------------------------------------------ */
/* Button spatial                                                      */

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

fn angle_signed(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] * b[1] - a[1] * b[0]).atan2(dot(a, b))
}

/// `but_isect_pie_seg`: is the mouse direction inside this button's
/// pie segment? Within 22.5 degrees always yes, beyond 45 always no;
/// in between, whichever of this direction or the adjacent one (8th
/// if present, else 4th) is closer wins, ties go to the larger
/// direction. A small bias keeps edge cases stable.
pub fn but_isect_pie_seg(block: &Block, but: &Button) -> bool {
    let Some(pie) = &block.pie_data else {
        return false;
    };
    if pie.invalid_dir {
        return false;
    }
    let Some(but_dir) = button_pie_dir(but.pie_dir) else {
        return false;
    };
    const ANGLE_4TH_COS: f32 = std::f32::consts::FRAC_1_SQRT_2; // cos 45
    const ANGLE_8TH_COS: f32 = 0.923_879_5; // cos 22.5
    const EPS_BIAS: f32 = 1e-4;

    let angle_but_cos = dot(but_dir, pie.pie_dir);
    if angle_but_cos < ANGLE_4TH_COS - EPS_BIAS {
        return false;
    }
    if angle_but_cos > ANGLE_8TH_COS + EPS_BIAS {
        return true;
    }
    let (dir_adjacent_8th, dir_adjacent_4th) = if angle_signed(but_dir, pie.pie_dir) < 0.0 {
        let eighth = but.pie_dir.prev();
        (eighth, eighth.prev())
    } else {
        let eighth = but.pie_dir.next();
        (eighth, eighth.next())
    };
    let has_8th = pie.pie_dir_mask & dir_adjacent_8th.mask_bit() != 0;
    let dir_adjacent = if has_8th {
        dir_adjacent_8th
    } else {
        dir_adjacent_4th
    };
    let adjacent_dir = button_pie_dir(dir_adjacent).unwrap_or([0.0, 0.0]);
    let angle_adjacent_cos = dot(adjacent_dir, pie.pie_dir);
    if angle_but_cos == angle_adjacent_cos {
        return but.pie_dir.mask_bit() > dir_adjacent.mask_bit();
    }
    angle_but_cos > angle_adjacent_cos
}

/// `button_contains_pt`: curve buttons get a 4px margin.
pub fn button_contains_pt(but: &Button, mx: f32, my: f32) -> bool {
    let mut rect = but.rect;
    if matches!(
        but.button_type,
        ButtonType::Curve | ButtonType::CurveProfile
    ) {
        rect.pad(4.0, 4.0);
    }
    rect.contains_pt(mx, my)
}

/// `button_contains_rect`.
pub fn button_contains_rect(but: &Button, rect: &RectF) -> bool {
    but.rect.intersects(rect)
}

/// `button_contains_point_px`: region check, then pie segment or
/// plain rect in block space.
pub fn button_contains_point_px(but: &Button, block: &Block, region: &Region, xy: [i32; 2]) -> bool {
    if !region_contains_point_px(region, xy) {
        return false;
    }
    let [mx, my] = block.window_to_block([xy[0] as f32, xy[1] as f32]);
    if but.pie_dir != RadialDirection::None {
        but_isect_pie_seg(block, but)
    } else {
        button_contains_pt(but, mx, my)
    }
}

/// `but_contains_point_px_icon`: hit-test only the icon part of the
/// button (full button for full-button drags, left square for
/// left-aligned icons, centered square otherwise).
pub fn but_contains_point_px_icon(but: &Button, block: &Block, xy: [i32; 2]) -> bool {
    let [bx, by] = block.window_to_block([xy[0] as f32, xy[1] as f32]);
    let (x, y) = (bx as i32, by as i32);
    let mut rect = RectI::new(
        but.rect.xmin as i32,
        but.rect.xmax as i32,
        but.rect.ymin as i32,
        but.rect.ymax as i32,
    );
    if but.dragflag & but_dragflag::FULL_BUT != 0 {
        // Whole button.
    } else if but.drawflag & but_drawflag::ICON_LEFT != 0 {
        rect.xmax = rect.xmin + rect.size_y();
    } else {
        let delta = rect.size_x() - rect.size_y();
        rect.xmin += delta / 2;
        rect.xmax -= delta / 2;
    }
    rect.contains_pt(x, y)
}

/* ------------------------------------------------------------------ */
/* Finding buttons                                                     */

/// Indices `(block, button)` of a found button.
pub type ButtonRef = (usize, usize);

/// `but_find`: first button (scanning blocks front to back, buttons
/// in reverse) accepted by the predicate.
pub fn but_find(region: &Region, predicate: &dyn Fn(&Button) -> bool) -> Option<ButtonRef> {
    for (block_index, block) in region.blocks.iter().enumerate() {
        for (button_index, but) in block.buttons.iter().enumerate().rev() {
            if predicate(but) {
                return Some((block_index, button_index));
            }
        }
    }
    None
}

/// `button_find_mouse_over_ex`: topmost interactive button under the
/// point. Blocks whose auto-scroll edge is hovered are skipped;
/// clip-events blocks stop the search when the point is inside them.
pub fn button_find_mouse_over_ex(
    region: &Region,
    xy: [i32; 2],
    labeledit: bool,
    for_tooltip: bool,
    predicate: Option<&dyn Fn(&Button) -> bool>,
) -> Option<ButtonRef> {
    if !region_contains_point_px(region, xy) {
        return None;
    }
    for (block_index, block) in region.blocks.iter().enumerate() {
        let [mx, my] = block.window_to_block([xy[0] as f32, xy[1] as f32]);
        if (block.flag & block_flag::CLIPTOP != 0
            && block.rect.ymax - MENU_SCROLL_MOUSE < my)
            || (block.flag & block_flag::CLIPBOTTOM != 0
                && block.rect.ymin + MENU_SCROLL_MOUSE > my)
        {
            continue;
        }
        for (button_index, but) in block.buttons.iter().enumerate().rev() {
            if let Some(predicate) = predicate {
                if !predicate(but) {
                    continue;
                }
            }
            if button_is_interactive_ex(but, labeledit, for_tooltip) {
                let hit = if but.pie_dir != RadialDirection::None {
                    but_isect_pie_seg(block, but)
                } else {
                    button_contains_pt(but, mx, my)
                };
                if hit {
                    return Some((block_index, button_index));
                }
            }
        }
        if block.flag & block_flag::CLIP_EVENTS != 0 && block.rect.contains_pt(mx, my) {
            break;
        }
    }
    None
}

/// `but_find_mouse_over` (Ctrl enables label editing).
pub fn but_find_mouse_over(region: &Region, xy: [i32; 2], ctrl: bool) -> Option<ButtonRef> {
    button_find_mouse_over_ex(region, xy, ctrl, false, None)
}

/// `button_find_rect_over`: first interactive button intersecting the
/// window-space rect (label-edit semantics, no pie support).
pub fn button_find_rect_over(region: &Region, rect_px: &RectI) -> Option<ButtonRef> {
    if !region_contains_rect_px(region, rect_px) {
        return None;
    }
    for (block_index, block) in region.blocks.iter().enumerate() {
        let [xmin, ymin] = block.window_to_block([rect_px.xmin as f32, rect_px.ymin as f32]);
        let [xmax, ymax] = block.window_to_block([rect_px.xmax as f32, rect_px.ymax as f32]);
        let rect_block = RectF::new(xmin, xmax, ymin, ymax);
        for (button_index, but) in block.buttons.iter().enumerate().rev() {
            if button_is_interactive(but, true) && button_contains_rect(but, &rect_block) {
                return Some((block_index, button_index));
            }
        }
        if block.flag & block_flag::CLIP_EVENTS != 0 && block.rect.intersects(&rect_block) {
            break;
        }
    }
    None
}

/// `listbox_find_mouse_over_ex`.
pub fn listbox_find_mouse_over_ex(region: &Region, xy: [i32; 2]) -> Option<ButtonRef> {
    if !region_contains_point_px(region, xy) {
        return None;
    }
    for (block_index, block) in region.blocks.iter().enumerate() {
        let [mx, my] = block.window_to_block([xy[0] as f32, xy[1] as f32]);
        for (button_index, but) in block.buttons.iter().enumerate().rev() {
            if but.button_type == ButtonType::ListBox && button_contains_pt(but, mx, my) {
                return Some((block_index, button_index));
            }
        }
    }
    None
}

/// `uilist_find_mouse_over`: the uiList id of the hovered list box.
pub fn uilist_find_mouse_over(region: &Region, xy: [i32; 2]) -> Option<u64> {
    let (block_index, button_index) = listbox_find_mouse_over_ex(region, xy)?;
    region.blocks[block_index].buttons[button_index].list_id
}

/// Do two buttons bind the same RNA data?
pub fn button_rna_equals(a: &Button, b: &Button) -> bool {
    match (&a.rna, &b.rna) {
        (Some(ra), Some(rb)) => ra.data_id == rb.data_id && ra.property == rb.property,
        _ => false,
    }
}

/// `listbox_contains_listrow`: same RNA binding, or same raw index
/// pointer when there is no RNA.
pub fn listbox_contains_listrow(listbox: &Button, listrow: &Button) -> bool {
    if listbox.rna.is_some() {
        button_rna_equals(listbox, listrow)
    } else {
        listbox.poin_id == listrow.poin_id
    }
}

/// `listrow_find_mouse_over`.
pub fn listrow_find_mouse_over(region: &Region, xy: [i32; 2]) -> Option<ButtonRef> {
    button_find_mouse_over_ex(region, xy, false, false, Some(&|but: &Button| {
        but.button_type == ButtonType::ListRow
    }))
}

/// `listrow_find_index`: the row of `listbox` whose stored index
/// (`hardmax`) equals `index`.
pub fn listrow_find_index(region: &Region, index: i32, listbox: &Button) -> Option<ButtonRef> {
    but_find(region, &|but: &Button| {
        but.button_type == ButtonType::ListRow
            && listbox_contains_listrow(listbox, but)
            && but.hardmax == index as f32
    })
}

/// `view_item_find_active`: active view item, optionally of one view.
pub fn view_item_find_active(region: &Region, view_id: Option<u64>) -> Option<ButtonRef> {
    but_find(region, &|but: &Button| {
        but.button_type == ButtonType::ViewItem
            && but.view_item.is_some_and(|item| {
                view_id.is_none_or(|view| item.view_id == view) && item.active
            })
    })
}

/// `view_item_find_search_highlight`.
pub fn view_item_find_search_highlight(region: &Region) -> Option<ButtonRef> {
    but_find(region, &|but: &Button| {
        but.button_type == ButtonType::ViewItem
            && but.view_item.is_some_and(|item| item.search_highlight)
    })
}

/* ------------------------------------------------------------------ */
/* Button relations within a block                                     */

/// `button_prev`: previous editable button before `index`.
pub fn button_prev(block: &Block, index: usize) -> Option<usize> {
    block.buttons[..index.min(block.buttons.len())]
        .iter()
        .rposition(|but| button_is_editable(but))
}

/// `button_next`: next editable button after `index`.
pub fn button_next(block: &Block, index: usize) -> Option<usize> {
    let start = index + 1;
    if start >= block.buttons.len() {
        return None;
    }
    block.buttons[start..]
        .iter()
        .position(|but| button_is_editable(but))
        .map(|offset| start + offset)
}

/// `button_first` / `button_last`: first/last editable button.
pub fn button_first(block: &Block) -> Option<usize> {
    block.buttons.iter().position(|but| button_is_editable(but))
}

pub fn button_last(block: &Block) -> Option<usize> {
    block.buttons.iter().rposition(|but| button_is_editable(but))
}

/* ------------------------------------------------------------------ */
/* Block state                                                         */

/// `block_active_but_get`.
pub fn block_active_but_get(block: &Block) -> Option<usize> {
    block.buttons.iter().position(|but| but.active)
}

/// `block_is_menu`: looping block without keep-open.
pub fn block_is_menu(block: &Block) -> bool {
    block.flag & block_flag::LOOP != 0 && block.flag & block_flag::KEEP_OPEN == 0
}

/// `block_is_popover` / `block_is_pie_menu` / `block_is_popup_any`.
pub fn block_is_popover(block: &Block) -> bool {
    block.flag & block_flag::POPOVER != 0
}

pub fn block_is_pie_menu(block: &Block) -> bool {
    block.flag & block_flag::PIE_MENU != 0
}

pub fn block_is_popup_any(block: &Block) -> bool {
    block_is_menu(block)
        || block_is_popover(block)
        || block_is_pie_menu(block)
        || block.flag & block_flag::POPUP != 0
}

fn next_non_separator(block: &Block, from: Option<usize>) -> Option<usize> {
    // Upstream returns null for a null button.
    let start = from? + 1;
    if start >= block.buttons.len() {
        return None;
    }
    block.buttons[start..]
        .iter()
        .position(|but| !matches!(but.button_type, ButtonType::Sepr | ButtonType::SeprLine))
        .map(|offset| start + offset)
}

/// `block_is_empty_ex`: no non-separator button beyond the first
/// (optionally skipping a title label, as popups have).
pub fn block_is_empty_ex(block: &Block, skip_title: bool) -> bool {
    let mut but = if block.buttons.is_empty() {
        None
    } else {
        Some(0)
    };
    if skip_title {
        but = next_non_separator(block, but);
        if let Some(index) = but {
            if block.buttons[index].button_type == ButtonType::Label {
                but = if index + 1 < block.buttons.len() {
                    Some(index + 1)
                } else {
                    None
                };
            }
        }
    }
    next_non_separator(block, but).is_none()
}

/// `block_is_empty`.
pub fn block_is_empty(block: &Block) -> bool {
    block_is_empty_ex(block, false)
}

/// `block_can_add_separator`: menus (not pie) only when the last
/// button is not already a separator.
pub fn block_can_add_separator(block: &Block) -> bool {
    if block_is_menu(block) && !block_is_pie_menu(block) {
        return block.buttons.last().is_some_and(|but| {
            !matches!(but.button_type, ButtonType::SeprLine | ButtonType::Sepr)
        });
    }
    true
}

/// `block_active_default_button_find` / `block_has_active_default_button`.
pub fn block_active_default_button_find(block: &Block) -> Option<usize> {
    block.buttons.iter().position(|but| {
        but.flag & but_flag::ACTIVE_DEFAULT != 0 && but.flag & but_flag::HIDDEN == 0
    })
}

pub fn block_has_active_default_button(block: &Block) -> bool {
    block_active_default_button_find(block).is_some()
}

/// `block_find_mouse_over_ex`: first block containing the point,
/// optionally only clip-events blocks.
pub fn block_find_mouse_over_ex(region: &Region, xy: [i32; 2], only_clip: bool) -> Option<usize> {
    if !region_contains_point_px(region, xy) {
        return None;
    }
    for (index, block) in region.blocks.iter().enumerate() {
        if only_clip && block.flag & block_flag::CLIP_EVENTS == 0 {
            continue;
        }
        let [mx, my] = block.window_to_block([xy[0] as f32, xy[1] as f32]);
        if block.rect.contains_pt(mx, my) {
            return Some(index);
        }
    }
    None
}

/* ------------------------------------------------------------------ */
/* Region / screen state and spatial                                   */

/// `region_find_active_but`.
pub fn region_find_active_but(region: &Region) -> Option<ButtonRef> {
    for (block_index, block) in region.blocks.iter().enumerate() {
        if let Some(button_index) = block_active_but_get(block) {
            return Some((block_index, button_index));
        }
    }
    None
}

/// `region_find_first_but_test_flag`.
pub fn region_find_first_but_test_flag(
    region: &Region,
    flag_include: u64,
    flag_exclude: u64,
) -> Option<ButtonRef> {
    for (block_index, block) in region.blocks.iter().enumerate() {
        for (button_index, but) in block.buttons.iter().enumerate() {
            if but.flag & flag_include == flag_include && but.flag & flag_exclude == 0 {
                return Some((block_index, button_index));
            }
        }
    }
    None
}

/// `region_contains_point_px`: inside the window rect, and (when a
/// View2D mask exists) inside the mask and not over the scroll bars.
pub fn region_contains_point_px(region: &Region, xy: [i32; 2]) -> bool {
    if !region.winrct.contains_pt(xy[0], xy[1]) {
        return false;
    }
    if region.v2d_mask.xmin != region.v2d_mask.xmax {
        let mx = xy[0] - region.winrct.xmin;
        let my = xy[1] - region.winrct.ymin;
        if !region.v2d_mask.contains_pt(mx, my) || region.point_in_scrollers {
            return false;
        }
    }
    true
}

/// `region_contains_rect_px`: rect version of the above.
pub fn region_contains_rect_px(region: &Region, rect_px: &RectI) -> bool {
    if !region.winrct.intersects(rect_px) {
        return false;
    }
    if region.v2d_mask.xmin != region.v2d_mask.xmax {
        let rect_region = RectI::new(
            rect_px.xmin - region.winrct.xmin,
            rect_px.xmax - region.winrct.xmin,
            rect_px.ymin - region.winrct.ymin,
            rect_px.ymax - region.winrct.ymin,
        );
        if !region.v2d_mask.intersects(&rect_region) || region.rect_in_scrollers {
            return false;
        }
    }
    true
}

/// `screen_region_find_mouse_over_ex`: first region whose window
/// rect contains the point.
pub fn screen_region_find_mouse_over_ex(regions: &[Region], xy: [i32; 2]) -> Option<usize> {
    regions
        .iter()
        .position(|region| region.winrct.contains_pt(xy[0], xy[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn but(button_type: ButtonType, rect: RectF) -> Button {
        Button::new(button_type, rect)
    }

    fn region_with(blocks: Vec<Block>) -> Region {
        let mut region = Region::new(RectI::new(0, 400, 0, 400));
        region.blocks = blocks;
        region
    }

    #[test]
    fn editable_and_toggle_classification() {
        let rect = RectF::new(0.0, 10.0, 0.0, 10.0);
        assert!(!button_is_editable(&but(ButtonType::Label, rect)));
        assert!(!button_is_editable(&but(ButtonType::ListBox, rect)));
        assert!(button_is_editable(&but(ButtonType::Num, rect)));
        assert!(button_is_editable_as_text(&but(ButtonType::SearchMenu, rect)));
        assert!(!button_is_editable_as_text(&but(ButtonType::Checkbox, rect)));
        assert!(button_is_toggle(&but(ButtonType::CheckboxN, rect)));
        assert!(button_is_toggle(&but(ButtonType::Row, rect)));
        assert!(!button_is_toggle(&but(ButtonType::Num, rect)));
    }

    #[test]
    fn interactive_rules() {
        let rect = RectF::new(0.0, 10.0, 0.0, 10.0);
        // Label: only when draggable, or with a tooltip for tooltips.
        let mut label = but(ButtonType::Label, rect);
        assert!(!button_is_interactive(&label, false));
        assert!(!button_is_interactive_ex(&label, false, true));
        label.tip = Some("hint".into());
        assert!(button_is_interactive_ex(&label, false, true));
        assert!(!button_is_interactive(&label, false));
        label.draggable = true;
        assert!(button_is_interactive(&label, false));

        // Hidden / scrolled / decorative.
        let mut num = but(ButtonType::Num, rect);
        assert!(button_is_interactive(&num, false));
        num.flag |= but_flag::HIDDEN;
        assert!(!button_is_interactive(&num, false));
        num.flag = but_flag::SCROLLED;
        assert!(!button_is_interactive(&num, false));
        assert!(!button_is_interactive(&but(ButtonType::SeprLine, rect), false));

        // Emboss-less text.
        let mut text = but(ButtonType::Text, rect);
        text.emboss = EmbossType::None;
        assert!(!button_is_interactive(&text, false));
        assert!(button_is_interactive(&text, true));
        text.use_label_style = true;
        assert!(button_is_interactive(&text, false));

        // List row in label-edit mode; view item delegation.
        let row = but(ButtonType::ListRow, rect);
        assert!(button_is_interactive(&row, false));
        assert!(!button_is_interactive(&row, true));
        let mut item = but(ButtonType::ViewItem, rect);
        item.view_item = Some(ViewItemState {
            view_id: 1,
            interactive: false,
            active: true,
            search_highlight: false,
        });
        assert!(!button_is_interactive(&item, false));
    }

    #[test]
    fn icon_resolution() {
        let rect = RectF::new(0.0, 10.0, 0.0, 10.0);
        let mut button = but(ButtonType::But, rect);
        button.icon = 42;
        assert_eq!(button_icon(&button), ICON_NONE);
        button.flag |= but_flag::HAS_ICON;
        button.iconadd = 1;
        assert_eq!(button_icon(&button), 43);
        button.drawflag |= but_drawflag::ICON_REVERSE;
        assert_eq!(button_icon(&button), 41);
        button.icon_preview_loading = true;
        assert_eq!(button_icon(&button), ICON_PREVIEW_LOADING);
    }

    #[test]
    fn pie_segment_hit_testing() {
        let mut block = Block::new(RectF::new(-100.0, 100.0, -100.0, 100.0));
        block.flag |= block_flag::PIE_MENU;
        let mut north = but(ButtonType::But, RectF::new(-10.0, 10.0, 40.0, 60.0));
        north.pie_dir = RadialDirection::North;
        // Mouse pointing north-east-ish but closer to north.
        block.pie_data = Some(PieData {
            pie_dir: [0.38, 0.92],
            pie_dir_mask: RadialDirection::North.mask_bit()
                | RadialDirection::NorthEast.mask_bit(),
            invalid_dir: false,
        });
        assert!(but_isect_pie_seg(&block, &north));
        // Mouse pointing east: outside the north segment.
        block.pie_data.as_mut().unwrap().pie_dir = [1.0, 0.0];
        assert!(!but_isect_pie_seg(&block, &north));
        // Invalid direction never hits.
        block.pie_data.as_mut().unwrap().pie_dir = [0.0, 1.0];
        block.pie_data.as_mut().unwrap().invalid_dir = true;
        assert!(!but_isect_pie_seg(&block, &north));
        assert_eq!(button_pie_dir(RadialDirection::East), Some([1.0, 0.0]));
        assert_eq!(button_pie_dir(RadialDirection::None), None);
    }

    #[test]
    fn mouse_over_picks_topmost_and_respects_clip() {
        let mut back = Block::new(RectF::new(0.0, 200.0, 0.0, 200.0));
        back.buttons
            .push(but(ButtonType::But, RectF::new(0.0, 100.0, 0.0, 50.0)));
        let mut front = Block::new(RectF::new(0.0, 200.0, 0.0, 200.0));
        front
            .buttons
            .push(but(ButtonType::But, RectF::new(0.0, 100.0, 0.0, 50.0)));
        front
            .buttons
            .push(but(ButtonType::But, RectF::new(0.0, 100.0, 0.0, 50.0)));
        let region = region_with(vec![back, front]);
        // First block wins; within it, the last button.
        assert_eq!(but_find_mouse_over(&region, [10, 10], false), Some((0, 0)));
        assert_eq!(but_find_mouse_over(&region, [300, 300], false), None);

        // Clip-events block with no hit stops the search.
        let mut clip = Block::new(RectF::new(0.0, 200.0, 0.0, 200.0));
        clip.flag |= block_flag::CLIP_EVENTS;
        let mut behind = Block::new(RectF::new(0.0, 200.0, 0.0, 200.0));
        behind
            .buttons
            .push(but(ButtonType::But, RectF::new(0.0, 100.0, 0.0, 50.0)));
        let region = region_with(vec![clip, behind]);
        assert_eq!(but_find_mouse_over(&region, [10, 10], false), None);
    }

    #[test]
    fn listrow_and_view_item_finding() {
        let mut block = Block::new(RectF::new(0.0, 200.0, 0.0, 200.0));
        let mut listbox = but(ButtonType::ListBox, RectF::new(0.0, 100.0, 0.0, 100.0));
        listbox.list_id = Some(7);
        listbox.poin_id = Some(99);
        block.buttons.push(listbox.clone());
        for index in 0..3 {
            let mut row = but(
                ButtonType::ListRow,
                RectF::new(0.0, 100.0, index as f32 * 20.0, index as f32 * 20.0 + 20.0),
            );
            row.poin_id = Some(99);
            row.hardmax = index as f32;
            block.buttons.push(row);
        }
        let mut item = but(ButtonType::ViewItem, RectF::new(0.0, 50.0, 150.0, 170.0));
        item.view_item = Some(ViewItemState {
            view_id: 3,
            interactive: true,
            active: true,
            search_highlight: true,
        });
        block.buttons.push(item);
        let region = region_with(vec![block]);

        assert_eq!(uilist_find_mouse_over(&region, [10, 10]), Some(7));
        assert_eq!(listrow_find_index(&region, 2, &listbox), Some((0, 3)));
        assert_eq!(listrow_find_index(&region, 5, &listbox), None);
        assert_eq!(view_item_find_active(&region, Some(3)), Some((0, 4)));
        assert_eq!(view_item_find_active(&region, Some(4)), None);
        assert_eq!(view_item_find_search_highlight(&region), Some((0, 4)));
    }

    #[test]
    fn block_emptiness_and_separator_rules() {
        let rect = RectF::new(0.0, 10.0, 0.0, 10.0);
        let mut block = Block::new(RectF::new(0.0, 100.0, 0.0, 100.0));
        assert!(block_is_empty(&block));
        block.buttons.push(but(ButtonType::Label, rect));
        assert!(block_is_empty_ex(&block, true));
        assert!(block_is_empty(&block)); // only the first button
        block.buttons.push(but(ButtonType::Sepr, rect));
        assert!(block_is_empty_ex(&block, true));
        block.buttons.push(but(ButtonType::But, rect));
        assert!(!block_is_empty_ex(&block, true));

        let mut menu = Block::new(RectF::new(0.0, 100.0, 0.0, 100.0));
        menu.flag |= block_flag::LOOP;
        assert!(block_is_menu(&menu));
        assert!(!block_can_add_separator(&menu)); // no buttons yet
        menu.buttons.push(but(ButtonType::But, rect));
        assert!(block_can_add_separator(&menu));
        menu.buttons.push(but(ButtonType::SeprLine, rect));
        assert!(!block_can_add_separator(&menu));
        menu.flag |= block_flag::KEEP_OPEN;
        assert!(!block_is_menu(&menu));
        assert!(block_can_add_separator(&menu));
    }

    #[test]
    fn text_and_region_queries() {
        let rect = RectF::new(0.0, 10.0, 0.0, 10.0);
        let mut button = but(ButtonType::But, rect);
        button.drawstr = format!("Name{SEP_CHAR}extra");
        button.flag |= but_flag::HAS_SEP_CHAR;
        assert_eq!(button_drawstr_without_sep_char(&button), "Name");
        button.tip = Some("first\nsecond".into());
        assert_eq!(button_tip_len_only_first_line(&button), 5);
        button.tip = None;
        assert_eq!(button_tip_len_only_first_line(&button), 0);

        let mut region = Region::new(RectI::new(100, 300, 100, 300));
        assert!(region_contains_point_px(&region, [150, 150]));
        assert!(!region_contains_point_px(&region, [50, 150]));
        region.v2d_mask = RectI::new(0, 180, 0, 200);
        assert!(region_contains_point_px(&region, [150, 150]));
        assert!(!region_contains_point_px(&region, [290, 150])); // in scroller area
        region.point_in_scrollers = true;
        assert!(!region_contains_point_px(&region, [150, 150]));
    }

    #[test]
    fn prev_next_and_active_default() {
        let rect = RectF::new(0.0, 10.0, 0.0, 10.0);
        let mut block = Block::new(RectF::new(0.0, 100.0, 0.0, 100.0));
        block.buttons.push(but(ButtonType::Label, rect));
        block.buttons.push(but(ButtonType::Num, rect));
        block.buttons.push(but(ButtonType::Sepr, rect));
        let mut default_but = but(ButtonType::But, rect);
        default_but.flag |= but_flag::ACTIVE_DEFAULT;
        block.buttons.push(default_but);
        assert_eq!(button_first(&block), Some(1));
        assert_eq!(button_last(&block), Some(3));
        assert_eq!(button_next(&block, 1), Some(3));
        assert_eq!(button_prev(&block, 3), Some(1));
        assert_eq!(button_next(&block, 3), None);
        assert!(block_has_active_default_button(&block));
        block.buttons[3].flag |= but_flag::HIDDEN;
        assert!(!block_has_active_default_button(&block));
    }
}
