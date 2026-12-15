//! Declaration of the Mantaflow Python module initializer.
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/extern/manta_python_API.h";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written";

/// Stand-in for CPython `PyObject*` (module object); no CPython linkage here.
#[derive(Clone, Debug, PartialEq, Eq)] pub struct PyObject { pub module_name: &'static str }
pub const MANTA_PYTHON_MODULE: &str = "manta_main";
/// Declaration corresponding to `PyObject *Manta_initPython(void)`.
pub trait MantaPythonApi { fn manta_init_python(&mut self) -> Option<PyObject>; }
#[cfg(test)] mod tests { use super::*; #[test] fn t(){ assert_eq!(MANTA_PYTHON_MODULE,"manta_main"); } }
