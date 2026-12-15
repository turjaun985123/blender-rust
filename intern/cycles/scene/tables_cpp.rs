//! Rust equivalent of upstream `intern/cycles/scene/tables.cpp`.
//! First-fit allocation in a shared float buffer, padded to chunk
//! multiples, reusing holes left by removed tables.
pub const ORIGINAL_PATH: &str = "intern/cycles/scene/tables.cpp";
pub const ORIGINAL_LINES: u32 = 119;
pub const STATUS: &str = "written";
pub const TABLE_CHUNK_SIZE: usize = 256;
pub const TABLE_OFFSET_INVALID: i64 = -1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table { pub offset: usize, pub size: usize }
#[derive(Debug, Default)]
pub struct LookupTables { pub lookup_tables: Vec<Table>, pub storage: Vec<f32>, need_update: bool }
pub fn round_up_to_multiple(size: usize, chunk: usize) -> usize { ((size + chunk - 1) / chunk) * chunk }
impl LookupTables {
    pub fn new() -> Self { Self { lookup_tables: Vec::new(), storage: Vec::new(), need_update: true } }
    pub fn need_update(&self) -> bool { self.need_update }
    pub fn device_update(&mut self) -> usize {
        if !self.need_update { return 0; }
        self.need_update = false;
        if self.lookup_tables.is_empty() { 0 } else { self.storage.len() }
    }
    pub fn device_free(&mut self) { self.storage.clear(); self.storage.shrink_to_fit(); }
    pub fn add_table(&mut self, data: &[f32]) -> usize {
        assert!(!data.is_empty());
        self.need_update = true;
        let size = round_up_to_multiple(data.len(), TABLE_CHUNK_SIZE);
        let (mut offset, mut insert_at) = (0usize, None);
        for (i, t) in self.lookup_tables.iter().enumerate() {
            if offset + size <= t.offset { insert_at = Some(i); break; }
            offset = t.offset + t.size;
        }
        let table = Table { offset, size };
        match insert_at {
            Some(i) => self.lookup_tables.insert(i, table),
            None => { self.lookup_tables.push(table);
                if self.storage.len() < offset + size { self.storage.resize(offset + size, 0.0); } }
        }
        self.storage[offset..offset + data.len()].copy_from_slice(data);
        offset
    }
    pub fn remove_table(&mut self, offset: &mut i64) {
        if *offset == TABLE_OFFSET_INVALID { return; }
        self.need_update = true;
        let pos = self.lookup_tables.iter().position(|t| t.offset as i64 == *offset)
            .expect("remove_table: offset not allocated");
        self.lookup_tables.remove(pos);
        *offset = TABLE_OFFSET_INVALID;
    }
    pub fn table_data(&self, offset: usize, len: usize) -> &[f32] { &self.storage[offset..offset + len] }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn alloc_reuse_hole() {
        let mut t = LookupTables::new();
        let a = t.add_table(&vec![1.0; 10]);
        let b = t.add_table(&vec![2.0; 300]);
        assert_eq!((a, b), (0, 256)); assert_eq!(t.storage.len(), 768);
        let mut off = a as i64; t.remove_table(&mut off);
        assert_eq!(off, TABLE_OFFSET_INVALID);
        assert_eq!(t.add_table(&vec![3.0; 5]), 0);
        assert_eq!(t.device_update(), 768); assert_eq!(t.device_update(), 0);
    }
}
