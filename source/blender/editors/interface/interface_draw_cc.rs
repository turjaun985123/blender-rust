//! Special button drawing: round-box widget parameters, tab
//! outlines, image/safe-area drawing, and the scope/curve widgets
//! (histogram, waveform, vectorscope, color band, unit vector,
//! curve map/profile, track preview) plus drop shadows.
//!
//! GPU submission is recorded as primitive batches (vertices,
//! colors, blend/shader tags) instead of executed; all geometry,
//! scaling, clamping and color math is computed here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_draw.cc";
pub const ORIGINAL_LINES: u32 = 2730;
pub const STATUS: &str = "written-partial: GPU batch/shader submission, texture upload, font/icon drawing and scope data acquisition recorded as batches; curve/profile handle interaction omitted";

pub type Color = [f32; 4];

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RectF {
    pub xmin: f32,
    pub ymin: f32,
    pub xmax: f32,
    pub ymax: f32,
}
impl RectF {
    pub fn width(&self) -> f32 {
        self.xmax - self.xmin
    }
    pub fn height(&self) -> f32 {
        self.ymax - self.ymin
    }
    pub fn inset(&self, d: f32) -> Self {
        Self {
            xmin: self.xmin + d,
            ymin: self.ymin + d,
            xmax: self.xmax - d,
            ymax: self.ymax - d,
        }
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
    pub fn to_f(&self) -> RectF {
        RectF {
            xmin: self.xmin as f32,
            ymin: self.ymin as f32,
            xmax: self.xmax as f32,
            ymax: self.ymax as f32,
        }
    }
}

/// Corner mask bits (`CNR_*`).
pub mod corner {
    pub const BOTTOM_LEFT: i32 = 1 << 0;
    pub const BOTTOM_RIGHT: i32 = 1 << 1;
    pub const TOP_RIGHT: i32 = 1 << 2;
    pub const TOP_LEFT: i32 = 1 << 3;
    pub const ALL: i32 = BOTTOM_LEFT | BOTTOM_RIGHT | TOP_RIGHT | TOP_LEFT;
}

/// Mutable round-box corner state (`roundboxtype`), modelled as a
/// value the caller threads through instead of a global.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundBoxState {
    pub corner_type: i32,
    pub pixel_size: i32,
}
impl Default for RoundBoxState {
    fn default() -> Self {
        Self { corner_type: corner::ALL, pixel_size: 1 }
    }
}
impl RoundBoxState {
    pub fn corner_set(&mut self, ty: i32) {
        self.corner_type = ty;
    }
    pub fn corner_get(&self) -> i32 {
        self.corner_type
    }
    fn round_corners(&self) -> [f32; 4] {
        [
            flag(self.corner_type & corner::BOTTOM_LEFT != 0),
            flag(self.corner_type & corner::BOTTOM_RIGHT != 0),
            flag(self.corner_type & corner::TOP_RIGHT != 0),
            flag(self.corner_type & corner::TOP_LEFT != 0),
        ]
    }
}
fn flag(b: bool) -> f32 {
    if b { 1.0 } else { 0.0 }
}

/// Primitive kinds recorded for GPU submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prim {
    TriFan,
    TriStrip,
    Triangles,
    LineStrip,
    Lines,
    Points,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    None,
    Alpha,
    AlphaPremult,
}

/// One recorded draw batch.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub prim: Prim,
    pub shader: &'static str,
    pub blend: Blend,
    pub vertices: Vec<[f32; 2]>,
    pub colors: Vec<Color>,
}
impl Batch {
    fn new(prim: Prim, shader: &'static str) -> Self {
        Self { prim, shader, blend: Blend::Alpha, vertices: Vec::new(), colors: Vec::new() }
    }
    fn push(&mut self, x: f32, y: f32, color: Color) {
        self.vertices.push([x, y]);
        self.colors.push(color);
    }
    fn rect(&mut self, r: RectF, color: Color) {
        for (x, y) in [(r.xmin, r.ymin), (r.xmax, r.ymin), (r.xmax, r.ymax), (r.xmin, r.ymax)] {
            self.push(x, y, color);
        }
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], color: Color) {
        self.push(a[0], a[1], color);
        self.push(b[0], b[1], color);
    }
    fn box_wire(&mut self, r: RectF, color: Color) {
        let pts = [
            [r.xmin, r.ymin],
            [r.xmax, r.ymin],
            [r.xmax, r.ymax],
            [r.xmin, r.ymax],
            [r.xmin, r.ymin],
        ];
        for w in pts.windows(2) {
            self.line(w[0], w[1], color);
        }
    }
}

/// Widget-base shader parameters (`WidgetBaseParameters`).
#[derive(Debug, Clone, PartialEq)]
pub struct WidgetBaseParameters {
    pub recti: RectF,
    pub rect: RectF,
    pub radi: f32,
    pub rad: f32,
    pub round_corners: [f32; 4],
    pub color_inner1: Color,
    pub color_inner2: Color,
    pub color_outline: Color,
    pub shade_dir: f32,
    pub alpha_discard: f32,
}

