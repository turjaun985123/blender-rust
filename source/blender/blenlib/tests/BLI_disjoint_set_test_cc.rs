//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_disjoint_set_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (DisjointSet union-find) below the
//! header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_disjoint_set_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

pub struct DisjointSet {
    parents: Vec<i32>,
}
impl DisjointSet {
    pub fn new(size: usize) -> Self {
        Self { parents: (0..size as i32).collect() }
    }
    pub fn find_root(&mut self, value: i32) -> i32 {
        let parent = self.parents[value as usize];
        if parent == value {
            return value;
        }
        let root = self.find_root(parent);
        self.parents[value as usize] = root;
        root
    }
    pub fn in_same_set(&mut self, a: i32, b: i32) -> bool {
        self.find_root(a) == self.find_root(b)
    }
    pub fn join(&mut self, a: i32, b: i32) {
        let root_a = self.find_root(a);
        let root_b = self.find_root(b);
        if root_a != root_b {
            self.parents[root_b as usize] = root_a;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let mut disjoint_set = DisjointSet::new(6);
        assert!(!disjoint_set.in_same_set(1, 2));
        assert!(!disjoint_set.in_same_set(5, 3));
        assert!(disjoint_set.in_same_set(2, 2));
        assert_eq!(disjoint_set.find_root(3), 3);

        disjoint_set.join(1, 2);

        assert!(disjoint_set.in_same_set(1, 2));
        assert!(!disjoint_set.in_same_set(0, 1));

        disjoint_set.join(3, 4);

        assert!(!disjoint_set.in_same_set(2, 3));
        assert!(disjoint_set.in_same_set(3, 4));

        disjoint_set.join(1, 4);

        assert!(disjoint_set.in_same_set(1, 4));
        assert!(disjoint_set.in_same_set(1, 3));
        assert!(disjoint_set.in_same_set(2, 4));
        assert!(!disjoint_set.in_same_set(0, 4));
    }
}
