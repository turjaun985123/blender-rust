//! Rust port of upstream Blender file `source/blender/blenlib/BLI_set_algorithms.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_set_algorithms.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 86;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Set algebra over hash sets (upstream `blender::set`).
use std::collections::HashSet;
use std::hash::Hash;

/// Intersection as a new set, iterating the smaller operand.
pub fn intersect<T: Eq + Hash + Clone>(a: &HashSet<T>, b: &HashSet<T>) -> HashSet<T> {
    if a.len() > b.len() { return intersect(b, a); }
    a.iter().filter(|item| b.contains(item)).cloned().collect()
}
/// Remove from `a` everything not in `b`.
pub fn intersect_inplace<T: Eq + Hash + Clone>(a: &mut HashSet<T>, b: &HashSet<T>) {
    if a.len() > b.len() * 2 + 10 {
        *a = intersect(b, a);
        return;
    }
    a.retain(|item| b.contains(item));
}
/// Add all keys from `b` to `a`.
pub fn union_inplace<T: Eq + Hash + Clone>(a: &mut HashSet<T>, b: &HashSet<T>) {
    a.extend(b.iter().cloned());
}
/// Union as a new set, copying the larger operand first.
pub fn union_new<T: Eq + Hash + Clone>(a: &HashSet<T>, b: &HashSet<T>) -> HashSet<T> {
    if b.len() > a.len() { return union_new(b, a); }
    let mut out = a.clone();
    union_inplace(&mut out, b);
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn algebra() {
        let a: HashSet<i32> = [1, 2, 3].into_iter().collect();
        let b: HashSet<i32> = [2, 3, 4].into_iter().collect();
        assert_eq!(intersect(&a, &b), [2, 3].into_iter().collect());
        assert_eq!(union_new(&a, &b).len(), 4);
        let mut c = a.clone(); intersect_inplace(&mut c, &b);
        assert_eq!(c.len(), 2);
    }
}
