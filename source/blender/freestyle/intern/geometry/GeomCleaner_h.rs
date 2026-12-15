//! GeomCleaner.h: indexed-vertex cleaning declarations + IndexedVertex.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/GeomCleaner.h";
pub const ORIGINAL_LINES: u32 = 234;
pub const STATUS: &str = "written";
pub const MEM_TAGS: &[&str] = &["Freestyle:GeomCleaner", "Freestyle:IndexedVertex"];
pub const METHODS: &[&str] = &["SortIndexedVertexArray", "CompressIndexedVertexArray",
    "SortAndCompressIndexedVertexArray", "CleanIndexedVertexArray"];
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IndexedVertex { pub vector: [f32; 3], pub index: u32 }
impl IndexedVertex {
    pub fn new(vector: [f32; 3], index: u32) -> Self { Self { vector, index } }
    pub fn x(&self) -> f32 { self.vector[0] }
    pub fn y(&self) -> f32 { self.vector[1] }
    pub fn z(&self) -> f32 { self.vector[2] }
    pub fn set_vector(&mut self, v: [f32; 3]) { self.vector = v; }
    pub fn set_index(&mut self, i: u32) { self.index = i; }
    /// Lexicographic Vec3 order (x, then y, then z), NaN treated as equal-step.
    pub fn cmp_lex(&self, o: &IndexedVertex) -> std::cmp::Ordering {
        for i in 0..3 { match self.vector[i].partial_cmp(&o.vector[i]) {
            Some(std::cmp::Ordering::Equal) | None => continue,
            Some(ord) => return ord } }
        std::cmp::Ordering::Equal }
}
impl PartialOrd for IndexedVertex {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp_lex(o)) } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut a = IndexedVertex::new([1.0, 2.0, 3.0], 7);
        assert_eq!((a.x(), a.y(), a.z(), a.index), (1.0, 2.0, 3.0, 7));
        a.set_index(8); a.set_vector([0.0, 9.0, 0.0]);
        assert!(a < IndexedVertex::new([1.0, 0.0, 0.0], 0));
        assert_eq!(a.cmp_lex(&IndexedVertex::new([0.0, 9.0, 0.0], 99)),
                   std::cmp::Ordering::Equal);
        assert_eq!(METHODS.len(), 4); } }
