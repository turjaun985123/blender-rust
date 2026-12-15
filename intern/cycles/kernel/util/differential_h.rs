//! Rust mirror of upstream `intern/cycles/kernel/util/differential.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/differential.h";
pub const ORIGINAL_LINES: u32 = 169;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self { Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l=self.len(); if l>0.0 { self.scale(1.0/l) } else { self } }
    pub fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor()) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Differential { pub dx: f32, pub dy: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Differential3 { pub dx: Float3, pub dy: Float3 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dual3 { pub val: Float3, pub dx: Float3, pub dy: Float3 }
pub fn differential_zero() -> Differential { Differential::default() }
pub fn differential3_zero() -> Differential3 { Differential3::default() }
pub fn differential_transfer(ray_dp: Differential3, ray_d: Float3, ray_dd: Differential3,
                             surface_ng: Float3, ray_t: f32) -> Differential3 {
    let tmp = ray_d.scale(1.0 / ray_d.dot(surface_ng));
    let tx = ray_dp.dx.add(ray_dd.dx.scale(ray_t));
    let ty = ray_dp.dy.add(ray_dd.dy.scale(ray_t));
    Differential3 { dx: tx.sub(tmp.scale(tx.dot(surface_ng))),
                    dy: ty.sub(tmp.scale(ty.dot(surface_ng))) }
}
pub fn differential_incoming(dd: Differential3) -> Differential3 {
    Differential3 { dx: dd.dx.scale(-1.0), dy: dd.dy.scale(-1.0) }
}
pub fn differential_dudv(mut dpdu: Float3, mut dpdv: Float3, mut dp: Differential3,
                         ng: Float3) -> (Differential, Differential) {
    let (xn, yn, zn) = (ng.x.abs(), ng.y.abs(), ng.z.abs());
    if zn < xn || zn < yn {
        if yn < xn || yn < zn {
            dpdu.x = dpdu.y; dpdv.x = dpdv.y; dp.dx.x = dp.dx.y; dp.dy.x = dp.dy.y;
        }
        dpdu.y = dpdu.z; dpdv.y = dpdv.z; dp.dx.y = dp.dx.z; dp.dy.y = dp.dy.z;
    }
    let det0 = dpdu.x * dpdv.y - dpdv.x * dpdu.y;
    let det = if det0 != 0.0 { 1.0 / det0 } else { 0.0 };
    (Differential { dx: (dp.dx.x * dpdv.y - dp.dx.y * dpdv.x) * det,
                    dy: (dp.dy.x * dpdv.y - dp.dy.y * dpdv.x) * det },
     Differential { dx: (dp.dx.y * dpdu.x - dp.dx.x * dpdu.y) * det,
                    dy: (dp.dy.y * dpdu.x - dp.dy.x * dpdu.y) * det })
}
pub fn differential_zero_compact() -> f32 { 0.0 }
pub fn differential_make_compact_f(dd: f32) -> f32 { dd }
pub fn differential_make_compact(dd: Differential3) -> f32 { 0.5 * (dd.dx.len() + dd.dy.len()) }
pub fn differential_make_compact_dual(d: Dual3) -> f32 { 0.5 * (d.dx.len() + d.dy.len()) }
pub fn differential_incoming_compact(dd: f32) -> f32 { dd }
pub fn differential_transfer_compact(ray_dp: f32, _ray_d: Float3, ray_dd: f32, ray_t: f32) -> f32 {
    ray_dp + ray_t * ray_dd
}
pub fn make_orthonormals(n: Float3) -> (Float3, Float3) {
    let n = n.normalize();
    let a = if n.x.abs() < 0.9 { Float3::new(1.0,0.0,0.0) } else { Float3::new(0.0,1.0,0.0) };
    let t = a.sub(n.scale(a.dot(n))).normalize();
    (t, n.cross(t))
}
pub fn differential_from_compact(d: Float3, dd: f32) -> Differential3 {
    let (dx, dy) = make_orthonormals(d);
    Differential3 { dx: dx.scale(dd), dy: dy.scale(dd) }
}
pub fn differential_dudv_compact(dpdu: Float3, dpdv: Float3, dp: f32, ng: Float3)
    -> (Differential, Differential) {
    differential_dudv(dpdu, dpdv, differential_from_compact(ng, dp), ng)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn transfer_and_dudv() {
        let ng = Float3::new(0.0,0.0,1.0);
        let out = differential_transfer(Differential3::default(), Float3::new(0.0,0.0,-1.0),
            Differential3 { dx: Float3::new(0.1,0.0,0.0), dy: Float3::new(0.0,0.2,0.0) }, ng, 2.0);
        assert!((out.dx.x - 0.2).abs() < 1e-6 && (out.dy.y - 0.4).abs() < 1e-6);
        let (du, dv) = differential_dudv(Float3::new(1.0,0.0,0.0), Float3::new(0.0,1.0,0.0),
            Differential3 { dx: Float3::new(0.5,0.0,0.0), dy: Float3::new(0.0,0.25,0.0) }, ng);
        assert_eq!((du.dx, dv.dy), (0.5, 0.25));
        assert_eq!(differential_transfer_compact(1.0, ng, 0.5, 4.0), 3.0);
    }
}
