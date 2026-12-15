//! Compile-time constant values for BSL: bool/uint/int/float scalars and
//! vectors of length 1..4 (plus arrays of them), stored as raw 32-bit
//! components. Smaller types (char, ushort, ...) are deliberately not
//! supported: they might not exist in the target language, which would make
//! a constexpr result depend on whether it was folded.

use std::ops::{Add, BitAnd, BitOr, BitXor, Div, Mul, Neg, Not, Rem, Shl, Shr, Sub};

pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/bsl/constexpr.hh";
pub const ORIGINAL_LINES: u32 = 592;
pub const STATUS: &str = "written";

/// Component kind, encoded in the high nibble of the type tag. The numeric
/// order is also the promotion order (bool < uint < int < float).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CompType {
    #[default]
    Bool = 0x00,
    Uint = 0x10,
    Int = 0x20,
    Float = 0x30,
}

impl CompType {
    pub fn from_bits(bits: u8) -> CompType {
        match bits & 0xF0 {
            0x10 => Self::Uint,
            0x20 => Self::Int,
            0x30 => Self::Float,
            _ => Self::Bool,
        }
    }
}

/// Value type tag: component kind in the high nibble, length in the low.
/// Note the upstream quirk: vector tags repeat the kind nibble in the low
/// bits' high position (e.g. `Uint2 = 0x10 | 0x12`), so `comp_len` of a
/// uint/int/float vector reads back as 0x12/0x22/0x32 masked by 0x0F = 2.
/// The discriminants below reproduce the upstream values exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ValueType {
    #[default]
    Invalid = 0,
    Bool1 = 0x01,
    Bool2 = 0x02,
    Bool3 = 0x03,
    Bool4 = 0x04,
    Uint1 = 0x10 | 0x11,
    Uint2 = 0x10 | 0x12,
    Uint3 = 0x10 | 0x13,
    Uint4 = 0x10 | 0x14,
    Int1 = 0x20 | 0x21,
    Int2 = 0x20 | 0x22,
    Int3 = 0x20 | 0x23,
    Int4 = 0x20 | 0x24,
    Float1 = 0x30 | 0x31,
    Float2 = 0x30 | 0x32,
    Float3 = 0x30 | 0x33,
    Float4 = 0x30 | 0x34,
}

impl ValueType {
    pub fn bits(self) -> u8 {
        self as u8
    }
    pub fn comp_len(self) -> usize {
        (self.bits() & 0x0F) as usize
    }
    pub fn comp_type(self) -> CompType {
        CompType::from_bits(self.bits())
    }
    pub fn of(comp: CompType, len: usize) -> ValueType {
        // Rebuild the upstream tag: kind nibble plus (kind|len) low byte for
        // non-bool kinds, plain length for bool.
        let tag = match comp {
            CompType::Bool => len as u8,
            c => (c as u8) | ((c as u8) + len as u8),
        };
        Self::from_bits(tag)
    }
    pub fn from_bits(bits: u8) -> ValueType {
        use ValueType::*;
        match bits {
            0x01 => Bool1,
            0x02 => Bool2,
            0x03 => Bool3,
            0x04 => Bool4,
            0x11 => Uint1,
            0x12 => Uint2,
            0x13 => Uint3,
            0x14 => Uint4,
            0x21 => Int1,
            0x22 => Int2,
            0x23 => Int3,
            0x24 => Int4,
            0x31 => Float1,
            0x32 => Float2,
            0x33 => Float3,
            0x34 => Float4,
            _ => Invalid,
        }
    }
}

/// A folded constant: type tag plus raw component words. More words than
/// `comp_len` means an array value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstexprValue {
    pub type_: ValueType,
    pub values: Vec<u32>,
}

impl Default for ConstexprValue {
    fn default() -> Self {
        Self { type_: ValueType::Invalid, values: vec![0] }
    }
}

