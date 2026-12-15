//! Rust mirror of upstream `intern/cycles/scene/pointcloud.h`.
//! Point-cloud geometry declaration: render-as enum, Gaussian-splat
//! defaults, point handle and socket surface.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/pointcloud.h";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written";
pub const NODE_TYPE_NAME: &str = "pointcloud";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }

/// Default gsplat radiance base: half-opaque neutral (alpha 0.5).
pub const DEFAULT_GSPLAT_RADIANCE_BASE: Float4 =
    Float4 { x: 0.0, y: 0.0, z: 0.0, w: 0.5 };
pub const DEFAULT_GSPLAT_SCALE: Float3 =
    Float3 { x: 1e-3, y: 1e-3, z: 1e-3 };
/// Identity quaternion (w last in this record layout x,y,z,w).
pub const DEFAULT_GSPLAT_ROTATION: Float4 =
    Float4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RenderAs { Points = 0, GaussianSplats = 1 }
impl Default for RenderAs {
    fn default() -> Self { Self::Points }
}
pub const RENDER_AS_ENUM: &[(&str, RenderAs)] =
    &[("points", RenderAs::Points), ("gaussian_splats", RenderAs::GaussianSplats)];

/// Socket table: shader int array (empty default), render_as enum.
pub const SOCKETS: &[(&str, &str, &str)] = &[
    ("shader", "Shader", "int[]"),
    ("render_as", "Render As", "points"),
];

/// Primitive type bits used by this geometry (kernel/types.h values).
pub mod primitive {
    pub const NONE: u32 = 0;
    pub const TRIANGLE: u32 = 1 << 0;
    pub const POINT: u32 = 1 << 3;
    pub const GSPLAT: u32 = 1 << 6;
    pub const MOTION: u32 = 1 << 7;
    pub const MOTION_POINT: u32 = POINT | MOTION;
    pub const MOTION_GSPLAT: u32 = GSPLAT | MOTION;
}

/// Point handle: just an index into the attribute arrays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point { pub index: i32 }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub name: String,
    pub shader: Vec<i32>,
    pub render_as: RenderAs,
    pub num_points_stored: usize,
    pub has_gsplat_radiance_base: bool,
    pub has_gsplat_scale: bool,
    pub has_gsplat_rotation: bool,
    pub use_motion_blur: bool,
    pub motion_steps: usize,
}
impl PointCloud {
    pub fn new() -> Self { Self::default() }
    pub fn get_point(&self, i: i32) -> Point { Point { index: i } }
    pub fn num_points(&self) -> usize { self.num_points_stored }
    /// Upstream returns 1 (only position counts as the attribute here).
    pub fn num_attributes(&self) -> usize { 1 }
    pub fn has_motion_blur(&self) -> bool {
        self.use_motion_blur && self.motion_steps > 1
    }
    pub fn primitive_type(&self) -> u32 {
        if self.render_as == RenderAs::GaussianSplats
            && self.has_gsplat_radiance_base && self.has_gsplat_scale
            && self.has_gsplat_rotation {
            if self.has_motion_blur() { primitive::MOTION_GSPLAT }
            else { primitive::GSPLAT }
        } else if self.has_motion_blur() {
            primitive::MOTION_POINT
        } else {
            primitive::POINT
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_primitive_type() {
        assert_eq!(DEFAULT_GSPLAT_RADIANCE_BASE.w, 0.5);
        assert_eq!(DEFAULT_GSPLAT_SCALE.x, 1e-3);
        let mut pc = PointCloud::new();
        assert_eq!(pc.primitive_type(), primitive::POINT);
        pc.render_as = RenderAs::GaussianSplats;
        // Missing gsplat attributes: falls back to points.
        assert_eq!(pc.primitive_type(), primitive::POINT);
        pc.has_gsplat_radiance_base = true;
        pc.has_gsplat_scale = true;
        pc.has_gsplat_rotation = true;
        assert_eq!(pc.primitive_type(), primitive::GSPLAT);
        pc.use_motion_blur = true;
        pc.motion_steps = 3;
        assert_eq!(pc.primitive_type(), primitive::MOTION_GSPLAT);
        assert_eq!(pc.get_point(5).index, 5);
        assert_eq!(pc.num_attributes(), 1);
    }
}
