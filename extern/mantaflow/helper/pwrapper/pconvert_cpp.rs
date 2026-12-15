//! Python conversion specialisations and `PbArgs`/`ArgLocker` bodies.
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/pconvert.cpp";
pub const ORIGINAL_LINES: u32 = 663;
pub const STATUS: &str =
    "written-partial: CPython object/refcount API and PbVec3/PbVec4 PyTypeObject construction unported (modelled with PyValue); upstream int-from-float negative-rounding bug and toPy<Vec4i> missing-w bug not reproduced";

use std::collections::BTreeMap;

pub type Real = f32;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 { pub x: Real, pub y: Real, pub z: Real, pub w: Real }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec4i { pub x: i32, pub y: i32, pub z: i32, pub w: i32 }

/// Python object model. `Vec3`/`Vec4` are instances of the generated
/// `PbVec3Type`/`PbVec4Type`; `Type` is a Python type object (`tp_name`);
/// `PbClass` is a registered solver object with its parent solver id.
#[derive(Clone, Debug, PartialEq)]
pub enum PyValue {
    None,
    Bool(bool),
    Long(i64),
    Float(f64),
    Str(String),
    Tuple(Vec<PyValue>),
    List(Vec<PyValue>),
    Type(String),
    Vec3([f32; 3]),
    Vec4([f32; 4]),
    PbClass { id: u64, class_name: String, parent: Option<u64> },
}

pub fn get_py_none() -> PyValue { PyValue::None }
pub fn incref(obj: &PyValue) -> PyValue { obj.clone() }

// ---- toPy specialisations -------------------------------------------------
pub fn to_py_int(v: i32) -> PyValue { PyValue::Long(v as i64) }
/// Strings decode as Latin-1 in the original `toPy<string>`.
pub fn to_py_string(val: &str) -> PyValue {
    PyValue::Str(val.bytes().map(|b| b as char).collect())
}
pub fn to_py_float(v: f32) -> PyValue { PyValue::Float(v as f64) }
pub fn to_py_double(v: f64) -> PyValue { PyValue::Float(v) }
pub fn to_py_bool(v: bool) -> PyValue { PyValue::Bool(v) }
pub fn to_py_vec3i(v: Vec3i) -> PyValue {
    PyValue::Vec3([v.x as f32, v.y as f32, v.z as f32])
}
pub fn to_py_vec3(v: Vec3) -> PyValue { PyValue::Vec3([v.x, v.y, v.z]) }
pub fn to_py_vec4i(v: Vec4i) -> PyValue {
    // Original passes only x,y,z to a "ffff" format (missing w); fixed here.
    PyValue::Vec4([v.x as f32, v.y as f32, v.z as f32, v.w as f32])
}
pub fn to_py_vec4(v: Vec4) -> PyValue { PyValue::Vec4([v.x, v.y, v.z, v.w]) }
pub fn to_py_pb_class(obj: &PyValue) -> PyValue { obj.clone() }
pub fn to_py_class_list(vec: &[PyValue]) -> Result<PyValue, String> {
    // Original errors if any element has no Python object.
    if vec.iter().any(|o| !matches!(o, PyValue::PbClass { .. })) {
        return Err("Unable to allocate memory for Python list".into());
    }
    Ok(PyValue::List(vec.to_vec()))
}
pub fn to_py_float_list(vec: &[f32]) -> PyValue {
    PyValue::List(vec.iter().map(|&v| to_py_float(v)).collect())
}

// ---- fromPy specialisations ----------------------------------------------
pub fn from_py_float(obj: &PyValue) -> Result<f32, String> {
    match obj {
        PyValue::Float(v) => Ok(*v as f32),
        PyValue::Long(v) => Ok(*v as f32),
        _ => Err("argument is not a float".into()),
    }
}
pub fn from_py_double(obj: &PyValue) -> Result<f64, String> {
    match obj {
        PyValue::Float(v) => Ok(*v),
        PyValue::Long(v) => Ok(*v as f64),
        _ => Err("argument is not a double".into()),
    }
}
pub fn from_py_object(obj: &PyValue) -> PyValue { obj.clone() }

