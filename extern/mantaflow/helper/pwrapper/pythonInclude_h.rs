//! Python/NumPy include configuration
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Original Blender path: `extern/mantaflow/helper/pwrapper/pythonInclude.h` (48 lines). Reimplemented in Rust; no verbatim C++.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/pythonInclude.h";
pub const ORIGINAL_LINES: u32 = 48;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PythonIncludeConfig{pub windows:bool,pub debug:bool,pub debug_python_with_release:bool,pub numpy:bool}
impl PythonIncludeConfig{
 pub fn current()->Self{Self{windows:cfg!(windows),debug:cfg!(debug_assertions),debug_python_with_release:false,numpy:false}}
 pub fn undef_debug_before_include(&self)->bool{self.debug&&self.debug_python_with_release}
 pub fn numpy_api_version(&self)->Option<&'static str>{if self.numpy{Some("NPY_1_7_API_VERSION")}else{None}}
 pub fn headers(&self)->Vec<&'static str>{let mut v=vec![];if self.windows{v.extend(["string","vector","iostream"]);}v.push("Python.h");if self.numpy{v.push("numpy/arrayobject.h");}v}
}
pub const NPY_NO_DEPRECATED_API:bool=true;
#[cfg(test)]mod tests{use super::*;#[test]fn cfg(){let c=PythonIncludeConfig{windows:true,debug:true,debug_python_with_release:true,numpy:true};assert!(c.undef_debug_before_include());assert_eq!(c.headers().len(),5);}}
