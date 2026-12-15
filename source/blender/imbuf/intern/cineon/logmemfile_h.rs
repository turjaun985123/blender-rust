//! Rust equivalent of upstream `source/blender/imbuf/intern/cineon/logmemfile.h` (Blender 7d892b4e), written from
//! scratch; no upstream code copied. Self-contained: cross-module types are
//! duplicated locally until module wiring/dedup.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/intern/cineon/logmemfile.h";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written";

//! Memory-file IO for log images: reading is from memory, writing to a
//! file (here: an in-memory sink with the same cursor semantics).

#[derive(Clone, Debug, Default)]
pub struct LogMemFile {
    pub buffer: Vec<u8>,
    pub cursor: usize,
    pub is_msb: bool,
    pub writable: bool,
}
impl LogMemFile {
    pub fn from_memory(buffer: Vec<u8>) -> Self {
        Self { buffer, cursor: 0, is_msb: false, writable: false }
    }
    pub fn for_writing() -> Self {
        Self { buffer: Vec::new(), cursor: 0, is_msb: true, writable: true }
    }
    pub fn remaining(&self) -> usize { self.buffer.len().saturating_sub(self.cursor) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn defaults() {
        let f = LogMemFile::from_memory(vec![1, 2, 3]);
        assert_eq!(f.remaining(), 3);
        assert!(LogMemFile::for_writing().is_msb);
    }
}