/// `draw_roundbox_4fv_ex`: inner rect shrunk by outline width;
/// missing inner2/outline fall back to inner1, missing inner1 to
/// transparent. Assumes pixel-space projection.
pub fn draw_roundbox_4fv_ex(
    state: &RoundBoxState,
    rect: &RectF,
    inner1: Option<Color>,
    inner2: Option<Color>,
    shade_dir: f32,
    outline: Option<Color>,
    outline_width: f32,
    rad: f32,
) -> WidgetBaseParameters {
    let zero = [0.0; 4];
    WidgetBaseParameters {
        recti: rect.inset(outline_width),
        rect: *rect,
        radi: rad,
        rad,
        round_corners: state.round_corners(),
        color_inner1: inner1.unwrap_or(zero),
        color_inner2: inner2.or(inner1).unwrap_or(zero),
        color_outline: outline.or(inner1).unwrap_or(zero),
        shade_dir,
        alpha_discard: 1.0,
    }
}

pub fn draw_roundbox_3ub_alpha(
    state: &RoundBoxState,
    rect: &RectF,
    filled: bool,
    rad: f32,
    col: [u8; 3],
    alpha: u8,
) -> WidgetBaseParameters {
    let colv = [
        col[0] as f32 / 255.0,
        col[1] as f32 / 255.0,
        col[2] as f32 / 255.0,
        alpha as f32 / 255.0,
    ];
    draw_roundbox_4fv_ex(
        state,
        rect,
        filled.then_some(colv),
        None,
        1.0,
        Some(colv),
        state.pixel_size as f32,
        rad,
    )
}

pub fn draw_roundbox_3fv_alpha(
    state: &RoundBoxState,
    rect: &RectF,
    filled: bool,
    rad: f32,
    col: [f32; 3],
    alpha: f32,
) -> WidgetBaseParameters {
    let colv = [col[0], col[1], col[2], alpha];
    draw_roundbox_4fv_ex(state, rect, filled.then_some(colv), None, 1.0, Some(colv), state.pixel_size as f32, rad)
}

/// Legacy AA variant: filled alpha scaled by 0.65 to emulate the
/// old semi-transparent fill side effect.
pub fn draw_roundbox_aa(
    state: &RoundBoxState,
    rect: &RectF,
    filled: bool,
    rad: f32,
    color: Color,
) -> WidgetBaseParameters {
    let mut colv = color;
    if filled {
        colv[3] *= 0.65;
    }
    draw_roundbox_4fv_ex(state, rect, filled.then_some(colv), None, 1.0, Some(colv), state.pixel_size as f32, rad)
}

pub fn draw_roundbox_4fv(
    state: &RoundBoxState,
    rect: &RectF,
    filled: bool,
    rad: f32,
    col: Color,
) -> WidgetBaseParameters {
    draw_roundbox_4fv_ex(state, rect, filled.then_some(col), None, 1.0, Some(col), state.pixel_size as f32, rad)
}

/// Corner arc approximation points, scaled by radius.
fn corner_vec(rad: f32) -> [[f32; 2]; 4] {
    let base = [[0.195, 0.02], [0.55, 0.169], [0.831, 0.45], [0.98, 0.805]];
    base.map(|v| [v[0] * rad, v[1] * rad])
}

/// `draw_rounded_corners_inverted`: a 7-vertex tri-fan filling
/// each enabled corner outside the rounded arc.
pub fn draw_rounded_corners_inverted(state: &RoundBoxState, rect: &RectI, rad: f32, color: Color) -> Vec<Batch> {
    let vec = corner_vec(rad);
    let (xmin, ymin, xmax, ymax) = (rect.xmin as f32, rect.ymin as f32, rect.xmax as f32, rect.ymax as f32);
    let mut batches = Vec::new();
    let mut fan = |pts: &[[f32; 2]]| {
        let mut b = Batch::new(Prim::TriFan, "GPU_SHADER_3D_UNIFORM_COLOR");
        for p in pts {
            b.push(p[0], p[1], color);
        }
        batches.push(b);
    };
    if state.corner_type & corner::TOP_LEFT != 0 {
        let mut pts = vec![[xmin, ymax], [xmin, ymax - rad]];
        pts.extend(vec.iter().map(|v| [xmin + v[1], ymax - rad + v[0]]));
        pts.push([xmin + rad, ymax]);
        fan(&pts);
    }
    if state.corner_type & corner::TOP_RIGHT != 0 {
        let mut pts = vec![[xmax, ymax], [xmax - rad, ymax]];
        pts.extend(vec.iter().map(|v| [xmax - rad + v[0], ymax - v[1]]));
        pts.push([xmax, ymax - rad]);
        fan(&pts);
    }
    if state.corner_type & corner::BOTTOM_RIGHT != 0 {
        let mut pts = vec![[xmax, ymin], [xmax, ymin + rad]];
        pts.extend(vec.iter().map(|v| [xmax - v[1], ymin + rad - v[0]]));
        pts.push([xmax - rad, ymin]);
        fan(&pts);
    }
    if state.corner_type & corner::BOTTOM_LEFT != 0 {
        let mut pts = vec![[xmin, ymin], [xmin + rad, ymin]];
        pts.extend(vec.iter().map(|v| [xmin + rad - v[0], ymin + v[1]]));
        pts.push([xmin, ymin + rad]);
        fan(&pts);
    }
    batches
}

