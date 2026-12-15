//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_glyph_curves.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Converts a glyph outline (contours of on/conic/cubic points) into
//! cyclic cubic Bezier splines: conic arcs degree-elevated, virtual
//! on-points inserted between successive conic controls, aligned
//! handles detected geometrically. Outline acquisition via FreeType
//! is a recorded action; the conversion itself is real.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_glyph_curves.cc";
pub const ORIGINAL_LINES: u32 = 413;
pub const STATUS: &str = "written-partial: FT outline loading (blf_glyph_render_outline/FT_Outline_Transform) recorded as actions; outline supplied by caller";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointTag {
    On,
    Conic,
    Cubic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OutlinePoint {
    pub x: i64,
    pub y: i64,
    pub tag: PointTag,
}
impl Default for PointTag {
    fn default() -> Self { PointTag::On }
}

/// FT_Outline stand-in: points plus end index of each contour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub points: Vec<OutlinePoint>,
    pub contours: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType {
    Free,
    Vect,
    Align,
}

/// BezTriple stand-in: [left handle, center, right handle] xy pairs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3],
    pub h1: HandleType,
    pub h2: HandleType,
    pub radius: f32,
}
impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 2]; 3], h1: HandleType::Free, h2: HandleType::Free, radius: 1.0 }
    }
}

/// Nurb stand-in: cyclic Bezier spline.
#[derive(Clone, Debug, PartialEq)]
pub struct Nurb {
    pub bezt: Vec<BezTriple>,
    pub resolu: i32,
    pub cyclic: bool,
}

pub fn to_16dot16(val: f64) -> i64 {
    (val * 65536.0).round() as i64
}

fn len_sq(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}
fn dist_sq_to_line(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len2 = ab[0] * ab[0] + ab[1] * ab[1];
    if len2 == 0.0 {
        return len_sq(p, a);
    }
    let t = ((p[0] - a[0]) * ab[0] + (p[1] - a[1]) * ab[1]) / len2;
    len_sq(p, [a[0] + t * ab[0], a[1] + t * ab[1]])
}

/// On-curve count per contour, including virtual points between two
/// successive conic controls.
pub fn contour_onpoints(outline: &Outline) -> Vec<usize> {
    let mut result = Vec::with_capacity(outline.contours.len());
    let mut prev_end: Option<usize> = None;
    for &end in &outline.contours {
        let start = prev_end.map_or(0, |e| e + 1);
        let n = end + 1 - start;
        let mut count = 0;
        for k in 0..n {
            let l = start + k;
            let l_next = if k + 1 < n { l + 1 } else { start };
            if outline.points[l].tag == PointTag::On {
                count += 1;
            }
            if outline.points[l].tag == PointTag::Conic
                && outline.points[l_next].tag == PointTag::Conic
            {
                count += 1;
            }
        }
        result.push(count);
        prev_end = Some(end);
    }
    result
}