impl ConstexprValue {
    pub fn from_i32(s: i32) -> Self {
        Self { type_: ValueType::Int1, values: vec![s as u32] }
    }
    pub fn from_u32(s: u32) -> Self {
        Self { type_: ValueType::Uint1, values: vec![s] }
    }
    pub fn from_bool(s: bool) -> Self {
        Self { type_: ValueType::Bool1, values: vec![s as u32] }
    }
    pub fn from_f32(s: f32) -> Self {
        Self { type_: ValueType::Float1, values: vec![s.to_bits()] }
    }

    /// Convert/broadcast constructor: `float3(1.0)`, `int2(float2)`, ...
    pub fn convert(t: ValueType, x: &ConstexprValue) -> Self {
        let mut values = Vec::new();
        x.convert_or_broadcast(t, &mut values);
        Self { type_: t, values }
    }
    /// Component-wise constructors from scalar arguments.
    pub fn from_components(t: ValueType, parts: &[&ConstexprValue]) -> Self {
        let comp = t.comp_type();
        Self {
            type_: t,
            values: parts.iter().map(|p| p.convert_scalar(comp)).collect(),
        }
    }

    pub fn is_array(&self) -> bool {
        self.values.len() > self.comp_len()
    }
    pub fn is_scalar(&self) -> bool {
        self.comp_len() == 1
    }
    pub fn comp_len(&self) -> usize {
        self.type_.comp_len()
    }
    pub fn comp_type(&self) -> CompType {
        self.type_.comp_type()
    }

    /// Reinterpret one raw component word as another component kind.
    pub fn cast_value(from: CompType, to: CompType, value: u32) -> u32 {
        if from == to {
            return value;
        }
        if to == CompType::Bool {
            return if from == CompType::Float {
                (f32::from_bits(value) != 0.0) as u32
            } else {
                (value != 0) as u32
            };
        }
        if to == CompType::Float {
            let f = if from == CompType::Int {
                value as i32 as f32
            } else {
                value as f32
            };
            return f.to_bits();
        }
        if from == CompType::Float {
            let f = f32::from_bits(value);
            return if to == CompType::Uint {
                f as i64 as u32
            } else {
                f as i32 as u32
            };
        }
        value
    }

    pub fn convert_or_broadcast(&self, dst: ValueType, r: &mut Vec<u32>) {
        let dst_len = dst.comp_len();
        let dst_comp = dst.comp_type();
        r.clear();
        r.resize(dst_len, 0);
        if self.is_array() {
            return; // Invalid cast.
        }
        if self.is_scalar() {
            let v = Self::cast_value(self.comp_type(), dst_comp, self.values[0]);
            r.iter_mut().for_each(|slot| *slot = v);
            return;
        }
        if self.comp_len() == dst_len {
            for i in 0..dst_len {
                r[i] = Self::cast_value(self.comp_type(), dst_comp, self.values[i]);
            }
        }
        // Otherwise: invalid cast, zeroes remain.
    }

    /// Raw word of this scalar converted to `dst_comp`; 0 on invalid cast.
    pub fn convert_scalar(&self, dst_comp: CompType) -> u32 {
        if self.is_array() || !self.is_scalar() {
            return 0;
        }
        Self::cast_value(self.comp_type(), dst_comp, self.values[0])
    }

    /// Raw component word, clamped to the last component (broadcast read).
    pub fn comp_raw(&self, i: usize) -> u32 {
        self.values[i.min(self.values.len() - 1)]
    }
    pub fn comp_raw_mut(&mut self, i: usize) -> &mut u32 {
        let idx = i.min(self.values.len() - 1);
        &mut self.values[idx]
    }
    pub fn comp_as_i32(&self, i: usize) -> i32 {
        self.comp_raw(i) as i32
    }
    pub fn comp_as_u32(&self, i: usize) -> u32 {
        self.comp_raw(i)
    }
    pub fn comp_as_f32(&self, i: usize) -> f32 {
        f32::from_bits(self.comp_raw(i))
    }
    pub fn comp_as_bool(&self, i: usize) -> bool {
        self.comp_raw(i) != 0
    }

