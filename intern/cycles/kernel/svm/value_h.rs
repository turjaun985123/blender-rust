//! Cycles SVM `value` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/value.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/value.h";
pub const ORIGINAL_LINES: u32 = 30;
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

/// Constant float node; derivative of a constant is zero.
pub fn svm_node_value_f(value: f32) -> f32 { value }
pub fn svm_node_value_f_dual(value: f32) -> (f32, f32, f32) { (value, 0.0, 0.0) }
/// Constant vector node; derivative of a constant is zero.
pub fn svm_node_value_v(value: Float3) -> Float3 { value }
pub fn svm_node_value_v_dual(value: Float3) -> (Float3, Float3, Float3) {
    (value, [0.0; 3], [0.0; 3])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(svm_node_value_f_dual(3.0),(3.0,0.0,0.0)); assert_eq!(svm_node_value_v([1.0,2.0,3.0]),[1.0,2.0,3.0]); }
}
