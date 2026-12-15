//! Rust equivalent of Blender's `mathutils.hh`: shared base-object state,
//! flags, callback registration surface and array-parsing declarations for
//! the mathutils Python types. CPython objects are represented by local
//! stand-in types; no FFI is used.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils.hh";
pub const ORIGINAL_LINES: u32 = 293;
pub const STATUS: &str = "written";

/// Flag: data aliases external memory instead of owning it.
pub const BASE_MATH_FLAG_IS_WRAP: u8 = 1 << 0;
/// Flag: mutation is forbidden (hashable, usable as a dict key).
pub const BASE_MATH_FLAG_IS_FROZEN: u8 = 1 << 1;
/// Flag: a buffer-protocol view is outstanding; freeze/resize are blocked.
pub const BASE_MATH_FLAG_HAS_BUFFER_VIEW: u8 = 1 << 2;
pub const BASE_MATH_FLAG_DEFAULT: u8 = 0;

/// Zero-fill unused tail elements when parsing a shorter sequence.
pub const MU_ARRAY_ZERO: u32 = 1 << 30;
/// Ignore surplus elements of a longer sequence.
pub const MU_ARRAY_SPILL: u32 = 1 << 31;
pub const MU_ARRAY_FLAGS: u32 = MU_ARRAY_ZERO | MU_ARRAY_SPILL;

pub const BASE_MATH_OBJECT_IS_WRAPPED_DOC: &str = "True when this object wraps external data.";
pub const BASE_MATH_OBJECT_IS_FROZEN_DOC: &str = "True when this object is frozen.";
pub const BASE_MATH_OBJECT_IS_VALID_DOC: &str = "True when the wrapped data is still valid.";
pub const BASE_MATH_OBJECT_OWNER_DOC: &str = "The object this data is wrapped from, or None.";
pub const BASE_MATH_OBJECT_FREEZE_DOC: &str = "Freeze this object so it can be hashed.";

/// Error categories raised by the base-object helpers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MathError {
    Frozen,
    NotFrozen,
    InvalidOwner,
    BufferViewActive,
    ResizeForbidden(String),
    Parse(String),
    Dimension(String),
    Value(String),
}
impl std::fmt::Display for MathError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Frozen => write!(f, "cannot modify a frozen mathutils object"),
            Self::NotFrozen => write!(f, "object must be frozen before hashing"),
            Self::InvalidOwner => write!(f, "wrapped data owner is no longer valid"),
            Self::BufferViewActive => write!(f, "operation blocked while a buffer view exists"),
            Self::ResizeForbidden(m) | Self::Parse(m) | Self::Dimension(m) | Self::Value(m) => {
                write!(f, "{m}")
            }
        }
    }
}
impl std::error::Error for MathError {}
pub type MathResult<T> = Result<T, MathError>;

/// Stand-in for an owning Python object referenced by a wrapped value.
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
        Self { data, cb_user: None, cb_type: 0, cb_subtype: 0, flag: BASE_MATH_FLAG_DEFAULT }
    }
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
    pub fn prepare_for_resize(&self, error_prefix: &str) -> MathResult<()> {
        if self.is_wrapped() || self.cb_user.is_some() {
            return Err(MathError::ResizeForbidden(format!("{error_prefix}: wrapped data cannot be resized")));
        }
        if self.flag & BASE_MATH_FLAG_HAS_BUFFER_VIEW != 0 {
            return Err(MathError::BufferViewActive);
        }
        self.prepare_for_write()
    }
    /// GC traversal stand-in: yields the referenced owner, if any.
    pub fn traverse(&self) -> Vec<PyObjectRef> { self.cb_user.iter().cloned().collect() }
    pub fn clear(&mut self) { self.cb_user = None; }
    pub fn is_gc(&self) -> bool { self.cb_user.is_some() }
}

/// Callback vtable a host (e.g. RNA) registers so wrapped values stay in sync.
pub trait MathutilsCallback {
    fn check(&mut self, obj: &mut BaseMathObject) -> MathResult<()>;
    fn get(&mut self, obj: &mut BaseMathObject) -> MathResult<()>;
    fn set(&mut self, obj: &mut BaseMathObject) -> MathResult<()>;
    fn get_index(&mut self, obj: &mut BaseMathObject, index: usize) -> MathResult<()>;
    fn set_index(&mut self, obj: &mut BaseMathObject, index: usize) -> MathResult<()>;
}

