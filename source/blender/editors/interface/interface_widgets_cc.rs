//! Widget drawing model: theme-color state resolution (select/hover/
//! disabled/animation-blend/red-alert), roundbox geometry and shape
//! presets, text clipping, HSV circle/cube mapping, slider/scroll/
//! progress/swatch geometry, and the ButtonType -> WidgetStyle dispatch
//! table over stand-ins. GPU batches, icon/font rendering are recorded
//! as draw actions; geometry and color logic are computed for real.
pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_widgets.cc";
pub const ORIGINAL_LINES: u32 = 6692;
pub const STATUS: &str = "written-partial: GPU batch/shader drawing, BLF text rendering, icon atlas, theme lookup, curve/histogram/waveform/vectorscope/image widgets";

pub const UI_INPUT_HINT_ALPHA: f32 = 0.33;
pub const WIDGET_CURVE_RESOLU: usize = 9;
pub const WIDGET_SIZE_MAX: usize = WIDGET_CURVE_RESOLU * 4;
pub const UI_PIXEL_AA_JITTER: usize = 8;
pub const MAX_WIDGET_BASE_BATCH: usize = 6;
pub const NUM_BUT_PADDING_FACTOR: f32 = 0.425;
pub const SWATCH_KEYED_BORDER: i32 = 3;