    /// Component converted (not reinterpreted) to an integer.
    pub fn comp_cast_i64(&self, i: usize) -> i64 {
        match self.comp_type() {
            CompType::Bool => self.comp_as_bool(i) as i64,
            CompType::Uint => self.comp_as_u32(i) as i64,
            CompType::Int => self.comp_as_i32(i) as i64,
            CompType::Float => self.comp_as_f32(i) as i64,
        }
    }
    pub fn comp_cast_f64(&self, i: usize) -> f64 {
        match self.comp_type() {
            CompType::Bool => self.comp_as_bool(i) as u8 as f64,
            CompType::Uint => self.comp_as_u32(i) as f64,
            CompType::Int => self.comp_as_i32(i) as f64,
            CompType::Float => self.comp_as_f32(i) as f64,
        }
    }

    fn set_raw(&mut self, i: usize, v: u32) {
        *self.comp_raw_mut(i) = v;
    }

    /// Core binary operation: promote component kind (max), broadcast
    /// scalars, apply `f` per component on typed operand pairs. The closure
    /// receives operands already converted to the promoted kind's domain:
    /// it is handed (lhs, rhs) as f64 for float, i64 otherwise, and returns
    /// the raw result word via the helper constructors below. For exact
    /// integer/bitwise semantics the typed entry points are preferred.
    fn binary_op(
        lhs: &ConstexprValue,
        rhs: &ConstexprValue,
        is_bool_result: bool,
        use_left_type: bool,
        f: &dyn Fn(Scalar, Scalar) -> Scalar,
    ) -> ConstexprValue {
        let dst_len = lhs.comp_len().max(rhs.comp_len());
        let promoted = lhs.comp_type().max(rhs.comp_type());
        let dst_comp = if is_bool_result {
            CompType::Bool
        } else if use_left_type {
            lhs.comp_type()
        } else {
            promoted
        };
        let mut r = ConstexprValue {
            type_: ValueType::of(dst_comp, dst_len),
            values: vec![0; dst_len],
        };
        if lhs.is_array() && rhs.is_array() {
            return r; // Error case upstream: zeroed result.
        }
        if lhs.comp_len() == rhs.comp_len() || lhs.is_scalar() || rhs.is_scalar() {
            for i in 0..dst_len {
                let l = Scalar::read(lhs, i);
                let rr = Scalar::read(rhs, i);
                let out = f(l, rr);
                r.set_raw(i, out.to_raw(dst_comp));
            }
        }
        r
    }

    pub fn unary_plus(&self) -> Self {
        self.clone()
    }
    pub fn pre_increment(&mut self) -> &mut Self {
        for v in &mut self.values {
            *v = v.wrapping_add(1);
        }
        self
    }
    pub fn pre_decrement(&mut self) -> &mut Self {
        for v in &mut self.values {
            *v = v.wrapping_sub(1);
        }
        self
    }
    pub fn post_increment(&mut self) -> Self {
        let tmp = self.clone();
        self.pre_increment();
        tmp
    }
    pub fn post_decrement(&mut self) -> Self {
        let tmp = self.clone();
        self.pre_decrement();
        tmp
    }

    // Compound assignments, mirroring the upstream macro-generated set.
    pub fn add_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() + rhs.clone();
        self
    }
    pub fn sub_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() - rhs.clone();
        self
    }
    pub fn mul_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() * rhs.clone();
        self
    }
    pub fn div_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() / rhs.clone();
        self
    }
    pub fn rem_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() % rhs.clone();
        self
    }
    pub fn bitand_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() & rhs.clone();
        self
    }
    pub fn bitor_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() | rhs.clone();
        self
    }
    pub fn bitxor_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() ^ rhs.clone();
        self
    }
    pub fn shl_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() << rhs.clone();
        self
    }
    pub fn shr_assign(&mut self, rhs: &Self) -> &mut Self {
        *self = self.clone() >> rhs.clone();
        self
    }

    pub fn logical_and(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| {
            Scalar::Bool(l.truthy() && r.truthy())
        })
    }
    pub fn logical_or(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| {
            Scalar::Bool(l.truthy() || r.truthy())
        })
    }
    pub fn equal(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| Scalar::Bool(l.as_f64() == r.as_f64()))
    }
    pub fn not_equal(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| Scalar::Bool(l.as_f64() != r.as_f64()))
    }
    pub fn less(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| Scalar::Bool(l.as_f64() < r.as_f64()))
    }
    pub fn less_equal(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| Scalar::Bool(l.as_f64() <= r.as_f64()))
    }
    pub fn greater(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| Scalar::Bool(l.as_f64() > r.as_f64()))
    }
    pub fn greater_equal(&self, rhs: &Self) -> Self {
        Self::binary_op(self, rhs, true, false, &|l, r| Scalar::Bool(l.as_f64() >= r.as_f64()))
    }
}

