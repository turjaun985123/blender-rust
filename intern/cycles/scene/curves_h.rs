//! Rust mirror of upstream `intern/cycles/scene/curves.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/curves.h";
pub const ORIGINAL_LINES: u32 = 44;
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn curve_slicing() {
        let mut d = ParticleCurveData::default();
        d.curve_firstkey = vec![0, 2]; d.curve_keynum = vec![2, 1];
        d.curvekey_co = vec![Float3::default(), Float3::splat(1.0), Float3::splat(2.0)];
        assert_eq!(d.num_curves(), 2);
        assert_eq!(d.curve_keys(1).len(), 1);
        assert!(d.curve_keys(9).is_empty());
    }
}