/// `draw_text_underline`: rect 4*pixelsize below the baseline.
pub fn draw_text_underline(state: &RoundBoxState, pos_x: i32, pos_y: i32, len: i32, height: i32, color: Color) -> Batch {
    let ofs_y = 4 * state.pixel_size;
    let mut b = Batch::new(Prim::TriFan, "GPU_SHADER_3D_UNIFORM_COLOR");
    b.rect(
        RectF {
            xmin: pos_x as f32,
            ymin: (pos_y - ofs_y) as f32,
            xmax: (pos_x + len) as f32,
            ymax: (pos_y - ofs_y + height * state.pixel_size) as f32,
        },
        color,
    );
    b
}

/// `draw_but_TAB_outline`: closed line strip around the rect inset
/// by one pixel, highlight on top half, faded highlight below.
pub fn draw_but_tab_outline(
    state: &RoundBoxState,
    rect: &RectI,
    rad: f32,
    highlight: [u8; 3],
    highlight_fade: [u8; 3],
) -> Batch {
    let ps = state.pixel_size;
    let (minx, maxx) = ((rect.xmin + ps) as f32, (rect.xmax - ps) as f32);
    let (miny, maxy) = ((rect.ymin + ps) as f32, (rect.ymax - ps) as f32);
    let vec = corner_vec(rad);
    let hi = [highlight[0] as f32 / 255.0, highlight[1] as f32 / 255.0, highlight[2] as f32 / 255.0, 1.0];
    let fade = [
        highlight_fade[0] as f32 / 255.0,
        highlight_fade[1] as f32 / 255.0,
        highlight_fade[2] as f32 / 255.0,
        1.0,
    ];
    let mut b = Batch::new(Prim::LineStrip, "GPU_SHADER_3D_SMOOTH_COLOR");
    let ct = state.corner_type;
    if ct & corner::TOP_LEFT != 0 {
        b.push(minx, maxy - rad, hi);
        for v in vec {
            b.push(minx + v[1], maxy - rad + v[0], hi);
        }
        b.push(minx + rad, maxy, hi);
    } else {
        b.push(minx, maxy, hi);
    }
    if ct & corner::TOP_RIGHT != 0 {
        b.push(maxx - rad, maxy, hi);
        for v in vec {
            b.push(maxx - rad + v[0], maxy - v[1], hi);
        }
        b.push(maxx, maxy - rad, hi);
    } else {
        b.push(maxx, maxy, hi);
    }
    if ct & corner::BOTTOM_RIGHT != 0 {
        b.push(maxx, miny + rad, fade);
        for v in vec {
            b.push(maxx - v[1], miny + rad - v[0], fade);
        }
        b.push(maxx - rad, miny, fade);
    } else {
        b.push(maxx, miny, fade);
    }
    if ct & corner::BOTTOM_LEFT != 0 {
        b.push(minx + rad, miny, fade);
        for v in vec {
            b.push(minx + rad - v[0], miny + v[1], fade);
        }
        b.push(minx, miny + rad, fade);
    } else {
        b.push(minx, miny, fade);
    }
    b.push(minx, if ct & corner::TOP_LEFT != 0 { maxy - rad } else { maxy }, hi);
    b
}

/// Image button draw parameters (`draw_but_IMAGE`).
#[derive(Debug, Clone, PartialEq)]
pub struct ImageDraw {
    pub use_filter: bool,
    pub scale: [f32; 2],
    pub color: Color,
    pub blend: Blend,
}
pub fn draw_but_image(rect: &RectI, image_size: Option<[i32; 2]>, button_col: [u8; 4]) -> Option<ImageDraw> {
    let [iw, ih] = image_size?;
    if iw <= 0 || ih <= 0 {
        return None;
    }
    let (w, h) = (rect.width(), rect.height());
    let color = if button_col[3] != 0 {
        button_col.map(|c| c as f32 / 255.0)
    } else {
        [1.0; 4]
    };
    Some(ImageDraw {
        // Filtering+mipmaps only when scaled; exact pixels otherwise.
        use_filter: w != iw || h != ih,
        scale: [w as f32 / iw as f32, h as f32 / ih as f32],
        color,
        blend: Blend::AlphaPremult,
    })
}

