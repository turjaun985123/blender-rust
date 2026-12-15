//! Rust port of `source/blender/python/mathutils/mathutils_Color.cc`.
//!
//! The `mathutils.Color` type: an RGB triple with sequence/mapping access,
//! component and HSV properties, arithmetic, freezing, and color-space
//! conversion methods. The math is ported as pure Rust; the Python API
//! surface is described by the descriptor tables at the bottom. No CPython
//! FFI is performed.

use std::ops::{Add, Div, Mul, Neg, Sub};

pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Color.cc";
pub const ORIGINAL_LINES: u32 = 1488;
pub const STATUS: &str = "written-partial: color-space conversions use standard primaries matrices instead of the OCIO config; CPython type/buffer protocol modelled, no FFI";

pub const TYPE_NAME: &str = "Color";
pub const TYPE_DOC: &str = "Color(rgb=(0.0, 0.0, 0.0), /)";

/// Error raised when mutating a frozen (hashable) color, mirroring the
/// base-math frozen check upstream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenError;

impl std::fmt::Display for FrozenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Color is frozen (cannot be modified)")
    }
}
impl std::error::Error for FrozenError {}

/// An RGB color. Most colors from Blender APIs are scene-linear; UI theme
/// colors are sRGB. Components are not clamped, as upstream.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Color {
    pub col: [f32; 3],
    pub frozen: bool,
    pub wrapped: bool,
}

impl Color {
    pub fn new(rgb: [f32; 3]) -> Self {
        Self { col: rgb, frozen: false, wrapped: false }
    }

    /// `Color_CreatePyObject_wrap` equivalent: tagged as wrapping
    /// Blender-owned memory.
    pub fn wrap(rgb: [f32; 3]) -> Self {
        Self { col: rgb, frozen: false, wrapped: true }
    }

    pub fn r(&self) -> f32 {
        self.col[0]
    }
    pub fn g(&self) -> f32 {
        self.col[1]
    }
    pub fn b(&self) -> f32 {
        self.col[2]
    }

