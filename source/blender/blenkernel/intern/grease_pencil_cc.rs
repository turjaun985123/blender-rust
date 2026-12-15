//! Rust port of upstream Blender `source/blender/blenkernel/intern/grease_pencil.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//!
//! The Grease Pencil data-block: drawings (strokes with fill/triangle/
//! plane-normal/texture-matrix caches), the layer tree (layers with frame
//! maps, groups, masks), frame insert/duplicate/remove/move/copy with
//! drawing user counts, layer add/duplicate/remove/reorder, evaluation
//! helpers (invisible-layer removal, radius/tint layer adjustments),
//! bounds, material index handling, point-coordinate access, and the ID
//! lifecycle helpers (init/copy/free/foreach-id, end-frame conversion and
//! user-count initialisation after read).
//!
//! Omissions: DNA/blend file read-write and undo, depsgraph/modifier
//! evaluation, RNA/animation visibility queries (supplied as flags), the
//! CDT/polyfill fill triangulation (single-stroke fan triangulation here;
//! multi-stroke fills with holes/intersections are not reproduced),
//! evaluated-curve interpolation, palette/brush material creation, batch
//! cache callbacks, and working-space colour management. The layer tree is
//! an arena of nodes instead of intrusive linked lists.

use std::collections::{BTreeMap, HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/grease_pencil.cc";
pub const ORIGINAL_LINES: u32 = 5205;
pub const STATUS: &str = "written-partial";

pub const ATTR_RADIUS: &str = "radius";
pub const ATTR_OPACITY: &str = "opacity";
pub const ATTR_VERTEX_COLOR: &str = "vertex_color";
pub const ATTR_FILL_COLOR: &str = "fill_color";
pub const ATTR_POSITION: &str = "position";

pub const GP_FRAME_SELECTED: u32 = 1 << 0;
pub const GP_FRAME_IMPLICIT_HOLD: u32 = 1 << 1;

/// `BKE_grease_pencil_drawing_attribute_required`.
pub fn drawing_attribute_required(name: &str) -> bool {
    name == ATTR_POSITION
}

pub type Vec3 = [f32; 3];
pub type Color = [f32; 4];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn length(v: Vec3) -> f32 {
    dot(v, v).sqrt()
}
fn normalize(v: Vec3) -> Vec3 {
    let len = length(v);
    if len == 0.0 {
        [0.0; 3]
    } else {
        [v[0] / len, v[1] / len, v[2] / len]
    }
}

/// 4x4 matrix, column-major (`float4x4`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat4(pub [[f32; 4]; 4]);

impl Mat4 {
    pub fn identity() -> Self {
        let mut m = [[0.0f32; 4]; 4];
        for i in 0..4 {
            m[i][i] = 1.0;
        }
        Self(m)
    }
    pub fn mul(&self, other: &Mat4) -> Mat4 {
        let mut result = [[0.0f32; 4]; 4];
        for col in 0..4 {
            for row in 0..4 {
                result[col][row] = (0..4).map(|k| self.0[k][row] * other.0[col][k]).sum();
            }
        }
        Mat4(result)
    }
    pub fn transform_point(&self, point: Vec3) -> Vec3 {
        [
            self.0[0][0] * point[0] + self.0[1][0] * point[1] + self.0[2][0] * point[2]
                + self.0[3][0],
            self.0[0][1] * point[0] + self.0[1][1] * point[1] + self.0[2][1] * point[2]
                + self.0[3][1],
            self.0[0][2] * point[0] + self.0[1][2] * point[1] + self.0[2][2] * point[2]
                + self.0[3][2],
        ]
    }
    /// `math::from_loc_rot_scale` with XYZ Euler rotation.
    pub fn from_loc_rot_scale(translation: Vec3, rotation: Vec3, scale: Vec3) -> Mat4 {
        let (sx, cx) = rotation[0].sin_cos();
        let (sy, cy) = rotation[1].sin_cos();
        let (sz, cz) = rotation[2].sin_cos();
        // R = Rz * Ry * Rx, columns scaled.
        let r = [
            [cy * cz, cy * sz, -sy],
            [cz * sx * sy - cx * sz, cx * cz + sx * sy * sz, cy * sx],
            [cx * cz * sy + sx * sz, cx * sy * sz - cz * sx, cx * cy],
        ];
        let mut m = Mat4::identity();
        for col in 0..3 {
            for row in 0..3 {
                m.0[col][row] = r[col][row] * scale[col];
            }
        }
        m.0[3] = [translation[0], translation[1], translation[2], 1.0];
        m
    }
    /// Inverse for affine matrices; identity if singular.
    pub fn inverted(&self) -> Mat4 {
        let a = [
            [self.0[0][0], self.0[1][0], self.0[2][0]],
            [self.0[0][1], self.0[1][1], self.0[2][1]],
            [self.0[0][2], self.0[1][2], self.0[2][2]],
        ];
        let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
        if det == 0.0 {
            return Mat4::identity();
        }
        let inv_det = 1.0 / det;
        let inv = [
            [
                (a[1][1] * a[2][2] - a[1][2] * a[2][1]) * inv_det,
                (a[0][2] * a[2][1] - a[0][1] * a[2][2]) * inv_det,
                (a[0][1] * a[1][2] - a[0][2] * a[1][1]) * inv_det,
            ],
            [
                (a[1][2] * a[2][0] - a[1][0] * a[2][2]) * inv_det,
                (a[0][0] * a[2][2] - a[0][2] * a[2][0]) * inv_det,
                (a[0][2] * a[1][0] - a[0][0] * a[1][2]) * inv_det,
            ],
            [
                (a[1][0] * a[2][1] - a[1][1] * a[2][0]) * inv_det,
                (a[0][1] * a[2][0] - a[0][0] * a[2][1]) * inv_det,
                (a[0][0] * a[1][1] - a[0][1] * a[1][0]) * inv_det,
            ],
        ];
        let t = [self.0[3][0], self.0[3][1], self.0[3][2]];
        let mut result = Mat4::identity();
        for col in 0..3 {
            for row in 0..3 {
                result.0[col][row] = inv[row][col];
            }
        }
        for row in 0..3 {
            result.0[3][row] = -(inv[row][0] * t[0] + inv[row][1] * t[1] + inv[row][2] * t[2]);
        }
        result
    }
}

impl Default for Mat4 {
    fn default() -> Self {
        Self::identity()
    }
}

/// Axis-aligned bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn merge(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
        match (a, b) {
            (None, other) => other,
            (other, None) => other,
            (Some(a), Some(b)) => Some(Bounds {
                min: [
                    a.min[0].min(b.min[0]),
                    a.min[1].min(b.min[1]),
                    a.min[2].min(b.min[2]),
                ],
                max: [
                    a.max[0].max(b.max[0]),
                    a.max[1].max(b.max[1]),
                    a.max[2].max(b.max[2]),
                ],
            }),
        }
    }
    pub fn pad(&mut self, amount: f32) {
        for i in 0..3 {
            self.min[i] -= amount;
            self.max[i] += amount;
        }
    }
    pub fn from_points(points: &[Vec3], radii: Option<&[f32]>) -> Option<Bounds> {
        if points.is_empty() {
            return None;
        }
        let mut bounds = Bounds {
            min: [f32::INFINITY; 3],
            max: [f32::NEG_INFINITY; 3],
        };
        for (i, point) in points.iter().enumerate() {
            let radius = radii.and_then(|r| r.get(i)).copied().unwrap_or(0.0);
            for axis in 0..3 {
                bounds.min[axis] = bounds.min[axis].min(point[axis] - radius);
                bounds.max[axis] = bounds.max[axis].max(point[axis] + radius);
            }
        }
        Some(bounds)
    }
}

/// Curve types (`CurveType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType {
    Poly,
    Bezier,
    CatmullRom,
    Nurbs,
}

/// Strokes geometry (`CurvesGeometry` subset used by drawings).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strokes {
    pub positions: Vec<Vec3>,
    /// Point offsets per curve, length `curves_num + 1`.
    pub offsets: Vec<usize>,
    pub curve_types: Vec<CurveType>,
    pub cyclic: Vec<bool>,
    pub radii: Vec<f32>,
    pub opacities: Vec<f32>,
    pub vertex_colors: Vec<Color>,
    pub fill_colors: Vec<Color>,
    /// Per-curve material index.
    pub material_indices: Vec<i32>,
    /// Per-curve fill id; curves sharing an id form one fill.
    pub fill_ids: Vec<i32>,
    /// Per-curve UV transform inputs for texture matrices.
    pub uv_rotations: Vec<f32>,
    pub uv_translations: Vec<[f32; 2]>,
    pub uv_scales: Vec<[f32; 2]>,
}

impl Strokes {
    pub fn new() -> Self {
        Self {
            offsets: vec![0],
            ..Self::default()
        }
    }
    pub fn curves_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    pub fn points_num(&self) -> usize {
        self.positions.len()
    }
    pub fn is_empty(&self) -> bool {
        self.curves_num() == 0
    }
    pub fn points_of_curve(&self, curve: usize) -> std::ops::Range<usize> {
        let start = self.offsets.get(curve).copied().unwrap_or(0);
        let end = self
            .offsets
            .get(curve + 1)
            .copied()
            .unwrap_or(self.positions.len());
        start..end
    }
    /// Append a stroke; per-point attributes are filled with defaults when
    /// the supplied slices are shorter than the point count.
    pub fn add_stroke(&mut self, points: &[Vec3], curve_type: CurveType, cyclic: bool) {
        if self.offsets.is_empty() {
            self.offsets.push(0);
        }
        self.positions.extend_from_slice(points);
        self.radii.resize(self.positions.len(), 0.01);
        self.opacities.resize(self.positions.len(), 1.0);
        self.vertex_colors.resize(self.positions.len(), [0.0, 0.0, 0.0, 1.0]);
        self.fill_colors.resize(self.positions.len(), [0.0; 4]);
        self.offsets.push(self.positions.len());
        self.curve_types.push(curve_type);
        self.cyclic.push(cyclic);
        self.material_indices.push(0);
        self.fill_ids.push(0);
        self.uv_rotations.push(0.0);
        self.uv_translations.push([0.0; 2]);
        self.uv_scales.push([1.0; 2]);
    }
    pub fn bounds_min_max(&self, use_radius: bool) -> Option<Bounds> {
        Bounds::from_points(
            &self.positions,
            if use_radius { Some(&self.radii) } else { None },
        )
    }
    pub fn material_index_max(&self) -> Option<i32> {
        self.material_indices.iter().copied().max()
    }
    pub fn is_single_type(&self, curve_type: CurveType) -> bool {
        self.curve_types.iter().all(|t| *t == curve_type)
    }
    fn count_memory(&self) -> usize {
        self.positions.len() * 12 + self.curves_num() * 32
    }
}

/// Grouped span: offsets + flat data (`GroupedSpan<T>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grouped<T> {
    pub offsets: Vec<usize>,
    pub data: Vec<T>,
}

impl<T> Grouped<T> {
    pub fn groups_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    pub fn group(&self, index: usize) -> &[T] {
        let start = self.offsets.get(index).copied().unwrap_or(0);
        let end = self.offsets.get(index + 1).copied().unwrap_or(self.data.len());
        &self.data[start..end]
    }
}

