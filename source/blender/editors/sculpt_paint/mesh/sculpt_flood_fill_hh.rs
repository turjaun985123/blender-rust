//! Flood-fill traversal data declarations (header).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_flood_fill.hh";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written";
use std::collections::VecDeque;
/// Shared queue/visited/fake-neighbor state for the three geometry kinds.
/// `fake_neighbors[i] == -1` (FAKE_NEIGHBOR_NONE) means no fake neighbor.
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
    /// Mark visited without queueing (initial vert excluded from callback).
    pub fn add_and_skip_initial(&mut self, vertex: i32) {
        if vertex >= 0 && (vertex as usize) < self.visited_verts.len() {
            self.visited_verts[vertex as usize] = true;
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
    fn queue_and_skip() {
        let mut d = FillDataMesh::new(4);
        d.add_initial_span(&[0, 0, 2]);
        d.add_and_skip_initial(3);
        assert_eq!(d.queue.len(), 2);
        assert!(d.visited_verts[3]);
    }
}
