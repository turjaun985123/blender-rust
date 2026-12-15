//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/error_stack.cpp`.
//! Upstream commit: 7d892b4e. Global error stack: push/pop/output/pop-to-buffer.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/error_stack.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;
/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::cell::RefCell;
thread_local! {
    static ERROR_STACK: RefCell<Vec<String>> = RefCell::new(Vec::new());
}
pub fn io_trace(description: &str) {
    ERROR_STACK.with(|s| s.borrow_mut().push(description.to_string())); }
pub fn io_trace_pop() {
    // Upstream pops unconditionally (UB on empty); we no-op instead.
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
/// Copies at most `size` chars of the top entry and pops it;
/// returns None (buffer untouched upstream) when empty.
pub fn io_trace_pop_str(size: usize) -> Option<String> {
    ERROR_STACK.with(|s| {
        s.borrow_mut().pop().map(|top| top.chars().take(size).collect()) }) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stack_lifo() {
        io_trace("first");
        io_trace("second");
        assert_eq!(io_trace_pop_str(100).as_deref(), Some("second"));
        assert_eq!(io_trace_output(), "first\n");
        assert_eq!(io_trace_pop_str(100), None);
    }
}
