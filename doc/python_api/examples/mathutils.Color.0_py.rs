//! mathutils.Color: HSV saturation scaling, channel access, arithmetic, hex, bytes.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/mathutils.Color.0.py";
pub const ORIGINAL_LINES: u32 = 33;
pub const STATUS: &str = "written";
pub type Color = [f64; 3];
pub fn rgb_to_hsv(c: Color) -> [f64; 3] { let max = c.iter().cloned().fold(f64::MIN, f64::max);
    let min = c.iter().cloned().fold(f64::MAX, f64::min); let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) / 6.0 }
        else if max == c[1] { ((c[2] - c[0]) / d + 2.0) / 6.0 }
        else { ((c[0] - c[1]) / d + 4.0) / 6.0 };
    [h, if max == 0.0 { 0.0 } else { d / max }, max] }
pub fn hsv_to_rgb(hsv: [f64; 3]) -> Color { let (h, s, v) = (hsv[0] * 6.0, hsv[1], hsv[2]);
    let i = h.floor(); let f = h - i; let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match (i as i64).rem_euclid(6) { 0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t],
        3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q] } }
/// `col.s *= 0.5`: scale saturation in HSV space.
pub fn scale_saturation(c: Color, factor: f64) -> Color { let mut hsv = rgb_to_hsv(c);
    hsv[1] *= factor; hsv_to_rgb(hsv) }
pub fn add(a: Color, b: Color) -> Color { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn scale(c: Color, s: f64) -> Color { [c[0] * s, c[1] * s, c[2] * s] }
pub fn to_bytes(c: Color) -> Vec<u8> { c.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect() }
/// Full example trace: blue, halved saturation, reset, +0.25 red.
pub fn example() -> (Color, String, String) { let mut col: Color = [0.0, 0.0, 1.0];
    col = scale_saturation(col, 0.5);
    let hsv = rgb_to_hsv(col);
    let _printed_hsv = format!("{:.2}, {:.2}, {:.2}", hsv[0], hsv[1], hsv[2]);
    col = [0.0, 0.5, 1.0];
    col = add(col, [0.25, 0.0, 0.0]);
    let ints = scale(col, 255.0);
    (col, format!("{}, {}, {}", ints[0] as i64, ints[1] as i64, ints[2] as i64),
     format!("{:02x}{:02x}{:02x}", (col[0] * 255.0) as i64, (col[1] * 255.0) as i64,
        (col[2] * 255.0) as i64)) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn trace() { let (col, ints, hex) = example();
        assert_eq!(col, [0.25, 0.5, 1.0]); assert_eq!(ints, "63, 127, 255");
        assert_eq!(hex, "3f7fff"); assert_eq!(to_bytes(col).len(), 12);
        let desat = scale_saturation([0.0, 0.0, 1.0], 0.5);
        assert!((desat[2] - 1.0).abs() < 1e-9 && (desat[0] - 0.5).abs() < 1e-9); } }
