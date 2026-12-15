//! Camera projection library: panoramic mappings and view/UV conversion.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/shaders/eevee_camera_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 325;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: panoramic projection maths mirrored on CPU; GPU camera uniform layout is a descriptor";

/// Small 3-vector stand-in shared by the CPU mirrors in this file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalized(self) -> Self {
        let l = self.length();
        if l > 1e-8 { self * (1.0/l) } else { Self::ZERO }
    }
    pub fn map(self, f: impl Fn(f32)->f32) -> Self { Self::new(f(self.x), f(self.y), f(self.z)) }
    pub fn clamp(self, lo: f32, hi: f32) -> Self { self.map(|v| v.clamp(lo, hi)) }
    pub fn max_component(self) -> f32 { self.x.max(self.y).max(self.z) }
    pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}
impl std::ops::Add for Vec3 { type Output=Self; fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)} }
impl std::ops::Sub for Vec3 { type Output=Self; fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)} }
impl std::ops::Mul<f32> for Vec3 { type Output=Self; fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)} }
impl std::ops::Mul<Vec3> for Vec3 { type Output=Self; fn mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)} }
impl std::ops::Neg for Vec3 { type Output=Self; fn neg(self)->Self{self*-1.0} }
pub fn saturate(v: f32) -> f32 { v.clamp(0.0, 1.0) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b-a)*t }

/// Direction to equirectangular UV (longitude/latitude).
pub fn equirectangular_from_direction(dir: Vec3) -> [f32; 2] {
    let d = dir.normalized();
    let u = 0.5 + d.x.atan2(-d.z) / std::f32::consts::TAU;
    let v = 0.5 - d.y.clamp(-1.0, 1.0).asin() / std::f32::consts::PI;
    [u, v]
}
pub fn equirectangular_to_direction(uv: [f32; 2]) -> Vec3 {
    let lon = (uv[0] - 0.5) * std::f32::consts::TAU;
    let lat = (0.5 - uv[1]) * std::f32::consts::PI;
    Vec3::new(lat.cos() * lon.sin(), lat.sin(), -lat.cos() * lon.cos()).normalized()
}

/// Equiangular cubemap: face selection plus face-local UV, with the
/// equiangular warp that evens out texel density across the face.
pub fn equiangular_cubemap_face_from_direction(dir: Vec3) -> (u32, [f32; 2]) {
    let d = dir.normalized();
    let a = Vec3::new(d.x.abs(), d.y.abs(), d.z.abs());
    let (face, uv) = if a.x >= a.y && a.x >= a.z {
        (if d.x >= 0.0 { 0 } else { 1 }, [d.z / d.x, d.y / d.x.abs()])
    } else if a.y >= a.z {
        (if d.y >= 0.0 { 2 } else { 3 }, [d.x / d.y.abs(), d.z / d.y])
    } else {
        (if d.z >= 0.0 { 4 } else { 5 }, [d.x / d.z.abs(), d.y / d.z.abs()])
    };
    let warp = |t: f32| (t.atan() / std::f32::consts::FRAC_PI_4) * 0.5 + 0.5;
    (face, [warp(uv[0]), warp(uv[1])])
}
pub fn equiangular_cubemap_face_to_direction(face: u32, uv: [f32; 2]) -> Vec3 {
    let unwarp = |t: f32| ((t - 0.5) * 2.0 * std::f32::consts::FRAC_PI_4).tan();
    let (u, v) = (unwarp(uv[0]), unwarp(uv[1]));
    let d = match face {
        0 => Vec3::new(1.0, v, u),
        1 => Vec3::new(-1.0, v, -u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, v, 1.0),
        _ => Vec3::new(-u, v, -1.0),
    };
    d.normalized()
}

/// Central cylindrical projection (architectural panoramas).
pub fn central_cylindrical_from_direction(dir: Vec3) -> [f32; 2] {
    let d = dir.normalized();
    let u = 0.5 + d.x.atan2(-d.z) / std::f32::consts::TAU;
    let v = 0.5 - 0.5 * (d.y / (d.x * d.x + d.z * d.z).sqrt().max(1e-6)).atan()
        / std::f32::consts::FRAC_PI_2;
    [u, v.clamp(0.0, 1.0)]
}
pub fn central_cylindrical_to_direction(uv: [f32; 2]) -> Vec3 {
    let lon = (uv[0] - 0.5) * std::f32::consts::TAU;
    let elev = (0.5 - uv[1]) * std::f32::consts::PI;
    Vec3::new(lon.sin(), elev.tan(), -lon.cos()).normalized()
}