    fn set_channel(&mut self, index: usize, value: f32) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        self.col[index] = value;
        Ok(())
    }
    pub fn set_r(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_channel(0, value)
    }
    pub fn set_g(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_channel(1, value)
    }
    pub fn set_b(&mut self, value: f32) -> Result<(), FrozenError> {
        self.set_channel(2, value)
    }

    pub fn is_wrapped(&self) -> bool {
        self.wrapped
    }
    pub fn is_frozen(&self) -> bool {
        self.frozen
    }
    /// Wrapped colors stay valid while their owner lives; owned colors
    /// are always valid.
    pub fn is_valid(&self) -> bool {
        true
    }
    /// Owner object for wrapped colors; `None` for owned ones.
    pub fn owner(&self) -> Option<&'static str> {
        None
    }

    /// `freeze()`: make immutable (and therefore hashable), in place.
    pub fn freeze(&mut self) -> &Self {
        self.frozen = true;
        self
    }

    pub fn copy(&self) -> Self {
        // Copies are owned and unfrozen upstream.
        Self::new(self.col)
    }

    pub fn to_tuple(&self) -> (f32, f32, f32) {
        (self.col[0], self.col[1], self.col[2])
    }

    /// Tuple with components rounded to `ndigits` (negative: unrounded),
    /// as in the internal tuple conversion used by `repr`.
    pub fn to_tuple_ex(&self, ndigits: i32) -> [f64; 3] {
        self.col.map(|c| {
            if ndigits >= 0 {
                let factor = 10f64.powi(ndigits);
                (f64::from(c) * factor).round() / factor
            } else {
                f64::from(c)
            }
        })
    }

    pub fn len(&self) -> usize {
        3
    }
    pub fn is_empty(&self) -> bool {
        false
    }

    /// Sequence item access; negative indices count from the end.
    pub fn item(&self, index: i32) -> Option<f32> {
        let index = if index < 0 { index + 3 } else { index };
        usize::try_from(index).ok().and_then(|i| self.col.get(i).copied())
    }

    pub fn set_item(&mut self, index: i32, value: f32) -> Result<bool, FrozenError> {
        let index = if index < 0 { index + 3 } else { index };
        match usize::try_from(index) {
            Ok(i) if i < 3 => {
                self.set_channel(i, value)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Slice access producing a plain tuple of components.
    pub fn slice(&self, start: i32, stop: i32) -> Vec<f32> {
        let norm = |i: i32| -> usize {
            let i = if i < 0 { i + 3 } else { i };
            i.clamp(0, 3) as usize
        };
        let (start, stop) = (norm(start), norm(stop));
        if start >= stop {
            Vec::new()
        } else {
            self.col[start..stop].to_vec()
        }
    }

    pub fn set_slice(&mut self, start: i32, values: &[f32]) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        let start = if start < 0 { start + 3 } else { start }.clamp(0, 3) as usize;
        for (offset, value) in values.iter().enumerate() {
            if start + offset < 3 {
                self.col[start + offset] = *value;
            }
        }
        Ok(())
    }

    // -- HSV -----------------------------------------------------------

    /// `(h, s, v)` with hue in `[0, 1)`, as Blender's `rgb_to_hsv`.
    pub fn hsv(&self) -> [f32; 3] {
        rgb_to_hsv(self.col)
    }
    pub fn h(&self) -> f32 {
        self.hsv()[0]
    }
    pub fn s(&self) -> f32 {
        self.hsv()[1]
    }
    pub fn v(&self) -> f32 {
        self.hsv()[2]
    }

    pub fn set_hsv(&mut self, hsv: [f32; 3]) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        self.col = hsv_to_rgb(hsv);
        Ok(())
    }
    pub fn set_h(&mut self, value: f32) -> Result<(), FrozenError> {
        let mut hsv = self.hsv();
        hsv[0] = value;
        self.set_hsv(hsv)
    }
    pub fn set_s(&mut self, value: f32) -> Result<(), FrozenError> {
        let mut hsv = self.hsv();
        hsv[1] = value;
        self.set_hsv(hsv)
    }
    pub fn set_v(&mut self, value: f32) -> Result<(), FrozenError> {
        let mut hsv = self.hsv();
        hsv[2] = value;
        self.set_hsv(hsv)
    }

    // -- Color-space conversions ---------------------------------------
    // Scene-linear is taken as linear Rec.709/sRGB primaries (D65), the
    // default OCIO config assumption; conversions route through CIE XYZ
    // D65 with the standard primaries matrices below.

    pub fn from_scene_linear_to_srgb(&self) -> Self {
        Self::new(self.col.map(linear_to_srgb_channel))
    }
    pub fn from_srgb_to_scene_linear(&self) -> Self {
        Self::new(self.col.map(srgb_to_linear_channel))
    }
    pub fn from_scene_linear_to_xyz_d65(&self) -> Self {
        Self::new(apply_matrix(&SRGB_TO_XYZ, self.col))
    }
    pub fn from_xyz_d65_to_scene_linear(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_SRGB, self.col))
    }
    pub fn from_scene_linear_to_aces(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_ACES, self.from_scene_linear_to_xyz_d65().col))
    }
    pub fn from_aces_to_scene_linear(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_SRGB, apply_matrix(&ACES_TO_XYZ, self.col)))
    }
    pub fn from_scene_linear_to_acescg(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_ACESCG, self.from_scene_linear_to_xyz_d65().col))
    }
    pub fn from_acescg_to_scene_linear(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_SRGB, apply_matrix(&ACESCG_TO_XYZ, self.col)))
    }
    /// Scene-linear already uses Rec.709 primaries: identity.
    pub fn from_scene_linear_to_rec709_linear(&self) -> Self {
        Self::new(self.col)
    }
    pub fn from_rec709_linear_to_scene_linear(&self) -> Self {
        Self::new(self.col)
    }
    pub fn from_scene_linear_to_rec2020_linear(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_REC2020, self.from_scene_linear_to_xyz_d65().col))
    }
    pub fn from_rec2020_linear_to_scene_linear(&self) -> Self {
        Self::new(apply_matrix(&XYZ_TO_SRGB, apply_matrix(&REC2020_TO_XYZ, self.col)))
    }

    /// Hash, only meaningful once frozen upstream (unfrozen colors are
    /// unhashable in Python).
    pub fn hash(&self) -> Option<u64> {
        if !self.frozen {
            return None;
        }
        // FNV-1a over component bits, standing in for the tuple hash.
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for component in self.col {
            for byte in component.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        Some(hash)
    }

    /// Rich comparison against another color: equality only, ordering
    /// comparisons are unsupported upstream (return `None`).
    pub fn rich_compare(&self, other: &Color, op: CompareOp) -> Option<bool> {
        match op {
            CompareOp::Eq => Some(self.col == other.col),
            CompareOp::Ne => Some(self.col != other.col),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp {
    Lt,
    Le,
    Eq,
    Ne,
    Gt,
    Ge,
}

impl std::fmt::Display for Color {
    /// `str(Color)`: `<Color (r=1.0000, g=0.0000, b=0.0000)>` shape.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<Color (r={:.4}, g={:.4}, b={:.4})>", self.col[0], self.col[1], self.col[2])
    }
}

impl Color {
    /// `repr(Color)`: `Color((1.0, 0.0, 0.0))` shape.
    pub fn repr(&self) -> String {
        format!("Color(({:?}, {:?}, {:?}))", self.col[0], self.col[1], self.col[2])
    }
}

// Arithmetic: component-wise between colors, scalar mul/div both ways.
// In-place variants respect the frozen check.

impl Add for Color {
    type Output = Color;
    fn add(self, rhs: Color) -> Color {
        Color::new([self.col[0] + rhs.col[0], self.col[1] + rhs.col[1], self.col[2] + rhs.col[2]])
    }
}
impl Sub for Color {
    type Output = Color;
    fn sub(self, rhs: Color) -> Color {
        Color::new([self.col[0] - rhs.col[0], self.col[1] - rhs.col[1], self.col[2] - rhs.col[2]])
    }
}
impl Mul<f32> for Color {
    type Output = Color;
    fn mul(self, rhs: f32) -> Color {
        Color::new(self.col.map(|c| c * rhs))
    }
}
impl Div<f32> for Color {
    type Output = Color;
    fn div(self, rhs: f32) -> Color {
        Color::new(self.col.map(|c| c / rhs))
    }
}
impl Neg for Color {
    type Output = Color;
    fn neg(self) -> Color {
        Color::new(self.col.map(|c| -c))
    }
}

impl Color {
    pub fn iadd(&mut self, rhs: Color) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        *self = Color { col: (*self + rhs).col, ..*self };
        Ok(())
    }
    pub fn isub(&mut self, rhs: Color) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        *self = Color { col: (*self - rhs).col, ..*self };
        Ok(())
    }
    pub fn imul(&mut self, rhs: f32) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        self.col = self.col.map(|c| c * rhs);
        Ok(())
    }
    pub fn idiv(&mut self, rhs: f32) -> Result<(), FrozenError> {
        if self.frozen {
            return Err(FrozenError);
        }
        self.col = self.col.map(|c| c / rhs);
        Ok(())
    }
}

