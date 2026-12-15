// Rust port of upstream Blender file `source/blender/blenlib/BLI_assert.hh` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_assert.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 100;
/// Conversion status of this file.
pub const STATUS: &str = "written";


// Assertion macros. Debug builds print position (and backtrace hook)
// then abort only when `with_assert_abort` behaviour is requested via
// `BLI_ASSERT_ABORT` env at run time; release builds are no-ops,
// matching upstream `NDEBUG` / `WITH_ASSERT_ABORT` semantics loosely.

pub fn bli_assert_print_pos(file: &str, line: u32, function: &str, id: &str) {
    eprintln!("BLI_assert failed: {file}:{line}, {function}(), at '{id}'");
}
pub fn bli_assert_print_extra(text: &str) {
    eprintln!("  {text}");
}
pub fn bli_assert_unreachable_print(file: &str, line: u32, function: &str) {
    eprintln!("Code marked as unreachable has been executed. Please report this as a bug.");
    eprintln!("Error found at {file}:{line} in {function}.");
}
pub fn bli_assert_print_backtrace() {
    #[cfg(debug_assertions)]
    eprintln!("{:?}", std::backtrace::Backtrace::force_capture());
}
pub fn bli_assert_abort() -> ! {
    std::process::abort()
}
fn abort_requested() -> bool {
    std::env::var_os("BLI_ASSERT_ABORT").is_some()
}

/// Failure handler used by the macros; not called directly.
pub fn bli_assert_failed(file: &str, line: u32, id: &str, extra: Option<&str>) {
    bli_assert_print_backtrace();
    bli_assert_print_pos(file, line, "<fn>", id);
    if let Some(msg) = extra {
        bli_assert_print_extra(msg);
    }
    if abort_requested() {
        bli_assert_abort();
    }
}

// Coupling: the macro expansions below refer to
// `$crate::bli_assert_hh::...`, i.e. they assume this file is mounted
// as module `bli_assert_hh` at the root of the invoking crate (as in
// the blenlib check crate, `crates/blenlib/src/lib.rs`).
// `#[macro_export]` puts the macros themselves at the crate root, but
// the handler functions live in this module, not at the root. If the
// mount point is renamed, update these paths to match.
#[macro_export]
macro_rules! bli_assert {
    ($a:expr) => {{
        #[cfg(debug_assertions)]
        if !($a) {
            $crate::bli_assert_hh::bli_assert_failed(file!(), line!(), stringify!($a), None);
        }
    }};
}
#[macro_export]
macro_rules! bli_assert_msg {
    ($a:expr, $msg:expr) => {{
        #[cfg(debug_assertions)]
        if !($a) {
            $crate::bli_assert_hh::bli_assert_failed(file!(), line!(), stringify!($a), Some($msg));
        }
    }};
}
#[macro_export]
macro_rules! bli_static_assert {
    ($a:expr, $msg:expr) => {
        const _: () = assert!($a, $msg);
    };
}
#[macro_export]
macro_rules! bli_static_assert_align {
    ($t:ty, $align:expr) => {
        const _: () = assert!(
            core::mem::size_of::<$t>() % ($align) == 0,
            "Structure must be strictly aligned"
        );
    };
}
#[macro_export]
macro_rules! bli_assert_unreachable {
    () => {{
        $crate::bli_assert_hh::bli_assert_unreachable_print(file!(), line!(), "<fn>");
        $crate::bli_assert_msg!(false, "This line of code is marked to be unreachable.");
    }};
}
/// Compile-time unreachable (upstream `BLI_assert_unreachable_static`).
#[macro_export]
macro_rules! bli_assert_unreachable_static {
    () => {
        const _: () = assert!(false, "Unreachable code path reached at compile-time!");
    };
}
pub const fn bli_always_false<T>() -> bool { false }

#[cfg(test)]
mod tests {
    #[test]
    fn passing_asserts_are_quiet() {
        crate::bli_assert!(1 + 1 == 2);
        crate::bli_assert_msg!(true, "unused");
        crate::bli_static_assert!(true, "ok");
        crate::bli_static_assert_align!(u64, 8);
    }
}
