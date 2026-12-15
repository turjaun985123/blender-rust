//! Conversion of `source/blender/render/hydra/camera.hh`: declaration of
//! the two gf_camera entry points (viewport and camera-object) plus the
//! GfCamera-shaped value type they produce.

pub const ORIGINAL_PATH: &str = "source/blender/render/hydra/camera.hh";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str =
    "written-partial: pxr::GfCamera and depsgraph/view3d types are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection { Perspective, Orthographic }

/// Stand-in for pxr::GfCamera: aperture in tenths of a world unit for
/// ortho, millimetre-like sensor units for perspective, as upstream.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GfCamera {
    pub projection: Projection,
    pub clipping_range: [f32; 2],
    pub focal_length: f32,
    pub horizontal_aperture: f32,
    pub vertical_aperture: f32,
    pub horizontal_aperture_offset: f32,
    pub vertical_aperture_offset: f32,
    /// Row-major 4x4 camera-to-world transform (GfMatrix4d layout).
    pub transform: [[f64; 4]; 4],
    pub focus_distance: f32,
    pub f_stop: f32,
}
impl Default for GfCamera {
    fn default() -> Self {
        GfCamera { projection: Projection::Perspective,
            clipping_range: [0.1, 1000.0], focal_length: 50.0,
            horizontal_aperture: 36.0, vertical_aperture: 24.0,
            horizontal_aperture_offset: 0.0, vertical_aperture_offset: 0.0,
            transform: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                        [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            focus_distance: 0.0, f_stop: 0.0 }
    }
}
impl GfCamera {
    pub fn aspect_ratio(&self) -> f32 {
        if self.vertical_aperture == 0.0 { 1.0 }
        else { self.horizontal_aperture / self.vertical_aperture }
    }
    /// Horizontal field of view in radians (perspective only).
    pub fn horizontal_fov(&self) -> f32 {
        2.0 * (self.horizontal_aperture * 0.5 / self.focal_length.max(1e-6)).atan()
    }
}

/// Render border as (x, y, width, height) fractions of the full frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Border(pub [f32; 4]);
impl Border {
    pub const FULL: Border = Border([0.0, 0.0, 1.0, 1.0]);
    pub fn from_rect(xmin: f32, ymin: f32, xmax: f32, ymax: f32) -> Self {
        Border([xmin, ymin, xmax - xmin, ymax - ymin])
    }
    pub fn pos(&self) -> [f32; 2] { [self.0[0], self.0[1]] }
    pub fn size(&self) -> [f32; 2] { [self.0[2], self.0[3]] }
    pub fn is_full(&self) -> bool { self.0 == [0.0, 0.0, 1.0, 1.0] }
}

/// Inputs the viewport overload gathers from depsgraph/view3d/region.
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewportCameraInput {
    pub region_size: [i32; 2],
    pub view_matrix: [[f32; 4]; 4],
    pub in_camera_view: bool,
    pub has_camera_object: bool,
}
/// Inputs the object overload gathers from a camera object.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectCameraInput {
    pub resolution: [i32; 2],
    pub object_to_world: [[f32; 4]; 4],
    pub is_camera: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn border_math() {
        let b = Border::from_rect(0.25, 0.5, 0.75, 1.0);
        assert_eq!(b.pos(), [0.25, 0.5]);
        assert_eq!(b.size(), [0.5, 0.5]);
        assert!(Border::FULL.is_full());
    }
    #[test]
    fn default_camera_fov() {
        let cam = GfCamera::default();
        assert!((cam.aspect_ratio() - 1.5).abs() < 1e-6);
        assert!(cam.horizontal_fov() > 0.6 && cam.horizontal_fov() < 0.8);
    }
}