/// A drawing (`greasepencil::Drawing`) with its runtime caches.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    pub strokes: Strokes,
    pub user_count: i32,
    pub fake_user: bool,
    fill_cache: Option<Option<Grouped<usize>>>,
    triangle_cache: Option<Option<(Grouped<[i32; 3]>, Grouped<Vec3>)>>,
    plane_normals_cache: Option<Vec<Vec3>>,
    texture_matrices_cache: Option<Vec<[[f32; 2]; 4]>>,
}

impl Drawing {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add_user(&mut self) {
        self.user_count += 1;
    }
    pub fn remove_user(&mut self) {
        self.user_count -= 1;
    }
    pub fn has_users(&self) -> bool {
        self.user_count > 0
    }

    /// `fills()`: curves grouped by fill id (id 0 = single-curve shape).
    pub fn fills(&mut self) -> Option<&Grouped<usize>> {
        if self.fill_cache.is_none() {
            self.fill_cache = Some(fill_cache_from_fill_ids(&self.strokes.fill_ids));
        }
        self.fill_cache.as_ref().and_then(|cache| cache.as_ref())
    }

    /// `triangles()` + `intersection_points()`. Single-stroke fills are
    /// fan-triangulated; multi-stroke fills fan each stroke (the CDT
    /// hole/intersection handling is omitted, so no intersection points).
    pub fn triangles(&mut self) -> Option<&Grouped<[i32; 3]>> {
        self.ensure_triangle_cache();
        self.triangle_cache
            .as_ref()
            .and_then(|cache| cache.as_ref())
            .map(|(triangles, _)| triangles)
    }
    pub fn intersection_points(&mut self) -> Grouped<Vec3> {
        self.ensure_triangle_cache();
        match self.triangle_cache.as_ref().and_then(|c| c.as_ref()) {
            Some((_, points)) => points.clone(),
            None => Grouped::default(),
        }
    }

    fn ensure_triangle_cache(&mut self) {
        if self.triangle_cache.is_some() {
            return;
        }
        let fills = self.fills().cloned();
        self.triangle_cache = Some(fills.map(|fills| {
            let mut triangles = Grouped {
                offsets: vec![0],
                data: Vec::new(),
            };
            for fill_index in 0..fills.groups_num() {
                for &curve in fills.group(fill_index) {
                    let points = self.strokes.points_of_curve(curve);
                    if points.len() < 3 {
                        continue;
                    }
                    for i in 1..points.len() - 1 {
                        triangles.data.push([
                            points.start as i32,
                            (points.start + i) as i32,
                            (points.start + i + 1) as i32,
                        ]);
                    }
                }
                triangles.offsets.push(triangles.data.len());
            }
            let intersection = Grouped {
                offsets: vec![0; fills.groups_num() + 1],
                data: Vec::new(),
            };
            (triangles, intersection)
        }));
    }

    /// `curve_plane_normals()` (Newell's method).
    pub fn curve_plane_normals(&mut self) -> &[Vec3] {
        if self.plane_normals_cache.is_none() {
            let mut normals = Vec::with_capacity(self.strokes.curves_num());
            for curve in 0..self.strokes.curves_num() {
                normals.push(curve_plane_normal(
                    &self.strokes.positions,
                    self.strokes.points_of_curve(curve),
                ));
            }
            self.plane_normals_cache = Some(normals);
        }
        self.plane_normals_cache.as_deref().unwrap_or(&[])
    }

    /// `texture_matrices()`: per-curve 4x2 matrices (columns of 2).
    pub fn texture_matrices(&mut self) -> &[[[f32; 2]; 4]] {
        if self.texture_matrices_cache.is_none() {
            let normals = self.curve_plane_normals().to_vec();
            let mut matrices = Vec::with_capacity(self.strokes.curves_num());
            for curve in 0..self.strokes.curves_num() {
                let points = self.strokes.points_of_curve(curve);
                let local = get_local_to_stroke_matrix(
                    &self.strokes.positions[points],
                    normals.get(curve).copied().unwrap_or([0.0, 0.0, 1.0]),
                );
                let texture = get_stroke_to_texture_matrix(
                    self.strokes.uv_rotations.get(curve).copied().unwrap_or(0.0),
                    self.strokes
                        .uv_translations
                        .get(curve)
                        .copied()
                        .unwrap_or([0.0; 2]),
                    self.strokes.uv_scales.get(curve).copied().unwrap_or([1.0; 2]),
                );
                matrices.push(combine_texture_matrix(&local, &texture));
            }
            self.texture_matrices_cache = Some(matrices);
        }
        self.texture_matrices_cache.as_deref().unwrap_or(&[])
    }

    /// `set_texture_matrices` for the selected curves.
    pub fn set_texture_matrices(
        &mut self,
        matrices: &[[[f32; 2]; 4]],
        selection: &[bool],
    ) {
        let curves_num = self.strokes.curves_num();
        let mut cache = self
            .texture_matrices_cache
            .take()
            .unwrap_or_else(|| vec![identity_4x2(); curves_num]);
        cache.resize(curves_num, identity_4x2());
        for (i, matrix) in matrices.iter().enumerate() {
            if selection.get(i).copied().unwrap_or(false) && i < cache.len() {
                cache[i] = *matrix;
            }
        }
        self.texture_matrices_cache = Some(cache);
    }

    pub fn radii(&self) -> &[f32] {
        &self.strokes.radii
    }
    pub fn radii_for_write(&mut self) -> &mut [f32] {
        &mut self.strokes.radii
    }
    pub fn opacities(&self) -> &[f32] {
        &self.strokes.opacities
    }
    pub fn opacities_for_write(&mut self) -> &mut [f32] {
        &mut self.strokes.opacities
    }
    pub fn vertex_colors(&self) -> &[Color] {
        &self.strokes.vertex_colors
    }
    pub fn vertex_colors_for_write(&mut self) -> &mut [Color] {
        &mut self.strokes.vertex_colors
    }
    pub fn fill_colors(&self) -> &[Color] {
        &self.strokes.fill_colors
    }
    pub fn fill_colors_for_write(&mut self) -> &mut [Color] {
        &mut self.strokes.fill_colors
    }

    pub fn tag_texture_matrices_changed(&mut self) {
        self.texture_matrices_cache = None;
    }
    pub fn tag_triangles_changed(&mut self) {
        self.triangle_cache = None;
    }
    pub fn tag_fills_changed(&mut self) {
        self.fill_cache = None;
        self.triangle_cache = None;
    }
    /// `tag_positions_changed` (all curves).
    pub fn tag_positions_changed(&mut self) {
        self.plane_normals_cache = None;
        self.triangle_cache = None;
        self.texture_matrices_cache = None;
    }
    /// `tag_positions_changed(changed_curves)`: recompute affected caches;
    /// this model invalidates and lazily rebuilds.
    pub fn tag_positions_changed_curves(&mut self, _changed_curves: &[bool]) {
        self.tag_positions_changed();
    }
    pub fn tag_topology_changed(&mut self) {
        self.tag_fills_changed();
        self.tag_positions_changed();
    }
    pub fn tag_topology_changed_curves(&mut self, _changed_curves: &[bool]) {
        self.tag_topology_changed();
    }
}

fn identity_4x2() -> [[f32; 2]; 4] {
    [[1.0, 0.0], [0.0, 1.0], [0.0, 0.0], [0.0, 0.0]]
}

/// `fill_cache_from_fill_ids`: group curve indices by fill id, in order of
/// first appearance; negative ids mean no fill.
pub fn fill_cache_from_fill_ids(fill_ids: &[i32]) -> Option<Grouped<usize>> {
    if fill_ids.is_empty() {
        return None;
    }
    // Curves with fill id 0 are single-curve shapes; nonzero ids group.
    let mut order: Vec<i32> = Vec::new();
    let mut groups: HashMap<i32, Vec<usize>> = HashMap::new();
    let mut grouped = Grouped {
        offsets: vec![0],
        data: Vec::new(),
    };
    for (curve, &fill_id) in fill_ids.iter().enumerate() {
        if fill_id == 0 {
            grouped.data.push(curve);
            grouped.offsets.push(grouped.data.len());
        } else {
            if !groups.contains_key(&fill_id) {
                order.push(fill_id);
            }
            groups.entry(fill_id).or_default().push(curve);
        }
    }
    for fill_id in order {
        grouped.data.extend_from_slice(&groups[&fill_id]);
        grouped.offsets.push(grouped.data.len());
    }
    Some(grouped)
}

/// Newell plane normal for one curve, with the degenerate-line fallback.
pub fn curve_plane_normal(positions: &[Vec3], points: std::ops::Range<usize>) -> Vec3 {
    if points.len() < 2 {
        return [1.0, 0.0, 0.0];
    }
    let mut normal = [0.0f32; 3];
    let first = positions[points.start];
    let mut prev = positions[points.end - 1];
    let mut max_extent_sq = 0.0f32;
    for i in points.clone() {
        let curr = positions[i];
        // add_newell_cross_v3_v3v3
        normal[0] += (prev[1] - curr[1]) * (prev[2] + curr[2]);
        normal[1] += (prev[2] - curr[2]) * (prev[0] + curr[0]);
        normal[2] += (prev[0] - curr[0]) * (prev[1] + curr[1]);
        let extent = sub(curr, first);
        max_extent_sq = max_extent_sq.max(dot(extent, extent));
        prev = curr;
    }
    let len = length(normal);
    let normalized = normalize(normal);
    if len < f32::EPSILON * (points.len() as f32 * max_extent_sq).max(1.0) {
        for i in points.start..points.end.saturating_sub(1) {
            let segment = sub(positions[i], positions[i + 1]);
            if dot(segment, segment) != 0.0 {
                return normalize([segment[1], -segment[0], 0.0]);
            }
        }
        return normalized;
    }
    normalized
}

/// `get_local_to_stroke_matrix`: 4 columns of 2 (rows are the local axes).
pub fn get_local_to_stroke_matrix(positions: &[Vec3], normal: Vec3) -> [[f32; 2]; 4] {
    if positions.len() <= 2 {
        return identity_4x2();
    }
    let point_0 = positions[0];
    let point_1 = positions[1];
    let local_x = normalize(sub(point_1, point_0));
    let local_y = normalize(cross(normal, local_x));
    if dot(local_x, local_x) == 0.0 || dot(local_y, local_y) == 0.0 {
        return identity_4x2();
    }
    [
        [local_x[0], local_y[0]],
        [local_x[1], local_y[1]],
        [local_x[2], local_y[2]],
        [-dot(point_0, local_x), -dot(point_0, local_y)],
    ]
}

/// `get_stroke_to_texture_matrix`: 3 columns of 2 (scale, rotate, translate).
pub fn get_stroke_to_texture_matrix(
    uv_rotation: f32,
    uv_translation: [f32; 2],
    uv_scale: [f32; 2],
) -> [[f32; 2]; 3] {
    let safe_rcp = |v: f32| if v == 0.0 { 0.0 } else { 1.0 / v };
    let scale_inv = [safe_rcp(uv_scale[0]), safe_rcp(uv_scale[1])];
    let (s, c) = uv_rotation.sin_cos();
    // rot * scale, then translation added to the third column.
    [
        [c * scale_inv[0], s * scale_inv[0]],
        [-s * scale_inv[1], c * scale_inv[1]],
        uv_translation,
    ]
}