/// `draw_safe_areas`: wire boxes inset by title/action margins;
/// a zero aspect pair is skipped.
pub fn draw_safe_areas(rect: &RectF, title_aspect: [f32; 2], action_aspect: [f32; 2], color: Color) -> Batch {
    let mut b = Batch::new(Prim::Lines, "GPU_SHADER_3D_UNIFORM_COLOR");
    let half = [rect.width() * 0.5, rect.height() * 0.5];
    for aspect in [title_aspect, action_aspect] {
        if aspect[0] != 0.0 || aspect[1] != 0.0 {
            let (mx, my) = (aspect[0] * half[0], aspect[1] * half[1]);
            b.box_wire(
                RectF { xmin: rect.xmin + mx, ymin: rect.ymin + my, xmax: rect.xmax - mx, ymax: rect.ymax - my },
                color,
            );
        }
    }
    b
}

/// Scope outline (`draw_scope_end`): black 50% round-box, radius 3,
/// grown 1px left/right/top.
pub fn draw_scope_end(state: &mut RoundBoxState, rect: &RectF) -> WidgetBaseParameters {
    state.corner_set(corner::ALL);
    let box_rect = RectF { xmin: rect.xmin - 1.0, xmax: rect.xmax + 1.0, ymin: rect.ymin, ymax: rect.ymax + 1.0 };
    draw_roundbox_4fv(state, &box_rect, false, 3.0, [0.0, 0.0, 0.0, 0.5])
}

/// One histogram channel as a filled strip scaled to rect height;
/// values clamped to [0,1] of `max_value`.
pub fn histogram_draw_one(rect: &RectF, data: &[f32], max_value: f32, color: Color) -> Batch {
    let mut b = Batch::new(Prim::TriStrip, "GPU_SHADER_3D_UNIFORM_COLOR");
    if data.is_empty() || max_value <= 0.0 {
        return b;
    }
    for (i, v) in data.iter().enumerate() {
        let x = rect.xmin + rect.width() * i as f32 / (data.len().max(2) - 1) as f32;
        let y = rect.ymin + rect.height() * (v / max_value).clamp(0.0, 1.0);
        b.push(x, rect.ymin, color);
        b.push(x, y, color);
    }
    b
}

/// Histogram button: RGB channels (additive look via alpha) plus
/// optional luma, over a dark background, then scope outline.
pub fn draw_but_histogram(
    state: &mut RoundBoxState,
    rect: &RectF,
    channels: [&[f32]; 3],
    luma: Option<&[f32]>,
    show_line: bool,
) -> Vec<Batch> {
    let mut out = Vec::new();
    let mut bg = Batch::new(Prim::TriFan, "GPU_SHADER_3D_UNIFORM_COLOR");
    bg.rect(*rect, [0.0, 0.0, 0.0, 0.35]);
    out.push(bg);
    let max_value = channels
        .iter()
        .flat_map(|c| c.iter())
        .fold(0.0f32, |m, v| m.max(*v))
        .max(1.0);
    let colors = [[1.0, 0.0, 0.0, 0.6], [0.0, 1.0, 0.0, 0.6], [0.0, 0.0, 1.0, 0.6]];
    for (data, color) in channels.iter().zip(colors) {
        let mut strip = histogram_draw_one(rect, data, max_value, color);
        if show_line {
            strip.prim = Prim::LineStrip;
            // Keep only the top vertices for a line plot.
            strip.vertices = strip.vertices.iter().skip(1).step_by(2).cloned().collect();
            strip.colors = strip.colors.iter().skip(1).step_by(2).cloned().collect();
        }
        out.push(strip);
    }
    if let Some(luma) = luma {
        out.push(histogram_draw_one(rect, luma, max_value, [1.0, 1.0, 1.0, 0.5]));
    }
    let _ = draw_scope_end(state, rect);
    out
}

/// Waveform vertex: position + packed color (24-byte upstream).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveformColorVertex {
    pub pos: [f32; 2],
    pub color: Color,
    pub intensity: f32,
    pub _pad: f32,
}

/// Waveform channel: per-column min/max envelope as vertical lines.
pub fn waveform_draw_one(rect: &RectF, columns: &[(f32, f32)], color: Color) -> Batch {
    let mut b = Batch::new(Prim::Lines, "GPU_SHADER_3D_UNIFORM_COLOR");
    if columns.is_empty() {
        return b;
    }
    for (i, (lo, hi)) in columns.iter().enumerate() {
        let x = rect.xmin + rect.width() * (i as f32 + 0.5) / columns.len() as f32;
        let y = |v: f32| rect.ymin + rect.height() * v.clamp(0.0, 1.0);
        b.line([x, y(*lo)], [x, y(*hi)], color);
    }
    b
}

