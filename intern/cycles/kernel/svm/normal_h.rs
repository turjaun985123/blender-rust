//! Cycles SVM `normal` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/normal.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/normal.h";
pub const ORIGINAL_LINES: u32 = 29;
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

/// Stand-in for SVMNodeNormal fields used here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeNormal { pub direction: Float3, pub want_normal: bool, pub want_dot: bool }
/// Returns (direction output, dot output); each None when its stack slot is invalid.
pub fn svm_node_normal(node: &NodeNormal, in_normal: Float3) -> (Option<Float3>, Option<f32>) {
    let direction = normalize(node.direction);
    let out_n = if node.want_normal { Some(direction) } else { None };
    let out_d = if node.want_dot { Some(dot(direction, normalize(in_normal))) } else { None };
    (out_n, out_d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let (n,d)=svm_node_normal(&NodeNormal{direction:[0.0,0.0,2.0],want_normal:true,want_dot:true},[0.0,0.0,1.0]); assert_eq!(n,Some([0.0,0.0,1.0])); assert_eq!(d,Some(1.0)); }
}