/// Combine local-to-stroke (4x2) with stroke-to-texture (3x2) the way
/// `Drawing::texture_matrices` does via the expanded 4x3 form.
fn combine_texture_matrix(local: &[[f32; 2]; 4], texture: &[[f32; 2]; 3]) -> [[f32; 2]; 4] {
    // Point p (3D) -> stroke (2D) -> texture (2D):
    // tex = texture * [stroke, 1], stroke_i = sum_j local[j][i] * p_j + local[3][i]
    let mut result = [[0.0f32; 2]; 4];
    for col in 0..3 {
        for row in 0..2 {
            result[col][row] =
                texture[0][row] * local[col][0] + texture[1][row] * local[col][1];
        }
    }
    for row in 0..2 {
        result[3][row] = texture[0][row] * local[3][0]
            + texture[1][row] * local[3][1]
            + texture[2][row];
    }
    result
}

/// `expand_4x2_mat`.
pub fn expand_4x2_mat(stroke_mat: &[[f32; 2]; 4]) -> [[f32; 3]; 4] {
    let mut result = [[0.0f32; 3]; 4];
    for col in 0..4 {
        result[col][0] = stroke_mat[col][0];
        result[col][1] = stroke_mat[col][1];
    }
    result[2][2] = 0.0;
    result[3][2] = 1.0;
    result
}

/// A drawing slot: owned drawing or a reference to another data-block.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawingBase {
    Drawing(Drawing),
    Reference { id_name: String },
    Unknown,
}

impl DrawingBase {
    pub fn is_drawing(&self) -> bool {
        matches!(self, DrawingBase::Drawing(_))
    }
    pub fn as_drawing(&self) -> Option<&Drawing> {
        match self {
            DrawingBase::Drawing(drawing) => Some(drawing),
            _ => None,
        }
    }
    pub fn as_drawing_mut(&mut self) -> Option<&mut Drawing> {
        match self {
            DrawingBase::Drawing(drawing) => Some(drawing),
            _ => None,
        }
    }
}

/// One keyframe (`GreasePencilFrame`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub drawing_index: i32,
    pub flag: u32,
    pub keyframe_type: i8,
}

impl Default for Frame {
    fn default() -> Self {
        Self {
            drawing_index: 0,
            flag: 0,
            keyframe_type: 0,
        }
    }
}

impl Frame {
    pub fn end() -> Self {
        Self {
            drawing_index: -1,
            flag: 0,
            keyframe_type: 0,
        }
    }
    pub fn is_end(&self) -> bool {
        self.drawing_index == -1
    }
    pub fn is_implicit_hold(&self) -> bool {
        self.flag & GP_FRAME_IMPLICIT_HOLD != 0
    }
}

/// Layer mask (`LayerMask`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerMask {
    pub name: String,
    pub invert: bool,
    pub hide: bool,
}

impl LayerMask {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            invert: false,
            hide: false,
        }
    }
}

/// Blend modes (`GP_LAYER_BLEND_*` subset).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerBlendMode {
    #[default]
    None,
    Add,
    Subtract,
    Multiply,
    Divide,
    HardLight,
}

/// A layer (`greasepencil::Layer`).
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub frames: BTreeMap<i32, Frame>,
    pub masks: Vec<LayerMask>,
    pub active_mask_index: usize,
    pub blend_mode: LayerBlendMode,
    pub opacity: f32,
    pub parent_object: Option<String>,
    pub parent_bone_name: String,
    pub parent_inverse: Mat4,
    pub translation: Vec3,
    pub rotation: Vec3,
    pub scale: Vec3,
    pub view_layer_name: String,
    pub hide: bool,
    pub locked: bool,
    pub select: bool,
    pub orig_layer_index: i32,
    pub is_visibility_animated: bool,
    pub frames_dirty: bool,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            frames: BTreeMap::new(),
            masks: Vec::new(),
            active_mask_index: 0,
            blend_mode: LayerBlendMode::None,
            opacity: 1.0,
            parent_object: None,
            parent_bone_name: String::new(),
            parent_inverse: Mat4::identity(),
            translation: [0.0; 3],
            rotation: [0.0; 3],
            scale: [1.0; 3],
            view_layer_name: String::new(),
            hide: false,
            locked: false,
            select: false,
            orig_layer_index: -1,
            is_visibility_animated: false,
            frames_dirty: false,
        }
    }
}

impl Layer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn is_visible(&self) -> bool {
        !self.hide
    }
    pub fn is_locked(&self) -> bool {
        self.locked
    }
    pub fn is_editable(&self) -> bool {
        !self.hide && !self.locked
    }
    pub fn tag_frames_map_changed(&mut self) {
        self.frames_dirty = true;
    }
    pub fn tag_frames_map_keys_changed(&mut self) {
        self.tag_frames_map_changed();
    }

    fn remove_leading_end_frames(&mut self, from_key: i32) {
        let keys: Vec<i32> = self
            .frames
            .keys()
            .copied()
            .filter(|key| *key >= from_key)
            .collect();
        for key in keys {
            if self.frames.get(&key).map(|f| f.is_end()).unwrap_or(false) {
                self.frames.remove(&key);
                self.tag_frames_map_keys_changed();
            } else {
                break;
            }
        }
    }

    fn add_frame_internal(&mut self, frame_number: i32) -> Option<&mut Frame> {
        match self.frames.get(&frame_number) {
            None => {
                self.frames.insert(frame_number, Frame::default());
                self.tag_frames_map_keys_changed();
                self.frames.get_mut(&frame_number)
            }
            Some(frame) if frame.is_end() => {
                self.frames.insert(frame_number, Frame::default());
                self.tag_frames_map_changed();
                self.frames.get_mut(&frame_number)
            }
            Some(_) => None,
        }
    }

    /// `Layer::add_frame(key, duration)`; duration is forced to 0 upstream,
    /// making the frame an implicit hold.
    pub fn add_frame(&mut self, key: i32) -> Option<&mut Frame> {
        if self.add_frame_internal(key).is_none() {
            return None;
        }
        let next_key = self.frames.keys().copied().find(|k| *k > key);
        if let Some(next) = next_key {
            self.remove_leading_end_frames(next);
        }
        let frame = self.frames.get_mut(&key)?;
        frame.flag |= GP_FRAME_IMPLICIT_HOLD;
        Some(frame)
    }

    /// `Layer::remove_frame`.
    pub fn remove_frame(&mut self, key: i32) -> bool {
        if !self.frames.contains_key(&key) {
            return false;
        }
        if self.frames.len() == 1 {
            self.frames.remove(&key);
            self.tag_frames_map_keys_changed();
            return true;
        }
        if let Some(next) = self.frames.keys().copied().find(|k| *k > key) {
            self.remove_leading_end_frames(next);
        }
        self.frames.remove(&key);
        self.tag_frames_map_keys_changed();
        true
    }

    pub fn sorted_keys(&self) -> Vec<i32> {
        self.frames.keys().copied().collect()
    }

    /// Index into sorted keys of the frame active at `frame_number`.
    pub fn sorted_keys_index_at(&self, frame_number: i32) -> i32 {
        match self.frame_key_at(frame_number) {
            None => -1,
            Some(key) => self
                .frames
                .keys()
                .position(|k| *k == key)
                .map(|i| i as i32)
                .unwrap_or(-1),
        }
    }

    pub fn frame_key_at(&self, frame_number: i32) -> Option<i32> {
        self.frames
            .keys()
            .copied()
            .filter(|key| *key <= frame_number)
            .last()
    }

    pub fn start_frame_at(&self, frame_number: i32) -> Option<i32> {
        let key = self.frame_key_at(frame_number)?;
        if self.frames.get(&key).map(|f| f.is_end()).unwrap_or(true) {
            None
        } else {
            Some(key)
        }
    }

    pub fn frame_at(&self, frame_number: i32) -> Option<&Frame> {
        let frame = match self.frames.get(&frame_number) {
            Some(frame) => Some(frame),
            None => self
                .frame_key_at(frame_number)
                .and_then(|key| self.frames.get(&key)),
        }?;
        if frame.is_end() {
            None
        } else {
            Some(frame)
        }
    }

    pub fn frame_at_mut(&mut self, frame_number: i32) -> Option<&mut Frame> {
        let key = if self.frames.contains_key(&frame_number) {
            frame_number
        } else {
            self.frame_key_at(frame_number)?
        };
        let frame = self.frames.get_mut(&key)?;
        if frame.is_end() {
            None
        } else {
            Some(frame)
        }
    }

    pub fn drawing_index_at(&self, frame_number: i32) -> i32 {
        self.frame_at(frame_number)
            .map(|frame| frame.drawing_index)
            .unwrap_or(-1)
    }

    pub fn has_drawing_at(&self, frame_number: i32) -> bool {
        self.frame_at(frame_number).is_some()
    }

    pub fn get_frame_duration_at(&self, frame_number: i32) -> i32 {
        let Some(key) = self.frame_key_at(frame_number) else {
            return -1;
        };
        let frame = &self.frames[&key];
        if frame.is_implicit_hold() {
            return 0;
        }
        if frame.is_end() {
            return -1;
        }
        match self.frames.keys().copied().find(|k| *k > key) {
            None => 0,
            Some(next) => (next - key).abs(),
        }
    }

    /// `prepare_for_dna_write`: sorted key/value arrays when dirty.
    pub fn prepare_for_dna_write(&mut self) -> Option<(Vec<i32>, Vec<Frame>)> {
        if !self.frames_dirty {
            return None;
        }
        self.frames_dirty = false;
        Some((
            self.frames.keys().copied().collect(),
            self.frames.values().copied().collect(),
        ))
    }

    /// `update_from_dna_read`.
    pub fn update_from_dna_read(&mut self, keys: &[i32], values: &[Frame]) {
        self.frames.clear();
        for (key, value) in keys.iter().zip(values.iter()) {
            self.frames.insert(*key, *value);
        }
    }

    pub fn local_transform(&self) -> Mat4 {
        Mat4::from_loc_rot_scale(self.translation, self.rotation, self.scale)
    }

    /// `set_local_transform` (translation/scale extracted; rotation kept
    /// when the matrix is a pure translation/scale, else approximated by
    /// column lengths only — full Euler extraction is omitted).
    pub fn set_local_transform(&mut self, transform: &Mat4) {
        self.translation = [transform.0[3][0], transform.0[3][1], transform.0[3][2]];
        for col in 0..3 {
            self.scale[col] = length([
                transform.0[col][0],
                transform.0[col][1],
                transform.0[col][2],
            ]);
        }
    }

    pub fn parent_inverse(&self) -> Mat4 {
        self.parent_inverse
    }

    /// `to_world_space` with the object's world matrix supplied.
    pub fn to_world_space(&self, object_to_world: &Mat4, parent_to_world: Option<&Mat4>) -> Mat4 {
        match parent_to_world {
            None => object_to_world.mul(&self.local_transform()),
            Some(parent) => parent
                .mul(&self.parent_inverse())
                .mul(&self.local_transform()),
        }
    }

    /// `to_object_space`.
    pub fn to_object_space(
        &self,
        world_to_object: &Mat4,
        parent_to_world: Option<&Mat4>,
    ) -> Mat4 {
        match parent_to_world {
            None => self.local_transform(),
            Some(parent) => world_to_object
                .mul(parent)
                .mul(&self.parent_inverse())
                .mul(&self.local_transform()),
        }
    }

    pub fn set_parent_bone_name(&mut self, name: &str) {
        self.parent_bone_name = name.to_string();
    }
    pub fn set_view_layer_name(&mut self, name: &str) {
        self.view_layer_name = name.to_string();
    }
}

/// A layer group (`greasepencil::LayerGroup`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerGroup {
    pub children: Vec<usize>,
    pub color_tag: i32,
    pub expanded: bool,
    pub hide: bool,
    pub is_visibility_animated: bool,
}

