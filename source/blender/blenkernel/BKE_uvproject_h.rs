//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_uvproject.h`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Camera/view UV projection helpers.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_uvproject.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";


pub type Mat4 = [[f32; 4]; 4];
#[derive(Clone, Copy, Debug)]
pub struct ProjCameraInfo {
    pub rotmat: Mat4, pub winx: f32, pub winy: f32,
    pub scale_x: f32, pub scale_y: f32,
}
impl ProjCameraInfo {
    pub fn new(rotmat: Mat4, winx: f32, winy: f32) -> Self {
        Self { rotmat, winx, winy, scale_x: 1.0, scale_y: 1.0 }
    }
    pub fn scale(&mut self, scale_x: f32, scale_y: f32) {
        self.scale_x = scale_x; self.scale_y = scale_y;
    }
    pub fn from_camera(&self, source: [f32; 3]) -> [f32; 2] {
        let p = transform_point(&self.rotmat, source);
        let w = if p[2].abs() > f32::EPSILON { -p[2] } else { 1.0 };
        [0.5 + (p[0] / w) * self.scale_x * 0.5,
         0.5 + (p[1] / w) * self.scale_y * 0.5]
    }
}
pub fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [m[0][0]*p[0] + m[1][0]*p[1] + m[2][0]*p[2] + m[3][0],
     m[0][1]*p[0] + m[1][1]*p[1] + m[2][1]*p[2] + m[3][1],
     m[0][2]*p[0] + m[1][2]*p[1] + m[2][2]*p[2] + m[3][2]]
}
pub fn uvproject_from_view(source: [f32; 3], persmat: &Mat4, rotmat: &Mat4,
                           winx: f32, winy: f32) -> [f32; 2] {
    let p = transform_point(rotmat, source);
    let clip = transform_point(persmat, p);
    let _ = (winx, winy);
    [clip[0] * 0.5 + 0.5, clip[1] * 0.5 + 0.5]
}
pub fn uvproject_from_view_ortho(source: [f32; 3], rotmat: &Mat4) -> [f32; 2] {
    let p = transform_point(rotmat, source);
    [p[0] * 0.5 + 0.5, p[1] * 0.5 + 0.5]
}
pub const IDENTITY_MAT4: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
    [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn ortho_projection() {
        assert_eq!(uvproject_from_view_ortho([0.0, 0.0, 0.0], &IDENTITY_MAT4), [0.5, 0.5]);
        let info = ProjCameraInfo::new(IDENTITY_MAT4, 1920.0, 1080.0);
        assert_eq!(info.from_camera([0.0, 0.0, -1.0]), [0.5, 0.5]);
    }
}
