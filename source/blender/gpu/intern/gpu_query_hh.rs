//! Occlusion query pool interface: consecutive query indices, automatic
//! growth, and result readback (binary or sample counts).
//!
//! The pool logic is mirrored on the CPU; backend query objects are
//! recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_query.hh";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written-partial: backend query objects are recorded as actions";

pub const QUERY_MIN_LEN: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryType { Occlusion }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    Init { ty: QueryType, capacity: usize },
    Grow { capacity: usize },
    BeginQuery { index: usize },
    EndQuery { index: usize },
    ReadResults { count: usize },
}

pub trait QueryPoolBackend {
    fn init(&mut self, ty: QueryType);
    fn begin_query(&mut self);
    fn end_query(&mut self);
    fn get_occlusion_result(&mut self, values: &mut [u32]);
}

#[derive(Debug, Default)]
pub struct QueryPool {
    pub ty: Option<QueryType>,
    results: Vec<u32>,
    open: Option<usize>,
    issued: usize,
    pub actions: Vec<Action>,
}
impl QueryPool {
    pub fn new() -> Self { Self::default() }
    pub fn init(&mut self, ty: QueryType) {
        self.ty = Some(ty);
        self.results = vec![0; QUERY_MIN_LEN];
        self.open = None;
        self.issued = 0;
        self.actions.push(Action::Init { ty, capacity: QUERY_MIN_LEN });
    }
    fn ensure_capacity(&mut self, index: usize) {
        if index >= self.results.len() {
            let mut capacity = self.results.len().max(QUERY_MIN_LEN);
            while capacity <= index { capacity *= 2; }
            self.results.resize(capacity, 0);
            self.actions.push(Action::Grow { capacity });
        }
    }
    pub fn begin_query(&mut self) -> usize {
        let index = self.issued;
        self.ensure_capacity(index);
        self.open = Some(index);
        self.actions.push(Action::BeginQuery { index });
        index
    }
    /// End the open query, recording how many samples passed.
    pub fn end_query(&mut self, samples_passed: u32) -> Option<usize> {
        let index = self.open.take()?;
        self.results[index] = samples_passed;
        self.issued = index + 1;
        self.actions.push(Action::EndQuery { index });
        Some(index)
    }
    pub fn get_occlusion_result(&mut self, values: &mut [u32]) {
        let count = values.len().min(self.issued);
        values[..count].copy_from_slice(&self.results[..count]);
        for value in &mut values[count..] { *value = 0; }
        self.actions.push(Action::ReadResults { count });
    }
    pub fn issued(&self) -> usize { self.issued }
    pub fn capacity(&self) -> usize { self.results.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pool_grows_and_reads_back() {
        let mut pool = QueryPool::new();
        pool.init(QueryType::Occlusion);
        for i in 0..20 {
            pool.begin_query();
            pool.end_query(i as u32);
        }
        assert_eq!(pool.issued(), 20);
        assert!(pool.capacity() >= 20);
        let mut values = [0u32; 20];
        pool.get_occlusion_result(&mut values);
        assert_eq!(values[19], 19);
    }
}
