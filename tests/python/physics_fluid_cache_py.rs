//! Fluid cache: a frame without liquid mesh cache must not reuse the previous frame.
pub const ORIGINAL_PATH: &str = "tests/python/physics_fluid_cache.py";
pub const ORIGINAL_LINES: u32 = 43;
pub const STATUS: &str = "written-partial: evaluated depsgraph mesh replaced by per-frame cache counts";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeshCounts { pub vertices: usize, pub edges: usize,
    pub polygons: usize }
pub fn mesh_counts(vertices: usize, edges: usize, polygons: usize) -> MeshCounts {
    MeshCounts { vertices, edges, polygons }
}
#[derive(Clone, Debug)]
pub struct FluidDomain { pub name: String, pub original: MeshCounts,
    pub cache: std::collections::BTreeMap<i32, MeshCounts> }
impl FluidDomain {
    /// Evaluated counts at a frame: cached liquid surface when present,
    /// otherwise the original mesh (never the previous frame's cache).
    pub fn evaluated_counts(&self, frame: i32) -> MeshCounts {
        self.cache.get(&frame).copied().unwrap_or(self.original)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_missing_mesh_cache_does_not_reuse_previous_frame() {
        let original = mesh_counts(8, 12, 6); // Cube domain
        let mut domain = FluidDomain { name: "Cube".into(), original,
            cache: Default::default() };
        // Frame 1 has a cached liquid surface.
        domain.cache.insert(1, mesh_counts(120, 240, 118));
        let cached_counts = domain.evaluated_counts(1);
        assert_ne!(cached_counts, original);
        // Frame 2 intentionally has no liquid mesh cache.
        let missing_cache_counts = domain.evaluated_counts(2);
        assert_eq!(missing_cache_counts, original);
    }
}