impl LayerGroup {
    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }
    pub fn is_expanded(&self) -> bool {
        self.expanded
    }
    pub fn set_expanded(&mut self, expanded: bool) {
        self.expanded = expanded;
    }
}

/// Node payload in the layer tree arena.
#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Layer(Layer),
    Group(LayerGroup),
}

/// One tree node (`greasepencil::TreeNode`).
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    pub name: String,
    pub color: Color,
    pub parent: Option<usize>,
    pub kind: NodeKind,
}

impl TreeNode {
    pub fn is_layer(&self) -> bool {
        matches!(self.kind, NodeKind::Layer(_))
    }
    pub fn is_group(&self) -> bool {
        matches!(self.kind, NodeKind::Group(_))
    }
    pub fn as_layer(&self) -> Option<&Layer> {
        match &self.kind {
            NodeKind::Layer(layer) => Some(layer),
            _ => None,
        }
    }
    pub fn as_layer_mut(&mut self) -> Option<&mut Layer> {
        match &mut self.kind {
            NodeKind::Layer(layer) => Some(layer),
            _ => None,
        }
    }
    pub fn as_group(&self) -> Option<&LayerGroup> {
        match &self.kind {
            NodeKind::Group(group) => Some(group),
            _ => None,
        }
    }
    pub fn as_group_mut(&mut self) -> Option<&mut LayerGroup> {
        match &mut self.kind {
            NodeKind::Group(group) => Some(group),
            _ => None,
        }
    }
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_string();
    }
}

/// Onion-skinning colours (working-space colour callback targets).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OnionSkinning {
    pub color_before: Color,
    pub color_after: Color,
}

/// The Grease Pencil data-block.
#[derive(Clone, Debug, PartialEq)]
pub struct GreasePencil {
    pub name: String,
    pub drawings: Vec<DrawingBase>,
    /// Layer tree arena; node 0 is the root group.
    pub nodes: Vec<Option<TreeNode>>,
    pub active_node: Option<usize>,
    /// Material slots (`material_array`), by name.
    pub materials: Vec<Option<String>>,
    pub vertex_group_names: Vec<String>,
    /// Layer-domain attribute values used by evaluation adjustments.
    pub layer_radius_offsets: Option<Vec<f32>>,
    pub layer_tint_colors: Option<Vec<Color>>,
    pub onion_skinning: OnionSkinning,
    pub eval_frame: i32,
}

impl Default for GreasePencil {
    fn default() -> Self {
        Self::new("")
    }
}

impl GreasePencil {
    /// `grease_pencil_init_data`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            drawings: Vec::new(),
            nodes: vec![Some(TreeNode {
                name: String::new(),
                color: [0.0; 4],
                parent: None,
                kind: NodeKind::Group(LayerGroup {
                    expanded: true,
                    ..LayerGroup::default()
                }),
            })],
            active_node: None,
            materials: Vec::new(),
            vertex_group_names: Vec::new(),
            layer_radius_offsets: None,
            layer_tint_colors: None,
            onion_skinning: OnionSkinning::default(),
            eval_frame: 0,
        }
    }

    pub fn root_group(&self) -> usize {
        0
    }

    fn node(&self, id: usize) -> Option<&TreeNode> {
        self.nodes.get(id).and_then(|n| n.as_ref())
    }
    fn node_mut(&mut self, id: usize) -> Option<&mut TreeNode> {
        self.nodes.get_mut(id).and_then(|n| n.as_mut())
    }

    /// All node ids in tree order (depth-first, root excluded).
    pub fn node_ids(&self) -> Vec<usize> {
        let mut result = Vec::new();
        self.collect_nodes(0, &mut result);
        result
    }
    fn collect_nodes(&self, group_id: usize, result: &mut Vec<usize>) {
        let children = match self.node(group_id).and_then(|n| n.as_group()) {
            Some(group) => group.children.clone(),
            None => return,
        };
        for child in children {
            result.push(child);
            if self.node(child).map(|n| n.is_group()).unwrap_or(false) {
                self.collect_nodes(child, result);
            }
        }
    }

    pub fn layer_ids(&self) -> Vec<usize> {
        self.node_ids()
            .into_iter()
            .filter(|id| self.node(*id).map(|n| n.is_layer()).unwrap_or(false))
            .collect()
    }
    pub fn group_ids(&self) -> Vec<usize> {
        self.node_ids()
            .into_iter()
            .filter(|id| self.node(*id).map(|n| n.is_group()).unwrap_or(false))
            .collect()
    }
    pub fn layers_num(&self) -> usize {
        self.layer_ids().len()
    }
    pub fn layer_id_at(&self, index: usize) -> Option<usize> {
        self.layer_ids().get(index).copied()
    }
    pub fn layer(&self, id: usize) -> Option<&Layer> {
        self.node(id).and_then(|n| n.as_layer())
    }
    pub fn layer_mut(&mut self, id: usize) -> Option<&mut Layer> {
        self.node_mut(id).and_then(|n| n.as_layer_mut())
    }
    pub fn get_layer_index(&self, id: usize) -> Option<usize> {
        self.layer_ids().iter().position(|layer| *layer == id)
    }
    pub fn node_depth(&self, id: usize) -> i64 {
        let mut depth = 0i64;
        let mut current = self.node(id).and_then(|n| n.parent);
        while let Some(parent) = current {
            if parent == 0 {
                break;
            }
            depth += 1;
            current = self.node(parent).and_then(|n| n.parent);
        }
        depth
    }
    pub fn parent_group(&self, id: usize) -> Option<usize> {
        self.node(id).and_then(|n| n.parent)
    }

    pub fn find_node_by_name(&self, name: &str) -> Option<usize> {
        self.node_ids()
            .into_iter()
            .find(|id| self.node(*id).map(|n| n.name == name).unwrap_or(false))
    }

    fn node_names(&self) -> HashSet<String> {
        self.node_ids()
            .iter()
            .filter_map(|id| self.node(*id).map(|n| n.name.clone()))
            .collect()
    }

    /// `unique_node_name`: append `.001`, `.002`, ... until unique.
    pub fn unique_node_name(&self, name: &str) -> String {
        let names = self.node_names();
        if !names.contains(name) {
            return name.to_string();
        }
        for i in 1..1000 {
            let candidate = format!("{name}.{i:03}");
            if !names.contains(&candidate) {
                return candidate;
            }
        }
        name.to_string()
    }
    pub fn unique_layer_name(&self, name: &str) -> String {
        self.unique_node_name(name)
    }
    pub fn unique_layer_group_name(&self, name: &str) -> String {
        self.unique_node_name(name)
    }

    fn alloc_node(&mut self, node: TreeNode) -> usize {
        if let Some(index) = self.nodes.iter().position(|n| n.is_none()) {
            self.nodes[index] = Some(node);
            index
        } else {
            self.nodes.push(Some(node));
            self.nodes.len() - 1
        }
    }

    fn add_node_to_group(&mut self, group_id: usize, node_id: usize) {
        if let Some(node) = self.node_mut(node_id) {
            node.parent = Some(group_id);
        }
        if let Some(group) = self.node_mut(group_id).and_then(|n| n.as_group_mut()) {
            group.children.push(node_id);
        }
    }

    /// `add_layer(name)` in the root group.
    pub fn add_layer(&mut self, name: &str) -> usize {
        self.add_layer_to_group(0, name)
    }

    /// `add_layer(parent_group, name)`.
    pub fn add_layer_to_group(&mut self, group_id: usize, name: &str) -> usize {
        let unique = self.unique_layer_name(name);
        let id = self.alloc_node(TreeNode {
            name: unique,
            color: [0.0; 4],
            parent: None,
            kind: NodeKind::Layer(Layer::new()),
        });
        self.add_node_to_group(group_id, id);
        id
    }

    /// `add_layer_group(name)`.
    pub fn add_layer_group(&mut self, name: &str) -> usize {
        self.add_layer_group_to(0, name)
    }
    pub fn add_layer_group_to(&mut self, group_id: usize, name: &str) -> usize {
        let unique = self.unique_layer_group_name(name);
        let id = self.alloc_node(TreeNode {
            name: unique,
            color: [0.0; 4],
            parent: None,
            kind: NodeKind::Group(LayerGroup {
                expanded: true,
                ..LayerGroup::default()
            }),
        });
        self.add_node_to_group(group_id, id);
        id
    }

    /// `add_layers_for_eval`.
    pub fn add_layers_for_eval(&mut self, num: usize) {
        for _ in 0..num {
            self.add_layer("");
        }
    }

    /// `duplicate_layer`.
    pub fn duplicate_layer(&mut self, layer_id: usize) -> Option<usize> {
        let (name, layer, parent) = {
            let node = self.node(layer_id)?;
            (node.name.clone(), node.as_layer()?.clone(), node.parent)
        };
        let unique = self.unique_layer_name(&name);
        let id = self.alloc_node(TreeNode {
            name: unique,
            color: [0.0; 4],
            parent: None,
            kind: NodeKind::Layer(layer),
        });
        self.add_node_to_group(parent.unwrap_or(0), id);
        self.update_drawing_users_for_layer(id);
        Some(id)
    }

    pub fn get_active_node(&self) -> Option<usize> {
        self.active_node.filter(|id| self.node(*id).is_some())
    }
    pub fn set_active_node(&mut self, id: Option<usize>) {
        self.active_node = id;
    }
    pub fn get_active_layer(&self) -> Option<usize> {
        self.get_active_node()
            .filter(|id| self.node(*id).map(|n| n.is_layer()).unwrap_or(false))
    }
    pub fn set_active_layer(&mut self, id: Option<usize>) {
        self.active_node = id;
    }
    pub fn is_layer_active(&self, id: usize) -> bool {
        self.get_active_layer() == Some(id)
    }
    pub fn get_active_group(&self) -> Option<usize> {
        self.get_active_node()
            .filter(|id| self.node(*id).map(|n| n.is_group()).unwrap_or(false))
    }

    /// `autolock_inactive_layers`.
    pub fn autolock_inactive_layers(&mut self) {
        let active = self.get_active_layer();
        for id in self.layer_ids() {
            if let Some(layer) = self.layer_mut(id) {
                layer.locked = Some(id) != active;
            }
        }
    }

    /// `layer_selection_by_name`: mask over layers with the given name
    /// (empty name selects all layers upstream through the name check).
    pub fn layer_selection_by_name(&self, name: &str) -> Vec<bool> {
        self.layer_ids()
            .iter()
            .map(|id| {
                name.is_empty()
                    || self.node(*id).map(|n| n.name == name).unwrap_or(false)
            })
            .collect()
    }

    /// `ensure_non_empty_layer_names`.
    pub fn ensure_non_empty_layer_names(&mut self) {
        for id in self.layer_ids() {
            let empty = self.node(id).map(|n| n.name.is_empty()).unwrap_or(false);
            if empty {
                let unique = self.unique_layer_name("Layer");
                if let Some(node) = self.node_mut(id) {
                    node.name = unique;
                }
            }
        }
    }
}

impl GreasePencil {
    /// `resize_drawings`.
    pub fn resize_drawings(&mut self, new_num: usize) {
        if new_num > self.drawings.len() {
            self.drawings
                .resize_with(new_num, || DrawingBase::Drawing(Drawing::new()));
        } else {
            self.drawings.truncate(new_num);
        }
    }