/// Fisheye (equidistant): radius proportional to angle from forward.
pub fn fisheye_from_direction(dir: Vec3, fov: f32) -> [f32; 2] {
    let d = dir.normalized();
    let angle = (-d.z).clamp(-1.0, 1.0).acos();
    let r = angle / fov.max(1e-4);
    let len = (d.x * d.x + d.y * d.y).sqrt().max(1e-6);
    [0.5 + 0.5 * r * d.x / len, 0.5 + 0.5 * r * d.y / len]
}
pub fn fisheye_to_direction(uv: [f32; 2], fov: f32) -> Vec3 {
    let p = [uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0];
    let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
    let angle = r * fov;
    if r < 1e-6 { return Vec3::new(0.0, 0.0, -1.0); }
    Vec3::new(angle.sin() * p[0] / r, angle.sin() * p[1] / r, -angle.cos()).normalized()
}

/// Fisheye equisolid (equal-area): radius proportional to
/// sin(angle/2), preserving solid angle per texel.
pub fn fisheye_equisolid_from_direction(dir: Vec3, fov: f32) -> [f32; 2] {
    let d = dir.normalized();
    let angle = (-d.z).clamp(-1.0, 1.0).acos();
    let r = (angle * 0.5).sin() / (fov * 0.5).sin().max(1e-6);
    let len = (d.x * d.x + d.y * d.y).sqrt().max(1e-6);
    [0.5 + 0.5 * r * d.x / len, 0.5 + 0.5 * r * d.y / len]
}
pub fn fisheye_equisolid_to_direction(uv: [f32; 2], fov: f32) -> Vec3 {
    let p = [uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0];
    let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
    let angle = 2.0 * (r * (fov * 0.5).sin()).clamp(-1.0, 1.0).asin();
    if r < 1e-6 { return Vec3::new(0.0, 0.0, -1.0); }
    Vec3::new(angle.sin() * p[0] / r, angle.sin() * p[1] / r, -angle.cos()).normalized()
}

/// Fisheye with a lens polynomial: radius = sum of coefficients
/// times powers of the angle, fitted to a real lens.
pub fn fisheye_lens_polynomial_radius(angle: f32, coeffs: &[f32]) -> f32 {
    let mut r = 0.0f32;
    let mut power = angle;
    for c in coeffs {
        r += c * power;
        power *= angle * angle;
    }
    r
}
pub fn fisheye_lens_polynomial_from_direction(dir: Vec3, coeffs: &[f32]) -> [f32; 2] {
    let d = dir.normalized();
    let angle = (-d.z).clamp(-1.0, 1.0).acos();
    let r = fisheye_lens_polynomial_radius(angle, coeffs);
    let len = (d.x * d.x + d.y * d.y).sqrt().max(1e-6);
    [0.5 + 0.5 * r * d.x / len, 0.5 + 0.5 * r * d.y / len]
}
/// Inverse by Newton iteration on the (monotone) radius polynomial.
pub fn fisheye_lens_polynomial_to_direction(uv: [f32; 2], coeffs: &[f32]) -> Vec3 {
    let p = [uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0];
    let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
    if r < 1e-6 { return Vec3::new(0.0, 0.0, -1.0); }
    let mut angle = r;
    for _ in 0..8 {
        let f = fisheye_lens_polynomial_radius(angle, coeffs) - r;
        let derivative = (fisheye_lens_polynomial_radius(angle + 1e-4, coeffs)
            - fisheye_lens_polynomial_radius(angle - 1e-4, coeffs)) / 2e-4;
        if derivative.abs() < 1e-6 { break; }
        angle -= f / derivative;
    }
    Vec3::new(angle.sin() * p[0] / r, angle.sin() * p[1] / r, -angle.cos()).normalized()
}

