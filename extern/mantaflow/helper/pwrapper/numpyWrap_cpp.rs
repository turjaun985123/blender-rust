//! NumPy array container implementation for Mantaflow grids.
//! Third-party: Mantaflow (Steffen Wiewel, Moritz Becher, Rachel Chu),
//! Apache License 2.0. Reimplemented in Rust; no verbatim C++.
//!
//! Behaviour ported: `ExtractData` reads ndim/dims/data/size/type from the
//! parent array and accepts only float32, float64 and int32 (anything else
//! is the error "unknown type of Numpy array"); copy construction and
//! assignment incref the parent, destruction decrefs it; `fromPy` lazily
//! imports the NumPy C API, rejects non-arrays, and coerces the argument to
//! a C-contiguous, native-endian array (`NPY_ARRAY_C_CONTIGUOUS |
//! NPY_ARRAY_ENSUREARRAY | NPY_ARRAY_NOTSWAPPED`) before wrapping it.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/numpyWrap.cpp";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str =
    "written-partial: CPython/NumPy C API (import_array, PyArray_* accessors, Py_INCREF/Py_DECREF, PyArray_CheckFromAny) unported; parent array and refcount modelled with Rc";

use std::rc::Rc;

/// NumPy type codes relevant here (full enum lives in numpyWrap.h).
pub const NPY_INT: i32 = 5;
pub const NPY_FLOAT: i32 = 11;
pub const NPY_DOUBLE: i32 = 12;

/// Flags `fromPy` passes to `PyArray_CheckFromAny`. `ENSURECOPY` is
/// commented out in the original, so a conforming array is wrapped in
/// place without copying.
pub const NPY_ARRAY_C_CONTIGUOUS: u32 = 0x0001;
pub const NPY_ARRAY_ENSUREARRAY: u32 = 0x0040;
pub const NPY_ARRAY_NOTSWAPPED: u32 = 0x0200;
pub const FROM_PY_REQUIREMENTS: u32 =
    NPY_ARRAY_C_CONTIGUOUS | NPY_ARRAY_ENSUREARRAY | NPY_ARRAY_NOTSWAPPED;

/// Whether the NumPy C API table has been imported yet (`PyArray_API`).
/// Python 2 needed an explicit `initNumpy()` module init; Python 3 imports
/// lazily on first use and uses the return value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NumpyApiState {
    pub imported: bool,
    pub python_major: u32,
}

impl NumpyApiState {
    /// `initNumpy()` exists only for Python < 3.
    pub fn needs_module_init(&self) -> bool {
        self.python_major < 3
    }
    /// Lazy import performed at the top of `fromPy`.
    pub fn ensure_imported(&mut self) {
        if !self.imported {
            self.imported = true;
        }
    }
}

/// A Python-side array object as `ExtractData` sees it: shape, dtype code
/// and the raw buffer. `is_array` stands in for `PyArray_Check`.
#[derive(Debug)]
pub struct ParentArray {
    pub is_array: bool,
    pub dims: Vec<i64>,
    pub type_code: i32,
    pub data: Vec<u8>,
    pub c_contiguous: bool,
    pub native_endian: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType {
    Float,
    Double,
    Int,
}

impl DataType {
    pub fn element_size(self) -> usize {
        match self { DataType::Float | DataType::Int => 4, DataType::Double => 8 }
    }
}

/// `PyArrayContainer`: extracted view plus a strong reference to the parent
/// array. Cloning increfs the parent (shared `Rc`), dropping decrefs it;
/// assignment replaces the parent, releasing the old reference first —
/// exactly the original's copy/assign/destroy sequence, minus the manual
/// refcount calls.
#[derive(Clone, Debug)]
pub struct PyArrayContainer {
    parent: Rc<ParentArray>,
    pub data_type: DataType,
    pub total_size: u32,
    pub dims: Vec<i64>,
}

impl PyArrayContainer {
    pub fn new(parent: Rc<ParentArray>) -> Result<Self, String> {
        let mut c = Self {
            data_type: DataType::Float, total_size: 0, dims: Vec::new(), parent,
        };
        c.extract_data()?;
        Ok(c)
    }