    /// `add_empty_drawings`.
    pub fn add_empty_drawings(&mut self, add_num: usize) {
        for _ in 0..add_num {
            self.drawings.push(DrawingBase::Drawing(Drawing::new()));
        }
    }

    /// `add_duplicate_drawings`.
    pub fn add_duplicate_drawings(&mut self, duplicate_num: usize, drawing: &Drawing) {
        for _ in 0..duplicate_num {
            let mut copy = drawing.clone();
            copy.user_count = 0;
            self.drawings.push(DrawingBase::Drawing(copy));
        }
    }

    pub fn drawing(&self, index: usize) -> Option<&Drawing> {
        self.drawings.get(index).and_then(|d| d.as_drawing())
    }
    pub fn drawing_mut(&mut self, index: usize) -> Option<&mut Drawing> {
        self.drawings
            .get_mut(index)
            .and_then(|d| d.as_drawing_mut())
    }

    /// `insert_frame`.
    pub fn insert_frame(
        &mut self,
        layer_id: usize,
        frame_number: i32,
        keyframe_type: i8,
    ) -> Option<usize> {
        {
            let layer = self.layer_mut(layer_id)?;
            layer.add_frame(frame_number)?;
        }
        self.add_empty_drawings(1);
        let drawing_index = self.drawings.len() - 1;
        if let Some(frame) = self
            .layer_mut(layer_id)
            .and_then(|layer| layer.frames.get_mut(&frame_number))
        {
            frame.drawing_index = drawing_index as i32;
            frame.keyframe_type = keyframe_type;
        }
        if let Some(drawing) = self.drawing_mut(drawing_index) {
            drawing.add_user();
        }
        Some(drawing_index)
    }

    /// `insert_frames`.
    pub fn insert_frames(
        &mut self,
        layer_ids: &[usize],
        frame_number: i32,
        keyframe_type: i8,
    ) {
        let mut inserted: Vec<usize> = Vec::new();
        for &layer_id in layer_ids {
            let ok = self
                .layer_mut(layer_id)
                .map(|layer| layer.add_frame(frame_number).is_some())
                .unwrap_or(false);
            if ok {
                inserted.push(layer_id);
            }
        }
        if inserted.is_empty() {
            return;
        }
        let first_new = self.drawings.len();
        self.add_empty_drawings(inserted.len());
        for (i, layer_id) in inserted.iter().enumerate() {
            let drawing_index = first_new + i;
            if let Some(frame) = self
                .layer_mut(*layer_id)
                .and_then(|layer| layer.frames.get_mut(&frame_number))
            {
                frame.drawing_index = drawing_index as i32;
                frame.keyframe_type = keyframe_type;
            }
            if let Some(drawing) = self.drawing_mut(drawing_index) {
                drawing.add_user();
            }
        }
    }

    /// `insert_duplicate_frame`.
    pub fn insert_duplicate_frame(
        &mut self,
        layer_id: usize,
        src_frame_number: i32,
        dst_frame_number: i32,
        do_instance: bool,
    ) -> bool {
        let src_frame = match self.layer(layer_id) {
            Some(layer) => {
                if layer.is_locked() {
                    return false;
                }
                match layer.frames.get(&src_frame_number) {
                    Some(frame) => *frame,
                    None => return false,
                }
            }
            None => return false,
        };
        let src_is_reference = self
            .drawings
            .get(src_frame.drawing_index as usize)
            .map(|d| !d.is_drawing())
            .unwrap_or(true);
        {
            let Some(layer) = self.layer_mut(layer_id) else {
                return false;
            };
            if layer.add_frame(dst_frame_number).is_none() {
                return false;
            }
        }
        if src_is_reference {
            // Duplicating drawing references is not implemented upstream.
            if let Some(layer) = self.layer_mut(layer_id) {
                layer.remove_frame(dst_frame_number);
            }
            return false;
        }
        let dst_drawing_index = if do_instance {
            src_frame.drawing_index
        } else {
            self.drawings.len() as i32
        };
        if let Some(frame) = self
            .layer_mut(layer_id)
            .and_then(|layer| layer.frames.get_mut(&dst_frame_number))
        {
            frame.drawing_index = dst_drawing_index;
            frame.keyframe_type = src_frame.keyframe_type;
        }
        if do_instance {
            if let Some(drawing) = self.drawing_mut(src_frame.drawing_index as usize) {
                drawing.add_user();
            }
        } else {
            let src_drawing = self
                .drawing(src_frame.drawing_index as usize)
                .cloned()
                .unwrap_or_default();
            self.add_duplicate_drawings(1, &src_drawing);
            let index = self.drawings.len() - 1;
            if let Some(drawing) = self.drawing_mut(index) {
                drawing.add_user();
            }
        }
        true
    }

    /// `remove_frames`.
    pub fn remove_frames(&mut self, layer_id: usize, frame_numbers: &[i32]) -> bool {
        let mut removed_any_drawing_user = false;
        for &frame_number in frame_numbers {
            let frame = match self
                .layer(layer_id)
                .and_then(|layer| layer.frames.get(&frame_number).copied())
            {
                Some(frame) => frame,
                None => continue,
            };
            let removed = self
                .layer_mut(layer_id)
                .map(|layer| layer.remove_frame(frame_number))
                .unwrap_or(false);
            if !removed || frame.is_end() {
                continue;
            }
            if let Some(drawing) = self.drawing_mut(frame.drawing_index as usize) {
                drawing.remove_user();
                removed_any_drawing_user = true;
            }
        }
        if removed_any_drawing_user {
            self.remove_drawings_with_no_users();
            return true;
        }
        false
    }

    /// `copy_frames_from_layer`.
    pub fn copy_frames_from_layer(
        &mut self,
        dst_layer_id: usize,
        src: &GreasePencil,
        src_layer_id: usize,
        frame_select: Option<i32>,
    ) {
        let src_frames: Vec<(i32, Frame)> = match src.layer(src_layer_id) {
            Some(layer) => layer
                .frames
                .iter()
                .filter(|(number, _)| frame_select.map(|s| s == **number).unwrap_or(true))
                .map(|(number, frame)| (*number, *frame))
                .collect(),
            None => return,
        };
        let mut drawing_index_map: HashMap<i32, i32> = HashMap::new();
        for (frame_number, src_frame) in src_frames {
            let dst_drawing_index = match drawing_index_map.get(&src_frame.drawing_index) {
                Some(index) => *index,
                None => {
                    match src.drawings.get(src_frame.drawing_index as usize) {
                        Some(DrawingBase::Drawing(drawing)) => {
                            let drawing = drawing.clone();
                            self.add_duplicate_drawings(1, &drawing);
                        }
                        _ => self.add_empty_drawings(1),
                    }
                    let index = self.drawings.len() as i32 - 1;
                    drawing_index_map.insert(src_frame.drawing_index, index);
                    index
                }
            };
            if let Some(layer) = self.layer_mut(dst_layer_id) {
                if let Some(frame) = layer.add_frame(frame_number) {
                    frame.flag = src_frame.flag;
                    frame.drawing_index = dst_drawing_index;
                    frame.keyframe_type = src_frame.keyframe_type;
                }
            }
            if let Some(drawing) = self.drawing_mut(dst_drawing_index as usize) {
                drawing.add_user();
            }
        }
    }

    /// `add_layers_with_empty_drawings_for_eval`.
    pub fn add_layers_with_empty_drawings_for_eval(&mut self, num: usize) {
        let old_drawings_num = self.drawings.len();
        let old_layers_num = self.layers_num();
        self.add_empty_drawings(num);
        self.add_layers_for_eval(num);
        for i in 0..num {
            if let Some(layer_id) = self.layer_id_at(old_layers_num + i) {
                let eval_frame = self.eval_frame;
                if let Some(layer) = self.layer_mut(layer_id) {
                    if let Some(frame) = layer.add_frame(eval_frame) {
                        frame.drawing_index = (old_drawings_num + i) as i32;
                    }
                }
            }
        }
    }

    /// `remove_drawings_with_no_users`: compress the drawings array,
    /// remapping frame drawing indices. Reference/unknown drawings count
    /// as unused, matching upstream.
    pub fn remove_drawings_with_no_users(&mut self) {
        if self.drawings.is_empty() {
            return;
        }
        let is_used = |drawing: &DrawingBase| match drawing {
            DrawingBase::Drawing(drawing) => drawing.has_users() || drawing.fake_user,
            _ => false,
        };
        let mut index_map: Vec<i32> = vec![-1; self.drawings.len()];
        let mut first_unused: i64 = -1;
        let mut last_used: i64 = self.drawings.len() as i64 - 1;
        loop {
            loop {
                first_unused += 1;
                if first_unused > last_used
                    || !is_used(&self.drawings[first_unused as usize])
                {
                    break;
                }
            }
            while last_used >= 0 && !is_used(&self.drawings[last_used as usize]) {
                last_used -= 1;
            }
            if first_unused >= last_used {
                break;
            }
            self.drawings
                .swap(first_unused as usize, last_used as usize);
            index_map[last_used as usize] = first_unused as i32;
        }
        let keep = (first_unused.max(0)) as usize;
        if keep >= self.drawings.len() {
            return;
        }
        self.drawings.truncate(keep);
        for layer_id in self.layer_ids() {
            if let Some(layer) = self.layer_mut(layer_id) {
                for frame in layer.frames.values_mut() {
                    if frame.drawing_index >= 0 {
                        if let Some(new_index) =
                            index_map.get(frame.drawing_index as usize)
                        {
                            if *new_index != -1 {
                                frame.drawing_index = *new_index;
                                layer.frames_dirty = true;
                            }
                        }
                    }
                }
            }
        }
    }

    /// `update_drawing_users_for_layer`.
    pub fn update_drawing_users_for_layer(&mut self, layer_id: usize) {
        let indices: Vec<i32> = match self.layer(layer_id) {
            Some(layer) => layer.frames.values().map(|f| f.drawing_index).collect(),
            None => return,
        };
        for index in indices {
            if let Some(drawing) = self.drawing_mut(index as usize) {
                if !drawing.has_users() {
                    drawing.add_user();
                }
            }
        }
    }

    /// `move_frames` / `move_duplicate_frames`.
    pub fn move_frames(
        &mut self,
        layer_id: usize,
        destinations: &BTreeMap<i32, i32>,
        duplicate_frames: &BTreeMap<i32, Frame>,
    ) {
        let layer_frames_copy: BTreeMap<i32, Frame> = match self.layer(layer_id) {
            Some(layer) => layer.frames.clone(),
            None => return,
        };
        for src in destinations.keys() {
            if !duplicate_frames.contains_key(src) {
                if let Some(layer) = self.layer_mut(layer_id) {
                    layer.remove_frame(*src);
                }
            }
        }
        for (src_number, dst_number) in destinations {
            let src_frame = match duplicate_frames
                .get(src_number)
                .or_else(|| layer_frames_copy.get(src_number))
            {
                Some(frame) => *frame,
                None => continue,
            };
            let overwrite = self
                .layer(layer_id)
                .and_then(|layer| layer.frames.get(dst_number).copied());
            if let Some(frame_to_overwrite) = overwrite {
                if let Some(drawing) =
                    self.drawing_mut(frame_to_overwrite.drawing_index as usize)
                {
                    drawing.remove_user();
                }
                if let Some(layer) = self.layer_mut(layer_id) {
                    layer.remove_frame(*dst_number);
                }
            }
            if let Some(layer) = self.layer_mut(layer_id) {
                if let Some(frame) = layer.add_frame(*dst_number) {
                    *frame = src_frame;
                }
            }
        }
        self.remove_drawings_with_no_users();
    }

