//! SVG image handle: parse intrinsic size, rasterize into an RGBA
//! buffer with scale/offset. Upstream delegates to ThorVG; here the
//! document model and transform are real, and rasterization covers
//! solid-filled rect/circle elements (paths/text/gradients omitted).

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/svg.cc";
pub const ORIGINAL_LINES: u32 = 142;
pub const STATUS: &str =
    "written-partial: ThorVG rasterizer replaced by rect/circle fill model; paths, text, gradients, strokes omitted";

use std::sync::atomic::{AtomicBool, Ordering};

static INITIALIZED: AtomicBool = AtomicBool::new(false);

/// Upstream initialises ThorVG with zero worker threads.
pub fn imb_svg_init() { INITIALIZED.store(true, Ordering::Release); }
pub fn imb_svg_exit() { INITIALIZED.store(false, Ordering::Release); }
pub fn imb_svg_initialized() -> bool { INITIALIZED.load(Ordering::Acquire) }

#[derive(Clone, Debug)]
enum Shape {
    Rect { x: f32, y: f32, w: f32, h: f32, fill: [u8; 4] },
    Circle { cx: f32, cy: f32, r: f32, fill: [u8; 4] },
}

#[derive(Clone, Debug)]
pub struct SvgImage {
    source: String,
    size: [f32; 2],
    shapes: Vec<Shape>,
    consumed: bool,
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' { return None; }
    let end = rest[1..].find(quote)? + 1;
    Some(rest[1..end].to_string())
}
fn attr_f32(tag: &str, name: &str, default: f32) -> f32 {
    attr(tag, name)
        .and_then(|v| v.trim().trim_end_matches("px").parse::<f32>().ok())
        .unwrap_or(default)
}
fn parse_fill(tag: &str) -> [u8; 4] {
    let Some(fill) = attr(tag, "fill") else { return [0, 0, 0, 255] };
    let fill = fill.trim();
    if fill == "none" { return [0, 0, 0, 0]; }
    if let Some(hex) = fill.strip_prefix('#') {
        let parse = |s: &str| u8::from_str_radix(s, 16).unwrap_or(0);
        return match hex.len() {
            3 => { let d: Vec<u8> = hex.chars()
                       .map(|c| parse(&format!("{c}{c}"))).collect();
                   [d[0], d[1], d[2], 255] }
            6 => [parse(&hex[0..2]), parse(&hex[2..4]), parse(&hex[4..6]), 255],
            8 => [parse(&hex[0..2]), parse(&hex[2..4]), parse(&hex[4..6]),
                  parse(&hex[6..8])],
            _ => [0, 0, 0, 255],
        };
    }
    match fill {
        "white" => [255, 255, 255, 255],
        "red" => [255, 0, 0, 255],
        "green" => [0, 128, 0, 255],
        "blue" => [0, 0, 255, 255],
        "transparent" => [0, 0, 0, 0],
        _ => [0, 0, 0, 255],
    }
}

fn parse_shapes(source: &str) -> Vec<Shape> {
    let mut shapes = Vec::new();
    for tag in source.split('<').skip(1) {
        let Some(end) = tag.find('>') else { continue };
        let tag = &tag[..end];
        if tag.starts_with("rect") {
            shapes.push(Shape::Rect {
                x: attr_f32(tag, "x", 0.0), y: attr_f32(tag, "y", 0.0),
                w: attr_f32(tag, "width", 0.0), h: attr_f32(tag, "height", 0.0),
                fill: parse_fill(tag),
            });
        } else if tag.starts_with("circle") {
            shapes.push(Shape::Circle {
                cx: attr_f32(tag, "cx", 0.0), cy: attr_f32(tag, "cy", 0.0),
                r: attr_f32(tag, "r", 0.0), fill: parse_fill(tag),
            });
        }
    }
    shapes
}

impl SvgImage {
    pub fn from_data(data: &[u8]) -> Option<Self> {
        if data.is_empty() { return None; }
        let source = String::from_utf8_lossy(data).into_owned();
        if !source.contains("<svg") { return None; }
        let svg_tag = source.split("<svg").nth(1)
            .and_then(|rest| rest.split('>').next()).unwrap_or("");
        let mut width = attr_f32(svg_tag, "width", 0.0);
        let mut height = attr_f32(svg_tag, "height", 0.0);
        if width <= 0.0 || height <= 0.0 {
            if let Some(view_box) = attr(svg_tag, "viewBox") {
                let parts: Vec<f32> = view_box.split(|c: char| c == ' ' || c == ',')
                    .filter(|s| !s.is_empty())
                    .filter_map(|s| s.parse().ok()).collect();
                if parts.len() == 4 {
                    if width <= 0.0 { width = parts[2]; }
                    if height <= 0.0 { height = parts[3]; }
                }
            }
        }
        let shapes = parse_shapes(&source);
        Some(Self { source, size: [width, height], shapes, consumed: false })
    }
    pub fn from_memory(source: &str) -> Option<Self> { Self::from_data(source.as_bytes()) }
    pub fn from_file(filepath: &str) -> Option<Self> {
        let data = std::fs::read(filepath).ok()?;
        Self::from_data(&data)
    }
    pub fn size(&self) -> [f32; 2] { self.size }
    pub fn source(&self) -> &str { &self.source }

    /// Rasterize into `dst` (RGBA, straight alpha, stride = width).
    /// Like upstream, the picture is consumed by rasterizing.
    pub fn rasterize(&mut self, dst: &mut [u8], dst_size: [i32; 2],
                     scale: f32, offset: [f32; 2]) -> bool {
        assert!(dst_size[0] > 0 && dst_size[1] > 0);
        assert!(dst.len() >= (dst_size[0] * dst_size[1] * 4) as usize);
        if self.consumed { return false; }
        self.consumed = true;
        let (w, h) = (dst_size[0] as usize, dst_size[1] as usize);
        for y in 0..h {
            for x in 0..w {
                // Sample point in document space.
                let px = (x as f32 + 0.5 - offset[0]) / scale;
                let py = (y as f32 + 0.5 - offset[1]) / scale;
                let mut color = [0u8; 4];
                for shape in &self.shapes {
                    let (inside, fill) = match *shape {
                        Shape::Rect { x: rx, y: ry, w: rw, h: rh, fill } =>
                            (px >= rx && px < rx + rw && py >= ry && py < ry + rh, fill),
                        Shape::Circle { cx, cy, r, fill } =>
                            ((px - cx) * (px - cx) + (py - cy) * (py - cy) <= r * r, fill),
                    };
                    if inside && fill[3] > 0 { color = fill; }
                }
                let i = (y * w + x) * 4;
                dst[i..i + 4].copy_from_slice(&color);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_and_rasterize() {
        let mut img = SvgImage::from_memory(
            "<svg width=\"10\" height=\"10\"><rect x=\"0\" y=\"0\" width=\"10\" \
             height=\"10\" fill=\"#ff0000\"/></svg>").unwrap();
        assert_eq!(img.size(), [10.0, 10.0]);
        let mut dst = vec![0u8; 10 * 10 * 4];
        assert!(img.rasterize(&mut dst, [10, 10], 1.0, [0.0, 0.0]));
        assert_eq!(&dst[0..4], &[255, 0, 0, 255]);
        assert!(!img.rasterize(&mut dst, [10, 10], 1.0, [0.0, 0.0]));
    }
    #[test]
    fn rejects_non_svg() {
        assert!(SvgImage::from_memory("hello").is_none());
        assert!(SvgImage::from_data(&[]).is_none());
    }
}
