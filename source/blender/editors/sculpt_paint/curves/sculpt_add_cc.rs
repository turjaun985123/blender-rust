//! Curves sculpt "add" brush: sampling strategies + add-curves inputs.
//! Geometry/BVH work is modelled over stand-ins with the same decisions:
//! validation order, add_amount==1 centre sampling, projected vs spherical
//! sampling, symmetry, interpolation flags and fallbacks, iteration caps.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/curves/sculpt_add.cc";
pub const ORIGINAL_LINES: u32 = 506;
pub const STATUS: &str = "written-partial: BVH raycast/range query, mesh surface sampling and GEO_add_curves_on_mesh geometry construction omitted";

pub const MAX_PROJECTED_ITERATIONS: usize = 100;
pub const MAX_SPHERICAL_ITERATIONS: usize = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length(); if l > 0.0 { self.scale(1.0/l) } else { Self::default() }
    }
    pub fn distance_sq(self, o: Self) -> f32 { self.sub(o).dot(self.sub(o)) }
}

/// Brush settings subset (CurvesSculptBrushSettings / flag bits).
pub mod brush_flag {
    pub const INTERPOLATE_LENGTH: u32 = 1 << 0;
    pub const INTERPOLATE_RADIUS: u32 = 1 << 1;
    pub const INTERPOLATE_SHAPE: u32 = 1 << 2;
    pub const INTERPOLATE_POINT_COUNT: u32 = 1 << 3;
}
#[derive(Clone, Copy, Debug)]
pub struct BrushSettings {
    pub add_amount: i32, pub flag: u32,
    pub curve_length: f32, pub curve_radius: f32, pub points_per_curve: i32,
    pub use_front_face: bool, pub use_projected_falloff: bool,
}
impl Default for BrushSettings {
    fn default() -> Self { Self { add_amount: 10, flag: 0, curve_length: 0.1,
        curve_radius: 0.01, points_per_curve: 8, use_front_face: false,
        use_projected_falloff: false } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddError {
    MissingSurface, SurfaceNotMesh, EmptyOriginalSurface, EmptyEvaluatedSurface,
    MissingUvMapOriginal, MissingUvMapEvaluated, InvalidUvMap,
}
impl AddError {
    pub fn report(&self) -> &'static str {
        match self {
            Self::MissingSurface | Self::SurfaceNotMesh => "Curves object has no surface mesh",
            Self::EmptyOriginalSurface => "Surface mesh is empty",
            Self::EmptyEvaluatedSurface => "Evaluated surface mesh is empty",
            Self::MissingUvMapOriginal => "Surface UV map not found on original mesh",
            Self::MissingUvMapEvaluated => "Surface UV map not found on evaluated mesh",
            Self::InvalidUvMap => "Invalid UV map on surface mesh",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SurfaceState {
    pub has_surface: bool, pub surface_is_mesh: bool,
    pub original_empty: bool, pub evaluated_empty: bool,
    pub has_uv_map_name: bool, pub uv_on_original: bool, pub uv_on_evaluated: bool,
}
/// Validation order in AddOperationExecutor::execute.
pub fn validate(s: &SurfaceState) -> Result<(), AddError> {
    if !s.has_surface { return Err(AddError::MissingSurface); }
    if !s.surface_is_mesh { return Err(AddError::SurfaceNotMesh); }
    if s.original_empty { return Err(AddError::EmptyOriginalSurface); }
    if s.evaluated_empty { return Err(AddError::EmptyEvaluatedSurface); }
    if s.has_uv_map_name {
        if !s.uv_on_original { return Err(AddError::MissingUvMapOriginal); }
        if !s.uv_on_evaluated { return Err(AddError::MissingUvMapEvaluated); }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplingStrategy { Center, Projected, Spherical }
/// add_amount==1 samples exactly at mouse; otherwise projected falloff
/// setting chooses projected rays vs 3D spherical sampling.
pub fn sampling_strategy(add_amount: i32, use_projected: bool) -> Option<SamplingStrategy> {
    if add_amount <= 0 { None }
    else if add_amount == 1 { Some(SamplingStrategy::Center) }
    else if use_projected { Some(SamplingStrategy::Projected) }
    else { Some(SamplingStrategy::Spherical) }
}
pub fn effective_add_amount(settings: &BrushSettings) -> usize {
    settings.add_amount.max(0) as usize
}

/// AddCurvesOnMeshInputs decision fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AddInputs {
    pub interpolate_length: bool, pub interpolate_radius: bool,
    pub interpolate_shape: bool, pub interpolate_point_count: bool,
    pub interpolate_resolution: bool,
    pub fallback_curve_length: f32, pub fallback_curve_radius: f32,
    pub fallback_point_count: usize,
}
pub fn add_inputs(settings: &BrushSettings, has_resolution_attribute: bool) -> AddInputs {
    AddInputs {
        interpolate_length: settings.flag & brush_flag::INTERPOLATE_LENGTH != 0,
        interpolate_radius: settings.flag & brush_flag::INTERPOLATE_RADIUS != 0,
        interpolate_shape: settings.flag & brush_flag::INTERPOLATE_SHAPE != 0,
        interpolate_point_count: settings.flag & brush_flag::INTERPOLATE_POINT_COUNT != 0,
        interpolate_resolution: has_resolution_attribute,
        fallback_curve_length: settings.curve_length,
        fallback_curve_radius: settings.curve_radius,
        fallback_point_count: settings.points_per_curve.max(2) as usize,
    }
}
impl AddInputs {
    /// KD-tree of old roots is built only if some interpolation is on.
    pub fn needs_root_kdtree(&self) -> bool {
        self.interpolate_length || self.interpolate_radius || self.interpolate_shape
            || self.interpolate_point_count || self.interpolate_resolution
    }
}

/// Symmetry: mirror transforms as sign flips per axis (X/Y/Z bits).
pub fn symmetry_signs(symmetry_bits: u32) -> Vec<Vec3> {
    let mut out = vec![Vec3::new(1.0, 1.0, 1.0)];
    for axis in 0..3 {
        if symmetry_bits & (1 << axis) != 0 {
            let existing = out.clone();
            for mut s in existing {
                match axis { 0 => s.x = -s.x, 1 => s.y = -s.y, _ => s.z = -s.z }
                out.push(s);
            }
        }
    }
    out
}
pub fn apply_symmetry(p: Vec3, sign: Vec3) -> Vec3 {
    Vec3::new(p.x * sign.x, p.y * sign.y, p.z * sign.z)
}

/// Barycentric coordinates in a triangle (compute_bary_coord_in_triangle).
pub fn barycentric(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let v0 = b.sub(a); let v1 = c.sub(a); let v2 = p.sub(a);
    let d00 = v0.dot(v0); let d01 = v0.dot(v1); let d11 = v1.dot(v1);
    let d20 = v2.dot(v0); let d21 = v2.dot(v1);
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < f32::EPSILON { return Vec3::new(1.0, 0.0, 0.0); }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    Vec3::new(1.0 - v - w, v, w)
}
pub fn sample_corner_uv(uvs: [Vec2; 3], bary: Vec3) -> Vec2 {
    Vec2 { x: uvs[0].x*bary.x + uvs[1].x*bary.y + uvs[2].x*bary.z,
           y: uvs[0].y*bary.x + uvs[1].y*bary.y + uvs[2].y*bary.z }
}
pub fn triangle_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let u = b.sub(a); let v = c.sub(a);
    Vec3::new(u.y*v.z - u.z*v.y, u.z*v.x - u.x*v.z, u.x*v.y - u.y*v.x).normalized()
}
/// Front-face culling in spherical sampling: keep triangles facing viewer
/// when use_front_face (normal opposing view direction).
pub fn triangle_accepted(normal: Vec3, view_direction: Vec3, use_front_face: bool) -> bool {
    !use_front_face || normal.dot(view_direction) < 0.0
}
/// Spherical sampling density: add_amount over brush disc area.
pub fn approximate_density(add_amount: usize, brush_radius: f32) -> f32 {
    let area = std::f32::consts::PI * brush_radius * brush_radius;
    if area > 0.0 { add_amount as f32 / area } else { 0.0 }
}

/// Deterministic RNG stand-in (xorshift) for trimming oversampled points:
/// spherical sampling removes random excess until exactly add_amount remain.
pub struct Rng(pub u64);
impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = if self.0 == 0 { 0x9E3779B97F4A7C15 } else { self.0 };
        x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x
    }
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { (self.next_u64() % n as u64) as usize }
    }
}
pub fn trim_to_amount<T>(items: &mut Vec<T>, old_amount: usize, add_amount: usize, rng: &mut Rng) {
    while items.len() > old_amount + add_amount {
        let idx = old_amount + rng.below(add_amount.max(1));
        if idx < items.len() { items.remove(idx); } else { items.pop(); }
    }
}

/// Root KD-tree stand-in: brute-force nearest root (same query semantics:
/// closest existing curve root for interpolation).
#[derive(Clone, Debug, Default)]
pub struct CurveRoots { pub positions: Vec<Vec3> }
impl CurveRoots {
    pub fn nearest(&self, p: Vec3) -> Option<(usize, f32)> {
        self.positions.iter().enumerate()
            .map(|(i, &r)| (i, r.distance_sq(p)))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, d)| (i, d.sqrt()))
    }
}