    /// `get_drawing_at`.
    pub fn get_drawing_at(&self, layer_id: usize, frame_number: i32) -> Option<&Drawing> {
        if self.drawings.is_empty() {
            return None;
        }
        let drawing_index = self.layer(layer_id)?.drawing_index_at(frame_number);
        if drawing_index < 0 {
            return None;
        }
        self.drawing(drawing_index as usize)
    }
    pub fn get_drawing_at_mut(
        &mut self,
        layer_id: usize,
        frame_number: i32,
    ) -> Option<&mut Drawing> {
        if self.drawings.is_empty() {
            return None;
        }
        let drawing_index = self.layer(layer_id)?.drawing_index_at(frame_number);
        if drawing_index < 0 {
            return None;
        }
        self.drawing_mut(drawing_index as usize)
    }

    /// `get_editable_drawing_at`.
    pub fn get_editable_drawing_at(
        &mut self,
        layer_id: usize,
        frame_number: i32,
    ) -> Option<&mut Drawing> {
        if !self.layer(layer_id).map(|l| l.is_editable()).unwrap_or(false) {
            return None;
        }
        self.get_drawing_at_mut(layer_id, frame_number)
    }

    /// `get_eval_drawing`.
    pub fn get_eval_drawing(&self, layer_id: usize) -> Option<&Drawing> {
        self.get_drawing_at(layer_id, self.eval_frame)
    }

    /// `bounds_min_max`.
    pub fn bounds_min_max(&self, frame: i32, use_radius: bool) -> Option<Bounds> {
        let mut bounds = None;
        for layer_id in self.layer_ids() {
            let layer = match self.layer(layer_id) {
                Some(layer) if layer.is_visible() => layer.clone(),
                _ => continue,
            };
            let drawing = match self.get_drawing_at(layer_id, frame) {
                Some(drawing) if !drawing.strokes.is_empty() => drawing,
                _ => continue,
            };
            let transform = layer.local_transform();
            if transform == Mat4::identity() {
                bounds = Bounds::merge(bounds, drawing.strokes.bounds_min_max(use_radius));
                continue;
            }
            let positions: Vec<Vec3> = drawing
                .strokes
                .positions
                .iter()
                .map(|point| transform.transform_point(*point))
                .collect();
            if !use_radius {
                bounds = Bounds::merge(bounds, Bounds::from_points(&positions, None));
                continue;
            }
            // Single-radius fast path pads the untransformed bounds
            // upstream; with per-point radii use transformed positions.
            let radii = &drawing.strokes.radii;
            if radii.iter().all(|r| Some(r) == radii.first()) {
                if let Some(mut drawing_bounds) = drawing.strokes.bounds_min_max(false) {
                    drawing_bounds.pad(radii.first().copied().unwrap_or(0.0));
                    bounds = Bounds::merge(bounds, Some(drawing_bounds));
                    continue;
                }
            }
            bounds = Bounds::merge(
                bounds,
                Bounds::from_points(&positions, Some(radii)),
            );
        }
        bounds
    }

    pub fn bounds_min_max_eval(&self, use_radius: bool) -> Option<Bounds> {
        self.bounds_min_max(self.eval_frame, use_radius)
    }

    pub fn count_memory(&self) -> usize {
        self.drawings
            .iter()
            .filter_map(|d| d.as_drawing())
            .map(|d| d.strokes.count_memory())
            .sum()
    }

    pub fn material_index_max(&self) -> Option<i32> {
        self.drawings
            .iter()
            .filter_map(|d| d.as_drawing())
            .filter_map(|d| d.strokes.material_index_max())
            .max()
    }

    /// `count_frame_users_for_drawings`.
    pub fn count_frame_users_for_drawings(&self) -> Vec<i32> {
        let mut counts = vec![0i32; self.drawings.len()];
        for layer_id in self.layer_ids() {
            if let Some(layer) = self.layer(layer_id) {
                for frame in layer.frames.values() {
                    if frame.drawing_index >= 0 {
                        if let Some(count) = counts.get_mut(frame.drawing_index as usize) {
                            *count += 1;
                        }
                    }
                }
            }
        }
        counts
    }

    /// `validate_drawing_user_counts` (debug assert upstream): returns
    /// whether stored counts match frame references.
    pub fn validate_drawing_user_counts(&self) -> bool {
        let counts = self.count_frame_users_for_drawings();
        self.drawings.iter().enumerate().all(|(i, drawing)| {
            match drawing.as_drawing() {
                Some(drawing) => drawing.user_count == counts[i],
                None => true,
            }
        })
    }

    /// `grease_pencil_initialize_drawing_user_counts`.
    pub fn initialize_drawing_user_counts(&mut self) -> bool {
        for drawing in &self.drawings {
            if matches!(drawing, DrawingBase::Unknown) {
                return false;
            }
        }
        for layer_id in self.layer_ids() {
            if let Some(layer) = self.layer(layer_id) {
                for frame in layer.frames.values() {
                    if frame.drawing_index < 0
                        || frame.drawing_index as usize >= self.drawings.len()
                    {
                        return false;
                    }
                }
            }
        }
        let counts = self.count_frame_users_for_drawings();
        for (i, drawing) in self.drawings.iter_mut().enumerate() {
            if let Some(drawing) = drawing.as_drawing_mut() {
                drawing.user_count = counts[i];
            }
        }
        true
    }

    /// `grease_pencil_replace_end_frames_after_read`: returns how many end
    /// frames were converted to implicit holds on a shared empty drawing.
    pub fn replace_end_frames_after_read(&mut self) -> usize {
        let empty_drawing_index = self.drawings.len() as i32;
        let mut users = 0usize;
        for layer_id in self.layer_ids() {
            if let Some(layer) = self.layer_mut(layer_id) {
                for frame in layer.frames.values_mut() {
                    if frame.is_end() {
                        users += 1;
                        frame.drawing_index = empty_drawing_index;
                        frame.flag |= GP_FRAME_IMPLICIT_HOLD;
                        layer.frames_dirty = true;
                    }
                }
            }
        }
        if users > 0 {
            self.add_empty_drawings(1);
        }
        users
    }
}

impl GreasePencil {
    fn unlink_node(&mut self, id: usize, keep_children: bool) -> bool {
        let (parent, children) = match self.node(id) {
            Some(node) => (
                node.parent,
                node.as_group()
                    .map(|group| group.children.clone())
                    .unwrap_or_default(),
            ),
            None => return false,
        };
        let Some(parent) = parent else {
            return false;
        };
        if let Some(group) = self.node_mut(parent).and_then(|n| n.as_group_mut()) {
            if let Some(position) = group.children.iter().position(|c| *c == id) {
                if keep_children {
                    let tail: Vec<usize> = group.children.drain(position + 1..).collect();
                    group.children.pop();
                    group.children.extend(children.iter().copied());
                    group.children.extend(tail);
                } else {
                    group.children.remove(position);
                }
            }
        }
        if keep_children {
            for child in children {
                if let Some(node) = self.node_mut(child) {
                    node.parent = Some(parent);
                }
            }
        }
        if let Some(node) = self.node_mut(id) {
            node.parent = None;
        }
        true
    }

    fn update_active_node_from_node_to_remove(&mut self, id: usize) {
        // Prefer the next sibling, then the previous, then the parent group
        // (unless it is the root), else no active node.
        let (parent, siblings) = match self.node(id) {
            Some(node) => {
                let parent = node.parent;
                let siblings = parent
                    .and_then(|p| self.node(p))
                    .and_then(|n| n.as_group())
                    .map(|g| g.children.clone())
                    .unwrap_or_default();
                (parent, siblings)
            }
            None => (None, Vec::new()),
        };
        let position = siblings.iter().position(|c| *c == id);
        let next = position.and_then(|i| siblings.get(i + 1).copied());
        let previous = position.and_then(|i| i.checked_sub(1)).and_then(|i| siblings.get(i).copied());
        self.active_node = next.or(previous).or_else(|| parent.filter(|p| *p != 0));
    }

    /// `remove_layer`.
    pub fn remove_layer(&mut self, layer_id: usize) {
        if self.get_active_node() == Some(layer_id) {
            self.update_active_node_from_node_to_remove(layer_id);
        }
        // Shrink layer-domain attribute storage.
        if let Some(layer_index) = self.get_layer_index(layer_id) {
            if let Some(offsets) = self.layer_radius_offsets.as_mut() {
                if layer_index < offsets.len() {
                    offsets.remove(layer_index);
                }
            }
            if let Some(tints) = self.layer_tint_colors.as_mut() {
                if layer_index < tints.len() {
                    tints.remove(layer_index);
                }
            }
        }
        let frames: Vec<Frame> = self
            .layer(layer_id)
            .map(|layer| layer.frames.values().copied().collect())
            .unwrap_or_default();
        self.unlink_node(layer_id, false);
        if layer_id < self.nodes.len() {
            self.nodes[layer_id] = None;
        }
        for frame in frames {
            if let Some(drawing) = self.drawing_mut(frame.drawing_index as usize) {
                drawing.remove_user();
            }
        }
        self.remove_drawings_with_no_users();
    }

    /// `remove_group`.
    pub fn remove_group(&mut self, group_id: usize, keep_children: bool) {
        if group_id == 0 {
            return;
        }
        if self.get_active_node() == Some(group_id) {
            let last_child = self
                .node(group_id)
                .and_then(|n| n.as_group())
                .and_then(|g| g.children.last().copied());
            if keep_children && last_child.is_some() {
                self.active_node = last_child;
            } else {
                self.update_active_node_from_node_to_remove(group_id);
            }
        }
        if !keep_children {
            let children = self
                .node(group_id)
                .and_then(|n| n.as_group())
                .map(|g| g.children.clone())
                .unwrap_or_default();
            for child in children {
                if self.node(child).map(|n| n.is_layer()).unwrap_or(false) {
                    self.remove_layer(child);
                } else if self.node(child).map(|n| n.is_group()).unwrap_or(false) {
                    self.remove_group(child, false);
                }
            }
        }
        self.unlink_node(group_id, true);
        if group_id < self.nodes.len() {
            self.nodes[group_id] = None;
        }
    }

    fn move_node_within_parent(&mut self, id: usize, delta: i64) {
        let Some(parent) = self.node(id).and_then(|n| n.parent) else {
            return;
        };
        if let Some(group) = self.node_mut(parent).and_then(|n| n.as_group_mut()) {
            if let Some(position) = group.children.iter().position(|c| *c == id) {
                let new_position = (position as i64 + delta)
                    .clamp(0, group.children.len() as i64 - 1) as usize;
                let node = group.children.remove(position);
                group.children.insert(new_position, node);
            }
        }
    }

    /// Node reordering (`move_node_up/down/top/bottom`, layer attribute
    /// order follows layer order in this model automatically).
    pub fn move_node_up(&mut self, id: usize, step: usize) {
        self.move_node_within_parent(id, step as i64);
    }
    pub fn move_node_down(&mut self, id: usize, step: usize) {
        self.move_node_within_parent(id, -(step as i64));
    }
    pub fn move_node_top(&mut self, id: usize) {
        self.move_node_within_parent(id, i64::MAX / 2);
    }
    pub fn move_node_bottom(&mut self, id: usize) {
        self.move_node_within_parent(id, i64::MIN / 2);
    }

