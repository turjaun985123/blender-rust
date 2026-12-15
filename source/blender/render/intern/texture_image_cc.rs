//! Conversion of `source/blender/render/intern/texture_image.cc`: image
//! texture sampling for the legacy texture system. `imagewrap` maps UVs
//! through the extension mode (repeat / extend / clip / clip-cube /
//! checker) and samples with area (box) filtering when the footprint is
//! larger than a texel: the footprint rectangle is clipped against the
//! image and recursively subdivided at wrap boundaries (`clipx/clipy`),
//! which is the logic reproduced here over a float image stand-in.

pub const ORIGINAL_PATH: &str = "source/blender/render/intern/texture_image.cc";
pub const ORIGINAL_LINES: u32 = 666;
pub const STATUS: &str =
    "written-partial: ImBuf pool, tile loading and color management are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extension {
    Repeat,
    Extend,
    Clip,
    ClipCube,
    Checker,
}

#[derive(Clone, Debug)]
pub struct Tex {
    pub extension: Extension,
    pub checker_distance: f32,
    pub flag: i32,
    pub bright: f32,
    pub contrast: f32,
    pub saturation: f32,
    pub rfac: f32,
    pub gfac: f32,
    pub bfac: f32,
    pub interpolation: bool,
    pub filter_size: f32,
}

pub const TEX_CHECKER_ODD: i32 = 1 << 1;
pub const TEX_CHECKER_EVEN: i32 = 1 << 2;
pub const TEX_NO_CLAMP: i32 = 1 << 0;

