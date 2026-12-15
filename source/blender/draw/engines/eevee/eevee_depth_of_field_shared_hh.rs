// Rust mirror of `engines/eevee/eevee_depth_of_field_shared.hh`.
// Host/shader-shared DoF data and bokeh polygon math (CPU-mirror).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/draw/engines/eevee/eevee_depth_of_field_shared.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 118;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// `EEVEE_PI` from eevee_defines.hh (no math libs in shared headers).
pub const EEVEE_PI: f32 = 3.141_592_7;
/// 5% error threshold for fast gather.
pub const DOF_FAST_GATHER_COC_ERROR: f32 = 0.05;
pub const DOF_GATHER_RING_COUNT: i32 = 5;
pub const DOF_DILATE_RING_COUNT: i32 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum CameraType {
    Persp = 0, Ortho = 1, PanoEquirect = 2, PanoEquisolid = 3,
    PanoEquidistant = 4, PanoMirror = 5, PanoEquiangularCubemapFace = 6,
    PanoFisheyeLensPolynomial = 7, PanoCentralCylindrical = 8,
}

/// `DepthOfFieldData` uniform layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DepthOfFieldData {
    /// Render-target size for gather/scatter passes.
    pub extent: [i32; 2],
    /// Pixel size in UV space (1/extent).
    pub texel_size: [f32; 2],
    pub bokeh_anisotropic_scale: [f32; 2],
    pub bokeh_anisotropic_scale_inv: [f32; 2],
    /// Aligns main-target pixels with the filtered mip chain.
    pub gather_uv_fac: [f32; 2],
    pub scatter_coc_threshold: f32,
    pub scatter_color_threshold: f32,
    pub scatter_neighbor_max_color: f32,
    pub scatter_sprite_per_row: i32,
    /// Bokeh shape side count (0 = circle).
    pub bokeh_blades: f32,
    pub bokeh_rotation: f32,
    /// CoC = coc_mul * depth + coc_bias.
    pub coc_mul: f32,
    pub coc_bias: f32,
    /// Min of computed max and user max CoC.
    pub coc_abs_max: f32,
    pub camera_type: CameraType,
    /// Stabilize spatial-filter weights (not an array: alignment).
    pub filter_samples_weight: [f32; 4],
    pub filter_center_weight: f32,
    /// Max scatter sprites per ground.
    pub scatter_max_rect: u32,
    pub pad0: i32,
    pub pad1: i32,
}

impl Default for DepthOfFieldData {
    fn default() -> Self {
        Self { extent: [0, 0], texel_size: [0.0, 0.0],
            bokeh_anisotropic_scale: [1.0, 1.0],
            bokeh_anisotropic_scale_inv: [1.0, 1.0],
            gather_uv_fac: [0.0, 0.0], scatter_coc_threshold: 0.0,
            scatter_color_threshold: 0.0, scatter_neighbor_max_color: 0.0,
            scatter_sprite_per_row: 0, bokeh_blades: 0.0, bokeh_rotation: 0.0,
            coc_mul: 0.0, coc_bias: 0.0, coc_abs_max: 0.0,
            camera_type: CameraType::Persp, filter_samples_weight: [0.0; 4],
            filter_center_weight: 0.0, scatter_max_rect: 0, pad0: 0, pad1: 0 }
    }
}

/// One scatter sprite: color+CoC of the 4 half-res pixels it represents.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScatterRect {
    pub color_and_coc: [[f32; 4]; 4],
    /// Center in half-pixel space.
    pub offset: [f32; 2],
    /// Half extent in half-pixel space.
    pub half_extent: [f32; 2],
}

impl Default for ScatterRect {
    fn default() -> Self {
        Self { color_and_coc: [[0.0; 4]; 4], offset: [0.0, 0.0],
            half_extent: [0.0, 0.0] }
    }
}

/// CoC radius from camera-space depth (negative in front).
pub fn coc_radius_from_camera_depth(dof: &DepthOfFieldData, depth: f32) -> f32 {
    let d = if dof.camera_type != CameraType::Ortho { 1.0 / depth } else { depth };
    dof.coc_mul * d + dof.coc_bias
}

pub fn regular_polygon_side_length(sides_count: f32) -> f32 {
    2.0 * (EEVEE_PI / sides_count).sin()
}

/// Intersection ratio between the radius edge at theta and the polygon
/// edge; first corners start at theta == 0.
pub fn circle_to_polygon_radius(sides_count: f32, theta: f32) -> f32 {
    let side_angle = (2.0 * EEVEE_PI) / sides_count;
    (side_angle * 0.5).cos()
        / (theta - side_angle
            * ((sides_count * theta + EEVEE_PI) / (2.0 * EEVEE_PI)).floor()).cos()
}

/// Remap angle for homogeneous spacing along a polygon edge.
/// Theta expected in [0, 2pi].
pub fn circle_to_polygon_angle(sides_count: f32, theta: f32) -> f32 {
    let side_angle = (2.0 * EEVEE_PI) / sides_count;
    let halfside_angle = side_angle * 0.5;
    let side = (theta / side_angle).floor();
    let adjacent = circle_to_polygon_radius(sides_count, 0.0);
    let local_theta = theta - side * side_angle;
    let ratio = (local_theta - halfside_angle) / halfside_angle;
    let halfside_len = regular_polygon_side_length(sides_count) * 0.5;
    let opposite = ratio * halfside_len;
    let final_local_theta = (opposite / adjacent).atan();
    side * side_angle + final_local_theta
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coc_and_polygon() {
        let mut dof = DepthOfFieldData::default();
        dof.coc_mul = 2.0;
        dof.coc_bias = 0.5;
        // Perspective: depth -2 -> 1/-2 = -0.5 -> -1 + 0.5.
        assert!((coc_radius_from_camera_depth(&dof, -2.0) + 0.5).abs() < 1e-6);
        dof.camera_type = CameraType::Ortho;
        assert!((coc_radius_from_camera_depth(&dof, -2.0) + 3.5).abs() < 1e-6);
        // Hexagon: side length 1; radius at theta 0 is
        // cos(pi / 6) = 0.8660254 (upstream circle_to_polygon_radius:
        // cos(side_angle / 2) / cos(0)).
        assert!((regular_polygon_side_length(6.0) - 1.0).abs() < 1e-6);
        assert!((circle_to_polygon_radius(6.0, 0.0) - 0.866_025_4).abs() < 1e-5);
        // Upstream circle_to_polygon_angle returns
        // side * side_angle + atan(opposite / adjacent), which is
        // negative for theta below the half-side angle (pi / 6):
        // theta 0.3 gives atan(-0.2135211 / 0.8660254) = -0.24173173.
        let a = circle_to_polygon_angle(6.0, 0.3);
        assert!((a + 0.241_731_73).abs() < 1e-6);
    }
}
