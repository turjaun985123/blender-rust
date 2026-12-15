//! Cycles SVM `vector_transform` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/vector_transform.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/vector_transform.h";
pub const ORIGINAL_LINES: u32 = 123;
pub const STATUS: &str = "written-partial: object/camera transforms supplied as matrices by caller";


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

/// NodeVectorTransformType exact: VECTOR=0, POINT=1, NORMAL=2.
/// ConvertSpace exact: WORLD=0, OBJECT=1, CAMERA=2 (verified in types.h order
/// is world/object/camera in this tree; see svm/types conversion).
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
pub fn transform_direction_transposed(t: &Transform, p: Float3) -> Float3 {
    [t[0][0]*p[0]+t[1][0]*p[1]+t[2][0]*p[2],
     t[0][1]*p[0]+t[1][1]*p[1]+t[2][1]*p[2],
     t[0][2]*p[0]+t[1][2]*p[1]+t[2][2]*p[2]]
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformSpaces {
    pub world_to_camera: Transform, pub camera_to_world: Transform,
    pub object_to_world: Option<Transform>, pub world_to_object: Option<Transform>,
}
fn apply(t: &Transform, v: Float3, ty: u32) -> Float3 {
    match ty { 2 => normalize(transform_direction_transposed(t, v)),
               0 => transform_direction(t, v), _ => transform_point(t, v) }
}
fn apply_inverse_normal_aware(t: &Transform, v: Float3, ty: u32) -> Float3 {
    // For normals the original uses the transposed direction of the inverse
    // transform; callers pass the already-inverted matrix here.
    apply(t, v, ty)
}
/// Full from/to routing of the original node.
pub fn svm_node_vector_transform(input: Float3, transform_type: u32, from: u32, to: u32,
                                 spaces: &TransformSpaces) -> Float3 {
    const WORLD: u32 = 0; const OBJECT: u32 = 1; const CAMERA: u32 = 2;
    let mut v = input;
    if from == WORLD {
        if to == CAMERA {
            v = if transform_type == 2 {
                normalize(transform_direction_transposed(&spaces.camera_to_world, v))
            } else { apply(&spaces.world_to_camera, v, transform_type) };
        } else if to == OBJECT {
            if let Some(t) = &spaces.world_to_object { v = apply_inverse_normal_aware(t, v, transform_type); }
        }
    } else if from == CAMERA {
        if to == WORLD || to == OBJECT {
            v = if transform_type == 2 {
                normalize(transform_direction_transposed(&spaces.world_to_camera, v))
            } else { apply(&spaces.camera_to_world, v, transform_type) };
        }
        if to == OBJECT {
            if let Some(t) = &spaces.world_to_object { v = apply_inverse_normal_aware(t, v, transform_type); }
        }
    } else if from == OBJECT {
        if to == WORLD || to == CAMERA {
            if let Some(t) = &spaces.object_to_world { v = apply_inverse_normal_aware(t, v, transform_type); }
        }
        if to == CAMERA {
            v = if transform_type == 2 {
                normalize(transform_direction_transposed(&spaces.camera_to_world, v))
            } else { apply(&spaces.world_to_camera, v, transform_type) };
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let id=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]]; let s=TransformSpaces{world_to_camera:id,camera_to_world:id,object_to_world:None,world_to_object:None}; assert_eq!(svm_node_vector_transform([1.0,2.0,3.0],1,0,2,&s),[1.0,2.0,3.0]); }
}
