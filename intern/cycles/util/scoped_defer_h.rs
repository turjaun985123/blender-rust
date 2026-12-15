//! Rust conversion of upstream Blender file `intern/cycles/util/scoped_defer.h`.
//!
//! Upstream commit: 7d892b4e. Self-contained equivalent with local
//! stand-in types; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/scoped_defer.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Runs the closure on drop (scope exit), like the C++ RAII guard.
pub struct ScopedDefer<F:FnOnce()>{func:Option<F>}
impl<F:FnOnce()> ScopedDefer<F>{pub fn new(func:F)->Self{Self{func:Some(func)}}
 pub fn cancel(&mut self){self.func=None;}}
impl<F:FnOnce()> Drop for ScopedDefer<F>{fn drop(&mut self){if let Some(f)=self.func.take(){f();}}}
pub fn make_scoped_defer<F:FnOnce()>(func:F)->ScopedDefer<F>{ScopedDefer::new(func)}
macro_rules! scoped_defer{($body:expr)=>{let _scoped_defer=make_scoped_defer(||$body);};}
#[cfg(test)] mod tests{use super::*;use std::cell::Cell;
 #[test] fn t(){let c=Cell::new(0);{let _d=make_scoped_defer(||c.set(1));}assert_eq!(c.get(),1);}}
