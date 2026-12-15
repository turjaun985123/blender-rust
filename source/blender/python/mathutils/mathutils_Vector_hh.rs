//! Rust equivalent of `mathutils_Vector.hh`: the Vector object layout and
//! its factory functions. CPython types are local stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/python/mathutils/mathutils_Vector.hh";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

pub const BASE_MATH_FLAG_IS_WRAP: u8 = 1 << 0;
pub const BASE_MATH_FLAG_IS_FROZEN: u8 = 1 << 1;

/// Stand-in for a Python type object (subclassing identity only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyTypeObject(pub &'static str);
pub const VECTOR_TYPE: PyTypeObject = PyTypeObject("mathutils.Vector");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyObjectRef(pub u64);

/// Vector object: base math members plus the component count (2 or more).
#[derive(Debug, Clone, PartialEq)]
pub struct VectorObject {
    pub vec: Vec<f32>,
    pub cb_user: Option<PyObjectRef>,
    pub cb_type: u8,
    pub cb_subtype: u8,
    pub flag: u8,
    pub vec_num: usize,
    pub py_type: PyTypeObject,
}
impl VectorObject {
    fn blank(vec: Vec<f32>, base_type: Option<PyTypeObject>) -> Self {
        let vec_num = vec.len();
        Self {
            vec, cb_user: None, cb_type: 0, cb_subtype: 0, flag: 0,
            vec_num, py_type: base_type.unwrap_or(VECTOR_TYPE),
        }
    }
    pub fn is_wrapped(&self) -> bool { self.flag & BASE_MATH_FLAG_IS_WRAP != 0 }
    pub fn is_frozen(&self) -> bool { self.flag & BASE_MATH_FLAG_IS_FROZEN != 0 }
}

/// Type check including subclasses (stand-in: name-prefix based).
pub fn vector_object_check(py_type: PyTypeObject) -> bool {
    py_type == VECTOR_TYPE || py_type.0.starts_with("mathutils.Vector.")
}
pub fn vector_object_check_exact(py_type: PyTypeObject) -> bool { py_type == VECTOR_TYPE }

/// Create a vector copying `vec` (`vec_num` components).
pub fn vector_create_py_object(vec: &[f32], vec_num: usize, base_type: Option<PyTypeObject>)
    -> VectorObject
{
    let mut data = vec![0.0f32; vec_num];
    for (d, s) in data.iter_mut().zip(vec.iter()) { *d = *s; }
    VectorObject::blank(data, base_type)
}

/// Create a vector wrapping existing memory in place (no copy semantics in
/// Rust: ownership moves, the wrap flag records the aliasing contract).
pub fn vector_create_py_object_wrap(vec: Vec<f32>, base_type: Option<PyTypeObject>) -> VectorObject {
    let mut o = VectorObject::blank(vec, base_type);
    o.flag |= BASE_MATH_FLAG_IS_WRAP;
    o
}

/// Create a vector whose value is supplied by a registered callback.
pub fn vector_create_py_object_cb(
    cb_user: PyObjectRef, vec_num: usize, cb_type: u8, cb_subtype: u8,
) -> VectorObject {
    let mut o = VectorObject::blank(vec![0.0; vec_num], None);
    o.cb_user = Some(cb_user);
    o.cb_type = cb_type;
    o.cb_subtype = cb_subtype;
    o.flag |= BASE_MATH_FLAG_IS_WRAP;
    o
}

/// Create a vector taking ownership of an already-allocated buffer.
pub fn vector_create_py_object_alloc(vec: Vec<f32>, base_type: Option<PyTypeObject>) -> VectorObject {
    VectorObject::blank(vec, base_type)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn factories() {
        let a = vector_create_py_object(&[1.0, 2.0, 3.0], 3, None);
        assert_eq!(a.vec_num, 3);
        assert!(!a.is_wrapped());
        let w = vector_create_py_object_wrap(vec![1.0, 2.0], None);
        assert!(w.is_wrapped());
        let cb = vector_create_py_object_cb(PyObjectRef(7), 4, 1, 2);
        assert_eq!(cb.vec_num, 4);
        assert_eq!(cb.cb_type, 1);
        assert!(vector_object_check_exact(VECTOR_TYPE));
    }
}
