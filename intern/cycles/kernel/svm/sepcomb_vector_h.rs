//! Cycles SVM `sepcomb_vector` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/sepcomb_vector.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/sepcomb_vector.h";
pub const ORIGINAL_LINES: u32 = 102;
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

/// Combine: write one component (index clamped by caller contract 0..=2).
pub fn svm_node_combine_vector(out: &mut Float3, vector_index: usize, value: f32) {
    if vector_index < 3 { out[vector_index] = value; }
}
pub fn combine_vector_dual(out: &mut [Float3; 3], vector_index: usize, v: (f32,f32,f32)) {
    if vector_index < 3 { out[0][vector_index]=v.0; out[1][vector_index]=v.1; out[2][vector_index]=v.2; }
}
/// Separate: original falls through to z for any index other than 0/1.
pub fn svm_node_separate_vector(vector: Float3, vector_index: u32) -> f32 {
    match vector_index { 0 => vector[0], 1 => vector[1], _ => vector[2] }
}
/// Runtime-indexed component; out-of-range yields zero.
pub fn svm_node_get_vector_component(vector: Float3, index: i32) -> f32 {
    if (0..=2).contains(&index) { vector[index as usize] } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { assert_eq!(svm_node_separate_vector([1.0,2.0,3.0],5),3.0); assert_eq!(svm_node_get_vector_component([1.0,2.0,3.0],-1),0.0); }
}