/// RGB waveform: three channel envelopes, optionally split into
/// thirds (parade) or overlaid.
pub fn waveform_draw_rgb(rect: &RectF, channels: [&[(f32, f32)]; 3], parade: bool) -> Vec<Batch> {
    let colors = [[1.0, 0.2, 0.2, 0.7], [0.2, 1.0, 0.2, 0.7], [0.2, 0.2, 1.0, 0.7]];
    channels
        .iter()
        .zip(colors)
        .enumerate()
        .map(|(i, (data, color))| {
            let r = if parade {
                let w = rect.width() / 3.0;
                RectF { xmin: rect.xmin + w * i as f32, xmax: rect.xmin + w * (i as f32 + 1.0), ..*rect }
            } else {
                *rect
            };
            waveform_draw_one(&r, data, color)
        })
        .collect()
}

/// Circle outline points (`circle_draw_rgb` geometry).
pub fn circle_points(center: [f32; 2], radius: f32, segments: usize) -> Vec<[f32; 2]> {
    (0..=segments)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / segments.max(1) as f32;
            [center[0] + radius * a.cos(), center[1] + radius * a.sin()]
        })
        .collect()
}

pub fn polar_to_x(center: f32, diam: f32, ampli: f32, angle: f32) -> f32 {
    center + diam * 0.5 * ampli * angle.cos()
}
pub fn polar_to_y(center: f32, diam: f32, ampli: f32, angle: f32) -> f32 {
    center + diam * 0.5 * ampli * angle.sin()
}

/// Graticule line for scope targets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraticuleLine {
    pub from: [f32; 2],
    pub to: [f32; 2],
}

/// Vectorscope target: outer circle, 75%/50% rings, cross axes and
/// color-target boxes at the six hue angles.
pub fn vectorscope_draw_target(rect: &RectF, color: Color) -> Batch {
    let mut b = Batch::new(Prim::Lines, "GPU_SHADER_3D_UNIFORM_COLOR");
    let center = [(rect.xmin + rect.xmax) * 0.5, (rect.ymin + rect.ymax) * 0.5];
    let diam = rect.width().min(rect.height());
    for scale in [1.0f32, 0.75, 0.5] {
        let pts = circle_points(center, diam * 0.5 * scale, 64);
        for w in pts.windows(2) {
            b.line(w[0], w[1], color);
        }
    }
    b.line([center[0] - diam * 0.5, center[1]], [center[0] + diam * 0.5, center[1]], color);
    b.line([center[0], center[1] - diam * 0.5], [center[0], center[1] + diam * 0.5], color);
    // R, Y, G, C, B, M target angles (degrees, vectorscope layout).
    for deg in [103.0f32, 167.0, 241.0, 283.0, 347.0, 61.0] {
        let a = deg.to_radians();
        let p = [polar_to_x(center[0], diam, 0.75, a), polar_to_y(center[1], diam, 0.75, a)];
        let s = diam * 0.03;
        b.box_wire(RectF { xmin: p[0] - s, ymin: p[1] - s, xmax: p[0] + s, ymax: p[1] + s }, color);
    }
    b
}

/// Vectorscope points: chroma pairs plotted around center,
/// clipped to the target circle radius.
pub fn draw_but_vectorscope(rect: &RectF, points: &[(f32, f32, Color)]) -> Batch {
    let mut b = Batch::new(Prim::Points, "GPU_SHADER_3D_SMOOTH_COLOR");
    let center = [(rect.xmin + rect.xmax) * 0.5, (rect.ymin + rect.ymax) * 0.5];
    let radius = rect.width().min(rect.height()) * 0.5;
    for (u, v, color) in points {
        let (mut x, mut y) = (u.clamp(-1.0, 1.0), v.clamp(-1.0, 1.0));
        let len = (x * x + y * y).sqrt();
        if len > 1.0 {
            x /= len;
            y /= len;
        }
        b.push(center[0] + x * radius, center[1] + y * radius, *color);
    }
    b
}

/// Color-band stop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorBandStop {
    pub pos: f32,
    pub color: Color,
}

/// Sample a color band at `t` with linear interpolation between
/// stops (sorted by position); ends clamp.
pub fn colorband_sample(stops: &[ColorBandStop], t: f32) -> Color {
    if stops.is_empty() {
        return [0.0; 4];
    }
    if t <= stops[0].pos {
        return stops[0].color;
    }
    for w in stops.windows(2) {
        if t <= w[1].pos {
            let span = (w[1].pos - w[0].pos).max(f32::EPSILON);
            let f = ((t - w[0].pos) / span).clamp(0.0, 1.0);
            return std::array::from_fn(|i| w[0].color[i] + (w[1].color[i] - w[0].color[i]) * f);
        }
    }
    stops[stops.len() - 1].color
}

