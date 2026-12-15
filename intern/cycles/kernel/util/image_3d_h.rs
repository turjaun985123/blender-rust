//! Rust mirror of upstream `intern/cycles/kernel/util/image_3d.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/image_3d.h";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str = "written-partial: NanoVDB grid accessor supplied as closure; LCG state as caller rand";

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
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v, 1.0) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s,self.y*s,self.z*s,self.w*s) }
}
pub const KERNEL_IMAGE_NONE: i32 = i32::MAX;
pub const IMAGE_MISSING_RGBA: Float4 = Float4 { x: 1.0, y: 0.0, z: 1.0, w: 1.0 };
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum InterpolationType { Linear = 0, Closest = 1, Cubic = 2, Smart = 3, #[default] None = 255 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ImageDataType { #[default] Float4 = 0, Byte4 = 1, Half4 = 2, Float = 3, Byte = 4,
    Half = 5, Ushort4 = 6, Ushort = 7, NanovdbFloat = 8, NanovdbFloat3 = 9,
    NanovdbFloat4 = 10, NanovdbFpn = 11, NanovdbFp16 = 12, NanovdbEmpty = 13 }
pub fn fill_cubic_weights(t: Float3) -> [Float3; 4] {
    let w = |v: f32| [((-v / 6.0 + 0.5) * v - 0.5) * v + 1.0 / 6.0,
                       ((0.5 * v - 1.0) * v) * v + 2.0 / 3.0,
                       ((-0.5 * v + 0.5) * v + 0.5) * v + 1.0 / 6.0,
                       v * v * v / 6.0];
    let (x, y, z) = (w(t.x), w(t.y), w(t.z));
    [Float3::new(x[0], y[0], z[0]), Float3::new(x[1], y[1], z[1]),
     Float3::new(x[2], y[2], z[2]), Float3::new(x[3], y[3], z[3])]
}
fn safe_divide(a: f32, b: f32) -> f32 { if b != 0.0 { a / b } else { 0.0 } }
pub fn interp_tricubic_stochastic(p: Float3, rand: &mut Float3) -> Float3 {
    let base = p.floor();
    let t = p.sub(base);
    let w = fill_cubic_weights(t);
    let mut total = w[0];
    let mut offset = Float3::splat(-1.0);
    for j in 1..4 {
        total = total.add(w[j]);
        let thresh = Float3::new(w[j].x / total.x, w[j].y / total.y, w[j].z / total.z);
        let pick = |r: &mut f32, th: f32, off: &mut f32| {
            if *r < th { *off = j as f32 - 1.0; *r = safe_divide(*r, th); }
            else { *r = safe_divide(*r - th, 1.0 - th); }
        };
        pick(&mut rand.x, thresh.x, &mut offset.x);
        pick(&mut rand.y, thresh.y, &mut offset.y);
        pick(&mut rand.z, thresh.z, &mut offset.z);
    }
    base.add(offset)
}
pub fn interp_trilinear_stochastic(p: Float3, rand: Float3) -> Float3 {
    let base = p.floor();
    let t = p.sub(base);
    Float3::new(if rand.x < t.x { base.x + 1.0 } else { base.x },
                if rand.y < t.y { base.y + 1.0 } else { base.y },
                if rand.z < t.z { base.z + 1.0 } else { base.z })
}
pub fn interp_stochastic(p: Float3, interpolation: &mut InterpolationType,
                         rand: &mut Float3) -> Float3 {
    let out = match interpolation {
        InterpolationType::Cubic => interp_tricubic_stochastic(p, rand),
        InterpolationType::Linear => interp_trilinear_stochastic(p, *rand),
        _ => p,
    };
    *interpolation = InterpolationType::Closest;
    out
}
pub type Int3 = [i32; 3];
pub fn kernel_image_interp_trilinear_nanovdb<F: FnMut(Int3) -> Float4>(get: &mut F, p: Float3) -> Float4 {
    let base = p.floor();
    let t = p.sub(base);
    let (ix, iy, iz) = (base.x as i32, base.y as i32, base.z as i32);
    let mix = |a: Float4, b: Float4, s: f32| a.scale(1.0 - s).add(b.scale(s));
    // Corner pairing mirrors upstream nesting.
    mix(mix(mix(get([ix,iy,iz]), get([ix,iy,iz+1]), t.z),
            mix(get([ix,iy+1,iz+1]), get([ix,iy+1,iz]), 1.0 - t.z), t.y),
        mix(mix(get([ix+1,iy+1,iz]), get([ix+1,iy+1,iz+1]), t.z),
            mix(get([ix+1,iy,iz+1]), get([ix+1,iy,iz]), 1.0 - t.z), 1.0 - t.y),
        t.x)
}
pub fn kernel_image_interp_tricubic_nanovdb<F: FnMut(Int3) -> Float4>(get: &mut F, p: Float3) -> Float4 {
    let base = p.floor();
    let t = p.sub(base);
    let idx = [base.x as i32 - 1, base.y as i32 - 1, base.z as i32 - 1];
    let w = fill_cubic_weights(t);
    let mut result = Float4::default();
    for k in 0..4 {
        let mut col = Float4::default();
        for j in 0..4 {
            let mut row = Float4::default();
            for i in 0..4 {
                row = row.add(get([idx[0] + i as i32, idx[1] + j as i32, idx[2] + k as i32])
                              .scale([w[0].x, w[1].x, w[2].x, w[3].x][i]));
            }
            col = col.add(row.scale([w[0].y, w[1].y, w[2].y, w[3].y][j]));
        }
        result = result.add(col.scale([w[0].z, w[1].z, w[2].z, w[3].z][k]));
    }
    result
}
pub fn kernel_image_interp_nanovdb<F: FnMut(Int3) -> Float4>(get: &mut F, p: Float3,
                                                             interp: InterpolationType) -> Float4 {
    match interp {
        InterpolationType::Closest => {
            let b = p.floor();
            get([b.x as i32, b.y as i32, b.z as i32])
        }
        InterpolationType::Linear => kernel_image_interp_trilinear_nanovdb(get, p),
        _ => kernel_image_interp_tricubic_nanovdb(get, p),
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Image3dTexture {
    pub data_type: ImageDataType, pub interpolation: InterpolationType,
    pub use_transform_3d: bool, pub transform_3d: [[f32; 4]; 3],
}
impl Default for Image3dTexture {
    fn default() -> Self { Self { data_type: ImageDataType::NanovdbEmpty,
        interpolation: InterpolationType::None, use_transform_3d: false,
        transform_3d: [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]] } }
}
pub fn transform_point(m: &[[f32; 4]; 3], p: Float3) -> Float3 {
    Float3::new(m[0][0]*p.x + m[0][1]*p.y + m[0][2]*p.z + m[0][3],
                m[1][0]*p.x + m[1][1]*p.y + m[1][2]*p.z + m[1][3],
                m[2][0]*p.x + m[2][1]*p.y + m[2][2]*p.z + m[2][3])
}
pub fn kernel_image_interp_3d<F: FnMut(Int3) -> Float4>(tex: &Image3dTexture, mut p: Float3,
    interp: InterpolationType, stochastic_rand: Option<Float3>, get: &mut F) -> Float4 {
    if tex.use_transform_3d { p = transform_point(&tex.transform_3d, p); }
    let mut interpolation = if interp == InterpolationType::None { tex.interpolation } else { interp };
    if let Some(mut rand) = stochastic_rand {
        p = interp_stochastic(p, &mut interpolation, &mut rand);
    }
    match tex.data_type {
        ImageDataType::NanovdbFloat | ImageDataType::NanovdbFpn | ImageDataType::NanovdbFp16 => {
            Float4::splat(kernel_image_interp_nanovdb(get, p, interpolation).x)
        }
        ImageDataType::NanovdbFloat3 => {
            let v = kernel_image_interp_nanovdb(get, p, interpolation);
            Float4::new(v.x, v.y, v.z, 1.0)
        }
        ImageDataType::NanovdbFloat4 => kernel_image_interp_nanovdb(get, p, interpolation),
        ImageDataType::NanovdbEmpty => Float4::default(),
        _ => IMAGE_MISSING_RGBA,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn trilinear_and_dispatch() {
        let mut get = |c: Int3| Float4::splat((c[0] + c[1] + c[2]) as f32);
        let v = kernel_image_interp_trilinear_nanovdb(&mut get, Float3::new(0.5, 0.5, 0.5));
        assert!((v.x - 1.5).abs() < 1e-6);
        let tex = Image3dTexture { data_type: ImageDataType::NanovdbFloat,
                                   interpolation: InterpolationType::Closest, ..Default::default() };
        let out = kernel_image_interp_3d(&tex, Float3::new(1.2, 2.2, 3.2),
                                         InterpolationType::None, None, &mut get);
        assert_eq!(out, Float4::splat(6.0));
        let mut interp = InterpolationType::Linear;
        let mut rand = Float3::splat(0.1);
        let _ = interp_stochastic(Float3::splat(0.5), &mut interp, &mut rand);
        assert_eq!(interp, InterpolationType::Closest);
    }
}
