//! Rust port of upstream Blender file `source/blender/blenlib/BLI_function_ref.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_function_ref.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 165;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Non-owning reference to a callable with a fixed signature
//! (`FunctionRef<Ret(Params...)>`), cheap to copy and pass by value.
//! Rust lifetimes make the upstream dangling-reference hazard a compile
//! error instead of UB. Parameters are passed as a tuple type `Args`
//! (e.g. `FunctionRef<(i32, f32), bool>`); single-argument and nullary
//! aliases are provided. A falsy callable (null function pointer, empty
//! `std::function`) becomes an empty reference via [`FunctionRef::from_option`].

/// Non-owning callable reference; empty when constructed from `None`.
#[derive(Clone, Copy)]
pub struct FunctionRef<'a, Args, Ret> {
    callback: Option<&'a dyn Fn(Args) -> Ret>,
}

impl<'a, Args, Ret> FunctionRef<'a, Args, Ret> {
    pub fn new<F: Fn(Args) -> Ret>(callable: &'a F) -> Self {
        Self { callback: Some(callable) }
    }
    pub fn from_dyn(callable: &'a dyn Fn(Args) -> Ret) -> Self {
        Self { callback: Some(callable) }
    }
    /// Empty reference (`FunctionRef()` / `nullptr`).
    pub fn null() -> Self {
        Self { callback: None }
    }
    /// Falsy callables become empty references, as upstream.
    pub fn from_option<F: Fn(Args) -> Ret>(callable: Option<&'a F>) -> Self {
        Self { callback: callable.map(|c| c as &dyn Fn(Args) -> Ret) }
    }
    pub fn is_some(&self) -> bool {
        self.callback.is_some()
    }
    pub fn is_empty(&self) -> bool {
        self.callback.is_none()
    }
    /// Call the referenced function. Panics when empty (upstream asserts).
    pub fn call(&self, args: Args) -> Ret {
        match self.callback {
            Some(f) => f(args),
            None => panic!("FunctionRef called while empty"),
        }
    }
    pub fn try_call(&self, args: Args) -> Option<Ret> {
        self.callback.map(|f| f(args))
    }
}

impl<'a, Args, Ret> Default for FunctionRef<'a, Args, Ret> {
    fn default() -> Self {
        Self::null()
    }
}

impl<'a, F, Args, Ret> From<&'a F> for FunctionRef<'a, Args, Ret>
where
    F: Fn(Args) -> Ret,
{
    fn from(callable: &'a F) -> Self {
        Self::new(callable)
    }
}

/// `FunctionRef<Ret()>`-style alias.
pub type FunctionRef0<'a, Ret> = FunctionRef<'a, (), Ret>;
/// `FunctionRef<Ret(Param)>`-style alias (argument passed as 1-tuple).
pub type FunctionRef1<'a, Param, Ret> = FunctionRef<'a, (Param,), Ret>;
/// `FunctionRef<Ret(P1, P2)>`-style alias.
pub type FunctionRef2<'a, P1, P2, Ret> = FunctionRef<'a, (P1, P2), Ret>;

impl<'a, Ret> FunctionRef<'a, (), Ret> {
    pub fn call0(&self) -> Ret {
        self.call(())
    }
}
impl<'a, Param, Ret> FunctionRef<'a, (Param,), Ret> {
    pub fn call1(&self, param: Param) -> Ret {
        self.call((param,))
    }
}
impl<'a, P1, P2, Ret> FunctionRef<'a, (P1, P2), Ret> {
    pub fn call2(&self, p1: P1, p2: P2) -> Ret {
        self.call((p1, p2))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn takes_callback(f: FunctionRef<'_, (i32, i32), i32>) -> i32 {
        if f.is_some() {
            f.call2(20, 22)
        } else {
            -1
        }
    }
    #[test]
    fn reference_and_null() {
        let add = |(a, b): (i32, i32)| a + b;
        assert_eq!(takes_callback(FunctionRef::new(&add)), 42);
        assert_eq!(takes_callback(FunctionRef::null()), -1);
        let none: Option<&fn((i32, i32)) -> i32> = None;
        assert!(FunctionRef::from_option(none).is_empty());
        let answer = |()| 42;
        let f: FunctionRef0<'_, i32> = FunctionRef::new(&answer);
        assert_eq!(f.call0(), 42);
        // Copyable, both copies call the same callable.
        let g = f;
        assert_eq!(g.call0(), 42);
    }
}
