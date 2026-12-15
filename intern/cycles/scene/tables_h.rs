//! Rust equivalent of upstream `intern/cycles/scene/tables.h`.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/tables.h";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";
pub const TABLE_CHUNK_SIZE: usize = 256;
pub const TABLE_OFFSET_INVALID: i64 = -1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table { pub offset: usize, pub size: usize }
#[derive(Debug, Default)]
pub struct LookupTables { pub lookup_tables: Vec<Table>, pub storage: Vec<f32>, need_update: bool }
impl LookupTables {
    pub fn new() -> Self { Self { lookup_tables: Vec::new(), storage: Vec::new(), need_update: true } }
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn mark_updated(&mut self) { self.need_update = false; }
    pub fn mark_dirty(&mut self) { self.need_update = true; }
    pub fn total_size(&self) -> usize { self.lookup_tables.iter().map(|t| t.offset + t.size).max().unwrap_or(0) }
    pub fn is_empty(&self) -> bool { self.lookup_tables.is_empty() }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn defaults() { let t = LookupTables::new(); assert!(t.need_update() && t.is_empty()); }
}
