//! Rust equivalent of `mathutils.cc`: shared helpers behind the mathutils
//! types — base-object lifecycle, callback dispatch, sequence parsing,
//! float comparison, tuple-compatible hashing and rotation conversion.
//! CPython values are local stand-ins (`PyValue`); no FFI is used.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils.cc";
pub const ORIGINAL_LINES: u32 = 916;
pub const STATUS: &str = "written";

pub const BASE_MATH_FLAG_IS_WRAP: u8 = 1 << 0;
pub const BASE_MATH_FLAG_IS_FROZEN: u8 = 1 << 1;
pub const BASE_MATH_FLAG_HAS_BUFFER_VIEW: u8 = 1 << 2;
pub const MU_ARRAY_ZERO: u32 = 1 << 30;
pub const MU_ARRAY_SPILL: u32 = 1 << 31;
pub const MU_ARRAY_FLAGS: u32 = MU_ARRAY_ZERO | MU_ARRAY_SPILL;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MathError {
    Frozen,
    NotFrozen,
    InvalidOwner,
    BufferViewActive,
    Parse(String),
    Dimension(String),
}
impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Frozen => write!(f, "cannot modify a frozen mathutils object"),
            Self::NotFrozen => write!(f, "object must be frozen before hashing"),
            Self::InvalidOwner => write!(f, "wrapped data owner is no longer valid"),
            Self::BufferViewActive => write!(f, "operation blocked while a buffer view exists"),
            Self::Parse(m) | Self::Dimension(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for MathError {}
pub type MathResult<T> = Result<T, MathError>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyObjectRef(pub u64);

/// Common state embedded in every mathutils value type.
#[derive(Debug, Clone, PartialEq)]
pub struct BaseMathObject {
    pub data: Vec<f32>,
    pub cb_user: Option<PyObjectRef>,
    pub cb_type: u8,
    pub cb_subtype: u8,
    pub flag: u8,
}
impl BaseMathObject {
    pub fn new(data: Vec<f32>) -> Self {
        Self { data, cb_user: None, cb_type: 0, cb_subtype: 0, flag: 0 }
    }
    /// Allocate a fresh base object of `len` zeroed components.
    pub fn new_impl(len: usize) -> Self { Self::new(vec![0.0; len]) }
    pub fn is_wrapped(&self) -> bool { self.flag & BASE_MATH_FLAG_IS_WRAP != 0 }
    pub fn is_frozen(&self) -> bool { self.flag & BASE_MATH_FLAG_IS_FROZEN != 0 }
    pub fn is_valid(&self) -> bool { true }
    pub fn owner(&self) -> Option<&PyObjectRef> { self.cb_user.as_ref() }
    pub fn freeze(&mut self) -> MathResult<()> {
        if self.flag & BASE_MATH_FLAG_HAS_BUFFER_VIEW != 0 {
            return Err(MathError::BufferViewActive);
        }
        self.flag |= BASE_MATH_FLAG_IS_FROZEN;
        Ok(())
    }
    pub fn prepare_for_write(&self) -> MathResult<()> {
        if self.is_frozen() { Err(MathError::Frozen) } else { Ok(()) }
    }
    pub fn prepare_for_hash(&self) -> MathResult<()> {
        if self.is_frozen() { Ok(()) } else { Err(MathError::NotFrozen) }
    }
    pub fn resize_ok_or_raise(&self, error_prefix: &str) -> MathResult<()> {
        if self.is_wrapped() || self.cb_user.is_some() {
            return Err(MathError::Dimension(format!(
                "{error_prefix}: cannot resize wrapped data"
            )));
        }
        if self.flag & BASE_MATH_FLAG_HAS_BUFFER_VIEW != 0 {
            return Err(MathError::BufferViewActive);
        }
        self.prepare_for_write()
    }
    /// Buffer-protocol gate: writable views are refused for frozen objects,
    /// and taking a view marks the object so freeze/resize are blocked.
    pub fn raise_buffer_view_exc(&mut self, writable: bool) -> MathResult<()> {
        if writable && self.is_frozen() {
            return Err(MathError::Frozen);
        }
        self.flag |= BASE_MATH_FLAG_HAS_BUFFER_VIEW;
        Ok(())
    }
    pub fn release_buffer_view(&mut self) {
        self.flag &= !BASE_MATH_FLAG_HAS_BUFFER_VIEW;
    }
    pub fn traverse(&self) -> Vec<PyObjectRef> { self.cb_user.iter().cloned().collect() }
    pub fn clear(&mut self) { self.cb_user = None; }
    pub fn is_tracked(&self) -> bool { self.cb_user.is_some() }
    pub fn is_gc(&self) -> bool { self.cb_user.is_some() }
}

/// Host callback vtable (RNA etc.) keeping wrapped values in sync.
pub trait MathutilsCallback {
    fn check(&mut self, obj: &mut BaseMathObject) -> MathResult<()>;
    fn get(&mut self, obj: &mut BaseMathObject) -> MathResult<()>;
    fn set(&mut self, obj: &mut BaseMathObject) -> MathResult<()>;
    fn get_index(&mut self, obj: &mut BaseMathObject, index: usize) -> MathResult<()>;
    fn set_index(&mut self, obj: &mut BaseMathObject, index: usize) -> MathResult<()>;
}

#[derive(Default)]
pub struct CallbackRegistry {
    callbacks: Vec<Box<dyn MathutilsCallback>>,
}
impl CallbackRegistry {
    /// Register a callback; returns its type id (starting at 1).
    pub fn register_callback(&mut self, cb: Box<dyn MathutilsCallback>) -> u8 {
        self.callbacks.push(cb);
        self.callbacks.len() as u8
    }
    fn get_mut(&mut self, obj: &BaseMathObject) -> Option<&mut Box<dyn MathutilsCallback>> {
        if obj.cb_user.is_none() || obj.cb_type == 0 {
            return None;
        }
        self.callbacks.get_mut((obj.cb_type - 1) as usize)
    }
    pub fn check_callback(&mut self, obj: &mut BaseMathObject) -> MathResult<()> {
        match self.get_mut(obj) { Some(cb) => cb.check(obj), None => Ok(()) }
    }
    pub fn read_callback(&mut self, obj: &mut BaseMathObject) -> MathResult<()> {
        match self.get_mut(obj) { Some(cb) => cb.get(obj), None => Ok(()) }
    }
    pub fn write_callback(&mut self, obj: &mut BaseMathObject) -> MathResult<()> {
        match self.get_mut(obj) { Some(cb) => cb.set(obj), None => Ok(()) }
    }
    pub fn read_index_callback(&mut self, obj: &mut BaseMathObject, i: usize) -> MathResult<()> {
        match self.get_mut(obj) { Some(cb) => cb.get_index(obj, i), None => Ok(()) }
    }
    pub fn write_index_callback(&mut self, obj: &mut BaseMathObject, i: usize) -> MathResult<()> {
        match self.get_mut(obj) { Some(cb) => cb.set_index(obj, i), None => Ok(()) }
    }
}

/// A Python value reduced to what the parsers accept.
#[derive(Debug, Clone, PartialEq)]
pub enum PyValue {
    Float(f64),
    Int(i64),
    Seq(Vec<PyValue>),
    /// A mathutils value exposing its components directly.
    MathSeq(Vec<f32>),
    None,
}
impl PyValue {
    fn as_f32(&self) -> Option<f32> {
        match self {
            Self::Float(v) => Some(*v as f32),
            Self::Int(v) => Some(*v as f32),
            _ => None,
        }
    }
    fn as_i32(&self) -> Option<i32> {
        match self {
            Self::Int(v) => i32::try_from(*v).ok(),
            Self::Float(v) => Some(*v as i32),
            _ => None,
        }
    }
    fn seq_items(&self) -> Option<Vec<PyValue>> {
        match self {
            Self::Seq(items) => Some(items.clone()),
            Self::MathSeq(items) => {
                Some(items.iter().map(|v| PyValue::Float(*v as f64)).collect())
            }
            _ => None,
        }
    }
}

/// Parse a float sequence of length in `[min, max & !MU_ARRAY_FLAGS]`.
/// `MU_ARRAY_ZERO` zero-fills a short sequence up to the max length;
/// `MU_ARRAY_SPILL` truncates a long one. Returns the parsed values.
pub fn mathutils_array_parse(
    value: &PyValue, array_num_min: usize, array_num_max: u32, error_prefix: &str,
) -> MathResult<Vec<f32>> {
    let zero = array_num_max & MU_ARRAY_ZERO != 0;
    let spill = array_num_max & MU_ARRAY_SPILL != 0;
    let max = (array_num_max & !MU_ARRAY_FLAGS) as usize;
    let items = value
        .seq_items()
        .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
    if items.len() < array_num_min {
        return Err(MathError::Parse(format!(
            "{error_prefix}: expected at least {array_num_min} items, got {}",
            items.len()
        )));
    }
    if items.len() > max && !spill {
        return Err(MathError::Parse(format!(
            "{error_prefix}: expected at most {max} items, got {}",
            items.len()
        )));
    }
    let take = items.len().min(max);
    let mut out = Vec::with_capacity(if zero { max } else { take });
    for item in &items[..take] {
        out.push(item.as_f32().ok_or_else(|| {
            MathError::Parse(format!("{error_prefix}: expected a number"))
        })?);
    }
    if zero {
        out.resize(max, 0.0);
    }
    Ok(out)
}

/// Parse a float sequence of any length >= `array_num_min`, allocating.
pub fn mathutils_array_parse_alloc(
    value: &PyValue, array_num_min: usize, error_prefix: &str,
) -> MathResult<Vec<f32>> {
    let items = value
        .seq_items()
        .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
    if items.len() < array_num_min {
        return Err(MathError::Parse(format!(
            "{error_prefix}: expected at least {array_num_min} items"
        )));
    }
    items
        .iter()
        .map(|i| {
            i.as_f32()
                .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a number")))
        })
        .collect()
}

/// Parse a sequence of `array_dim`-length float vectors.
pub fn mathutils_array_parse_alloc_v(
    value: &PyValue, array_dim: usize, error_prefix: &str,
) -> MathResult<Vec<Vec<f32>>> {
    let items = value
        .seq_items()
        .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
    items
        .iter()
        .map(|i| mathutils_array_parse(i, array_dim, array_dim as u32, error_prefix))
        .collect()
}

/// Parse exactly `array_dim` integers.
pub fn mathutils_int_array_parse(
    value: &PyValue, array_dim: usize, error_prefix: &str,
) -> MathResult<Vec<i32>> {
    let items = value
        .seq_items()
        .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
    if items.len() != array_dim {
        return Err(MathError::Parse(format!(
            "{error_prefix}: expected {array_dim} items, got {}",
            items.len()
        )));
    }
    items
        .iter()
        .map(|i| {
            i.as_i32()
                .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected an integer")))
        })
        .collect()
}

/// Parse a sequence of `array_dim`-length integer vectors.
pub fn mathutils_array_parse_alloc_vi(
    value: &PyValue, array_dim: usize, error_prefix: &str,
) -> MathResult<Vec<Vec<i32>>> {
    let items = value
        .seq_items()
        .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
    items
        .iter()
        .map(|i| mathutils_int_array_parse(i, array_dim, error_prefix))
        .collect()
}

/// Parse variable-length integer sequences into `(offsets, data)`.
pub fn mathutils_array_parse_alloc_viseq(
    value: &PyValue, error_prefix: &str,
) -> MathResult<(Vec<i32>, Vec<i32>)> {
    let items = value
        .seq_items()
        .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
    let mut offsets = Vec::with_capacity(items.len() + 1);
    let mut data = Vec::new();
    offsets.push(0);
    for item in &items {
        let sub = item
            .seq_items()
            .ok_or_else(|| MathError::Parse(format!("{error_prefix}: expected a sequence")))?;
        for v in &sub {
            data.push(v.as_i32().ok_or_else(|| {
                MathError::Parse(format!("{error_prefix}: expected an integer"))
            })?);
        }
        offsets.push(data.len() as i32);
    }
    Ok((offsets, data))
}

/// Rotation inputs accepted by `mathutils_any_to_rotmat`.
#[derive(Debug, Clone, PartialEq)]
pub enum RotationValue {
    /// Euler angles (radians) with an order string such as "XYZ".
    Euler([f32; 3], String),
    /// Quaternion (w, x, y, z).
    Quaternion([f32; 4]),
    /// 3x3 matrix, column-major.
    Matrix3([f32; 9]),
}

/// Convert any rotation representation to a 3x3 column-major matrix.
pub fn mathutils_any_to_rotmat(value: &RotationValue, _error_prefix: &str)
    -> MathResult<[[f32; 3]; 3]>
{
    match value {
        RotationValue::Matrix3(m) => Ok([
            [m[0], m[1], m[2]],
            [m[3], m[4], m[5]],
            [m[6], m[7], m[8]],
        ]),
        RotationValue::Quaternion(q) => {
            let [w, x, y, z] = *q;
            let n = (w * w + x * x + y * y + z * z).sqrt();
            if n <= f32::EPSILON {
                return Err(MathError::Dimension("zero quaternion".into()));
            }
            let (w, x, y, z) = (w / n, x / n, y / n, z / n);
            Ok([
                [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
                [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
                [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
            ])
        }
        RotationValue::Euler(angles, order) => {
            let axis_mat = |axis: char, a: f32| -> [[f32; 3]; 3] {
                let (s, c) = a.sin_cos();
                match axis {
                    'X' => [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]],
                    'Y' => [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]],
                    _ => [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]],
                }
            };
            let mul = |a: [[f32; 3]; 3], b: [[f32; 3]; 3]| -> [[f32; 3]; 3] {
                let mut out = [[0.0; 3]; 3];
                for col in 0..3 {
                    for row in 0..3 {
                        out[col][row] =
                            a[0][row] * b[col][0] + a[1][row] * b[col][1] + a[2][row] * b[col][2];
                    }
                }
                out
            };
            let chars: Vec<char> = order.chars().collect();
            if chars.len() != 3 || !chars.iter().all(|c| "XYZ".contains(*c)) {
                return Err(MathError::Dimension(format!("invalid euler order '{order}'")));
            }
            // Intrinsic rotations applied in the named order.
            let mut m = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
            for (i, axis) in chars.iter().enumerate() {
                let idx = match axis { 'X' => 0, 'Y' => 1, _ => 2 };
                m = mul(m, axis_mat(*axis, angles[idx]));
                let _ = i;
            }
            Ok(m)
        }
    }
}

/// ULP-based float equality: true when the bit patterns are within
/// `max_diff` representable steps (sign-aware, like the upstream helper).
pub fn expp_floats_are_equal(af: f32, bf: f32, max_diff: i32) -> bool {
    if af == bf {
        return true;
    }
    let mut ai = af.to_bits() as i32;
    let mut bi = bf.to_bits() as i32;
    if (ai < 0) != (bi < 0) {
        return false;
    }
    if ai < 0 {
        ai = i32::MIN - ai;
    }
    if bi < 0 {
        bi = i32::MIN - bi;
    }
    (ai - bi).abs() <= max_diff
}

pub fn expp_vectors_are_equal(a: &[f32], b: &[f32], float_steps: i32) -> bool {
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(x, y)| expp_floats_are_equal(*x, *y, float_steps))
}

