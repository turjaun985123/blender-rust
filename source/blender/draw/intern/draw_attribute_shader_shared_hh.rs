//! Port of upstream Blender `source/blender/draw/intern/draw_attribute_shader_shared.hh` (commit 7d892b4e).
//! Self-contained stand-ins; GPU work is recorded as plans, not executed.
//! Write-only conversion: tests below are written, not run.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_attribute_shader_shared.hh";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written";

//! Host/shared attribute storage types with load/as-data conversions,
//! including packed snorm normals (CPU equivalents of the shader packing).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct StoredFloat4 { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl StoredFloat4 {
    pub fn load_data(&self) -> [f32; 4] { [self.x, self.y, self.z, self.w] }
    pub fn as_data(v: [f32; 4]) -> Self { Self { x: v[0], y: v[1], z: v[2], w: v[3] } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct StoredFloat3 { pub x: f32, pub y: f32, pub z: f32 }
impl StoredFloat3 {
    pub fn load_data(&self) -> [f32; 3] { [self.x, self.y, self.z] }
    pub fn as_data(v: [f32; 3]) -> Self { Self { x: v[0], y: v[1], z: v[2] } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct StoredFloat2 { pub x: f32, pub y: f32 }
impl StoredFloat2 {
    pub fn load_data(&self) -> [f32; 2] { [self.x, self.y] }
    pub fn as_data(v: [f32; 2]) -> Self { Self { x: v[0], y: v[1] } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct StoredFloat { pub x: f32 }
impl StoredFloat {
    pub fn load_data(&self) -> f32 { self.x }
    pub fn as_data(v: f32) -> Self { Self { x: v } }
}

fn pack_snorm(v: f32, bits: u32) -> u32 {
    let max = ((1u32 << (bits - 1)) - 1) as f32;
    let q = (v.clamp(-1.0, 1.0) * max).round() as i32;
    (q as u32) & ((1u32 << bits) - 1)
}
fn unpack_snorm(packed: u32, bits: u32) -> f32 {
    let max = ((1u32 << (bits - 1)) - 1) as f32;
    let sign = 1u32 << (bits - 1);
    let v = if packed & sign != 0 {
        packed as i32 - (1i32 << bits)
    } else { packed as i32 };
    (v as f32 / max).clamp(-1.0, 1.0)
}

/// Low-quality normal: snorm 10/10/10 (+2 unused bits).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct StoredNormalLq { pub xyz: u32 }
impl StoredNormalLq {
    pub fn as_data(v: [f32; 3]) -> Self {
        Self { xyz: pack_snorm(v[0], 10) | (pack_snorm(v[1], 10) << 10)
                    | (pack_snorm(v[2], 10) << 20) }
    }
    pub fn load_data(&self) -> [f32; 3] {
        [unpack_snorm(self.xyz & 0x3FF, 10),
         unpack_snorm((self.xyz >> 10) & 0x3FF, 10),
         unpack_snorm((self.xyz >> 20) & 0x3FF, 10)]
    }
}

/// High-quality normal: snorm 16/16 in xy, z in the low half of zw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct StoredNormalHq { pub xy: u32, pub zw: u32 }
impl StoredNormalHq {
    pub fn as_data(v: [f32; 3]) -> Self {
        Self { xy: pack_snorm(v[0], 16) | (pack_snorm(v[1], 16) << 16),
               zw: pack_snorm(v[2], 16) | (pack_snorm(v[2], 16) << 16) }
    }
    pub fn load_data(&self) -> [f32; 3] {
        [unpack_snorm(self.xy & 0xFFFF, 16),
         unpack_snorm((self.xy >> 16) & 0xFFFF, 16),
         unpack_snorm(self.zw & 0xFFFF, 16)]
    }
}

// Legacy free-function forms.
pub fn load_data4(d: StoredFloat4) -> [f32; 4] { d.load_data() }
pub fn load_data3(d: StoredFloat3) -> [f32; 3] { d.load_data() }
pub fn load_data2(d: StoredFloat2) -> [f32; 2] { d.load_data() }
pub fn load_data1(d: StoredFloat) -> f32 { d.load_data() }
pub fn as_data4(v: [f32; 4]) -> StoredFloat4 { StoredFloat4::as_data(v) }
pub fn as_data3(v: [f32; 3]) -> StoredFloat3 { StoredFloat3::as_data(v) }
pub fn as_data2(v: [f32; 2]) -> StoredFloat2 { StoredFloat2::as_data(v) }
pub fn as_data1(v: f32) -> StoredFloat { StoredFloat::as_data(v) }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct StoredUint { pub x: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct StoredUint2 { pub x: u32, pub y: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct StoredUint3 { pub x: u32, pub y: u32, pub z: u32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct StoredUint4 { pub x: u32, pub y: u32, pub z: u32, pub w: u32 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trips() {
        assert_eq!(as_data4([1.0, 2.0, 3.0, 4.0]).load_data(), [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(CurveType::Nurbs as u32, 3);
        let n = [0.0, 0.0, 1.0];
        let lq = StoredNormalLq::as_data(n).load_data();
        assert!((lq[2] - 1.0).abs() < 0.01 && lq[0].abs() < 0.01);
        let hq = StoredNormalHq::as_data([-1.0, 0.5, 0.25]).load_data();
        assert!((hq[0] + 1.0).abs() < 0.001 && (hq[1] - 0.5).abs() < 0.001);
    }
}