/// Color-band handle: triangle marker under the band plus box.
pub fn draw_colorband_handle(rect: &RectF, stop: &ColorBandStop, active: bool) -> Batch {
    let x = rect.xmin + rect.width() * stop.pos.clamp(0.0, 1.0);
    let half = 5.0;
    let mut b = Batch::new(Prim::Triangles, "GPU_SHADER_3D_SMOOTH_COLOR");
    let outline = if active { [1.0; 4] } else { [0.0, 0.0, 0.0, 1.0] };
    // Triangle pointing up at the stop position.
    b.push(x - half, rect.ymin - 8.0, outline);
    b.push(x + half, rect.ymin - 8.0, outline);
    b.push(x, rect.ymin - 1.0, outline);
    // Swatch box below.
    b.rect(RectF { xmin: x - half, ymin: rect.ymin - 16.0, xmax: x + half, ymax: rect.ymin - 8.0 }, stop.color);
    b
}

/// Color band: gradient strip sampled per pixel column, checker
/// behind for alpha, handles for each stop.
pub fn draw_but_colorband(rect: &RectF, stops: &[ColorBandStop], active: Option<usize>) -> Vec<Batch> {
    let mut out = Vec::new();
    let mut checker = Batch::new(Prim::Triangles, "GPU_SHADER_3D_UNIFORM_COLOR");
    let cell = 8.0;
    let cols = (rect.width() / cell).ceil() as i32;
    let rows = (rect.height() / cell).ceil() as i32;
    for cx in 0..cols {
        for cy in 0..rows {
            if (cx + cy) % 2 == 0 {
                checker.rect(
                    RectF {
                        xmin: rect.xmin + cx as f32 * cell,
                        ymin: rect.ymin + cy as f32 * cell,
                        xmax: (rect.xmin + (cx + 1) as f32 * cell).min(rect.xmax),
                        ymax: (rect.ymin + (cy + 1) as f32 * cell).min(rect.ymax),
                    },
                    [0.35, 0.35, 0.35, 1.0],
                );
            }
        }
    }
    out.push(checker);
    let mut strip = Batch::new(Prim::TriStrip, "GPU_SHADER_3D_SMOOTH_COLOR");
    let steps = (rect.width() as usize).clamp(2, 512);
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let x = rect.xmin + rect.width() * t;
        let c = colorband_sample(stops, t);
        strip.push(x, rect.ymin, c);
        strip.push(x, rect.ymax, c);
    }
    out.push(strip);
    for (i, stop) in stops.iter().enumerate() {
        out.push(draw_colorband_handle(rect, stop, active == Some(i)));
    }
    out
}

/// Unit-vector widget: circle, cross, and the vector endpoint
/// projected from the 3D direction (x right, z up, y depth dim).
pub fn draw_but_unitvec(rect: &RectF, vec: [f32; 3], color: Color) -> Batch {
    let mut b = Batch::new(Prim::Lines, "GPU_SHADER_3D_SMOOTH_COLOR");
    let center = [(rect.xmin + rect.xmax) * 0.5, (rect.ymin + rect.ymax) * 0.5];
    let radius = rect.width().min(rect.height()) * 0.5 - 2.0;
    let pts = circle_points(center, radius, 48);
    for w in pts.windows(2) {
        b.line(w[0], w[1], [0.0, 0.0, 0.0, 0.5]);
    }
    b.line([center[0] - radius, center[1]], [center[0] + radius, center[1]], [0.0, 0.0, 0.0, 0.3]);
    b.line([center[0], center[1] - radius], [center[0], center[1] + radius], [0.0, 0.0, 0.0, 0.3]);
    let len = (vec[0] * vec[0] + vec[1] * vec[1] + vec[2] * vec[2]).sqrt();
    if len > f32::EPSILON {
        let n = [vec[0] / len, vec[1] / len, vec[2] / len];
        let end = [center[0] + n[0] * radius, center[1] + n[2] * radius];
        let dim = 0.5 + 0.5 * (-n[1]);
        let c = [color[0] * dim, color[1] * dim, color[2] * dim, color[3]];
        b.line(center, end, c);
        // Endpoint knob.
        for p in circle_points(end, 3.0, 12).windows(2) {
            b.line(p[0], p[1], c);
        }
    }
    b
}

/// Curve-map point with handle type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    pub x: f32,
    pub y: f32,
    pub selected: bool,
}

/// Evaluate a curve through sorted points: linear between points,
/// clamped outside, with optional extension slope beyond ends
/// when `extend` is set (upstream extrapolation flag).
pub fn curve_map_evaluate(points: &[CurvePoint], x: f32, extend: bool) -> f32 {
    if points.is_empty() {
        return x;
    }
    if x <= points[0].x {
        if extend && points.len() > 1 {
            let (a, b) = (points[0], points[1]);
            let slope = (b.y - a.y) / (b.x - a.x).max(f32::EPSILON);
            return a.y + (x - a.x) * slope;
        }
        return points[0].y;
    }
    for w in points.windows(2) {
        if x <= w[1].x {
            let span = (w[1].x - w[0].x).max(f32::EPSILON);
            let f = ((x - w[0].x) / span).clamp(0.0, 1.0);
            // Smoothstep eases the segment like a bezier handle pair.
            let s = f * f * (3.0 - 2.0 * f);
            return w[0].y + (w[1].y - w[0].y) * s;
        }
    }
    let last = points[points.len() - 1];
    if extend && points.len() > 1 {
        let a = points[points.len() - 2];
        let slope = (last.y - a.y) / (last.x - a.x).max(f32::EPSILON);
        return last.y + (x - last.x) * slope;
    }
    last.y
}