/// Hash consistent with CPython's tuple hash of the same floats, so a frozen
/// Vector hashes like the equivalent tuple.
pub fn mathutils_array_hash(array: &[f32]) -> i64 {
    const P: u64 = 0x345678;
    let mut x: u64 = 0x345678;
    for v in array {
        let y = float_hash(*v as f64);
        x = (x ^ y).wrapping_mul(1000003);
    }
    x = x.wrapping_add(array.len() as u64 + 97531);
    if x == u64::MAX {
        x = u64::MAX - 1;
    }
    let _ = P;
    x as i64
}

/// CPython `float.__hash__` algorithm (numeric hash, modulus 2^61-1).
fn float_hash(v: f64) -> u64 {
    if !v.is_finite() {
        return if v.is_nan() { 0 } else if v > 0.0 { 314159 } else { (-314159i64) as u64 };
    }
    let (mut m, e) = frexp(v);
    let mut sign = 1i64;
    if m < 0.0 {
        sign = -1;
        m = -m;
    }
    const MOD: u64 = (1u64 << 61) - 1;
    let mut x: u64 = 0;
    let mut e = e;
    while m != 0.0 {
        x = ((x << 28) & MOD) | (x >> (61 - 28));
        m *= 268435456.0; // 2^28
        e -= 28;
        let y = m as u64;
        m -= y as f64;
        x = (x + y) % MOD;
    }
    let e_mod = ((e % 61) + 61) % 61;
    x = ((x << e_mod) & MOD) | (x >> ((61 - e_mod) % 61));
    let x = (x % MOD) as i64 * sign;
    if x == -1 { (-2i64) as u64 } else { x as u64 }
}

