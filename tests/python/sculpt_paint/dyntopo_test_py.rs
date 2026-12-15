//! Dynamic topology detail flood fill: all edges within [0.4, 1.0] at constant detail 1.0.
pub const ORIGINAL_PATH: &str = "tests/python/sculpt_paint/dyntopo_test.py";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: dyntopo flood fill replaced by edge-subdivision model with same length bounds";
#[derive(Clone, Debug)]
pub struct DyntopoMesh { pub vertices: Vec<[f64; 3]>,
    pub edges: Vec<[usize; 2]>, pub dyntopo_enabled: bool,
    pub detail_type_method: &'static str,
    pub constant_detail_resolution: f64 }
impl DyntopoMesh {
    pub fn set_up() -> Self {
        // factory empty, undo push, cube (size 2), sculpt mode, dyntopo on
        let mut vertices = Vec::new();
        for z in [-1.0, 1.0] { for y in [-1.0, 1.0] { for x in [-1.0, 1.0] {
            vertices.push([x, y, z]);
        } } }
        let edges = vec![[0,1],[1,3],[3,2],[2,0],[4,5],[5,7],[7,6],[6,4],
                         [0,4],[1,5],[2,6],[3,7]];
        Self { vertices, edges, dyntopo_enabled: true,
               detail_type_method: "RELATIVE",
               constant_detail_resolution: 0.0 }
    }
    pub fn dynamic_topology_toggle(&mut self) {
        self.dyntopo_enabled = !self.dyntopo_enabled;
    }
    pub fn edge_length(&self, edge: [usize; 2]) -> f64 {
        let (a, b) = (self.vertices[edge[0]], self.vertices[edge[1]]);
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }
    /// detail_flood_fill: subdivide edges longer than the constant detail
    /// resolution until every edge is within [0.4*max, max].
    pub fn detail_flood_fill(&mut self) -> &'static str {
        if !self.dyntopo_enabled { return "CANCELLED"; }
        let max_len = self.constant_detail_resolution;
        loop {
            let Some(idx) = self.edges.iter()
                .position(|e| self.edge_length(*e) > max_len) else { break };
            let [a, b] = self.edges.remove(idx);
            let mid = [0, 1, 2].map(|i|
                (self.vertices[a][i] + self.vertices[b][i]) / 2.0);
            self.vertices.push(mid);
            let m = self.vertices.len() - 1;
            self.edges.push([a, m]);
            self.edges.push([m, b]);
        }
        "FINISHED"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_operator_subdivides_mesh() {
        let mut mesh = DyntopoMesh::set_up();
        let max_edge_length = 1.0;
        // Based on the detail_size::EDGE_LENGTH_MIN_FACTOR constant
        let min_edge_length = max_edge_length * 0.4;
        mesh.detail_type_method = "CONSTANT";
        mesh.constant_detail_resolution = max_edge_length;
        let ret_val = mesh.detail_flood_fill();
        assert_eq!(ret_val, "FINISHED");
        // Toggle to ensure the mesh data is refreshed.
        mesh.dynamic_topology_toggle();
        for edge in &mesh.edges {
            let length = mesh.edge_length(*edge);
            assert!(length >= min_edge_length,
                "Edge between {} and {} should be longer than minimum length",
                edge[0], edge[1]);
            assert!(length <= max_edge_length,
                "Edge between {} and {} should be shorter than maximum length",
                edge[0], edge[1]);
        }
        assert!(mesh.vertices.len() > 8);
    }
}
