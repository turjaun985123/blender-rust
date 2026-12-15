//! Displacement smoothing/propagation: when displacement is assigned at a
//! lower (reshape/sculpt) level, propagate it to the top level as a
//! smooth subdivided surface, optionally adding back the original
//! high-frequency detail delta. Paint masks propagate as a linearly
//! interpolated delta, clamped to [0, 1].

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/multires_reshape_smooth.cc";
pub const ORIGINAL_LINES: usize = 1158;
pub const STATUS: &str = "written-partial: OpenSubdiv topology-refiner construction and limit evaluation are caller callbacks; linear delta grids, grid-coord interpolation, crease rules, mask propagation and detail-transfer math are implemented";

pub type Vec3 = [f32; 3];
fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn scale(a: Vec3, s: f32) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn grid_size_from_level(level: i32) -> i32 {
    if level <= 0 {
        0
    } else {
        (1 << (level - 1)) + 1
    }
}
/// Resolution of the subdivided mesh at the reshape level.
pub fn reshape_level_resolution(reshape_level: i32) -> i32 {
    (1 << reshape_level) + 1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmoothingType {
    CatmullClark,
    Simple,
    Linear,
}
impl SmoothingType {
    pub fn crease_supported(self) -> bool {
        self == SmoothingType::CatmullClark
    }
    /// Effective crease handed to the topology refiner: linear/simple
    /// treat every base edge as fully sharp (crease 1).
    pub fn effective_crease(self, crease: f32) -> f32 {
        if self.crease_supported() {
            crease
        } else {
            1.0
        }
    }
    pub fn effective_edge_crease(self, cd_edge_crease: &[f32], edge_index: usize) -> f32 {
        if !self.crease_supported() {
            1.0
        } else {
            cd_edge_crease.get(edge_index).copied().unwrap_or(0.0)
        }
    }
}
/// Crease (0..1) to OpenSubdiv sharpness.
pub fn crease_to_sharpness(crease: f32) -> f32 {
    crease * crease * 10.0
}
pub const SHARPNESS_INFINITE: f32 = 10.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridCoord {
    pub grid_index: i32,
    pub u: f32,
    pub v: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PTexCoord {
    pub ptex_face_index: i32,
    pub u: f32,
    pub v: f32,
}

/// Precomputed limit-surface point + tangent frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePoint {
    pub p: Vec3,
    pub tangent_axes: [Vec3; 3],
}
impl Default for SurfacePoint {
    fn default() -> Self {
        Self {
            p: [0.0; 3],
            tangent_axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        }
    }
}

/// Linearly interpolated per-element data (currently just paint mask).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinearGridElement {
    pub mask: f32,
}
impl LinearGridElement {
    pub fn sub(a: Self, b: Self) -> Self {
        Self {
            mask: a.mask - b.mask,
        }
    }
    pub fn interpolate(elements: [Self; 4], weights: [f32; 4]) -> Self {
        Self {
            mask: (0..4).map(|i| elements[i].mask * weights[i]).sum(),
        }
    }
}

/// All linear grids in one flat allocation, indexed by grid.
#[derive(Clone, Debug, Default)]
pub struct LinearGrids {
    pub num_grids: usize,
    pub level: i32,
    pub grid_size: usize,
    pub elements: Vec<LinearGridElement>,
}
impl LinearGrids {
    pub fn allocate(num_grids: usize, level: i32) -> Self {
        let grid_size = grid_size_from_level(level).max(0) as usize;
        Self {
            num_grids,
            level,
            grid_size,
            elements: vec![LinearGridElement::default(); num_grids * grid_size * grid_size],
        }
    }
    fn index(&self, coord: &GridCoord) -> Option<usize> {
        if self.grid_size <= 1 {
            return None;
        }
        let max = (self.grid_size - 1) as f32;
        let x = (coord.u * max).round() as i32;
        let y = (coord.v * max).round() as i32;
        if x < 0 || y < 0 || x as usize >= self.grid_size || y as usize >= self.grid_size {
            return None;
        }
        Some(
            coord.grid_index as usize * self.grid_size * self.grid_size
                + y as usize * self.grid_size
                + x as usize,
        )
    }
    pub fn get(&self, coord: &GridCoord) -> Option<LinearGridElement> {
        self.index(coord).and_then(|i| self.elements.get(i).copied())
    }
    pub fn set(&mut self, coord: &GridCoord, value: LinearGridElement) {
        if let Some(i) = self.index(coord) {
            if let Some(slot) = self.elements.get_mut(i) {
                *slot = value;
            }
        }
    }
}