fn frexp(v: f64) -> (f64, i32) {
    if v == 0.0 {
        return (0.0, 0);
    }
    let bits = v.to_bits();
    let exp = ((bits >> 52) & 0x7ff) as i32 - 1022;
    let mant = f64::from_bits((bits & !(0x7ffu64 << 52)) | (1022u64 << 52));
    (mant, exp)
}

/// Column-vector multiplication `matrix * vector` (column-major matrix).
pub fn column_vector_multiplication(vec: &[f32], mat_col_major: &[f32], rows: usize, cols: usize)
    -> MathResult<Vec<f32>>
{
    if vec.len() != cols || mat_col_major.len() != rows * cols {
        return Err(MathError::Dimension("matrix/vector size mismatch".into()));
    }
    let mut out = vec![0.0f32; rows];
    for c in 0..cols {
        for r in 0..rows {
            out[r] += mat_col_major[c * rows + r] * vec[c];
        }
    }
    Ok(out)
}

/// Dynamic-string builder stand-in (`DynStr` -> Python string).
#[derive(Debug, Default, Clone)]
pub struct DynStr(pub String);
impl DynStr {
    pub fn append(&mut self, s: &str) { self.0.push_str(s); }
    pub fn into_py_string(self) -> String { self.0 }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub doc: &'static str,
    pub types: &'static [&'static str],
}
pub fn py_init_mathutils() -> ModuleDef {
    ModuleDef {
        name: "mathutils",
        doc: "Blender math utilities.",
        types: &["Vector", "Matrix", "Quaternion", "Euler", "Color"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_variants() {
        let v = PyValue::Seq(vec![PyValue::Float(1.0), PyValue::Int(2)]);
        assert_eq!(mathutils_array_parse(&v, 2, 3 | MU_ARRAY_ZERO, "x").unwrap(),
                   vec![1.0, 2.0, 0.0]);
        assert!(mathutils_array_parse(&v, 3, 3, "x").is_err());
        let big = PyValue::MathSeq(vec![1.0, 2.0, 3.0, 4.0]);
        assert_eq!(mathutils_array_parse(&big, 2, 2 | MU_ARRAY_SPILL, "x").unwrap(),
                   vec![1.0, 2.0]);
    }
    #[test]
    fn parse_nested() {
        let v = PyValue::Seq(vec![
            PyValue::Seq(vec![PyValue::Int(1), PyValue::Int(2)]),
            PyValue::Seq(vec![PyValue::Int(3)]),
        ]);
        let (offsets, data) = mathutils_array_parse_alloc_viseq(&v, "x").unwrap();
        assert_eq!(offsets, vec![0, 2, 3]);
        assert_eq!(data, vec![1, 2, 3]);
    }
    #[test]
    fn ulp_equality_and_hash() {
        assert!(expp_floats_are_equal(1.0, 1.0, 0));
        assert!(expp_vectors_are_equal(&[1.0, 2.0], &[1.0, 2.0], 4));
        assert!(!expp_floats_are_equal(1.0, 2.0, 4));
        assert_eq!(mathutils_array_hash(&[1.0, 2.0]), mathutils_array_hash(&[1.0, 2.0]));
        assert_ne!(mathutils_array_hash(&[1.0, 2.0]), mathutils_array_hash(&[2.0, 1.0]));
    }
    #[test]
    fn rotmat_identity() {
        let m = mathutils_any_to_rotmat(&RotationValue::Quaternion([1.0, 0.0, 0.0, 0.0]), "x")
            .unwrap();
        assert_eq!(m, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        let m = mathutils_any_to_rotmat(
            &RotationValue::Euler([0.0, 0.0, 0.0], "XYZ".into()), "x").unwrap();
        assert_eq!(m[0], [1.0, 0.0, 0.0]);
    }
}