    /// `move_node_after` / `move_node_before` / `move_node_into`.
    pub fn move_node_after(&mut self, id: usize, target: usize) {
        self.move_node_relative(id, target, true);
    }
    pub fn move_node_before(&mut self, id: usize, target: usize) {
        self.move_node_relative(id, target, false);
    }
    fn move_node_relative(&mut self, id: usize, target: usize, after: bool) {
        if id == target {
            return;
        }
        let Some(target_parent) = self.node(target).and_then(|n| n.parent) else {
            return;
        };
        self.unlink_node(id, false);
        if let Some(node) = self.node_mut(id) {
            node.parent = Some(target_parent);
        }
        if let Some(group) = self
            .node_mut(target_parent)
            .and_then(|n| n.as_group_mut())
        {
            let position = group
                .children
                .iter()
                .position(|c| *c == target)
                .unwrap_or(group.children.len());
            let insert_at = if after { position + 1 } else { position };
            group.children.insert(insert_at.min(group.children.len()), id);
        }
    }
    pub fn move_node_into(&mut self, id: usize, group_id: usize) {
        if id == group_id || !self.node(group_id).map(|n| n.is_group()).unwrap_or(false) {
            return;
        }
        self.unlink_node(id, false);
        self.add_node_to_group(group_id, id);
    }

    /// `rename_node`: make the name unique among nodes.
    pub fn rename_node(&mut self, id: usize, new_name: &str) -> String {
        let current = self.node(id).map(|n| n.name.clone()).unwrap_or_default();
        if current == new_name {
            return current;
        }
        // Temporarily clear so the node does not collide with itself.
        if let Some(node) = self.node_mut(id) {
            node.name = String::new();
        }
        let unique = self.unique_node_name(new_name);
        if let Some(node) = self.node_mut(id) {
            node.name = unique.clone();
        }
        unique
    }

    /// `print_layer_tree`.
    pub fn print_layer_tree(&self) -> String {
        let mut output = String::from("Layer Tree:\n");
        self.print_nodes(0, 0, &mut output);
        output
    }
    fn print_nodes(&self, group_id: usize, depth: usize, output: &mut String) {
        let children = match self.node(group_id).and_then(|n| n.as_group()) {
            Some(group) => group.children.clone(),
            None => return,
        };
        for child in children {
            if let Some(node) = self.node(child) {
                let kind = if node.is_layer() { "Layer" } else { "Group" };
                output.push_str(&format!(
                    "{}{} \"{}\"\n",
                    "  ".repeat(depth),
                    kind,
                    node.name
                ));
                if node.is_group() {
                    self.print_nodes(child, depth + 1, output);
                }
            }
        }
    }

    /// `BKE_grease_pencil_has_curve_with_type`.
    pub fn has_curve_with_type(&self, curve_type: CurveType) -> bool {
        self.drawings
            .iter()
            .filter_map(|d| d.as_drawing())
            .any(|d| d.strokes.curve_types.contains(&curve_type))
    }

    /// `BKE_grease_pencil_stroke_point_count`.
    pub fn stroke_point_count(&self) -> usize {
        let mut total = 0usize;
        for layer_id in self.layer_ids() {
            if let Some(layer) = self.layer(layer_id) {
                for frame in layer.frames.values() {
                    if let Some(drawing) = self.drawing(frame.drawing_index as usize) {
                        total += drawing.strokes.points_num();
                    }
                }
            }
        }
        total
    }

    /// `BKE_grease_pencil_point_coords_get` (non-Bezier path; Bezier
    /// handle positions are not stored in this model).
    pub fn point_coords_get(&self) -> (Vec<Vec3>, Vec<f32>) {
        let mut positions = Vec::new();
        let mut radii = Vec::new();
        for layer_id in self.layer_ids() {
            let Some(layer) = self.layer(layer_id) else {
                continue;
            };
            let transform = layer.local_transform();
            let frames: Vec<Frame> = layer.frames.values().copied().collect();
            for frame in frames {
                if let Some(drawing) = self.drawing(frame.drawing_index as usize) {
                    for (i, point) in drawing.strokes.positions.iter().enumerate() {
                        positions.push(transform.transform_point(*point));
                        radii.push(drawing.strokes.radii.get(i).copied().unwrap_or(0.0));
                    }
                }
            }
        }
        (positions, radii)
    }

    /// `BKE_grease_pencil_point_coords_apply`.
    pub fn point_coords_apply(&mut self, all_positions: &[Vec3], all_radii: &[f32]) {
        let mut index = 0usize;
        for layer_id in self.layer_ids() {
            let (transform, frames) = match self.layer(layer_id) {
                Some(layer) => (
                    layer.local_transform().inverted(),
                    layer.frames.values().copied().collect::<Vec<_>>(),
                ),
                None => continue,
            };
            for frame in frames {
                if let Some(drawing) = self.drawing_mut(frame.drawing_index as usize) {
                    for i in 0..drawing.strokes.positions.len() {
                        if let Some(position) = all_positions.get(index) {
                            drawing.strokes.positions[i] =
                                transform.transform_point(*position);
                        }
                        if let Some(radius) = all_radii.get(index) {
                            if i < drawing.strokes.radii.len() {
                                drawing.strokes.radii[i] = *radius;
                            }
                        }
                        index += 1;
                    }
                    drawing.tag_positions_changed();
                }
            }
        }
    }

    /// `BKE_grease_pencil_material_index_get_by_name` on this data-block's
    /// material slots.
    pub fn material_index_get_by_name(&self, name: &str) -> i32 {
        self.materials
            .iter()
            .position(|material| material.as_deref() == Some(name))
            .map(|i| i as i32)
            .unwrap_or(-1)
    }

    /// Ensure a material slot by name; returns its index.
    pub fn material_ensure_by_name(&mut self, name: &str) -> i32 {
        let existing = self.material_index_get_by_name(name);
        if existing >= 0 {
            return existing;
        }
        if let Some(slot) = self.materials.iter_mut().find(|m| m.is_none()) {
            *slot = Some(name.to_string());
            return self.material_index_get_by_name(name);
        }
        self.materials.push(Some(name.to_string()));
        self.materials.len() as i32 - 1
    }

    /// `BKE_grease_pencil_material_remap`.
    pub fn material_remap(&mut self, remap: &[u32]) {
        for drawing in self.drawings.iter_mut().filter_map(|d| d.as_drawing_mut()) {
            for index in drawing.strokes.material_indices.iter_mut() {
                if *index >= 0 {
                    if let Some(new_index) = remap.get(*index as usize) {
                        *index = *new_index as i32;
                    }
                }
            }
        }
    }

    /// `BKE_grease_pencil_material_index_remove`: indices above the removed
    /// one shift down; the removed index becomes 0.
    pub fn material_index_remove(&mut self, removed: i32) {
        for drawing in self.drawings.iter_mut().filter_map(|d| d.as_drawing_mut()) {
            for index in drawing.strokes.material_indices.iter_mut() {
                if *index == removed {
                    *index = 0;
                } else if *index > removed {
                    *index -= 1;
                }
            }
        }
        if removed >= 0 && (removed as usize) < self.materials.len() {
            self.materials.remove(removed as usize);
        }
    }

    /// `BKE_grease_pencil_material_index_used`.
    pub fn material_index_used(&self, index: i32) -> bool {
        self.drawings
            .iter()
            .filter_map(|d| d.as_drawing())
            .any(|d| d.strokes.material_indices.contains(&index))
    }

    /// `grease_pencil_do_layer_adjustments`: radius offsets and tint
    /// colours from layer attributes, applied once per evaluated drawing.
    pub fn do_layer_adjustments(&mut self) {
        let mut seen: HashSet<usize> = HashSet::new();
        let mut infos: Vec<(usize, usize)> = Vec::new(); // (drawing index, layer index)
        for (layer_index, layer_id) in self.layer_ids().iter().enumerate() {
            if let Some(layer) = self.layer(*layer_id) {
                let drawing_index = layer.drawing_index_at(self.eval_frame);
                if drawing_index >= 0 && seen.insert(drawing_index as usize) {
                    infos.push((drawing_index as usize, layer_index));
                }
            }
        }
        if let Some(offsets) = self.layer_radius_offsets.clone() {
            for (drawing_index, layer_index) in &infos {
                let offset = offsets.get(*layer_index).copied().unwrap_or(0.0);
                if offset == 0.0 {
                    continue;
                }
                if let Some(drawing) = self.drawing_mut(*drawing_index) {
                    for radius in drawing.radii_for_write() {
                        *radius += offset;
                    }
                }
            }
        }
        if let Some(tints) = self.layer_tint_colors.clone() {
            for (drawing_index, layer_index) in &infos {
                let tint = tints.get(*layer_index).copied().unwrap_or([0.0; 4]);
                if tint[3] == 0.0 {
                    continue;
                }
                let mix = |base: Color| -> Color {
                    [
                        base[0] * (1.0 - tint[3]) + tint[0] * tint[3],
                        base[1] * (1.0 - tint[3]) + tint[1] * tint[3],
                        base[2] * (1.0 - tint[3]) + tint[2] * tint[3],
                        base[3] * (1.0 - tint[3]) + tint[3] * tint[3],
                    ]
                };
                if let Some(drawing) = self.drawing_mut(*drawing_index) {
                    for color in drawing.vertex_colors_for_write() {
                        *color = mix(*color);
                    }
                    for color in drawing.fill_colors_for_write() {
                        *color = mix(*color);
                    }
                }
            }
        }
    }

    /// `grease_pencil_evaluate_layers`: drop invisible layers unless their
    /// visibility is animated; record original layer indices.
    pub fn evaluate_layers(&mut self) {
        let layer_ids = self.layer_ids();
        for (layer_index, layer_id) in layer_ids.iter().enumerate() {
            if let Some(layer) = self.layer_mut(*layer_id) {
                layer.orig_layer_index = layer_index as i32;
            }
        }
        for layer_id in layer_ids {
            let keep = self
                .layer(layer_id)
                .map(|layer| layer.is_visible() || layer.is_visibility_animated)
                .unwrap_or(false);
            if !keep {
                self.remove_layer(layer_id);
            }
        }
    }

    /// `BKE_grease_pencil_eval_geometry` (depsgraph time supplied).
    pub fn eval_geometry(&mut self, ctime: f32) {
        self.eval_frame = ctime as i32;
        self.evaluate_layers();
    }

    /// `grease_pencil_set_runtime_visibilities`: animated flags supplied
    /// per node name (RNA path queries are external); a layer inherits
    /// animated visibility from any ancestor group.
    pub fn set_runtime_visibilities(&mut self, animated: &HashMap<String, bool>) {
        for group_id in self.group_ids() {
            let name = self.node(group_id).map(|n| n.name.clone()).unwrap_or_default();
            if let Some(group) = self.node_mut(group_id).and_then(|n| n.as_group_mut()) {
                group.is_visibility_animated =
                    animated.get(&name).copied().unwrap_or(false);
            }
        }
        for layer_id in self.layer_ids() {
            let mut parent_animated = false;
            let mut current = self.node(layer_id).and_then(|n| n.parent);
            while let Some(parent) = current {
                if parent == 0 {
                    break;
                }
                if self
                    .node(parent)
                    .and_then(|n| n.as_group())
                    .map(|g| g.is_visibility_animated)
                    .unwrap_or(false)
                {
                    parent_animated = true;
                    break;
                }
                current = self.node(parent).and_then(|n| n.parent);
            }
            let name = self.node(layer_id).map(|n| n.name.clone()).unwrap_or_default();
            if let Some(layer) = self.layer_mut(layer_id) {
                layer.is_visibility_animated =
                    parent_animated || animated.get(&name).copied().unwrap_or(false);
            }
        }
    }