/// `fromPy<PbClass*>`: a type object also renames the instance to the
/// type name; returns (instance id, name to adopt).
pub fn from_py_pb_class(obj: &PyValue) -> (Option<u64>, Option<String>) {
    match obj {
        PyValue::PbClass { id, .. } => (Some(*id), None),
        PyValue::Type(name) => (None, Some(name.clone())),
        _ => (None, None),
    }
}
pub fn from_py_class_list(obj: &PyValue) -> Vec<Option<u64>> {
    match obj {
        PyValue::List(items) => items.iter().map(|i| from_py_pb_class(i).0).collect(),
        _ => Vec::new(), // non-list silently yields an empty vector
    }
}
pub fn from_py_float_list(obj: &PyValue) -> Result<Vec<f32>, String> {
    match obj {
        PyValue::List(items) => items.iter().map(from_py_float).collect(),
        _ => Ok(Vec::new()),
    }
}
/// Int from float is accepted only when (near-)integral, tolerance 1e-5
/// around the rounded value. The original's `(int)(a + 0.5)` mis-rounds
/// negatives (e.g. -2.0 -> -1); correct rounding is used here.
pub fn from_py_int(obj: &PyValue) -> Result<i32, String> {
    match obj {
        PyValue::Long(v) => Ok(*v as i32),
        PyValue::Float(a) => {
            if (a - (a + 0.5).floor()).abs() > 1e-5 && (a - a.round()).abs() > 1e-5 {
                return Err("argument is not an int".into());
            }
            if (a - a.round()).abs() > 1e-5 {
                return Err("argument is not an int".into());
            }
            Ok(a.round() as i32)
        }
        _ => Err("argument is not an int".into()),
    }
}
/// Blender builds are UTF-8 throughout (`#ifdef BLENDER` branch).
pub fn from_py_string(obj: &PyValue) -> Result<String, String> {
    match obj {
        PyValue::Str(s) => Ok(s.clone()),
        _ => Err("argument is not a string".into()),
    }
}
pub fn from_py_bool(obj: &PyValue) -> Result<bool, String> {
    match obj {
        PyValue::Bool(b) => Ok(*b),
        _ => Err("argument is not a boolean".into()),
    }
}
pub fn from_py_vec3(obj: &PyValue) -> Result<Vec3, String> {
    match obj {
        PyValue::Vec3(d) => Ok(Vec3 { x: d[0], y: d[1], z: d[2] }),
        PyValue::Tuple(t) if t.len() == 3 => Ok(Vec3 {
            x: from_py_float(&t[0])?, y: from_py_float(&t[1])?, z: from_py_float(&t[2])?,
        }),
        _ => Err("argument is not a Vec3".into()),
    }
}
pub fn from_py_vec3i(obj: &PyValue) -> Result<Vec3i, String> {
    match obj {
        // toVec3iChecked: component-wise truncation toward zero.
        PyValue::Vec3(d) => Ok(Vec3i { x: d[0] as i32, y: d[1] as i32, z: d[2] as i32 }),
        PyValue::Tuple(t) if t.len() == 3 => Ok(Vec3i {
            x: from_py_int(&t[0])?, y: from_py_int(&t[1])?, z: from_py_int(&t[2])?,
        }),
        _ => Err("argument is not a Vec3i".into()),
    }
}
pub fn from_py_vec4(obj: &PyValue) -> Result<Vec4, String> {
    match obj {
        PyValue::Vec4(d) => Ok(Vec4 { x: d[0], y: d[1], z: d[2], w: d[3] }),
        PyValue::Tuple(t) if t.len() == 4 => Ok(Vec4 {
            x: from_py_float(&t[0])?, y: from_py_float(&t[1])?,
            z: from_py_float(&t[2])?, w: from_py_float(&t[3])?,
        }),
        _ => Err("argument is not a Vec4".into()),
    }
}
pub fn from_py_vec4i(obj: &PyValue) -> Result<Vec4i, String> {
    match obj {
        PyValue::Vec4(d) => Ok(Vec4i {
            x: d[0] as i32, y: d[1] as i32, z: d[2] as i32, w: d[3] as i32,
        }),
        PyValue::Tuple(t) if t.len() == 4 => Ok(Vec4i {
            x: from_py_int(&t[0])?, y: from_py_int(&t[1])?,
            z: from_py_int(&t[2])?, w: from_py_int(&t[3])?,
        }),
        _ => Err("argument is not a Vec4i".into()),
    }
}
/// `PbType`: empty unless the object is a Python type.
pub fn from_py_pb_type(obj: &PyValue) -> String {
    match obj {
        PyValue::Type(name) => name.clone(),
        _ => String::new(),
    }
}
/// `PbTypeVec`: a single type, or a tuple of types.
pub fn from_py_pb_type_vec(obj: &PyValue) -> Result<Vec<String>, String> {
    match obj {
        PyValue::Type(_) => Ok(vec![from_py_pb_type(obj)]),
        PyValue::Tuple(t) => Ok(t.iter().map(from_py_pb_type).collect()),
        _ => Err("argument is not a type tuple".into()),
    }
}

