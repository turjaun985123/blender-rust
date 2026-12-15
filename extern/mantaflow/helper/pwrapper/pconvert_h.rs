//! Python argument wrappers and conversion declarations for Mantaflow.
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Reimplemented in Rust; no verbatim C++.
//!
//! Only active when included via `manta.h`. Declares the conversion family
//! (`fromPy` / `fromPyPtr` / `toPy` / `isPy` specialisations for scalars,
//! strings, Vec3/Vec4 and their int forms, PbType/PbTypeVec, PbClass
//! pointers and float/class lists), `ArgLocker`, and `PbArgs` — whose
//! templated accessors are defined inline in the header and are ported
//! here as generics over a Python-value model. The non-template bodies
//! (specialisations, `PbArgs::setup/check/...`) live in pconvert.cpp.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/pconvert.h";
pub const ORIGINAL_LINES: u32 = 266;
pub const STATUS: &str =
    "written-partial: PyObject* identity/refcounting (incref, getPyNone) and Pb::objFromPy/canConvert registry lookups unported; modelled with PyValue and class-name strings";

use std::collections::BTreeMap;

/// Python object model sufficient for the conversion declarations.
/// `PbClass` carries the registered class name (for `canConvertTo`) and
/// its parent solver id (for `obtainParent` in the .cpp).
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

impl PyValue {
    /// `PbClass::isNullRef`: int 0 stands for a null pointer.
    pub fn is_null_ref(&self) -> bool {
        matches!(self, PyValue::Long(0))
    }
    pub fn is_none_ref(&self) -> bool {
        matches!(self, PyValue::None)
    }
}

/// `getPyNone()` / `incref()`: with owned values these are identity/clone.
pub fn get_py_none() -> PyValue {
    PyValue::None
}
pub fn incref(obj: &PyValue) -> PyValue {
    obj.clone()
}

/// `fromPy<T>`: the primary template throws "Unknown type conversion..."
/// (passing a PbClass by value); specialisations are in pconvert.cpp.
/// Implementors here are the header-visible contract.
pub trait FromPy: Sized {
    fn from_py(obj: &PyValue) -> Result<Self, String>;
    /// `isPy<T>`: type test without converting (for template deduction).
    fn is_py(obj: &PyValue) -> bool;
    /// `toPy<T>`: wrap a Rust value back into a Python value.
    fn to_py(&self) -> PyValue;
}

/// Generic `fromPyPtr<T>` for PbClass-derived `T`: null/None become a null
/// pointer; otherwise the object must convert to `type_name`.
pub fn from_py_ptr_class(obj: &PyValue, type_name: &str) -> Result<Option<u64>, String> {
    if obj.is_null_ref() || obj.is_none_ref() {
        return Ok(None);
    }
    match obj {
        PyValue::PbClass { id, class_name, .. } if class_name == type_name => Ok(Some(*id)),
        _ => Err(format!("can't convert argument to {type_name}*")),
    }
}

/// Generic `isPy<T>` for PbClass-derived `T`.
pub fn is_py_class(obj: &PyValue, type_name: &str) -> bool {
    if obj.is_null_ref() || obj.is_none_ref() {
        return false;
    }
    matches!(obj, PyValue::PbClass { class_name, .. } if class_name == type_name)
}

/// Locks the given PbClass arguments until the locker goes out of scope.
/// `add` (pconvert.cpp) deduplicates and locks; drop unlocks all. Here the
/// locked set is instance ids, in acquisition order.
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
    /// Ids to unlock, in the order the original destructor unlocks them.
    pub fn unlock_all(&mut self) -> Vec<u64> {
        std::mem::take(&mut self.locks)
    }
}

#[derive(Clone, Debug)]
pub struct DataElement {
    pub obj: PyValue,
    pub visited: bool,
}

/// Encapsulation of Python arguments: keyword map plus positional list,
/// each element tracking whether generated code has read it (`check()` in
/// the .cpp errors on unread arguments). `mTmpStorageCleanup` holds the
/// deleters for `fromPyPtr` temporaries; here boxed values are owned by
/// the caller, so only the count is tracked.
#[derive(Clone, Debug, Default)]
pub struct PbArgs {
    data: BTreeMap<String, DataElement>,
    lin_data: Vec<DataElement>,
    has_lin_args: bool,
    has_kwds: bool,
    tmp_storage_count: usize,
}

