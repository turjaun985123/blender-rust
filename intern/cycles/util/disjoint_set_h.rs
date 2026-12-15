//! Rust port of upstream Blender file `intern/cycles/util/disjoint_set.h` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/disjoint_set.h";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

//! Union-find with path compression and union by rank, as upstream.
#[derive(Clone, Debug)]
pub struct DisjointSet { parents: Vec<usize>, ranks: Vec<usize> }
impl DisjointSet {
    pub fn new(size: usize) -> Self {
        Self { parents: (0..size).collect(), ranks: vec![0; size] }
    }
    pub fn len(&self) -> usize { self.parents.len() }
    pub fn is_empty(&self) -> bool { self.parents.is_empty() }
    pub fn find(&mut self, mut x: usize) -> usize {
        let mut root = x;
        while self.parents[root] != root { root = self.parents[root]; }
        while self.parents[x] != root {
            let parent = self.parents[x];
            self.parents[x] = root;
            x = parent;
        }
        root
    }
    pub fn join(&mut self, x: usize, y: usize) {
        let (mut xr, mut yr) = (self.find(x), self.find(y));
        if xr == yr { return; }
        if self.ranks[xr] < self.ranks[yr] { std::mem::swap(&mut xr, &mut yr); }
        self.parents[yr] = xr;
        if self.ranks[xr] == self.ranks[yr] { self.ranks[xr] += 1; }
    }
    pub fn connected(&mut self, x: usize, y: usize) -> bool { self.find(x) == self.find(y) }
    pub fn num_sets(&mut self) -> usize {
        (0..self.len()).filter(|&i| self.find(i) == i).count()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn unions() {
        let mut d = DisjointSet::new(5);
        d.join(0, 1); d.join(1, 2); d.join(3, 4);
        assert!(d.connected(0, 2));
        assert!(!d.connected(0, 3));
        assert_eq!(d.num_sets(), 2);
    }
}
