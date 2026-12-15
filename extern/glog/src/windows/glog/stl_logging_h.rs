//! Rust port of upstream `extern/glog/src/windows/glog/stl_logging.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/windows/glog/stl_logging.h";
pub const ORIGINAL_LINES: u32 = 224;
pub const STATUS: &str = "written-partial: unported C body: ostream operator<< overloads for STL containers/pairs";

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
/// PrintSequence: "[a, b, c]" upstream container formatting.
pub fn print_sequence<T: Debug>(items: &[T]) -> String {
    let inner: Vec<String> = items.iter().map(|i| format!("{i:?}")).collect();
    format!("[{}]", inner.join(", "))
}
pub fn print_pair<K: Debug, V: Debug>(pair: &(K, V)) -> String {
    format!("({:?}, {:?})", pair.0, pair.1)
}
pub fn print_map<K: Debug, V: Debug>(map: &BTreeMap<K, V>) -> String {
    let inner: Vec<String> = map.iter().map(|(k, v)| format!("{k:?}: {v:?}")).collect();
    format!("{{{}}}", inner.join(", "))
}
pub fn print_set<T: Debug>(set: &BTreeSet<T>) -> String {
    let inner: Vec<String> = set.iter().map(|i| format!("{i:?}")).collect();
    format!("{{{}}}", inner.join(", "))
}
pub fn print_optional<T: Debug>(v: &Option<T>) -> String {
    match v { Some(x) => format!("{x:?}"), None => "(null)".into() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn containers() {
        assert_eq!(print_sequence(&[1, 2, 3]), "[1, 2, 3]");
        assert_eq!(print_sequence::<i32>(&[]), "[]");
        assert_eq!(print_pair(&("a", 1)), "(\"a\", 1)");
        let mut m = BTreeMap::new(); m.insert("k", 1);
        assert_eq!(print_map(&m), "{\"k\": 1}");
    }
}
