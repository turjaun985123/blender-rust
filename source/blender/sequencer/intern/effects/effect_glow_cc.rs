// Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_glow.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_glow.cc";
pub const ORIGINAL_LINES: u32 = 240;
pub const STATUS: &str = "written-partial: sRGB byte<->float conversion modelled as plain 1/255 scaling; row-parallel execution modelled sequentially";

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowVars {
    pub f_mini: f32,
    pub f_clamp: f32,
    pub f_boost: f32,
    pub d_dist: f32,
    pub d_quality: i32,
    pub b_no_comp: i32,
}
impl Default for GlowVars {
    fn default() -> Self {
        Self { f_mini: 0.25, f_clamp: 1.0, f_boost: 0.5,
               d_dist: 3.0, d_quality: 3, b_no_comp: 0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct GlowStrip {
    pub effectdata: Option<GlowVars>,
}
pub fn init_glow_effect(strip: &mut GlowStrip) {
    strip.effectdata = Some(GlowVars::default());
}
pub fn free_glow_effect(strip: &mut GlowStrip) {
    strip.effectdata = None;
}
pub fn copy_glow_effect(dst: &mut GlowStrip, src: &GlowStrip) {
    dst.effectdata = src.effectdata;
}

/// Separable Gaussian blur of the highlight map in place; when `src` is
/// given the blurred result is added back onto it, clamped to 1.
pub fn glow_blur_bitmap(
    src: Option<&[[f32; 4]]>, map: &mut [[f32; 4]],
    width: i32, height: i32, blur: f32, quality: i32,
) {
    if blur <= 0.0 { return; }
    let half_width = ((quality + 1) as f32 * blur) as i32;
    if half_width == 0 { return; }
    let (w, h) = (width as usize, height as usize);
    // Symmetric filter of length 2*half_width, as upstream builds it.
    let mut filter = vec![0.0f32; (half_width * 2) as usize];
    let k = -1.0 / (2.0 * std::f32::consts::PI * blur * blur);
    let mut weight = 0.0f32;
    for ix in 0..half_width {
        weight = (k * (ix * ix) as f32).exp();
        filter[(half_width - ix) as usize] = weight;
        filter[(half_width + ix) as usize] = weight;
    }
    filter[0] = weight;
    let fval: f32 = filter.iter().sum();
    for f in &mut filter { *f /= fval; }

    let mut temp = vec![[0.0f32; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut cur = [0.0f32; 4];
            let xmin = (x as i32 - half_width).max(0);
            let xmax = (x as i32 + half_width).min(width);
            for nx in xmin..xmax {
                let index = (nx - x as i32 + half_width) as usize;
                let px = map[nx as usize + y * w];
                for c in 0..4 { cur[c] += px[c] * filter[index]; }
            }
            temp[x + y * w] = cur;
        }
    }
    for x in 0..w {
        for y in 0..h {
            let mut cur = [0.0f32; 4];
            let ymin = (y as i32 - half_width).max(0);
            let ymax = (y as i32 + half_width).min(height);
            for ny in ymin..ymax {
                let index = (ny - y as i32 + half_width) as usize;
                let px = temp[x + ny as usize * w];
                for c in 0..4 { cur[c] += px[c] * filter[index]; }
            }
            if let Some(src) = src {
                let base = src[x + y * w];
                for c in 0..4 { cur[c] = (base[c] + cur[c]).min(1.0); }
            }
            map[x + y * w] = cur;
        }
    }
}

/// Keep only pixels whose summed RGB exceeds the threshold, boosted.
pub fn blur_isolate_highlights(
    input: &[[f32; 4]], out: &mut [[f32; 4]],
    _width: i32, _height: i32, threshold: f32, boost: f32, clamp: f32,
) {
    for (px, o) in input.iter().zip(out.iter_mut()) {
        let intensity = px[0] + px[1] + px[2] - threshold;
        if intensity > 0.0 {
            for c in 0..4 {
                o[c] = (px[c] * boost * intensity).min(clamp);
            }
        } else {
            *o = [0.0; 4];
        }
    }
}

fn to_pixels_float(rect: &[f32]) -> Vec<[f32; 4]> {
    rect.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()
}

pub fn do_glow_effect_float(
    strip: &GlowStrip, render_size: i32, fac: f32,
    x: i32, y: i32, rect1: &[f32], out: &mut [f32],
) {
    let glow = strip.effectdata.unwrap_or_default();
    let inbuf = to_pixels_float(rect1);
    let mut outbuf = vec![[0.0f32; 4]; inbuf.len()];
    blur_isolate_highlights(&inbuf, &mut outbuf, x, y,
                            glow.f_mini * 3.0, glow.f_boost * fac, glow.f_clamp);
    let src = if glow.b_no_comp != 0 { None } else { Some(inbuf.as_slice()) };
    glow_blur_bitmap(src, &mut outbuf, x, y,
                     glow.d_dist * (render_size as f32 / 100.0), glow.d_quality);
    for (px, o) in outbuf.iter().zip(out.chunks_exact_mut(4)) {
        o.copy_from_slice(px);
    }
}

pub fn do_glow_effect_byte(
    strip: &GlowStrip, render_size: i32, fac: f32,
    x: i32, y: i32, rect1: &[u8], out: &mut [u8],
) {
    let glow = strip.effectdata.unwrap_or_default();
    let inbuf: Vec<[f32; 4]> = rect1.chunks_exact(4)
        .map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0,
                  p[2] as f32 / 255.0, p[3] as f32 / 255.0])
        .collect();
    let mut outbuf = vec![[0.0f32; 4]; inbuf.len()];
    blur_isolate_highlights(&inbuf, &mut outbuf, x, y,
                            glow.f_mini * 3.0, glow.f_boost * fac, glow.f_clamp);
    let src = if glow.b_no_comp != 0 { None } else { Some(inbuf.as_slice()) };
    glow_blur_bitmap(src, &mut outbuf, x, y,
                     glow.d_dist * (render_size as f32 / 100.0), glow.d_quality);
    for (px, o) in outbuf.iter().zip(out.chunks_exact_mut(4)) {
        for c in 0..4 {
            o[c] = (px[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

pub fn do_glow_effect(
    context: &RenderData, strip: &GlowStrip, scene_xsch: i32,
    fac: f32, ibuf1: &SeqResult,
) -> SeqResult {
    let Some(input) = &ibuf1.image else { return SeqResult::default() };
    let mut out_image = if input.is_float() {
        ImBuf::new_float(context.rectx, context.recty)
    } else {
        ImBuf::new_byte(context.rectx, context.recty)
    };
    let render_size = if scene_xsch != 0 { 100 * context.rectx / scene_xsch } else { 100 };
    match (&input.data, &mut out_image.data) {
        (ImageData::Float(src), ImageData::Float(dst)) => {
            do_glow_effect_float(strip, render_size, fac, context.rectx, context.recty, src, dst);
        }
        (ImageData::Byte(src), ImageData::Byte(dst)) => {
            do_glow_effect_byte(strip, render_size, fac, context.rectx, context.recty, src, dst);
        }
        _ => {}
    }
    let is_opaque_before_transform = !out_image.can_contain_alpha();
    SeqResult { image: Some(out_image),
                is_opaque_before_transform,
                translation: [0.0, 0.0] }
}

pub fn glow_effect_get_handle() -> &'static str { "glow" }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn highlights_isolated_by_threshold() {
        let input = [[1.0, 1.0, 1.0, 1.0], [0.1, 0.1, 0.1, 1.0]];
        let mut out = [[0.0; 4]; 2];
        blur_isolate_highlights(&input, &mut out, 2, 1, 0.75, 0.5, 1.0);
        assert!(out[0][0] > 0.0);
        assert_eq!(out[1], [0.0; 4]);
    }
    #[test]
    fn no_comp_shows_only_glow() {
        let mut strip = GlowStrip::default();
        init_glow_effect(&mut strip);
        strip.effectdata.as_mut().unwrap().b_no_comp = 1;
        strip.effectdata.as_mut().unwrap().d_dist = 0.0;
        let mut out = [0.0f32; 4];
        do_glow_effect_float(&strip, 100, 1.0, 1, 1, &[0.1, 0.1, 0.1, 1.0], &mut out);
        assert_eq!(out, [0.0; 4]);
    }
}
