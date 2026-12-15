//! Rust equivalent of upstream `intern/cycles/util/list.h` (write-only conversion).
pub const ORIGINAL_PATH: &str = "intern/cycles/util/list.h";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

use std::collections::LinkedList;
pub type List<T>=LinkedList<T>;
#[cfg(test)] mod tests{use super::*;
 #[test] fn alias_works(){let mut l:List<i32>=List::new();l.push_back(1);l.push_front(0);
  assert_eq!(l.into_iter().collect::<Vec<_>>(),vec![0,1]);}}
