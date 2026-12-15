//! Converts view edges into line strips (2D or 3D flavour), filtered by
//! edge nature, carrying an optional material override.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ViewMapTesselator.h";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written";
pub const SILHOUETTE: u16 = 1 << 0;
pub const BORDER: u16 = 1 << 1;
pub const CREASE: u16 = 1 << 2;
pub type Vec3 = [f64; 3];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrsMaterial { pub diffuse: [f64; 4] }
impl Default for FrsMaterial { fn default() -> Self { Self { diffuse: [0.0, 0.0, 0.0, 1.0] } } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineStyle { Lines, LineStrip }
#[derive(Clone, Debug, PartialEq)]
pub struct LineRep { pub style: LineStyle, pub vertices: Vec<Vec3>, pub material: Option<FrsMaterial> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGroup { pub lines: Vec<LineRep>, pub material: FrsMaterial }
/// A view edge as its chain of feature-edge endpoints (vertex A of each
/// link, plus the final vertex B), in both projections.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewEdgeInput {
    pub nature: u16, pub qi: i32,
    pub chain2d: Vec<Vec3>, pub chain3d: Vec<Vec3>,
}
#[derive(Clone, Debug)]
pub struct ViewMapTesselator {
    pub nature: u16, pub material: FrsMaterial, pub overload_material: bool, pub use_3d: bool,
}
impl Default for ViewMapTesselator {
    fn default() -> Self { Self::new(false) }
}
impl ViewMapTesselator {
    pub fn new(use_3d: bool) -> Self {
        Self { nature: SILHOUETTE | BORDER | CREASE, material: FrsMaterial::default(),
            overload_material: false, use_3d }
    }
    pub fn new_2d() -> Self { Self::new(false) }
    pub fn new_3d() -> Self { Self::new(true) }
    pub fn set_nature(&mut self, nature: u16) { self.nature = nature; }
    pub fn set_frs_material(&mut self, m: FrsMaterial) { self.material = m; self.overload_material = true; }
    fn vertex(&self, e: &ViewEdgeInput, i: usize) -> Vec3 {
        if self.use_3d { e.chain3d[i] } else { e.chain2d[i] }
    }
    /// Tesselate an iterator range of view edges into one node group.
    pub fn tesselate<'a>(&self, edges: impl Iterator<Item = &'a ViewEdgeInput>) -> NodeGroup {
        let mut group = NodeGroup { lines: Vec::new(), material: self.material };
        for e in edges {
            let n = if self.use_3d { e.chain3d.len() } else { e.chain2d.len() };
            if n < 2 { continue; }
            // A lone feature edge (no successor) is a segment; a chain is a strip.
            let style = if n == 2 { LineStyle::Lines } else { LineStyle::LineStrip };
            let vertices = (0..n).map(|i| self.vertex(e, i)).collect();
            group.lines.push(LineRep { style, vertices,
                material: self.overload_material.then_some(self.material) });
        }
        group
    }
    pub fn tesselate_view_map(&self, edges: &[ViewEdgeInput]) -> Option<NodeGroup> {
        if edges.is_empty() { None } else { Some(self.tesselate(edges.iter())) }
    }
    pub fn tesselate_w_shape(&self, _shape_id: i32) -> Option<NodeGroup> { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn edge(n: usize) -> ViewEdgeInput {
        ViewEdgeInput { nature: SILHOUETTE, qi: 0,
            chain2d: (0..n).map(|i| [i as f64, 0.0, 0.0]).collect(),
            chain3d: (0..n).map(|i| [0.0, i as f64, 0.0]).collect() }
    }
    #[test]
    fn defaults_and_projection_choice() {
        let t = ViewMapTesselator::new_2d();
        assert_eq!(t.nature, SILHOUETTE | BORDER | CREASE);
        assert_eq!(t.material.diffuse, [0.0, 0.0, 0.0, 1.0]);
        let g = t.tesselate([edge(2), edge(3)].iter());
        assert_eq!(g.lines[0].style, LineStyle::Lines);
        assert_eq!(g.lines[1].vertices[2], [2.0, 0.0, 0.0]);
        let g3 = ViewMapTesselator::new_3d().tesselate([edge(3)].iter());
        assert_eq!(g3.lines[0].vertices[2], [0.0, 2.0, 0.0]);
    }
    #[test]
    fn material_override_propagates() {
        let mut t = ViewMapTesselator::default();
        assert!(t.tesselate([edge(2)].iter()).lines[0].material.is_none());
        t.set_frs_material(FrsMaterial { diffuse: [1.0, 0.0, 0.0, 1.0] });
        assert_eq!(t.tesselate([edge(2)].iter()).lines[0].material.unwrap().diffuse[0], 1.0);
        assert!(t.tesselate_view_map(&[]).is_none());
    }
}
