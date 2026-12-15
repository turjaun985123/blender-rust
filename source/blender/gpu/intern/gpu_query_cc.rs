//! Query translation unit. Upstream this file only includes the query
//! header (the C-API for the draw-engine profiler is still a TODO), so
//! this port provides the profiler-facing query session built on the
//! pool interface: named occlusion queries with result collection.
//!
//! Backend queries are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_query.cc";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: upstream unit is include-only; profiler C-API is a stand-in session over recorded actions";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    BeginNamed { name: String, index: usize },
    EndNamed { name: String, index: usize },
}

#[derive(Debug, Default)]
pub struct ProfilerQueries {
    names: Vec<String>,
    results: Vec<u32>,
    open: Option<usize>,
    pub actions: Vec<Action>,
}
impl ProfilerQueries {
    pub fn new() -> Self { Self::default() }
    pub fn begin(&mut self, name: &str) -> usize {
        let index = self.names.len();
        self.names.push(name.into());
        self.results.push(0);
        self.open = Some(index);
        self.actions.push(Action::BeginNamed { name: name.into(), index });
        index
    }
    pub fn end(&mut self, samples_passed: u32) -> Option<usize> {
        let index = self.open.take()?;
        self.results[index] = samples_passed;
        self.actions.push(Action::EndNamed {
            name: self.names[index].clone(), index });
        Some(index)
    }
    pub fn result(&self, name: &str) -> Option<u32> {
        self.names.iter().position(|n| n == name)
            .map(|index| self.results[index])
    }
    pub fn visible_names(&self) -> Vec<&str> {
        self.names.iter().zip(&self.results)
            .filter(|(_, samples)| **samples > 0)
            .map(|(name, _)| name.as_str())
            .collect()
    }
    pub fn clear(&mut self) {
        self.names.clear();
        self.results.clear();
        self.open = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn named_queries() {
        let mut queries = ProfilerQueries::new();
        queries.begin("mesh");
        queries.end(120);
        queries.begin("hidden");
        queries.end(0);
        assert_eq!(queries.result("mesh"), Some(120));
        assert_eq!(queries.visible_names(), vec!["mesh"]);
        queries.clear();
        assert_eq!(queries.result("mesh"), None);
    }
}
