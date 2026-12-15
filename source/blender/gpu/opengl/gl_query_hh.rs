//! Rust mirror of `source/blender/gpu/opengl/gl_query.hh`.
//! Self-contained; not module-wired. Written, not run (write-only program).
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_query.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_SAMPLES_PASSED: GlEnum = 0x8914;
pub const GL_ANY_SAMPLES_PASSED: GlEnum = 0x8C2F;
pub const GL_QUERY_RESULT: GlEnum = 0x8866;
/// Inline capacity of the query-id vector (`QUERY_MIN_LEN`, gpu_query.hh).
pub const QUERY_MIN_LEN: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuQueryType {
    #[default]
    Occlusion,
}

/// Mirror of `to_gl(GPUQueryType)`: only occlusion exists; upstream asserts
/// on anything else and still returns `GL_SAMPLES_PASSED` (a TODO notes
/// `GL_ANY_SAMPLES_PASSED` as a possible cheaper alternative).
pub fn to_gl(query_type: GpuQueryType) -> GlEnum {
    match query_type {
        GpuQueryType::Occlusion => GL_SAMPLES_PASSED,
    }
}

/// Declaration mirror of `GLQueryPool`: the fields and the operation
/// surface. Behaviour lives in the `.cc` mirror; GL calls are recorded
/// there as actions.
#[derive(Clone, Debug, Default)]
pub struct GlQueryPoolDecl {
    /// Query object handles (`query_ids_`).
    pub query_ids: Vec<GlUint>,
    pub query_type: GpuQueryType,
    pub gl_type: GlEnum,
    /// Queries issued since init; equals the number of ids in use.
    pub query_issued: u32,
    /// Can only be initialized once.
    pub initialized: bool,
}
impl GlQueryPoolDecl {
    pub fn new() -> Self {
        Self { query_ids: Vec::with_capacity(QUERY_MIN_LEN), ..Self::default() }
    }
    pub fn capacity(&self) -> usize { self.query_ids.capacity() }
    pub fn is_initialized(&self) -> bool { self.initialized }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn occlusion_maps_to_samples_passed() {
        assert_eq!(to_gl(GpuQueryType::Occlusion), 0x8914);
        let pool = GlQueryPoolDecl::new();
        assert!(pool.capacity() >= QUERY_MIN_LEN);
        assert!(!pool.is_initialized());
    }
}
