//! Rust mirror of `source/blender/gpu/opengl/gl_query.cc`.
//! GL calls are recorded as [`GlAction`]s over stand-in handles; the pool
//! growth / issuance logic is the upstream logic. Written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_query.cc";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str =
    "written-partial: real GL query objects/driver sync replaced by recorded actions and supplied results";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_SAMPLES_PASSED: GlEnum = 0x8914;
pub const GL_QUERY_RESULT: GlEnum = 0x8866;
pub const QUERY_MIN_LEN: usize = 16;
/// Growth chunk after the first allocation (upstream `QUERY_CHUNCK_LEN`).
pub const QUERY_CHUNK_LEN: usize = 256;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuQueryType { #[default] Occlusion }
pub fn to_gl(t: GpuQueryType) -> GlEnum {
    match t { GpuQueryType::Occlusion => GL_SAMPLES_PASSED }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    GenQueries { count: usize, first_id: GlUint },
    DeleteQueries { ids: Vec<GlUint> },
    BeginQuery { target: GlEnum, id: GlUint },
    EndQuery { target: GlEnum },
    GetQueryObjectUiv { id: GlUint, pname: GlEnum },
}

/// `GLQueryPool`: occlusion query pool with chunked id allocation.
#[derive(Clone, Debug)]
pub struct GlQueryPool {
    query_ids: Vec<GlUint>,
    query_type: GpuQueryType,
    gl_type: GlEnum,
    query_issued: u32,
    initialized: bool,
    next_id: GlUint,
    pub actions: Vec<GlAction>,
}
impl Default for GlQueryPool {
    fn default() -> Self {
        Self { query_ids: Vec::with_capacity(QUERY_MIN_LEN), query_type: GpuQueryType::Occlusion,
               gl_type: 0, query_issued: 0, initialized: false, next_id: 1, actions: Vec::new() }
    }
}
impl GlQueryPool {
    pub fn new() -> Self { Self::default() }

    /// `init`: once only.
    pub fn init(&mut self, query_type: GpuQueryType) {
        debug_assert!(!self.initialized);
        self.initialized = true;
        self.query_type = query_type;
        self.gl_type = to_gl(query_type);
        self.query_issued = 0;
    }

    /// `begin_query`: grow by the inline capacity first, then by
    /// `QUERY_CHUNK_LEN` chunks, until an unused id exists; then begin.
    pub fn begin_query(&mut self) {
        while (self.query_issued as usize) >= self.query_ids.len() {
            let prev_size = self.query_ids.len();
            let chunk_size = if prev_size == 0 { self.query_ids.capacity() } else { QUERY_CHUNK_LEN };
            let first_id = self.next_id;
            self.query_ids.resize(prev_size + chunk_size, 0);
            for slot in &mut self.query_ids[prev_size..] {
                *slot = self.next_id;
                self.next_id += 1;
            }
            self.actions.push(GlAction::GenQueries { count: chunk_size, first_id });
        }
        let id = self.query_ids[self.query_issued as usize];
        self.query_issued += 1;
        self.actions.push(GlAction::BeginQuery { target: self.gl_type, id });
    }

    pub fn end_query(&mut self) {
        self.actions.push(GlAction::EndQuery { target: self.gl_type });
    }

    /// `get_occlusion_result`: one sync-point read per issued query.
    /// `driver_results` stands in for the values `glGetQueryObjectuiv`
    /// would write; its length must equal the issued count.
    pub fn get_occlusion_result(&mut self, driver_results: &[u32], out: &mut [u32]) {
        debug_assert_eq!(out.len(), self.query_issued as usize);
        for i in 0..self.query_issued as usize {
            self.actions.push(GlAction::GetQueryObjectUiv {
                id: self.query_ids[i], pname: GL_QUERY_RESULT });
            out[i] = driver_results.get(i).copied().unwrap_or(0);
        }
    }

    /// Destructor: delete every generated id.
    pub fn destroy(&mut self) {
        if !self.query_ids.is_empty() {
            self.actions.push(GlAction::DeleteQueries { ids: self.query_ids.clone() });
            self.query_ids.clear();
        }
    }
    pub fn query_issued(&self) -> u32 { self.query_issued }
    pub fn allocated(&self) -> usize { self.query_ids.len() }
    pub fn gl_type(&self) -> GlEnum { self.gl_type }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chunked_growth_and_results() {
        let mut pool = GlQueryPool::new();
        pool.init(GpuQueryType::Occlusion);
        for _ in 0..QUERY_MIN_LEN { pool.begin_query(); pool.end_query(); }
        assert_eq!(pool.allocated(), QUERY_MIN_LEN);
        pool.begin_query(); // forces a 256 chunk
        assert_eq!(pool.allocated(), QUERY_MIN_LEN + QUERY_CHUNK_LEN);
        pool.end_query();
        let n = pool.query_issued() as usize;
        let driver: Vec<u32> = (0..n as u32).collect();
        let mut out = vec![0; n];
        pool.get_occlusion_result(&driver, &mut out);
        assert_eq!(out, driver);
        pool.destroy();
        assert!(matches!(pool.actions.last(), Some(GlAction::DeleteQueries { .. })));
    }
}
