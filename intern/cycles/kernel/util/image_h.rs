//! Rust mirror of upstream `intern/cycles/kernel/util/image.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/image.h";
pub const ORIGINAL_LINES: u32 = 430;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
impl Float2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s) }
    pub fn len_sq(self) -> f32 { self.x*self.x + self.y*self.y }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dual2 { pub val: Float2, pub dx: Float2, pub dy: Float2 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Float4 {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self { Self { x, y, z, w } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v, 1.0) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x,self.y+o.y,self.z+o.z,self.w+o.w) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s,self.y*s,self.z*s,self.w*s) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ExtensionType { #[default] Repeat = 0, Extend = 1, Clip = 2, Mirror = 3 }
pub const EXTENSION_NUM_TYPES: u8 = 4;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum InterpolationType { Linear = 0, Closest = 1, Cubic = 2, Smart = 3, #[default] None = 255 }
pub const KERNEL_IMAGE_NONE: i32 = i32::MAX;
pub const KERNEL_IMAGE_TEX_PADDING: i32 = 2;
pub const IMAGE_MISSING_RGBA: Float4 = Float4 { x: 1.0, y: 0.0, z: 1.0, w: 1.0 };

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ImageDataType { #[default] Float4 = 0, Byte4 = 1, Half4 = 2, Float = 3, Byte = 4,
    Half = 5, Ushort4 = 6, Ushort = 7, NanovdbFloat = 8, NanovdbFloat3 = 9,
    NanovdbFloat4 = 10, NanovdbFpn = 11, NanovdbFp16 = 12, NanovdbEmpty = 13 }
pub fn cubic_spline_weights(t: f32) -> [f32; 4] {
    [((-t / 6.0 + 0.5) * t - 0.5) * t + 1.0 / 6.0,
     ((0.5 * t - 1.0) * t) * t + 2.0 / 3.0,
     ((-0.5 * t + 0.5) * t + 0.5) * t + 1.0 / 6.0,
     t * t * t / 6.0]
}
pub fn read_uchar4(r: [u8; 4]) -> Float4 {
    Float4::new(r[0] as f32 / 255.0, r[1] as f32 / 255.0, r[2] as f32 / 255.0, r[3] as f32 / 255.0)
}
pub fn read_ushort4(r: [u16; 4]) -> Float4 {
    Float4::new(r[0] as f32 / 65535.0, r[1] as f32 / 65535.0,
                r[2] as f32 / 65535.0, r[3] as f32 / 65535.0)
}
pub fn read_half(bits: u16) -> f32 {
    let sign = if bits & 0x8000 != 0 { -1.0 } else { 1.0 };
    let exp = ((bits >> 10) & 0x1F) as i32;
    let frac = (bits & 0x3FF) as f32;
    if exp == 0 { sign * (frac / 1024.0) * 2f32.powi(-14) }
    else if exp == 31 { if frac == 0.0 { sign * f32::INFINITY } else { f32::NAN } }
    else { sign * (1.0 + frac / 1024.0) * 2f32.powi(exp - 15) }
}
pub fn read_half4(r: [u16; 4]) -> Float4 {
    Float4::new(read_half(r[0]), read_half(r[1]), read_half(r[2]), read_half(r[3]))
}
#[derive(Clone, Debug, PartialEq)]
pub struct KernelImageInfo {
    pub data_type: ImageDataType, pub interpolation: InterpolationType,
    pub extension: ExtensionType, pub width: i32, pub height: i32,
    pub pixels: Vec<Float4>, // decoded stand-in for the device pointer
}
impl KernelImageInfo {
    pub fn inv_width(&self) -> f32 { if self.width != 0 { 1.0 / self.width as f32 } else { 0.0 } }
    pub fn inv_height(&self) -> f32 { if self.height != 0 { 1.0 / self.height as f32 } else { 0.0 } }
    fn read(&self, x: i32, y: i32) -> Float4 {
        self.pixels.get((y as i64 * self.width as i64 + x as i64).max(0) as usize)
            .copied().unwrap_or_default()
    }
    fn read_clip(&self, x: i32, y: i32) -> Float4 {
        if x < 0 || x >= self.width || y < 0 || y >= self.height { Float4::default() }
        else { self.read(x, y) }
    }
}
fn frac(x: f32) -> (f32, i32) {
    let i = x as i32 - if x < 0.0 { 1 } else { 0 };
    (x - i as f32, i)
}
fn wrap_periodic(x: i32, w: i32) -> i32 { let r = x % w; if r < 0 { r + w } else { r } }
fn wrap_clamp(x: i32, w: i32) -> i32 { x.clamp(0, w - 1) }
fn wrap_mirror(x: i32, w: i32) -> i32 {
    let m = (x + if x < 0 { 1 } else { 0 }).abs() % (2 * w);
    if m >= w { 2 * w - m - 1 } else { m }
}
fn wrap_axis(ext: ExtensionType, x: i32, w: i32) -> i32 {
    match ext { ExtensionType::Repeat => wrap_periodic(x, w),
                ExtensionType::Extend => wrap_clamp(x, w),
                ExtensionType::Mirror => wrap_mirror(x, w),
                ExtensionType::Clip => x }
}
pub fn interp_closest(info: &KernelImageInfo, x: f32, y: f32) -> Float4 {
    let (_, ix) = frac(x); let (_, iy) = frac(y);
    if info.extension == ExtensionType::Clip
        && (ix < 0 || ix >= info.width || iy < 0 || iy >= info.height) {
        return Float4::default();
    }
    info.read(wrap_axis(info.extension, ix, info.width),
              wrap_axis(info.extension, iy, info.height))
}
pub fn interp_linear(info: &KernelImageInfo, x: f32, y: f32) -> Float4 {
    let (tx, ix) = frac(x - 0.5); let (ty, iy) = frac(y - 0.5);
    if info.extension == ExtensionType::Clip {
        if ix < -1 || ix >= info.width || iy < -1 || iy >= info.height {
            return Float4::default();
        }
        let g = |a: i32, b: i32| info.read_clip(a, b);
        return g(ix, iy).scale((1.0-ty)*(1.0-tx)).add(g(ix+1, iy).scale((1.0-ty)*tx))
            .add(g(ix, iy+1).scale(ty*(1.0-tx))).add(g(ix+1, iy+1).scale(ty*tx));
    }
    let xs = [wrap_axis(info.extension, ix, info.width), wrap_axis(info.extension, ix+1, info.width)];
    let ys = [wrap_axis(info.extension, iy, info.height), wrap_axis(info.extension, iy+1, info.height)];
    info.read(xs[0], ys[0]).scale((1.0-ty)*(1.0-tx))
        .add(info.read(xs[1], ys[0]).scale((1.0-ty)*tx))
        .add(info.read(xs[0], ys[1]).scale(ty*(1.0-tx)))
        .add(info.read(xs[1], ys[1]).scale(ty*tx))
}
pub fn interp_cubic(info: &KernelImageInfo, x: f32, y: f32) -> Float4 {
    let (tx, ix) = frac(x - 0.5); let (ty, iy) = frac(y - 0.5);
    if info.extension == ExtensionType::Clip
        && (ix < -2 || ix > info.width || iy < -2 || iy > info.height) {
        return Float4::default();
    }
    let xc: Vec<i32> = (-1..=2).map(|d| wrap_axis(info.extension, ix + d, info.width)).collect();
    let yc: Vec<i32> = (-1..=2).map(|d| wrap_axis(info.extension, iy + d, info.height)).collect();
    let (u, v) = (cubic_spline_weights(tx), cubic_spline_weights(ty));
    let mut out = Float4::default();
    for col in 0..4 {
        let mut row = Float4::default();
        for r in 0..4 { row = row.add(info.read_clip(xc[r], yc[col]).scale(u[r])); }
        out = out.add(row.scale(v[col]));
    }
    out
}
pub fn interp(info: &KernelImageInfo, x: f32, y: f32) -> Float4 {
    match info.interpolation {
        InterpolationType::Closest => interp_closest(info, x, y),
        InterpolationType::Linear => interp_linear(info, x, y),
        _ => interp_cubic(info, x, y),
    }
}
/// Full-image path (tiled path lives in image_2d); scalar types splat with alpha 1.
pub fn kernel_image_interp(info: Option<&KernelImageInfo>, uv: Dual2, missing: Float4) -> Float4 {
    let Some(info) = info else { return missing };
    if info.pixels.is_empty() { return Float4::default(); }
    let (x, y) = (uv.val.x * info.width as f32, uv.val.y * info.height as f32);
    match info.data_type {
        ImageDataType::Float | ImageDataType::Byte | ImageDataType::Half
        | ImageDataType::Ushort => Float4::splat(interp(info, x, y).x),
        ImageDataType::Float4 | ImageDataType::Byte4 | ImageDataType::Half4
        | ImageDataType::Ushort4 => interp(info, x, y),
        _ => missing,
    }
}
pub fn kernel_image_interp_with_udim(info: Option<&KernelImageInfo>, uv: Dual2,
                                     missing: Float4) -> Float4 {
    kernel_image_interp(info, uv, missing)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn img(interp: InterpolationType) -> KernelImageInfo {
        KernelImageInfo { data_type: ImageDataType::Float4, interpolation: interp,
            extension: ExtensionType::Extend, width: 2, height: 2,
            pixels: vec![Float4::splat(0.0), Float4::splat(1.0),
                         Float4::splat(2.0), Float4::splat(3.0)] }
    }
    #[test] fn sampling() {
        assert_eq!(interp_closest(&img(InterpolationType::Closest), 1.5, 0.5).x, 1.0);
        assert!((interp_linear(&img(InterpolationType::Linear), 1.0, 1.0).x - 1.5).abs() < 1e-6);
        let w = cubic_spline_weights(0.5);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert_eq!(read_half(0x3C00), 1.0);
        assert_eq!(kernel_image_interp(None, Dual2::default(), IMAGE_MISSING_RGBA), IMAGE_MISSING_RGBA);
    }
}
