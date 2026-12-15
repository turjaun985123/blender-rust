//! Rust equivalent of upstream `intern/cycles/subd/patch.cpp`.
//! Bilinear quad evaluation and bicubic Bezier evaluation via de Casteljau,
//! with analytic tangents and normalized normals.
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/patch.cpp";
pub const ORIGINAL_LINES: u32 = 119;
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

/// Cubic de Casteljau: returns (point, derivative direction * 1/3 scale
/// as upstream: difference of the last two intermediate points).
pub fn decasteljau_cubic(cp: &[Float3; 4], t: f32) -> (Float3, Float3) {
    let d0 = Float3::interp(cp[0], cp[1], t);
    let d1 = Float3::interp(cp[1], cp[2], t);
    let d2 = Float3::interp(cp[2], cp[3], t);
    let e0 = Float3::interp(d0, d1, t);
    let e1 = Float3::interp(d1, d2, t);
    (Float3::interp(e0, e1, t), e1.sub(e0))
}
pub fn decasteljau_bicubic(cp: &[Float3; 16], u: f32, v: f32) -> (Float3, Float3, Float3) {
    let mut ucp = [Float3::default(); 4];
    let mut utn = [Float3::default(); 4];
    for row in 0..4 {
        let c = [cp[row*4], cp[row*4+1], cp[row*4+2], cp[row*4+3]];
        let (p, d) = decasteljau_cubic(&c, u);
        ucp[row] = p; utn[row] = d;
    }
    let (p, dv) = decasteljau_cubic(&ucp, v);
    let (du, _) = decasteljau_cubic(&utn, v);
    (p, du, dv)
}
impl Patch for LinearQuadPatch {
    fn eval(&self, u: f32, v: f32) -> PatchEval {
        let d0 = Float3::interp(self.hull[0], self.hull[1], u);
        let d1 = Float3::interp(self.hull[2], self.hull[3], u);
        let p = Float3::interp(d0, d1, v);
        let dpdu = Float3::interp(self.hull[1].sub(self.hull[0]), self.hull[3].sub(self.hull[2]), v);
        let dpdv = Float3::interp(self.hull[2].sub(self.hull[0]), self.hull[3].sub(self.hull[1]), u);
        PatchEval { p, dpdu, dpdv, n: dpdu.cross(dpdv).normalize() }
    }
    fn patch_index(&self) -> i32 { self.base.patch_index }
    fn shader(&self) -> i32 { self.base.shader }
    fn smooth(&self) -> bool { self.base.smooth }
    fn from_ngon(&self) -> bool { self.base.from_ngon }
}
impl Patch for BicubicPatch {
    fn eval(&self, u: f32, v: f32) -> PatchEval {
        let (p, dpdu, dpdv) = decasteljau_bicubic(&self.hull, u, v);
        PatchEval { p, dpdu, dpdv, n: dpdu.cross(dpdv).normalize() }
    }
    fn patch_index(&self) -> i32 { self.base.patch_index }
    fn shader(&self) -> i32 { self.base.shader }
    fn smooth(&self) -> bool { self.base.smooth }
    fn from_ngon(&self) -> bool { self.base.from_ngon }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn linear_quad_center() {
        let q = LinearQuadPatch { base: PatchBase::default(), hull: [
            Float3::new(0.,0.,0.), Float3::new(2.,0.,0.),
            Float3::new(0.,2.,0.), Float3::new(2.,2.,0.)] };
        let e = q.eval(0.5, 0.5);
        assert_eq!(e.p, Float3::new(1.,1.,0.));
        assert_eq!(e.n, Float3::new(0.,0.,1.));
    }
    #[test] fn bicubic_corners_and_center() {
        let mut hull = [Float3::default(); 16];
        for j in 0..4 { for i in 0..4 {
            hull[j*4+i] = Float3::new(i as f32 / 3.0, j as f32 / 3.0, 0.0);
        } }
        let b = BicubicPatch { base: PatchBase::default(), hull };
        assert_eq!(b.eval(0., 0.).p, Float3::new(0.,0.,0.));
        let c = b.eval(0.5, 0.5).p;
        assert!((c.x - 0.5).abs() < 1e-6 && (c.y - 0.5).abs() < 1e-6);
        assert!((b.eval(0.5,0.5).n.z - 1.0).abs() < 1e-6);
    }
}
