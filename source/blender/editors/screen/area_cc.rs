//! Rust port of `source/blender/editors/screen/area.cc`.
//! Area/region core logic over stand-ins: redraw tagging, action
//! zones, region overlap rules, region-rect layout (recursive
//! remainder carving), header/global sizes, workspace status items,
//! space swapping, search filters, panel categories, visible rect,
//! grid lines, metadata fields and snap-size application.

pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/area.cc";
pub const ORIGINAL_LINES: u32 = 4929;
pub const STATUS: &str = "written-partial: panel layout/draw internals, UI block drawing, GPU region draw, message-bus and handler registration omitted";

pub const HEADER_PADDING_Y: i32 = 6;

// Space types (subset used by the overlap table).
pub const SPACE_EMPTY: i32 = 0;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_IMAGE: i32 = 2;
pub const SPACE_NODE: i32 = 3;
pub const SPACE_PROPERTIES: i32 = 4;
pub const SPACE_USERPREF: i32 = 5;

// Region types (subset).
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_TYPE_CHANNELS: i32 = 2;
pub const RGN_TYPE_TEMPORARY: i32 = 3;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_TOOLS: i32 = 5;
pub const RGN_TYPE_TOOL_PROPS: i32 = 6;
pub const RGN_TYPE_FOOTER: i32 = 7;
pub const RGN_TYPE_TOOL_HEADER: i32 = 8;
pub const RGN_TYPE_ASSET_SHELF: i32 = 9;
pub const RGN_TYPE_ASSET_SHELF_HEADER: i32 = 10;
pub const RGN_TYPE_HUD: i32 = 11;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

