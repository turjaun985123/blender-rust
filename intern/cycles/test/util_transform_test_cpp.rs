//! Rust port of upstream Blender file `intern/cycles/test/util_transform_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_transform_test.cpp";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written";

//! transform_motion_decompose with degenerate scale (util/transform.cpp).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn len(self) -> f32 { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
    pub fn is_zero(self) -> bool { self.x == 0.0 && self.y == 0.0 && self.z == 0.0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn is_finite(self) -> bool {
        [self.x,self.y,self.z,self.w].iter().all(|v| v.is_finite())
    }
}
impl std::ops::Sub for Float4 { type Output = Self;
    fn sub(self, o: Self) -> Self {
        Self::new(self.x-o.x, self.y-o.y, self.z-o.z, self.w-o.w) } }
impl std::ops::Neg for Float4 { type Output = Self;
    fn neg(self) -> Self { Self::new(-self.x,-self.y,-self.z,-self.w) } }
pub fn len4(v: Float4) -> f32 { (v.x*v.x + v.y*v.y + v.z*v.z + v.w*v.w).sqrt() }
pub fn dot4(a: Float4, b: Float4) -> f32 { a.x*b.x + a.y*b.y + a.z*b.z + a.w*b.w }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform { pub x: Float4, pub y: Float4, pub z: Float4 }
pub fn transform_scale(s: Float3) -> Transform {
    Transform { x: Float4::new(s.x,0.0,0.0,0.0), y: Float4::new(0.0,s.y,0.0,0.0),
                z: Float4::new(0.0,0.0,s.z,0.0) }
}
pub fn transform_rotate(angle: f32, axis: Float3) -> Transform {
    let len = axis.len();
    let a = Float3::new(axis.x/len, axis.y/len, axis.z/len);
    let (c, s) = (angle.cos(), angle.sin());
    let t = 1.0 - c;
    Transform {
        x: Float4::new(t*a.x*a.x + c, t*a.x*a.y - s*a.z, t*a.x*a.z + s*a.y, 0.0),
        y: Float4::new(t*a.x*a.y + s*a.z, t*a.y*a.y + c, t*a.y*a.z - s*a.x, 0.0),
        z: Float4::new(t*a.x*a.z - s*a.y, t*a.y*a.z + s*a.x, t*a.z*a.z + c, 0.0),
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DecomposedTransform { pub x: Float4, pub y: Float4, pub z: Float4, pub w: Float4 }
pub fn transform_decomposed_isfinite_safe(d: &DecomposedTransform) -> bool {
    d.x.is_finite() && d.y.is_finite() && d.z.is_finite() && d.w.is_finite()
}
fn column(m: &Transform, i: usize) -> Float3 {
    match i {
        0 => Float3::new(m.x.x, m.y.x, m.z.x),
        1 => Float3::new(m.x.y, m.y.y, m.z.y),
        _ => Float3::new(m.x.z, m.y.z, m.z.z),
    }
}
fn set_column(m: &mut Transform, i: usize, v: Float3) {
    match i {
        0 => { m.x.x = v.x; m.y.x = v.y; m.z.x = v.z; }
        1 => { m.x.y = v.x; m.y.y = v.y; m.z.y = v.z; }
        _ => { m.x.z = v.x; m.y.z = v.y; m.z.z = v.z; }
    }
}
fn safe_divide(v: Float3, s: f32) -> Float3 {
    if s == 0.0 { Float3::default() } else { Float3::new(v.x/s, v.y/s, v.z/s) }
}
fn dot3(a: Float3, b: Float3) -> f32 { a.x*b.x + a.y*b.y + a.z*b.z }
fn transform_to_quat(m: &Transform) -> Float4 {
    // Returns (x, y, z, w) packing as in DecomposedTransform.x upstream.
    let trace = m.x.x + m.y.y + m.z.z;
    if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        Float4::new((m.z.y - m.y.z)/s, (m.x.z - m.z.x)/s, (m.y.x - m.x.y)/s, 0.25*s)
    } else if m.x.x > m.y.y && m.x.x > m.z.z {
        let s = (1.0 + m.x.x - m.y.y - m.z.z).sqrt() * 2.0;
        Float4::new(0.25*s, (m.x.y + m.y.x)/s, (m.x.z + m.z.x)/s, (m.z.y - m.y.z)/s)
    } else if m.y.y > m.z.z {
        let s = (1.0 + m.y.y - m.x.x - m.z.z).sqrt() * 2.0;
        Float4::new((m.x.y + m.y.x)/s, 0.25*s, (m.y.z + m.z.y)/s, (m.x.z - m.z.x)/s)
    } else {
        let s = (1.0 + m.z.z - m.x.x - m.y.y).sqrt() * 2.0;
        Float4::new((m.x.z + m.z.x)/s, (m.y.z + m.z.y)/s, 0.25*s, (m.y.x - m.x.y)/s)
    }
}
fn transform_decompose(tfm: &Transform) -> DecomposedTransform {
    let mut decomp = DecomposedTransform::default();
    decomp.y = Float4::new(tfm.x.w, tfm.y.w, tfm.z.w, 0.0);
    let mut m = *tfm;
    m.x.w = 0.0; m.y.w = 0.0; m.z.w = 0.0;
    let (mut colx, mut coly, mut colz) = (column(&m,0), column(&m,1), column(&m,2));
    let mut scale = Float3::default();
    let mut shear = Float3::default();
    scale.x = colx.len();
    colx = safe_divide(colx, scale.x);
    shear.z = dot3(colx, coly);
    coly = Float3::new(coly.x - shear.z*colx.x, coly.y - shear.z*colx.y, coly.z - shear.z*colx.z);
    scale.y = coly.len();
    coly = safe_divide(coly, scale.y);
    shear.y = dot3(colx, colz);
    colz = Float3::new(colz.x - shear.y*colx.x, colz.y - shear.y*colx.y, colz.z - shear.y*colx.z);
    shear.x = dot3(coly, colz);
    colz = Float3::new(colz.x - shear.x*coly.x, colz.y - shear.x*coly.y, colz.z - shear.x*coly.z);
    scale.z = colz.len();
    colz = safe_divide(colz, scale.z);
    set_column(&mut m, 0, colx);
    set_column(&mut m, 1, coly);
    set_column(&mut m, 2, colz);
    // Negative scale check via determinant sign.
    let det = dot3(colx, Float3::new(coly.y*colz.z - coly.z*colz.y,
                                     coly.z*colz.x - coly.x*colz.z,
                                     coly.x*colz.y - coly.y*colz.x));
    if det < 0.0 {
        scale = Float3::new(-scale.x, -scale.y, -scale.z);
        for row in [&mut m.x, &mut m.y, &mut m.z] {
            row.x = -row.x; row.y = -row.y; row.z = -row.z;
        }
    }
    decomp.x = transform_to_quat(&m);
    decomp.y.w = scale.x;
    decomp.z = Float4::new(shear.z, shear.y, 0.0, scale.y);
    decomp.w = Float4::new(shear.x, 0.0, 0.0, scale.z);
    decomp
}
pub fn transform_motion_decompose(motion: &[Transform]) -> Vec<DecomposedTransform> {
    let mut decomp: Vec<DecomposedTransform> = motion.iter().map(transform_decompose).collect();
    for i in 1..decomp.len() {
        if dot4(decomp[i-1].x, decomp[i].x) < 0.0 {
            decomp[i].x = -decomp[i].x;
        }
    }
    for i in 0..decomp.len() {
        let scale = Float3::new(decomp[i].y.w, decomp[i].z.w, decomp[i].w.w);
        if !scale.is_zero() { continue; }
        if i > 0 {
            decomp[i].x = decomp[i-1].x;
        } else if i + 1 < decomp.len() {
            decomp[i].x = decomp[i+1].x;
        }
    }
    decomp
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn degenerated() {
        let decomp = transform_motion_decompose(&[transform_scale(Float3::default())]);
        assert!(transform_decomposed_isfinite_safe(&decomp[0]));
        let rot = transform_rotate(std::f32::consts::FRAC_PI_4, Float3::new(1.0,1.0,1.0));
        let zero = transform_scale(Float3::default());
        let d = transform_motion_decompose(&[rot, zero]);
        assert!(len4(d[1].x - d[0].x) <= 1e-6);
        let d = transform_motion_decompose(&[zero, rot]);
        assert!(len4(d[0].x - d[1].x) <= 1e-6);
    }
}