/// Convert an outline to cyclic Bezier splines at `scale`.
pub fn glyph_to_curves(outline: &Outline, scale: f32) -> Vec<Nurb> {
    let eps_sq = 0.0001f32 * 0.0001;
    let onpoints = contour_onpoints(outline);
    let mut nurbs = Vec::new();
    let mut prev_end: Option<usize> = None;
    for (j, &end) in outline.contours.iter().enumerate() {
        let start = prev_end.map_or(0, |e| e + 1);
        let n = end + 1 - start;
        let mut bezt: Vec<BezTriple> = Vec::with_capacity(onpoints[j]);
        let pt = |l: usize| -> [f32; 2] {
            [outline.points[l].x as f32 * scale, outline.points[l].y as f32 * scale]
        };
        for k in 0..n {
            let l = start + k;
            let l_next = if k + 1 < n { l + 1 } else { start };
            // Virtual on-point between successive conic controls.
            if outline.points[l].tag == PointTag::Conic
                && outline.points[l_next].tag == PointTag::Conic
            {
                let (a, b) = (pt(l), pt(l_next));
                let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                bezt.push(BezTriple {
                    vec: [
                        [(mid[0] + 2.0 * a[0]) / 3.0, (mid[1] + 2.0 * a[1]) / 3.0],
                        mid,
                        [(mid[0] + 2.0 * b[0]) / 3.0, (mid[1] + 2.0 * b[1]) / 3.0],
                    ],
                    h1: HandleType::Align,
                    h2: HandleType::Align,
                    radius: 1.0,
                });
            }
            if outline.points[l].tag != PointTag::On {
                continue;
            }
            let l_prev = if k > 0 { l - 1 } else { end };
            let center = pt(l);
            let (left, h1) = match outline.points[l_prev].tag {
                PointTag::Cubic => (pt(l_prev), HandleType::Free),
                PointTag::Conic => {
                    let c = pt(l_prev);
                    ([(center[0] + 2.0 * c[0]) / 3.0, (center[1] + 2.0 * c[1]) / 3.0],
                     HandleType::Free)
                }
                PointTag::On => {
                    let p = pt(l_prev);
                    ([center[0] - (center[0] - p[0]) / 3.0,
                      center[1] - (center[1] - p[1]) / 3.0], HandleType::Vect)
                }
            };
            let (right, h2) = match outline.points[l_next].tag {
                PointTag::Cubic => (pt(l_next), HandleType::Free),
                PointTag::Conic => {
                    let c = pt(l_next);
                    ([(center[0] + 2.0 * c[0]) / 3.0, (center[1] + 2.0 * c[1]) / 3.0],
                     HandleType::Free)
                }
                PointTag::On => {
                    let p = pt(l_next);
                    ([center[0] - (center[0] - p[0]) / 3.0,
                      center[1] - (center[1] - p[1]) / 3.0], HandleType::Vect)
                }
            };
            let mut triple = BezTriple { vec: [left, center, right], h1, h2, radius: 1.0 };
            // Aligned when handles are collinear, non-degenerate, and
            // point in opposite directions from the center.
            if triple.h1 != HandleType::Vect && triple.h2 != HandleType::Vect
                && dist_sq_to_line(triple.vec[0], triple.vec[1], triple.vec[2]) < 1e-6
                && len_sq(triple.vec[0], triple.vec[1]) > eps_sq
                && len_sq(triple.vec[1], triple.vec[2]) > eps_sq
                && len_sq(triple.vec[0], triple.vec[2]) > eps_sq
                && len_sq(triple.vec[0], triple.vec[2])
                    > len_sq(triple.vec[0], triple.vec[1])
                        .max(len_sq(triple.vec[1], triple.vec[2]))
            {
                triple.h1 = HandleType::Align;
                triple.h2 = HandleType::Align;
            }
            bezt.push(triple);
        }
        nurbs.push(Nurb { bezt, resolu: 8, cyclic: true });
        prev_end = Some(end);
    }
    nurbs
}

/// FT_Glyph_Metrics stand-in (font units).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphMetrics {
    pub width: i64,
    pub height: i64,
    pub hori_bearing_x: i64,
    pub hori_bearing_y: i64,
    pub hori_advance: i64,
    pub vert_bearing_x: i64,
    pub vert_bearing_y: i64,
    pub vert_advance: i64,
}

fn mul_div(v: i64, num: i64, den: i64) -> i64 {
    if den == 0 { 0 } else { ((v as i128 * num as i128) / den as i128) as i64 }
}

/// Rescale metrics between EM sizes (FT_MulDiv per field).
pub fn glyph_metrics_scale(m: &mut GlyphMetrics, num: i64, den: i64) {
    m.width = mul_div(m.width, num, den);
    m.height = mul_div(m.height, num, den);
    m.hori_bearing_x = mul_div(m.hori_bearing_x, num, den);
    m.hori_bearing_y = mul_div(m.hori_bearing_y, num, den);
    m.hori_advance = mul_div(m.hori_advance, num, den);
    m.vert_bearing_x = mul_div(m.vert_bearing_x, num, den);
    m.vert_bearing_y = mul_div(m.vert_bearing_y, num, den);
    m.vert_advance = mul_div(m.vert_advance, num, den);
}

/// Normalize a requested charcode for outline lookup: LF/CR produce
/// no outline; other C0 controls render as space.
pub fn outline_charcode(charcode: u32) -> Option<u32> {
    if charcode < 32 {
        if charcode == 0x10 || charcode == 0x13 {
            return None;
        }
        return Some(b' ' as u32);
    }
    Some(charcode)
}