/// Mirror-ball (light-probe) mapping.
pub fn mirror_ball_from_direction(dir: Vec3) -> [f32; 2] {
    let d = dir.normalized();
    let m = 2.0 * (d.x * d.x + d.y * d.y + (d.z + 1.0) * (d.z + 1.0)).sqrt().max(1e-6);
    [0.5 + d.x / m, 0.5 + d.y / m]
}
pub fn mirror_ball_to_direction(uv: [f32; 2]) -> Vec3 {
    let p = [uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0];
    let r2 = p[0] * p[0] + p[1] * p[1];
    if r2 > 1.0 { return Vec3::new(0.0, 0.0, 1.0); }
    let z = (1.0 - r2).sqrt();
    Vec3::new(2.0 * z * p[0], 2.0 * z * p[1], 2.0 * z * z - 1.0).normalized()
}

/// Perspective view helpers: UV to view-space direction and back,
/// given the frustum half-extents at unit depth.
pub fn view_from_uv(uv: [f32; 2], half_extent: [f32; 2]) -> Vec3 {
    Vec3::new((uv[0] * 2.0 - 1.0) * half_extent[0],
              (uv[1] * 2.0 - 1.0) * half_extent[1], -1.0).normalized()
}
pub fn uv_from_view(dir: Vec3, half_extent: [f32; 2]) -> Option<[f32; 2]> {
    if dir.z >= -1e-6 { return None; }
    let t = -1.0 / dir.z;
    Some([0.5 + 0.5 * dir.x * t / half_extent[0].max(1e-6),
          0.5 + 0.5 * dir.y * t / half_extent[1].max(1e-6)])
}
/// World point to UV through a view transform given as basis rows
/// (right, up, forward) plus camera position.
pub fn uv_from_world(
    point: Vec3,
    camera_pos: Vec3,
    right: Vec3,
    up: Vec3,
    forward: Vec3,
    half_extent: [f32; 2],
) -> Option<[f32; 2]> {
    let rel = point - camera_pos;
    let view = Vec3::new(rel.dot(right), rel.dot(up), -rel.dot(forward));
    uv_from_view(view, half_extent)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_dir_close(a: Vec3, b: Vec3) {
        assert!((a.normalized() - b.normalized()).length() < 1e-4, "{a:?} vs {b:?}");
    }
    #[test]
    fn equirectangular_round_trip() {
        for d in [Vec3::new(0.0,0.0,-1.0), Vec3::new(1.0,0.5,0.2), Vec3::new(-0.3,-1.0,0.4)] {
            assert_dir_close(equirectangular_to_direction(equirectangular_from_direction(d)), d);
        }
    }
    #[test]
    fn fisheye_round_trips() {
        let d = Vec3::new(0.4, -0.2, -1.0);
        let fov = std::f32::consts::PI;
        assert_dir_close(fisheye_to_direction(fisheye_from_direction(d, fov), fov), d);
        assert_dir_close(
            fisheye_equisolid_to_direction(fisheye_equisolid_from_direction(d, fov), fov), d);
        let coeffs = [0.6, -0.05, 0.01];
        assert_dir_close(
            fisheye_lens_polynomial_to_direction(
                fisheye_lens_polynomial_from_direction(d, &coeffs), &coeffs), d);
    }
    #[test]
    fn cubemap_and_mirror_ball() {
        let d = Vec3::new(1.0, 0.3, -0.2);
        let (face, uv) = equiangular_cubemap_face_from_direction(d);
        assert_dir_close(equiangular_cubemap_face_to_direction(face, uv), d);
        let d2 = Vec3::new(0.2, 0.4, -1.0);
        assert_dir_close(mirror_ball_to_direction(mirror_ball_from_direction(d2)), d2);
    }
    #[test]
    fn perspective_uv_round_trip() {
        let half = [0.8, 0.45];
        let dir = view_from_uv([0.75, 0.25], half);
        let uv = uv_from_view(dir, half).unwrap();
        assert!((uv[0] - 0.75).abs() < 1e-5 && (uv[1] - 0.25).abs() < 1e-5);
        assert!(uv_from_view(Vec3::new(0.0, 0.0, 1.0), half).is_none());
    }
}
