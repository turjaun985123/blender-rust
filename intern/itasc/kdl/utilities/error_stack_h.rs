//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/error_stack.h`.
//! Upstream commit: 7d892b4e. IOTrace stack declarations.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/error_stack.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 69;
/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::cell::RefCell;
thread_local! {
    pub static ERROR_STACK: RefCell<Vec<String>> = RefCell::new(Vec::new());
}
pub fn io_trace(description: &str) {
    ERROR_STACK.with(|s| s.borrow_mut().push(description.to_string())); }
pub fn io_trace_pop() {
    ERROR_STACK.with(|s| { s.borrow_mut().pop(); }); }
pub fn io_trace_output() -> String {
    let mut out = String::new();
    ERROR_STACK.with(|s| {
        let mut stack = s.borrow_mut();
        while let Some(top) = stack.pop() {
            out += &top;
            out += "\n";
        } });
    out }
pub fn io_trace_pop_str(size: usize) -> Option<String> {
    ERROR_STACK.with(|s| {
        s.borrow_mut().pop().map(|top| top.chars().take(size).collect()) }) }
