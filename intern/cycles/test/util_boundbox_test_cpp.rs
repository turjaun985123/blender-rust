//! Rust port of upstream Blender file `intern/cycles/test/util_boundbox_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_boundbox_test.cpp";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

//! BoundBox::transformed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
}
impl std::ops::Sub for Float3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: [f32;4], pub y: [f32;4], pub z: [f32;4] }
pub fn transform_translate(t: Float3) -> Transform {
    Transform { x: [1.0,0.0,0.0,t.x], y: [0.0,1.0,0.0,t.y], z: [0.0,0.0,1.0,t.z] }
}
pub fn transform_scale(s: Float3) -> Transform {
    Transform { x: [s.x,0.0,0.0,0.0], y: [0.0,s.y,0.0,0.0], z: [0.0,0.0,s.z,0.0] }
}
pub fn transform_point(t: &Transform, p: Float3) -> Float3 {
    let dot = |r: [f32;4]| r[0]*p.x + r[1]*p.y + r[2]*p.z + r[3];
    Float3::new(dot(t.x), dot(t.y), dot(t.z))
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl BoundBox {
    pub fn new(min: Float3, max: Float3) -> Self { Self { min, max } }
    pub fn empty() -> Self {
        Self { min: Float3::new(f32::MAX, f32::MAX, f32::MAX),
               max: Float3::new(-f32::MAX, -f32::MAX, -f32::MAX) }
    }
    pub fn valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y && self.min.z <= self.max.z
            && [self.min.x,self.min.y,self.min.z,self.max.x,self.max.y,self.max.z]
                .iter().all(|v| v.is_finite())
    }
    pub fn grow(&mut self, pt: Float3) {
        self.min = Float3::new(pt.x.min(self.min.x), pt.y.min(self.min.y), pt.z.min(self.min.z));
        self.max = Float3::new(pt.x.max(self.max.x), pt.y.max(self.max.y), pt.z.max(self.max.z));
    }
    pub fn transformed(&self, tfm: &Transform) -> BoundBox {
        let mut result = BoundBox::empty();
        if !self.valid() { return result; }
        for i in 0..8 {
            let p = Float3::new(
                if i & 1 != 0 { self.min.x } else { self.max.x },
                if i & 2 != 0 { self.min.y } else { self.max.y },
                if i & 4 != 0 { self.min.z } else { self.max.z });
            result.grow(transform_point(tfm, p));
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn transformed() {
        let tfm = transform_translate(Float3::new(1.0, 2.0, 3.0));
        let orig = BoundBox::new(Float3::new(-2.0,-3.0,-4.0), Float3::new(3.0,4.0,5.0));
        let t = orig.transformed(&tfm);
        assert!((t.min - Float3::new(-1.0,-1.0,-1.0)).len() <= 1e-6);
        assert!((t.max - Float3::new(4.0,6.0,8.0)).len() <= 1e-6);
        let identity = transform_scale(Float3::new(1.0, 1.0, 1.0));
        assert!(!BoundBox::empty().transformed(&identity).valid());
    }
}
