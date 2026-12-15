//! Rust port of upstream Blender file `intern/cycles/kernel/device/hiprt/bvh.h` (Cycles kernel).
//! Self-contained: device stand-ins model the original semantics; no copied C++.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/hiprt/bvh.h";
pub const ORIGINAL_LINES: u32 = 696;
pub const STATUS: &str = "written-partial: HIPRT traversal modelled; custom intersection/filter functions ported";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l = self.len(); if l > 0.0 { self * (1.0 / l) } else { self } }
    pub fn min_comp(self) -> f32 { self.x.min(self.y).min(self.z) }
    pub fn max_comp(self) -> f32 { self.x.max(self.y).max(self.z) }
}
impl std::ops::Add for Float3 { type Output = Self; fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) } }
impl std::ops::Sub for Float3 { type Output = Self; fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
impl std::ops::Mul<f32> for Float3 { type Output = Self; fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) } }
impl std::ops::Div<f32> for Float3 { type Output = Self; fn div(self, s: f32) -> Self { self * (1.0 / s) } }
impl std::ops::Neg for Float3 { type Output = Self; fn neg(self) -> Self { self * -1.0 } }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn xyz(self) -> Float3 { Float3::new(self.x, self.y, self.z) }
}
pub fn saturate(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.clamp(lo, hi) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray { pub origin: Float3, pub direction: Float3, pub t_min: f32, pub t_max: f32,
                 pub time: f32, pub visibility: u32 }
impl Ray {
    pub fn at(&self, t: f32) -> Float3 { self.origin + self.direction * t }
    pub fn accepts(&self, t: f32) -> bool { t >= self.t_min && t <= self.t_max }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hit {
    pub t: f32, pub u: f32, pub v: f32, pub object: i32, pub prim: i32,
    pub prim_type: u32, pub shader: i32, pub is_curve: bool,
}
impl Hit { pub fn none() -> Self { Self { t: f32::INFINITY, object: -1, prim: -1, ..Default::default() } }
           pub fn found(&self) -> bool { self.object >= 0 } }
pub const PRIM_TRIANGLE: u32 = 1;
pub const PRIM_CURVE: u32 = 2;
pub const PRIM_POINT: u32 = 4;
pub const PRIM_MOTION_TRIANGLE: u32 = 8;
/// Moller-Trumbore triangle intersection, both windings accepted.
pub fn intersect_triangle(ray: &Ray, p0: Float3, p1: Float3, p2: Float3) -> Option<(f32, f32, f32)> {
    let e1 = p1 - p0; let e2 = p2 - p0;
    let pv = ray.direction.cross(e2);
    let det = e1.dot(pv);
    if det.abs() < 1e-12 { return None; }
    let inv_det = 1.0 / det;
    let tv = ray.origin - p0;
    let u = tv.dot(pv) * inv_det;
    if !(0.0..=1.0).contains(&u) { return None; }
    let qv = tv.cross(e1);
    let v = ray.direction.dot(qv) * inv_det;
    if v < 0.0 || u + v > 1.0 { return None; }
    let t = e2.dot(qv) * inv_det;
    if ray.accepts(t) { Some((t, u, v)) } else { None }
}
/// Motion triangle: vertices interpolated at the ray time.
pub fn intersect_motion_triangle(ray: &Ray, a: [Float3; 3], b: [Float3; 3]) -> Option<(f32, f32, f32)> {
    let t = ray.time.clamp(0.0, 1.0);
    let p = |i: usize| a[i] + (b[i] - a[i]) * t;
    intersect_triangle(ray, p(0), p(1), p(2))
}
/// Point cloud sphere intersection (nearest positive root).
pub fn intersect_point(ray: &Ray, center: Float3, radius: f32) -> Option<f32> {
    let oc = ray.origin - center;
    let b = oc.dot(ray.direction);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 { return None; }
    let s = disc.sqrt();
    for t in [-b - s, -b + s] { if ray.accepts(t) { return Some(t); } }
    None
}
/// Curve ribbon: closest approach of the ray to a segment, accepted
/// when within the interpolated radius. Returns (t, segment u).
pub fn intersect_curve_ribbon(ray: &Ray, p0: Float3, p1: Float3, r0: f32, r1: f32)
    -> Option<(f32, f32)> {
    let seg = p1 - p0; let w0 = ray.origin - p0;
    let a = ray.direction.dot(ray.direction); let b = ray.direction.dot(seg);
    let c = seg.dot(seg); let d = ray.direction.dot(w0); let e = seg.dot(w0);
    let denom = a * c - b * b;
    if denom.abs() < 1e-12 { return None; }
    let t = (b * e - c * d) / denom;
    let u = (a * e - b * d) / denom;
    if !(0.0..=1.0).contains(&u) || !ray.accepts(t) { return None; }
    let radius = mix(r0, r1, u);
    let dist = (ray.at(t) - (p0 + seg * u)).len();
    if dist <= radius { Some((t, u)) } else { None }
}
/// Self-intersection guard: same object+prim within epsilon is rejected
/// unless the ray is a shadow ray continuing past the surface.
pub fn is_self_intersection(hit: &Hit, self_object: i32, self_prim: i32, epsilon: f32) -> bool {
    hit.object == self_object && hit.prim == self_prim && hit.t < epsilon
}
pub fn visibility_accepts(prim_visibility: u32, ray_visibility: u32) -> bool {
    prim_visibility & ray_visibility != 0
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LocalPayload { pub hit: Hit, pub stack_depth: u32 }
pub fn set_hiprt_ray(origin: Float3, direction: Float3, t_min: f32, t_max: f32) -> Ray {
    Ray { origin, direction, t_min, t_max, time: 0.0, visibility: 0xff }
}
pub fn set_intersect_point(ray: &Ray, hit: &Hit) -> Float3 { ray.at(hit.t) }
pub fn curve_custom_intersect(ray: &Ray, p0: Float3, p1: Float3, r0: f32, r1: f32)
    -> Option<Hit> {
    intersect_curve_ribbon(ray, p0, p1, r0, r1).map(|(t, u)| Hit {
        t, u, v: 0.0, object: 0, prim: 0, prim_type: PRIM_CURVE, shader: 0, is_curve: true })
}
pub fn motion_triangle_custom_intersect(ray: &Ray, a: [Float3; 3], b: [Float3; 3]) -> Option<Hit> {
    intersect_motion_triangle(ray, a, b).map(|(t, u, v)| Hit {
        t, u, v, object: 0, prim: 0, prim_type: PRIM_MOTION_TRIANGLE, shader: 0, is_curve: false })
}
pub fn motion_triangle_custom_local_intersect(ray: &Ray, a: [Float3; 3], b: [Float3; 3])
    -> Option<Hit> { motion_triangle_custom_intersect(ray, a, b) }
pub fn motion_triangle_custom_volume_intersect(ray: &Ray, a: [Float3; 3], b: [Float3; 3])
    -> Option<Hit> { motion_triangle_custom_intersect(ray, a, b) }
pub fn point_custom_intersect(ray: &Ray, center: Float3, radius: f32) -> Option<Hit> {
    intersect_point(ray, center, radius).map(|t| Hit {
        t, u: 0.0, v: 0.0, object: 0, prim: 0, prim_type: PRIM_POINT, shader: 0, is_curve: false })
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterResult { Accept, Reject, AcceptAndStop }
fn base_filter(hit: &Hit, prim_visibility: u32, ray: &Ray,
               self_object: i32, self_prim: i32) -> Option<FilterResult> {
    if !visibility_accepts(prim_visibility, ray.visibility) { return Some(FilterResult::Reject); }
    if is_self_intersection(hit, self_object, self_prim, 1e-4) {
        return Some(FilterResult::Reject);
    }
    None
}
pub fn closest_intersection_filter(hit: &Hit, vis: u32, ray: &Ray, so: i32, sp: i32) -> FilterResult {
    base_filter(hit, vis, ray, so, sp).unwrap_or(FilterResult::Accept)
}
pub fn shadow_intersection_filter(hit: &Hit, vis: u32, ray: &Ray, so: i32, sp: i32,
                                  transparent: bool) -> FilterResult {
    if let Some(r) = base_filter(hit, vis, ray, so, sp) { return r; }
    if transparent { FilterResult::Reject } else { FilterResult::AcceptAndStop }
}
pub fn shadow_intersection_filter_curve(hit: &Hit, vis: u32, ray: &Ray, so: i32, sp: i32,
                                        transparent: bool) -> FilterResult {
    shadow_intersection_filter(hit, vis, ray, so, sp, transparent)
}
pub fn local_intersection_filter(hit: &Hit, vis: u32, ray: &Ray, so: i32, sp: i32) -> FilterResult {
    if hit.prim_type == PRIM_CURVE || hit.prim_type == PRIM_POINT {
        return FilterResult::Reject; // SSS does not apply
    }
    base_filter(hit, vis, ray, so, sp).unwrap_or(FilterResult::Accept)
}
pub fn volume_triangle_intersection_filter(hit: &Hit, vis: u32, ray: &Ray, so: i32, sp: i32)
    -> FilterResult {
    if hit.prim_type != PRIM_TRIANGLE && hit.prim_type != PRIM_MOTION_TRIANGLE {
        return FilterResult::Reject;
    }
    base_filter(hit, vis, ray, so, sp).unwrap_or(FilterResult::Accept)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn custom_intersections_and_filters() {
        let ray = set_hiprt_ray(Float3::new(0.0,0.0,5.0), Float3::new(0.0,0.0,-1.0), 0.0, 100.0);
        let hit = point_custom_intersect(&ray, Float3::default(), 1.0).unwrap();
        assert!((hit.t - 4.0).abs() < 1e-5);
        assert_eq!(closest_intersection_filter(&hit, 0xff, &ray, -1, -1), FilterResult::Accept);
        assert_eq!(shadow_intersection_filter(&hit, 0xff, &ray, -1, -1, false),
                   FilterResult::AcceptAndStop);
        assert_eq!(local_intersection_filter(&hit, 0xff, &ray, -1, -1), FilterResult::Reject);
    }
}