impl PbArgs {
    pub fn new(linargs: Option<Vec<PyValue>>, dict: Option<Vec<(String, PyValue)>>) -> Self {
        let mut a = Self::default();
        a.setup(linargs, dict);
        a
    }
    /// `PbArgs::EMPTY`.
    pub fn empty() -> Self {
        Self::default()
    }
    pub fn setup(&mut self, linargs: Option<Vec<PyValue>>, dict: Option<Vec<(String, PyValue)>>) {
        if let Some(dict) = dict {
            for (k, v) in dict {
                self.data.insert(k, DataElement { obj: v, visited: false });
            }
            self.has_kwds = true;
        }
        if let Some(linargs) = linargs {
            for v in linargs {
                self.lin_data.push(DataElement { obj: v, visited: false });
            }
            self.has_lin_args = true;
        }
    }
    pub fn num_lin_args(&self) -> usize {
        self.lin_data.len()
    }
    pub fn has(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }
    pub fn delete_item(&mut self, key: &str) {
        self.data.remove(key);
    }
    pub fn has_lin_args(&self) -> bool { self.has_lin_args }
    pub fn has_kwds(&self) -> bool { self.has_kwds }
    pub fn add_lin_arg(&mut self, obj: PyValue) {
        self.lin_data.push(DataElement { obj, visited: false });
    }
    /// `add(key, arg)`: store `toPy(arg)`, unvisited.
    pub fn add<T: FromPy>(&mut self, key: &str, arg: &T) {
        self.data.insert(
            key.to_string(),
            DataElement { obj: arg.to_py(), visited: false });
    }

    pub fn visit(&mut self, number: i64, key: &str) {
        if number >= 0 && (number as usize) < self.lin_data.len() {
            self.lin_data[number as usize].visited = true;
        }
        if let Some(el) = self.data.get_mut(key) {
            el.visited = true;
        }
    }

    fn get_item_key(&self, key: &str, lk: Option<&mut ArgLocker>) -> Option<PyValue> {
        let el = self.data.get(key)?;
        Self::lock_if_class(&el.obj, lk);
        Some(el.obj.clone())
    }
    fn get_item_num(&self, number: i64, lk: Option<&mut ArgLocker>) -> Option<PyValue> {
        if number < 0 {
            return None;
        }
        let el = self.lin_data.get(number as usize)?;
        Self::lock_if_class(&el.obj, lk);
        Some(el.obj.clone())
    }
    fn lock_if_class(obj: &PyValue, lk: Option<&mut ArgLocker>) {
        if let (PyValue::PbClass { id, .. }, Some(lk)) = (obj, lk) {
            lk.add(*id);
        }
    }

    /// `get<T>(key, number)`: keyword first, then positional; missing is
    /// the error "Argument '<key>' is not defined."
    pub fn get<T: FromPy>(
        &mut self,
        key: &str,
        number: i64,
        mut lk: Option<&mut ArgLocker>,
    ) -> Result<T, String> {
        self.visit(number, key);
        if let Some(o) = self.get_item_key(key, lk.as_deref_mut()) {
            return T::from_py(&o);
        }
        if let Some(o) = self.get_item_num(number, lk) {
            return T::from_py(&o);
        }
        Err(format!("Argument '{key}' is not defined."))
    }

    /// `getOpt<T>(key, number, defarg)`: like `get`, with a default.
    pub fn get_opt<T: FromPy>(
        &mut self,
        key: &str,
        number: i64,
        defarg: T,
        mut lk: Option<&mut ArgLocker>,
    ) -> Result<T, String> {
        self.visit(number, key);
        if let Some(o) = self.get_item_key(key, lk.as_deref_mut()) {
            return T::from_py(&o);
        }
        if number >= 0 {
            if let Some(o) = self.get_item_num(number, lk) {
                return T::from_py(&o);
            }
        }
        Ok(defarg)
    }