/// One typed component during an operation.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Scalar {
    Bool(bool),
    Uint(u32),
    Int(i32),
    Float(f32),
}

impl Scalar {
    fn read(v: &ConstexprValue, i: usize) -> Scalar {
        match v.comp_type() {
            CompType::Bool => Scalar::Bool(v.comp_as_bool(i)),
            CompType::Uint => Scalar::Uint(v.comp_as_u32(i)),
            CompType::Int => Scalar::Int(v.comp_as_i32(i)),
            CompType::Float => Scalar::Float(v.comp_as_f32(i)),
        }
    }
    fn truthy(self) -> bool {
        match self {
            Scalar::Bool(b) => b,
            Scalar::Uint(u) => u != 0,
            Scalar::Int(i) => i != 0,
            Scalar::Float(f) => f != 0.0,
        }
    }
    /// Numeric value as f64 for arithmetic in the promoted domain. Exact for
    /// all i32/u32/f32 inputs up to 2^53, which covers every component.
    fn as_f64(self) -> f64 {
        match self {
            Scalar::Bool(b) => b as u8 as f64,
            Scalar::Uint(u) => u as f64,
            Scalar::Int(i) => i as f64,
            Scalar::Float(f) => f as f64,
        }
    }
    fn as_i64(self) -> i64 {
        match self {
            Scalar::Bool(b) => b as i64,
            Scalar::Uint(u) => u as i64,
            Scalar::Int(i) => i as i64,
            Scalar::Float(f) => f as i64,
        }
    }
    fn to_raw(self, dst: CompType) -> u32 {
        // Convert through the value domain, then reinterpret.
        let v = match self {
            Scalar::Bool(b) => ConstexprValue::from_bool(b),
            Scalar::Uint(u) => ConstexprValue::from_u32(u),
            Scalar::Int(i) => ConstexprValue::from_i32(i),
            Scalar::Float(f) => ConstexprValue::from_f32(f),
        };
        v.convert_scalar(dst)
    }
}

/// Integral-only operation gate (upstream `apply_integral`): float operands
/// are invalid and yield zero; undefined cases are filtered by callers.
fn apply_integral(l: Scalar, r: Scalar, f: &dyn Fn(i64, i64) -> i64) -> Scalar {
    match (l, r) {
        (Scalar::Float(_), _) | (_, Scalar::Float(_)) => Scalar::Int(0),
        _ => {
            // Preserve uint arithmetic when either side is uint (upstream
            // keeps unsigned int unsigned, casts the rest to int).
            if matches!(l, Scalar::Uint(_)) || matches!(r, Scalar::Uint(_)) {
                Scalar::Uint(f(l.as_i64(), r.as_i64()) as u32)
            } else {
                Scalar::Int(f(l.as_i64(), r.as_i64()) as i32)
            }
        }
    }
}