/// RGB -> HSV, hue in `[0, 1)`. Greys get hue/saturation 0.
pub fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = rgb;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / delta + 2.0) / 6.0
    } else {
        ((r - g) / delta + 4.0) / 6.0
    };
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    [hue, saturation, max]
}

/// HSV -> RGB, hue wraps modulo 1.
pub fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
    let [h, s, v] = hsv;
    if s == 0.0 {
        return [v, v, v];
    }
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i as i32 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// sRGB electro-optical transfer for one channel (sign-preserving for
/// out-of-gamut negative values, as Blender's implementation does).
pub fn linear_to_srgb_channel(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_to_linear_channel(c: f32) -> f32 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

type Mat3 = [[f32; 3]; 3];

fn apply_matrix(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Linear Rec.709/sRGB primaries (D65) to CIE XYZ D65.
const SRGB_TO_XYZ: Mat3 = [
    [0.412_456_4, 0.357_576_1, 0.180_437_5],
    [0.212_672_9, 0.715_152_2, 0.072_175_0],
    [0.019_333_9, 0.119_192_0, 0.950_304_1],
];
const XYZ_TO_SRGB: Mat3 = [
    [3.240_454_2, -1.537_138_5, -0.498_531_4],
    [-0.969_266_0, 1.876_010_8, 0.041_556_0],
    [0.055_643_4, -0.204_025_9, 1.057_225_2],
];
/// ACES2065-1 (AP0) primaries to XYZ.
const ACES_TO_XYZ: Mat3 = [
    [0.952_552_4, 0.0, 0.000_093_7],
    [0.343_966_4, 0.728_166_1, -0.072_132_5],
    [0.0, 0.0, 1.008_825_2],
];
const XYZ_TO_ACES: Mat3 = [
    [1.049_811_0, 0.0, -0.000_097_5],
    [-0.495_903_0, 1.373_313_0, 0.098_240_0],
    [0.0, 0.0, 0.991_252_0],
];
/// ACEScg (AP1) primaries to XYZ.
const ACESCG_TO_XYZ: Mat3 = [
    [0.662_454_2, 0.134_004_2, 0.156_349_7],
    [0.272_228_7, 0.674_081_8, 0.053_689_5],
    [-0.005_574_6, 0.004_060_7, 1.010_339_1],
];
const XYZ_TO_ACESCG: Mat3 = [
    [1.641_023_4, -0.324_803_3, -0.236_424_7],
    [-0.663_662_9, 1.615_331_6, 0.016_756_3],
    [0.011_721_9, -0.008_284_4, 0.988_394_9],
];
/// Rec.2020 primaries (D65) to XYZ.
const REC2020_TO_XYZ: Mat3 = [
    [0.636_958_0, 0.144_616_9, 0.168_881_0],
    [0.262_700_2, 0.677_998_1, 0.059_301_7],
    [0.0, 0.028_072_7, 1.060_985_1],
];
const XYZ_TO_REC2020: Mat3 = [
    [1.716_651_2, -0.355_670_8, -0.253_366_3],
    [-0.666_684_4, 1.616_481_2, 0.015_768_5],
    [0.017_639_9, -0.042_770_6, 0.942_103_1],
];

/// Buffer-protocol view: 3 contiguous `f32` components, writable unless
/// frozen (upstream `Color_getbuffer`/`Color_releasebuffer`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferInfo {
    pub item_count: usize,
    pub item_size: usize,
    pub readonly: bool,
}

impl Color {
    pub fn buffer_info(&self) -> BufferInfo {
        BufferInfo { item_count: 3, item_size: 4, readonly: self.frozen }
    }
}

// -- Python API descriptor tables ---------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GetSetDef {
    pub name: &'static str,
    pub writable: bool,
}