pub mod but_flags {
    pub const SELECT: i64 = 1 << 0;
    pub const HOVER: i64 = 1 << 1;
    pub const INACTIVE: i64 = 1 << 2;
    pub const DISABLED: i64 = 1 << 3;
    pub const SEARCH_FILTER_NO_MATCH: i64 = 1 << 4;
    pub const ACTIVE_DEFAULT: i64 = 1 << 5;
    pub const REDALERT: i64 = 1 << 6;
    pub const DRAG_MULTI: i64 = 1 << 7;
    pub const NODE_ACTIVE: i64 = 1 << 8;
    pub const LIST_ITEM: i64 = 1 << 9;
    pub const ANIMATED: i64 = 1 << 10;
    pub const ANIMATED_KEY: i64 = 1 << 11;
    pub const DRIVEN: i64 = 1 << 12;
    pub const OVERRIDDEN: i64 = 1 << 13;
    pub const DYNAMIC_OVERRIDDEN: i64 = 1 << 14;
    pub const HAS_ICON: i64 = 1 << 15;
}
pub mod draw_flags {
    pub const ALIGN_TOP: i32 = 1 << 0;
    pub const ALIGN_DOWN: i32 = 1 << 1;
    pub const ALIGN_LEFT: i32 = 1 << 2;
    pub const ALIGN_RIGHT: i32 = 1 << 3;
    pub const ANIMATED_CHANGED: i32 = 1 << 4;
    pub const TEXT_LEFT: i32 = 1 << 5;
    pub const TEXT_RIGHT: i32 = 1 << 6;
}
pub mod roundbox {
    pub const CORNER_TOP_LEFT: i32 = 1 << 0;
    pub const CORNER_TOP_RIGHT: i32 = 1 << 1;
    pub const CORNER_BOTTOM_RIGHT: i32 = 1 << 2;
    pub const CORNER_BOTTOM_LEFT: i32 = 1 << 3;
    pub const ALL: i32 = 0xF;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetStyle {
    Regular,
    Label,
    Toggle,
    Checkbox,
    Radio,
    Number,
    Slider,
    Exec,
    ToolbarItem,
    Tab,
    Tooltip,
    Name,
    NameLink,
    PointerLink,
    Filename,
    MenuRadio,
    MenuIconRadio,
    MenuPointerLink,
    MenuNodeLink,
    Pulldown,
    MenuItem,
    MenuItemUnpadded,
    MenuItemPie,
    MenuBack,
    Icon,
    IconLabel,
    PreviewTile,
    Swatch,
    RgbPicker,
    Unitvec,
    Box,
    Scroll,
    ListItem,
    Progress,
    NodeSocket,
    ViewItem,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmbossType {
    #[default]
    Emboss,
    Pulldown,
    None,
    NoneOrStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WidgetStateInfo {
    pub but_flag: i64,
    pub but_drawflag: i32,
    pub emboss: EmbossType,
    pub draw_as_link: bool,
    pub has_hold_action: bool,
    pub is_text_input: bool,
}
pub const STATE_INFO_NULL: WidgetStateInfo = WidgetStateInfo {
    but_flag: 0,
    but_drawflag: 0,
    emboss: EmbossType::Emboss,
    draw_as_link: false,
    has_hold_action: false,
    is_text_input: false,
};

pub type Rgba = [u8; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetColors {
    pub outline: Rgba,
    pub inner: Rgba,
    pub inner_sel: Rgba,
    pub outline_sel: Rgba,
    pub text: Rgba,
    pub text_sel: Rgba,
    pub item: Rgba,
    pub shadetop: i16,
    pub shadedown: i16,
    pub roundness: f32,
}
impl Default for WidgetColors {
    fn default() -> Self {
        Self {
            outline: [40, 40, 40, 255],
            inner: [80, 80, 80, 255],
            inner_sel: [70, 110, 180, 255],
            outline_sel: [30, 60, 110, 255],
            text: [230, 230, 230, 255],
            text_sel: [255, 255, 255, 255],
            item: [120, 120, 120, 255],
            shadetop: 10,
            shadedown: -10,
            roundness: 0.4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetStateColors {
    pub inner_anim_sel: Rgba,
    pub inner_key_sel: Rgba,
    pub inner_driven_sel: Rgba,
    pub inner_changed_sel: Rgba,
    pub inner_overridden_sel: Rgba,
    pub blend: f32,
}
impl Default for WidgetStateColors {
    fn default() -> Self {
        Self {
            inner_anim_sel: [90, 140, 60, 255],
            inner_key_sel: [200, 180, 60, 255],
            inner_driven_sel: [140, 90, 180, 255],
            inner_changed_sel: [200, 120, 60, 255],
            inner_overridden_sel: [60, 160, 160, 255],
            blend: 0.5,
        }
    }
}

pub fn unit_float_to_uchar_clamp(v: f32) -> i32 {
    (v.clamp(0.0, 1.0) * 255.0) as i32
}
/// Blend `col1` over `col2` by `fac` (integer arithmetic as upstream).
pub fn color_blend_v4_v4v4(col1: Rgba, col2: Rgba, fac: f32) -> Rgba {
    let faci = unit_float_to_uchar_clamp(fac);
    let facm = 255 - faci;
    let mut out = [0u8; 4];
    for i in 0..4 {
        out[i] = ((faci * col1[i] as i32 + facm * col2[i] as i32) / 256) as u8;
    }
    out
}
pub fn srgb_to_grayscale_byte(c: Rgba) -> i32 {
    // Rec. 709 luma on gamma-encoded values, as a byte approximation.
    (0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32) as i32
}
fn add_v3_uchar_clamped(c: &mut Rgba, add: i32) {
    for i in 0..3 {
        c[i] = (c[i] as i32 + add).clamp(0, 255) as u8;
    }
}
/// Push `cp` away from `cp_other` until grayscale contrast is reached.
pub fn color_ensure_contrast_v3(cp: &mut Rgba, cp_other: Rgba, contrast: i32) {
    debug_assert!(contrast > 0);
    let delta = srgb_to_grayscale_byte(*cp) - srgb_to_grayscale_byte(cp_other);
    if delta >= 0 {
        if contrast > delta {
            add_v3_uchar_clamped(cp, contrast - delta);
        }
    } else if contrast > -delta {
        add_v3_uchar_clamped(cp, -contrast - delta);
    }
}

pub fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let delta = max - min;
    let l = (max + min) * 0.5;
    if delta == 0.0 {
        return [0.0, 0.0, l];
    }
    let h = if max == rgb[0] {
        ((rgb[1] - rgb[2]) / delta).rem_euclid(6.0) / 6.0
    } else if max == rgb[1] {
        ((rgb[2] - rgb[0]) / delta + 2.0) / 6.0
    } else {
        ((rgb[0] - rgb[1]) / delta + 4.0) / 6.0
    };
    let s = if l > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    [h, s, l]
}
pub fn hsl_to_rgb(hsl: [f32; 3]) -> [f32; 3] {
    let c = (1.0 - (2.0 * hsl[2] - 1.0).abs()) * hsl[1].clamp(0.0, 1.0);
    let h = hsl[0].rem_euclid(1.0) * 6.0;
    let x = c * (1.0 - (h % 2.0 - 1.0).abs());
    let m = hsl[2] - c * 0.5;
    let (r, g, b) = match h as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + m, g + m, b + m]
}
/// Multiply HSL channels of a byte color by factors.
pub fn color_mul_hsl_v3(ch: &mut Rgba, h_factor: f32, s_factor: f32, l_factor: f32) {
    let rgb = [ch[0] as f32 / 255.0, ch[1] as f32 / 255.0, ch[2] as f32 / 255.0];
    let mut hsl = rgb_to_hsl(rgb);
    hsl[0] *= h_factor;
    hsl[1] *= s_factor;
    hsl[2] *= l_factor;
    let out = hsl_to_rgb([hsl[0], hsl[1].clamp(0.0, 1.0), hsl[2].clamp(0.0, 1.0)]);
    for i in 0..3 {
        ch[i] = (out[i].clamp(0.0, 1.0) * 255.0) as u8;
    }
}
/// Blend RGB of `dst` toward `src` by `fac` (alpha untouched).
pub fn color_blend_3ubv(dst: &mut Rgba, src: Rgba, fac: f32) {
    for i in 0..3 {
        dst[i] = (dst[i] as f32 * (1.0 - fac) + src[i] as f32 * fac) as u8;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn new(xmin: i32, xmax: i32, ymin: i32, ymax: i32) -> Self {
        Self { xmin, xmax, ymin, ymax }
    }
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn cent_x(&self) -> f32 {
        (self.xmin + self.xmax) as f32 * 0.5
    }
    pub fn cent_y(&self) -> f32 {
        (self.ymin + self.ymax) as f32 * 0.5
    }
}

/// Corner curve samples (quarter circle) for roundbox edges.
pub const CORNERVEC: [[f32; 2]; WIDGET_CURVE_RESOLU] = [
    [0.0, 0.0],
    [0.195, 0.02],
    [0.383, 0.067],
    [0.55, 0.169],
    [0.707, 0.293],
    [0.831, 0.45],
    [0.924, 0.617],
    [0.98, 0.805],
    [1.0, 1.0],
];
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetTrias {
    pub tot: usize,
    pub tria_type: i32,
    pub size: f32,
    pub center: [f32; 2],
    pub vec: Vec<[f32; 2]>,
    pub index: Vec<[u32; 3]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetBase {
    pub totvert: usize,
    pub halfwayvert: usize,
    pub outer_v: Vec<[f32; 2]>,
    pub inner_v: Vec<[f32; 2]>,
    pub inner_uv: Vec<[f32; 2]>,
    pub draw_inner: bool,
    pub draw_outline: bool,
    pub draw_emboss: bool,
    pub tria1: WidgetTrias,
    pub tria2: WidgetTrias,
    pub alpha_discard: f32,
    pub discard_factor: f32,
}

pub fn widget_init(wtb: &mut WidgetBase) {
    *wtb = WidgetBase::default();
}

/// Packed roundbox vertex data: corner id, corner vertex, jitter index,
/// inner/emboss and color class bits (shader-side expansion stand-in).
pub fn roundbox_vertex_data(
    corner_id: u32,
    corner_v: u32,
    jit_v: u32,
    inner: bool,
    emboss: bool,
    color: u32,
) -> u32 {
    corner_id
        | (corner_v << 4)
        | (jit_v << 8)
        | ((inner as u32) << 12)
        | ((emboss as u32) << 13)
        | (color << 16)
}
pub const ROUNDBOX_INNER: u32 = 0;
pub const ROUNDBOX_OUTLINE: u32 = 1;
pub const ROUNDBOX_EMBOSS: u32 = 2;

/// Vertices of a rounded rect outline: each enabled corner contributes
/// `WIDGET_CURVE_RESOLU` curve points, square corners one point.
/// Order is counter-clockwise starting at bottom-left.
pub fn round_box_edges(rect: &RectI, radius: f32, corners: i32) -> Vec<[f32; 2]> {
    let rad = radius
        .min(rect.size_x() as f32 * 0.5)
        .min(rect.size_y() as f32 * 0.5)
        .max(0.0);
    let (xmin, xmax, ymin, ymax) =
        (rect.xmin as f32, rect.xmax as f32, rect.ymin as f32, rect.ymax as f32);
    // (corner flag, center, x sign, y sign) CCW from bottom-left.
    let specs = [
        (roundbox::CORNER_BOTTOM_LEFT, [xmin + rad, ymin + rad], -1.0f32, -1.0f32),
        (roundbox::CORNER_BOTTOM_RIGHT, [xmax - rad, ymin + rad], 1.0, -1.0),
        (roundbox::CORNER_TOP_RIGHT, [xmax - rad, ymax - rad], 1.0, 1.0),
        (roundbox::CORNER_TOP_LEFT, [xmin + rad, ymax - rad], -1.0, 1.0),
    ];
    let mut verts = Vec::new();
    for (flag, center, sx, sy) in specs {
        if corners & flag != 0 && rad > 0.0 {
            // Walk the quarter curve; orientation flips per corner so the
            // polygon stays CCW: sample order depends on sx*sy.
            let indices: Vec<usize> = if sx * sy > 0.0 {
                (0..WIDGET_CURVE_RESOLU).collect()
            } else {
                (0..WIDGET_CURVE_RESOLU).rev().collect()
            };
            for i in indices {
                let c = CORNERVEC[i];
                // c goes (0,0)->(1,1) along the arc from one edge to other.
                let (dx, dy) = if sx * sy > 0.0 {
                    (c[1], c[0])
                } else {
                    (c[0], c[1])
                };
                verts.push([center[0] + sx * rad * (1.0 - dx), center[1] + sy * rad * (1.0 - dy)]);
            }
        } else {
            verts.push([
                if sx < 0.0 { xmin } else { xmax },
                if sy < 0.0 { ymin } else { ymax },
            ]);
        }
    }
    verts
}

/// Inner (inset by `inset`) and outer edge loops for a widget base.
pub fn widget_base_from_rect(rect: &RectI, radius: f32, corners: i32, inset: f32) -> WidgetBase {
    let outer = round_box_edges(rect, radius, corners);
    let inner_rect = RectI::new(
        rect.xmin + inset as i32,
        rect.xmax - inset as i32,
        rect.ymin + inset as i32,
        rect.ymax - inset as i32,
    );
    let inner = round_box_edges(&inner_rect, (radius - inset).max(0.0), corners);
    let uv = inner
        .iter()
        .map(|v| {
            [
                (v[0] - rect.xmin as f32) / rect.size_x().max(1) as f32,
                (v[1] - rect.ymin as f32) / rect.size_y().max(1) as f32,
            ]
        })
        .collect();
    WidgetBase {
        totvert: outer.len(),
        halfwayvert: outer.len() / 2,
        outer_v: outer,
        inner_v: inner,
        inner_uv: uv,
        draw_inner: true,
        draw_outline: true,
        draw_emboss: true,
        ..Default::default()
    }
}

/// Triangle strip indices interleaving outer/inner loops (outline band).
pub fn widget_verts_to_triangle_strip(count: usize) -> Vec<u32> {
    let mut strip = Vec::new();
    for i in 0..count {
        strip.push(i as u32);
        strip.push((count + i) as u32);
    }
    if count > 0 {
        strip.push(0);
        strip.push(count as u32);
    }
    strip
}

/// Shade colors: top/bottom inner gradient endpoints from shade values.
pub fn shadecolors4(wcol: &WidgetColors) -> (Rgba, Rgba) {
    let mut top = wcol.inner;
    let mut bottom = wcol.inner;
    add_v3_uchar_clamped(&mut top, wcol.shadetop as i32);
    add_v3_uchar_clamped(&mut bottom, wcol.shadedown as i32);
    (top, bottom)
}

/// Shape preset triangle sets (unit space, scaled/translated on use).
pub fn shape_preset_number_arrows() -> WidgetTrias {
    WidgetTrias {
        tot: 1,
        vec: vec![[-0.352077, 0.532607], [-0.352077, -0.549313], [0.33, -0.008353]],
        index: vec![[0, 1, 2]],
        ..Default::default()
    }
}
pub fn shape_preset_menu_arrow() -> WidgetTrias {
    WidgetTrias {
        tot: 2,
        vec: vec![
            [-0.33, 0.16],
            [0.33, 0.16],
            [0.0, 0.82],
            [0.0, -0.82],
            [-0.33, -0.16],
            [0.33, -0.16],
        ],
        index: vec![[2, 0, 1], [3, 5, 4]],
        ..Default::default()
    }
}
pub fn shape_preset_checkmark() -> WidgetTrias {
    WidgetTrias {
        tot: 4,
        vec: vec![
            [-0.578579, 0.253369],
            [-0.392773, 0.412794],
            [-0.004241, -0.328551],
            [-0.003001, 0.034320],
            [1.055313, 0.864744],
            [0.866408, 1.026895],
        ],
        index: vec![[3, 2, 4], [3, 4, 5], [1, 0, 3], [0, 2, 3]],
        ..Default::default()
    }
}
pub fn shape_preset_scroll_circle() -> WidgetTrias {
    let mut vec = Vec::new();
    for i in 0..16 {
        let a = std::f32::consts::TAU * i as f32 / 16.0;
        vec.push([a.sin(), a.cos()]);
    }
    let mut index = Vec::new();
    for i in 1..15u32 {
        index.push([0, i, i + 1]);
    }
    WidgetTrias { tot: index.len(), vec, index, ..Default::default() }
}
pub fn shape_preset_hold_action() -> WidgetTrias {
    // Small triangle in the bottom-right corner.
    WidgetTrias {
        tot: 1,
        vec: vec![[0.2, -0.9], [0.5, -0.9], [0.5, -0.6]],
        index: vec![[0, 1, 2]],
        ..Default::default()
    }
}
pub fn shape_preset_dash() -> WidgetTrias {
    WidgetTrias {
        tot: 2,
        vec: vec![[-0.6, -0.12], [0.6, -0.12], [0.6, 0.12], [-0.6, 0.12]],
        index: vec![[0, 1, 2], [0, 2, 3]],
        ..Default::default()
    }
}

/// Place a preset into `rect` (scaled by rect size, optional x flip).
pub fn shape_preset_from_rect(preset: &WidgetTrias, rect: &RectI, flip_x: bool) -> WidgetTrias {
    let (cx, cy) = (rect.cent_x(), rect.cent_y());
    let (sx, sy) = (rect.size_x() as f32 * 0.5, rect.size_y() as f32 * 0.5);
    let mut out = preset.clone();
    out.center = [cx, cy];
    out.size = sx.min(sy);
    out.vec = preset
        .vec
        .iter()
        .map(|v| {
            [
                cx + (if flip_x { -v[0] } else { v[0] }) * sx,
                cy + v[1] * sy,
            ]
        })
        .collect();
    out
}
pub fn shape_preset_trias_from_rect_menu(rect: &RectI) -> WidgetTrias {
    shape_preset_from_rect(&shape_preset_menu_arrow(), rect, false)
}
pub fn shape_preset_trias_from_rect_checkmark(rect: &RectI) -> WidgetTrias {
    shape_preset_from_rect(&shape_preset_checkmark(), rect, false)
}
pub fn shape_preset_trias_from_rect_dash(rect: &RectI) -> WidgetTrias {
    shape_preset_from_rect(&shape_preset_dash(), rect, false)
}

/// Anti-aliased triangle draw plan: core triangle + jitter offsets.
#[derive(Clone, Debug, PartialEq)]
pub struct AntiTriaPlan {
    pub points: [[f32; 2]; 3],
    pub jitter: [[f32; 2]; UI_PIXEL_AA_JITTER],
    pub color: [f32; 4],
}
pub fn draw_anti_tria(points: [[f32; 2]; 3], color: [f32; 4]) -> AntiTriaPlan {
    AntiTriaPlan { points, jitter: UI_PIXEL_JITTER, color }
}
/// Icon triangle (submenu arrow) pointing `dir`: 'r', 'l', 'u', 'd'.
pub fn draw_icon_tri(x: f32, y: f32, dir: char, size: f32) -> [[f32; 2]; 3] {
    match dir {
        'l' => [[x - size, y], [x + size, y + size], [x + size, y - size]],
        'u' => [[x, y + size], [x - size, y - size], [x + size, y - size]],
        'd' => [[x, y - size], [x + size, y + size], [x - size, y + size]],
        _ => [[x + size, y], [x - size, y - size], [x - size, y + size]],
    }
}

/// Draw-cache batching: widgets accumulate until flush/end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetDrawCache {
    pub active: bool,
    pub batches: usize,
    pub flushes: usize,
}
impl WidgetDrawCache {
    pub fn begin(&mut self) {
        self.active = true;
    }
    pub fn add(&mut self) {
        self.batches += 1;
        if self.batches >= MAX_WIDGET_BASE_BATCH {
            self.flush();
        }
    }
    pub fn flush(&mut self) {
        if self.batches > 0 {
            self.flushes += 1;
            self.batches = 0;
        }
    }
    pub fn end(&mut self) {
        self.flush();
        self.active = false;
    }
}

pub fn widget_alpha_factor(state: &WidgetStateInfo) -> f32 {
    let inactive = state.but_flag & (but_flags::INACTIVE | but_flags::DISABLED) != 0;
    let no_match = state.but_flag & but_flags::SEARCH_FILTER_NO_MATCH != 0;
    if inactive {
        if no_match {
            0.25
        } else {
            0.5
        }
    } else if no_match {
        0.5
    } else {
        1.0
    }
}

pub fn icon_size_from_butrect(rect: &RectI) -> f32 {
    0.8 * rect.size_y() as f32
}

/// Centered icon rect inside a button rect.
pub fn widget_icon_centered_rect(rect: &RectI) -> RectI {
    let size = icon_size_from_butrect(rect) as i32;
    let cx = rect.cent_x() as i32;
    let cy = rect.cent_y() as i32;
    RectI::new(cx - size / 2, cx + size / 2, cy - size / 2, cy + size / 2)
}

/// Preview icon rect with padding, aspect preserved (square source).
pub fn widget_preview_icon_rect(rect: &RectI, unit_x: f32) -> RectI {
    let pad = (0.15 * unit_x) as i32;
    let w = (rect.size_x() - 2 * pad).max(0);
    let h = (rect.size_y() - 2 * pad).max(0);
    let size = w.min(h);
    let cx = rect.cent_x() as i32;
    let cy = rect.cent_y() as i32;
    RectI::new(cx - size / 2, cx + size / 2, cy - size / 2, cy + size / 2)
}

/// Text measurement stand-in: fixed advance per char (caller supplies the
/// measured average). Clipping keeps whole chars, never splits UTF-8.
pub fn text_width(text: &str, char_width: f32) -> f32 {
    text.chars().count() as f32 * char_width
}
fn fit_chars(text: &str, max_width: f32, char_width: f32) -> usize {
    if char_width <= 0.0 {
        return text.chars().count();
    }
    ((max_width / char_width).floor() as usize).min(text.chars().count())
}
fn take_chars(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}
fn skip_chars(text: &str, n: usize) -> String {
    text.chars().skip(n).collect()
}

/// Offset of the previous word/segment boundary (for clip stepping).
pub fn text_clip_give_prev_off(text: &str, off: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = off.min(chars.len());
    while i > 0 && chars[i - 1] == ' ' {
        i -= 1;
    }
    while i > 0 && chars[i - 1] != ' ' {
        i -= 1;
    }
    i
}
pub fn text_clip_give_next_off(text: &str, off: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = off.min(chars.len());
    while i < chars.len() && chars[i] != ' ' {
        i += 1;
    }
    while i < chars.len() && chars[i] == ' ' {
        i += 1;
    }
    i
}

/// Clip from the right with an ellipsis when the text does not fit.
pub fn text_clip_right(text: &str, max_width: f32, char_width: f32) -> String {
    if text_width(text, char_width) <= max_width {
        return text.to_string();
    }
    let fit = fit_chars(text, max_width - text_width("…", char_width), char_width);
    format!("{}…", take_chars(text, fit))
}
/// Clip the middle: keep head and tail, ellipsis between (paths/names).
pub fn text_clip_middle(text: &str, max_width: f32, char_width: f32) -> String {
    if text_width(text, char_width) <= max_width {
        return text.to_string();
    }
    let total = text.chars().count();
    let fit = fit_chars(text, max_width - char_width, char_width);
    let head = fit / 2;
    let tail = fit - head;
    format!("{}…{}", take_chars(text, head), skip_chars(text, total - tail))
}
/// Middle clip protecting the right side (extension/suffix stays whole
/// when it fits in half the budget).
pub fn text_clip_middle_protect_right(
    text: &str,
    max_width: f32,
    char_width: f32,
    protect: usize,
) -> String {
    if text_width(text, char_width) <= max_width {
        return text.to_string();
    }
    let total = text.chars().count();
    let protect = protect.min(total);
    let fit = fit_chars(text, max_width - char_width, char_width);
    if protect >= fit {
        return text_clip_right(text, max_width, char_width);
    }
    let head = fit - protect;
    format!("{}…{}", take_chars(text, head), skip_chars(text, total - protect))
}
/// Clip around the cursor so the cursor stays visible; returns
/// (visible text, cursor index within it).
pub fn text_clip_cursor(
    text: &str,
    cursor: usize,
    max_width: f32,
    char_width: f32,
) -> (String, usize) {
    let total = text.chars().count();
    let cursor = cursor.min(total);
    let fit = fit_chars(text, max_width, char_width);
    if total <= fit {
        return (text.to_string(), cursor);
    }
    let start = cursor
        .saturating_sub(fit / 2)
        .min(total - fit);
    (take_chars(&skip_chars(text, start), fit), cursor - start)
}
/// Right-aligned label clip: drop from the left.
pub fn text_clip_right_label(text: &str, max_width: f32, char_width: f32) -> String {
    if text_width(text, char_width) <= max_width {
        return text.to_string();
    }
    let fit = fit_chars(text, max_width - char_width, char_width);
    let total = text.chars().count();
    format!("…{}", skip_chars(text, total - fit))
}
/// Wrap into lines of at most `max_width`, breaking at spaces when
/// possible; long words are hard-split.
pub fn text_wrap_lines(text: &str, max_width: f32, char_width: f32) -> Vec<String> {
    let fit = fit_chars(text, max_width, char_width).max(1);
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split(' ') {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if candidate.chars().count() <= fit {
                line = candidate;
            } else {
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                let mut rest = word.to_string();
                while rest.chars().count() > fit {
                    lines.push(take_chars(&rest, fit));
                    rest = skip_chars(&rest, fit);
                }
                line = rest;
            }
        }
        lines.push(line);
    }
    lines
}

/// IME composition underline span in pixels.
pub fn ime_underline_span(
    text: &str,
    start: usize,
    end: usize,
    char_width: f32,
) -> (f32, f32) {
    let _ = text;
    (start as f32 * char_width, end as f32 * char_width)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineSelection {
    pub start: usize,
    pub end: usize,
}
impl LineSelection {
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }
    pub fn normalized(&self) -> (usize, usize) {
        (self.start.min(self.end), self.start.max(self.end))
    }
}

/// Textbox draw plan: visible window, selection rect, cursor x.
#[derive(Clone, Debug, PartialEq)]
pub struct TextboxPlan {
    pub visible: String,
    pub cursor_x: f32,
    pub selection: Option<(f32, f32)>,
    pub hint_alpha: f32,
}
pub fn widget_textbox_plan(
    text: &str,
    cursor: usize,
    selection: LineSelection,
    max_width: f32,
    char_width: f32,
    is_placeholder: bool,
) -> TextboxPlan {
    let (visible, cursor_in) = text_clip_cursor(text, cursor, max_width, char_width);
    let (sel_start, sel_end) = selection.normalized();
    let selection_rect = if selection.is_empty() {
        None
    } else {
        Some((
            sel_start as f32 * char_width,
            sel_end as f32 * char_width,
        ))
    };
    TextboxPlan {
        visible,
        cursor_x: cursor_in as f32 * char_width,
        selection: selection_rect,
        hint_alpha: if is_placeholder { UI_INPUT_HINT_ALPHA } else { 1.0 },
    }
}

pub fn widget_color_disabled(wcol: &mut WidgetColors, state: &WidgetStateInfo) {
    let factor = widget_alpha_factor(state);
    for c in [
        &mut wcol.outline,
        &mut wcol.outline_sel,
        &mut wcol.inner,
        &mut wcol.inner_sel,
        &mut wcol.item,
        &mut wcol.text,
        &mut wcol.text_sel,
    ] {
        c[3] = (c[3] as f32 * factor) as u8;
    }
}

pub fn widget_color_hover(wcol: &mut WidgetColors) {
    let dark = srgb_to_grayscale_byte(wcol.text) > srgb_to_grayscale_byte(wcol.inner);
    color_mul_hsl_v3(&mut wcol.inner, 1.0, 1.15, if dark { 1.2 } else { 1.1 });
    wcol.outline = color_blend_v4_v4v4(wcol.outline, wcol.outline_sel, 0.5);
    color_mul_hsl_v3(&mut wcol.outline_sel, 1.0, 1.15, 1.15);
    color_mul_hsl_v3(&mut wcol.text, 1.0, 1.15, if dark { 1.25 } else { 0.8 });
}

/// Animation-state blend color by priority; `None` emboss never blends.
pub fn widget_color_blend_from_flags(
    wcol_state: &WidgetStateColors,
    state: &WidgetStateInfo,
    emboss: EmbossType,
) -> Option<Rgba> {
    if emboss == EmbossType::None {
        return None;
    }
    if state.but_flag & but_flags::DYNAMIC_OVERRIDDEN != 0 {
        return Some(wcol_state.inner_overridden_sel);
    }
    if state.but_drawflag & draw_flags::ANIMATED_CHANGED != 0 {
        return Some(wcol_state.inner_changed_sel);
    }
    if state.but_flag & but_flags::ANIMATED_KEY != 0 {
        return Some(wcol_state.inner_key_sel);
    }
    if state.but_flag & but_flags::ANIMATED != 0 {
        return Some(wcol_state.inner_anim_sel);
    }
    if state.but_flag & but_flags::DRIVEN != 0 {
        return Some(wcol_state.inner_driven_sel);
    }
    if state.but_flag & but_flags::OVERRIDDEN != 0 {
        return Some(wcol_state.inner_overridden_sel);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeColors {
    pub link: Rgba,
    pub redalert: Rgba,
    pub list_item: WidgetColors,
}
impl Default for ThemeColors {
    fn default() -> Self {
        Self {
            link: [90, 160, 255, 255],
            redalert: [200, 60, 60, 128],
            list_item: WidgetColors::default(),
        }
    }
}

/// `widget_state`: resolve theme colors for select/hover/default/link/
/// red-alert/drag-multi/node-active and animation blending.
pub fn widget_state(
    theme: WidgetColors,
    wcol_state: &WidgetStateColors,
    theme_colors: &ThemeColors,
    state: &WidgetStateInfo,
    emboss: EmbossType,
    has_draw: bool,
) -> WidgetColors {
    let mut wcol = if state.but_flag & but_flags::LIST_ITEM != 0 {
        let mut c = theme_colors.list_item;
        if state.but_flag
            & (but_flags::DISABLED | but_flags::INACTIVE | but_flags::SEARCH_FILTER_NO_MATCH)
            != 0
        {
            widget_color_disabled(&mut c, state);
        }
        c
    } else {
        theme
    };
    if state.draw_as_link {
        wcol.text = theme_colors.link;
        wcol.text_sel = theme_colors.link;
        if state.but_flag
            & (but_flags::DISABLED | but_flags::INACTIVE | but_flags::SEARCH_FILTER_NO_MATCH)
            != 0
        {
            widget_color_disabled(&mut wcol, state);
        }
    }
    let color_blend = widget_color_blend_from_flags(wcol_state, state, emboss);
    if state.but_flag & but_flags::SELECT != 0 {
        wcol.inner = wcol.inner_sel;
        wcol.outline = wcol.outline_sel;
        if let Some(blend) = color_blend {
            color_blend_3ubv(&mut wcol.inner, blend, wcol_state.blend);
        }
        wcol.text[..3].copy_from_slice(&wcol.text_sel[..3]);
        std::mem::swap(&mut wcol.shadetop, &mut wcol.shadedown);
    } else {
        if state.but_flag & but_flags::ACTIVE_DEFAULT != 0 {
            wcol.inner = wcol.inner_sel;
            wcol.outline = wcol.outline_sel;
            wcol.text = wcol.text_sel;
        }
        if let Some(blend) = color_blend {
            color_blend_3ubv(&mut wcol.inner, blend, wcol_state.blend);
        }
        if state.but_flag & but_flags::HOVER != 0 {
            widget_color_hover(&mut wcol);
        }
    }
    if state.but_flag & but_flags::REDALERT != 0 {
        let red = theme_colors.redalert;
        let red_alpha = red[3] as f32 / 255.0;
        if has_draw && emboss != EmbossType::None {
            color_blend_3ubv(&mut wcol.outline, red, red_alpha);
            color_blend_3ubv(&mut wcol.inner, red, red_alpha);
        } else {
            color_blend_3ubv(&mut wcol.text, red, red_alpha);
        }
    }
    if state.but_flag & but_flags::DRAG_MULTI != 0 {
        wcol.inner = wcol.inner_sel;
        wcol.outline = wcol.outline_sel;
        std::mem::swap(&mut wcol.shadetop, &mut wcol.shadedown);
        let text_sel = wcol.text_sel;
        color_blend_3ubv(&mut wcol.text, text_sel, 0.85);
    }
    if state.but_flag & but_flags::NODE_ACTIVE != 0 {
        color_blend_3ubv(&mut wcol.inner, [86, 128, 194, 255], 0.3);
    }
    wcol
}

pub fn widget_radius_from_zoom(zoom: f32, wcol: &WidgetColors, widget_unit: f32) -> f32 {
    wcol.roundness * widget_unit * zoom
}
pub fn widget_radius_from_rcti(rect: &RectI, wcol: &WidgetColors) -> f32 {
    wcol.roundness * rect.size_y() as f32
}

/// Emboss shadow under a button: not when aligned down, and for vertical
/// tab stacks only at the end / before separators.
pub fn draw_emboss(
    drawflag: i32,
    is_tab: bool,
    block_rect: &RectI,
    next_is_none_or_separator: bool,
) -> bool {
    if drawflag & draw_flags::ALIGN_DOWN != 0 {
        return false;
    }
    if is_tab && block_rect.size_y() > block_rect.size_x() && !next_is_none_or_separator {
        return false;
    }
    true
}

/// Slider state: item color desaturated + blended + contrast-ensured.
pub fn widget_state_numslider(
    theme: WidgetColors,
    wcol_state: &WidgetStateColors,
    theme_colors: &ThemeColors,
    state: &WidgetStateInfo,
    emboss: EmbossType,
) -> WidgetColors {
    let mut wcol = widget_state(theme, wcol_state, theme_colors, state, emboss, true);
    if let Some(blend) = widget_color_blend_from_flags(wcol_state, state, emboss) {
        let gray = srgb_to_grayscale_byte(wcol.item) as u8;
        wcol.item[0] = gray;
        wcol.item[1] = gray;
        wcol.item[2] = gray;
        color_blend_3ubv(&mut wcol.item, blend, wcol_state.blend);
        let inner = wcol.inner;
        color_ensure_contrast_v3(&mut wcol.item, inner, 30);
    }
    if state.but_flag & but_flags::SELECT != 0 {
        std::mem::swap(&mut wcol.shadetop, &mut wcol.shadedown);
    }
    wcol
}

/// Label state: text from theme, selected text when selected/hovered.
pub fn widget_state_label(
    theme: WidgetColors,
    state: &WidgetStateInfo,
) -> WidgetColors {
    let mut wcol = theme;
    if state.but_flag & (but_flags::SELECT | but_flags::HOVER) != 0 {
        wcol.text = wcol.text_sel;
    }
    if state.but_flag
        & (but_flags::DISABLED | but_flags::INACTIVE | but_flags::SEARCH_FILTER_NO_MATCH)
        != 0
    {
        widget_color_disabled(&mut wcol, state);
    }
    wcol
}

/// Soft shadow rect under a menu (offset, expanded).
pub fn widget_softshadow_rect(rect: &RectI, shadow_size: i32) -> RectI {
    RectI::new(
        rect.xmin - shadow_size,
        rect.xmax + shadow_size,
        rect.ymin - shadow_size,
        rect.ymax + shadow_size / 2,
    )
}

/// HSV circle: position -> (hue, saturation) with value from the slider;
/// outside the circle clamps to the rim.
pub fn hsvcircle_vals_from_pos(
    rect: &RectI,
    pos: [f32; 2],
    value: f32,
) -> [f32; 3] {
    let (cx, cy) = (rect.cent_x(), rect.cent_y());
    let radius = rect.size_x().min(rect.size_y()) as f32 * 0.5;
    let dx = (pos[0] - cx) / radius.max(1.0);
    let dy = (pos[1] - cy) / radius.max(1.0);
    let sat = (dx * dx + dy * dy).sqrt().min(1.0);
    let hue = dy.atan2(dx) / std::f32::consts::TAU;
    [hue.rem_euclid(1.0), sat, value]
}
pub fn hsvcircle_pos_from_vals(rect: &RectI, hsv: [f32; 3]) -> [f32; 2] {
    let (cx, cy) = (rect.cent_x(), rect.cent_y());
    let radius = rect.size_x().min(rect.size_y()) as f32 * 0.5;
    let angle = hsv[0] * std::f32::consts::TAU;
    [
        cx + angle.cos() * hsv[1].clamp(0.0, 1.0) * radius,
        cy + angle.sin() * hsv[1].clamp(0.0, 1.0) * radius,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientType {
    Sv,
    Hs,
    Hv,
    V,
    L,
}
/// HSV cube/square: position -> two channels by gradient type, third kept.
pub fn hsvcube_vals_from_pos(
    rect: &RectI,
    pos: [f32; 2],
    gradient: GradientType,
    current: [f32; 3],
) -> [f32; 3] {
    let u = ((pos[0] - rect.xmin as f32) / rect.size_x().max(1) as f32).clamp(0.0, 1.0);
    let v = ((pos[1] - rect.ymin as f32) / rect.size_y().max(1) as f32).clamp(0.0, 1.0);
    let mut out = current;
    match gradient {
        GradientType::Sv => {
            out[1] = u;
            out[2] = v;
        }
        GradientType::Hs => {
            out[0] = u;
            out[1] = v;
        }
        GradientType::Hv => {
            out[0] = u;
            out[2] = v;
        }
        GradientType::V | GradientType::L => {
            out[2] = u;
        }
    }
    out
}
pub fn hsvcube_pos_from_vals(rect: &RectI, gradient: GradientType, hsv: [f32; 3]) -> [f32; 2] {
    let (u, v) = match gradient {
        GradientType::Sv => (hsv[1], hsv[2]),
        GradientType::Hs => (hsv[0], hsv[1]),
        GradientType::Hv => (hsv[0], hsv[2]),
        GradientType::V | GradientType::L => (hsv[2], 0.5),
    };
    [
        rect.xmin as f32 + u.clamp(0.0, 1.0) * rect.size_x() as f32,
        rect.ymin as f32 + v.clamp(0.0, 1.0) * rect.size_y() as f32,
    ]
}

/// Gradient color stops for an HSV slider bar (hue varies or value varies).
pub fn gradient_hsv_stops(hsv: [f32; 3], gradient: GradientType, stops: usize) -> Vec<[f32; 3]> {
    (0..stops.max(2))
        .map(|i| {
            let t = i as f32 / (stops.max(2) - 1) as f32;
            let mut c = hsv;
            match gradient {
                GradientType::Hs | GradientType::Hv => c[0] = t,
                GradientType::Sv => c[1] = t,
                GradientType::V | GradientType::L => c[2] = t,
            }
            c
        })
        .collect()
}

/// Separator line rect (horizontal or vertical, centered, inset).
pub fn separator_rect(rect: &RectI, vertical: bool, inset: i32) -> RectI {
    if vertical {
        let cx = rect.cent_x() as i32;
        RectI::new(cx, cx + 1, rect.ymin + inset, rect.ymax - inset)
    } else {
        let cy = rect.cent_y() as i32;
        RectI::new(rect.xmin + inset, rect.xmax - inset, cy, cy + 1)
    }
}

/// Number button: left/right arrow zones and text padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NumButLayout {
    pub left_arrow: RectI,
    pub right_arrow: RectI,
    pub text_rect: RectI,
    pub show_arrows: bool,
}
pub fn widget_numbut_layout(rect: &RectI, hover_or_active: bool, emboss_none: bool) -> NumButLayout {
    let arrow_w = (rect.size_y() as f32 * NUM_BUT_PADDING_FACTOR) as i32;
    let show = hover_or_active && !emboss_none;
    NumButLayout {
        left_arrow: RectI::new(rect.xmin, rect.xmin + arrow_w, rect.ymin, rect.ymax),
        right_arrow: RectI::new(rect.xmax - arrow_w, rect.xmax, rect.ymin, rect.ymax),
        text_rect: RectI::new(
            rect.xmin + if show { arrow_w } else { 2 },
            rect.xmax - if show { arrow_w } else { 2 },
            rect.ymin,
            rect.ymax,
        ),
        show_arrows: show,
    }
}

/// Scrollbar slider rect from view fraction and offset.
pub fn widget_scroll_slider(
    rect: &RectI,
    view_fraction: f32,
    offset_fraction: f32,
    vertical: bool,
) -> RectI {
    let frac = view_fraction.clamp(0.0, 1.0);
    let off = offset_fraction.clamp(0.0, 1.0 - frac);
    if vertical {
        let h = (rect.size_y() as f32 * frac) as i32;
        let y0 = rect.ymin + (rect.size_y() as f32 * off) as i32;
        RectI::new(rect.xmin, rect.xmax, y0, y0 + h.max(4))
    } else {
        let w = (rect.size_x() as f32 * frac) as i32;
        let x0 = rect.xmin + (rect.size_x() as f32 * off) as i32;
        RectI::new(x0, x0 + w.max(4), rect.ymin, rect.ymax)
    }
}

/// Progress bar fill rect + optional text percent.
pub fn widget_progress_bar(rect: &RectI, progress: f32) -> (RectI, i32) {
    let p = progress.clamp(0.0, 1.0);
    let w = (rect.size_x() as f32 * p) as i32;
    (
        RectI::new(rect.xmin, rect.xmin + w, rect.ymin, rect.ymax),
        (p * 100.0).round() as i32,
    )
}
/// Progress ring arc: start/end angles (radians, from top, clockwise).
pub fn widget_progress_ring(progress: f32) -> (f32, f32) {
    let start = std::f32::consts::FRAC_PI_2;
    (start, start - progress.clamp(0.0, 1.0) * std::f32::consts::TAU)
}

/// Number slider fill fraction and fill rect; value outside soft range
/// still fills proportionally to hard range when provided.
pub fn widget_numslider_fill(
    rect: &RectI,
    value: f32,
    softmin: f32,
    softmax: f32,
) -> (f32, RectI) {
    let frac = if softmax > softmin {
        ((value - softmin) / (softmax - softmin)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let w = (rect.size_x() as f32 * frac) as i32;
    (frac, RectI::new(rect.xmin, rect.xmin + w, rect.ymin, rect.ymax))
}

/// Swatch: checkerboard cell size and keyed border inset.
pub fn widget_swatch_checker(rect: &RectI, keyed: bool) -> (i32, RectI) {
    let cell = (rect.size_y() / 2).max(2);
    let inset = if keyed { SWATCH_KEYED_BORDER } else { 1 };
    (
        cell,
        RectI::new(
            rect.xmin + inset,
            rect.xmax - inset,
            rect.ymin + inset,
            rect.ymax - inset,
        ),
    )
}
/// Whether a point is on a light checker square.
pub fn swatch_checker_light(x: i32, y: i32, cell: i32) -> bool {
    ((x / cell.max(1)) + (y / cell.max(1))) % 2 == 0
}

/// Unit-vector widget: direction point inside the rect (y flipped).
pub fn widget_unitvec_point(rect: &RectI, vec: [f32; 2]) -> [f32; 2] {
    let r = rect.size_x().min(rect.size_y()) as f32 * 0.5;
    [
        rect.cent_x() + vec[0].clamp(-1.0, 1.0) * r,
        rect.cent_y() + vec[1].clamp(-1.0, 1.0) * r,
    ]
}

/// Option/radio/checkbox mark geometry kind by state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkKind {
    None,
    Check,
    Dash,
    Dot,
}
pub fn widget_option_mark(selected: bool, indeterminate: bool) -> MarkKind {
    if indeterminate {
        MarkKind::Dash
    } else if selected {
        MarkKind::Check
    } else {
        MarkKind::None
    }
}
pub fn widget_radio_mark(selected: bool) -> MarkKind {
    if selected {
        MarkKind::Dot
    } else {
        MarkKind::None
    }
}

/// Tab corner rounding: outer corners rounded, inner (attached) square;
/// selected tab merges with the panel below/above.
pub fn widget_tab_corners(selected: bool, vertical: bool) -> i32 {
    if vertical {
        roundbox::CORNER_TOP_LEFT | roundbox::CORNER_BOTTOM_LEFT
    } else if selected {
        roundbox::CORNER_TOP_LEFT | roundbox::CORNER_TOP_RIGHT
    } else {
        roundbox::ALL
    }
}

/// Node socket: circle center/radius and link direction offset.
pub fn widget_nodesocket(rect: &RectI, is_output: bool) -> ([f32; 2], f32) {
    let r = rect.size_y() as f32 * 0.3;
    let x = if is_output {
        rect.xmax as f32 - r
    } else {
        rect.xmin as f32 + r
    };
    ([x, rect.cent_y()], r)
}

/// List item background alpha by alternating row / selection.
pub fn widget_list_item_alpha(index: usize, selected: bool, active: bool) -> f32 {
    if active {
        1.0
    } else if selected {
        0.7
    } else if index % 2 == 0 {
        0.15
    } else {
        0.0
    }
}

/// Preview tile: image rect above label strip.
pub fn widget_preview_tile(rect: &RectI, label_h: i32) -> (RectI, RectI) {
    (
        RectI::new(rect.xmin, rect.xmax, rect.ymin + label_h, rect.ymax),
        RectI::new(rect.xmin, rect.xmax, rect.ymin, rect.ymin + label_h),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    Label,
    Text,
    TextBox,
    But,
    Decorator,
    Num,
    NumSlider,
    Row,
    ListRow,
    SearchMenu,
    Tab,
    ButToggle,
    Toggle,
    ToggleN,
    Checkbox,
    CheckboxN,
    Menu,
    Block,
    Popover,
    Pulldown,
    ButMenu,
    Color,
    Roundbox,
    ListBox,
    PreviewTile,
    Extra,
    HsvCube,
    HsvCircle,
    ColorBand,
    Unitvec,
    Image,
    Histogram,
    Waveform,
    Vectorscope,
    Curve,
    CurveProfile,
    Progress,
    ViewItem,
    Scroll,
    Grip,
    TrackPreview,
    NodeSocket,
    Sepr,
    SeprSpacer,
    SeprLine,
    Regular,
}

/// Context flags affecting style choice in `draw_button`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DrawButtonContext {
    pub in_menu: bool,
    pub in_pie: bool,
    pub use_unpadded_menu_item: bool,
    pub toolbar: bool,
    pub checkbox_as_toggle: bool,
    pub menu_draw_as_popover: bool,
    pub popover_has_icon: bool,
    pub align: bool,
}

/// `draw_button` style dispatch (special-draw kinds return `None` and are
/// handled by their dedicated draw functions).
pub fn widget_style_for_button(kind: ButtonKind, ctx: DrawButtonContext) -> Option<WidgetStyle> {
    use ButtonKind as B;
    if ctx.in_pie {
        return Some(WidgetStyle::MenuItemPie);
    }
    if ctx.in_menu {
        return Some(match kind {
            B::Color => WidgetStyle::Swatch,
            B::Label | B::Sepr | B::SeprLine => WidgetStyle::Label,
            B::PreviewTile => WidgetStyle::PreviewTile,
            B::NodeSocket => WidgetStyle::NodeSocket,
            B::Popover if ctx.menu_draw_as_popover => {
                if ctx.popover_has_icon {
                    WidgetStyle::MenuIconRadio
                } else {
                    WidgetStyle::MenuRadio
                }
            }
            B::Text => WidgetStyle::IconLabel,
            _ if ctx.use_unpadded_menu_item => WidgetStyle::MenuItemUnpadded,
            _ => WidgetStyle::MenuItem,
        });
    }
    Some(match kind {
        B::Label => WidgetStyle::Label,
        B::Sepr | B::SeprSpacer | B::SeprLine => WidgetStyle::Label,
        B::But | B::Decorator => {
            if ctx.toolbar {
                WidgetStyle::ToolbarItem
            } else {
                WidgetStyle::Exec
            }
        }
        B::Num => WidgetStyle::Number,
        B::NumSlider => WidgetStyle::Slider,
        B::Row => WidgetStyle::Radio,
        B::ListRow => WidgetStyle::ListItem,
        B::TextBox | B::Text | B::SearchMenu => WidgetStyle::Name,
        B::Tab => WidgetStyle::Tab,
        B::ButToggle | B::Toggle | B::ToggleN => WidgetStyle::Toggle,
        B::Checkbox | B::CheckboxN => {
            if ctx.checkbox_as_toggle {
                WidgetStyle::Toggle
            } else {
                WidgetStyle::Checkbox
            }
        }
        B::Menu | B::Block => {
            if ctx.menu_draw_as_popover {
                WidgetStyle::MenuNodeLink
            } else {
                WidgetStyle::MenuRadio
            }
        }
        B::Popover => {
            if ctx.popover_has_icon {
                WidgetStyle::MenuIconRadio
            } else {
                WidgetStyle::MenuRadio
            }
        }
        B::Pulldown => WidgetStyle::Pulldown,
        B::ButMenu => WidgetStyle::MenuItem,
        B::Color => WidgetStyle::Swatch,
        B::Roundbox | B::ListBox | B::Extra => WidgetStyle::Box,
        B::PreviewTile => WidgetStyle::PreviewTile,
        B::Unitvec => WidgetStyle::Unitvec,
        B::Progress => WidgetStyle::Progress,
        B::ViewItem => WidgetStyle::ViewItem,
        B::Scroll => WidgetStyle::Scroll,
        B::Grip => WidgetStyle::Icon,
        B::NodeSocket => WidgetStyle::NodeSocket,
        B::HsvCube
        | B::HsvCircle
        | B::ColorBand
        | B::Image
        | B::Histogram
        | B::Waveform
        | B::Vectorscope
        | B::Curve
        | B::CurveProfile
        | B::TrackPreview => return None,
        B::Regular => WidgetStyle::Regular,
    })
}

/// Callback names bound to a widget style in the `widget_type` table:
/// (state, draw, custom, text).
pub fn widget_type_callbacks(style: WidgetStyle) -> (&'static str, &'static str, &'static str) {
    use WidgetStyle as W;
    match style {
        W::Slider => ("widget_state_numslider", "widget_numslider", "widget_draw_text"),
        W::Number => ("widget_state", "widget_numbut", "widget_draw_text"),
        W::Pulldown => ("widget_state_pulldown", "widget_pulldownbut", "widget_draw_text_icon"),
        W::MenuItem => ("widget_state_menu_item", "widget_menu_itembut", "widget_draw_text_icon"),
        W::MenuItemUnpadded => (
            "widget_state_menu_item",
            "widget_menu_itembut_unpadded",
            "widget_draw_text_icon",
        ),
        W::MenuItemPie => (
            "widget_state_pie_menu_item",
            "widget_menu_pie_itembut",
            "widget_draw_text_icon",
        ),
        W::MenuBack => ("widget_state_nothing", "widget_menu_back", ""),
        W::Label | W::IconLabel => ("widget_state_label", "widget_but", "widget_draw_text_icon"),
        W::Checkbox | W::Toggle | W::Radio => {
            ("widget_state_option_menu", "widget_optionbut", "widget_draw_text_icon")
        }
        W::Tab => ("widget_state", "widget_tab", "widget_draw_text_icon"),
        W::Swatch => ("widget_state", "widget_swatch", ""),
        W::Scroll => ("widget_state_nothing", "widget_scroll", ""),
        W::Progress => ("widget_state_nothing", "widget_progress_indicator", "widget_draw_text"),
        W::Box => ("widget_state_nothing", "widget_box", ""),
        W::ListItem => ("widget_state", "widget_list_itembut", "widget_draw_text_icon"),
        W::PreviewTile => ("widget_state", "widget_preview_tile", "widget_draw_text"),
        W::Unitvec => ("widget_state", "widget_unitvec", ""),
        W::NodeSocket => ("widget_state_nothing", "widget_nodesocket", ""),
        W::Name | W::NameLink | W::Filename => {
            ("widget_state", "widget_textbut", "widget_draw_textbox")
        }
        _ => ("widget_state", "widget_but", "widget_draw_text_icon"),
    }
}

/// Roundbox alignment from button draw flags: aligned sides are square.
pub fn widget_roundbox_set(drawflag: i32, kind: ButtonKind) -> i32 {
    if kind == ButtonKind::Pulldown {
        return roundbox::ALL;
    }
    let mut corners = roundbox::ALL;
    if drawflag & draw_flags::ALIGN_TOP != 0 {
        corners &= !(roundbox::CORNER_TOP_LEFT | roundbox::CORNER_TOP_RIGHT);
    }
    if drawflag & draw_flags::ALIGN_DOWN != 0 {
        corners &= !(roundbox::CORNER_BOTTOM_LEFT | roundbox::CORNER_BOTTOM_RIGHT);
    }
    if drawflag & draw_flags::ALIGN_LEFT != 0 {
        corners &= !(roundbox::CORNER_TOP_LEFT | roundbox::CORNER_BOTTOM_LEFT);
    }
    if drawflag & draw_flags::ALIGN_RIGHT != 0 {
        corners &= !(roundbox::CORNER_TOP_RIGHT | roundbox::CORNER_BOTTOM_RIGHT);
    }
    corners
}

#[derive(Clone, Debug, PartialEq)]
pub enum WidgetDrawAction {
    Roundbox { corners: i32, radius: f32 },
    Emboss,
    Icon { rect: RectI },
    Text { clipped: String },
    SubmenuTria,
    HoldActionMark,
    ExtraIcons,
    Special(&'static str),
    DisabledAlpha(f32),
}

/// `draw_button` plan: style, resolved colors, corners, and draw steps.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawButtonPlan {
    pub style: Option<WidgetStyle>,
    pub colors: WidgetColors,
    pub corners: i32,
    pub actions: Vec<WidgetDrawAction>,
}
#[allow(clippy::too_many_arguments)]
pub fn draw_button_plan(
    kind: ButtonKind,
    ctx: DrawButtonContext,
    rect: &RectI,
    state: &WidgetStateInfo,
    theme: WidgetColors,
    wcol_state: &WidgetStateColors,
    theme_colors: &ThemeColors,
    text: &str,
    char_width: f32,
    has_submenu: bool,
) -> DrawButtonPlan {
    let style = widget_style_for_button(kind, ctx);
    let mut colors = match style {
        Some(WidgetStyle::Slider) => {
            widget_state_numslider(theme, wcol_state, theme_colors, state, state.emboss)
        }
        Some(WidgetStyle::Label) | Some(WidgetStyle::IconLabel) => {
            widget_state_label(theme, state)
        }
        _ => widget_state(theme, wcol_state, theme_colors, state, state.emboss, true),
    };
    let alpha = widget_alpha_factor(state);
    let mut actions = Vec::new();
    if alpha < 1.0 {
        widget_color_disabled(&mut colors, state);
        actions.push(WidgetDrawAction::DisabledAlpha(alpha));
    }
    let corners = widget_roundbox_set(state.but_drawflag, kind);
    let radius = widget_radius_from_rcti(rect, &colors);
    match kind {
        ButtonKind::HsvCircle => actions.push(WidgetDrawAction::Special("draw_but_HSVCIRCLE")),
        ButtonKind::HsvCube => actions.push(WidgetDrawAction::Special("draw_but_HSVCUBE")),
        ButtonKind::ColorBand => actions.push(WidgetDrawAction::Special("draw_but_COLORBAND")),
        ButtonKind::Image => actions.push(WidgetDrawAction::Special("draw_but_IMAGE")),
        ButtonKind::Histogram => actions.push(WidgetDrawAction::Special("draw_but_HISTOGRAM")),
        ButtonKind::Waveform => actions.push(WidgetDrawAction::Special("draw_but_WAVEFORM")),
        ButtonKind::Vectorscope => actions.push(WidgetDrawAction::Special("draw_but_VECTORSCOPE")),
        ButtonKind::Curve => actions.push(WidgetDrawAction::Special("draw_but_CURVE")),
        ButtonKind::CurveProfile => {
            actions.push(WidgetDrawAction::Special("draw_but_CURVEPROFILE"))
        }
        ButtonKind::TrackPreview => {
            actions.push(WidgetDrawAction::Special("draw_but_TRACKPREVIEW"))
        }
        _ => actions.push(WidgetDrawAction::Roundbox { corners, radius }),
    }
    if draw_emboss(state.but_drawflag, kind == ButtonKind::Tab, rect, true)
        && state.emboss == EmbossType::Emboss
    {
        actions.push(WidgetDrawAction::Emboss);
    }
    if state.but_flag & but_flags::HAS_ICON != 0 {
        actions.push(WidgetDrawAction::Icon {
            rect: widget_icon_centered_rect(rect),
        });
    }
    if !text.is_empty() {
        actions.push(WidgetDrawAction::Text {
            clipped: text_clip_middle(text, rect.size_x() as f32, char_width),
        });
    }
    if has_submenu {
        actions.push(WidgetDrawAction::SubmenuTria);
    }
    if state.has_hold_action {
        actions.push(WidgetDrawAction::HoldActionMark);
    }
    DrawButtonPlan { style, colors, corners, actions }
}

/// Menu/popover/tooltip background plan.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuBackPlan {
    pub style: WidgetStyle,
    pub shadow_rect: Option<RectI>,
    pub corners: i32,
    pub arrow: Option<[[f32; 2]; 3]>,
}
pub fn draw_menu_back(rect: &RectI, use_shadow: bool) -> MenuBackPlan {
    MenuBackPlan {
        style: WidgetStyle::MenuBack,
        shadow_rect: use_shadow.then(|| widget_softshadow_rect(rect, 8)),
        corners: roundbox::ALL,
        arrow: None,
    }
}
pub fn draw_popover_back(rect: &RectI, direction_up: bool, arrow_x: f32) -> MenuBackPlan {
    let mut plan = draw_menu_back(rect, true);
    let y = if direction_up {
        rect.ymax as f32
    } else {
        rect.ymin as f32
    };
    let dir = if direction_up { 1.0 } else { -1.0 };
    plan.arrow = Some([
        [arrow_x - 8.0, y],
        [arrow_x + 8.0, y],
        [arrow_x, y + dir * 8.0],
    ]);
    plan
}
pub fn draw_tooltip_background(rect: &RectI) -> MenuBackPlan {
    MenuBackPlan {
        style: WidgetStyle::Tooltip,
        shadow_rect: Some(widget_softshadow_rect(rect, 6)),
        corners: roundbox::ALL,
        arrow: None,
    }
}
pub fn tooltip_get_theme(theme: &WidgetColors) -> WidgetColors {
    *theme
}

/// Pie center disc: radius from title/icon, alpha fade.
pub fn draw_pie_center(center: [f32; 2], radius: f32, alpha: f32) -> (RectI, f32) {
    (
        RectI::new(
            (center[0] - radius) as i32,
            (center[0] + radius) as i32,
            (center[1] - radius) as i32,
            (center[1] + radius) as i32,
        ),
        alpha.clamp(0.0, 1.0),
    )
}
/// Shaded disc segment angles for pie item highlight.
pub fn draw_disk_shaded(start: f32, end: f32, segments: usize) -> Vec<[f32; 2]> {
    (0..=segments.max(1))
        .map(|i| {
            let a = start + (end - start) * i as f32 / segments.max(1) as f32;
            [a.cos(), a.sin()]
        })
        .collect()
}

/// Clip triangle shown when a menu is scroll-clipped at top/bottom.
pub fn draw_clip_tri(rect: &RectI, at_top: bool) -> [[f32; 2]; 3] {
    let cx = rect.cent_x();
    if at_top {
        [
            [cx, rect.ymax as f32 - 2.0],
            [cx - 6.0, rect.ymax as f32 - 10.0],
            [cx + 6.0, rect.ymax as f32 - 10.0],
        ]
    } else {
        [
            [cx, rect.ymin as f32 + 2.0],
            [cx + 6.0, rect.ymin as f32 + 10.0],
            [cx - 6.0, rect.ymin as f32 + 10.0],
        ]
    }
}

/// Menu item draw plan (stateless preview variant shares geometry).
pub fn draw_menu_item_plan(
    rect: &RectI,
    text: &str,
    char_width: f32,
    unpadded: bool,
    has_icon: bool,
) -> (RectI, String) {
    let pad = if unpadded { 2 } else { 8 };
    let icon_w = if has_icon { rect.size_y() } else { 0 };
    let text_rect = RectI::new(
        rect.xmin + pad + icon_w,
        rect.xmax - pad,
        rect.ymin,
        rect.ymax,
    );
    (
        text_rect,
        text_clip_middle(text, text_rect.size_x() as f32, char_width),
    )
}
pub fn draw_preview_item_plan(rect: &RectI, label: &str, char_width: f32) -> (RectI, RectI, String) {
    let (image, label_rect) = widget_preview_tile(rect, 16);
    (
        image,
        label_rect,
        text_clip_middle(label, label_rect.size_x() as f32, char_width),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blend_and_contrast() {
        assert_eq!(color_blend_v4_v4v4([255, 0, 0, 255], [0, 0, 0, 255], 1.0)[0], 254);
        let mut c = [100, 100, 100, 255];
        color_ensure_contrast_v3(&mut c, [110, 110, 110, 255], 30);
        assert!(srgb_to_grayscale_byte(c) <= 80);
    }
    #[test]
    fn roundbox_corners() {
        let rect = RectI::new(0, 100, 0, 20);
        let all = round_box_edges(&rect, 5.0, roundbox::ALL);
        assert_eq!(all.len(), 4 * WIDGET_CURVE_RESOLU);
        let square = round_box_edges(&rect, 5.0, 0);
        assert_eq!(square.len(), 4);
        assert_eq!(
            widget_roundbox_set(draw_flags::ALIGN_DOWN, ButtonKind::But),
            roundbox::CORNER_TOP_LEFT | roundbox::CORNER_TOP_RIGHT
        );
    }
    #[test]
    fn text_clipping() {
        assert_eq!(text_clip_right("hello world", 35.0, 7.0), "hell…");
        let mid = text_clip_middle("abcdefghij", 35.0, 7.0);
        assert!(mid.starts_with("ab") && mid.ends_with("ij"));
        let (vis, cur) = text_clip_cursor("abcdefghij", 9, 35.0, 7.0);
        assert_eq!(vis.chars().count(), 5);
        assert!(cur < 5);
        assert_eq!(text_wrap_lines("aa bb cc", 35.0, 7.0), vec!["aa bb", "cc"]);
    }
    #[test]
    fn state_select_hover_disabled() {
        let theme = WidgetColors::default();
        let sc = WidgetStateColors::default();
        let tc = ThemeColors::default();
        let sel = WidgetStateInfo { but_flag: but_flags::SELECT, ..Default::default() };
        let w = widget_state(theme, &sc, &tc, &sel, EmbossType::Emboss, true);
        assert_eq!(w.inner, theme.inner_sel);
        assert_eq!(w.shadetop, theme.shadedown);
        let dis = WidgetStateInfo {
            but_flag: but_flags::DISABLED | but_flags::SEARCH_FILTER_NO_MATCH,
            ..Default::default()
        };
        assert_eq!(widget_alpha_factor(&dis), 0.25);
        let anim = WidgetStateInfo { but_flag: but_flags::ANIMATED_KEY, ..Default::default() };
        assert_eq!(
            widget_color_blend_from_flags(&sc, &anim, EmbossType::Emboss),
            Some(sc.inner_key_sel)
        );
        assert_eq!(widget_color_blend_from_flags(&sc, &anim, EmbossType::None), None);
    }
    #[test]
    fn hsv_circle_round_trip() {
        let rect = RectI::new(0, 100, 0, 100);
        let pos = hsvcircle_pos_from_vals(&rect, [0.25, 0.5, 1.0]);
        let vals = hsvcircle_vals_from_pos(&rect, pos, 1.0);
        assert!((vals[0] - 0.25).abs() < 0.01);
        assert!((vals[1] - 0.5).abs() < 0.01);
        let cube = hsvcube_vals_from_pos(&rect, [50.0, 25.0], GradientType::Sv, [0.1, 0.0, 0.0]);
        assert_eq!(cube, [0.1, 0.5, 0.25]);
    }
    #[test]
    fn slider_scroll_progress() {
        let rect = RectI::new(0, 200, 0, 20);
        let (frac, fill) = widget_numslider_fill(&rect, 0.25, 0.0, 1.0);
        assert_eq!(frac, 0.25);
        assert_eq!(fill.xmax, 50);
        let slider = widget_scroll_slider(&rect, 0.5, 0.25, false);
        assert_eq!((slider.xmin, slider.xmax), (50, 150));
        assert_eq!(widget_progress_bar(&rect, 0.5).1, 50);
    }
    #[test]
    fn dispatch_table() {
        let menu = DrawButtonContext { in_menu: true, ..Default::default() };
        assert_eq!(
            widget_style_for_button(ButtonKind::Regular, menu),
            Some(WidgetStyle::MenuItem)
        );
        assert_eq!(
            widget_style_for_button(ButtonKind::HsvCircle, DrawButtonContext::default()),
            None
        );
        assert_eq!(
            widget_style_for_button(ButtonKind::Checkbox, DrawButtonContext::default()),
            Some(WidgetStyle::Checkbox)
        );
        let plan = draw_button_plan(
            ButtonKind::But,
            DrawButtonContext::default(),
            &RectI::new(0, 100, 0, 20),
            &STATE_INFO_NULL,
            WidgetColors::default(),
            &WidgetStateColors::default(),
            &ThemeColors::default(),
            "OK",
            7.0,
            false,
        );
        assert_eq!(plan.style, Some(WidgetStyle::Exec));
        assert!(!plan.actions.is_empty());
    }
}
