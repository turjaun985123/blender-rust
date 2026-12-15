//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/lexit/simd.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Lane semantics mirrored scalar-wise over fixed arrays (the original is
//! NEON/SSE4.2 intrinsics, compiled only when available); no unsafe code.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/lexit/simd.hh";
pub const ORIGINAL_LINES: u32 = 829;
pub const STATUS: &str = "written-partial: NEON/SSE4.2 intrinsics replaced by scalar lane mirror";

/// Byte vector of `LANES` 16-byte lanes (`Size` in the original).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U8Base<const LANES: usize> { pub lanes: [[u8; 16]; LANES] }
pub type U8x16 = U8Base<1>;
pub type U8x32 = U8Base<2>;
pub type U8x64 = U8Base<4>;

impl<const LANES: usize> U8Base<LANES> {
    pub fn splat(scalar: u8) -> Self { Self { lanes: [[scalar; 16]; LANES] } }
    pub fn zero() -> Self { Self::splat(0) }
    pub fn load_unaligned(src: &[u8]) -> Self {
        let mut lanes = [[0u8; 16]; LANES];
        for (i, lane) in lanes.iter_mut().enumerate() {
            lane.copy_from_slice(&src[i * 16..i * 16 + 16]);
        }
        Self { lanes }
    }
    /// Aligned load in the original (asserts 16-byte alignment).
    pub fn load(src: &[u8]) -> Self { Self::load_unaligned(src) }
    pub fn store_unaligned(&self, dst: &mut [u8]) {
        for (i, lane) in self.lanes.iter().enumerate() {
            dst[i * 16..i * 16 + 16].copy_from_slice(lane);
        }
    }
    pub fn store(&self, dst: &mut [u8]) { self.store_unaligned(dst) }
    pub fn lane(&self, i: usize) -> U8x16 { U8Base { lanes: [self.lanes[i]] } }
    pub fn last(&self) -> u8 { self.lanes[LANES - 1][15] }
    pub fn first(&self) -> u8 { self.lanes[0][0] }
    fn map2(self, other: Self, f: impl Fn(u8, u8) -> u8) -> Self {
        let mut lanes = [[0u8; 16]; LANES];
        for i in 0..LANES {
            for j in 0..16 { lanes[i][j] = f(self.lanes[i][j], other.lanes[i][j]); }
        }
        Self { lanes }
    }
    fn map1(self, f: impl Fn(u8) -> u8) -> Self {
        let mut lanes = [[0u8; 16]; LANES];
        for i in 0..LANES {
            for j in 0..16 { lanes[i][j] = f(self.lanes[i][j]); }
        }
        Self { lanes }
    }
    pub fn and_scalar(self, b: u8) -> Self { self.map1(|a| a & b) }
    pub fn add_scalar(self, b: u8) -> Self { self.map1(|a| a.wrapping_add(b)) }
    pub fn lt_scalar(self, b: u8) -> Self {
        self.map1(|a| if a < b { 0xFF } else { 0 })
    }
    pub fn eq_scalar(self, b: u8) -> Self {
        self.map1(|a| if a == b { 0xFF } else { 0 })
    }
}
impl<const LANES: usize> Default for U8Base<LANES> {
    fn default() -> Self { Self::zero() }
}
impl<const LANES: usize> std::ops::BitXor for U8Base<LANES> {
    type Output = Self;
    fn bitxor(self, rhs: Self) -> Self { self.map2(rhs, |a, b| a ^ b) }
}
impl<const LANES: usize> std::ops::BitOr for U8Base<LANES> {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { self.map2(rhs, |a, b| a | b) }
}
impl<const LANES: usize> std::ops::BitOrAssign for U8Base<LANES> {
    fn bitor_assign(&mut self, rhs: Self) { *self = *self | rhs; }
}
impl<const LANES: usize> std::ops::BitAnd for U8Base<LANES> {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self { self.map2(rhs, |a, b| a & b) }
}
impl<const LANES: usize> std::ops::Not for U8Base<LANES> {
    type Output = Self;
    fn not(self) -> Self { self.map1(|a| !a) }
}
impl<const LANES: usize> std::ops::Add for U8Base<LANES> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { self.map2(rhs, |a, b| a.wrapping_add(b)) }
}
impl<const LANES: usize> std::ops::Sub for U8Base<LANES> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { self.map2(rhs, |a, b| a.wrapping_sub(b)) }
}
/// Lane-wise unsigned greater-than, 0xFF/0x00 masks (operator>).
pub fn gt<const LANES: usize>(a: U8Base<LANES>, b: U8Base<LANES>) -> U8Base<LANES> {
    a.map2(b, |x, y| if x > y { 0xFF } else { 0 })
}
pub fn lt<const LANES: usize>(a: U8Base<LANES>, b: U8Base<LANES>) -> U8Base<LANES> {
    a.map2(b, |x, y| if x < y { 0xFF } else { 0 })
}