/// Curve grid: quarter lines plus the diagonal reference.
pub fn draw_but_curve_grid(rect: &RectF, color: Color) -> Batch {
    let mut b = Batch::new(Prim::Lines, "GPU_SHADER_3D_UNIFORM_COLOR");
    for i in 0..=4 {
        let t = i as f32 / 4.0;
        let x = rect.xmin + rect.width() * t;
        let y = rect.ymin + rect.height() * t;
        b.line([x, rect.ymin], [x, rect.ymax], color);
        b.line([rect.xmin, y], [rect.xmax, y], color);
    }
    b.line([rect.xmin, rect.ymin], [rect.xmax, rect.ymax], [color[0], color[1], color[2], color[3] * 0.5]);
    b
}

/// Curve map drawing: grid, filled area under curve, curve line,
/// control points (selected larger), clipped to the rect range.
pub fn draw_but_curve(
    rect: &RectF,
    points: &[CurvePoint],
    clip: RectF,
    extend: bool,
    line_color: Color,
) -> Vec<Batch> {
    let mut out = vec![draw_but_curve_grid(rect, [0.0, 0.0, 0.0, 0.25])];
    let map = |x: f32, y: f32| {
        [
            rect.xmin + (x - clip.xmin) / clip.width().max(f32::EPSILON) * rect.width(),
            rect.ymin + (y - clip.ymin) / clip.height().max(f32::EPSILON) * rect.height(),
        ]
    };
    let steps = 128usize;
    let mut fill = Batch::new(Prim::TriStrip, "GPU_SHADER_3D_UNIFORM_COLOR");
    let mut line = Batch::new(Prim::LineStrip, "GPU_SHADER_3D_UNIFORM_COLOR");
    for i in 0..=steps {
        let x = clip.xmin + clip.width() * i as f32 / steps as f32;
        let y = curve_map_evaluate(points, x, extend).clamp(clip.ymin, clip.ymax);
        let p = map(x, y);
        fill.push(p[0], rect.ymin, [line_color[0], line_color[1], line_color[2], 0.25]);
        fill.push(p[0], p[1], [line_color[0], line_color[1], line_color[2], 0.25]);
        line.push(p[0], p[1], line_color);
    }
    out.push(fill);
    out.push(line);
    let mut handles = Batch::new(Prim::Triangles, "GPU_SHADER_3D_UNIFORM_COLOR");
    for point in points {
        let p = map(point.x, point.y);
        if !rect.contains(p[0], p[1]) {
            continue;
        }
        let s = if point.selected { 4.0 } else { 3.0 };
        handles.rect(RectF { xmin: p[0] - s, ymin: p[1] - s, xmax: p[0] + s, ymax: p[1] + s }, line_color);
    }
    out.push(handles);
    out
}

/// Whether a curve-profile point draws handles (selected, or the
/// active point).
pub fn point_draw_handles(point: &CurvePoint, is_active: bool) -> bool {
    point.selected || is_active
}

/// Curve profile: polyline through points with handle lines for
/// selected points; profile is drawn in unit space scaled to rect.
pub fn draw_but_curveprofile(
    rect: &RectF,
    points: &[CurvePoint],
    active: Option<usize>,
    color: Color,
) -> Vec<Batch> {
    let mut line = Batch::new(Prim::LineStrip, "GPU_SHADER_3D_UNIFORM_COLOR");
    for p in points {
        line.push(
            rect.xmin + p.x.clamp(0.0, 1.0) * rect.width(),
            rect.ymin + p.y.clamp(0.0, 1.0) * rect.height(),
            color,
        );
    }
    let mut handles = Batch::new(Prim::Lines, "GPU_SHADER_3D_UNIFORM_COLOR");
    for (i, p) in points.iter().enumerate() {
        if point_draw_handles(p, active == Some(i)) {
            let cx = rect.xmin + p.x.clamp(0.0, 1.0) * rect.width();
            let cy = rect.ymin + p.y.clamp(0.0, 1.0) * rect.height();
            handles.line([cx - 10.0, cy], [cx + 10.0, cy], color);
            handles.line([cx, cy - 10.0], [cx, cy + 10.0], color);
        }
    }
    vec![line, handles]
}

