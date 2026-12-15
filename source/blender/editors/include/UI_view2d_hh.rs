//! View2D: 2D viewport state (cur/tot rects, scroll bars, zoom/pan
//! limits), region<->view coordinate conversion, grid resolution,
//! scroller geometry, text cache entries, operator/keymap/gizmo
//! registration tables and edge-pan data + logic.
//!
//! GPU drawing (grid, scrollers, text) and operator execution are
//! recorded as actions; all coordinate/scroll/edge-pan math is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/UI_view2d.hh";
pub const ORIGINAL_LINES: u32 = 621;
pub const STATUS: &str = "written-partial: GPU grid/scroller/text drawing and operator execution recorded as actions";

pub const V2D_IS_CLIPPED: i32 = 12000;
pub const V2D_SCROLL_MIN_ALPHA: f32 = 0.4;
pub const V2D_LOCK_SET: i32 = 0;
pub const V2D_LOCK_COPY: i32 = 1;

pub fn scroll_height(widget_unit: f32, pixelsize: f32) -> f32 { 0.45 * widget_unit + 2.0 * pixelsize }
pub fn scroll_width(widget_unit: f32, pixelsize: f32) -> f32 { 0.45 * widget_unit + 2.0 * pixelsize }
pub fn scroll_min_width(ui_scale: f32, pixelsize: f32) -> f32 { 5.0 * ui_scale + 2.0 * pixelsize }
pub fn scroll_handle_size(widget_unit: f32) -> f32 { 0.6 * widget_unit }
pub fn scroll_thumb_size_min(ui_scale: f32) -> f32 { 30.0 * ui_scale }
pub fn marker_margin_y(ui_scale: f32) -> f32 { 34.0 * ui_scale }
pub fn time_scrub_margin_y(ui_scale: f32) -> f32 { 23.0 * ui_scale }
pub fn time_cache_margin_y(ui_scale: f32) -> f32 { time_scrub_margin_y(ui_scale) / 6.0 }
pub fn anim_min_y(header_y: f32, ui_scale: f32) -> f32 { header_y * ui_scale * 1.1 }
pub fn markers_min_y(header_y: f32, ui_scale: f32) -> f32 { header_y * ui_scale * 2.0 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)] #[repr(i32)]
pub enum CommonViewType { Custom = -1, Standard = 0, List = 1, Stack = 2, Header = 3, PanelsUi = 4 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rctf {
    pub fn new(xmin: f32, xmax: f32, ymin: f32, ymax: f32) -> Self { Self { xmin, xmax, ymin, ymax } }
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
    pub fn is_empty(&self) -> bool { self.size_x() <= 0.0 || self.size_y() <= 0.0 }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
    pub fn intersects(&self, other: &Rcti) -> bool {
        self.xmin <= other.xmax && other.xmin <= self.xmax
            && self.ymin <= other.ymax && other.ymin <= self.ymax
    }
}

/// View2D flags subset (keep/use/scroll/lock semantics).
pub mod flag {
    pub const KEEP_HORIZONTAL: u32 = 1 << 0;
    pub const KEEP_VERTICAL: u32 = 1 << 1;
    pub const KEEP_ASPECT: u32 = 1 << 2;
    pub const SCROLL_HORIZONTAL: u32 = 1 << 3;
    pub const SCROLL_VERTICAL: u32 = 1 << 4;
    pub const LOCK_HORIZONTAL: u32 = 1 << 5;
    pub const LOCK_VERTICAL: u32 = 1 << 6;
    pub const ALIGN_NO_NEG_X: u32 = 1 << 7;
    pub const ALIGN_NO_NEG_Y: u32 = 1 << 8;
    pub const LIMIT_XMIN: u32 = 1 << 9;
    pub const LIMIT_XMAX: u32 = 1 << 10;
    pub const LIMIT_YMIN: u32 = 1 << 11;
    pub const LIMIT_YMAX: u32 = 1 << 12;
}

#[derive(Clone, Debug, PartialEq)]
pub enum View2dAction {
    DrawGrid { colorid: i32 },
    DrawLinesY { show_fractions: bool, base: i32 },
    DrawScrollers,
    DrawTextCache { entries: usize },
    ViewOrtho { special_xaxis: bool },
    ViewRestore,
    SmoothView { tx: i32 },
    Sync { flag: i32 },
    CurRectChanged,
    GizmoNavigate { idname: String },
}

#[derive(Clone, Debug)]
pub struct View2d {
    pub tot: Rctf,
    pub cur: Rctf,
    pub vert: Rcti,
    pub hor: Rcti,
    pub mask: Rcti,
    pub winx: i32,
    pub winy: i32,
    pub flag: u32,
    pub scroll: u32,
    pub keepzoom: u32,
    pub keepaspect: u32,
    pub align: u32,
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub minzoom: f32,
    pub maxzoom: f32,
    pub view_type: CommonViewType,
    pub text_cache: Vec<TextCacheEntry>,
    pub actions: Vec<View2dAction>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextCacheEntry { pub rect: Rctf, pub text: String, pub color: [u8; 4] }

impl Default for View2d {
    fn default() -> Self {
        Self { tot: Rctf::default(), cur: Rctf::default(), vert: Rcti::default(),
            hor: Rcti::default(), mask: Rcti::default(), winx: 0, winy: 0, flag: 0,
            scroll: 0, keepzoom: 0, keepaspect: 0, align: 0, min: [0.0, 0.0],
            max: [0.0, 0.0], minzoom: 0.001, maxzoom: 100.0,
            view_type: CommonViewType::Custom, text_cache: Vec::new(), actions: Vec::new() }
    }
}

impl View2d {
    /// `view2d_region_reinit`: apply a common-view preset + window size.
    pub fn region_reinit(&mut self, view_type: CommonViewType, winx: i32, winy: i32) {
        self.view_type = view_type;
        self.winx = winx; self.winy = winy;
        match view_type {
            CommonViewType::Custom => {}
            CommonViewType::Standard => {
                self.flag = flag::SCROLL_HORIZONTAL | flag::SCROLL_VERTICAL;
            }
            CommonViewType::List | CommonViewType::Stack => {
                self.flag = flag::SCROLL_VERTICAL | flag::LOCK_HORIZONTAL
                    | flag::KEEP_HORIZONTAL | flag::ALIGN_NO_NEG_Y;
            }
            CommonViewType::Header => {
                self.flag = flag::SCROLL_HORIZONTAL | flag::LOCK_VERTICAL | flag::KEEP_VERTICAL;
            }
            CommonViewType::PanelsUi => {
                self.flag = flag::SCROLL_VERTICAL | flag::LOCK_HORIZONTAL | flag::KEEP_HORIZONTAL;
            }
        }
        if self.cur.is_empty() {
            self.cur = Rctf::new(0.0, winx as f32, 0.0, winy as f32);
            self.tot = self.cur;
        }
        self.mask_from_win();
        self.cur_rect_validate();
    }
    pub fn tot_rect_set(&mut self, width: i32, height: i32) {
        self.tot = Rctf::new(0.0, width as f32, 0.0, height as f32);
    }
    pub fn mask_from_win(&mut self) {
        self.mask = Rcti { xmin: 0, xmax: self.winx, ymin: 0, ymax: self.winy };
    }
    /// Keep cur inside tot (respecting locks), clamp zoom, fix aspect.
    pub fn cur_rect_validate(&mut self) {
        if self.flag & flag::LOCK_HORIZONTAL != 0 {
            self.cur.xmin = self.tot.xmin; self.cur.xmax = self.tot.xmax;
        }
        if self.flag & flag::LOCK_VERTICAL != 0 {
            self.cur.ymin = self.tot.ymin; self.cur.ymax = self.tot.ymax;
        }
        self.clamp_axis(true);
        self.clamp_axis(false);
        if self.flag & flag::ALIGN_NO_NEG_X != 0 && self.cur.xmin < 0.0 {
            let d = -self.cur.xmin; self.cur.xmin += d; self.cur.xmax += d;
        }
        if self.flag & flag::ALIGN_NO_NEG_Y != 0 && self.cur.ymax > 0.0 && self.tot.ymax <= 0.0 {
            let d = self.cur.ymax; self.cur.ymin -= d; self.cur.ymax -= d;
        }
    }
    fn clamp_axis(&mut self, x: bool) {
        let (lo, hi, tlo, thi) = if x {
            (self.cur.xmin, self.cur.xmax, self.tot.xmin, self.tot.xmax)
        } else {
            (self.cur.ymin, self.cur.ymax, self.tot.ymin, self.tot.ymax)
        };
        let size = hi - lo;
        let tot_size = thi - tlo;
        let (mut nlo, mut nhi) = (lo, hi);
        if size >= tot_size && tot_size > 0.0 {
            // View larger than content: center unless locked to an edge.
            nlo = tlo - (size - tot_size) / 2.0;
            nhi = nlo + size;
        } else {
            if nlo < tlo { nhi += tlo - nlo; nlo = tlo; }
            if nhi > thi { nlo -= nhi - thi; nhi = thi; }
        }
        if x { self.cur.xmin = nlo; self.cur.xmax = nhi; }
        else { self.cur.ymin = nlo; self.cur.ymax = nhi; }
    }
    pub fn cur_rect_reset(&mut self) { self.cur = self.tot; self.cur_rect_validate(); }
    pub fn cur_rect_clamp_y(&mut self) { self.clamp_axis(false); }
    pub fn cur_rect_changed(&mut self) { self.actions.push(View2dAction::CurRectChanged); }
    pub fn zoom_cache_reset(&mut self) { self.actions.push(View2dAction::CurRectChanged); }