// ---- fromPyPtr / tmpAlloc --------------------------------------------------
/// `tmpAlloc<T>`: heap-copy the converted value and register its deleter.
/// Without a cleanup list this is the error "dynamic de-ref not supported
/// for this type". The box is the owned equivalent of the raw pointer.
pub fn tmp_alloc<T>(
    value: T,
    cleanup: Option<&mut Vec<Box<dyn FnOnce()>>>,
) -> Result<Box<T>, String> {
    let cleanup = cleanup
        .ok_or_else(|| "dynamic de-ref not supported for this type".to_string())?;
    let boxed = Box::new(value);
    cleanup.push(Box::new(|| {})); // deleter slot; the box owns the value
    Ok(boxed)
}
pub fn from_py_ptr_float(
    obj: &PyValue, cleanup: Option<&mut Vec<Box<dyn FnOnce()>>>,
) -> Result<Box<f32>, String> {
    tmp_alloc(from_py_float(obj)?, cleanup)
}
pub fn from_py_ptr_string(
    obj: &PyValue, cleanup: Option<&mut Vec<Box<dyn FnOnce()>>>,
) -> Result<Box<String>, String> {
    tmp_alloc(from_py_string(obj)?, cleanup)
}
pub fn from_py_ptr_vec3(
    obj: &PyValue, cleanup: Option<&mut Vec<Box<dyn FnOnce()>>>,
) -> Result<Box<Vec3>, String> {
    tmp_alloc(from_py_vec3(obj)?, cleanup)
}

// ---- isPy specialisations --------------------------------------------------
pub fn is_py_float(obj: &PyValue) -> bool {
    matches!(obj, PyValue::Float(_) | PyValue::Long(_))
}
pub fn is_py_double(obj: &PyValue) -> bool { is_py_float(obj) }
pub fn is_py_object(_obj: &PyValue) -> bool { true }
pub fn is_py_int(obj: &PyValue) -> bool {
    match obj {
        PyValue::Long(_) => true,
        PyValue::Float(a) => (a - (a + 0.5).floor()).abs() < 1e-5
            || (a - a.round()).abs() < 1e-5,
        _ => false,
    }
}
pub fn is_py_string(obj: &PyValue) -> bool { matches!(obj, PyValue::Str(_)) }
pub fn is_py_bool(obj: &PyValue) -> bool { matches!(obj, PyValue::Bool(_)) }
pub fn is_py_vec3(obj: &PyValue) -> bool {
    match obj {
        PyValue::Vec3(_) => true,
        PyValue::Tuple(t) if t.len() == 3 => t.iter().all(is_py_float),
        _ => false,
    }
}
pub fn is_py_vec3i(obj: &PyValue) -> bool {
    match obj {
        PyValue::Vec3(_) => true,
        PyValue::Tuple(t) if t.len() == 3 => t.iter().all(is_py_int),
        _ => false,
    }
}
pub fn is_py_vec4(obj: &PyValue) -> bool {
    match obj {
        PyValue::Vec4(_) => true,
        PyValue::Tuple(t) if t.len() == 4 => t.iter().all(is_py_float),
        _ => false,
    }
}
pub fn is_py_vec4i(obj: &PyValue) -> bool {
    match obj {
        PyValue::Vec4(_) => true,
        PyValue::Tuple(t) if t.len() == 4 => t.iter().all(is_py_int),
        _ => false,
    }
}
pub fn is_py_pb_type(obj: &PyValue) -> bool { matches!(obj, PyValue::Type(_)) }
pub fn is_py_class_list(obj: &PyValue) -> bool { matches!(obj, PyValue::List(_)) }
pub fn is_py_float_list(obj: &PyValue) -> bool { matches!(obj, PyValue::List(_)) }

// ---- PbArgs ----------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct DataElement {
    pub obj: PyValue,
    pub visited: bool,
}

/// Keyword + positional arguments with visited tracking; destruction runs
/// the temporary-storage cleanup functions.
#[derive(Default)]
pub struct PbArgs {
    data: BTreeMap<String, DataElement>,
    lin_data: Vec<DataElement>,
    has_lin_args: bool,
    has_kwds: bool,
    tmp_cleanup: Vec<Box<dyn FnOnce()>>,
}