impl Rcti {
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn intersect(&self, other: &Rcti) -> Rcti {
        Rcti {
            xmin: self.xmin.max(other.xmin),
            xmax: self.xmax.min(other.xmax),
            ymin: self.ymin.max(other.ymin),
            ymax: self.ymax.min(other.ymax),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionAlign {
    None,
    Top,
    Bottom,
    Left,
    Right,
    Float,
}

pub mod region_flags {
    pub const REDRAW: u32 = 1 << 0;
    pub const REDRAW_NO_REBUILD: u32 = 1 << 1;
    pub const REFRESH_UI: u32 = 1 << 2;
    pub const REDRAW_EDITOR_OVERLAYS: u32 = 1 << 3;
    pub const SEARCH_FILTER_UPDATE: u32 = 1 << 4;
    pub const SEARCH_FILTER_ACTIVE: u32 = 1 << 5;
    pub const HIDDEN: u32 = 1 << 6;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub region_type: i32,
    pub alignment: RegionAlign,
    pub size_x: i16,
    pub size_y: i16,
    pub winx: i32,
    pub winy: i32,
    pub winrct: Rcti,
    pub flag: u32,
    pub overlap: bool,
    pub visible: bool,
    pub split_prev: bool,
    pub search_filter: String,
    pub uses_panel_categories_search: bool,
    pub partial_redraw: Option<Rcti>,
    pub snap_size: Option<fn(&Region, i32, i32) -> i32>,
}

impl Region {
    pub fn new(region_type: i32, alignment: RegionAlign, size_x: i16, size_y: i16) -> Self {
        Self {
            region_type,
            alignment,
            size_x,
            size_y,
            winx: 0,
            winy: 0,
            winrct: Rcti::default(),
            flag: 0,
            overlap: false,
            visible: true,
            split_prev: false,
            search_filter: String::new(),
            uses_panel_categories_search: false,
            partial_redraw: None,
            snap_size: None,
        }
    }
    pub fn tag_redraw(&mut self) {
        self.flag |= region_flags::REDRAW;
    }
    pub fn tag_redraw_no_rebuild(&mut self) {
        self.flag |= region_flags::REDRAW | region_flags::REDRAW_NO_REBUILD;
    }
    pub fn tag_refresh_ui(&mut self) {
        self.flag |= region_flags::REFRESH_UI;
    }
    pub fn tag_redraw_editor_overlays(&mut self) {
        self.flag |= region_flags::REDRAW_EDITOR_OVERLAYS;
    }
    pub fn tag_redraw_partial(&mut self, rect: Rcti, rebuild: bool) {
        self.partial_redraw = Some(match self.partial_redraw {
            Some(old) => Rcti {
                xmin: old.xmin.min(rect.xmin),
                xmax: old.xmax.max(rect.xmax),
                ymin: old.ymin.min(rect.ymin),
                ymax: old.ymax.max(rect.ymax),
            },
            None => rect,
        });
        if rebuild {
            self.tag_redraw();
        } else {
            self.tag_redraw_no_rebuild();
        }
    }
    pub fn clear_redraw_tags(&mut self) {
        self.flag &= !(region_flags::REDRAW
            | region_flags::REDRAW_NO_REBUILD
            | region_flags::REFRESH_UI
            | region_flags::REDRAW_EDITOR_OVERLAYS);
        self.partial_redraw = None;
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Area {
    pub space_type: i32,
    pub regions: Vec<Region>,
    pub totrct: Rcti,
    pub status_text: Option<String>,
    pub is_global: bool,
    pub global_cur_fixed_height: f32,
    pub global_size_min: f32,
    pub global_size_max: f32,
    pub prev_space_type: Option<i32>,
    pub space_data_id: usize,
}

impl Area {
    pub fn tag_redraw(&mut self) {
        for r in &mut self.regions {
            r.tag_redraw();
        }
    }
    pub fn tag_redraw_no_rebuild(&mut self) {
        for r in &mut self.regions {
            r.tag_redraw_no_rebuild();
        }
    }
    pub fn tag_redraw_region_type(&mut self, region_type: i32) {
        for r in &mut self.regions {
            if r.region_type == region_type {
                r.tag_redraw();
            }
        }
    }
    pub fn tag_refresh(&mut self) {
        for r in &mut self.regions {
            r.tag_refresh_ui();
            r.tag_redraw();
        }
    }
    pub fn find_region(&self, region_type: i32) -> Option<usize> {
        self.regions.iter().position(|r| r.region_type == region_type)
    }
    pub fn has_shared_border(&self, other: &Area) -> bool {
        let (a, b) = (self.totrct, other.totrct);
        (a.xmax == b.xmin || b.xmax == a.xmin)
            && a.ymin.max(b.ymin) < a.ymax.min(b.ymax)
            || (a.ymax == b.ymin || b.ymax == a.ymin)
                && a.xmin.max(b.xmin) < a.xmax.min(b.xmax)
    }
    pub fn is_pseudo_minimized(&self, header_size: i32) -> bool {
        self.totrct.size_y() + 1 <= header_size
    }
}

/// `ED_area_data_copy` / swap: space data identity moves between
/// areas (full-screen toggling preserves allocated data).
pub fn area_data_copy(dst: &mut Area, src: &Area) {
    dst.space_type = src.space_type;
    dst.space_data_id = src.space_data_id;
    dst.regions = src.regions.clone();
}

pub fn area_data_swap(a: &mut Area, b: &mut Area) {
    std::mem::swap(&mut a.space_type, &mut b.space_type);
    std::mem::swap(&mut a.space_data_id, &mut b.space_data_id);
    std::mem::swap(&mut a.regions, &mut b.regions);
}

/// Region visibility toggle with optional fade bookkeeping.
pub fn region_toggle_hidden(region: &mut Region, do_fade: bool) -> bool {
    region.visible = !region.visible;
    if region.visible {
        region.flag &= !region_flags::HIDDEN;
    } else {
        region.flag |= region_flags::HIDDEN;
    }
    region.tag_redraw();
    do_fade
}

/// Overlap table (`ED_region_is_overlap`): HUD always overlaps; the
/// user preference gates the rest; node/view3d/image editors overlap
/// side regions, view3d header only when its theme colour is
/// translucent.
pub fn region_is_overlap(
    space_type: i32,
    region_type: i32,
    user_overlap_pref: bool,
    view3d_header_alpha: u8,
) -> bool {
    if region_type == RGN_TYPE_HUD {
        return true;
    }
    if !user_overlap_pref {
        return false;
    }
    match space_type {
        SPACE_NODE => matches!(
            region_type,
            RGN_TYPE_TOOLS | RGN_TYPE_UI | RGN_TYPE_ASSET_SHELF | RGN_TYPE_ASSET_SHELF_HEADER
        ),
        SPACE_VIEW3D => {
            if region_type == RGN_TYPE_HEADER {
                return view3d_header_alpha != 255;
            }
            matches!(
                region_type,
                RGN_TYPE_TOOLS
                    | RGN_TYPE_UI
                    | RGN_TYPE_TOOL_PROPS
                    | RGN_TYPE_FOOTER
                    | RGN_TYPE_TOOL_HEADER
                    | RGN_TYPE_ASSET_SHELF
                    | RGN_TYPE_ASSET_SHELF_HEADER
            )
        }
        SPACE_IMAGE => matches!(
            region_type,
            RGN_TYPE_TOOLS
                | RGN_TYPE_UI
                | RGN_TYPE_TOOL_PROPS
                | RGN_TYPE_FOOTER
                | RGN_TYPE_TOOL_HEADER
                | RGN_TYPE_ASSET_SHELF
                | RGN_TYPE_ASSET_SHELF_HEADER
        ),
        _ => false,
    }
}

/// Does a rect fit `size` along an axis (region_rect_recursive helper)?
pub fn rct_fits(rect: &Rcti, vertical_axis: bool, size: i32) -> bool {
    if vertical_axis {
        rect.size_x() >= size
    } else {
        rect.size_y() >= size
    }
}

/// Recursive region layout: carve aligned regions off the remainder
/// in order; overlapping regions carve from a separate overlap
/// remainder so the main window region keeps full size underneath.
/// Returns the final window-region rect.
pub fn region_rect_layout(area: &mut Area, ui_scale: f32) -> Rcti {
    let mut remainder = area.totrct;
    let mut overlap_remainder = area.totrct;
    for region in &mut area.regions {
        if !region.visible {
            region.winx = 0;
            region.winy = 0;
            region.winrct = Rcti {
                xmin: remainder.xmin,
                xmax: remainder.xmin,
                ymin: remainder.ymin,
                ymax: remainder.ymin,
            };
            continue;
        }
        let size_x = (region.size_x as f32 * ui_scale).round() as i32;
        let size_y = (region.size_y as f32 * ui_scale).round() as i32;
        let target = if region.overlap { &mut overlap_remainder } else { &mut remainder };
        match region.alignment {
            RegionAlign::Top => {
                let h = size_y.min(target.size_y() + 1);
                region.winrct = Rcti {
                    xmin: target.xmin,
                    xmax: target.xmax,
                    ymin: target.ymax - h + 1,
                    ymax: target.ymax,
                };
                target.ymax -= h;
            }
            RegionAlign::Bottom => {
                let h = size_y.min(target.size_y() + 1);
                region.winrct = Rcti {
                    xmin: target.xmin,
                    xmax: target.xmax,
                    ymin: target.ymin,
                    ymax: target.ymin + h - 1,
                };
                target.ymin += h;
            }
            RegionAlign::Left => {
                let w = size_x.min(target.size_x() + 1);
                region.winrct = Rcti {
                    xmin: target.xmin,
                    xmax: target.xmin + w - 1,
                    ymin: target.ymin,
                    ymax: target.ymax,
                };
                target.xmin += w;
            }
            RegionAlign::Right => {
                let w = size_x.min(target.size_x() + 1);
                region.winrct = Rcti {
                    xmin: target.xmax - w + 1,
                    xmax: target.xmax,
                    ymin: target.ymin,
                    ymax: target.ymax,
                };
                target.xmax -= w;
            }
            RegionAlign::None | RegionAlign::Float => {
                region.winrct = *target;
            }
        }
        region.winx = region.winrct.size_x() + 1;
        region.winy = region.winrct.size_y() + 1;
    }
    remainder
}

/// Maximum size a scaling region may grow to: area extent minus
/// opposite-side regions (headers/footers count against top/bottom),
/// or the split-prev pair extent; result in unscaled units.
pub fn area_max_region_size(
    area: &Area,
    scale_idx: usize,
    edge_horizontal: bool,
    ui_scale: f32,
    pixel_size: i32,
) -> i32 {
    let scale = &area.regions[scale_idx];
    let dist;
    if scale.split_prev && scale_idx > 0 {
        let prev = &area.regions[scale_idx - 1];
        dist = if matches!(scale.alignment, RegionAlign::Top | RegionAlign::Bottom) {
            prev.winy + scale.winy - pixel_size
        } else {
            prev.winx + scale.winx - pixel_size
        };
    } else {
        let mut d = if edge_horizontal {
            area.totrct.size_x()
        } else {
            area.totrct.size_y()
        };
        for (i, region) in area.regions.iter().enumerate() {
            if i == scale_idx {
                continue;
            }
            let opposite = match (scale.alignment, region.alignment) {
                (RegionAlign::Left, RegionAlign::Right)
                | (RegionAlign::Right, RegionAlign::Left) => Some(region.winx),
                (RegionAlign::Top, RegionAlign::Bottom)
                | (RegionAlign::Bottom, RegionAlign::Top) => Some(region.winy),
                (RegionAlign::Top, _) | (RegionAlign::Bottom, _)
                    if matches!(
                        region.region_type,
                        RGN_TYPE_HEADER
                            | RGN_TYPE_TOOL_HEADER
                            | RGN_TYPE_FOOTER
                            | RGN_TYPE_ASSET_SHELF_HEADER
                    ) =>
                {
                    Some(region.winy)
                }
                _ => None,
            };
            if let Some(v) = opposite {
                d -= v;
            }
        }
        dist = d;
    }
    (dist as f32 / ui_scale) as i32
}

pub fn area_header_size(widget_unit: i32, ui_scale: f32) -> i32 {
    widget_unit + (ui_scale * HEADER_PADDING_Y as f32) as i32
}

pub fn area_footer_size(widget_unit: i32, ui_scale: f32) -> i32 {
    area_header_size(widget_unit, ui_scale)
}

pub fn area_global_size_y(area: &Area, ui_scale: f32) -> i32 {
    (area.global_cur_fixed_height * ui_scale).round() as i32
}

pub fn area_global_min_size_y(area: &Area, ui_scale: f32) -> i32 {
    (area.global_size_min * ui_scale).round() as i32
}

pub fn area_global_max_size_y(area: &Area, ui_scale: f32) -> i32 {
    (area.global_size_max * ui_scale).round() as i32
}

pub fn region_global_size_y(widget_unit: i32, ui_scale: f32) -> i32 {
    area_header_size(widget_unit, ui_scale)
}

/// Action zones: edge/tab/scroll/fullscreen/quadview hotspots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AZoneType {
    Region,
    RegionScroll,
    Fullscreen,
    Quadview,
    Area,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AZone {
    pub zone_type: AZoneType,
    pub rect: Rcti,
    pub alpha: f32,
}

/// Zone alpha by cursor distance (fade-in 5, fade-out 6.5 widget units).
pub fn azone_alpha(dist: f32, widget_unit: f32) -> f32 {
    let inner = 5.0 * widget_unit;
    let outer = 6.5 * widget_unit;
    if dist <= inner {
        1.0
    } else if dist >= outer {
        0.0
    } else {
        1.0 - (dist - inner) / (outer - inner)
    }
}

pub fn area_actionzone_find_xy(zones: &[AZone], xy: [i32; 2]) -> Option<usize> {
    zones.iter().position(|z| z.rect.contains(xy[0], xy[1]))
}

/// Arrow triangle points for an action-zone edge indicator.
pub fn azone_arrow_points(rect: &Rcti, edge: RegionAlign, size: f32) -> [[f32; 2]; 3] {
    let cx = (rect.xmin + rect.xmax) as f32 * 0.5;
    let cy = (rect.ymin + rect.ymax) as f32 * 0.5;
    match edge {
        RegionAlign::Left => [[cx - size, cy], [cx + size, cy - size], [cx + size, cy + size]],
        RegionAlign::Right => [[cx + size, cy], [cx - size, cy - size], [cx - size, cy + size]],
        RegionAlign::Top => [[cx, cy + size], [cx - size, cy - size], [cx + size, cy - size]],
        _ => [[cx, cy - size], [cx - size, cy + size], [cx + size, cy + size]],
    }
}

/// Workspace status bar items (`WorkspaceStatus` builder).
#[derive(Debug, Clone, PartialEq)]
pub enum StatusItem {
    Text { text: String, icon1: i32, icon2: i32 },
    Separator { factor: f32 },
    Range { text: String, icon1: i32, icon2: i32 },
    Bool { text: String, value: bool, icon_true: i32, icon_false: i32 },
    OpModal { text: String, icon: i32 },
    ModalKeymap { text: String },
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorkspaceStatus {
    pub items: Vec<StatusItem>,
}

impl WorkspaceStatus {
    pub fn item(&mut self, text: &str, icon1: i32, icon2: i32) {
        self.items.push(StatusItem::Text { text: text.to_string(), icon1, icon2 });
    }
    pub fn separator(&mut self, factor: f32) {
        self.items.push(StatusItem::Separator { factor });
    }
    pub fn range(&mut self, text: &str, icon1: i32, icon2: i32) {
        self.items.push(StatusItem::Range { text: text.to_string(), icon1, icon2 });
    }
    pub fn item_bool(&mut self, text: &str, value: bool, icon_true: i32, icon_false: i32) {
        self.items.push(StatusItem::Bool { text: text.to_string(), value, icon_true, icon_false });
    }
    pub fn opmodal(&mut self, text: &str, icon: i32) {
        self.items.push(StatusItem::OpModal { text: text.to_string(), icon });
    }
    pub fn modal_keymap(&mut self, text: &str) {
        self.items.push(StatusItem::ModalKeymap { text: text.to_string() });
    }
    /// Plain-text rendering used for the status region fallback.
    pub fn render_text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for item in &self.items {
            match item {
                StatusItem::Text { text, .. }
                | StatusItem::Range { text, .. }
                | StatusItem::OpModal { text, .. }
                | StatusItem::ModalKeymap { text } => parts.push(text.clone()),
                StatusItem::Bool { text, value, .. } => {
                    parts.push(format!("{text}: {}", if *value { "On" } else { "Off" }))
                }
                StatusItem::Separator { .. } => parts.push("|".to_string()),
            }
        }
        parts.join("  ")
    }
}

/// Header/tool-header alignment preservation across space swaps
/// (`RegionTypeAlignInfo`): remember which side headers were on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RegionTypeAlignInfo {
    pub header_align: Option<RegionAlign>,
    pub tool_header_align: Option<RegionAlign>,
    pub footer_align: Option<RegionAlign>,
}

pub fn region_align_info_from_area(area: &Area) -> RegionTypeAlignInfo {
    let mut info = RegionTypeAlignInfo::default();
    for r in &area.regions {
        match r.region_type {
            RGN_TYPE_HEADER => info.header_align = Some(r.alignment),
            RGN_TYPE_TOOL_HEADER => info.tool_header_align = Some(r.alignment),
            RGN_TYPE_FOOTER => info.footer_align = Some(r.alignment),
            _ => {}
        }
    }
    info
}

pub fn region_align_info_to_area(info: &RegionTypeAlignInfo, area: &mut Area) {
    for r in &mut area.regions {
        let align = match r.region_type {
            RGN_TYPE_HEADER => info.header_align,
            RGN_TYPE_TOOL_HEADER => info.tool_header_align,
            RGN_TYPE_FOOTER => info.footer_align,
            _ => None,
        };
        if let Some(a) = align {
            r.alignment = a;
        }
    }
}

/// Swap space types between two areas, preserving header alignment.
pub fn area_swap_space(a: &mut Area, b: &mut Area) {
    let info_a = region_align_info_from_area(a);
    let info_b = region_align_info_from_area(b);
    area_data_swap(a, b);
    region_align_info_to_area(&info_b, a);
    region_align_info_to_area(&info_a, b);
}

/// Change an area to a new space type, remembering the previous one.
pub fn area_new_space(area: &mut Area, new_type: i32) {
    if area.space_type != new_type {
        area.prev_space_type = Some(area.space_type);
        area.space_type = new_type;
    }
}

pub fn area_prev_space(area: &mut Area) -> bool {
    match area.prev_space_type.take() {
        Some(prev) => {
            area.prev_space_type = Some(area.space_type);
            area.space_type = prev;
            true
        }
        None => false,
    }
}

/// Search-filter source selection and active-flag update.
pub fn area_region_search_filter<'a>(
    area: &'a Area,
    region: &'a Region,
    properties_filter: Option<&'a str>,
    userpref_filter: Option<&'a str>,
) -> Option<&'a str> {
    if region.uses_panel_categories_search {
        return Some(&region.search_filter);
    }
    if region.region_type == RGN_TYPE_WINDOW {
        match area.space_type {
            SPACE_PROPERTIES => return properties_filter,
            SPACE_USERPREF => return userpref_filter,
            _ => {}
        }
    }
    None
}

pub fn region_search_filter_update(region: &mut Region, filter: Option<&str>) {
    region.flag |= region_flags::SEARCH_FILTER_UPDATE;
    let active = (region.uses_panel_categories_search
        || region.region_type == RGN_TYPE_WINDOW)
        && filter.map(|f| !f.is_empty()).unwrap_or(false);
    if active {
        region.flag |= region_flags::SEARCH_FILTER_ACTIVE;
    } else {
        region.flag &= !region_flags::SEARCH_FILTER_ACTIVE;
    }
}

/// Panel category collection: unique categories in first-seen order.
pub fn panel_categories_collect<'a>(panels: &[(&'a str, bool)]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for (category, poll_ok) in panels {
        if *poll_ok && !category.is_empty() && !out.contains(category) {
            out.push(category);
        }
    }
    out
}

