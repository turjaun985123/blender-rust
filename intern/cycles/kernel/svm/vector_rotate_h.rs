//! Cycles SVM `vector_rotate` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/vector_rotate.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/vector_rotate.h";
pub const ORIGINAL_LINES: u32 = 65;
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

/// NodeVectorRotateType values (exact).
pub const NODE_VECTOR_ROTATE_TYPE_AXIS: u32 = 0;
pub const NODE_VECTOR_ROTATE_TYPE_AXIS_X: u32 = 1;
pub const NODE_VECTOR_ROTATE_TYPE_AXIS_Y: u32 = 2;
pub const NODE_VECTOR_ROTATE_TYPE_AXIS_Z: u32 = 3;
pub const NODE_VECTOR_ROTATE_TYPE_EULER_XYZ: u32 = 4;
/// Rodrigues rotation about a unit axis.
pub fn rotate_around_axis(v: Float3, axis: Float3, angle: f32) -> Float3 {
    let (s, c) = angle.sin_cos();
    add(add(scale(v, c), scale(cross(axis, v), s)), scale(axis, dot(axis, v) * (1.0 - c)))
}
fn rot_axis(v: Float3, axis: usize, a: f32) -> Float3 {
    let (s, c) = a.sin_cos(); let mut r = v;
    let (i, j) = match axis { 0 => (1,2), 1 => (2,0), _ => (0,1) };
    r[i] = v[i]*c - v[j]*s; r[j] = v[i]*s + v[j]*c; r
}
/// Euler XYZ as in the original transform (applied X, then Y, then Z);
/// invert applies the transpose (reverse order, negated angles).
pub fn euler_xyz_rotate(v: Float3, rotation: Float3, invert: bool) -> Float3 {
    if invert {
        rot_axis(rot_axis(rot_axis(v, 2, -rotation[2]), 1, -rotation[1]), 0, -rotation[0])
    } else {
        rot_axis(rot_axis(rot_axis(v, 0, rotation[0]), 1, rotation[1]), 2, rotation[2])
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeVectorRotate {
    pub rotate_type: u32, pub invert: bool, pub vector: Float3, pub center: Float3,
    pub axis: Float3, pub angle: f32, pub rotation: Float3,
}
pub fn svm_node_vector_rotate(node: &NodeVectorRotate) -> Float3 {
    let v = sub(node.vector, node.center);
    if node.rotate_type == NODE_VECTOR_ROTATE_TYPE_EULER_XYZ {
        return add(euler_xyz_rotate(v, node.rotation, node.invert), node.center);
    }
    let axis = match node.rotate_type {
        NODE_VECTOR_ROTATE_TYPE_AXIS_X => [1.0,0.0,0.0],
        NODE_VECTOR_ROTATE_TYPE_AXIS_Y => [0.0,1.0,0.0],
        NODE_VECTOR_ROTATE_TYPE_AXIS_Z => [0.0,0.0,1.0],
        _ => node.axis,
    };
    let axis_length = len(axis);
    if axis_length == 0.0 { return node.vector; }
    let angle = if node.invert { -node.angle } else { node.angle };
    add(rotate_around_axis(v, scale(axis, 1.0/axis_length), angle), node.center)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let n=NodeVectorRotate{rotate_type:3,invert:false,vector:[1.0,0.0,0.0],center:[0.0;3],axis:[0.0;3],angle:std::f32::consts::FRAC_PI_2,rotation:[0.0;3]}; let r=svm_node_vector_rotate(&n); assert!(r[0].abs()<1e-6 && (r[1]-1.0).abs()<1e-6); }
}
