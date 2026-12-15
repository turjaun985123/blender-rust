//! Rust port of upstream Blender file `source/blender/blenlib/intern/hash_tables.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/hash_tables.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Hash-table statistics printing. Omission: byte-unit formatting is
//! reproduced locally instead of via the string module.

pub fn format_byte_unit(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value.abs() >= 1024.0 && unit < UNITS.len() - 1 { value /= 1024.0; unit += 1; }
    if unit == 0 { format!("{bytes} B") } else { format!("{value:.2} {}", UNITS[unit]) }
}
#[derive(Clone, Debug, Default)]
pub struct HashTableStats {
    pub address: usize,
    pub capacity: i64,
    pub size: i64,
    pub load_factor: f32,
    pub removed_amount: i64,
    pub removed_load_factor: f32,
    pub size_in_bytes: i64,
    pub size_per_element: i64,
    pub average_collisions: f64,
    pub keys_by_collision_count: Vec<i64>,
}
impl HashTableStats {
    pub fn to_string_named(&self, name: &str) -> String {
        let mut out = format!(
            "Hash Table Stats: {name}\n  Address: {:#x}\n  Total Slots: {}\n  \
             Occupied Slots:  {} ({} %)\n  Removed Slots: {} ({} %)\n  Size: ~{}\n  \
             Size per Slot: {} bytes\n\n  Average Collisions: {}\n",
            self.address, self.capacity, self.size, self.load_factor * 100.0,
            self.removed_amount, self.removed_load_factor * 100.0,
            format_byte_unit(self.size_in_bytes), self.size_per_element,
            self.average_collisions);
        for (count, keys) in self.keys_by_collision_count.iter().enumerate() {
            out.push_str(&format!("  {count} Collisions: {keys}\n"));
        }
        out
    }
    pub fn print(&self, name: &str) { print!("{}", self.to_string_named(name)); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn format() {
        let s = HashTableStats { capacity: 16, size: 8, load_factor: 0.5,
                                 keys_by_collision_count: vec![6, 2], ..Default::default() };
        let text = s.to_string_named("test");
        assert!(text.contains("Total Slots: 16"));
        assert!(text.contains("1 Collisions: 2"));
        assert_eq!(format_byte_unit(2048), "2.00 KB");
    }
}
