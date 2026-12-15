//! Cycles SVM `wireframe` node/kernel logic.
//! Rust conversion of upstream Cycles `svm/wireframe.h` (kernel logic over
//! stand-in types where device/globals types are not yet ported).
#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/svm/wireframe.h";
pub const ORIGINAL_LINES: u32 = 110;
pub const STATUS: &str = "written-partial: triangle fetch/object transform supplied by caller";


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

/// Wireframe factor for a triangle with vertices `co`, point `p`.
/// `d_p` = (dx, dy) position derivatives, `wi` = incoming direction.
pub fn wireframe(co: [Float3;3], p: Float3, d_p: [Float3;2], wi: Float3,
                 size: f32, pixel_size: bool) -> f32 {
    let mut pixelwidth = 1.0f32;
    if pixel_size {
        let px = len(sub(d_p[0], scale(wi, dot(d_p[0], wi))));
        let py = len(sub(d_p[1], scale(wi, dot(d_p[1], wi))));
        pixelwidth = (px + py) * 0.5;
    }
    pixelwidth *= 0.5 * size;
    pixelwidth *= pixelwidth;
    for i in 0..3 {
        let i2 = if i != 0 { i - 1 } else { 2 };
        let dir = sub(p, co[i]);
        let edge = sub(co[i], co[i2]);
        let crs = cross(edge, dir);
        if dot(crs, crs) < dot(edge, edge) * pixelwidth { return 1.0; }
    }
    0.0
}
/// Node wrapper: bump offset shifts P along derivatives (NODE_BUMP_OFFSET_*
/// exact: CENTER=0, DX=1, DY=2).
pub fn svm_node_wireframe(co: [Float3;3], p_in: Float3, d_p: [Float3;2], wi: Float3,
                          size: f32, use_pixel_size: bool, bump_offset: u8,
                          bump_filter_width: f32) -> f32 {
    let mut p = p_in;
    if bump_offset == 1 { p = add(p, scale(d_p[0], bump_filter_width)); }
    else if bump_offset == 2 { p = add(p, scale(d_p[1], bump_filter_width)); }
    wireframe(co, p, d_p, wi, size, use_pixel_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smoke() { let co=[[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]]; assert_eq!(wireframe(co,[0.01,0.01,0.0],[[0.0;3];2],[0.0,0.0,1.0],0.1,false),1.0); assert_eq!(wireframe(co,[0.3,0.3,0.0],[[0.0;3];2],[0.0,0.0,1.0],0.01,false),0.0); }
}
