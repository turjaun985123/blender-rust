//! Cycles SVM `raycast` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/raycast.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/raycast.h";
pub const ORIGINAL_LINES: u32 = 191;
pub const STATUS: &str = "written-partial: scene traversal/attribute eval supplied by caller";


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

/// Raycast node logic over a caller-supplied intersection result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaycastHit {
    pub is_hit: bool, pub distance: f32, pub position: Float3,
    pub normal: Float3, pub attributes: [Float3; 4],
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaycastNode {
    pub source_position: Float3, pub direction: Float3,
    pub max_distance: f32, pub num_attributes: usize,
}
/// Build the cast ray: direction normalised, self-intersection offset along
/// the shading normal supplied by caller.
pub fn raycast_ray(node: &RaycastNode, normal: Float3, offset: f32)
    -> (Float3, Float3, f32)
{
    (add(node.source_position, scale(normal, offset)),
     normalize(node.direction), node.max_distance)
}
/// Validate a hit against max distance (<=0 means unbounded upstream when
/// the input is not connected; here explicit).
pub fn svm_raycast_accept(node: &RaycastNode, hit: Option<RaycastHit>) -> Option<RaycastHit> {
    match hit {
        Some(h) if h.is_hit && (node.max_distance <= 0.0
                                || h.distance <= node.max_distance) => Some(h),
        _ => None,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RaycastOutput {
    pub is_hit: f32, pub hit_position: Float3, pub hit_normal: Float3,
    pub hit_distance: f32, pub attributes: [Float3; 4],
}
/// Node evaluation: on miss, attribute outputs are zeroed (original
/// behaviour) and is_hit is 0.
pub fn svm_node_raycast(node: &RaycastNode, hit: Option<RaycastHit>) -> RaycastOutput {
    match svm_raycast_accept(node, hit) {
        Some(h) => RaycastOutput {
            is_hit: 1.0, hit_position: h.position, hit_normal: h.normal,
            hit_distance: h.distance, attributes: h.attributes },
        None => RaycastOutput::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let n=RaycastNode{source_position:[0.0;3],direction:[0.0,0.0,1.0],max_distance:10.0,num_attributes:0}; assert_eq!(svm_node_raycast(&n,None).is_hit,0.0); }
}