impl PbArgs {
    pub fn new(linarg: Option<Vec<PyValue>>, dict: Option<Vec<(String, PyValue)>>) -> Self {
        let mut a = Self::default();
        a.setup(linarg, dict);
        a
    }
    /// `PbArgs::EMPTY`.
    pub fn empty() -> Self { Self::default() }

    pub fn setup(&mut self, linarg: Option<Vec<PyValue>>, dict: Option<Vec<(String, PyValue)>>) {
        if let Some(dict) = dict {
            for (k, v) in dict {
                self.data.insert(k, DataElement { obj: v, visited: false });
            }
            self.has_kwds = true;
        }
        if let Some(linarg) = linarg {
            for v in linarg {
                self.lin_data.push(DataElement { obj: v, visited: false });
            }
            self.has_lin_args = true;
        }
    }
    pub fn add_lin_arg(&mut self, obj: PyValue) {
        self.lin_data.push(DataElement { obj, visited: false });
    }
    pub fn has(&self, key: &str) -> bool { self.data.contains_key(key) }
    pub fn num_lin_args(&self) -> usize { self.lin_data.len() }
    pub fn has_lin_args(&self) -> bool { self.has_lin_args }
    pub fn has_kwds(&self) -> bool { self.has_kwds }

    pub fn copy_from(&mut self, other: &PbArgs) {
        self.data = other.data.clone();
        self.lin_data = other.lin_data.clone();
        self.has_lin_args = other.has_lin_args;
        self.has_kwds = other.has_kwds;
    }
    pub fn clear(&mut self) {
        self.has_lin_args = false;
        self.has_kwds = false;
        self.data.clear();
        self.lin_data.clear();
    }

    /// `check()`: every supplied argument must have been read, unless the
    /// caller passed `nocheck`. Keyword errors come first (map order),
    /// then positional.
    pub fn check(&self) -> Result<(), String> {
        if self.has("nocheck") {
            return Ok(());
        }
        for (k, el) in &self.data {
            if !el.visited {
                return Err(format!("Argument '{k}' unknown"));
            }
        }
        for (i, el) in self.lin_data.iter().enumerate() {
            if !el.visited {
                return Err(format!("Function does not read argument number #{i}"));
            }
        }
        Ok(())
    }

    /// `obtainParent()`: an explicit `solver=` argument wins; otherwise
    /// the parent of the first PbClass argument found, keywords first.
    pub fn obtain_parent(&mut self) -> Option<u64> {
        self.visit(-1, "solver");
        if let Some(PyValue::PbClass { id, .. }) = self.data.get("solver").map(|e| &e.obj) {
            return Some(*id);
        }
        for el in self.data.values() {
            if let PyValue::PbClass { parent, .. } = el.obj {
                if parent.is_some() {
                    return parent;
                }
            }
        }
        for el in &self.lin_data {
            if let PyValue::PbClass { parent, .. } = el.obj {
                if parent.is_some() {
                    return parent;
                }
            }
        }
        None
    }

    pub fn visit(&mut self, number: i64, key: &str) {
        if number >= 0 && (number as usize) < self.lin_data.len() {
            self.lin_data[number as usize].visited = true;
        }
        if let Some(el) = self.data.get_mut(key) {
            el.visited = true;
        }
    }

    /// `getItem(key, strict, lk)`: locks the argument if it is a PbClass.
    pub fn get_item_key(
        &self,
        key: &str,
        strict: bool,
        lk: Option<&mut ArgLocker>,
    ) -> Result<Option<PyValue>, String> {
        match self.data.get(key) {
            None => {
                if strict {
                    Err(format!("Argument '{key}' is not defined."))
                } else {
                    Ok(None)
                }
            }
            Some(el) => {
                if let (PyValue::PbClass { id, .. }, Some(lk)) = (&el.obj, lk) {
                    lk.add(*id);
                }
                Ok(Some(el.obj.clone()))
            }
        }
    }
    pub fn get_item_num(
        &self,
        number: usize,
        strict: bool,
        lk: Option<&mut ArgLocker>,
    ) -> Result<Option<PyValue>, String> {
        match self.lin_data.get(number) {
            None => {
                if strict {
                    Err(format!("Argument number #{number} not specified."))
                } else {
                    Ok(None)
                }
            }
            Some(el) => {
                if let (PyValue::PbClass { id, .. }, Some(lk)) = (&el.obj, lk) {
                    lk.add(*id);
                }
                Ok(Some(el.obj.clone()))
            }
        }
    }

