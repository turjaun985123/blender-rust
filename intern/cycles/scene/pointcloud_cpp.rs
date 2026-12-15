//! Rust mirror of upstream `intern/cycles/scene/pointcloud.cpp`.
//!
//! Point-cloud geometry over stand-in attribute arrays: bounds, motion
//! interpolation, transform application, shader packing, Gaussian
//! splat radius estimation and missing-attribute creation. The generic
//! attribute store / BVH / TBB parallelisation are external; the
//! per-point math and control flow are implemented directly.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/pointcloud.cpp";
pub const ORIGINAL_LINES: u32 = 408;
pub const STATUS: &str = "written-partial";
// Omissions: generic Attribute store (named/typed/motion-step storage is
// flattened into typed vectors here), BVH packing beyond shader ids,
// TBB parallel_for (serial equivalent), UDIM tile computation from UV
// attribute values (map selection logic only).

use std::collections::BTreeSet;

pub const NODE_TYPE_NAME: &str = "pointcloud";
pub const DEFAULT_GSPLAT_RADIANCE_BASE: Float4 =
    Float4 { x: 0.0, y: 0.0, z: 0.0, w: 0.5 };
pub const DEFAULT_GSPLAT_SCALE: Float3 = Float3 { x: 1e-3, y: 1e-3, z: 1e-3 };
pub const IDENTITY_QUATERNION: Float4 = Float4 { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
/// Minimum Gaussian response captured by the bounding radius.
pub const GSPLAT_ALPHA_MIN: f32 = 0.01;

pub mod primitive {
    pub const POINT: u32 = 1 << 3;
    pub const GSPLAT: u32 = 1 << 6;
    pub const MOTION: u32 = 1 << 7;
    pub const MOTION_POINT: u32 = POINT | MOTION;
    pub const MOTION_GSPLAT: u32 = GSPLAT | MOTION;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self {
            x: (1.0 - t) * self.x + t * o.x,
            y: (1.0 - t) * self.y + t * o.y,
            z: (1.0 - t) * self.z + t * o.z,
            w: (1.0 - t) * self.w + t * o.w,
        }
    }
}

