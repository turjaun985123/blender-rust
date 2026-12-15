//! Cycles SVM `tex_coord` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/tex_coord.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/tex_coord.h";
pub const ORIGINAL_LINES: u32 = 428;
pub const STATUS: &str = "written-partial: object/camera/attribute data supplied by caller";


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

/// NodeTexCoord exact: NORMAL=0, OBJECT=1, OBJECT_WITH_TRANSFORM=2, CAMERA=3,
/// WINDOW=4, REFLECTION=5, DUPLI_GENERATED=6, DUPLI_UV=7,
/// VOLUME_GENERATED=8 (order as in svm/types.h).
pub type Transform = [[f32;4];3];
pub fn transform_point(t: &Transform, p: Float3) -> Float3 {
    [t[0][0]*p[0]+t[0][1]*p[1]+t[0][2]*p[2]+t[0][3],
     t[1][0]*p[0]+t[1][1]*p[1]+t[1][2]*p[2]+t[1][3],
     t[2][0]*p[0]+t[2][1]*p[1]+t[2][2]*p[2]+t[2][3]]
}
pub fn transform_direction(t: &Transform, p: Float3) -> Float3 {
    [t[0][0]*p[0]+t[0][1]*p[1]+t[0][2]*p[2],
     t[1][0]*p[0]+t[1][1]*p[1]+t[1][2]*p[2],
     t[2][0]*p[0]+t[2][1]*p[1]+t[2][2]*p[2]]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexCoordInput {
    pub position: Float3, pub normal: Float3, pub incoming: Float3,
    pub object_inverse: Option<Transform>, pub node_transform: Option<Transform>,
    pub world_to_camera: Transform, pub camera_position: Float3,
    pub ndc: Float3, pub dupli_generated: Float3, pub dupli_uv: Float3,
    pub volume_normalized: Option<Float3>,
}
pub fn svm_texco_reflection(normal: Float3, incoming: Float3) -> Float3 {
    // reflect(-I, N) form used for reflection coordinates.
    let i = scale(normalize(incoming), -1.0);
    sub(i, scale(normal, 2.0 * dot(normal, i)))
}
pub fn svm_texco_camera(input: &TexCoordInput) -> Float3 {
    transform_point(&input.world_to_camera, sub(input.position, input.camera_position))
}
pub fn svm_node_tex_coord_eval(texco_type: u32, input: &TexCoordInput) -> Float3 {
    match texco_type {
        1 => match &input.object_inverse {
            Some(t) => transform_point(t, input.position), None => input.position },
        2 => match &input.node_transform {
            Some(t) => transform_point(t, input.position), None => input.position },
        0 => match &input.object_inverse {
            Some(t) => normalize(transform_direction(t, input.normal)),
            None => input.normal },
        3 => svm_texco_camera(input),
        4 => [input.ndc[0], input.ndc[1], 0.0],
        5 => svm_texco_reflection(input.normal, input.incoming),
        6 => input.dupli_generated,
        7 => input.dupli_uv,
        8 => input.volume_normalized.unwrap_or(input.position),
        _ => [0.0; 3],
    }
}
/// Words consumed beyond the node itself: OBJECT_WITH_TRANSFORM carries a
/// packed transform (12 words).
pub fn svm_node_tex_coord_skip(texco_type: u32) -> usize {
    if texco_type == 2 { 12 } else { 0 }
}
/// Tangent node stand-in: radial tangent about Z, or UV tangent supplied.
pub fn svm_node_tangent(direction_type: u32, axis: u32, position: Float3,
                        uv_tangent: Float3) -> Float3 {
    if direction_type == 1 { return normalize(uv_tangent); }
    // Radial: tangent perpendicular to the axis through the position.
    let ax = match axis { 0 => [1.0,0.0,0.0], 1 => [0.0,1.0,0.0], _ => [0.0,0.0,1.0] };
    normalize(cross(ax, position))
}
/// Normal-map tangent-space decode (OpenGL convention; invert_green flips Y).
pub fn svm_node_normal_map(color: Float3, strength: f32, invert_green: bool,
                           tangent: Float3, bitangent: Float3, normal: Float3) -> Float3 {
    let mut n = [color[0]*2.0-1.0, color[1]*2.0-1.0, color[2]*2.0-1.0];
    if invert_green { n[1] = -n[1]; }
    n[0] *= strength; n[1] *= strength;
    normalize(add(add(scale(tangent, n[0]), scale(bitangent, n[1])), scale(normal, n[2])))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let id=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]]; let i=TexCoordInput{position:[1.0,2.0,3.0],normal:[0.0,0.0,1.0],incoming:[0.0,0.0,1.0],object_inverse:None,node_transform:None,world_to_camera:id,camera_position:[0.0;3],ndc:[0.5,0.5,9.0],dupli_generated:[0.0;3],dupli_uv:[0.0;3],volume_normalized:None}; assert_eq!(svm_node_tex_coord_eval(4,&i),[0.5,0.5,0.0]); assert_eq!(svm_node_tex_coord_skip(2),12); }
}
