//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_text.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_text.cc";
pub const ORIGINAL_LINES: u32 = 1021;
pub const STATUS: &str = "written-partial: BLF font loading/rasterization modelled as glyph-advance records supplied by caller; threading modelled sequentially";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}


use std::sync::Mutex;

pub const SEQ_TEXT_NONE: u8 = 0;
pub const SEQ_TEXT_SHADOW: u8 = 1 << 0;
pub const SEQ_TEXT_BOX: u8 = 1 << 1;
pub const SEQ_TEXT_BOLD: u8 = 1 << 2;
pub const SEQ_TEXT_ITALIC: u8 = 1 << 3;
pub const SEQ_TEXT_OUTLINE: u8 = 1 << 4;
pub const SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING: u8 = 1 << 5;
pub const SEQ_TEXT_ALIGN_X_LEFT: u8 = 0;
pub const SEQ_TEXT_ALIGN_X_CENTER: u8 = 1;
pub const SEQ_TEXT_ALIGN_X_RIGHT: u8 = 2;
pub const SEQ_TEXT_ANCHOR_X_LEFT: u8 = 0;
pub const SEQ_TEXT_ANCHOR_X_CENTER: u8 = 1;
pub const SEQ_TEXT_ANCHOR_X_RIGHT: u8 = 2;
pub const SEQ_TEXT_ANCHOR_Y_TOP: u8 = 0;
pub const SEQ_TEXT_ANCHOR_Y_CENTER: u8 = 1;
pub const SEQ_TEXT_ANCHOR_Y_BOTTOM: u8 = 2;
pub const STRIP_FONT_NOT_LOADED: i32 = -2;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const JFA_INVALID: u16 = 0xFFFF;