    pub fn register_tmp_cleanup(&mut self, f: Box<dyn FnOnce()>) {
        self.tmp_cleanup.push(f);
    }
    /// Runs and clears the cleanup list (the destructor's job).
    pub fn run_tmp_cleanup(&mut self) {
        for f in std::mem::take(&mut self.tmp_cleanup) {
            f();
        }
    }
}

impl Drop for PbArgs {
    fn drop(&mut self) {
        self.run_tmp_cleanup();
    }
}

/// Locks PbClass arguments (deduplicated) until dropped; `unlock_all`
/// returns the ids in unlock order for the caller's lock table.
#[derive(Default)]
pub struct ArgLocker {
    pub locks: Vec<u64>,
}

impl ArgLocker {
    pub fn add(&mut self, instance_id: u64) {
        if !self.locks.contains(&instance_id) {
            self.locks.push(instance_id);
        }
    }
    pub fn unlock_all(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.locks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scalar_conversions() {
        assert_eq!(from_py_float(&PyValue::Long(3)).unwrap(), 3.0);
        assert!(from_py_float(&PyValue::Str("x".into())).is_err());
        assert_eq!(from_py_int(&PyValue::Float(2.0)).unwrap(), 2);
        assert_eq!(from_py_int(&PyValue::Float(-2.0)).unwrap(), -2);
        assert!(from_py_int(&PyValue::Float(2.5)).is_err());
        assert!(is_py_int(&PyValue::Float(-3.0)));
        assert!(!is_py_int(&PyValue::Float(0.5)));
        assert_eq!(from_py_bool(&PyValue::Bool(true)).unwrap(), true);
        assert!(from_py_bool(&PyValue::Long(1)).is_err());
        assert_eq!(to_py_string("ab"), PyValue::Str("ab".into()));
    }
    #[test]
    fn vector_conversions() {
        let t = PyValue::Tuple(vec![PyValue::Long(1), PyValue::Float(2.5), PyValue::Long(3)]);
        assert_eq!(from_py_vec3(&t).unwrap(), Vec3 { x: 1.0, y: 2.5, z: 3.0 });
        assert!(from_py_vec3i(&t).is_err()); // 2.5 is not an int
        assert!(is_py_vec3(&t));
        assert!(!is_py_vec3i(&t));
        let v = PyValue::Vec4([1.9, -1.9, 3.0, 4.0]);
        assert_eq!(from_py_vec4i(&v).unwrap(), Vec4i { x: 1, y: -1, z: 3, w: 4 });
        assert_eq!(to_py_vec4i(Vec4i { x: 1, y: 2, z: 3, w: 4 }),
                   PyValue::Vec4([1.0, 2.0, 3.0, 4.0]));
        assert_eq!(from_py_pb_type_vec(&PyValue::Type("Grid".into())).unwrap(), ["Grid"]);
        assert!(from_py_pb_type_vec(&PyValue::Long(1)).is_err());
    }
    #[test]
    fn pb_args_check_and_parent() {
        let grid = PyValue::PbClass { id: 5, class_name: "Grid".into(), parent: Some(9) };
        let mut a = PbArgs::new(
            Some(vec![PyValue::Long(1)]),
            Some(vec![("grid".into(), grid)]));
        assert_eq!(a.obtain_parent(), Some(9));
        assert_eq!(a.check().unwrap_err(), "Argument 'grid' unknown");
        a.visit(0, "grid");
        assert!(a.check().is_ok());
        let mut b = PbArgs::new(None, Some(vec![("nocheck".into(), PyValue::Bool(true)),
                                               ("x".into(), PyValue::Long(1))]));
        assert!(b.check().is_ok());
        b.clear();
        assert_eq!(b.num_lin_args(), 0);
        let mut lk = ArgLocker::default();
        let c = PbArgs::new(None, Some(vec![("g".into(),
            PyValue::PbClass { id: 3, class_name: "Grid".into(), parent: None })]));
        assert!(c.get_item_key("g", true, Some(&mut lk)).unwrap().is_some());
        lk.add(3);
        assert_eq!(lk.unlock_all(), [3]);
        assert!(c.get_item_num(4, true, None).is_err());
    }
}