    /// `grease_pencil_foreach_id`: material names, drawing-reference ids
    /// and layer parent objects.
    pub fn foreach_id(&self) -> Vec<String> {
        let mut ids: Vec<String> = self.materials.iter().flatten().cloned().collect();
        for drawing in &self.drawings {
            if let DrawingBase::Reference { id_name } = drawing {
                ids.push(id_name.clone());
            }
        }
        for layer_id in self.layer_ids() {
            if let Some(parent) = self
                .layer(layer_id)
                .and_then(|layer| layer.parent_object.clone())
            {
                ids.push(parent);
            }
        }
        ids
    }

    /// `grease_pencil_foreach_working_space_color`: onion colours and node
    /// colours.
    pub fn foreach_working_space_color(&self) -> Vec<Color> {
        let mut colors = vec![
            self.onion_skinning.color_after,
            self.onion_skinning.color_before,
        ];
        for id in self.node_ids() {
            if let Some(node) = self.node(id) {
                colors.push(node.color);
            }
        }
        colors
    }

    /// `BKE_grease_pencil_copy_parameters` / copy-for-eval.
    pub fn copy_for_eval(&self) -> GreasePencil {
        let mut copy = self.clone();
        copy.initialize_drawing_user_counts();
        copy
    }

    /// `BKE_grease_pencil_vgroup_name_update`.
    pub fn vgroup_name_update(&mut self, old_name: &str, new_name: &str) {
        for name in self.vertex_group_names.iter_mut() {
            if name == old_name {
                *name = new_name.to_string();
            }
        }
    }

    /// `BKE_grease_pencil_references_cyclic_check` (single level here):
    /// whether any drawing reference points back at this data-block.
    pub fn references_cyclic_check(&self, reference_name: &str) -> bool {
        self.drawings.iter().any(|drawing| {
            matches!(drawing, DrawingBase::Reference { id_name } if id_name == reference_name)
        })
    }
}

/// Stroke types for `set_stroke_type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrokeType {
    Stroke,
    Fill,
    Both,
}

/// `set_stroke_type` over a drawing's strokes. `hide_stroke` and
/// `fill_opacity` are returned as the resulting per-curve arrays.
pub fn set_stroke_type(
    strokes: &mut Strokes,
    selection: &[bool],
    stroke_type: StrokeType,
    hide_stroke: &mut Vec<bool>,
    fill_opacity: &mut Vec<f32>,
) {
    let curves_num = strokes.curves_num();
    hide_stroke.resize(curves_num, false);
    fill_opacity.resize(curves_num, 0.0);
    strokes.fill_ids.resize(curves_num, 0);
    let selected = |i: usize| selection.get(i).copied().unwrap_or(false);
    match stroke_type {
        StrokeType::Stroke => {
            for i in 0..curves_num {
                if selected(i) {
                    hide_stroke[i] = false;
                    strokes.fill_ids[i] = 0;
                }
            }
        }
        StrokeType::Fill => {
            for i in 0..curves_num {
                if selected(i) {
                    hide_stroke[i] = true;
                }
            }
        }
        StrokeType::Both => {
            for i in 0..curves_num {
                if selected(i) {
                    hide_stroke[i] = false;
                }
            }
        }
    }
    if matches!(stroke_type, StrokeType::Fill | StrokeType::Both) {
        // Each selected non-fill stroke becomes a new fill with a fresh id.
        let mut next_id = strokes.fill_ids.iter().copied().max().unwrap_or(0) + 1;
        for i in 0..curves_num {
            if selected(i) && strokes.fill_ids[i] == 0 {
                strokes.fill_ids[i] = next_id;
                next_id += 1;
                fill_opacity[i] = 1.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gp_with_layer() -> (GreasePencil, usize) {
        let mut gp = GreasePencil::new("GP");
        let layer = gp.add_layer("Sketch");
        (gp, layer)
    }

    #[test]
    fn layer_frame_hold_semantics() {
        let mut layer = Layer::new();
        assert!(layer.add_frame(1).is_some());
        assert!(layer.add_frame(1).is_none());
        assert!(layer.add_frame(10).is_some());
        assert_eq!(layer.drawing_index_at(5), 0);
        assert_eq!(layer.start_frame_at(5), Some(1));
        assert_eq!(layer.get_frame_duration_at(5), 0); // implicit hold
        assert_eq!(layer.sorted_keys(), vec![1, 10]);
        assert!(layer.remove_frame(1));
        assert_eq!(layer.drawing_index_at(5), -1);
        assert!(!layer.remove_frame(1));
    }

    #[test]
    fn insert_duplicate_remove_frames_user_counts() {
        let (mut gp, layer) = gp_with_layer();
        let drawing = gp.insert_frame(layer, 1, 0).expect("drawing");
        gp.drawing_mut(drawing)
            .unwrap()
            .strokes
            .add_stroke(&[[0.0; 3], [1.0, 0.0, 0.0]], CurveType::Poly, false);
        assert!(gp.validate_drawing_user_counts());
        // Instance duplicate shares the drawing.
        assert!(gp.insert_duplicate_frame(layer, 1, 5, true));
        assert_eq!(gp.drawings.len(), 1);
        assert_eq!(gp.drawing(0).unwrap().user_count, 2);
        // Copy duplicate creates a new drawing.
        assert!(gp.insert_duplicate_frame(layer, 1, 9, false));
        assert_eq!(gp.drawings.len(), 2);
        assert!(gp.validate_drawing_user_counts());
        assert!(gp.remove_frames(layer, &[1, 5]));
        assert_eq!(gp.drawings.len(), 1);
        assert!(gp.validate_drawing_user_counts());
        assert_eq!(gp.stroke_point_count(), 2);
    }

    #[test]
    fn move_frames_and_end_frame_conversion() {
        let (mut gp, layer) = gp_with_layer();
        gp.insert_frame(layer, 1, 0);
        gp.insert_frame(layer, 10, 0);
        let mut destinations = BTreeMap::new();
        destinations.insert(1, 3);
        gp.move_frames(layer, &destinations, &BTreeMap::new());
        assert_eq!(gp.layer(layer).unwrap().sorted_keys(), vec![3, 10]);
        // Legacy end frame becomes an implicit hold on an empty drawing.
        gp.layer_mut(layer).unwrap().frames.insert(20, Frame::end());
        assert_eq!(gp.replace_end_frames_after_read(), 1);
        let frame = gp.layer(layer).unwrap().frames[&20];
        assert!(frame.is_implicit_hold());
        assert!(!frame.is_end());
    }

    #[test]
    fn layer_tree_groups_and_removal() {
        let mut gp = GreasePencil::new("GP");
        let group = gp.add_layer_group("Group");
        let a = gp.add_layer_to_group(group, "A");
        let b = gp.add_layer("B");
        let a2 = gp.add_layer("A");
        assert_eq!(gp.node(a2).unwrap().name, "A.001");
        assert_eq!(gp.layers_num(), 3);
        assert_eq!(gp.get_layer_index(b), Some(1));
        gp.set_active_node(Some(a));
        gp.remove_layer(a);
        assert_eq!(gp.layers_num(), 2);
        assert!(gp.get_active_node().is_some());
        gp.remove_group(group, true);
        assert_eq!(gp.group_ids().len(), 0);
        assert!(gp.print_layer_tree().contains("Layer \"B\""));
        // Rename makes names unique.
        assert_eq!(gp.rename_node(b, "A.001"), "A.001.001");
    }

    #[test]
    fn drawing_caches_normals_and_fills() {
        let mut drawing = Drawing::new();
        drawing.strokes.add_stroke(
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            CurveType::Poly,
            true,
        );
        drawing.strokes.fill_ids[0] = 1;
        let normal = drawing.curve_plane_normals()[0];
        assert!(normal[2].abs() > 0.99);
        assert_eq!(drawing.fills().unwrap().groups_num(), 1);
        assert_eq!(drawing.triangles().unwrap().data.len(), 2);
        assert_eq!(drawing.texture_matrices().len(), 1);
        drawing.tag_positions_changed();
        assert_eq!(drawing.curve_plane_normals().len(), 1);
    }

    #[test]
    fn bounds_materials_and_coords() {
        let (mut gp, layer) = gp_with_layer();
        let drawing = gp.insert_frame(layer, 1, 0).unwrap();
        {
            let strokes = &mut gp.drawing_mut(drawing).unwrap().strokes;
            strokes.add_stroke(&[[0.0; 3], [2.0, 0.0, 0.0]], CurveType::Poly, false);
            strokes.material_indices[0] = 2;
        }
        gp.eval_frame = 1;
        let bounds = gp.bounds_min_max_eval(false).unwrap();
        assert_eq!(bounds.max[0], 2.0);
        assert_eq!(gp.material_index_max(), Some(2));
        assert!(gp.material_index_used(2));
        gp.material_remap(&[0, 1, 5]);
        assert_eq!(gp.material_index_max(), Some(5));
        let (positions, radii) = gp.point_coords_get();
        assert_eq!(positions.len(), 2);
        assert_eq!(radii.len(), 2);
        gp.point_coords_apply(&[[1.0, 1.0, 1.0], [3.0, 1.0, 1.0]], &[0.5, 0.5]);
        let (positions, _) = gp.point_coords_get();
        assert_eq!(positions[0], [1.0, 1.0, 1.0]);
    }

    #[test]
    fn eval_layers_and_adjustments() {
        let mut gp = GreasePencil::new("GP");
        let visible = gp.add_layer("Visible");
        let hidden = gp.add_layer("Hidden");
        gp.insert_frame(visible, 1, 0);
        gp.insert_frame(hidden, 1, 0);
        gp.layer_mut(hidden).unwrap().hide = true;
        gp.layer_radius_offsets = Some(vec![0.1, 0.2]);
        gp.eval_frame = 1;
        gp.do_layer_adjustments();
        let drawing_index = gp.layer(visible).unwrap().drawing_index_at(1) as usize;
        gp.drawing_mut(drawing_index)
            .unwrap()
            .strokes
            .add_stroke(&[[0.0; 3]], CurveType::Poly, false);
        gp.evaluate_layers();
        assert_eq!(gp.layers_num(), 1);
        assert_eq!(gp.layer(visible).unwrap().orig_layer_index, 0);
    }

    #[test]
    fn set_stroke_type_assigns_fill_ids() {
        let mut strokes = Strokes::new();
        strokes.add_stroke(&[[0.0; 3], [1.0, 0.0, 0.0]], CurveType::Poly, false);
        strokes.add_stroke(&[[0.0; 3], [0.0, 1.0, 0.0]], CurveType::Poly, false);
        let mut hide = Vec::new();
        let mut opacity = Vec::new();
        set_stroke_type(
            &mut strokes,
            &[true, false],
            StrokeType::Fill,
            &mut hide,
            &mut opacity,
        );
        assert!(hide[0]);
        assert_ne!(strokes.fill_ids[0], 0);
        assert_eq!(strokes.fill_ids[1], 0);
        assert_eq!(opacity[0], 1.0);
        set_stroke_type(
            &mut strokes,
            &[true, false],
            StrokeType::Stroke,
            &mut hide,
            &mut opacity,
        );
        assert!(!hide[0]);
        assert_eq!(strokes.fill_ids[0], 0);
    }
}