/// AddOperation state: lazily built root tree, built at most once per stroke.
#[derive(Clone, Debug, Default)]
pub struct AddOperation {
    pub roots: Option<CurveRoots>,
    pub root_positions: Vec<Vec3>,
}
impl AddOperation {
    pub fn ensure_curve_roots_kdtree(&mut self, roots: Vec<Vec3>) {
        if self.roots.is_none() {
            self.root_positions = roots.clone();
            self.roots = Some(CurveRoots { positions: roots });
        }
    }
}

/// Executor outcome summary: notifications/tags applied on success.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExecuteOutcome {
    pub added_curves: usize, pub tag_geometry_recalc: bool,
    pub notify_geometry_data: bool, pub selection_filled_true: bool,
}
pub fn execute_outcome(sampled_uv_count: usize, uv_error: bool) -> Result<ExecuteOutcome, AddError> {
    if uv_error { return Err(AddError::InvalidUvMap); }
    Ok(ExecuteOutcome { added_curves: sampled_uv_count, tag_geometry_recalc: true,
        notify_geometry_data: true, selection_filled_true: sampled_uv_count > 0 })
}
/// Centre of new points bounds, remembered as stroke position (world).
pub fn bounds_center(points: &[Vec3]) -> Option<Vec3> {
    if points.is_empty() { return None; }
    let (mut mn, mut mx) = (points[0], points[0]);
    for p in points {
        mn = Vec3::new(mn.x.min(p.x), mn.y.min(p.y), mn.z.min(p.z));
        mx = Vec3::new(mx.x.max(p.x), mx.y.max(p.y), mx.z.max(p.z));
    }
    Some(mn.add(mx).scale(0.5))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn validation_order() {
        let ok = SurfaceState { has_surface: true, surface_is_mesh: true,
            original_empty: false, evaluated_empty: false,
            has_uv_map_name: true, uv_on_original: true, uv_on_evaluated: true };
        assert!(validate(&ok).is_ok());
        assert_eq!(validate(&SurfaceState { has_surface: false, ..ok }), Err(AddError::MissingSurface));
        assert_eq!(validate(&SurfaceState { uv_on_evaluated: false, ..ok }), Err(AddError::MissingUvMapEvaluated));
    }
    #[test] fn strategy_and_amount() {
        assert_eq!(sampling_strategy(0, false), None);
        assert_eq!(sampling_strategy(1, true), Some(SamplingStrategy::Center));
        assert_eq!(sampling_strategy(5, true), Some(SamplingStrategy::Projected));
        assert_eq!(sampling_strategy(5, false), Some(SamplingStrategy::Spherical));
        let s = BrushSettings { add_amount: -3, ..Default::default() };
        assert_eq!(effective_add_amount(&s), 0);
    }
    #[test] fn inputs_fallbacks() {
        let s = BrushSettings { flag: brush_flag::INTERPOLATE_LENGTH, points_per_curve: 1,
            ..Default::default() };
        let i = add_inputs(&s, false);
        assert!(i.interpolate_length && !i.interpolate_radius);
        assert_eq!(i.fallback_point_count, 2);
        assert!(i.needs_root_kdtree());
        assert!(!add_inputs(&BrushSettings::default(), false).needs_root_kdtree());
        assert!(add_inputs(&BrushSettings::default(), true).needs_root_kdtree());
    }
    #[test] fn symmetry_counts() {
        assert_eq!(symmetry_signs(0).len(), 1);
        assert_eq!(symmetry_signs(0b001).len(), 2);
        assert_eq!(symmetry_signs(0b111).len(), 8);
        assert_eq!(apply_symmetry(Vec3::new(1.0,2.0,3.0), Vec3::new(-1.0,1.0,1.0)),
                   Vec3::new(-1.0,2.0,3.0));
    }
    #[test] fn barycentric_and_uv() {
        let (a,b,c) = (Vec3::new(0.0,0.0,0.0), Vec3::new(1.0,0.0,0.0), Vec3::new(0.0,1.0,0.0));
        let bary = barycentric(Vec3::new(0.25,0.25,0.0), a, b, c);
        assert!((bary.x-0.5).abs() < 1e-6 && (bary.y-0.25).abs() < 1e-6);
        let uv = sample_corner_uv([Vec2{x:0.0,y:0.0},Vec2{x:1.0,y:0.0},Vec2{x:0.0,y:1.0}], bary);
        assert!((uv.x-0.25).abs() < 1e-6 && (uv.y-0.25).abs() < 1e-6);
        assert_eq!(triangle_normal(a,b,c), Vec3::new(0.0,0.0,1.0));
        assert!(triangle_accepted(Vec3::new(0.0,0.0,1.0), Vec3::new(0.0,0.0,-1.0), true));
        assert!(!triangle_accepted(Vec3::new(0.0,0.0,1.0), Vec3::new(0.0,0.0,1.0), true));
    }
    #[test] fn trim_and_roots_and_bounds() {
        let mut v: Vec<i32> = (0..20).collect(); let mut rng = Rng(42);
        trim_to_amount(&mut v, 2, 5, &mut rng); assert_eq!(v.len(), 7);
        assert_eq!(&v[..2], &[0,1]);
        let roots = CurveRoots { positions: vec![Vec3::new(0.0,0.0,0.0), Vec3::new(10.0,0.0,0.0)] };
        assert_eq!(roots.nearest(Vec3::new(9.0,0.0,0.0)).unwrap().0, 1);
        assert_eq!(bounds_center(&[Vec3::new(0.0,0.0,0.0), Vec3::new(2.0,4.0,6.0)]),
                   Some(Vec3::new(1.0,2.0,3.0)));
        let mut op = AddOperation::default();
        op.ensure_curve_roots_kdtree(vec![Vec3::default()]);
        op.ensure_curve_roots_kdtree(vec![Vec3::new(1.0,1.0,1.0), Vec3::default()]);
        assert_eq!(op.root_positions.len(), 1); // built once
    }
    #[test] fn density() {
        assert!((approximate_density(100, 1.0) - 100.0/std::f32::consts::PI).abs() < 1e-4);
        assert_eq!(approximate_density(10, 0.0), 0.0);
    }
}