    /// `getPtr<T>` / `getPtrOpt<T>`: the original returns a pointer into
    /// temporary storage cleaned up with the PbArgs; here an owned box.
    pub fn get_ptr<T: FromPy>(
        &mut self,
        key: &str,
        number: i64,
        lk: Option<&mut ArgLocker>,
    ) -> Result<Box<T>, String> {
        let v = self.get::<T>(key, number, lk)?;
        self.tmp_storage_count += 1;
        Ok(Box::new(v))
    }
    pub fn get_ptr_opt<T: FromPy>(
        &mut self,
        key: &str,
        number: i64,
        defarg: Option<Box<T>>,
        lk: Option<&mut ArgLocker>,
    ) -> Result<Option<Box<T>>, String> {
        self.visit(number, key);
        // Probe without consuming the default: keyword, then positional.
        let found = self.data.contains_key(key)
            || (number >= 0 && (number as usize) < self.lin_data.len());
        if found {
            Ok(Some(self.get_ptr::<T>(key, number, lk)?))
        } else {
            Ok(defarg)
        }
    }

    /// `typeCheck<T>(num, name)`: automatic template type deduction.
    pub fn type_check<T: FromPy>(&self, num: i64, name: &str) -> bool {
        let o = self.data.get(name).map(|e| &e.obj).or_else(|| {
            if num >= 0 { self.lin_data.get(num as usize).map(|e| &e.obj) } else { None }
        });
        o.map(|o| T::is_py(o)).unwrap_or(false)
    }

    pub fn clear(&mut self) {
        self.has_lin_args = false;
        self.has_kwds = false;
        self.data.clear();
        self.lin_data.clear();
    }
    /// `copy`: duplicates maps/lists and the raw arg pointers' presence.
    pub fn copy_from(&mut self, other: &PbArgs) {
        self.data = other.data.clone();
        self.lin_data = other.lin_data.clone();
        self.has_lin_args = other.has_lin_args;
        self.has_kwds = other.has_kwds;
    }
    pub fn tmp_storage_count(&self) -> usize {
        self.tmp_storage_count
    }
    pub fn unvisited_keys(&self) -> Vec<&str> {
        self.data.iter().filter(|(_, e)| !e.visited).map(|(k, _)| k.as_str()).collect()
    }
    pub fn unvisited_positions(&self) -> Vec<usize> {
        self.lin_data.iter().enumerate()
            .filter(|(_, e)| !e.visited).map(|(i, _)| i).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // A minimal FromPy impl to exercise the PbArgs templates.
    impl FromPy for f64 {
        fn from_py(obj: &PyValue) -> Result<Self, String> {
            match obj {
                PyValue::Float(v) => Ok(*v),
                PyValue::Long(v) => Ok(*v as f64),
                _ => Err("argument is not a double".into()),
            }
        }
        fn is_py(obj: &PyValue) -> bool {
            matches!(obj, PyValue::Float(_) | PyValue::Long(_))
        }
        fn to_py(&self) -> PyValue {
            PyValue::Float(*self)
        }
    }
    #[test]
    fn get_keyword_then_positional() {
        let mut a = PbArgs::new(
            Some(vec![PyValue::Float(1.0)]),
            Some(vec![("dt".into(), PyValue::Float(0.5))]));
        assert_eq!(a.get::<f64>("dt", 0, None).unwrap(), 0.5);
        assert_eq!(a.get::<f64>("missing", 0, None).unwrap(), 1.0);
        assert!(a.get::<f64>("missing", -1, None).is_err());
        assert_eq!(a.get_opt::<f64>("nope", -1, 2.0, None).unwrap(), 2.0);
        assert!(a.type_check::<f64>(0, "nope"));
        assert!(!a.type_check::<f64>(5, "nope"));
        assert_eq!(a.num_lin_args(), 1);
    }
    #[test]
    fn locker_and_class_ptr() {
        let obj = PyValue::PbClass { id: 7, class_name: "Grid".into(), parent: Some(1) };
        assert_eq!(from_py_ptr_class(&obj, "Grid").unwrap(), Some(7));
        assert!(from_py_ptr_class(&obj, "Mesh").is_err());
        assert_eq!(from_py_ptr_class(&PyValue::None, "Grid").unwrap(), None);
        assert!(is_py_class(&obj, "Grid"));
        let mut lk = ArgLocker::default();
        lk.add(7);
        lk.add(7);
        assert_eq!(lk.unlock_all(), [7]);
    }
}