/// Panel draw width from max width, clamped to region width.
pub fn panel_draw_width(max_width: i32, region_width: i32, ui_scale: f32) -> i32 {
    let wanted = (max_width as f32 * ui_scale).round() as i32;
    wanted.min(region_width).max(0)
}

/// Visible rect of a region: window rect clipped by overlapping
/// regions that cover it.
pub fn region_visible_rect(region: &Region, overlappers: &[Region]) -> Rcti {
    let mut rect = region.winrct;
    for o in overlappers {
        if !o.visible || !o.overlap {
            continue;
        }
        // Trim the side the overlapper sits on.
        match o.alignment {
            RegionAlign::Right if o.winrct.xmin > rect.xmin => {
                rect.xmax = rect.xmax.min(o.winrct.xmin - 1)
            }
            RegionAlign::Left if o.winrct.xmax < rect.xmax => {
                rect.xmin = rect.xmin.max(o.winrct.xmax + 1)
            }
            RegionAlign::Top if o.winrct.ymin > rect.ymin => {
                rect.ymax = rect.ymax.min(o.winrct.ymin - 1)
            }
            RegionAlign::Bottom if o.winrct.ymax < rect.ymax => {
                rect.ymin = rect.ymin.max(o.winrct.ymax + 1)
            }
            _ => {}
        }
    }
    rect
}

