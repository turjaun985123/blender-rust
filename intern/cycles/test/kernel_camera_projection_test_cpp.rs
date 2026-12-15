//! Rust port of upstream Blender file `intern/cycles/test/kernel_camera_projection_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/kernel_camera_projection_test.cpp";
pub const ORIGINAL_LINES: u32 = 414;
pub const STATUS: &str = "written";

//! Panorama projections (kernel/camera/projection.h + util/projection.h).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float2 { pub const fn new(x: f32, y: f32) -> Self { Self { x, y } } }
impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn is_zero(self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
}
impl Float4 { pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } } }
pub const M_PI_F: f32 = std::f32::consts::PI;
pub fn safe_acosf(x: f32) -> f32 { x.clamp(-1.0, 1.0).acos() }
pub fn safe_divide(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn safe_normalize2(v: Float2) -> Float2 {
    let len = (v.x*v.x + v.y*v.y).sqrt();
    if len == 0.0 { Float2::default() } else { Float2::new(v.x/len, v.y/len) }
}
pub fn direction_to_spherical(dir: Float3) -> Float2 {
    Float2::new(safe_acosf(dir.z), dir.y.atan2(dir.x))
}
pub fn spherical_to_direction(theta: f32, phi: f32) -> Float3 {
    Float3::new(theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos())
}
pub fn direction_to_equirectangular_range(dir: Float3, range: Float4) -> Float2 {
    if dir.is_zero() { return Float2::default(); }
    Float2::new((dir.y.atan2(dir.x) - range.y) / range.x,
                ((dir.z / dir.len()).acos() - range.w) / range.z)
}
pub fn equirectangular_range_to_direction(u: f32, v: f32, range: Float4) -> Float3 {
    spherical_to_direction(range.z * v + range.w, range.x * u + range.y)
}
pub fn direction_to_equirectangular(dir: Float3) -> Float2 {
    direction_to_equirectangular_range(dir,
        Float4::new(-2.0*M_PI_F, M_PI_F, -M_PI_F, M_PI_F))
}
pub fn equirectangular_to_direction(u: f32, v: f32) -> Float3 {
    equirectangular_range_to_direction(u, v,
        Float4::new(-2.0*M_PI_F, M_PI_F, -M_PI_F, M_PI_F))
}
pub fn fisheye_to_direction(theta: f32, u: f32, v: f32, r: f32) -> Float3 {
    let mut phi = safe_acosf(safe_divide(u, r));
    if v < 0.0 { phi = -phi; }
    Float3::new(theta.cos(), -phi.cos() * theta.sin(), phi.sin() * theta.sin())
}
pub fn direction_to_fisheye_equidistant(dir: Float3, fov: f32) -> Float2 {
    let r = (dir.y*dir.y + dir.z*dir.z).sqrt().atan2(dir.x) / fov;
    let n = safe_normalize2(Float2::new(dir.y, dir.z));
    Float2::new(0.5 - r * n.x, r * n.y + 0.5)
}
pub fn fisheye_equidistant_to_direction(u: f32, v: f32, fov: f32) -> Float3 {
    let u = (u - 0.5) * 2.0;
    let v = (v - 0.5) * 2.0;
    let r = (u*u + v*v).sqrt();
    if r > 1.0 { return Float3::default(); }
    fisheye_to_direction(r * fov * 0.5, u, v, r)
}
pub fn direction_to_fisheye_equisolid(dir: Float3, lens: f32, width: f32, height: f32)
    -> Float2 {
    let theta = safe_acosf(dir.x);
    let r = 2.0 * lens * (theta * 0.5).sin();
    let n = safe_normalize2(Float2::new(dir.y, dir.z));
    Float2::new(0.5 - r * n.x / width, r * n.y / height + 0.5)
}
pub fn fisheye_equisolid_to_direction(u: f32, v: f32, lens: f32, fov: f32,
                                      width: f32, height: f32) -> Float3 {
    let u = (u - 0.5) * width;
    let v = (v - 0.5) * height;
    let rmax = 2.0 * lens * (fov * 0.25).sin();
    let r = (u*u + v*v).sqrt();
    if r > rmax { return Float3::default(); }
    let theta = 2.0 * (r / (2.0 * lens)).asin();
    fisheye_to_direction(theta, u, v, r)
}
pub fn fisheye_lens_polynomial_to_direction(u: f32, v: f32, coeff0: f32,
    coeffs: Float4, fov: f32, width: f32, height: f32) -> Float3 {
    let u = (u - 0.5) * width;
    let v = (v - 0.5) * height;
    let r = (u*u + v*v).sqrt();
    let r2 = r * r;
    let theta = -(coeff0 + coeffs.x*r + coeffs.y*r2 + coeffs.z*r2*r + coeffs.w*r2*r2);
    if theta.abs() > 0.5 * fov { return Float3::default(); }
    fisheye_to_direction(theta, u, v, r)
}
pub fn direction_to_fisheye_lens_polynomial(dir: Float3, coeff0: f32,
    coeffs: Float4, width: f32, height: f32) -> Float2 {
    let theta = -safe_acosf(dir.x);
    let mut r = (theta - coeff0) / coeffs.x;
    let diff = Float4::new(coeffs.x, 2.0*coeffs.y, 3.0*coeffs.z, 4.0*coeffs.w);
    for _ in 0..20 {
        let old_r = r;
        let r2 = r * r;
        let f_r = theta - (coeff0 + coeffs.x*r + coeffs.y*r2 + coeffs.z*r2*r + coeffs.w*r2*r2);
        let df_r = diff.x + diff.y*r + diff.z*r2 + diff.w*r2*r;
        r += f_r / df_r;
        if (r - old_r).abs() < 1e-6 { break; }
    }
    let n = safe_normalize2(Float2::new(dir.y, dir.z));
    Float2::new(0.5 - r * n.x / width, r * n.y / height + 0.5)
}
pub fn mirrorball_to_direction(u: f32, v: f32) -> Float3 {
    let x = 2.0 * u - 1.0;
    let z = 2.0 * v - 1.0;
    if x*x + z*z > 1.0 { return Float3::default(); }
    let y = -(1.0 - x*x - z*z).max(0.0).sqrt();
    // Reflect (0,-1,0) about the sphere point.
    let d = -y;
    Float3::new(2.0*d*x, 2.0*d*y + 1.0, 2.0*d*z)
}
pub fn direction_to_mirrorball(mut dir: Float3) -> Float2 {
    dir.y -= 1.0;
    let div = 2.0 * (-0.5 * dir.y).max(0.0).sqrt();
    if div > 0.0 {
        dir = Float3::new(dir.x/div, dir.y/div, dir.z/div);
    }
    Float2::new(0.5 * (dir.x + 1.0), 0.5 * (dir.z + 1.0))
}
pub fn equiangular_cubemap_face_to_direction(u: f32, v: f32) -> Float3 {
    let u = ((0.5 - u) * M_PI_F / 2.0).tan();
    let v = ((v - 0.5) * M_PI_F / 2.0).tan();
    let d = Float3::new(1.0, u, v);
    let len = d.len();
    Float3::new(d.x/len, d.y/len, d.z/len)
}
pub fn direction_to_equiangular_cubemap_face(dir: Float3) -> Float2 {
    Float2::new(0.5 - dir.y.atan2(dir.x) * 2.0 / M_PI_F,
                dir.z.atan2(dir.x) * 2.0 / M_PI_F + 0.5)
}
/// Panorama test adapters (CommonValues + typed cases upstream).
pub trait Panorama {
    fn threshold() -> f64 { 2e-6 }
    fn skip_invalid() -> bool { false }
    fn direction_to_sensor(dir: Float3, fov: f32, width: f32, height: f32) -> Float2;
    fn sensor_to_direction(sensor: Float2, fov: f32, width: f32, height: f32) -> Float3;
}
pub struct Spherical;
impl Panorama for Spherical {
    fn direction_to_sensor(dir: Float3, _: f32, _: f32, _: f32) -> Float2 {
        direction_to_spherical(dir)
    }
    fn sensor_to_direction(s: Float2, _: f32, _: f32, _: f32) -> Float3 {
        spherical_to_direction(s.x, s.y)
    }
}
pub struct Equirectangular;
impl Panorama for Equirectangular {
    fn direction_to_sensor(dir: Float3, _: f32, _: f32, _: f32) -> Float2 {
        direction_to_equirectangular(dir)
    }
    fn sensor_to_direction(s: Float2, _: f32, _: f32, _: f32) -> Float3 {
        equirectangular_to_direction(s.x, s.y)
    }
}
pub struct FisheyeEquidistant;
impl Panorama for FisheyeEquidistant {
    fn direction_to_sensor(dir: Float3, fov: f32, _: f32, _: f32) -> Float2 {
        direction_to_fisheye_equidistant(dir, fov)
    }
    fn sensor_to_direction(s: Float2, fov: f32, _: f32, _: f32) -> Float3 {
        fisheye_equidistant_to_direction(s.x, s.y, fov)
    }
}
pub struct FisheyeEquisolid;
impl FisheyeEquisolid { pub const LENS: f32 = 15.0; }
impl Panorama for FisheyeEquisolid {
    fn skip_invalid() -> bool { true }
    fn direction_to_sensor(dir: Float3, _: f32, w: f32, h: f32) -> Float2 {
        direction_to_fisheye_equisolid(dir, Self::LENS, w, h)
    }
    fn sensor_to_direction(s: Float2, fov: f32, w: f32, h: f32) -> Float3 {
        fisheye_equisolid_to_direction(s.x, s.y, Self::LENS, fov, w, h)
    }
}
pub struct MirrorBall;
impl Panorama for MirrorBall {
    fn direction_to_sensor(dir: Float3, _: f32, _: f32, _: f32) -> Float2 {
        direction_to_mirrorball(dir)
    }
    fn sensor_to_direction(s: Float2, _: f32, _: f32, _: f32) -> Float3 {
        mirrorball_to_direction(s.x, s.y)
    }
}
pub struct EquiangularCubemapFace;
impl Panorama for EquiangularCubemapFace {
    fn direction_to_sensor(dir: Float3, _: f32, _: f32, _: f32) -> Float2 {
        direction_to_equiangular_cubemap_face(dir)
    }
    fn sensor_to_direction(s: Float2, _: f32, _: f32, _: f32) -> Float3 {
        equiangular_cubemap_face_to_direction(s.x, s.y)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn fisheye_lens_polynomial_roundtrip() {
        let fov = 150.0 * (M_PI_F / 180.0);
        let (width, height) = (36.0f32, 41.142857142857144f32);
        let params = [
            Float4::new(-5.79e-02, 0.0, 0.0, 0.0),
            Float4::new(-5.79e-02, 0.0, 9.48e-05, -7.67e-06),
            Float4::new(-6.50e-02, 0.0, 8.32e-05, -1.80e-06),
        ];
        let points = [(0.1,0.4),(0.1,0.5),(0.1,0.7),(0.5,0.5),(0.5,0.9),(0.6,0.9)];
        for k0 in [0.0f32, -1e-2, -2e-2, -5e-2, -1e-1] {
            for k2 in [0.0f32, -1e-4, 1e-4, -2e-4, 2e-4] {
                for mut k in params {
                    k.y = k2;
                    for (x, y) in points {
                        let dir = fisheye_lens_polynomial_to_direction(
                            x, y, k0, k, fov, width, height);
                        assert!((dir.len() - 1.0).abs() <= 1e-6, "{x} {y} {k0} {k2}");
                        let re = direction_to_fisheye_lens_polynomial(dir, k0, k, width, height);
                        assert!((re.x - x).abs() <= 1e-6, "{re:?} {x}");
                        assert!((re.y - y).abs() <= 3e-6, "{re:?} {y}");
                    }
                }
            }
        }
    }
    #[test] fn fisheye_lens_polynomial_symmetry() {
        let k = Float4::new(-1.0, 0.0, 0.0, 0.0);
        let center = Float2::new(0.5, 0.5);
        for offset in [(0.0,0.0),(0.25,0.0),(0.0,0.25),(0.25,0.25),
                       (0.5,0.0),(0.0,0.5),(0.5,0.5),
                       (0.75,0.0),(0.0,0.75),(0.75,0.75)] {
            let dir = fisheye_lens_polynomial_to_direction(
                center.x + offset.0, center.y + offset.1, 0.0, k, M_PI_F, 1.0, 1.0);
            let mirror = fisheye_lens_polynomial_to_direction(
                center.x - offset.0, center.y - offset.1, 0.0, k, M_PI_F, 1.0, 1.0);
            assert!((dir.len() - 1.0).abs() <= 1e-6);
            assert!((mirror.len() - 1.0).abs() <= 1e-6);
            assert!((dir.x - mirror.x).abs() <= 1e-6);
            assert!((dir.y + mirror.y).abs() <= 1e-6);
            assert!((dir.z + mirror.z).abs() <= 1e-6);
        }
    }
    #[test] fn fisheye_lens_polynomial_reference() {
        let (rad60, rad45, rad30) = (M_PI_F/3.0, M_PI_F/4.0, M_PI_F/6.0);
        let (cos60, sin60) = (0.5f32, 3.0f32.sqrt()/2.0);
        let (cos30, sin30) = (3.0f32.sqrt()/2.0, 0.5f32);
        let (cos45, sin45) = (std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let cases: [(Float2, Float3); 17] = [
            (Float2::new(0.0,0.0), Float3::new(1.0,0.0,0.0)),
            (Float2::new(0.0,rad60), Float3::new(cos60,0.0,sin60)),
            (Float2::new(0.0,-rad60), Float3::new(cos60,0.0,-sin60)),
            (Float2::new(rad60,0.0), Float3::new(cos60,-sin60,0.0)),
            (Float2::new(-rad60,0.0), Float3::new(cos60,sin60,0.0)),
            (Float2::new(0.0,rad45), Float3::new(cos45,0.0,sin45)),
            (Float2::new(0.0,-rad45), Float3::new(cos45,0.0,-sin45)),
            (Float2::new(rad45,0.0), Float3::new(cos45,-sin45,0.0)),
            (Float2::new(-rad45,0.0), Float3::new(cos45,sin45,0.0)),
            (Float2::new(rad45*s,rad45*s), Float3::new(cos45,-0.5,0.5)),
            (Float2::new(-rad45*s,rad45*s), Float3::new(cos45,0.5,0.5)),
            (Float2::new(rad45*s,-rad45*s), Float3::new(cos45,-0.5,-0.5)),
            (Float2::new(-rad45*s,-rad45*s), Float3::new(cos45,0.5,-0.5)),
            (Float2::new(0.0,rad30), Float3::new(cos30,0.0,sin30)),
            (Float2::new(0.0,-rad30), Float3::new(cos30,0.0,-sin30)),
            (Float2::new(rad30,0.0), Float3::new(cos30,-sin30,0.0)),
            (Float2::new(-rad30,0.0), Float3::new(cos30,sin30,0.0)),
        ];
        for (offset, direction) in cases {
            let sensor = Float2::new(offset.x + 0.5, offset.y + 0.5);
            for scale in [1.0f32,0.5,2.0,0.25,4.0,0.125,8.0,0.0625,16.0] {
                let (width, height) = (1.0/scale, 1.0/scale);
                let k = Float4::new(-scale, 0.0, 0.0, 0.0);
                let computed = fisheye_lens_polynomial_to_direction(
                    sensor.x, sensor.y, 0.0, k, M_PI_F, width, height);
                assert!((direction.x - computed.x).abs() <= 1e-6);
                assert!((direction.y - computed.y).abs() <= 1e-6);
                assert!((direction.z - computed.z).abs() <= 1e-6);
                let re = direction_to_fisheye_lens_polynomial(direction, 0.0, k, width, height);
                assert!((sensor.x - re.x).abs() <= 1e-6);
                assert!((sensor.y - re.y).abs() <= 1e-6);
            }
        }
    }
    fn round_trip<T: Panorama>() {
        let sensors = [(0.5,0.5),(0.4,0.4),(0.3,0.3),(0.4,0.6),(0.3,0.7),
                       (0.2,0.8),(0.5,0.9),(0.5,0.1),(0.1,0.5),(0.9,0.5)];
        for size in [36.0f32, 24.0, 6.0 * M_PI_F] {
            for fov in [2.0*M_PI_F, M_PI_F, M_PI_F/2.0, M_PI_F/4.0, 1.0, 2.0] {
                let mut count = 0;
                for (sx, sy) in sensors {
                    let sensor = Float2::new(sx, sy);
                    let dir = T::sensor_to_direction(sensor, fov, size, size);
                    if T::skip_invalid() && dir.len() < 0.9 { continue; }
                    count += 1;
                    assert!((dir.len() - 1.0).abs() <= 1e-6, "{dir:?} {fov} {sensor:?}");
                    let proj = T::direction_to_sensor(dir, fov, size, size);
                    assert!((sensor.x - proj.x).abs() as f64 <= T::threshold(),
                            "{sensor:?} {proj:?}");
                    assert!((sensor.y - proj.y).abs() as f64 <= T::threshold(),
                            "{sensor:?} {proj:?}");
                }
                assert!(count >= 2, "{fov} {size}");
            }
        }
    }
    #[test] fn panorama_round_trips() {
        round_trip::<Spherical>();
        round_trip::<Equirectangular>();
        round_trip::<FisheyeEquidistant>();
        round_trip::<FisheyeEquisolid>();
        round_trip::<MirrorBall>();
        round_trip::<EquiangularCubemapFace>();
    }
}