#[derive(Clone, Debug, PartialEq)]
pub enum FtAction {
    RenderOutline { font_id: i32, charcode: u32, use_fallback: bool },
    OutlineTransform { ratio_16dot16: i64 },
}

/// Character -> curves. `fetch` stands in for the locked FreeType
/// outline load, returning (outline, advance, metrics, em_ratio)
/// where em_ratio rescales a fallback font's outline to this font.
pub fn character_to_curves(
    font_id: i32,
    unicode: u32,
    scale: f32,
    use_fallback: bool,
    actions: &mut Vec<FtAction>,
    fetch: impl FnOnce(u32) -> Option<(Outline, f32, GlyphMetrics, f64)>,
) -> Option<(Vec<Nurb>, f32, [f32; 4])> {
    let charcode = outline_charcode(unicode)?;
    actions.push(FtAction::RenderOutline { font_id, charcode, use_fallback });
    let (mut outline, mut advance, mut metrics, ratio) = fetch(charcode)?;
    if (ratio - 1.0).abs() > f64::EPSILON {
        actions.push(FtAction::OutlineTransform { ratio_16dot16: to_16dot16(ratio) });
        for p in &mut outline.points {
            p.x = (p.x as f64 * ratio) as i64;
            p.y = (p.y as f64 * ratio) as i64;
        }
        advance = (advance as f64 * ratio) as f32;
        let num = (ratio * 1000.0).round() as i64;
        glyph_metrics_scale(&mut metrics, num, 1000);
    }
    let nurbs = glyph_to_curves(&outline, scale);
    let bounds = [
        metrics.hori_bearing_x as f32 * scale,
        (metrics.hori_bearing_x + metrics.width) as f32 * scale,
        (metrics.hori_bearing_y - metrics.height) as f32 * scale,
        metrics.hori_bearing_y as f32 * scale,
    ];
    Some((nurbs, advance * scale, bounds))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn square() -> Outline {
        Outline {
            points: vec![
                OutlinePoint { x: 0, y: 0, tag: PointTag::On },
                OutlinePoint { x: 100, y: 0, tag: PointTag::On },
                OutlinePoint { x: 100, y: 100, tag: PointTag::On },
                OutlinePoint { x: 0, y: 100, tag: PointTag::On },
            ],
            contours: vec![3],
        }
    }
    #[test]
    fn line_contour_becomes_vect_handles() {
        let nurbs = glyph_to_curves(&square(), 0.01);
        assert_eq!(nurbs.len(), 1);
        assert_eq!(nurbs[0].bezt.len(), 4);
        assert!(nurbs[0].cyclic && nurbs[0].resolu == 8);
        assert_eq!(nurbs[0].bezt[0].vec[1], [0.0, 0.0]);
        assert_eq!(nurbs[0].bezt[0].h1, HandleType::Vect);
    }
    #[test]
    fn conic_virtual_point() {
        // On, conic, conic, on: virtual on-point between the conics.
        let outline = Outline {
            points: vec![
                OutlinePoint { x: 0, y: 0, tag: PointTag::On },
                OutlinePoint { x: 0, y: 100, tag: PointTag::Conic },
                OutlinePoint { x: 100, y: 100, tag: PointTag::Conic },
                OutlinePoint { x: 100, y: 0, tag: PointTag::On },
            ],
            contours: vec![3],
        };
        assert_eq!(contour_onpoints(&outline), vec![3]);
        let nurbs = glyph_to_curves(&outline, 1.0);
        assert_eq!(nurbs[0].bezt.len(), 3);
        assert_eq!(nurbs[0].bezt[1].vec[1], [50.0, 100.0]);
        assert_eq!(nurbs[0].bezt[1].h1, HandleType::Align);
    }
    #[test]
    fn charcode_rules_and_metrics_scale() {
        assert_eq!(outline_charcode(0x10), None);
        assert_eq!(outline_charcode(0x13), None);
        assert_eq!(outline_charcode(0x01), Some(32));
        assert_eq!(outline_charcode(b'A' as u32), Some(65));
        let mut m = GlyphMetrics { width: 1000, hori_advance: 1200, ..Default::default() };
        glyph_metrics_scale(&mut m, 2048, 1000);
        assert_eq!((m.width, m.hori_advance), (2048, 2457));
        assert_eq!(to_16dot16(1.5), 98304);
    }
}