/// `Color_getseters`, in declaration order.
pub const GETSETTERS: &[GetSetDef] = &[
    GetSetDef { name: "r", writable: true },
    GetSetDef { name: "g", writable: true },
    GetSetDef { name: "b", writable: true },
    GetSetDef { name: "h", writable: true },
    GetSetDef { name: "s", writable: true },
    GetSetDef { name: "v", writable: true },
    GetSetDef { name: "hsv", writable: true },
    GetSetDef { name: "is_wrapped", writable: false },
    GetSetDef { name: "is_frozen", writable: false },
    GetSetDef { name: "is_valid", writable: false },
    GetSetDef { name: "owner", writable: false },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub flags: &'static str,
}

/// `Color_methods`, in declaration order (color-space methods exist only
/// in non-standalone builds upstream).
pub const METHODS: &[MethodDef] = &[
    MethodDef { name: "copy", flags: "METH_NOARGS" },
    MethodDef { name: "__copy__", flags: "METH_NOARGS" },
    MethodDef { name: "__deepcopy__", flags: "METH_VARARGS" },
    MethodDef { name: "freeze", flags: "METH_NOARGS" },
    MethodDef { name: "from_scene_linear_to_srgb", flags: "METH_NOARGS" },
    MethodDef { name: "from_srgb_to_scene_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_scene_linear_to_xyz_d65", flags: "METH_NOARGS" },
    MethodDef { name: "from_xyz_d65_to_scene_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_scene_linear_to_aces", flags: "METH_NOARGS" },
    MethodDef { name: "from_aces_to_scene_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_scene_linear_to_acescg", flags: "METH_NOARGS" },
    MethodDef { name: "from_acescg_to_scene_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_scene_linear_to_rec709_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_rec709_linear_to_scene_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_scene_linear_to_rec2020_linear", flags: "METH_NOARGS" },
    MethodDef { name: "from_rec2020_linear_to_scene_linear", flags: "METH_NOARGS" },
];

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
    }

    #[test]
    fn hsv_round_trip() {
        for rgb in [[1.0, 0.0, 0.0], [0.2, 0.5, 0.9], [0.5, 0.5, 0.5], [0.0, 0.0, 0.0]] {
            assert!(close(hsv_to_rgb(rgb_to_hsv(rgb)), rgb), "{rgb:?}");
        }
        assert_eq!(rgb_to_hsv([1.0, 0.0, 0.0]), [0.0, 1.0, 1.0]);
    }

    #[test]
    fn srgb_round_trip() {
        let color = Color::new([0.18, 0.5, 0.9]);
        let back = color.from_scene_linear_to_srgb().from_srgb_to_scene_linear();
        assert!(close(back.col, color.col));
        assert!((linear_to_srgb_channel(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn xyz_and_acescg_round_trip() {
        let color = Color::new([0.3, 0.4, 0.2]);
        assert!(close(color.from_scene_linear_to_xyz_d65().from_xyz_d65_to_scene_linear().col, color.col));
        assert!(close(
            color.from_scene_linear_to_acescg().from_acescg_to_scene_linear().col,
            color.col
        ));
        assert!(close(
            color.from_scene_linear_to_rec2020_linear().from_rec2020_linear_to_scene_linear().col,
            color.col
        ));
    }

    #[test]
    fn arithmetic_and_freeze() {
        let mut color = Color::new([1.0, 2.0, 3.0]) + Color::new([0.5, 0.5, 0.5]);
        assert_eq!(color.col, [1.5, 2.5, 3.5]);
        assert_eq!((color * 2.0).col, [3.0, 5.0, 7.0]);
        assert_eq!(color.hash(), None);
        color.freeze();
        assert!(color.hash().is_some());
        assert_eq!(color.set_r(0.0), Err(FrozenError));
        assert_eq!(color.copy().col, color.col);
        assert!(!color.copy().frozen);
    }

    #[test]
    fn sequence_access() {
        let color = Color::new([1.0, 2.0, 3.0]);
        assert_eq!(color.item(-1), Some(3.0));
        assert_eq!(color.item(3), None);
        assert_eq!(color.slice(1, 3), vec![2.0, 3.0]);
    }
}