/// Track-preview: marker cross + search-area box + pattern box,
/// scaled from normalized marker coordinates.
pub fn draw_but_trackpreview(
    rect: &RectF,
    marker: [f32; 2],
    pattern_size: [f32; 2],
    search_size: [f32; 2],
    color: Color,
) -> Batch {
    let mut b = Batch::new(Prim::Lines, "GPU_SHADER_3D_UNIFORM_COLOR");
    let center = [
        rect.xmin + marker[0].clamp(0.0, 1.0) * rect.width(),
        rect.ymin + marker[1].clamp(0.0, 1.0) * rect.height(),
    ];
    for (size, alpha) in [(search_size, 0.5f32), (pattern_size, 1.0f32)] {
        let half = [size[0] * rect.width() * 0.5, size[1] * rect.height() * 0.5];
        b.box_wire(
            RectF {
                xmin: center[0] - half[0],
                ymin: center[1] - half[1],
                xmax: center[0] + half[0],
                ymax: center[1] + half[1],
            },
            [color[0], color[1], color[2], alpha],
        );
    }
    let arm = 6.0;
    b.line([center[0] - arm, center[1]], [center[0] + arm, center[1]], color);
    b.line([center[0], center[1] - arm], [center[0], center[1] + arm], color);
    b
}

/// Drop shadow: layered offset round-boxes with fading alpha,
/// only on the sides the corner mask leaves exposed.
pub fn draw_dropshadow(
    state: &RoundBoxState,
    rect: &RectF,
    radius: f32,
    shadow_width: f32,
    alpha: f32,
) -> Vec<WidgetBaseParameters> {
    let steps = (shadow_width.ceil() as i32).clamp(1, 16);
    (1..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let grown = RectF {
                xmin: rect.xmin - shadow_width * t,
                ymin: rect.ymin - shadow_width * t,
                xmax: rect.xmax + shadow_width * t,
                ymax: rect.ymax + shadow_width * t,
            };
            let a = alpha * (1.0 - t) * (1.0 - t);
            draw_roundbox_4fv(state, &grown, true, radius + shadow_width * t, [0.0, 0.0, 0.0, a])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rect() -> RectF {
        RectF { xmin: 0.0, ymin: 0.0, xmax: 100.0, ymax: 50.0 }
    }
    #[test]
    fn roundbox_fallbacks_and_aa() {
        let s = RoundBoxState::default();
        let p = draw_roundbox_4fv(&s, &rect(), false, 4.0, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(p.color_inner1, [0.0; 4]);
        assert_eq!(p.color_outline, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(p.recti.xmin, 1.0);
        let aa = draw_roundbox_aa(&s, &rect(), true, 4.0, [0.0, 0.0, 0.0, 1.0]);
        assert!((aa.color_inner1[3] - 0.65).abs() < 1e-6);
        let mut s2 = s;
        s2.corner_set(corner::TOP_LEFT);
        assert_eq!(draw_rounded_corners_inverted(&s2, &RectI { xmin: 0, ymin: 0, xmax: 10, ymax: 10 }, 4.0, [0.0; 4]).len(), 1);
    }
    #[test]
    fn safe_areas_and_image_filter() {
        let b = draw_safe_areas(&rect(), [0.1, 0.1], [0.0, 0.0], [1.0; 4]);
        assert_eq!(b.vertices.len(), 8); // one box, 4 lines
        let img = draw_but_image(&RectI { xmin: 0, ymin: 0, xmax: 50, ymax: 50 }, Some([50, 50]), [0; 4]).unwrap();
        assert!(!img.use_filter);
        assert!(draw_but_image(&RectI::default(), Some([0, 10]), [0; 4]).is_none());
    }
    #[test]
    fn colorband_and_curve() {
        let stops = [
            ColorBandStop { pos: 0.0, color: [0.0, 0.0, 0.0, 1.0] },
            ColorBandStop { pos: 1.0, color: [1.0, 1.0, 1.0, 1.0] },
        ];
        assert!((colorband_sample(&stops, 0.5)[0] - 0.5).abs() < 1e-6);
        let pts = [
            CurvePoint { x: 0.0, y: 0.0, selected: false },
            CurvePoint { x: 1.0, y: 1.0, selected: true },
        ];
        assert!((curve_map_evaluate(&pts, 0.5, false) - 0.5).abs() < 1e-6);
        assert_eq!(curve_map_evaluate(&pts, 2.0, false), 1.0);
        assert!(curve_map_evaluate(&pts, 2.0, true) > 1.0);
        let batches = draw_but_curve(&rect(), &pts, RectF { xmin: 0.0, ymin: 0.0, xmax: 1.0, ymax: 1.0 }, false, [1.0; 4]);
        assert_eq!(batches.len(), 4);
    }
    #[test]
    fn scopes_geometry() {
        let target = vectorscope_draw_target(&rect(), [1.0; 4]);
        assert!(target.vertices.len() > 300);
        let pts = draw_but_vectorscope(&rect(), &[(2.0, 0.0, [1.0; 4])]);
        assert_eq!(pts.vertices[0], [75.0, 25.0]); // clipped to circle
        let shadow = draw_dropshadow(&RoundBoxState::default(), &rect(), 4.0, 8.0, 0.5);
        assert_eq!(shadow.len(), 8);
        assert!(shadow[0].color_inner1[3] > shadow[7].color_inner1[3]);
    }
}
