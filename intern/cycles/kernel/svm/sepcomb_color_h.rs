//! Cycles SVM `sepcomb_color` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/sepcomb_color.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/sepcomb_color.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";


pub type Float3 = [f32; 3];
pub fn add(a: Float3, b: Float3) -> Float3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn sub(a: Float3, b: Float3) -> Float3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn scale(a: Float3, s: f32) -> Float3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn dot(a: Float3, b: Float3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn len(a: Float3) -> f32 { dot(a, a).sqrt() }
pub fn normalize(a: Float3) -> Float3 {
    let l = len(a); if l == 0.0 { [0.0; 3] } else { scale(a, 1.0 / l) }
}
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix3(a: Float3, b: Float3, t: f32) -> Float3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}

/// NodeCombSepColorType values (exact): RGB=0, HSV=1, HSL=2.
pub const NODE_COMBSEP_COLOR_RGB: u32 = 0;
pub const NODE_COMBSEP_COLOR_HSV: u32 = 1;
pub const NODE_COMBSEP_COLOR_HSL: u32 = 2;
fn rgb_to_hsv(c: Float3) -> Float3 {
    let max = c[0].max(c[1]).max(c[2]); let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == c[0] {
        ((c[1]-c[2])/d).rem_euclid(6.0) / 6.0
    } else if max == c[1] { ((c[2]-c[0])/d + 2.0) / 6.0 }
    else { ((c[0]-c[1])/d + 4.0) / 6.0 };
    [h, if max == 0.0 { 0.0 } else { d / max }, max]
}
fn hsv_to_rgb(c: Float3) -> Float3 {
    let h = c[0].rem_euclid(1.0) * 6.0; let i = h.floor(); let f = h - i;
    let p = c[2]*(1.0-c[1]); let q = c[2]*(1.0-c[1]*f); let t = c[2]*(1.0-c[1]*(1.0-f));
    match (i as i32).rem_euclid(6) {
        0 => [c[2],t,p], 1 => [q,c[2],p], 2 => [p,c[2],t],
        3 => [p,q,c[2]], 4 => [t,p,c[2]], _ => [c[2],p,q],
    }
}
fn rgb_to_hsl(c: Float3) -> Float3 {
    let hsv = rgb_to_hsv(c); let l = hsv[2] * (1.0 - hsv[1] / 2.0);
    let s = if l == 0.0 || l == 1.0 { 0.0 } else { (hsv[2]-l) / l.min(1.0-l) };
    [hsv[0], s, l]
}
fn hsl_to_rgb(c: Float3) -> Float3 {
    let v = c[2] + c[1] * c[2].min(1.0 - c[2]);
    let s = if v == 0.0 { 0.0 } else { 2.0 * (1.0 - c[2] / v) };
    hsv_to_rgb([c[0], s, v])
}
pub fn svm_separate_color(color_type: u32, color: Float3) -> Float3 {
    match color_type { 1 => rgb_to_hsv(color), 2 => rgb_to_hsl(color), _ => color }
}
pub fn svm_combine_color(color_type: u32, color: Float3) -> Float3 {
    match color_type { 1 => hsv_to_rgb(color), 2 => hsl_to_rgb(color), _ => color }
}
/// Node wrappers: None outputs correspond to invalid stack slots.
pub fn svm_node_combine_color(color_type: u32, r: f32, g: f32, b: f32, want: bool) -> Option<Float3> {
    if want { Some(svm_combine_color(color_type, [r,g,b])) } else { None }
}
pub fn svm_node_separate_color(color_type: u32, color: Float3, want: [bool;3]) -> [Option<f32>;3] {
    let c = svm_separate_color(color_type, color);
    [if want[0]{Some(c[0])}else{None}, if want[1]{Some(c[1])}else{None},
     if want[2]{Some(c[2])}else{None}]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let c=svm_combine_color(1,svm_separate_color(1,[0.2,0.5,0.9])); assert!((c[2]-0.9).abs()<1e-5); }
}
