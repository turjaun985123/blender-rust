//! Rust equivalent of upstream `intern/cycles/subd/patch.h`.
//! Patch interface plus linear-quad and bicubic patch hulls.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/patch.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn mul(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn normalize(self) -> Self { let l = self.len(); if l > 0.0 { self.mul(1.0/l) } else { self } }
    pub fn interp(a: Self, b: Self, t: f32) -> Self { a.add(b.sub(a).mul(t)) }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundBox { pub min: Float3, pub max: Float3 }
impl BoundBox {
    pub fn empty() -> Self { Self { min: Float3::new(f32::MAX,f32::MAX,f32::MAX),
                                    max: Float3::new(f32::MIN,f32::MIN,f32::MIN) } }
    pub fn grow(&mut self, p: Float3) {
        self.min = Float3::new(self.min.x.min(p.x), self.min.y.min(p.y), self.min.z.min(p.z));
        self.max = Float3::new(self.max.x.max(p.x), self.max.y.max(p.y), self.max.z.max(p.z));
    }
    pub fn size(&self) -> Float3 { self.max.sub(self.min) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PatchEval { pub p: Float3, pub dpdu: Float3, pub dpdv: Float3, pub n: Float3 }
pub trait Patch {
    fn eval(&self, u: f32, v: f32) -> PatchEval;
    fn patch_index(&self) -> i32; fn shader(&self) -> i32;
    fn smooth(&self) -> bool; fn from_ngon(&self) -> bool;
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatchBase { pub patch_index: i32, pub shader: i32, pub smooth: bool, pub from_ngon: bool }
impl Default for PatchBase {
    fn default() -> Self { Self { patch_index: 0, shader: 0, smooth: true, from_ngon: false } }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LinearQuadPatch { pub base: PatchBase, pub hull: [Float3; 4] }
#[derive(Clone, Debug, PartialEq)]
pub struct BicubicPatch { pub base: PatchBase, pub hull: [Float3; 16] }
impl LinearQuadPatch {
    pub fn bound(&self) -> BoundBox {
        let mut b = BoundBox::empty(); for p in self.hull { b.grow(p); } b
    }
}
impl BicubicPatch {
    pub fn bound(&self) -> BoundBox {
        let mut b = BoundBox::empty(); for p in self.hull { b.grow(p); } b
    }
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn bounds() {
        let q = LinearQuadPatch { base: PatchBase::default(), hull: [
            Float3::new(0.,0.,0.), Float3::new(1.,0.,0.),
            Float3::new(0.,2.,0.), Float3::new(1.,2.,3.)] };
        assert_eq!(q.bound().size(), Float3::new(1.,2.,3.));
        assert!(q.base.smooth && !q.base.from_ngon);
    }
}
