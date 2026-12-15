//! Rust port of upstream Blender file `source/blender/blenlib/intern/vector.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/vector.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Vector statistics printing. Omission: byte-unit formatting reproduced
//! locally instead of via the string module.

pub fn format_byte_unit(bytes: i64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value.abs() >= 1024.0 && unit < UNITS.len() - 1 { value /= 1024.0; unit += 1; }
    if unit == 0 { format!("{bytes} B") } else { format!("{value:.2} {}", UNITS[unit]) }
}
pub fn vector_stats_string(name: &str, address: usize, size: i64, capacity: i64,
                           inline_capacity: i64, memory_size: i64) -> String {
    format!("Vector Stats: {name}\n  Address: {address:#x}\n  Elements: {size}\n  \
             Capacity: {capacity}\n  Inline Capacity: {inline_capacity}\n  \
             Size on Stack: {}\n", format_byte_unit(memory_size))
}
pub fn vector_print_stats(name: &str, address: usize, size: i64, capacity: i64,
                          inline_capacity: i64, memory_size: i64) {
    print!("{}", vector_stats_string(name, address, size, capacity,
                                     inline_capacity, memory_size));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stats() {
        let s = vector_stats_string("v", 0x10, 3, 8, 4, 64);
        assert!(s.contains("Elements: 3"));
        assert!(s.contains("Size on Stack: 64 B"));
    }
}