/// 16-entry byte lookup table (shuffle).
#[derive(Clone, Copy, Debug)]
pub struct U8x16Table { pub table: U8x16 }
impl U8x16Table {
    pub fn load_unaligned(src: &[u8]) -> Self {
        Self { table: U8x16::load_unaligned(src) }
    }
    pub fn load(src: &[u8]) -> Self { Self::load_unaligned(src) }
    pub fn shuffle<const LANES: usize>(&self, index: U8Base<LANES>) -> U8Base<LANES> {
        index.map1(|i| self.table.lanes[0][(i & 0x0F) as usize])
    }
    /// Indices assumed < 16 (original: out-of-range is target-defined).
    pub fn unsafe_shuffle<const LANES: usize>(&self, index: U8Base<LANES>) -> U8Base<LANES> {
        self.shuffle(index)
    }
}
/// 64-entry lookup table built from four 16-entry tables.
#[derive(Clone, Copy, Debug)]
pub struct U8x64Table { pub tables: [U8x16Table; 4] }
impl U8x64Table {
    pub fn from_u8x64(table: U8x64) -> Self {
        Self { tables: [0, 1, 2, 3].map(|i| U8x16Table { table: table.lane(i) }) }
    }
    pub fn load_unaligned(src: &[u8]) -> Self {
        Self { tables: [0, 1, 2, 3].map(|i| U8x16Table::load_unaligned(&src[i * 16..])) }
    }
    pub fn load(src: &[u8]) -> Self { Self::load_unaligned(src) }
    pub fn shuffle<const LANES: usize>(&self, index: U8Base<LANES>) -> U8Base<LANES> {
        index.map1(|i| {
            let i = (i & 0x3F) as usize;
            self.tables[i / 16].table.lanes[0][i % 16]
        })
    }
}
/// 128-entry lookup table (two 64-entry halves).
#[derive(Clone, Copy, Debug)]
pub struct U8x128Table { pub tables: [U8x64Table; 2] }
impl U8x128Table {
    pub fn load_unaligned(src: &[u8]) -> Self {
        Self { tables: [U8x64Table::load_unaligned(src),
                        U8x64Table::load_unaligned(&src[64..])] }
    }
    pub fn load(src: &[u8]) -> Self { Self::load_unaligned(src) }
    pub fn shuffle<const LANES: usize>(&self, index: U8Base<LANES>) -> U8Base<LANES> {
        index.map1(|i| {
            let i = (i & 0x7F) as usize;
            self.tables[i / 64].tables[(i % 64) / 16].table.lanes[0][i % 16]
        })
    }
}

/// Per-byte select: mask 0xFF picks `a`, 0x00 picks `b`.
pub fn select<const LANES: usize>(
    a: U8Base<LANES>, b: U8Base<LANES>, mask: U8Base<LANES>,
) -> U8Base<LANES> {
    let mut lanes = [[0u8; 16]; LANES];
    for i in 0..LANES {
        for j in 0..16 {
            lanes[i][j] = if mask.lanes[i][j] != 0 { a.lanes[i][j] } else { b.lanes[i][j] };
        }
    }
    U8Base { lanes }
}

/// Shift all bytes right by `SHIFT`, filling with `fill_value` repeated
/// (original is specialized per shift amount; scalar form is general).
pub fn shift_lanes_right<const LANES: usize, const SHIFT: usize>(
    a: U8Base<LANES>, fill_value: u8,
) -> U8Base<LANES> {
    let total = LANES * 16;
    let mut flat = vec![fill_value; total];
    for i in 0..LANES {
        for j in 0..16 {
            let dst = i * 16 + j + SHIFT;
            if dst < total { flat[dst] = a.lanes[i][j]; }
        }
    }
    U8Base::load_unaligned(&flat)
}

pub fn is_zero<const LANES: usize>(a: U8Base<LANES>) -> U8Base<LANES> {
    a.map1(|v| if v == 0 { 0xFF } else { 0 })
}

/// Pack the high bit of each byte into a mask, first byte = lowest bit.
pub fn movemask64(mask: U8x64) -> u64 {
    let mut result = 0u64;
    for i in 0..4 {
        for j in 0..16 {
            if mask.lanes[i][j] & 0x80 != 0 { result |= 1u64 << (i * 16 + j); }
        }
    }
    result
}
pub fn movemask32(mask: U8x32) -> u32 {
    movemask64(U8Base { lanes: [mask.lanes[0], mask.lanes[1], [0; 16], [0; 16]] }) as u32
}
pub fn movemask16(mask: U8x16) -> u16 {
    movemask32(U8Base { lanes: [mask.lanes[0], [0; 16]] }) as u16
}

