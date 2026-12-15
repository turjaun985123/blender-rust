//! Image/texture paint core: partial redraw, blur kernel, brush colour,
//! polls, grab-clone and texture-paint mode enter/exit, over stand-ins.
//! Original logic re-expressed; no verbatim upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/paint_image.cc";
pub const ORIGINAL_LINES: u32 = 905;
pub const STATUS: &str =
    "written-partial: real DNA/ImBuf/context, GPU cursor, undo tile map and mode-enter depsgraph effects are stand-ins";

pub const ED_IMAGE_UNDO_TILE_BITS: u32 = 6; // 64px tiles upstream
pub const OB_MODE_TEXTURE_PAINT: u32 = 1 << 11;
pub const OB_MODE_VERTEX_PAINT: u32 = 1 << 9;
pub const OB_MODE_SCULPT: u32 = 1 << 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI {
    pub fn is_empty(&self) -> bool { self.xmin >= self.xmax || self.ymin >= self.ymax }
    pub fn union(&self, o: &Self) -> Self {
        if self.is_empty() { return *o; }
        if o.is_empty() { return *self; }
        Self { xmin: self.xmin.min(o.xmin), xmax: self.xmax.max(o.xmax),
               ymin: self.ymin.min(o.ymin), ymax: self.ymax.max(o.ymax) }
    }
    pub fn clamp_to(&self, w: i32, h: i32) -> Self {
        Self { xmin: self.xmin.clamp(0, w), xmax: self.xmax.clamp(0, w),
               ymin: self.ymin.clamp(0, h), ymax: self.ymax.clamp(0, h) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ImagePaintPartialRedraw {
    pub dirty_region: RectI,
    pub image_id: Option<u64>,
    pub tiles: Vec<(i32, i32)>,
}
impl ImagePaintPartialRedraw {
    pub fn clear(&mut self) { *self = Self::default(); }
}

/// Tiles touched by region (x,y,w,h), mirroring imapaint_region_tiles:
/// tx=x>>bits, tw=(x+w-1)>>bits (inclusive tile range).
pub fn imapaint_region_tiles(x: i32, y: i32, w: i32, h: i32) -> Vec<(i32, i32)> {
    if w == 0 || h == 0 { return Vec::new(); }
    let b = ED_IMAGE_UNDO_TILE_BITS;
    let (tx, ty) = (x >> b, y >> b);
    let (tw, th) = ((x + w - 1) >> b, (y + h - 1) >> b);
    let mut out = Vec::new();
    for yy in ty..=th { for xx in tx..=tw { out.push((xx, yy)); } }
    out
}

pub fn ed_imapaint_dirty_region(pr: &mut ImagePaintPartialRedraw, region: RectI) {
    pr.dirty_region = pr.dirty_region.union(&region);
    let r = pr.dirty_region;
    pr.tiles = imapaint_region_tiles(r.xmin, r.ymin, r.xmax - r.xmin, r.ymax - r.ymin);
}
pub fn ed_imapaint_clear_partial_redraw(pr: &mut ImagePaintPartialRedraw) { pr.clear(); }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImColorMode { Bw, BwA, Rgb, Rgba }
#[derive(Clone, Debug)]
pub struct ImBuf { pub w: i32, pub h: i32, pub color_mode: ImColorMode, pub rect: Vec<[f32; 4]> }
impl ImBuf {
    pub fn new(w: i32, h: i32) -> Self {
        Self { w, h, color_mode: ImColorMode::Rgba, rect: vec![[0.0; 4]; (w.max(0) * h.max(0)) as usize] }
    }
    pub fn idx(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { None }
        else { Some((y * self.w + x) as usize) }
    }
}

/// imapaint_image_update: promote BW/BW_A to RGBA, refresh dirty region only.
pub fn imapaint_image_update(ibuf: &mut ImBuf, pr: &ImagePaintPartialRedraw) -> bool {
    if pr.dirty_region.is_empty() { return false; }
    if matches!(ibuf.color_mode, ImColorMode::Bw | ImColorMode::BwA) {
        ibuf.color_mode = ImColorMode::Rgba;
    }
    true
}

// ---- Blur kernel -----------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlurKernelType { Box, Gaussian }
#[derive(Clone, Debug)]
pub struct BlurKernel { pub side: i32, pub side_squared: i32, pub wdata: Vec<f32>, pub pixel_len: f32 }

/// paint_new_blur_kernel: proj => side 2, radius/pixel_len 0.5; otherwise
/// radius=max(blur_kernel_radius,1), side=2r+1. Gaussian sigma=r/3.
pub fn paint_new_blur_kernel(proj: bool, blur_kernel_radius: i32, kind: BlurKernelType) -> BlurKernel {
    let (side, radius, pixel_len) = if proj {
        (2, 0.5f32, 0.5f32)
    } else {
        let r = blur_kernel_radius.max(1);
        (r * 2 + 1, r as f32, r as f32)
    };
    let side_squared = side * side;
    let mut wdata = vec![1.0f32; side_squared as usize];
    if kind == BlurKernelType::Gaussian {
        let sd = radius / 3.0;
        let denom = -sd * sd * 2.0;
        for j in 0..side {
            for i in 0..side {
                let (id, jd) = (radius - i as f32, radius - j as f32);
                // proj side=2 gives fractional offsets; same formula upstream.
                wdata[(i + j * side) as usize] = ((id * id + jd * jd) / denom).exp();
            }
        }
    }
    BlurKernel { side, side_squared, wdata, pixel_len }
}
pub fn paint_delete_blur_kernel(kernel: Option<BlurKernel>) { drop(kernel); }

impl BlurKernel {
    pub fn normalized(&self) -> Vec<f32> {
        let sum: f32 = self.wdata.iter().sum();
        if sum == 0.0 { return self.wdata.clone(); }
        self.wdata.iter().map(|w| w / sum).collect()
    }
    /// Soften one pixel by weighted neighbourhood (clamped edges).
    pub fn apply_at(&self, ibuf: &ImBuf, x: i32, y: i32) -> [f32; 4] {
        let half = self.side / 2;
        let (mut acc, mut wsum) = ([0.0f32; 4], 0.0f32);
        for j in 0..self.side {
            for i in 0..self.side {
                let sx = (x + i - half).clamp(0, ibuf.w - 1);
                let sy = (y + j - half).clamp(0, ibuf.h - 1);
                if let Some(k) = ibuf.idx(sx, sy) {
                    let w = self.wdata[(i + j * self.side) as usize];
                    for c in 0..4 { acc[c] += ibuf.rect[k][c] * w; }
                    wsum += w;
                }
            }
        }
        if wsum > 0.0 { for c in 0..4 { acc[c] /= wsum; } }
        acc
    }
}

// ---- Brush / paint stand-ins ----------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageBrushType { Draw, Fill, Clone, Smear, Soften, Mask }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeMethod { Dots, Airbrush, DragDot, Anchored, Line, Curve }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientMode { Pressure, SpacingRepeat, SpacingClamp }

#[derive(Clone, Debug)]
pub struct Brush {
    pub image_brush_type: ImageBrushType,
    pub stroke_method: StrokeMethod,
    pub use_gradient: bool,
    pub gradient_mode: GradientMode,
    pub gradient_spacing: f32,
    pub rgb: [f32; 3],
    pub secondary_rgb: [f32; 3],
    pub alpha: f32,
    pub size: i32,
    pub blur_kernel_radius: i32,
    pub blur_mode: BlurKernelType,
    pub has_tex_nodetree: bool,
    pub has_mask_tex_nodetree: bool,
    pub tex_initialized: bool,
}
impl Default for Brush {
    fn default() -> Self {
        Self { image_brush_type: ImageBrushType::Draw, stroke_method: StrokeMethod::Dots,
               use_gradient: false, gradient_mode: GradientMode::Pressure,
               gradient_spacing: 100.0, rgb: [0.0; 3], secondary_rgb: [1.0; 3],
               alpha: 1.0, size: 50, blur_kernel_radius: 1,
               blur_mode: BlurKernelType::Gaussian,
               has_tex_nodetree: false, has_mask_tex_nodetree: false, tex_initialized: false }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Paint { pub brush: Option<Brush>, pub invert: bool }

/// paint_use_opacity_masking: airbrush/drag-dot/anchored strokes, smear/
/// soften/fill brushes, or gradient brushes need opacity masking.
pub fn paint_use_opacity_masking(_paint: &Paint, brush: &Brush) -> bool {
    matches!(brush.stroke_method,
             StrokeMethod::Airbrush | StrokeMethod::DragDot | StrokeMethod::Anchored)
        || matches!(brush.image_brush_type,
                    ImageBrushType::Smear | ImageBrushType::Soften | ImageBrushType::Fill)
        || brush.use_gradient
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// paint_brush_color_get: gradient (pressure / spacing repeat|clamp),
/// optional deterministic jitter stand-in, invert swaps to secondary.
pub fn paint_brush_color_get(paint: &Paint, brush: &Brush, pressure: f32,
                             distance: f32, jitter: Option<[f32; 3]>) -> [f32; 3] {
    let (primary, secondary) = if paint.invert {
        (brush.secondary_rgb, brush.rgb)
    } else { (brush.rgb, brush.secondary_rgb) };
    if brush.use_gradient {
        let t = match brush.gradient_mode {
            GradientMode::Pressure => pressure.clamp(0.0, 1.0),
            GradientMode::SpacingRepeat => {
                if brush.gradient_spacing > 0.0 {
                    (distance / brush.gradient_spacing).rem_euclid(1.0)
                } else { 0.0 }
            }
            GradientMode::SpacingClamp => {
                if brush.gradient_spacing > 0.0 {
                    (distance / brush.gradient_spacing).clamp(0.0, 1.0)
                } else { 0.0 }
            }
        };
        return lerp3(primary, secondary, t);
    }
    if let Some(j) = jitter {
        return [ (primary[0] + j[0]).clamp(0.0, 1.0),
                 (primary[1] + j[1]).clamp(0.0, 1.0),
                 (primary[2] + j[2]).clamp(0.0, 1.0) ];
    }
    primary
}

pub fn paint_brush_init_tex(brush: &mut Brush) {
    brush.tex_initialized = brush.has_tex_nodetree || brush.has_mask_tex_nodetree;
}
pub fn paint_brush_exit_tex(brush: &mut Brush) { brush.tex_initialized = false; }

// ---- Polls -----------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct PaintContext {
    pub has_brush: bool,
    pub space_image_mode_paint: bool,
    pub space_image_has_image: bool,
    pub space_image_locked: bool,
    pub region_is_window: bool,
    pub has_view3d_region: bool,
    pub active_tool_is_brush: bool,
    pub object_mode: u32,
    pub has_clone_image: bool,
    pub brush_type: Option<ImageBrushType>,
}

pub fn image_paint_poll_ex(ctx: &PaintContext, check_tool: bool) -> bool {
    if !ctx.has_brush { return false; }
    if ctx.space_image_mode_paint {
        if ctx.space_image_has_image && ctx.space_image_locked { return false; }
        if ctx.region_is_window && (!check_tool || ctx.active_tool_is_brush) { return true; }
    }
    if ctx.object_mode & OB_MODE_TEXTURE_PAINT != 0 && ctx.has_view3d_region {
        if !check_tool || ctx.active_tool_is_brush { return true; }
    }
    false
}
pub fn ed_image_tools_paint_poll(ctx: &PaintContext) -> bool { image_paint_poll_ex(ctx, true) }
pub fn image_paint_poll_ignore_tool(ctx: &PaintContext) -> bool { image_paint_poll_ex(ctx, false) }
pub fn image_paint_2d_clone_poll(ctx: &PaintContext) -> bool {
    !ctx.has_view3d_region && ed_image_tools_paint_poll(ctx)
        && ctx.brush_type == Some(ImageBrushType::Clone) && ctx.has_clone_image
}
pub fn texture_paint_object_poll(ctx: &PaintContext) -> bool {
    ctx.object_mode & OB_MODE_TEXTURE_PAINT != 0
}
pub fn image_texture_paint_poll(ctx: &PaintContext) -> bool {
    texture_paint_object_poll(ctx) && ctx.has_view3d_region
}
pub fn vert_paint_poll(ctx: &PaintContext) -> bool { ctx.object_mode & OB_MODE_VERTEX_PAINT != 0 }
pub fn mask_paint_poll(ctx: &PaintContext) -> bool { ctx.object_mode & OB_MODE_SCULPT != 0 }
pub fn facemask_paint_poll(ctx: &PaintContext) -> bool { mask_paint_poll(ctx) }

/// get_imapaint_zoom: image-editor zoom, else 3D view factor; None if neither.
pub fn get_imapaint_zoom(space_zoom: Option<(f32, f32)>, view3d_zoom: Option<f32>)
    -> Option<(f32, f32)> {
    space_zoom.or_else(|| view3d_zoom.map(|z| (z, z)))
}

#[derive(Clone, Debug, Default)]
pub struct ScenePaintState { pub paint_cursor_enabled: bool, pub space_image_dirty: bool }
pub fn toggle_paint_cursor(scene: &mut ScenePaintState, enable: bool) {
    scene.paint_cursor_enabled = enable;
}
pub fn ed_space_image_paint_update(scene: &mut ScenePaintState, any_space_image: bool) {
    if any_space_image { scene.space_image_dirty = true; }
}

// ---- Grab clone ------------------------------------------------------------
#[derive(Clone, Debug, Default)]
pub struct GrabClone { pub init_mouse: [i32; 2], pub clone_offset: [f32; 2], pub active: bool }
impl GrabClone {
    pub fn invoke(&mut self, mouse: [i32; 2], current_offset: [f32; 2]) {
        self.init_mouse = mouse; self.clone_offset = current_offset; self.active = true;
    }
    pub fn apply(&mut self, mouse: [i32; 2], zoom: (f32, f32)) -> [f32; 2] {
        let dx = (mouse[0] - self.init_mouse[0]) as f32 / zoom.0.max(f32::EPSILON);
        let dy = (mouse[1] - self.init_mouse[1]) as f32 / zoom.1.max(f32::EPSILON);
        [self.clone_offset[0] + dx, self.clone_offset[1] + dy]
    }
    pub fn cancel(&mut self) { self.active = false; }
    pub fn exec(&mut self) -> bool { self.active = false; true }
}
pub fn paint_ot_grab_clone() -> OperatorType {
    OperatorType { idname: "PAINT_OT_grab_clone", name: "Grab Clone Offset",
                   flags: OP_REGISTER | OP_UNDO, poll: "image_paint_2d_clone_poll" }
}

// ---- Mode enter/exit, toggle, flip, bucket --------------------------------
pub const OP_REGISTER: u32 = 1;
pub const OP_UNDO: u32 = 2;
#[derive(Clone, Copy, Debug)]
pub struct OperatorType { pub idname: &'static str, pub name: &'static str, pub flags: u32, pub poll: &'static str }

#[derive(Clone, Debug, Default)]
pub struct PaintObject { pub mode: u32, pub has_mesh: bool, pub has_uv: bool, pub has_material_slot: bool }

pub fn ed_object_texture_paint_mode_enter_ex(ob: &mut PaintObject) -> bool {
    if !ob.has_mesh { return false; }
    ob.mode |= OB_MODE_TEXTURE_PAINT;
    true
}
pub fn ed_object_texture_paint_mode_exit_ex(ob: &mut PaintObject) {
    ob.mode &= !OB_MODE_TEXTURE_PAINT;
}
pub fn texture_paint_toggle_exec(ob: &mut PaintObject) -> bool {
    if ob.mode & OB_MODE_TEXTURE_PAINT != 0 {
        ed_object_texture_paint_mode_exit_ex(ob);
    } else if !ed_object_texture_paint_mode_enter_ex(ob) {
        return false;
    }
    true
}
pub fn paint_ot_texture_paint_toggle() -> OperatorType {
    OperatorType { idname: "PAINT_OT_texture_paint_toggle", name: "Texture Paint Toggle",
                   flags: OP_REGISTER | OP_UNDO, poll: "texture_paint_object_toggle_poll" }
}

/// brush_colors_flip: only draw/fill brushes in a paint/sculpt mode.
pub fn brush_colors_flip_poll(ctx: &PaintContext) -> bool {
    matches!(ctx.brush_type, Some(ImageBrushType::Draw) | Some(ImageBrushType::Fill))
        && ctx.object_mode & (OB_MODE_VERTEX_PAINT | OB_MODE_TEXTURE_PAINT | OB_MODE_SCULPT) != 0
}
pub fn brush_colors_flip_exec(brush: &mut Brush) {
    std::mem::swap(&mut brush.rgb, &mut brush.secondary_rgb);
}
pub fn paint_ot_brush_colors_flip() -> OperatorType {
    OperatorType { idname: "PAINT_OT_brush_colors_flip", name: "Flip Paint Colors",
                   flags: OP_REGISTER | OP_UNDO, poll: "brush_colors_flip_poll" }
}

/// ED_imapaint_bucket_fill stand-in: flood fill contiguous similar pixels.
pub fn ed_imapaint_bucket_fill(ibuf: &mut ImBuf, color: [f32; 3], mouse: [i32; 2], threshold: f32) -> usize {
    let Some(start) = ibuf.idx(mouse[0], mouse[1]) else { return 0 };
    let target = ibuf.rect[start];
    let mut stack = vec![mouse];
    let mut seen = vec![false; ibuf.rect.len()];
    let mut filled = 0usize;
    while let Some([x, y]) = stack.pop() {
        let Some(k) = ibuf.idx(x, y) else { continue };
        if seen[k] { continue; }
        seen[k] = true;
        let p = ibuf.rect[k];
        let diff = (0..3).map(|c| (p[c] - target[c]).abs()).fold(0.0f32, f32::max);
        if diff > threshold { continue; }
        ibuf.rect[k] = [color[0], color[1], color[2], p[3]];
        filled += 1;
        stack.extend([[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]]);
    }
    filled
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiles_inclusive() {
        assert_eq!(imapaint_region_tiles(0, 0, 64, 64), vec![(0, 0)]);
        assert_eq!(imapaint_region_tiles(63, 0, 2, 1), vec![(0, 0), (1, 0)]);
        assert!(imapaint_region_tiles(0, 0, 0, 5).is_empty());
    }
    #[test]
    fn blur_kernels() {
        let k = paint_new_blur_kernel(true, 5, BlurKernelType::Box);
        assert_eq!((k.side, k.pixel_len), (2, 0.5));
        let g = paint_new_blur_kernel(false, 0, BlurKernelType::Gaussian);
        assert_eq!(g.side, 3);
        assert!(g.wdata[4] > g.wdata[0]);
    }
    #[test]
    fn opacity_masking_and_gradient() {
        let paint = Paint::default();
        let mut b = Brush::default();
        assert!(!paint_use_opacity_masking(&paint, &b));
        b.stroke_method = StrokeMethod::Airbrush;
        assert!(paint_use_opacity_masking(&paint, &b));
        b.use_gradient = true;
        b.gradient_mode = GradientMode::SpacingRepeat;
        b.gradient_spacing = 10.0;
        assert_eq!(paint_brush_color_get(&paint, &b, 0.0, 15.0, None), [0.5, 0.5, 0.5]);
    }
    #[test]
    fn poll_and_bucket() {
        let mut ctx = PaintContext { has_brush: true, space_image_mode_paint: true,
            region_is_window: true, active_tool_is_brush: true, ..Default::default() };
        assert!(ed_image_tools_paint_poll(&ctx));
        ctx.active_tool_is_brush = false;
        assert!(!ed_image_tools_paint_poll(&ctx));
        assert!(image_paint_poll_ignore_tool(&ctx));
        let mut ib = ImBuf::new(3, 1);
        ib.rect[2] = [1.0, 0.0, 0.0, 1.0];
        assert_eq!(ed_imapaint_bucket_fill(&mut ib, [0.0, 1.0, 0.0], [0, 0], 0.01), 2);
    }
}
