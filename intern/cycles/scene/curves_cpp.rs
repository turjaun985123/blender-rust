//! Rust mirror of upstream `intern/cycles/scene/curves.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/curves.cpp";
pub const ORIGINAL_LINES: u32 = 60;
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleCurveData {
    pub psys_firstcurve: Vec<i32>, pub psys_curvenum: Vec<i32>, pub psys_shader: Vec<i32>,
    pub psys_rootradius: Vec<f32>, pub psys_tipradius: Vec<f32>, pub psys_shape: Vec<f32>,
    pub psys_closetip: Vec<bool>,
    pub curve_firstkey: Vec<i32>, pub curve_keynum: Vec<i32>, pub curve_length: Vec<f32>,
    pub curve_uv: Vec<[f32; 2]>, pub curve_vcol: Vec<[f32; 4]>,
    pub curvekey_co: Vec<Float3>, pub curvekey_time: Vec<f32>,
}
impl ParticleCurveData {
    pub fn num_curves(&self) -> usize { self.curve_firstkey.len() }
    pub fn num_keys(&self) -> usize { self.curvekey_co.len() }
    pub fn curve_keys(&self, curve: usize) -> &[Float3] {
        let (Some(&first), Some(&num)) = (self.curve_firstkey.get(curve), self.curve_keynum.get(curve))
        else { return &[] };
        let (s, e) = (first.max(0) as usize, (first + num).max(0) as usize);
        self.curvekey_co.get(s..e.min(self.curvekey_co.len())).unwrap_or(&[])
    }
}

/// Catmull-Rom segment bounds along one axis; returns (lower, upper).
pub fn curvebounds(p: [Float3; 4], dim: usize) -> (f32, f32) {
    let c = |i: usize| [p[i].x, p[i].y, p[i].z][dim.min(2)];
    let coef = [c(1), 0.5 * (-c(0) + c(2)),
                0.5 * (2.0 * c(0) - 5.0 * c(1) + 4.0 * c(2) - c(3)),
                0.5 * (-c(0) + 3.0 * c(1) - 3.0 * c(2) + c(3))];
    let disc = coef[2] * coef[2] - 3.0 * coef[3] * coef[1];
    let mut roots = [-1.0f32; 2];
    if disc >= 0.0 && coef[3] != 0.0 {
        let r = disc.sqrt();
        for (i, s) in [-1.0f32, 1.0].iter().enumerate() {
            let t = (-coef[2] + s * r) / (3.0 * coef[3]);
            roots[i] = if (0.0..=1.0).contains(&t) { t } else { -1.0 };
        }
    }
    let eval = |t: f32| ((coef[3] * t + coef[2]) * t + coef[1]) * t + coef[0];
    let mut upper = c(1).max(c(2));
    let mut lower = c(1).min(c(2));
    let exa = if roots[0] >= 0.0 { eval(roots[0]) } else { c(1) };
    let exb = if roots[1] >= 0.0 { eval(roots[1]) } else { c(2) };
    upper = upper.max(exa.max(exb));
    lower = lower.min(exa.min(exb));
    (lower, upper)
}
pub fn curve_bounds3(p: [Float3; 4]) -> (Float3, Float3) {
    let (lx, ux) = curvebounds(p, 0);
    let (ly, uy) = curvebounds(p, 1);
    let (lz, uz) = curvebounds(p, 2);
    (Float3::new(lx, ly, lz), Float3::new(ux, uy, uz))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn straight_and_curved() {
        let p = [Float3::new(-1.0,0.0,0.0), Float3::default(),
                 Float3::new(1.0,0.0,0.0), Float3::new(2.0,0.0,0.0)];
        assert_eq!(curvebounds(p, 0), (0.0, 1.0));
        let p = [Float3::new(0.0,-1.0,0.0), Float3::default(),
                 Float3::new(1.0,1.0,0.0), Float3::new(2.0,-1.0,0.0)];
        let (lo, hi) = curvebounds(p, 1);
        assert!(lo <= 0.0 && hi >= 1.0);
    }
}