/// Grid line positions for `ED_region_grid_draw` at a zoom level:
/// step doubles/halves to stay near the target pixel spacing.
pub fn region_grid_lines(
    view_min: f32,
    view_max: f32,
    zoom: f32,
    target_px: f32,
) -> Vec<f32> {
    if zoom <= 0.0 || view_max <= view_min {
        return Vec::new();
    }
    let mut step = 1.0f32;
    while step * zoom < target_px {
        step *= 2.0;
    }
    while step * zoom >= target_px * 2.0 {
        step /= 2.0;
    }
    let mut lines = Vec::new();
    let mut x = (view_min / step).ceil() * step;
    while x <= view_max {
        lines.push(x);
        x += step;
    }
    lines
}

/// Metadata panel fields (`ED_region_image_metadata_panel_draw`).
pub fn metadata_panel_fields<'a>(fields: &[(&'a str, &'a str)]) -> Vec<(String, String)> {
    fields
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Multiline info text wrap for `ED_region_info_draw_multiline`.
pub fn info_text_wrap(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            if !line.is_empty() && line.len() + 1 + word.len() > max_chars {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

/// Snap-size test/apply (`ED_region_snap_size_test/apply`): bit 0 =
/// X within threshold, bit 1 = Y.
pub fn region_snap_size_test(region: &Region) -> i32 {
    const THRESHOLD: i32 = 16;
    match region.snap_size {
        Some(snap) => {
            let sx = snap(region, region.size_x as i32, 0);
            let sy = snap(region, region.size_y as i32, 1);
            (((region.size_x as i32 - sx).abs() <= THRESHOLD) as i32)
                | ((((region.size_y as i32 - sy).abs() <= THRESHOLD) as i32) << 1)
        }
        None => 0,
    }
}

pub fn region_snap_size_apply(region: &mut Region, snap_flag: i32) -> bool {
    let mut changed = false;
    if let Some(snap) = region.snap_size {
        if snap_flag & 1 != 0 {
            let s = snap(region, region.size_x as i32, 0) as i16;
            if s != region.size_x {
                region.size_x = s;
                changed = true;
            }
        }
        if snap_flag & 2 != 0 {
            let s = snap(region, region.size_y as i32, 1) as i16;
            if s != region.size_y {
                region.size_y = s;
                changed = true;
            }
        }
    }
    changed
}

/// Area under cursor, optionally filtered by space type; global
/// areas are considered in list order (caller orders them first).
pub fn area_find_under_cursor(areas: &[Area], space_type: Option<i32>, xy: [i32; 2]) -> Option<usize> {
    areas.iter().position(|a| {
        space_type.map(|t| t == a.space_type).unwrap_or(true)
            && a.totrct.contains(xy[0], xy[1])
    })
}

/// Iterate visible areas: hidden global areas are skipped.
pub fn visible_area_indices(areas: &[Area]) -> Vec<usize> {
    areas
        .iter()
        .enumerate()
        .filter(|(_, a)| !(a.is_global && a.regions.iter().all(|r| !r.visible)))
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Area {
        Area {
            space_type: SPACE_VIEW3D,
            regions: vec![
                Region::new(RGN_TYPE_HEADER, RegionAlign::Top, 0, 26),
                Region::new(RGN_TYPE_UI, RegionAlign::Right, 200, 0),
                Region::new(RGN_TYPE_WINDOW, RegionAlign::None, 0, 0),
            ],
            totrct: Rcti { xmin: 0, xmax: 999, ymin: 0, ymax: 599 },
            status_text: None,
            is_global: false,
            global_cur_fixed_height: 26.0,
            global_size_min: 26.0,
            global_size_max: 26.0,
            prev_space_type: None,
            space_data_id: 1,
        }
    }

    #[test]
    fn layout_carves_regions() {
        let mut a = area();
        a.regions[1].overlap = true;
        let window = region_rect_layout(&mut a, 1.0);
        assert_eq!(a.regions[0].winrct.ymax, 599);
        assert_eq!(a.regions[0].winy, 26);
        // Overlap sidebar does not shrink the window remainder in X.
        assert_eq!(window.xmax, 999);
        assert_eq!(a.regions[1].winrct.xmin, 800);
    }

    #[test]
    fn overlap_table() {
        assert!(region_is_overlap(SPACE_EMPTY, RGN_TYPE_HUD, false, 255));
        assert!(!region_is_overlap(SPACE_VIEW3D, RGN_TYPE_UI, false, 255));
        assert!(region_is_overlap(SPACE_VIEW3D, RGN_TYPE_UI, true, 255));
        assert!(!region_is_overlap(SPACE_VIEW3D, RGN_TYPE_HEADER, true, 255));
        assert!(region_is_overlap(SPACE_VIEW3D, RGN_TYPE_HEADER, true, 128));
        assert!(!region_is_overlap(SPACE_NODE, RGN_TYPE_HEADER, true, 128));
    }

    #[test]
    fn tagging_status_and_snap() {
        let mut a = area();
        a.tag_redraw_region_type(RGN_TYPE_UI);
        assert_ne!(a.regions[1].flag & region_flags::REDRAW, 0);
        assert_eq!(a.regions[0].flag & region_flags::REDRAW, 0);
        let mut st = WorkspaceStatus::default();
        st.item("Move", 1, 0);
        st.separator(1.0);
        st.item_bool("Snap", true, 2, 3);
        assert_eq!(st.render_text(), "Move  |  Snap: On");
        fn snap50(_r: &Region, _s: i32, axis: i32) -> i32 {
            if axis == 0 { 50 } else { 26 }
        }
        a.regions[1].size_x = 55;
        a.regions[1].snap_size = Some(snap50);
        assert_eq!(region_snap_size_test(&a.regions[1]) & 1, 1);
        assert!(region_snap_size_apply(&mut a.regions[1], 1));
        assert_eq!(a.regions[1].size_x, 50);
    }

    #[test]
    fn sizes_and_categories() {
        assert_eq!(area_header_size(20, 1.0), 26);
        assert_eq!(
            panel_categories_collect(&[("Tool", true), ("View", true), ("Tool", true), ("X", false)]),
            vec!["Tool", "View"]
        );
        assert!(!region_grid_lines(0.0, 10.0, 10.0, 20.0).is_empty());
    }
}
