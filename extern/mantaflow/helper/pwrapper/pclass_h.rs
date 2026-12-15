//! Base class declaration for all Python-exposed Mantaflow classes.
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Reimplemented in Rust; no verbatim C++.
//!
//! Only active when included via `manta.h`. Declares `PbType`/`PbTypeVec`
//! (type names as written in Python signatures) and `PbClass`: name, parent
//! solver, hidden flag, per-instance mutex, the global instance registry,
//! and the plugin prepare/finalize/error hooks. Method bodies live in
//! pclass.cpp; the field/accessor surface is declared here.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/pclass.h";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str =
    "written-partial: PyObject* cross-link, Pb::canConvert/createPy registry calls and QMutex (Qt) unported; parent/solver modelled by id";

use std::sync::Mutex;

/// A type name as it appears in a generated Python signature, e.g.
/// `"float"`, `"manta.vec3"`, `"Grid<Real>"` (the template argument part is
/// `PbTypeVec`). `str()` (pclass.cpp) maps it to the C++ spelling.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct PbType {
    pub s: String,
}

impl PbType {
    pub fn new(s: impl Into<String>) -> Self {
        Self { s: s.into() }
    }
    /// C++ spelling: `float` becomes `Real`, `manta.vec3` becomes `Vec3`,
    /// everything else passes through unchanged.
    pub fn str(&self) -> &str {
        match self.s.as_str() {
            "float" => "Real",
            "manta.vec3" => "Vec3",
            other => other,
        }
    }
}

/// Template argument list of a `PbType`, rendered `<A,B,C>` (empty list
/// renders as the empty string).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PbTypeVec {
    pub t: Vec<PbType>,
}

impl PbTypeVec {
    pub fn str(&self) -> String {
        if self.t.is_empty() {
            return String::new();
        }
        let inner: Vec<&str> = self.t.iter().map(|t| t.str()).collect();
        format!("<{}>", inner.join(","))
    }
}

/// Identity of a `FluidSolver` parent. The original holds a raw pointer;
/// an id keeps this port free of unsafe while preserving "which solver do
/// I belong to" and the null-parent check.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SolverId(pub u64);

/// Base class for all classes exposed to Python.
pub struct PbClass {
    mutex: Mutex<()>,
    parent: Option<SolverId>,
    /// Whether a Python object is cross-linked (`mPyObject != nullptr`).
    has_py_object: bool,
    name: String,
    hidden: bool,
    /// Class name this instance converts to, plus its bases, for
    /// `canConvertTo` (the original asks the registry via the PyObject).
    convertible_to: Vec<String>,
}

impl PbClass {
    pub fn new(parent: Option<SolverId>, name: impl Into<String>) -> Self {
        Self {
            mutex: Mutex::new(()),
            parent,
            has_py_object: false,
            name: name.into(),
            hidden: false,
            convertible_to: Vec::new(),
        }
    }

    /// Copy construction in the original drops the PyObject link, resets
    /// the name to `"_unnamed"` and un-hides the copy, keeping the parent.
    pub fn copy_of(other: &PbClass) -> Self {
        Self::new(other.parent, "_unnamed")
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn has_py_object(&self) -> bool {
        self.has_py_object
    }
    pub fn get_parent(&self) -> Option<SolverId> {
        self.parent
    }
    pub fn set_parent(&mut self, v: Option<SolverId>) {
        self.parent = v;
    }
    /// Error if no parent solver was given (message as in the original).
    pub fn check_parent(&self) -> Result<(), String> {
        if self.parent.is_none() {
            Err(format!(
                "New class {}: no parent given -- specify using parent=xxx !",
                self.name))
        } else {
            Ok(())
        }
    }

    /// Hidden flag for GUI / debug output.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }
    pub fn set_hidden(&mut self, v: bool) {
        self.hidden = v;
    }

    /// Per-instance lock. The original `lock()`/`unlock()` pair maps to a
    /// guard in Rust; `try_lock` keeps the original's boolean shape.
    pub fn lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.mutex.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn try_lock(&self) -> Option<std::sync::MutexGuard<'_, ()>> {
        self.mutex.try_lock().ok()
    }

    pub fn set_convertible_to(&mut self, names: Vec<String>) {
        self.convertible_to = names;
    }
    pub fn can_convert_to(&self, classname: &str) -> bool {
        self.has_py_object && self.convertible_to.iter().any(|c| c == classname)
    }

    /// Cross-link with a Python object (`registerObject` also appends to
    /// the instance registry and adopts a `name=` argument; that part is
    /// in pclass.cpp).
    pub fn link_py_object(&mut self) {
        self.has_py_object = true;
    }
}

/// Signatures of the plugin hooks declared here and defined in pclass.cpp:
/// timing/GUI bookends around every generated plugin call, and error
/// reporting into the Python exception state.
pub trait PluginHooks {
    fn pb_prepare_plugin(&mut self, parent: Option<SolverId>, name: &str, do_time: bool);
    fn pb_finalize_plugin(&mut self, parent: Option<SolverId>, name: &str, do_time: bool);
    fn pb_set_error(&mut self, fn_name: &str, ex: &str);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_spellings() {
        assert_eq!(PbType::new("float").str(), "Real");
        assert_eq!(PbType::new("manta.vec3").str(), "Vec3");
        assert_eq!(PbType::new("Grid").str(), "Grid");
        let v = PbTypeVec { t: vec![PbType::new("float"), PbType::new("manta.vec3")] };
        assert_eq!(v.str(), "<Real,Vec3>");
        assert_eq!(PbTypeVec::default().str(), "");
    }
    #[test]
    fn class_basics() {
        let mut c = PbClass::new(None, "grid");
        assert!(c.check_parent().is_err());
        c.set_parent(Some(SolverId(1)));
        assert!(c.check_parent().is_ok());
        c.set_hidden(true);
        assert!(c.is_hidden());
        let copy = PbClass::copy_of(&c);
        assert_eq!(copy.get_name(), "_unnamed");
        assert!(!copy.is_hidden());
        assert!(!copy.has_py_object());
        let _g = c.lock();
        assert!(c.try_lock().is_none());
    }
}
