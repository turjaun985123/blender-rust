//! Rust port of `extern/gtest/src/gtest_main.cc`.
//! Third-party license: BSD-3-Clause (Copyright 2006, Google Inc.).
//! Platform entry points (Arduino setup/loop, QuRT main) collapse to the
//! same init-then-run sequence; the runner is injected so this file stays
//! self-contained instead of linking the gtest core port.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "extern/gtest/src/gtest_main.cc";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform { Normal, Arduino, Qurt }
pub const PLATFORM: Platform = Platform::Normal;

/// InitGoogleTest + RUN_ALL_TESTS, returning the runner's exit code.
/// `init` receives mutable argv (gtest strips its own flags from it).
pub fn run_main<I, R>(args: &mut Vec<String>, mut init: I, mut run_all: R) -> i32
where
    I: FnMut(&mut Vec<String>),
    R: FnMut() -> i32,
{
    println!("Running main() from {}", ORIGINAL_PATH);
    init(args);
    run_all()
}
/// Arduino-like platforms: setup() initializes, loop() runs (repeatedly).
pub fn setup<I: FnMut(&mut Vec<String>)>(args: &mut Vec<String>, init: I) {
    let mut init = init;
    init(args);
}
pub fn loop_once<R: FnMut() -> i32>(run_all: R) -> i32 {
    let mut run_all = run_all;
    run_all()
}
/// QuRT: argc/argv unusable, so init sees an empty argument list.
pub fn main_qurt<I, R>(init: I, run_all: R) -> i32
where
    I: FnMut(&mut Vec<String>),
    R: FnMut() -> i32,
{
    run_main(&mut Vec::new(), init, run_all)
}
/// Normal entry: argv[0] is the program name, as in C.
pub fn main_with_args<I, R>(argv: Vec<String>, init: I, run_all: R) -> i32
where
    I: FnMut(&mut Vec<String>),
    R: FnMut() -> i32,
{
    let mut args = argv;
    run_main(&mut args, init, run_all)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_points() {
        let mut args = vec!["prog".to_string(), "--gtest_filter=X".to_string()];
        let code = run_main(&mut args, |a| { a.retain(|s| !s.starts_with("--gtest")); }, || 0);
        assert_eq!(code, 0);
        assert_eq!(args, vec!["prog".to_string()]);
        assert_eq!(main_qurt(|a| assert!(a.is_empty()), || 1), 1);
        assert_eq!(loop_once(|| 42), 42);
    }
}