/// Row-major 3x4 affine transform stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub rows: [[f32; 4]; 3] }
impl Transform {
    pub const IDENTITY: Self = Self { rows: [
        [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]] };
    pub fn translation(x: f32, y: f32, z: f32) -> Self {
        let mut t = Self::IDENTITY;
        t.rows[0][3] = x; t.rows[1][3] = y; t.rows[2][3] = z;
        t
    }
    pub fn uniform_scale(s: f32) -> Self {
        Self { rows: [[s, 0.0, 0.0, 0.0], [0.0, s, 0.0, 0.0], [0.0, 0.0, s, 0.0]] }
    }
    pub fn point(&self, p: Float3) -> Float3 {
        Float3::new(
            self.rows[0][0] * p.x + self.rows[0][1] * p.y
                + self.rows[0][2] * p.z + self.rows[0][3],
            self.rows[1][0] * p.x + self.rows[1][1] * p.y
                + self.rows[1][2] * p.z + self.rows[1][3],
            self.rows[2][0] * p.x + self.rows[2][1] * p.y
                + self.rows[2][2] * p.z + self.rows[2][3])
    }
    pub fn column(&self, c: usize) -> Float3 {
        Float3::new(self.rows[0][c], self.rows[1][c], self.rows[2][c])
    }
    /// Cube root of |det| of the linear part: uniform-scale estimate.
    pub fn volume_scale(&self) -> f32 {
        let (a, b, c) = (self.column(0), self.column(1), self.column(2));
        let cross = Float3::new(
            a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x);
        let det = cross.x * c.x + cross.y * c.y + cross.z * c.z;
        det.abs().powf(1.0 / 3.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl BoundBox {
    pub const EMPTY: Self = Self {
        min: Float3 { x: f32::INFINITY, y: f32::INFINITY, z: f32::INFINITY },
        max: Float3 { x: f32::NEG_INFINITY, y: f32::NEG_INFINITY, z: f32::NEG_INFINITY },
    };
    pub fn valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y
            && self.min.z <= self.max.z && self.min.is_finite() && self.max.is_finite()
    }
    pub fn grow_point(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y),
                               self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y),
                               self.max.z.max(p.z));
    }
    pub fn grow(&mut self, p: Float3, radius: f32) {
        self.grow_point(Float3::new(p.x - radius, p.y - radius, p.z - radius));
        self.grow_point(Float3::new(p.x + radius, p.y + radius, p.z + radius));
    }
    /// Grow skipping non-finite coordinates.
    pub fn grow_safe(&mut self, p: Float3, radius: f32) {
        if p.is_finite() && radius.is_finite() { self.grow(p, radius); }
    }
    pub fn size(&self) -> Float3 {
        Float3::new(self.max.x - self.min.x, self.max.y - self.min.y,
                    self.max.z - self.min.z)
    }
}
impl Default for BoundBox {
    fn default() -> Self { Self::EMPTY }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum RenderAs { Points = 0, GaussianSplats = 1 }
impl Default for RenderAs { fn default() -> Self { Self::Points } }

/// Point handle with bounds/motion helpers over attribute slices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point { pub index: usize }
impl Point {
    pub fn bounds_grow(&self, points: &[Float3], radius: &[f32],
                       bounds: &mut BoundBox) {
        bounds.grow(points[self.index], radius[self.index]);
    }
    pub fn bounds_grow_aligned(&self, points: &[Float3], radius: &[f32],
                               aligned_space: &Transform, bounds: &mut BoundBox) {
        bounds.grow(aligned_space.point(points[self.index]), radius[self.index]);
    }
    pub fn bounds_grow_float4(point: Float4, bounds: &mut BoundBox) {
        bounds.grow(point.xyz(), point.w);
    }
    /// Position+radius at a motion step. `motion_positions[step]` is the
    /// full array for that step; step 0 is the center step.
    pub fn point_for_step(&self, radius: &[f32],
                          motion_positions: &[Vec<Float3>],
                          motion_radius: Option<&[Vec<f32>]>,
                          step: usize) -> Float4 {
        let p = motion_positions[step][self.index];
        let r = match motion_radius {
            Some(mr) => mr[step][self.index],
            None => radius[self.index],
        };
        Float4 { x: p.x, y: p.y, z: p.z, w: r }
    }
    /// Interpolated motion key at normalized time in [0, 1] over steps.
    pub fn motion_key(&self, radius: &[f32],
                      motion_positions: &[Vec<Float3>],
                      motion_radius: Option<&[Vec<f32>]>,
                      time: f32) -> Float4 {
        let num_steps = motion_positions.len();
        let max_step = num_steps - 1;
        let step = ((time * max_step as f32) as usize).min(max_step - 1);
        let t = time * max_step as f32 - step as f32;
        let curr = self.point_for_step(radius, motion_positions, motion_radius, step);
        let next = self.point_for_step(radius, motion_positions, motion_radius, step + 1);
        curr.lerp(next, t)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCloud {
    pub name: String,
    pub shader: Vec<i32>,
    pub render_as: RenderAs,
    pub positions: Vec<Float3>,
    pub radius: Vec<f32>,
    /// Extra motion steps (step arrays after the center step).
    pub motion_positions: Vec<Vec<Float3>>,
    pub motion_radius: Vec<Vec<f32>>,
    pub gsplat_radiance_base: Option<Vec<Float4>>,
    pub gsplat_scale: Option<Vec<Float3>>,
    pub gsplat_rotation: Option<Vec<Float4>>,
    pub motion_gsplat_radiance_base: Vec<Vec<Float4>>,
    pub motion_gsplat_scale: Vec<Vec<Float3>>,
    pub motion_gsplat_rotation: Vec<Vec<Float4>>,
    pub used_shaders: Vec<i32>,
    pub bounds: BoundBox,
    pub use_motion_blur: bool,
    pub position_modified: bool,
    pub radius_modified: bool,
    pub shader_modified: bool,
    /// UV attribute name -> tiles, for get_uv_tiles stand-in.
    pub uv_tiles: Vec<(String, BTreeSet<i32>)>,
}
impl PointCloud {
    pub fn new() -> Self { Self::default() }
    pub fn num_points(&self) -> usize { self.positions.len() }
    pub fn has_motion_blur(&self) -> bool {
        self.use_motion_blur && !self.motion_positions.is_empty()
    }
    fn tag_all(&mut self) {
        self.position_modified = true;
        self.radius_modified = true;
        self.shader_modified = true;
    }
    pub fn resize(&mut self, numpoints: usize) {
        self.positions.resize(numpoints, Float3::default());
        self.radius.resize(numpoints, 0.0);
        self.shader.resize(numpoints, 0);
        self.tag_all();
    }
    pub fn clear(&mut self, preserve_shaders: bool) {
        if !preserve_shaders { self.used_shaders.clear(); }
        self.shader.clear();
        self.positions.clear();
        self.radius.clear();
        self.motion_positions.clear();
        self.motion_radius.clear();
        self.gsplat_radiance_base = None;
        self.gsplat_scale = None;
        self.gsplat_rotation = None;
        self.tag_all();
    }
    pub fn clear_non_sockets(&mut self) { self.clear(true); }

    /// Copy center-step values into motion step `motion_step`
    /// (attribute step index is motion_step + 1 upstream).
    pub fn copy_center_to_motion_step(&mut self, motion_step: usize) {
        if motion_step < self.motion_positions.len() {
            self.motion_positions[motion_step] = self.positions.clone();
        }
        if motion_step < self.motion_radius.len() {
            self.motion_radius[motion_step] = self.radius.clone();
        }
        if let (Some(center), Some(step)) = (
            &self.gsplat_radiance_base,
            self.motion_gsplat_radiance_base.get_mut(motion_step)) {
            *step = center.clone();
        }
        if let (Some(center), Some(step)) = (
            &self.gsplat_scale, self.motion_gsplat_scale.get_mut(motion_step)) {
            *step = center.clone();
        }
        if let (Some(center), Some(step)) = (
            &self.gsplat_rotation,
            self.motion_gsplat_rotation.get_mut(motion_step)) {
            *step = center.clone();
        }
    }

    pub fn get_uv_tiles(&self, map: &str, tiles: &mut BTreeSet<i32>) {
        // Empty map name selects the standard UV attribute upstream.
        let key = if map.is_empty() { "UV" } else { map };
        if let Some((_, found)) = self.uv_tiles.iter().find(|(n, _)| n == key) {
            tiles.extend(found.iter().copied());
        }
    }

    pub fn compute_bounds(&mut self) {
        let mut bnds = BoundBox::EMPTY;
        let n = self.num_points();
        if n > 0 {
            for i in 0..n { bnds.grow(self.positions[i], self.radius[i]); }
            if self.has_motion_blur() {
                for (step, positions) in self.motion_positions.iter().enumerate() {
                    for i in 0..n {
                        let r = self.motion_radius.get(step)
                            .map(|mr| mr[i]).unwrap_or(self.radius[i]);
                        bnds.grow(positions[i], r);
                    }
                }
            }
            if !bnds.valid() {
                // Retry skipping NaN/inf coordinates.
                bnds = BoundBox::EMPTY;
                for i in 0..n { bnds.grow_safe(self.positions[i], self.radius[i]); }
                if self.has_motion_blur() {
                    for (step, positions) in self.motion_positions.iter().enumerate() {
                        for i in 0..n {
                            let r = self.motion_radius.get(step)
                                .map(|mr| mr[i]).unwrap_or(self.radius[i]);
                            bnds.grow_safe(positions[i], r);
                        }
                    }
                }
            }
        }
        if !bnds.valid() {
            bnds.grow_point(Float3::default());
        }
        self.bounds = bnds;
    }

    pub fn apply_transform(&mut self, tfm: &Transform, apply_to_motion: bool) {
        let scalar = tfm.volume_scale();
        for i in 0..self.num_points() {
            self.positions[i] = tfm.point(self.positions[i]);
            self.radius[i] *= scalar;
        }
        if apply_to_motion {
            for positions in &mut self.motion_positions {
                for p in positions.iter_mut() { *p = tfm.point(*p); }
            }
            for radii in &mut self.motion_radius {
                for r in radii.iter_mut() { *r *= scalar; }
            }
        }
    }

    /// Packed shader id per point; out-of-range shader index falls back
    /// to the default (gsplat or surface) shader id supplied by caller.
    /// `shader_id_of` maps a used-shader entry to its kernel id.
    pub fn pack(&self, default_shader_id: u32,
                shader_id_of: impl Fn(i32) -> u32) -> Vec<u32> {
        let mut packed = Vec::with_capacity(self.num_points());
        let mut shader_id = 0u32;
        let mut last_shader: i32 = -1;
        for &shader_index in &self.shader {
            if last_shader != shader_index {
                last_shader = shader_index;
                shader_id = if (last_shader as usize) < self.used_shaders.len()
                    && last_shader >= 0 {
                    shader_id_of(self.used_shaders[last_shader as usize])
                } else {
                    default_shader_id
                };
            }
            packed.push(shader_id);
        }
        packed
    }

    pub fn primitive_type(&self) -> u32 {
        if self.render_as == RenderAs::GaussianSplats
            && self.gsplat_radiance_base.is_some()
            && self.gsplat_scale.is_some()
            && self.gsplat_rotation.is_some() {
            if self.has_motion_blur() { primitive::MOTION_GSPLAT }
            else { primitive::GSPLAT }
        } else if self.has_motion_blur() {
            primitive::MOTION_POINT
        } else {
            primitive::POINT
        }
    }

    pub fn update_gsplat_radii(&mut self) {
        if self.primitive_type() & primitive::GSPLAT == 0 { return; }
        let (Some(radiance), Some(scale)) =
            (&self.gsplat_radiance_base, &self.gsplat_scale) else { return };
        for i in 0..self.num_points() {
            self.radius[i] = estimate_gsplat_radius(radiance[i].w, scale[i]);
        }
        // Motion steps fall back to center-step data when absent.
        for step in 0..self.motion_radius.len() {
            for i in 0..self.num_points() {
                let opacity = self.motion_gsplat_radiance_base.get(step)
                    .map(|m| m[i].w).unwrap_or(radiance[i].w);
                let s = self.motion_gsplat_scale.get(step)
                    .map(|m| m[i]).unwrap_or(scale[i]);
                self.motion_radius[step][i] = estimate_gsplat_radius(opacity, s);
            }
        }
    }

    pub fn create_missing_gsplat_attributes(&mut self) {
        let n = self.num_points();
        if self.gsplat_radiance_base.is_none() {
            self.gsplat_radiance_base =
                Some(vec![DEFAULT_GSPLAT_RADIANCE_BASE; n]);
        }
        if self.gsplat_scale.is_none() {
            self.gsplat_scale = Some(vec![DEFAULT_GSPLAT_SCALE; n]);
        }
        if self.gsplat_rotation.is_none() {
            self.gsplat_rotation = Some(vec![IDENTITY_QUATERNION; n]);
        }
    }
}

/// Bounding radius for a Gaussian splat from opacity and scale:
/// `max(|scale|) * sqrt(2 * ln(opacity / ALPHA_MIN))`, 0 below alpha min.
pub fn estimate_gsplat_radius(opacity: f32, scale: Float3) -> f32 {
    if opacity < GSPLAT_ALPHA_MIN { return 0.0; }
    let factor = (2.0 * (opacity / GSPLAT_ALPHA_MIN).ln()).sqrt();
    let scaled = Float3::new(factor * scale.x, factor * scale.y, factor * scale.z);
    scaled.x.abs().max(scaled.y.abs()).max(scaled.z.abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cloud() -> PointCloud {
        let mut pc = PointCloud::new();
        pc.resize(2);
        pc.positions = vec![Float3::new(0.0, 0.0, 0.0), Float3::new(2.0, 0.0, 0.0)];
        pc.radius = vec![0.5, 1.0];
        pc
    }
    #[test]
    fn bounds_and_empty_bounds() {
        let mut pc = cloud();
        pc.compute_bounds();
        assert_eq!(pc.bounds.min.x, -0.5);
        assert_eq!(pc.bounds.max.x, 3.0);
        let mut empty = PointCloud::new();
        empty.compute_bounds();
        assert_eq!(empty.bounds.min, Float3::default());
        assert_eq!(empty.bounds.max, Float3::default());
    }
    #[test]
    fn bounds_skip_nan() {
        let mut pc = cloud();
        pc.positions[0].x = f32::NAN;
        pc.compute_bounds();
        assert!(pc.bounds.valid());
        assert_eq!(pc.bounds.min.x, 1.0);
    }
    #[test]
    fn apply_transform_scales_radius() {
        let mut pc = cloud();
        pc.apply_transform(&Transform::uniform_scale(2.0), false);
        assert_eq!(pc.positions[1].x, 4.0);
        assert_eq!(pc.radius, vec![1.0, 2.0]);
    }
    #[test]
    fn motion_key_interpolates() {
        let point = Point { index: 0 };
        let steps = vec![
            vec![Float3::new(0.0, 0.0, 0.0)],
            vec![Float3::new(2.0, 0.0, 0.0)],
            vec![Float3::new(4.0, 0.0, 0.0)],
        ];
        let key = point.motion_key(&[1.0], &steps, None, 0.25);
        assert_eq!(key.x, 1.0);
        assert_eq!(key.w, 1.0);
    }
    #[test]
    fn pack_fallback_and_cache() {
        let mut pc = cloud();
        pc.shader = vec![0, 5];
        pc.used_shaders = vec![42];
        let packed = pc.pack(7, |s| s as u32 + 100);
        assert_eq!(packed, vec![142, 7]);
    }
    #[test]
    fn gsplat_defaults_and_radius() {
        let mut pc = cloud();
        pc.render_as = RenderAs::GaussianSplats;
        pc.create_missing_gsplat_attributes();
        assert_eq!(pc.primitive_type(), primitive::GSPLAT);
        assert_eq!(pc.gsplat_radiance_base.as_ref().unwrap()[0].w, 0.5);
        pc.update_gsplat_radii();
        // opacity 0.5, scale 1e-3: factor sqrt(2 ln 50) ~= 2.797
        assert!((pc.radius[0] - 0.002797).abs() < 1e-5);
        assert_eq!(estimate_gsplat_radius(0.001, DEFAULT_GSPLAT_SCALE), 0.0);
    }
    #[test]
    fn clear_and_resize_tag() {
        let mut pc = cloud();
        pc.clear(false);
        assert_eq!(pc.num_points(), 0);
        assert!(pc.position_modified && pc.radius_modified && pc.shader_modified);
    }
}