    // -- coordinate conversion --
    pub fn scale_get(&self) -> (f32, f32) { (self.scale_get_x(), self.scale_get_y()) }
    pub fn scale_get_x(&self) -> f32 {
        if self.cur.size_x() == 0.0 { 1.0 } else { self.winx as f32 / self.cur.size_x() }
    }
    pub fn scale_get_y(&self) -> f32 {
        if self.cur.size_y() == 0.0 { 1.0 } else { self.winy as f32 / self.cur.size_y() }
    }
    pub fn pixel_size_get(&self) -> (f32, f32) {
        (self.pixel_size_get_x(), self.pixel_size_get_y())
    }
    pub fn pixel_size_get_x(&self) -> f32 { 1.0 / self.scale_get_x() }
    pub fn pixel_size_get_y(&self) -> f32 { 1.0 / self.scale_get_y() }
    pub fn region_to_view_x(&self, x: f32) -> f32 {
        self.cur.xmin + x / self.winx.max(1) as f32 * self.cur.size_x()
    }
    pub fn region_to_view_y(&self, y: f32) -> f32 {
        self.cur.ymin + y / self.winy.max(1) as f32 * self.cur.size_y()
    }
    pub fn view_to_region_x(&self, x: f32) -> f32 {
        (x - self.cur.xmin) / self.cur.size_x().max(f32::EPSILON) * self.winx as f32
    }
    pub fn view_to_region_y(&self, y: f32) -> f32 {
        (y - self.cur.ymin) / self.cur.size_y().max(f32::EPSILON) * self.winy as f32
    }
    pub fn view_to_region(&self, x: f32, y: f32) -> (i32, i32) {
        (self.view_to_region_x(x) as i32, self.view_to_region_y(y) as i32)
    }
    pub fn view_to_region_fl(&self, x: f32, y: f32) -> (f32, f32) {
        (self.view_to_region_x(x), self.view_to_region_y(y))
    }
    /// Column-major 4x4 view->region matrix (ortho).
    pub fn view_to_region_m4(&self) -> [[f32; 4]; 4] {
        let sx = self.scale_get_x(); let sy = self.scale_get_y();
        [[sx, 0.0, 0.0, 0.0], [0.0, sy, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0],
         [-self.cur.xmin * sx, -self.cur.ymin * sy, 0.0, 1.0]]
    }
    pub fn center_get(&self) -> (f32, f32) {
        ((self.cur.xmin + self.cur.xmax) / 2.0, (self.cur.ymin + self.cur.ymax) / 2.0)
    }
    pub fn center_set(&mut self, x: f32, y: f32) {
        let (cx, cy) = self.center_get();
        self.offset(x - cx, y - cy);
    }
    pub fn size_x_set(&mut self, size_x: f32) {
        let cx = self.center_get().0;
        self.cur.xmin = cx - size_x / 2.0;
        self.cur.xmax = cx + size_x / 2.0;
        self.cur_rect_validate();
    }
    pub fn offset(&mut self, dx: f32, dy: f32) {
        if self.flag & flag::LOCK_HORIZONTAL == 0 { self.cur.xmin += dx; self.cur.xmax += dx; }
        if self.flag & flag::LOCK_VERTICAL == 0 { self.cur.ymin += dy; self.cur.ymax += dy; }
        self.cur_rect_validate();
    }
    /// Snap vertical offset to the closest page (list views).
    pub fn offset_y_snap_to_closest_page(&mut self, page_height: f32) {
        if page_height <= 0.0 { return; }
        let pages = (self.cur.ymin / page_height).round();
        let dy = pages * page_height - self.cur.ymin;
        self.cur.ymin += dy; self.cur.ymax += dy;
    }
    pub fn zoom(&mut self, factor: f32, center: (f32, f32)) {
        let f = factor.clamp(self.minzoom, self.maxzoom).max(f32::EPSILON);
        for (lo, hi, c) in [(&mut self.cur.xmin, &mut self.cur.xmax, center.0),
                            (&mut self.cur.ymin, &mut self.cur.ymax, center.1)] {
            *lo = c - (c - *lo) / f;
            *hi = c + (*hi - c) / f;
        }
        self.cur_rect_validate();
    }