macro_rules! arith_op {
    ($trait:ident, $method:ident, $op:tt) => {
        impl $trait for ConstexprValue {
            type Output = ConstexprValue;
            fn $method(self, rhs: Self) -> Self::Output {
                Self::binary_op(&self, &rhs, false, false, &|l, r| {
                    if matches!(l, Scalar::Float(_)) || matches!(r, Scalar::Float(_)) {
                        Scalar::Float((l.as_f64() $op r.as_f64()) as f32)
                    } else if matches!(l, Scalar::Uint(_)) || matches!(r, Scalar::Uint(_)) {
                        Scalar::Uint((l.as_i64() $op r.as_i64()) as u32)
                    } else {
                        Scalar::Int((l.as_i64() $op r.as_i64()) as i32)
                    }
                })
            }
        }
    };
}
arith_op!(Add, add, +);
arith_op!(Sub, sub, -);
arith_op!(Mul, mul, *);
arith_op!(Div, div, /);

macro_rules! integral_op {
    ($trait:ident, $method:ident, $op:tt, $left:expr) => {
        impl $trait for ConstexprValue {
            type Output = ConstexprValue;
            fn $method(self, rhs: Self) -> Self::Output {
                Self::binary_op(&self, &rhs, false, $left, &|l, r| {
                    apply_integral(l, r, &|a, b| a $op b)
                })
            }
        }
    };
}
integral_op!(Rem, rem, %, false);
integral_op!(BitAnd, bitand, &, false);
integral_op!(BitOr, bitor, |, false);
integral_op!(BitXor, bitxor, ^, false);
integral_op!(Shl, shl, <<, true);
integral_op!(Shr, shr, >>, true);

impl Neg for ConstexprValue {
    type Output = ConstexprValue;
    fn neg(self) -> Self::Output {
        Self::binary_op(&self, &self, false, false, &|l, _| match l {
            Scalar::Float(f) => Scalar::Float(-f),
            Scalar::Uint(u) => Scalar::Uint(u.wrapping_neg()),
            Scalar::Int(i) => Scalar::Int(i.wrapping_neg()),
            Scalar::Bool(b) => Scalar::Int(-(b as i32)),
        })
    }
}

impl Not for ConstexprValue {
    type Output = ConstexprValue;
    fn not(self) -> Self::Output {
        // Upstream `operator!` yields int(!l); `operator~` is separate below.
        Self::binary_op(&self, &self, false, false, &|l, _| {
            Scalar::Int((!l.truthy()) as i32)
        })
    }
}

impl ConstexprValue {
    /// Bitwise complement (upstream `operator~`): `~int(l)` per component.
    pub fn bit_not(&self) -> Self {
        Self::binary_op(self, self, false, false, &|l, _| {
            Scalar::Int(!(l.as_i64() as i32))
        })
    }
}

pub fn contains_zero(v: &ConstexprValue) -> bool {
    v.values.iter().any(|&val| val == 0)
}

pub fn any_less_than(lhs: &ConstexprValue, rhs: i64) -> bool {
    (0..lhs.values.len()).any(|i| lhs.comp_cast_i64(i) < rhs)
}

/// Signed `INT32_MIN / -1`, which overflows and traps on x86.
pub fn contains_division_overflow(lhs: &ConstexprValue, rhs: &ConstexprValue) -> bool {
    if lhs.comp_type() != CompType::Int || rhs.comp_type() != CompType::Int {
        return false;
    }
    let len = lhs.comp_len().max(rhs.comp_len());
    (0..len).any(|i| lhs.comp_as_i32(i) == i32::MIN && rhs.comp_as_i32(i) == -1)
}

