//! Forwards to the generated Mantaflow Python module initializer.
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/manta_python_API.cpp";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written-partial: actual CPython Pb::PyInit_manta_main module creation omitted; returns named stand-in";

#[derive(Clone, Debug, PartialEq, Eq)] pub struct PyObject { pub module_name: &'static str }
pub const PY_INIT_FUNCTION: &str = "Pb::PyInit_manta_main";
pub fn manta_init_python() -> Option<PyObject> { Some(PyObject{module_name:"manta_main"}) }
#[cfg(test)] mod tests { use super::*; #[test] fn t(){ assert_eq!(manta_init_python().unwrap().module_name,"manta_main"); } }