/// Registry assigning each callback a small integer type id, as upstream.
#[derive(Default)]
pub struct CallbackRegistry {
    callbacks: Vec<Box<dyn MathutilsCallback>>,
}
impl CallbackRegistry {
    pub fn register(&mut self, cb: Box<dyn MathutilsCallback>) -> u8 {
        self.callbacks.push(cb);
        self.callbacks.len() as u8 // ids start at 1; 0 means "no callback"
    }
    fn get_mut(&mut self, obj: &BaseMathObject) -> Option<&mut Box<dyn MathutilsCallback>> {
        if obj.cb_user.is_none() || obj.cb_type == 0 { return None; }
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
    pub fn read_callback_for_write(&mut self, obj: &mut BaseMathObject) -> MathResult<()> {
        obj.prepare_for_write()?;
        self.read_callback(obj)
    }
}

/// A Python value reduced to what the array parsers accept.
#[derive(Debug, Clone, PartialEq)]
pub enum PyValue {
    Float(f64),
    Int(i64),
    Seq(Vec<PyValue>),
    None,
}
impl PyValue {
    pub fn as_f32(&self) -> Option<f32> {
        match self { Self::Float(v) => Some(*v as f32), Self::Int(v) => Some(*v as f32), _ => None }
    }
    pub fn as_i32(&self) -> Option<i32> {
        match self {
            Self::Int(v) => i32::try_from(*v).ok(),
            Self::Float(v) => Some(*v as i32),
            _ => None,
        }
    }
}

/// Parse declarations (implemented in the `mathutils_cc` conversion).
pub trait ArrayParse {
    fn array_parse(&self, min: usize, max: u32, error_prefix: &str) -> MathResult<Vec<f32>>;
    fn int_array_parse(&self, dim: usize, error_prefix: &str) -> MathResult<Vec<i32>>;
}

/// True when a slice does not cover every element of an `array_num` array.
pub fn mathutils_slice_is_subset(start: isize, step: isize, slice_len: isize, array_num: isize) -> bool {
    !(slice_len == array_num
        && ((start == 0 && step == 1) || (start == array_num - 1 && step == -1)))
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

/// Module descriptor produced by the module-init entry point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleDef {
    pub name: &'static str,
    pub doc: &'static str,
    pub methods: &'static [&'static str],
}
pub fn py_init_mathutils() -> ModuleDef {
    ModuleDef {
        name: "mathutils",
        doc: "Blender math utilities.",
        methods: &["Vector", "Matrix", "Quaternion", "Euler", "Color"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_match_upstream() {
        assert_eq!(BASE_MATH_FLAG_IS_WRAP, 1);
        assert_eq!(BASE_MATH_FLAG_IS_FROZEN, 2);
        assert_eq!(BASE_MATH_FLAG_HAS_BUFFER_VIEW, 4);
        assert_eq!(MU_ARRAY_ZERO, 1 << 30);
        assert_eq!(MU_ARRAY_SPILL, 1 << 31);
    }
    #[test]
    fn freeze_and_hash_gate() {
        let mut o = BaseMathObject::new(vec![1.0, 2.0]);
        assert!(o.prepare_for_hash().is_err());
        o.freeze().unwrap();
        assert!(o.is_frozen() && o.prepare_for_hash().is_ok());
        assert!(o.prepare_for_write().is_err());
    }
    #[test]
    fn slice_subset() {
        assert!(!mathutils_slice_is_subset(0, 1, 3, 3));
        assert!(!mathutils_slice_is_subset(2, -1, 3, 3));
        assert!(mathutils_slice_is_subset(0, 1, 2, 3));
    }
    #[test]
    fn column_multiplication() {
        // identity 2x2 column-major
        let v = column_vector_multiplication(&[3.0, 4.0], &[1.0, 0.0, 0.0, 1.0], 2, 2).unwrap();
        assert_eq!(v, vec![3.0, 4.0]);
    }
}
