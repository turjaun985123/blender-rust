//! Flood-fill traversal over mesh, grids and BMesh stand-ins.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_flood_fill.cc";
pub const ORIGINAL_LINES: u32 = 204;
pub const STATUS: &str = "written-partial: SubdivCCG coord adjacency, BMesh edge loops and PBVH fake-neighbor generation replaced by adjacency lists";
use std::collections::VecDeque;
pub const FAKE_NEIGHBOR_NONE: i32 = -1;
#[derive(Clone, Debug)]
pub struct FillData {
    pub queue: VecDeque<i32>,
    pub visited_verts: Vec<bool>,
    pub fake_neighbors: Vec<i32>,
}
impl FillData {
    pub fn new(size: usize) -> Self {
        Self { queue: VecDeque::new(), visited_verts: vec![false; size], fake_neighbors: Vec::new() }
    }
    pub fn with_fake_neighbors(size: usize, fake_neighbors: Vec<i32>) -> Self {
        assert!(fake_neighbors.is_empty() || fake_neighbors.len() == size);
        Self { queue: VecDeque::new(), visited_verts: vec![false; size], fake_neighbors }
    }
    pub fn add_initial(&mut self, vertex: i32) {
        if vertex >= 0 && (vertex as usize) < self.visited_verts.len()
            && !self.visited_verts[vertex as usize] {
            self.visited_verts[vertex as usize] = true;
            self.queue.push_back(vertex);
        }
    }
    pub fn add_initial_span(&mut self, verts: &[i32]) {
        for &v in verts { self.add_initial(v); }
    }
    pub fn add_and_skip_initial(&mut self, vertex: i32) {
        if vertex >= 0 && (vertex as usize) < self.visited_verts.len() {
            self.visited_verts[vertex as usize] = true;
        }
    }
    fn fake_neighbor(&self, v: i32) -> Option<i32> {
        self.fake_neighbors.get(v as usize).copied()
            .filter(|&n| n != FAKE_NEIGHBOR_NONE)
    }
    /// BFS: `func(from, to)` returning false stops expansion across that edge.
    /// Neighbors come from `adjacency` (vert->verts for mesh/BMesh,
    /// coord-index->coord-index for grids) plus the fake neighbor, if any.
    pub fn execute(&mut self, adjacency: &[Vec<i32>],
        func: &mut dyn FnMut(i32, i32) -> bool) {
        while let Some(from) = self.queue.pop_front() {
            let mut neighbors: Vec<i32> = adjacency.get(from as usize).cloned().unwrap_or_default();
            if let Some(fake) = self.fake_neighbor(from) { neighbors.push(fake); }
            for to in neighbors {
                if to < 0 || (to as usize) >= self.visited_verts.len()
                    || self.visited_verts[to as usize] {
                    continue;
                }
                if func(from, to) {
                    self.visited_verts[to as usize] = true;
                    self.queue.push_back(to);
                }
            }
        }
    }
}
pub type FillDataMesh = FillData;
pub type FillDataGrids = FillData;
pub type FillDataBMesh = FillData;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bfs_respects_callback_and_fake_neighbor() {
        // Chain 0-1-2, isolated 3 reached only via fake neighbor of 2.
        let adj = vec![vec![1], vec![0, 2], vec![1], vec![]];
        let mut d = FillDataMesh::with_fake_neighbors(4, vec![-1, -1, 3, -1]);
        d.add_initial(0);
        d.execute(&adj, &mut |_, _| true);
        assert!(d.visited_verts.iter().all(|v| *v));
        let mut d2 = FillDataMesh::new(4);
        d2.add_initial(0);
        d2.execute(&adj, &mut |_, to| to != 2);
        assert!(d2.visited_verts[1] && !d2.visited_verts[2]);
    }
}
