//! Rust equivalent of upstream `source/blender/imbuf/IMB_svg.hh` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/IMB_svg.hh";
pub const ORIGINAL_LINES: u32 = 74;
pub const STATUS: &str = "written-partial: ThorVG rasterization behind SvgRasterizerProvider trait; document size parsing (width/height/viewBox at 96 DPI) implemented";

//! Parsed SVG document for rasterization (ThorVG wrapper upstream).

/// Rasterizer backend (ThorVG upstream). Implementations paint straight
/// (not premultiplied) RGBA bytes, scaled/shifted as requested; a parsed
/// document can be rasterized only once, hence `&mut self` consumption
/// semantics in `SvgImage::rasterize`.
pub trait SvgRasterizerProvider {
    fn rasterize(&mut self, source: &str, dst: &mut [u8], dst_size: [i32; 2],
                 scale: f32, offset: [f32; 2]) -> bool;
}

pub struct SvgImage {
    source: String,
    size: [f32; 2],
    consumed: bool,
}
impl SvgImage {
    pub fn from_memory(source: &str) -> Option<Self> {
        if !source.contains("<svg") { return None; }
        Some(Self { source: source.to_owned(), size: parse_svg_size(source),
                    consumed: false })
    }
    pub fn from_file(filepath: &str) -> Option<Self> {
        let text = std::fs::read_to_string(filepath).ok()?;
        Self::from_memory(&text)
    }
    /// Document size in pixels at the fixed 96 DPI SVG defines; may be zero
    /// for a document declaring no size.
    pub fn size(&self) -> [f32; 2] { self.size }
    pub fn source(&self) -> &str { &self.source }
    pub fn rasterize<P: SvgRasterizerProvider>(&mut self, provider: &mut P,
            dst: &mut [u8], dst_size: [i32; 2], scale: f32, offset: [f32; 2]) -> bool {
        if self.consumed || dst_size[0] <= 0 || dst_size[1] <= 0 { return false; }
        if dst.len() < (dst_size[0] * dst_size[1] * 4) as usize { return false; }
        self.consumed = true;
        provider.rasterize(&self.source, dst, dst_size, scale, offset)
    }
}

fn attr_value<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let pat = format!("{name}=");
    let start = tag.find(&pat)? + pat.len();
    let rest = &tag[start..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' { return None; }
    let inner = &rest[1..];
    inner.find(quote).map(|end| &inner[..end])
}
/// Length in px at 96 DPI; supports px, pt, pc, mm, cm, in, unitless.
/// Percentages and other units yield None.
pub fn svg_length_to_px(value: &str) -> Option<f32> {
    let value = value.trim();
    let split = value.find(|c: char| c.is_ascii_alphabetic() || c == '%')
        .unwrap_or(value.len());
    let (num, unit) = value.split_at(split);
    let num: f32 = num.trim().parse().ok()?;
    let factor = match unit.trim() {
        "" | "px" => 1.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "mm" => 96.0 / 25.4,
        "cm" => 96.0 / 2.54,
        "in" => 96.0,
        _ => return None,
    };
    Some(num * factor)
}
pub fn parse_svg_size(source: &str) -> [f32; 2] {
    let Some(start) = source.find("<svg") else { return [0.0, 0.0] };
    let tag_end = source[start..].find('>').map(|e| start + e).unwrap_or(source.len());
    let tag = &source[start..tag_end];
    let w = attr_value(tag, "width").and_then(svg_length_to_px);
    let h = attr_value(tag, "height").and_then(svg_length_to_px);
    if let (Some(w), Some(h)) = (w, h) { return [w, h]; }
    if let Some(view_box) = attr_value(tag, "viewBox") {
        let nums: Vec<f32> = view_box.split(|c: char| c.is_whitespace() || c == ',')
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok()).collect();
        if nums.len() == 4 {
            return [w.unwrap_or(nums[2]), h.unwrap_or(nums[3])];
        }
    }
    [w.unwrap_or(0.0), h.unwrap_or(0.0)]
}

pub fn imb_svg_init() {}
pub fn imb_svg_exit() {}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fill;
    impl SvgRasterizerProvider for Fill {
        fn rasterize(&mut self, _s: &str, dst: &mut [u8], _d: [i32;2], _sc: f32, _o: [f32;2]) -> bool {
            dst.fill(255); true
        }
    }
    #[test] fn size_and_once() {
        let mut img = SvgImage::from_memory(
            r#"<svg width="1in" height="48" viewBox="0 0 10 10"></svg>"#).unwrap();
        assert_eq!(img.size(), [96.0, 48.0]);
        let mut dst = vec![0u8; 16];
        assert!(img.rasterize(&mut Fill, &mut dst, [2, 2], 1.0, [0.0, 0.0]));
        assert!(!img.rasterize(&mut Fill, &mut dst, [2, 2], 1.0, [0.0, 0.0]));
        assert_eq!(parse_svg_size(r#"<svg viewBox="0 0 640 480">"#), [640.0, 480.0]);
    }
}