    // -- scroll bars --
    pub fn in_vert_scroll(&self, co: (i32, i32)) -> bool { self.vert.contains(co.0, co.1) }
    pub fn in_horiz_scroll(&self, co: (i32, i32)) -> bool { self.hor.contains(co.0, co.1) }
    pub fn scroller_size_get(&self, mapped: bool) -> (f32, f32) {
        let fx = if self.tot.size_x() > 0.0 { (self.cur.size_x() / self.tot.size_x()).min(1.0) } else { 1.0 };
        let fy = if self.tot.size_y() > 0.0 { (self.cur.size_y() / self.tot.size_y()).min(1.0) } else { 1.0 };
        if mapped { (fx * self.winx as f32, fy * self.winy as f32) } else { (fx, fy) }
    }
    /// Thumb rect for one axis; `None` when everything is visible.
    pub fn scroll_thumb(&self, vertical: bool, ui_scale: f32) -> Option<Rcti> {
        let (cur_lo, cur_hi, tot_lo, tot_hi, win) = if vertical {
            (self.cur.ymin, self.cur.ymax, self.tot.ymin, self.tot.ymax, self.winy)
        } else {
            (self.cur.xmin, self.cur.xmax, self.tot.xmin, self.tot.xmax, self.winx)
        };
        let tot = tot_hi - tot_lo;
        if tot <= 0.0 || cur_hi - cur_lo >= tot { return None; }
        let min_thumb = scroll_thumb_size_min(ui_scale) as i32;
        let mut len = ((cur_hi - cur_lo) / tot * win as f32) as i32;
        len = len.max(min_thumb).min(win);
        let start = ((cur_lo - tot_lo) / tot * win as f32) as i32;
        let start = start.clamp(0, (win - len).max(0));
        Some(if vertical {
            Rcti { xmin: self.winx - 12, xmax: self.winx, ymin: start, ymax: start + len }
        } else {
            Rcti { xmin: start, xmax: start + len, ymin: 0, ymax: 12 }
        })
    }
    pub fn scrollers_draw(&mut self) { self.actions.push(View2dAction::DrawScrollers); }
    pub fn view_ortho(&mut self) { self.actions.push(View2dAction::ViewOrtho { special_xaxis: false }); }
    pub fn view_ortho_special(&mut self, xaxis: bool) {
        self.actions.push(View2dAction::ViewOrtho { special_xaxis: xaxis });
    }
    pub fn view_restore(&mut self) { self.actions.push(View2dAction::ViewRestore); }
    pub fn smooth_view(&mut self, target: Rctf, tx: i32) {
        self.cur = target;
        self.cur_rect_validate();
        self.actions.push(View2dAction::SmoothView { tx });
    }
    pub fn sync(&mut self, other: &mut View2d, sync_flag: i32) {
        if sync_flag == V2D_LOCK_SET { self.cur = other.cur; self.cur_rect_validate(); }
        else { other.cur = self.cur; other.cur_rect_validate(); }
        self.actions.push(View2dAction::Sync { flag: sync_flag });
    }
    pub fn text_cache_add(&mut self, rect: Rctf, text: &str, color: [u8; 4]) {
        self.text_cache.push(TextCacheEntry { rect, text: text.into(), color });
    }
    pub fn text_cache_draw(&mut self) {
        let n = self.text_cache.len();
        self.actions.push(View2dAction::DrawTextCache { entries: n });
        self.text_cache.clear();
    }
}

/// Grid step resolution: smallest power-of-`base` step that is at
/// least ~`min_px` on screen.
pub fn grid_resolution(scale: f32, base: i32) -> f32 {
    if scale <= 0.0 { return 1.0; }
    let base = base.max(2) as f32;
    let mut step = 1.0f32;
    while step * scale < 10.0 { step *= base; }
    while step / base * scale >= 10.0 { step /= base; }
    step
}
pub fn grid_resolution_x(v2d: &View2d, display_seconds: bool) -> f32 {
    // Time axes use base-10 steps (seconds), values likewise.
    let _ = display_seconds;
    grid_resolution(v2d.scale_get_x(), 10)
}
pub fn grid_resolution_y_values(v2d: &View2d, base: i32) -> f32 {
    grid_resolution(v2d.scale_get_y(), base)
}
pub fn area_supports_sync(space_type: &str) -> bool {
    matches!(space_type, "GRAPH_EDITOR" | "DOPESHEET_EDITOR" | "NLA_EDITOR" | "SEQUENCE_EDITOR")
}

/// Operator + keymap registration tables (`ED_operatortypes_view2d`,
/// `ED_keymap_view2d`).
pub const VIEW2D_OPERATORS: &[(&str, &str)] = &[
    ("VIEW2D_OT_pan", "Pan View"),
    ("VIEW2D_OT_zoom", "Zoom View"),
    ("VIEW2D_OT_scroll_up", "Scroll Up"),
    ("VIEW2D_OT_scroll_down", "Scroll Down"),
    ("VIEW2D_OT_scroll_left", "Scroll Left"),
    ("VIEW2D_OT_scroll_right", "Scroll Right"),
    ("VIEW2D_OT_curves_zoom_in", "Zoom In"),
    ("VIEW2D_OT_curves_zoom_out", "Zoom Out"),
    ("VIEW2D_OT_edge_pan", "Edge Pan"),
];
pub const VIEW2D_KEYMAP: &[(&str, &str, &str)] = &[
    ("View2D", "MIDDLEMOUSE", "VIEW2D_OT_pan"),
    ("View2D", "WHEELUPMOUSE", "VIEW2D_OT_zoom"),
    ("View2D", "WHEELDOWNMOUSE", "VIEW2D_OT_zoom"),
    ("View2D Buttons List", "WHEELUPMOUSE", "VIEW2D_OT_scroll_up"),
    ("View2D Buttons List", "WHEELDOWNMOUSE", "VIEW2D_OT_scroll_down"),
];
pub fn gizmo_navigate_impl(idname: &str) -> View2dAction {
    View2dAction::GizmoNavigate { idname: idname.into() }
}

/// Edge-pan state (`View2DEdgePanData`).
#[derive(Clone, Debug)]
pub struct View2dEdgePanData {
    pub limit: Rctf,
    pub enabled: bool,
    pub inside_pad: f32,
    pub outside_pad: f32,
    pub speed_ramp: f32,
    pub max_speed: f32,
    pub delay: f32,
    pub zoom_influence: f32,
    pub initial_rect: Rctf,
    pub facx: f32,
    pub facy: f32,
    pub last_time: f64,
    pub start_time_x: f64,
    pub start_time_y: f64,
    pub has_v2d: bool,
}

impl View2dEdgePanData {
    pub fn new(inside_pad: f32, outside_pad: f32, speed_ramp: f32,
               max_speed: f32, delay: f32, zoom_influence: f32) -> Self {
        Self { limit: Rctf::new(f32::MIN / 2.0, f32::MAX / 2.0, f32::MIN / 2.0, f32::MAX / 2.0),
            enabled: false, inside_pad, outside_pad, speed_ramp, max_speed, delay,
            zoom_influence, initial_rect: Rctf::default(), facx: 0.0, facy: 0.0,
            last_time: 0.0, start_time_x: 0.0, start_time_y: 0.0, has_v2d: true }
    }
    pub fn set_limits(&mut self, xmin: f32, xmax: f32, ymin: f32, ymax: f32) {
        self.limit = Rctf::new(xmin, xmax, ymin, ymax);
    }
    pub fn reset(&mut self) {
        self.enabled = false; self.facx = 0.0; self.facy = 0.0;
        self.start_time_x = 0.0; self.start_time_y = 0.0;
    }
    pub fn poll(&self) -> bool { self.has_v2d }
    /// Speed factor for one axis given cursor distance into the edge zone.
    fn axis_factor(&self, dist_inside_edge: f32, elapsed: f64) -> f32 {
        if dist_inside_edge > self.inside_pad { return 0.0; }
        if dist_inside_edge < -self.outside_pad { return 0.0; }
        let depth = (self.inside_pad - dist_inside_edge).max(0.0);
        let ramp = if self.speed_ramp > 0.0 { (depth / self.speed_ramp).min(1.0) } else { 1.0 };
        let time_fac = if self.delay > 0.0 { (elapsed as f32 / self.delay).min(1.0) } else { 1.0 };
        ramp * time_fac * self.max_speed
    }
    /// Apply edge pan for cursor `xy` in a `winx`×`winy` region at `now`.
    pub fn apply(&mut self, v2d: &mut View2d, xy: (i32, i32), now: f64) {
        let (winx, winy) = (v2d.winx as f32, v2d.winy as f32);
        let inside = xy.0 >= 0 && xy.1 >= 0 && (xy.0 as f32) <= winx && (xy.1 as f32) <= winy;
        if inside { self.enabled = true; }
        if !self.enabled { return; }
        if self.last_time == 0.0 { self.last_time = now; }
        let dt = (now - self.last_time).max(0.0) as f32;
        self.last_time = now;
        let dx_left = xy.0 as f32;
        let dx_right = winx - xy.0 as f32;
        let dy_bottom = xy.1 as f32;
        let dy_top = winy - xy.1 as f32;
        if dx_left <= self.inside_pad && self.start_time_x == 0.0 { self.start_time_x = now; }
        if dy_bottom <= self.inside_pad && self.start_time_y == 0.0 { self.start_time_y = now; }
        let zoom_fac = 1.0 + self.zoom_influence * (v2d.pixel_size_get_x() - 1.0);
        self.facx = (self.axis_factor(dx_right, now - self.start_time_x)
            - self.axis_factor(dx_left, now - self.start_time_x)) * zoom_fac;
        self.facy = (self.axis_factor(dy_top, now - self.start_time_y)
            - self.axis_factor(dy_bottom, now - self.start_time_y)) * zoom_fac;
        let mut new_cur = v2d.cur;
        new_cur.xmin = (new_cur.xmin + self.facx * dt).clamp(self.limit.xmin, self.limit.xmax);
        new_cur.xmax = (new_cur.xmax + self.facx * dt).clamp(self.limit.xmin, self.limit.xmax);
        new_cur.ymin = (new_cur.ymin + self.facy * dt).clamp(self.limit.ymin, self.limit.ymax);
        new_cur.ymax = (new_cur.ymax + self.facy * dt).clamp(self.limit.ymin, self.limit.ymax);
        v2d.cur = new_cur;
        v2d.cur_rect_validate();
    }
    pub fn cancel(&mut self, v2d: &mut View2d) {
        v2d.cur = self.initial_rect;
        v2d.cur_rect_validate();
        self.reset();
    }
}

/// Operator properties for edge pan (name, default) table.
pub fn edge_pan_operator_properties(inside_pad: f32, outside_pad: f32, speed_ramp: f32,
                                    max_speed: f32, delay: f32, zoom_influence: f32)
    -> Vec<(&'static str, f32)> {
    vec![("inside_pad", inside_pad), ("outside_pad", outside_pad),
         ("speed_ramp", speed_ramp), ("max_speed", max_speed),
         ("delay", delay), ("zoom_influence", zoom_influence)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversion_roundtrip() {
        let mut v = View2d::default();
        v.region_reinit(CommonViewType::Standard, 800, 600);
        v.tot = Rctf::new(0.0, 1600.0, 0.0, 1200.0);
        v.cur = Rctf::new(0.0, 800.0, 0.0, 600.0);
        assert_eq!(v.region_to_view_x(400.0), 400.0);
        assert_eq!(v.view_to_region_x(400.0), 400.0);
        assert_eq!(v.scale_get(), (1.0, 1.0));
        assert!(v.scroll_thumb(true, 1.0).is_some());
    }
    #[test]
    fn validate_clamps_and_locks() {
        let mut v = View2d::default();
        v.region_reinit(CommonViewType::List, 200, 400);
        v.tot = Rctf::new(0.0, 200.0, -1000.0, 0.0);
        v.cur = Rctf::new(50.0, 250.0, -2000.0, -1600.0);
        v.cur_rect_validate();
        assert_eq!((v.cur.xmin, v.cur.xmax), (0.0, 200.0));
        assert!(v.cur.ymin >= -1000.0);
    }
    #[test]
    fn grid_and_edge_pan() {
        assert_eq!(grid_resolution(1.0, 10), 10.0);
        assert_eq!(grid_resolution(100.0, 10), 0.1);
        let mut v = View2d::default();
        v.region_reinit(CommonViewType::Standard, 800, 600);
        v.tot = Rctf::new(0.0, 10000.0, 0.0, 10000.0);
        v.cur = Rctf::new(100.0, 900.0, 100.0, 700.0);
        let mut pan = View2dEdgePanData::new(20.0, 100.0, 20.0, 500.0, 0.0, 0.0);
        pan.initial_rect = v.cur;
        pan.apply(&mut v, (400, 300), 1.0);
        pan.apply(&mut v, (795, 300), 1.1);
        assert!(v.cur.xmin > 100.0);
        pan.cancel(&mut v);
        assert_eq!(v.cur.xmin, 100.0);
    }
}