    /// `ExtractData`: pull shape/size/buffer from the parent and map the
    /// NumPy type code; unknown codes are a hard error.
    fn extract_data(&mut self) -> Result<(), String> {
        self.dims = self.parent.dims.clone();
        self.total_size = self.dims.iter().product::<i64>() as u32;
        self.data_type = match self.parent.type_code {
            NPY_FLOAT => DataType::Float,
            NPY_DOUBLE => DataType::Double,
            NPY_INT => DataType::Int,
            _ => return Err("unknown type of Numpy array".into()),
        };
        let want = self.total_size as usize * self.data_type.element_size();
        if self.parent.data.len() < want {
            return Err("Numpy array buffer smaller than its shape".into());
        }
        Ok(())
    }

    /// Raw element bytes (`pData` + offset), bounds-checked.
    pub fn element_bytes(&self, flat: usize) -> Option<&[u8]> {
        let elem = self.data_type.element_size();
        self.parent.data.get(flat * elem..(flat + 1) * elem)
    }
    pub fn get_f32(&self, flat: usize) -> Option<f32> {
        (self.data_type == DataType::Float)
            .then(|| f32::from_ne_bytes(self.element_bytes(flat)?.try_into().ok()?))
            .flatten()
    }
    pub fn get_f64(&self, flat: usize) -> Option<f64> {
        (self.data_type == DataType::Double)
            .then(|| f64::from_ne_bytes(self.element_bytes(flat)?.try_into().ok()?))
            .flatten()
    }
    pub fn get_i32(&self, flat: usize) -> Option<i32> {
        (self.data_type == DataType::Int)
            .then(|| i32::from_ne_bytes(self.element_bytes(flat)?.try_into().ok()?))
            .flatten()
    }

    /// Number of containers sharing the parent (the modelled refcount).
    pub fn parent_refcount(&self) -> usize {
        Rc::strong_count(&self.parent)
    }
}

/// `fromPy<PyArrayContainer>`: ensure the API is imported, reject
/// non-arrays, coerce to C-contiguous native-endian form, then wrap.
/// Coercion of a non-conforming array copies/transposes it; here a
/// non-contiguous or byte-swapped input is reported, since the transpose
/// itself belongs to NumPy.
pub fn from_py(
    api: &mut NumpyApiState,
    obj: Rc<ParentArray>,
) -> Result<PyArrayContainer, String> {
    api.ensure_imported();
    if !obj.is_array {
        return Err("argument is not an numpy array".into());
    }
    if !obj.c_contiguous || !obj.native_endian {
        return Err(
            "array requires NumPy coercion (C-contiguous, not byte-swapped)".into());
    }
    PyArrayContainer::new(obj)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parent(type_code: i32, dims: Vec<i64>, data: Vec<u8>) -> Rc<ParentArray> {
        Rc::new(ParentArray {
            is_array: true, dims, type_code, data,
            c_contiguous: true, native_endian: true,
        })
    }
    #[test]
    fn extract_and_refcount() {
        let data: Vec<u8> = [1.5f32, -2.5].iter().flat_map(|v| v.to_ne_bytes()).collect();
        let c = PyArrayContainer::new(parent(NPY_FLOAT, vec![2], data)).unwrap();
        assert_eq!(c.total_size, 2);
        assert_eq!(c.get_f32(1), Some(-2.5));
        let d = c.clone();
        assert_eq!(c.parent_refcount(), 2);
        drop(d);
        assert_eq!(c.parent_refcount(), 1);
    }
    #[test]
    fn unknown_type_and_non_array() {
        assert_eq!(
            PyArrayContainer::new(parent(7, vec![1], vec![0; 8])).unwrap_err(),
            "unknown type of Numpy array");
        let mut api = NumpyApiState { imported: false, python_major: 3 };
        let mut p = parent(NPY_INT, vec![1], vec![0; 4]);
        Rc::get_mut(&mut p).unwrap().is_array = false;
        assert_eq!(from_py(&mut api, p).unwrap_err(), "argument is not an numpy array");
        assert!(api.imported);
        assert!(!api.needs_module_init());
    }
}