impl Default for Tex {
    fn default() -> Self {
        Self { extension: Extension::Repeat, checker_distance: 0.0, flag: 0,
               bright: 1.0, contrast: 1.0, saturation: 1.0,
               rfac: 1.0, gfac: 1.0, bfac: 1.0,
               interpolation: true, filter_size: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TexResult {
    pub tin: f32,
    pub trgba: [f32; 4],
    pub talpha: bool,
}

#[derive(Clone, Debug)]
pub struct Image {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<f32>, // RGBA float, bottom-left origin
    pub alpha_mode_premul: bool,
}

impl Image {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height,
               pixels: vec![0.0; (width.max(0) * height.max(0) * 4) as usize],
               alpha_mode_premul: false }
    }
    pub fn set(&mut self, x: i32, y: i32, rgba: [f32; 4]) {
        let i = ((y * self.width + x) * 4) as usize;
        self.pixels[i..i + 4].copy_from_slice(&rgba);
    }
}

/// `ibuf_get_color`: texel fetch with edge clamping.
fn ibuf_get_color(img: &Image, x: i32, y: i32) -> [f32; 4] {
    let cx = x.clamp(0, img.width - 1);
    let cy = y.clamp(0, img.height - 1);
    let i = ((cy * img.width + cx) * 4) as usize;
    [img.pixels[i], img.pixels[i + 1], img.pixels[i + 2], img.pixels[i + 3]]
}

#[derive(Clone, Copy, Debug, Default)]
struct Rctf { xmin: f32, xmax: f32, ymin: f32, ymax: f32 }

fn square_rctf(rf: &Rctf) -> f32 {
    (rf.xmax - rf.xmin).abs() * (rf.ymax - rf.ymin).abs()
}

/// Clip a footprint rect to `[x1, x2]` in x; returns the kept area
/// fraction. Mirrors `clipx_rctf`.
fn clipx_rctf(rf: &mut Rctf, x1: f32, x2: f32) -> f32 {
    let before = square_rctf(rf);
    if before <= 0.0 { return 0.0; }
    rf.xmin = rf.xmin.max(x1);
    rf.xmax = rf.xmax.min(x2);
    if rf.xmax < rf.xmin { rf.xmax = rf.xmin; }
    square_rctf(rf) / before
}

fn clipy_rctf(rf: &mut Rctf, y1: f32, y2: f32) -> f32 {
    let before = square_rctf(rf);
    if before <= 0.0 { return 0.0; }
    rf.ymin = rf.ymin.max(y1);
    rf.ymax = rf.ymax.min(y2);
    if rf.ymax < rf.ymin { rf.ymax = rf.ymin; }
    square_rctf(rf) / before
}

/// Area-average sample of the footprint rect (in texel coordinates),
/// weighted by texel coverage. This is `boxsampleclip`'s core.
fn boxsampleclip(img: &Image, rf: &Rctf) -> ([f32; 4], f32) {
    let x0 = rf.xmin.floor() as i32;
    let x1 = rf.xmax.ceil() as i32;
    let y0 = rf.ymin.floor() as i32;
    let y1 = rf.ymax.ceil() as i32;
    let mut acc = [0.0f32; 4];
    let mut total = 0.0f32;
    for y in y0..y1 {
        let wy = (rf.ymax.min((y + 1) as f32) - rf.ymin.max(y as f32)).max(0.0);
        if wy <= 0.0 { continue; }
        for x in x0..x1 {
            let wx = (rf.xmax.min((x + 1) as f32) - rf.xmin.max(x as f32)).max(0.0);
            if wx <= 0.0 { continue; }
            let w = wx * wy;
            let c = ibuf_get_color(img, x, y);
            for k in 0..4 { acc[k] += c[k] * w; }
            total += w;
        }
    }
    if total > 0.0 {
        for k in 0..4 { acc[k] /= total; }
    }
    (acc, total)
}

/// Box sample with wrap handling: the footprint (in UV) is split at
/// integer boundaries so each piece samples one image repeat, then the
/// pieces are area-weighted. Depth-capped recursion like upstream's
/// fixed-size rect stack.
fn boxsample(img: &Image, tex: &Tex, u: f32, v: f32, du: f32, dv: f32) -> [f32; 4] {
    let mut stack: Vec<Rctf> = vec![Rctf {
        xmin: u - du, xmax: u + du, ymin: v - dv, ymax: v + dv,
    }];
    let mut acc = [0.0f32; 4];
    let mut total_area = 0.0f32;
    let mut guard = 0;
    while let Some(mut rf) = stack.pop() {
        guard += 1;
        if guard > 64 { break; }
        // Split at integer boundaries when repeating.
        if tex.extension == Extension::Repeat {
            let bx = rf.xmin.floor() + 1.0;
            if bx < rf.xmax && stack.len() < 32 {
                let mut right = rf;
                right.xmin = bx;
                rf.xmax = bx;
                stack.push(right);
            }
            let by = rf.ymin.floor() + 1.0;
            if by < rf.ymax && stack.len() < 32 {
                let mut top = rf;
                top.ymin = by;
                rf.ymax = by;
                stack.push(top);
            }
        }
        let area = square_rctf(&rf);
        if area <= 0.0 { continue; }
        // Map this piece into image texel space.
        let (mut ox, mut oy) = (rf.xmin, rf.ymin);
        match tex.extension {
            Extension::Repeat => {
                ox = rf.xmin.rem_euclid(1.0);
                oy = rf.ymin.rem_euclid(1.0);
            }
            Extension::Extend => {
                ox = rf.xmin.clamp(0.0, 1.0);
                oy = rf.ymin.clamp(0.0, 1.0);
            }
            _ => {}
        }
        let w = rf.xmax - rf.xmin;
        let h = rf.ymax - rf.ymin;
        let mut texel_rect = Rctf {
            xmin: ox * img.width as f32,
            xmax: (ox + w) * img.width as f32,
            ymin: oy * img.height as f32,
            ymax: (oy + h) * img.height as f32,
        };
        if tex.extension == Extension::Clip || tex.extension == Extension::ClipCube {
            let fx = clipx_rctf(&mut texel_rect, 0.0, img.width as f32);
            let fy = clipy_rctf(&mut texel_rect, 0.0, img.height as f32);
            if fx <= 0.0 || fy <= 0.0 { continue; }
        }
        let (colour, covered) = boxsampleclip(img, &texel_rect);
        let weight = area * (covered / (w * img.width as f32 * h * img.height as f32).max(1e-9))
            .clamp(0.0, 1.0);
        for k in 0..4 { acc[k] += colour[k] * weight; }
        total_area += weight;
    }
    if total_area > 0.0 {
        for k in 0..4 { acc[k] /= total_area; }
    }
    acc
}

fn bilinear(img: &Image, u: f32, v: f32) -> [f32; 4] {
    let x = u * img.width as f32 - 0.5;
    let y = v * img.height as f32 - 0.5;
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x0 as f32;
    let fy = y - y0 as f32;
    let c00 = ibuf_get_color(img, x0, y0);
    let c10 = ibuf_get_color(img, x0 + 1, y0);
    let c01 = ibuf_get_color(img, x0, y0 + 1);
    let c11 = ibuf_get_color(img, x0 + 1, y0 + 1);
    let mut out = [0.0; 4];
    for k in 0..4 {
        out[k] = c00[k] * (1.0 - fx) * (1.0 - fy) + c10[k] * fx * (1.0 - fy)
            + c01[k] * (1.0 - fx) * fy + c11[k] * fx * fy;
    }
    out
}

/// Wrap one coordinate per extension mode; `None` means clipped away.
fn wrap_coord(tex: &Tex, t: f32) -> Option<f32> {
    match tex.extension {
        Extension::Repeat => Some(t.rem_euclid(1.0)),
        Extension::Extend => Some(t.clamp(0.0, 1.0)),
        Extension::Clip | Extension::ClipCube | Extension::Checker => {
            if (0.0..=1.0).contains(&t) { Some(t) } else { None }
        }
    }
}

/// `imagewrap`: sample `img` at `texvec` (UV in xy), honouring extension,
/// checker parity and footprint filtering. Returns 1 on a hit, 0 on clip.
pub fn imagewrap(tex: &Tex, img: &Image, texvec: [f32; 3],
                 footprint: (f32, f32), texres: &mut TexResult) -> i32 {
    if img.width <= 0 || img.height <= 0 {
        texres.trgba = [1.0, 0.0, 1.0, 1.0]; // missing-image magenta
        texres.tin = 0.0;
        return 0;
    }
    let (mut u, mut v) = (texvec[0], texvec[1]);

    if tex.extension == Extension::Checker {
        let ix = u.floor() as i32;
        let iy = v.floor() as i32;
        let odd = (ix + iy).rem_euclid(2) == 1;
        if odd && tex.flag & TEX_CHECKER_ODD == 0 { return 0; }
        if !odd && tex.flag & TEX_CHECKER_EVEN == 0 { return 0; }
        u = u.rem_euclid(1.0);
        v = v.rem_euclid(1.0);
        if tex.checker_distance > 0.0 {
            let d = tex.checker_distance;
            if u < d || u > 1.0 - d || v < d || v > 1.0 - d { return 0; }
        }
    }

    let (du, dv) = (footprint.0.abs() * tex.filter_size,
                    footprint.1.abs() * tex.filter_size);
    let colour = if du * img.width as f32 > 1.0 || dv * img.height as f32 > 1.0 {
        boxsample(img, tex, u, v, du.max(0.5 / img.width as f32),
                  dv.max(0.5 / img.height as f32))
    } else {
        let (Some(wu), Some(wv)) = (wrap_coord(tex, u), wrap_coord(tex, v)) else {
            texres.trgba = [0.0, 0.0, 0.0, 0.0];
            texres.tin = 0.0;
            texres.talpha = true;
            return 0;
        };
        if tex.interpolation {
            bilinear(img, wu, wv)
        } else {
            ibuf_get_color(img, (wu * img.width as f32) as i32,
                           (wv * img.height as f32) as i32)
        }
    };

    texres.trgba = colour;
    // Brightness/contrast/factors (BRICONTRGB equivalent).
    let facs = [tex.rfac, tex.gfac, tex.bfac];
    for c in 0..3 {
        texres.trgba[c] =
            facs[c] * ((texres.trgba[c] - 0.5) * tex.contrast + tex.bright - 0.5);
        if tex.flag & TEX_NO_CLAMP == 0 && texres.trgba[c] < 0.0 {
            texres.trgba[c] = 0.0;
        }
    }
    texres.tin = (texres.trgba[0] + texres.trgba[1] + texres.trgba[2]) / 3.0;
    texres.talpha = true;
    1
}

/// `image_sample`: plain filtered sample used by brushes/paint, with the
/// footprint given as UV derivatives.
pub fn image_sample(img: &Image, fx: f32, fy: f32, dx: f32, dy: f32) -> [f32; 4] {
    let tex = Tex::default();
    let mut res = TexResult::default();
    imagewrap(&tex, img, [fx, fy, 0.0], (dx, dy), &mut res);
    res.trgba
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient() -> Image {
        let mut img = Image::new(4, 4);
        for y in 0..4 {
            for x in 0..4 {
                img.set(x, y, [x as f32 / 3.0, y as f32 / 3.0, 0.0, 1.0]);
            }
        }
        img
    }

    #[test]
    fn repeat_wraps() {
        let img = gradient();
        let tex = Tex::default();
        let mut a = TexResult::default();
        let mut b = TexResult::default();
        assert_eq!(imagewrap(&tex, &img, [0.25, 0.25, 0.0], (0.0, 0.0), &mut a), 1);
        imagewrap(&tex, &img, [2.25, -0.75, 0.0], (0.0, 0.0), &mut b);
        assert!((a.trgba[0] - b.trgba[0]).abs() < 1e-5);
        assert!((a.trgba[1] - b.trgba[1]).abs() < 1e-5);
    }

    #[test]
    fn clip_and_extend() {
        let img = gradient();
        let mut res = TexResult::default();
        let clip = Tex { extension: Extension::Clip, ..Tex::default() };
        assert_eq!(imagewrap(&clip, &img, [1.5, 0.5, 0.0], (0.0, 0.0), &mut res), 0);
        let extend = Tex { extension: Extension::Extend, ..Tex::default() };
        assert_eq!(imagewrap(&extend, &img, [5.0, 0.5, 0.0], (0.0, 0.0), &mut res), 1);
        assert!(res.trgba[0] > 0.9); // clamped to right edge
    }

    #[test]
    fn checker_parity() {
        let img = gradient();
        let tex = Tex { extension: Extension::Checker, flag: TEX_CHECKER_EVEN,
                        ..Tex::default() };
        let mut res = TexResult::default();
        assert_eq!(imagewrap(&tex, &img, [0.5, 0.5, 0.0], (0.0, 0.0), &mut res), 1);
        assert_eq!(imagewrap(&tex, &img, [1.5, 0.5, 0.0], (0.0, 0.0), &mut res), 0);
    }

    #[test]
    fn box_filter_averages() {
        let img = gradient();
        // Whole-image footprint averages the gradient to ~0.5.
        let c = image_sample(&img, 0.5, 0.5, 0.5, 0.5);
        assert!((c[0] - 0.5).abs() < 0.1, "{}", c[0]);
        assert!((c[1] - 0.5).abs() < 0.1, "{}", c[1]);
    }
}
