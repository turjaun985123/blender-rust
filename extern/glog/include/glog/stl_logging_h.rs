//! glog stream output for STL-style containers.
//!
//! Third-party: BSD-3-Clause (Google Inc., see extern COPYING). Original C/C++ body not copied; this is an
//! independent Rust reimplementation of its public surface/behaviour.
//! Upstream Blender commit 7d892b4e; mirrors upstream layout 1:1.

pub const ORIGINAL_PATH: &str = "extern/glog/include/glog/stl_logging.h";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written";

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList, VecDeque};
use std::fmt::Debug;

/// PrintSequence: "{ a, b, c }" with ", " separators; empty is "{}".
pub fn print_sequence<T: Debug, I: IntoIterator<Item = T>>(items: I) -> String {
    let parts: Vec<String> = items.into_iter().map(|v| format!("{v:?}")).collect();
    if parts.is_empty() { "{}".into() } else { format!("{{ {} }}", parts.join(", ")) }
}
pub fn format_vec<T: Debug>(v: &[T]) -> String { print_sequence(v.iter()) }
pub fn format_slice<T: Debug>(v: &[T]) -> String { print_sequence(v.iter()) }
pub fn format_vec_deque<T: Debug>(v: &VecDeque<T>) -> String { print_sequence(v.iter()) }
pub fn format_linked_list<T: Debug>(v: &LinkedList<T>) -> String { print_sequence(v.iter()) }
pub fn format_btree_set<T: Debug>(v: &BTreeSet<T>) -> String { print_sequence(v.iter()) }
pub fn format_hash_set<T: Debug>(v: &HashSet<T>) -> String { print_sequence(v.iter()) }
/// Pair output: "(first, second)".
pub fn format_pair<A: Debug, B: Debug>(pair: &(A, B)) -> String {
    format!("({:?}, {:?})", pair.0, pair.1)
}
/// Map output via pair sequence, sorted for BTreeMap determinism.
pub fn format_btree_map<K: Debug, V: Debug>(m: &BTreeMap<K, V>) -> String {
    let parts: Vec<String> = m.iter().map(|(k, v)| format_pair(&(k, v))).collect();
    if parts.is_empty() { "{}".into() } else { format!("{{ {} }}", parts.join(", ")) }
}
pub fn format_hash_map<K: Debug, V: Debug>(m: &HashMap<K, V>) -> String {
    let mut parts: Vec<String> = m.iter().map(|(k, v)| format_pair(&(k, v))).collect();
    parts.sort();
    if parts.is_empty() { "{}".into() } else { format!("{{ {} }}", parts.join(", ")) }
}
/// Write a sequence to a writer (operator<< model).
pub fn write_sequence<T: Debug, W: std::fmt::Write>(out: &mut W, items: &[T]) -> std::fmt::Result {
    write!(out, "{}", format_vec(items))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequences() {
        assert_eq!(format_vec(&[1, 2, 3]), "{ 1, 2, 3 }");
        assert_eq!(format_vec::<i32>(&[]), "{}");
        assert_eq!(format_pair(&("a", 2)), "(\"a\", 2)");
    }
    #[test]
    fn maps_and_sets() {
        let m: BTreeMap<&str, i32> = [("b", 2), ("a", 1)].into_iter().collect();
        assert_eq!(format_btree_map(&m), "{ (\"a\", 1), (\"b\", 2) }");
        let s: BTreeSet<i32> = [3, 1].into_iter().collect();
        assert_eq!(format_btree_set(&s), "{ 1, 3 }");
    }
}