/// Base-surface grids at top level, one per base corner.
#[derive(Clone, Debug, Default)]
pub struct BaseSurfaceGrids {
    pub num_grids: usize,
    pub grid_size: usize,
    pub points: Vec<SurfacePoint>,
}
impl BaseSurfaceGrids {
    pub fn allocate(num_grids: usize, top_grid_size: usize) -> Self {
        Self {
            num_grids,
            grid_size: top_grid_size,
            points: vec![SurfacePoint::default(); num_grids * top_grid_size * top_grid_size],
        }
    }
    fn index(&self, coord: &GridCoord) -> Option<usize> {
        if self.grid_size <= 1 {
            return None;
        }
        let max = (self.grid_size - 1) as f32;
        let x = (coord.u * max).round() as usize;
        let y = (coord.v * max).round() as usize;
        if x >= self.grid_size || y >= self.grid_size {
            return None;
        }
        Some(coord.grid_index as usize * self.grid_size * self.grid_size + y * self.grid_size + x)
    }
    pub fn read(&self, coord: &GridCoord) -> Option<SurfacePoint> {
        self.index(coord).and_then(|i| self.points.get(i).copied())
    }
    pub fn write(&mut self, coord: &GridCoord, p: Vec3, tangent_axes: [Vec3; 3]) {
        if let Some(i) = self.index(coord) {
            if let Some(slot) = self.points.get_mut(i) {
                *slot = SurfacePoint { p, tangent_axes };
            }
        }
    }
}

pub fn lerp_f(t: f32, a: f32, b: f32) -> f32 {
    a + t * (b - a)
}

/// Bilinear interpolation of the four corner grid coords of a subdiv face
/// at ptex (u, v); corners are ordered (0,0), (1,0), (1,1), (0,1).
pub fn interpolate_grid_coord(face_grid_coords: [GridCoord; 4], u: f32, v: f32) -> GridCoord {
    let u01 = lerp_f(u, face_grid_coords[0].u, face_grid_coords[1].u);
    let u32 = lerp_f(u, face_grid_coords[3].u, face_grid_coords[2].u);
    let v03 = lerp_f(v, face_grid_coords[0].v, face_grid_coords[3].v);
    let v12 = lerp_f(v, face_grid_coords[1].v, face_grid_coords[2].v);
    GridCoord {
        grid_index: face_grid_coords[0].grid_index,
        u: lerp_f(v, u01, u32),
        v: lerp_f(u, v03, v12),
    }
}

/// Geometry vertex of the reshape-level subdiv mesh: every grid
/// coordinate it corresponds to (one for inner verts, several on seams).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vertex {
    pub grid_coords: Vec<GridCoord>,
}
impl Vertex {
    pub fn grid_coord_with_grid_index(&self, grid_index: i32) -> Option<GridCoord> {
        self.grid_coords
            .iter()
            .find(|c| c.grid_index == grid_index)
            .copied()
    }
}

/// Inner grid coordinates of one corner grid at the reshape level
/// (excluding the boundary ring shared with neighbours).
pub fn inner_grid_coords(grid_index: i32, reshape_level: i32) -> Vec<GridCoord> {
    let size = grid_size_from_level(reshape_level);
    if size <= 2 {
        return Vec::new();
    }
    let inv = 1.0 / (size - 1) as f32;
    let mut out = Vec::new();
    for y in 1..size - 1 {
        for x in 1..size - 1 {
            out.push(GridCoord {
                grid_index,
                u: x as f32 * inv,
                v: y as f32 * inv,
            });
        }
    }
    out
}

/// Delta of linear data at a top-level coordinate: bilinear interpolation
/// over the four surrounding reshape-level elements of
/// (final - original).
pub fn linear_delta_interpolate(
    coord: &GridCoord,
    reshape_level: i32,
    orig_mask: &dyn Fn(&GridCoord) -> f32,
    final_mask: &dyn Fn(&GridCoord) -> f32,
) -> LinearGridElement {
    let size = grid_size_from_level(reshape_level);
    if size <= 1 {
        return LinearGridElement::default();
    }
    let size_1 = (size - 1) as f32;
    let inv = 1.0 / size_1;
    let x_f = coord.u * size_1;
    let y_f = coord.v * size_1;
    let x_i = x_f as i32;
    let y_i = y_f as i32;
    let x_n = if x_i == size - 1 { x_i } else { x_i + 1 };
    let y_n = if y_i == size - 1 { y_i } else { y_i + 1 };
    let corners = [(x_i, y_i), (x_n, y_i), (x_n, y_n), (x_i, y_n)];
    let mut elements = [LinearGridElement::default(); 4];
    for (i, &(cx, cy)) in corners.iter().enumerate() {
        let c = GridCoord {
            grid_index: coord.grid_index,
            u: cx as f32 * inv,
            v: cy as f32 * inv,
        };
        elements[i] = LinearGridElement::sub(
            LinearGridElement {
                mask: final_mask(&c),
            },
            LinearGridElement {
                mask: orig_mask(&c),
            },
        );
    }
    let u = x_f - x_i as f32;
    let v = y_f - y_i as f32;
    let weights = [
        (1.0 - u) * (1.0 - v),
        u * (1.0 - v),
        u * v,
        (1.0 - u) * v,
    ];
    LinearGridElement::interpolate(elements, weights)
}

