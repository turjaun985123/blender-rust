//! Port of upstream Blender file `extern/gmock/include/gmock/internal/gmock-port.h` (vendored GoogleTest/GoogleMock).
//! Third-party license: BSD-3-Clause (Google LLC) — see upstream LICENSE.
//! Upstream commit: 7d892b4e. Original 139 lines.
//! Self-contained; not yet module-wired. No verbatim C++ copied.

pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/internal/gmock-port.h";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written-partial: C++ compiler feature-detection macros and MSVC warning pragmas not ported";

pub const GMOCK_HAS_POSIX_RE: bool = cfg!(unix);
pub const GMOCK_HAS_STD_WSTRING: bool = true;
pub const GMOCK_HAS_RTTI: bool = true;
pub const GMOCK_HAS_EXCEPTIONS: bool = true;
pub const GMOCK_HAS_STREAM_REDIRECTION: bool = true;
pub const GMOCK_HAS_CLONE: bool = cfg!(target_os="linux");
pub const GMOCK_HAS_PTHREAD: bool = cfg!(unix);
pub const GMOCK_HAS_TR1_TUPLE: bool = false; // superseded by std::tuple / Rust tuples
pub const GMOCK_HAS_STD_TUPLE: bool = true;
pub const GMOCK_HAS_VARIADIC_TEMPLATES: bool = true;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum CompilerFamily { Gcc, Clang, Msvc, Unknown }
pub const fn compiler_family() -> CompilerFamily { CompilerFamily::Unknown } // rustc, no C++ compiler
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub struct Portability { pub posix_re:bool, pub pthread:bool, pub clone:bool, pub exceptions:bool }
impl Portability { pub const fn current()->Self{Self{posix_re:GMOCK_HAS_POSIX_RE,pthread:GMOCK_HAS_PTHREAD,clone:GMOCK_HAS_CLONE,exceptions:true}}
 pub fn death_test_supported(&self)->bool{self.clone||self.pthread} }
pub fn is_nice_mock_default() -> bool { false }
pub fn thread_local_supported() -> bool { true }
/// GMOCK_API_ / GTEST_API_ export decoration: no-op in Rust (visibility is `pub`).
pub const GMOCK_API_EXPORT: &str = "";
pub fn suppress_unused<T>(_v:&T){}
#[cfg(test)] mod tests{use super::*;#[test]fn port(){assert!(Portability::current().exceptions);assert!(thread_local_supported());}}