pub fn any_greater_than_equal(lhs: &ConstexprValue, rhs: i64) -> bool {
    (0..lhs.values.len()).any(|i| lhs.comp_cast_i64(i) >= rhs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_tag_encoding() {
        assert_eq!(CompType::Bool as u8, 0x00);
        assert_eq!(CompType::Uint as u8, 0x10);
        assert_eq!(CompType::Int as u8, 0x20);
        assert_eq!(CompType::Float as u8, 0x30);
        assert_eq!(ValueType::Invalid.bits(), 0);
        assert_eq!(ValueType::Bool4.bits(), 0x04);
        assert_eq!(ValueType::Uint2.bits(), 0x12);
        assert_eq!(ValueType::Int3.bits(), 0x23);
        assert_eq!(ValueType::Float4.bits(), 0x34);
        assert_eq!(ValueType::Float4.comp_len(), 4);
        assert_eq!(ValueType::Float4.comp_type(), CompType::Float);
        assert_eq!(ValueType::of(CompType::Int, 2), ValueType::Int2);
        assert_eq!(ValueType::of(CompType::Bool, 3), ValueType::Bool3);
    }

    #[test]
    fn cast_value_rules() {
        assert_eq!(ConstexprValue::cast_value(CompType::Int, CompType::Int, 7), 7);
        assert_eq!(
            ConstexprValue::cast_value(CompType::Float, CompType::Bool, 0.0f32.to_bits()),
            0
        );
        assert_eq!(
            ConstexprValue::cast_value(CompType::Float, CompType::Bool, 0.5f32.to_bits()),
            1
        );
        assert_eq!(
            ConstexprValue::cast_value(CompType::Int, CompType::Float, (-2i32) as u32),
            (-2.0f32).to_bits()
        );
        assert_eq!(
            ConstexprValue::cast_value(CompType::Float, CompType::Int, (-2.9f32).to_bits()),
            (-2i32) as u32
        );
    }

    #[test]
    fn broadcast_and_convert() {
        let v = ConstexprValue::convert(ValueType::Float3, &ConstexprValue::from_f32(1.5));
        assert_eq!(v.values, vec![1.5f32.to_bits(); 3]);
        let pair = ConstexprValue::from_components(
            ValueType::Int2,
            &[&ConstexprValue::from_i32(3), &ConstexprValue::from_f32(4.9)],
        );
        assert_eq!(pair.values, vec![3, 4]);
        assert!(ConstexprValue::from_i32(1).is_scalar());
    }

    #[test]
    fn arithmetic_promotion_and_broadcast() {
        let a = ConstexprValue::convert(ValueType::Int2, &ConstexprValue::from_i32(10));
        let sum = a + ConstexprValue::from_i32(5);
        assert_eq!(sum.type_, ValueType::Int2);
        assert_eq!(sum.values, vec![15, 15]);
        let mixed = ConstexprValue::from_i32(1) + ConstexprValue::from_f32(0.5);
        assert_eq!(mixed.type_, ValueType::Float1);
        assert_eq!(mixed.comp_as_f32(0), 1.5);
        let cmp = ConstexprValue::from_i32(2).less(&ConstexprValue::from_i32(3));
        assert_eq!(cmp.type_, ValueType::Bool1);
        assert_eq!(cmp.values, vec![1]);
    }

    #[test]
    fn integral_ops_and_shifts_keep_left_type() {
        let sh = ConstexprValue::from_i32(1) << ConstexprValue::from_u32(4);
        assert_eq!(sh.type_, ValueType::Int1);
        assert_eq!(sh.values, vec![16]);
        let rem = ConstexprValue::from_i32(7) % ConstexprValue::from_i32(3);
        assert_eq!(rem.values, vec![1]);
        assert_eq!((-ConstexprValue::from_i32(5)).values, vec![(-5i32) as u32]);
        assert_eq!((!ConstexprValue::from_bool(false)).values, vec![1]);
        assert_eq!(ConstexprValue::from_i32(0).bit_not().values, vec![u32::MAX]);
    }

    #[test]
    fn predicates() {
        assert!(contains_zero(&ConstexprValue::from_i32(0)));
        assert!(!contains_zero(&ConstexprValue::from_i32(1)));
        assert!(any_less_than(&ConstexprValue::from_i32(-1), 0));
        assert!(any_greater_than_equal(&ConstexprValue::from_u32(9), 9));
        assert!(contains_division_overflow(
            &ConstexprValue::from_i32(i32::MIN),
            &ConstexprValue::from_i32(-1)
        ));
        assert!(!contains_division_overflow(
            &ConstexprValue::from_u32(1),
            &ConstexprValue::from_i32(-1)
        ));
    }
}