/// Final mask = original mask + propagated delta, clamped to [0, 1].
pub fn propagate_mask_delta(orig_mask: f32, delta: f32) -> f32 {
    (orig_mask + delta).clamp(0.0, 1.0)
}

pub fn transform_direction(axes: &[Vec3; 3], d: Vec3) -> Vec3 {
    add(
        add(scale(axes[0], d[0]), scale(axes[1], d[1])),
        scale(axes[2], d[2]),
    )
}
pub fn inverse_transform_direction(axes: &[Vec3; 3], d: Vec3) -> Vec3 {
    let dot = |a: Vec3| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
    [dot(axes[0]), dot(axes[1]), dot(axes[2])]
}

/// Detail transfer for one top-level element: take the original detail
/// (original top-level point minus original sculpt-level surface point),
/// express it in the original sculpt tangent frame, then re-apply it on
/// the smoothed surface.
pub fn evaluate_higher_position_with_details(
    orig_final_p: Vec3,
    orig_sculpt_point: &SurfacePoint,
    smooth_limit_p: Vec3,
    smooth_tangent_axes: &[Vec3; 3],
) -> Vec3 {
    let detail_delta = sub(orig_final_p, orig_sculpt_point.p);
    let detail_tangent =
        inverse_transform_direction(&orig_sculpt_point.tangent_axes, detail_delta);
    add(
        smooth_limit_p,
        transform_direction(smooth_tangent_axes, detail_tangent),
    )
}

/// Original final point: base limit point + tangent displacement.
pub fn evaluate_final_original_point(
    base_limit_p: Vec3,
    base_tangent_axes: &[Vec3; 3],
    orig_displacement: Vec3,
) -> Vec3 {
    add(
        base_limit_p,
        transform_direction(base_tangent_axes, orig_displacement),
    )
}

/// Entry-point sequencing. Level difference 0 (or no OpenSubdiv) is a
/// no-op. With details, the original surface is evaluated before the
/// final refine; without, only the final surface is.
pub struct SmoothStages<'a> {
    pub geometry_create: &'a mut dyn FnMut(),
    pub evaluate_linear_delta_grids: &'a mut dyn FnMut(),
    pub reshape_subdiv_create: &'a mut dyn FnMut(),
    pub refine_orig_and_evaluate_base_surface: &'a mut dyn FnMut(),
    pub refine_final: &'a mut dyn FnMut(),
    pub evaluate_higher_positions: &'a mut dyn FnMut(bool),
}

pub fn smooth_object_grids(
    top_level: i32,
    reshape_level: i32,
    with_opensubdiv: bool,
    with_details: bool,
    stages: &mut SmoothStages<'_>,
) -> bool {
    if !with_opensubdiv || top_level - reshape_level == 0 {
        return false;
    }
    (stages.geometry_create)();
    (stages.evaluate_linear_delta_grids)();
    (stages.reshape_subdiv_create)();
    if with_details {
        (stages.refine_orig_and_evaluate_base_surface)();
    }
    (stages.refine_final)();
    (stages.evaluate_higher_positions)(with_details);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delta_interpolation_and_clamp() {
        let coord = GridCoord {
            grid_index: 0,
            u: 0.5,
            v: 0.5,
        };
        let delta = linear_delta_interpolate(&coord, 1, &|_| 0.2, &|_| 0.6);
        assert!((delta.mask - 0.4).abs() < 1e-6);
        assert_eq!(propagate_mask_delta(0.9, 0.4), 1.0);
        assert_eq!(propagate_mask_delta(0.1, -0.4), 0.0);
    }
    #[test]
    fn detail_transfer_identity_frames() {
        let orig = SurfacePoint {
            p: [0.0, 0.0, 1.0],
            ..Default::default()
        };
        let out = evaluate_higher_position_with_details(
            [0.0, 0.0, 1.5],
            &orig,
            [10.0, 0.0, 2.0],
            &orig.tangent_axes,
        );
        assert_eq!(out, [10.0, 0.0, 2.5]);
    }
    #[test]
    fn crease_and_interpolate_coord() {
        assert_eq!(SmoothingType::Linear.effective_crease(0.0), 1.0);
        assert_eq!(SmoothingType::CatmullClark.effective_crease(0.5), 0.5);
        let corners = [
            GridCoord { grid_index: 2, u: 0.0, v: 0.0 },
            GridCoord { grid_index: 2, u: 1.0, v: 0.0 },
            GridCoord { grid_index: 2, u: 1.0, v: 1.0 },
            GridCoord { grid_index: 2, u: 0.0, v: 1.0 },
        ];
        let c = interpolate_grid_coord(corners, 0.25, 0.75);
        assert_eq!((c.u, c.v), (0.25, 0.75));
        assert_eq!(reshape_level_resolution(3), 9);
    }
}
