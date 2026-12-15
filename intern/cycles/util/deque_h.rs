//! Rust port of upstream Blender file `intern/cycles/util/deque.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/deque.h";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

//! Upstream re-exports std::deque; Rust's VecDeque is the direct analogue.
pub use std::collections::VecDeque as Deque;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ends() {
        let mut d: Deque<i32> = Deque::new();
        d.push_back(2); d.push_front(1); d.push_back(3);
        assert_eq!(d.pop_front(), Some(1));
        assert_eq!(d.pop_back(), Some(3));
    }
}