/// 16-bit lanes: `LANES` groups of 8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U16Base<const LANES: usize> { pub lanes: [[u16; 8]; LANES] }
pub type U16x16 = U16Base<2>;
pub type U16x64 = U16Base<8>;
impl U16x16 {
    /// Zero-extend 16 bytes to 16 u16s.
    pub fn from_u8(v: U8x16) -> Self {
        let mut lanes = [[0u16; 8]; 2];
        for i in 0..16 { lanes[i / 8][i % 8] = v.lanes[0][i] as u16; }
        Self { lanes }
    }
}
impl<const LANES: usize> U16Base<LANES> {
    pub fn store(&self, dst: &mut [u16]) {
        for (i, lane) in self.lanes.iter().enumerate() {
            dst[i * 8..i * 8 + 8].copy_from_slice(lane);
        }
    }
}

/// 32-bit lanes: `LANES` groups of 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U32Base<const LANES: usize> { pub lanes: [[u32; 4]; LANES] }
pub type U32x16 = U32Base<4>;
pub type U32x32 = U32Base<8>;
pub type U32x64 = U32Base<16>;
impl U32x16 {
    pub fn from_u8(v: U8x16) -> Self {
        let mut lanes = [[0u32; 4]; 4];
        for i in 0..16 { lanes[i / 4][i % 4] = v.lanes[0][i] as u32; }
        Self { lanes }
    }
    /// Narrow to bytes; the original saturates signed on SSE — this
    /// mirror saturates to 0..=127 to match that note.
    pub fn to_u8_saturating(self) -> U8x16 {
        let mut lane = [0u8; 16];
        for i in 0..16 {
            lane[i] = self.lanes[i / 4][i % 4].min(127) as u8;
        }
        U8Base { lanes: [lane] }
    }
}
impl<const LANES: usize> U32Base<LANES> {
    pub fn load_unaligned(src: &[u32]) -> Self {
        let mut lanes = [[0u32; 4]; LANES];
        for (i, lane) in lanes.iter_mut().enumerate() {
            lane.copy_from_slice(&src[i * 4..i * 4 + 4]);
        }
        Self { lanes }
    }
    pub fn load(src: &[u32]) -> Self { Self::load_unaligned(src) }
    pub fn store_unaligned(&self, dst: &mut [u32]) {
        for (i, lane) in self.lanes.iter().enumerate() {
            dst[i * 4..i * 4 + 4].copy_from_slice(lane);
        }
    }
    pub fn store(&self, dst: &mut [u32]) { self.store_unaligned(dst) }
    fn map2(self, other: Self, f: impl Fn(u32, u32) -> u32) -> Self {
        let mut lanes = [[0u32; 4]; LANES];
        for i in 0..LANES {
            for j in 0..4 { lanes[i][j] = f(self.lanes[i][j], other.lanes[i][j]); }
        }
        Self { lanes }
    }
    /// Lane-wise less-than mask (signed on SSE in the original).
    pub fn lt(self, other: Self) -> Self {
        self.map2(other, |a, b| if (a as i32) < (b as i32) { u32::MAX } else { 0 })
    }
    pub fn lt_scalar(self, b: u32) -> Self {
        self.map2(Self { lanes: [[b; 4]; LANES] },
                  |a, b| if (a as i32) < (b as i32) { u32::MAX } else { 0 })
    }
    pub fn gt_scalar(self, b: u32) -> Self {
        self.map2(Self { lanes: [[b; 4]; LANES] },
                  |a, b| if (a as i32) > (b as i32) { u32::MAX } else { 0 })
    }
    pub fn add_scalar(self, b: u32) -> Self {
        self.map2(Self { lanes: [[b; 4]; LANES] }, |a, b| a.wrapping_add(b))
    }
}
impl<const LANES: usize> std::ops::Sub for U32Base<LANES> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self { self.map2(rhs, |a, b| a.wrapping_sub(b)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lanes() {
        let a = U8x16::splat(3);
        let b = U8x16::splat(4);
        assert_eq!((a + b).first(), 7);
        assert_eq!(gt(b, a).first(), 0xFF);
        assert_eq!(movemask16(U8x16::splat(0x80)), 0xFFFF);
        let table = U8x16Table::load_unaligned(&(0u8..16).collect::<Vec<_>>());
        assert_eq!(table.shuffle(U8x16::splat(5)).first(), 5);
        let shifted = shift_lanes_right::<1, 1>(U8x16::splat(9), 0);
        assert_eq!((shifted.first(), shifted.last()), (0, 9));
        assert_eq!(U32x16::from_u8(U8x16::splat(2)).lanes[0][0], 2);
    }
}
