//! Rust port of upstream Blender file `source/blender/blenlib/BLI_utildefines_variadic.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_utildefines_variadic.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 36;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Variadic macro helpers. Rust `macro_rules` repetitions replace the
//! C preprocessor argument-counting trick; the count macro is kept for
//! callers that need an arity as an expression (upstream cap: 64 args).

/// Number of token-tree arguments, as a `usize` expression.
#[macro_export]
macro_rules! va_nargs_count {
    () => { 0usize };
    ($head:tt $(, $tail:tt)*) => { 1usize + $crate::va_nargs_count!($($tail),*) };
}

/// Dispatch to `$name` with the argument count appended is not expressible
/// in `macro_rules` (no identifier pasting); instead this forwards the
/// count as the first argument: `va_nargs_call_overload!(f, a, b)` is
/// `f!(2, a, b)`, and the callee matches on the literal count.
#[macro_export]
macro_rules! va_nargs_call_overload {
    ($name:ident $(, $arg:expr)*) => {
        $name!($crate::va_nargs_count!($($arg),*) $(, $arg)*)
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts() {
        assert_eq!(crate::va_nargs_count!(), 0);
        assert_eq!(crate::va_nargs_count!(a), 1);
        assert_eq!(crate::va_nargs_count!(a, b, c, d), 4);
    }
}