static TEXT_RUNTIME_MUTEX: Mutex<()> = Mutex::new(());
pub fn text_runtime_mutex_get() -> &'static Mutex<()> {
    &TEXT_RUNTIME_MUTEX
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextVars {
    pub text: String,
    pub text_font: Option<String>,
    pub text_blf_id: i32,
    pub text_size: f32,
    pub space_line: f32,
    pub abs_space_line: f32,
    pub color: [f32; 4],
    pub shadow_color: [f32; 4],
    pub box_color: [f32; 4],
    pub outline_color: [f32; 4],
    pub loc: [f32; 2],
    pub wrap_width: f32,
    pub box_margin: f32,
    pub box_roundness: f32,
    pub shadow_angle: f32,
    pub shadow_offset: f32,
    pub shadow_blur: f32,
    pub outline_width: f32,
    pub flag: u8,
    pub align: u8,
    pub cursor_offset: i32,
    pub anchor_x: u8,
    pub anchor_y: u8,
    pub runtime: Option<TextVarsRuntime>,
}
impl Default for TextVars {
    fn default() -> Self {
        Self {
            text: String::new(),
            text_font: None,
            text_blf_id: -1,
            text_size: 60.0,
            space_line: 1.0,
            abs_space_line: 60.0,
            color: [1.0, 1.0, 1.0, 1.0],
            shadow_color: [0.0, 0.0, 0.0, 0.7],
            box_color: [0.2, 0.2, 0.2, 0.7],
            outline_color: [0.0, 0.0, 0.0, 0.7],
            loc: [0.5, 0.5],
            wrap_width: 1.0,
            box_margin: 0.01,
            box_roundness: 0.0,
            shadow_angle: 65.0f32.to_radians(),
            shadow_offset: 0.04,
            shadow_blur: 0.0,
            outline_width: 0.05,
            flag: SEQ_TEXT_NONE,
            align: SEQ_TEXT_ALIGN_X_CENTER,
            cursor_offset: 0,
            anchor_x: SEQ_TEXT_ANCHOR_X_CENTER,
            anchor_y: SEQ_TEXT_ANCHOR_Y_CENTER,
            runtime: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CharInfo {
    pub index: i32,
    pub offset: usize,
    pub byte_length: usize,
    pub advance_x: i32,
    pub position: [f32; 2],
    pub do_wrap: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineInfo {
    pub characters: Vec<CharInfo>,
    pub width: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextVarsRuntime {
    pub font: i32,
    pub font_size: i32,
    pub line_height: i32,
    pub font_descender: i32,
    pub character_count: i32,
    pub image_size: [i32; 2],
    pub lines: Vec<LineInfo>,
    pub text_boundbox: [i32; 4], // xmin, xmax, ymin, ymax
}

pub fn effects_can_render_text(data: &TextVars) -> bool {
    if data.text_size < 1.0 {
        return false;
    }
    let shadow_visible = data.shadow_color[3] != 0.0 && data.flag & SEQ_TEXT_SHADOW != 0;
    let outline_visible = data.outline_color[3] != 0.0
        && data.outline_width > 0.0
        && data.flag & SEQ_TEXT_OUTLINE != 0;
    !(data.color[3] == 0.0 && !shadow_visible && !outline_visible)
}

#[derive(Clone, Debug, Default)]
pub struct TextStrip {
    pub strip_type: u32,
    pub effectdata: Option<TextVars>,
}
pub fn init_text_effect(strip: &mut TextStrip) {
    let mut data = TextVars::default();
    data.text = "Text".to_owned();
    data.cursor_offset = data.text.len() as i32;
    strip.effectdata = Some(data);
}

pub fn text_font_unload(data: &mut TextVars, do_id_user: bool) {
    if do_id_user {
        data.text_font = None;
    }
    if data.text_blf_id >= 0 {
        data.text_blf_id = -1;
    }
}

pub fn effect_text_font_set(strip: &mut TextStrip, font: Option<String>) {
    if strip.strip_type != STRIP_TYPE_TEXT {
        return;
    }
    if let Some(data) = &mut strip.effectdata {
        text_font_unload(data, true);
        data.text_blf_id = STRIP_FONT_NOT_LOADED;
        data.text_font = font;
    }
}

/// Load the font through `load` (packed-file or filepath upstream);
/// returns the BLF id, or -1 when there is no font / load fails.
pub fn text_font_load(
    data: &mut TextVars,
    load: &dyn Fn(&str) -> Option<i32>,
) {
    let Some(font) = &data.text_font else { return };
    data.text_blf_id = load(font).unwrap_or(-1);
}

pub fn free_text_effect(strip: &mut TextStrip, do_id_user: bool) {
    if let Some(data) = &mut strip.effectdata {
        text_font_unload(data, do_id_user);
    }
    strip.effectdata = None;
}

pub fn copy_text_effect(
    dst: &mut TextStrip, src: &TextStrip,
    load: &dyn Fn(&str) -> Option<i32>,
) {
    let mut data = src.effectdata.clone().unwrap_or_default();
    data.runtime = None;
    data.text_blf_id = -1;
    text_font_load(&mut data, load);
    dst.effectdata = Some(data);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { NoInput, UseInput1 }
pub fn early_out_text(data: &TextVars) -> EarlyOut {
    if !effects_can_render_text(data) {
        EarlyOut::UseInput1
    } else {
        EarlyOut::NoInput
    }
}

pub fn make_gaussian_blur_kernel(rad: f32, size: i32) -> Vec<f32> {
    let fac = if rad > 0.0 { 1.0 / rad } else { 0.0 };
    let mut kernel: Vec<f32> = (-size..=size)
        .map(|i| { let t = i as f32 * fac; (-2.0 * t * t).exp() })
        .collect();
    let sum: f32 = kernel.iter().sum();
    if sum > 0.0 {
        for v in &mut kernel { *v /= sum; }
    }
    kernel
}

/// Alpha-only horizontal blur restricted to the shadow rectangle.
pub fn text_gaussian_blur_x(
    gaussian: &[f32], half_size: i32, start_line: i32, height: i32,
    width: i32, rect: &[u8], dst: &mut [u8], shadow_rect: [i32; 4],
) {
    for y in start_line..start_line + height {
        for x in shadow_rect[0]..=shadow_rect[1] {
            let mut accum = 0.0f32;
            let mut accum_weight = 0.0f32;
            let xmin = (x - half_size).max(0);
            let xmax = (x + half_size).min(width - 1);
            for nx in xmin..=xmax {
                let weight = gaussian[(nx - x + half_size) as usize];
                accum += rect[(y * width + nx) as usize] as f32 * weight;
                accum_weight += weight;
            }
            dst[(y * width + x) as usize] = (accum / accum_weight + 0.5) as u8;
        }
    }
}
pub fn text_gaussian_blur_y(
    gaussian: &[f32], half_size: i32, start_line: i32, height: i32,
    width: i32, frame_height: i32, rect: &[u8], dst: &mut [u8],
    shadow_rect: [i32; 4],
) {
    for y in start_line..start_line + height {
        for x in shadow_rect[0]..=shadow_rect[1] {
            let mut accum = 0.0f32;
            let mut accum_weight = 0.0f32;
            let ymin = (y - half_size).max(0);
            let ymax = (y + half_size).min(frame_height - 1);
            for ny in ymin..=ymax {
                let weight = gaussian[(ny - y + half_size) as usize];
                accum += rect[(ny * width + x) as usize] as f32 * weight;
                accum_weight += weight;
            }
            dst[(y * width + x) as usize] = (accum / accum_weight + 0.5) as u8;
        }
    }
}

pub fn clamp_rect(width: i32, height: i32, rect: &mut [i32; 4]) {
    rect[0] = rect[0].clamp(0, width - 1);
    rect[1] = rect[1].clamp(0, width - 1);
    rect[2] = rect[2].clamp(0, height - 1);
    rect[3] = rect[3].clamp(0, height - 1);
}

pub fn initialize_shadow_alpha(
    width: i32, height: i32, offset: [i32; 2], shadow_rect: [i32; 4],
    input: &[u8], shadow_mask: &mut [u8],
) {
    for y in shadow_rect[2]..=shadow_rect[3] {
        let src_y = (y + offset[1]).clamp(0, height - 1);
        for x in shadow_rect[0]..=shadow_rect[1] {
            let src_x = (x - offset[0]).clamp(0, width - 1);
            let src_offset = (width * src_y + src_x) as usize;
            let dst_offset = (width * y + x) as usize;
            shadow_mask[dst_offset] = input[src_offset * 4 + 3];
        }
    }
}

fn load_premul_byte(ptr: &[u8]) -> [f32; 4] {
    let a = ptr[3] as f32 / 255.0;
    [ptr[0] as f32 / 255.0 * a, ptr[1] as f32 / 255.0 * a,
     ptr[2] as f32 / 255.0 * a, a]
}
fn store_premul_byte(pix: [f32; 4], dst: &mut [u8]) {
    let a = pix[3].clamp(0.0, 1.0);
    for c in 0..3 {
        let v = if a > 0.0 { pix[c] / a } else { 0.0 };
        dst[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    dst[3] = (a * 255.0 + 0.5) as u8;
}

pub fn composite_shadow(
    width: i32, shadow_rect: [i32; 4], shadow_color: [f32; 4],
    shadow_mask: &[u8], output: &mut [u8],
) {
    for y in shadow_rect[2]..=shadow_rect[3] {
        for x in shadow_rect[0]..=shadow_rect[1] {
            let offset = (y * width + x) as usize;
            let a = shadow_mask[offset];
            if a == 0 {
                continue;
            }
            let dst = &mut output[offset * 4..offset * 4 + 4];
            let col1 = load_premul_byte(dst);
            let scale = a as f32 / 255.0;
            let col2 = [shadow_color[0] * scale, shadow_color[1] * scale,
                        shadow_color[2] * scale, shadow_color[3] * scale];
            let fac = 1.0 - col1[3];
            let mut col = [0.0; 4];
            for c in 0..4 { col[c] = col1[c] + fac * col2[c]; }
            store_premul_byte(col, dst);
        }
    }
}

pub fn draw_text_shadow(
    width: i32, height: i32, data: &TextVars, line_height: i32,
    rect: [i32; 4], out: &mut ImBuf,
) {
    let blur_amount = line_height as f32 * 0.5 * data.shadow_blur;
    let do_blur = blur_amount >= 1.0;
    let mut shadow_mask = vec![0u8; (width * height).max(0) as usize];
    let offset = [
        (data.shadow_angle.cos() * line_height as f32 * data.shadow_offset) as i32,
        (data.shadow_angle.sin() * line_height as f32 * data.shadow_offset) as i32,
    ];
    let mut shadow_rect = [
        rect[0] + offset[0] - 1, rect[1] + offset[0] + 1,
        rect[2] - offset[1] - 1, rect[3] - offset[1] + 1,
    ];
    clamp_rect(width, height, &mut shadow_rect);
    let ImageData::Byte(byte_data) = &mut out.data else { return };
    initialize_shadow_alpha(width, height, offset, shadow_rect, byte_data, &mut shadow_mask);
    if do_blur {
        let half_size = (blur_amount + 0.5) as i32;
        let gaussian = make_gaussian_blur_kernel(blur_amount, half_size);
        shadow_rect[0] -= half_size + 1;
        shadow_rect[1] += half_size + 1;
        shadow_rect[2] -= half_size + 1;
        shadow_rect[3] += half_size + 1;
        clamp_rect(width, height, &mut shadow_rect);
        let mut blur_buffer = vec![0u8; shadow_mask.len()];
        let rows = shadow_rect[3] - shadow_rect[2] + 1;
        text_gaussian_blur_x(&gaussian, half_size, shadow_rect[2], rows,
                             width, &shadow_mask, &mut blur_buffer, shadow_rect);
        text_gaussian_blur_y(&gaussian, half_size, shadow_rect[2], rows,
                             width, height, &blur_buffer, &mut shadow_mask, shadow_rect);
    }
    let mut color = data.shadow_color;
    for c in 0..3 { color[c] *= color[3]; }
    composite_shadow(width, shadow_rect, color, &shadow_mask, byte_data);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JfaCoord {
    pub x: u16,
    pub y: u16,
}

/// One jump-flooding pass: each pixel adopts the closest seed coordinate
/// among its 3x3 neighbourhood at the given step size.
pub fn jump_flooding_pass(
    input: &[JfaCoord], output: &mut [JfaCoord], size: [i32; 2],
    x_range: (i32, i32), y_range: (i32, i32), step_size: i32,
) {
    for y in y_range.0..y_range.1 {
        for x in x_range.0..x_range.1 {
            let mut closest = JfaCoord { x: JFA_INVALID, y: JFA_INVALID };
            let mut min_dist_sq = f32::MAX;
            let mut dy = -step_size;
            while dy <= step_size {
                let yy = y + dy;
                if yy >= 0 && yy < size[1] {
                    let mut dx = -step_size;
                    while dx <= step_size {
                        let xx = x + dx;
                        if xx >= 0 && xx < size[0] {
                            let val = input[(yy * size[0] + xx) as usize];
                            if val.x != JFA_INVALID {
                                let dist_sq = (val.x as f32 - x as f32).powi(2)
                                    + (val.y as f32 - y as f32).powi(2);
                                if dist_sq < min_dist_sq {
                                    min_dist_sq = dist_sq;
                                    closest = val;
                                }
                            }
                        }
                        dx += step_size.max(1);
                    }
                }
                dy += step_size.max(1);
            }
            output[(y * size[0] + x) as usize] = closest;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontStyle {
    pub font_id: i32,
    pub size: i32,
    pub bold: bool,
    pub italic: bool,
    pub no_fallback: bool,
}
pub fn text_font_style(text: &TextVars, font: i32, font_size: i32, builtin_mono: i32)
    -> FontStyle
{
    FontStyle {
        font_id: font,
        size: font_size,
        bold: text.flag & SEQ_TEXT_BOLD != 0,
        italic: text.flag & SEQ_TEXT_ITALIC != 0,
        // Only the built-in font may fall back to other fonts.
        no_fallback: text.text_blf_id >= 0 || font != builtin_mono,
    }
}

/// Draw glyphs into a byte buffer through `draw_glyph`, which receives
/// (position, text slice, color) per character.
pub fn text_draw(
    text: &TextVars, color: [f32; 4],
    draw_glyph: &mut dyn FnMut([f32; 2], &str, [f32; 4]),
) {
    let Some(runtime) = &text.runtime else { return };
    for line in &runtime.lines {
        for character in &line.characters {
            let start = character.offset.min(text.text.len());
            let end = (start + character.byte_length).min(text.text.len());
            if text.text.is_char_boundary(start) && text.text.is_char_boundary(end) {
                draw_glyph(character.position, &text.text[start..end], color);
            }
        }
    }
}

fn power_of_2_max(value: i32) -> i32 {
    let mut result = 1;
    while result * 2 <= value {
        result *= 2;
    }
    result
}

/// Outline via jump flooding over a white-text alpha mask (`tmp_alpha`).
/// Returns the outline rectangle (or the text boundbox when disabled).
pub fn draw_text_outline(
    width: i32, height: i32, data: &TextVars, tmp_alpha: &[u8], out: &mut ImBuf,
) -> [i32; 4] {
    let runtime = data.runtime.clone().unwrap_or_default();
    let outline_width = (runtime.line_height as f32 * 0.5 * data.outline_width) as i32;
    if outline_width < 1 || data.outline_color[3] <= 0.0
        || data.flag & SEQ_TEXT_OUTLINE == 0
    {
        return runtime.text_boundbox;
    }
    let size = [width, height];
    let pixel_count = (width * height).max(0) as usize;
    let mut boundary = vec![JfaCoord { x: JFA_INVALID, y: JFA_INVALID }; pixel_count];
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            if tmp_alpha.get(index).copied().unwrap_or(0) >= 128 {
                boundary[index] = JfaCoord { x: x as u16, y: y as u16 };
            }
        }
    }
    let mut outline_rect = runtime.text_boundbox;
    outline_rect[0] -= outline_width + 1;
    outline_rect[1] += outline_width + 1;
    outline_rect[2] -= outline_width + 1;
    outline_rect[3] += outline_width + 1;
    clamp_rect(width, height, &mut outline_rect);
    let x_range = (outline_rect[0], outline_rect[1] + 1);
    let y_range = (outline_rect[2], outline_rect[3] + 1);
    let invalid = JfaCoord { x: JFA_INVALID, y: JFA_INVALID };
    let mut flooded = vec![invalid; pixel_count];
    jump_flooding_pass(&boundary, &mut flooded, size, x_range, y_range, 1);
    let mut intermediate = vec![invalid; pixel_count];
    let mut step_size = power_of_2_max(outline_width) / 2;
    while step_size != 0 {
        jump_flooding_pass(&flooded, &mut intermediate, size, x_range, y_range, step_size);
        std::mem::swap(&mut flooded, &mut intermediate);
        step_size /= 2;
    }
    let mut color = data.outline_color;
    for c in 0..3 { color[c] *= color[3]; }
    let text_color_alpha = data.color[3];
    let ImageData::Byte(byte_data) = &mut out.data else { return outline_rect };
    for y in y_range.0..y_range.1 {
        for x in x_range.0..x_range.1 {
            let index = (y * width + x) as usize;
            let closest = flooded[index];
            if closest.x == JFA_INVALID {
                continue;
            }
            let distance = ((x as f32 - closest.x as f32).powi(2)
                + (y as f32 - closest.y as f32).powi(2)).sqrt();
            let mut alpha = (outline_width as f32 - distance + 1.0).clamp(0.0, 1.0);
            let text_alpha = tmp_alpha.get(index).copied().unwrap_or(0) as f32 / 255.0;
            let mul_opaque = if text_alpha >= 1.0 { 0.0 } else { 1.0 };
            let mul_transparent = 1.0 - text_alpha;
            let mul = mul_transparent
                + (mul_opaque - mul_transparent) * text_color_alpha;
            alpha *= mul;
            let dst = &mut byte_data[index * 4..index * 4 + 4];
            let col2 = load_premul_byte(dst);
            let col1 = [color[0] * alpha, color[1] * alpha,
                        color[2] * alpha, color[3] * alpha];
            let mfac = 1.0 - col1[3];
            let mut col = [0.0; 4];
            for c in 0..4 { col[c] = col1[c] + mfac * col2[c]; }
            store_premul_byte(col, dst);
        }
    }
    outline_rect
}

/// Fill a (possibly rounded-corner) rectangle under existing pixels.
pub fn fill_rect_alpha_under(
    image: &mut ImBuf, col: [f32; 4],
    x1: i32, y1: i32, x2: i32, y2: i32, corner_radius: f32,
) {
    let (width, height) = (image.x, image.y);
    let (mut x1, mut x2) = (x1.clamp(0, width), x2.clamp(0, width));
    let (mut y1, mut y2) = (y1.clamp(0, height), y2.clamp(0, height));
    if x1 > x2 { std::mem::swap(&mut x1, &mut x2); }
    if y1 > y2 { std::mem::swap(&mut y1, &mut y2); }
    if x1 == x2 || y1 == y2 {
        return;
    }
    let corner_radius = corner_radius
        .clamp(0.0, ((x2 - x1).min(y2 - y1) / 2) as f32);
    let premul_base = [col[0] * col[3], col[1] * col[3], col[2] * col[3], col[3]];
    let ImageData::Byte(byte_data) = &mut image.data else { return };
    for y in y1..y2 {
        for x in x1..x2 {
            let index = ((y * width + x) * 4) as usize;
            let dst = &mut byte_data[index..index + 4];
            let pix = load_premul_byte(dst);
            let fac = 1.0 - pix[3];
            let mut premul_col = premul_base;
            let corner = if (x as f32) < x1 as f32 + corner_radius
                && (y as f32) < y1 as f32 + corner_radius {
                Some((x1 as f32 + corner_radius - 1.0, y1 as f32 + corner_radius - 1.0))
            } else if (x as f32) >= x2 as f32 - corner_radius
                && (y as f32) < y1 as f32 + corner_radius {
                Some((x2 as f32 - corner_radius, y1 as f32 + corner_radius - 1.0))
            } else if (x as f32) < x1 as f32 + corner_radius
                && (y as f32) >= y2 as f32 - corner_radius {
                Some((x1 as f32 + corner_radius - 1.0, y2 as f32 - corner_radius))
            } else if (x as f32) >= x2 as f32 - corner_radius
                && (y as f32) >= y2 as f32 - corner_radius {
                Some((x2 as f32 - corner_radius, y2 as f32 - corner_radius))
            } else {
                None
            };
            if let Some((origin_x, origin_y)) = corner {
                // Superellipse corner falloff.
                let curve_pow = 2.1f32;
                let r = ((x as f32 - origin_x).abs().powf(curve_pow)
                    + (y as f32 - origin_y).abs().powf(curve_pow))
                    .powf(1.0 / curve_pow);
                let alpha = (corner_radius - r).clamp(0.0, 1.0);
                for c in 0..4 { premul_col[c] *= alpha; }
            }
            let mut out = [0.0; 4];
            for c in 0..4 { out[c] = fac * premul_col[c] + pix[c]; }
            store_premul_byte(out, dst);
        }
    }
}

pub fn text_effect_line_size_get(render_scale: Option<f32>, text: &TextVars) -> i32 {
    match render_scale {
        None => text.text_size as i32,
        Some(scale) => (scale * text.text_size) as i32,
    }
}

pub fn text_effect_font_get(
    text: &mut TextVars,
    load: &dyn Fn(&str) -> Option<i32>,
    builtin_mono: i32,
) -> i32 {
    if text.text_blf_id == STRIP_FONT_NOT_LOADED {
        text.text_blf_id = -1;
        text_font_load(text, load);
    }
    if text.text_blf_id >= 0 {
        text.text_blf_id
    } else {
        builtin_mono
    }
}

/// Build character info from glyph advances supplied by the font layer:
/// (byte_offset, byte_length, advance_x) per glyph, plus a terminator.
pub fn build_character_info(
    glyphs: &[(usize, usize, i32)], text_len_bytes: usize,
) -> Vec<CharInfo> {
    let mut characters: Vec<CharInfo> = glyphs.iter().enumerate()
        .map(|(index, (offset, byte_length, advance_x))| CharInfo {
            index: index as i32,
            offset: *offset,
            byte_length: *byte_length,
            advance_x: *advance_x,
            position: [0.0, 0.0],
            do_wrap: false,
        })
        .collect();
    characters.push(CharInfo {
        index: characters.len() as i32,
        offset: text_len_bytes,
        byte_length: 0,
        advance_x: 0,
        position: [0.0, 0.0],
        do_wrap: false,
    });
    characters
}

pub fn wrap_width_get(data: &TextVars, image_size: [i32; 2]) -> i32 {
    if data.wrap_width == 0.0 {
        i32::MAX
    } else {
        (data.wrap_width * image_size[0] as f32) as i32
    }
}

fn line_spacing(data: &TextVars, runtime: &TextVarsRuntime) -> f32 {
    if data.flag & SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING != 0 {
        data.abs_space_line
    } else {
        runtime.line_height as f32 * data.space_line
    }
}

/// Word wrapping: break at spaces/newlines so lines fit the wrap width.
/// `glyph_width` measures the last visible glyph of a line.
pub fn apply_word_wrapping(
    data: &TextVars,
    runtime: &mut TextVarsRuntime,
    image_size: [i32; 2],
    characters: &mut [CharInfo],
    glyph_width: &dyn Fn(usize, usize) -> i32,
) {
    runtime.lines.clear();
    let wrap_width = wrap_width_get(data, image_size);
    let text_bytes = data.text.as_bytes();
    let mut cur_pixel_x = 0.0f32;
    let mut last_space: Option<usize> = None;
    for i in 0..characters.len() {
        let offset = characters[i].offset;
        if offset >= text_bytes.len() {
            break;
        }
        let chr = text_bytes[offset];
        if chr == b' ' {
            characters[i].position[0] = cur_pixel_x;
            last_space = Some(i);
        } else if chr == b'\n' {
            characters[i].do_wrap = true;
            cur_pixel_x = 0.0;
            last_space = None;
        } else if cur_pixel_x + characters[i].advance_x as f32 > wrap_width as f32 {
            if let Some(space) = last_space {
                characters[space].do_wrap = true;
                cur_pixel_x -= characters[space].position[0]
                    + characters[space].advance_x as f32;
                last_space = None;
            }
        }
        cur_pixel_x += characters[i].advance_x as f32;
    }
    let mut cur_pixel_pos = [0.0f32, 0.0];
    runtime.lines.push(LineInfo::default());
    for character in characters.iter() {
        let mut character = character.clone();
        character.position = cur_pixel_pos;
        cur_pixel_pos[0] += character.advance_x as f32;
        let line_end = character.offset >= text_bytes.len() || character.do_wrap;
        let do_wrap = character.do_wrap;
        let line = runtime.lines.last_mut().unwrap();
        line.characters.push(character);
        if line_end {
            let num_visible = line.characters.len() as i32 - 1;
            if num_visible <= 0 {
                line.width = 0;
            } else {
                let last_char = &line.characters[(num_visible - 1) as usize];
                let width = glyph_width(last_char.offset, last_char.byte_length);
                line.width = last_char.position[0] as i32 + width;
            }
        }
        if do_wrap {
            let spacing = line_spacing(data, runtime);
            runtime.lines.push(LineInfo::default());
            cur_pixel_pos[0] = 0.0;
            cur_pixel_pos[1] -= spacing;
        }
    }
}

pub fn text_box_width_get(lines: &[LineInfo]) -> i32 {
    lines.iter().map(|line| line.width).max().unwrap_or(0)
}

pub fn horizontal_alignment_offset_get(
    data: &TextVars, line_width: f32, max_width: i32,
) -> [f32; 2] {
    let line_offset = max_width as f32 - line_width;
    match data.align {
        SEQ_TEXT_ALIGN_X_RIGHT => [line_offset, 0.0],
        SEQ_TEXT_ALIGN_X_CENTER => [line_offset / 2.0, 0.0],
        _ => [0.0, 0.0],
    }
}

pub fn anchor_offset_get(data: &TextVars, width_max: i32, text_height: i32) -> [f32; 2] {
    let x = match data.anchor_x {
        SEQ_TEXT_ANCHOR_X_CENTER => -width_max as f32 / 2.0,
        SEQ_TEXT_ANCHOR_X_RIGHT => -width_max as f32,
        _ => 0.0,
    };
    let y = match data.anchor_y {
        SEQ_TEXT_ANCHOR_Y_CENTER => text_height as f32 / 2.0,
        SEQ_TEXT_ANCHOR_Y_BOTTOM => text_height as f32,
        _ => 0.0,
    };
    [x, y]
}

pub fn calc_boundbox(
    data: &TextVars, runtime: &mut TextVarsRuntime,
    image_size: [i32; 2], glyph_bounds_height: f32,
) {
    let spacing = line_spacing(data, runtime);
    let text_height = ((runtime.lines.len() as f32 - 1.0) * spacing) as i32
        + glyph_bounds_height.ceil() as i32;
    let mut width_max = text_box_width_get(&runtime.lines);
    if width_max == 0 {
        width_max = text_height * 2;
    }
    let image_center = [data.loc[0] * image_size[0] as f32,
                        data.loc[1] * image_size[1] as f32];
    let anchor = anchor_offset_get(data, width_max, text_height);
    runtime.text_boundbox = [
        (anchor[0] + image_center[0]) as i32,
        (anchor[0] + image_center[0]) as i32 + width_max,
        (anchor[1] + image_center[1]) as i32 - text_height,
        (anchor[1] + image_center[1]) as i32 - text_height + text_height,
    ];
}

pub fn apply_text_alignment(
    data: &TextVars, runtime: &mut TextVarsRuntime, image_size: [i32; 2],
) {
    let box_width = text_box_width_get(&runtime.lines);
    let spacing = line_spacing(data, runtime);
    let box_height = runtime.line_height
        + ((runtime.lines.len() as f32 - 1.0) * spacing) as i32;
    let image_center = [data.loc[0] * image_size[0] as f32,
                        data.loc[1] * image_size[1] as f32];
    let line_height_offset = [0.0,
        (-runtime.line_height - runtime.font_descender) as f32];
    let anchor_offset = anchor_offset_get(data, box_width, box_height);
    for line in &mut runtime.lines {
        let align_offset = horizontal_alignment_offset_get(
            data, line.width as f32, box_width);
        let offset = [
            (image_center[0] + line_height_offset[0] + align_offset[0]
                + anchor_offset[0]).round(),
            (image_center[1] + line_height_offset[1] + align_offset[1]
                + anchor_offset[1]).round(),
        ];
        for character in &mut line.characters {
            character.position[0] += offset[0];
            character.position[1] += offset[1];
        }
    }
}

/// Font metrics supplied by the font layer.
#[derive(Clone, Copy, Debug, Default)]
pub struct FontMetrics {
    pub line_height: i32,
    pub descender: i32,
    pub glyph_bounds_height: f32,
}

pub fn text_effect_update_runtime(
    render_scale: Option<f32>,
    text: &mut TextVars,
    image_size: [i32; 2],
    font: i32,
    metrics: FontMetrics,
    glyphs: &[(usize, usize, i32)],
    glyph_width: &dyn Fn(usize, usize) -> i32,
) {
    let mut runtime = text.runtime.take().unwrap_or_default();
    runtime.font = font;
    runtime.font_size = text_effect_line_size_get(render_scale, text);
    runtime.image_size = image_size;
    runtime.line_height = metrics.line_height;
    runtime.font_descender = metrics.descender;
    runtime.character_count = text.text.chars().count() as i32;
    let mut characters = build_character_info(glyphs, text.text.len());
    apply_word_wrapping(text, &mut runtime, image_size, &mut characters, glyph_width);
    apply_text_alignment(text, &mut runtime, image_size);
    calc_boundbox(text, &mut runtime, image_size, metrics.glyph_bounds_height);
    text.runtime = Some(runtime);
}

pub fn text_effect_adjust_relative(
    text: &mut TextVars, old_size: [i32; 2], new_size: [i32; 2],
    font: i32, metrics: FontMetrics, glyphs: &[(usize, usize, i32)],
    glyph_width: &dyn Fn(usize, usize) -> i32,
) {
    text.wrap_width *= old_size[0] as f32 / new_size[0] as f32;
    let _guard = text_runtime_mutex_get().lock().unwrap_or_else(|e| e.into_inner());
    text_effect_update_runtime(None, text, new_size, font, metrics, glyphs, glyph_width);
    if let Some(runtime) = &text.runtime {
        text.loc[0] -= runtime.text_boundbox[0] as f32 / new_size[0] as f32;
        text.loc[1] -= runtime.text_boundbox[2] as f32 / new_size[1] as f32;
    }
}

/// Render the text strip: outline, glyphs, shadow, box (in that order).
/// `rasterize` fills the byte image with glyphs in `color` and returns
/// the white-text alpha mask used for the outline.
pub fn do_text_effect(
    context: &RenderData,
    data: &mut TextVars,
    font: i32,
    metrics: FontMetrics,
    glyphs: &[(usize, usize, i32)],
    glyph_width: &dyn Fn(usize, usize) -> i32,
    rasterize: &dyn Fn(&TextVars, [f32; 4], &mut ImBuf) -> Vec<u8>,
) -> SeqResult {
    let mut out_image = ImBuf::new_byte(context.rectx, context.recty);
    out_image.colorspace = "sRGB".to_owned();
    let _guard = text_runtime_mutex_get().lock().unwrap_or_else(|e| e.into_inner());
    text_effect_update_runtime(
        Some(1.0), data, [out_image.x, out_image.y], font, metrics, glyphs, glyph_width);
    // White-text mask first (outline needs it), then real glyphs.
    let mut mask_image = ImBuf::new_byte(context.rectx, context.recty);
    let tmp_alpha = rasterize(data, [1.0, 1.0, 1.0, 1.0], &mut mask_image);
    let outline_rect = draw_text_outline(
        context.rectx, context.recty, data, &tmp_alpha, &mut out_image);
    rasterize(data, data.color, &mut out_image);
    if data.flag & SEQ_TEXT_SHADOW != 0 {
        let line_height = data.runtime.as_ref().map_or(0, |r| r.line_height);
        draw_text_shadow(context.rectx, context.recty, data, line_height,
                         outline_rect, &mut out_image);
    }
    if data.flag & SEQ_TEXT_BOX != 0 {
        if let Some(runtime) = &data.runtime {
            let margin = (data.box_margin * out_image.x as f32) as i32;
            let minx = runtime.text_boundbox[0] - margin;
            let maxx = runtime.text_boundbox[1] + margin;
            let miny = runtime.text_boundbox[2] - margin;
            let maxy = runtime.text_boundbox[3] + margin;
            let corner_radius = data.box_roundness * (maxy - miny) as f32 / 2.0;
            fill_rect_alpha_under(&mut out_image, data.box_color,
                                  minx, miny, maxx, maxy, corner_radius);
        }
    }
    SeqResult {
        is_opaque_before_transform: !out_image.can_contain_alpha(),
        image: Some(out_image),
        translation: [0.0, 0.0],
    }
}

pub fn text_effect_get_handle() -> &'static str { "text" }

#[cfg(test)]
mod tests {
    use super::*;
    fn glyphs_for(text: &str, advance: i32) -> Vec<(usize, usize, i32)> {
        text.char_indices()
            .map(|(offset, ch)| (offset, ch.len_utf8(), advance))
            .collect()
    }
    #[test]
    fn can_render_checks() {
        let mut data = TextVars::default();
        assert!(effects_can_render_text(&data));
        data.color[3] = 0.0;
        assert!(!effects_can_render_text(&data));
        data.flag |= SEQ_TEXT_SHADOW;
        assert!(effects_can_render_text(&data));
        data.text_size = 0.5;
        assert!(!effects_can_render_text(&data));
    }
    #[test]
    fn wrapping_breaks_at_spaces() {
        let mut data = TextVars::default();
        data.text = "aa bb cc".into();
        data.wrap_width = 0.05; // 50px of 1000
        let mut runtime = TextVarsRuntime { line_height: 10, ..Default::default() };
        let mut characters = build_character_info(&glyphs_for(&data.text, 10), data.text.len());
        apply_word_wrapping(&data, &mut runtime, [1000, 100], &mut characters,
                            &|_, _| 10);
        assert!(runtime.lines.len() >= 2);
    }
    #[test]
    fn anchor_offsets() {
        let mut data = TextVars::default();
        assert_eq!(anchor_offset_get(&data, 100, 40), [-50.0, 20.0]);
        data.anchor_x = SEQ_TEXT_ANCHOR_X_LEFT;
        data.anchor_y = SEQ_TEXT_ANCHOR_Y_TOP;
        assert_eq!(anchor_offset_get(&data, 100, 40), [0.0, 0.0]);
    }
    #[test]
    fn box_fill_under_text() {
        let mut image = ImBuf::new_byte(4, 4);
        fill_rect_alpha_under(&mut image, [1.0, 0.0, 0.0, 1.0], 0, 0, 4, 4, 0.0);
        match &image.data {
            ImageData::Byte(px) => assert_eq!(&px[..4], &[255, 0, 0, 255]),
            _ => panic!("byte expected"),
        }
    }
    #[test]
    fn jfa_finds_seed() {
        let mut boundary = vec![JfaCoord { x: JFA_INVALID, y: JFA_INVALID }; 9];
        boundary[4] = JfaCoord { x: 1, y: 1 };
        let mut out = vec![JfaCoord { x: JFA_INVALID, y: JFA_INVALID }; 9];
        jump_flooding_pass(&boundary, &mut out, [3, 3], (0, 3), (0, 3), 1);
        assert_eq!(out[0], JfaCoord { x: 1, y: 1 });
    }
}
