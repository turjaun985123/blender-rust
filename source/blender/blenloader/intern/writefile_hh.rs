//! Rust port of upstream `source/blender/blenloader/intern/writefile.hh`.
//!
//! Internal declarations for blend-file writing: the `WriteWrap` sink
//! interface (raw file / zstd), the ID name+library map used to detect
//! duplicate datablock names, stable address IDs for undo, and the
//! `WriteData` state threaded through every `mywrite*` call.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/writefile.hh";
pub const ORIGINAL_LINES: u32 = 165;
pub const STATUS: &str =
    "written-partial: MemFile undo buffers, BlendWriter and IDTypeInfo wiring omitted; WriteWrap/WriteData/stable-address state declared over stand-ins";

use std::collections::{HashMap, HashSet};

/// `WriteWrap`: byte sink abstraction. Implementations: raw file, zstd
/// seekable frames, in-memory (undo/tests).
pub trait WriteWrap {
    /// Open the destination; false on failure (nothing written).
    fn open(&mut self, filepath: &str) -> bool;
    /// Flush and close; false if the final flush failed.
    fn close(&mut self) -> bool;
    /// Write all of `buf`; false on short write / error.
    fn write(&mut self, buf: &[u8]) -> bool;
    /// Total bytes accepted so far.
    fn bytes_written(&self) -> u64;
}

/// In-memory `WriteWrap` (undo MemFile and tests).
#[derive(Debug, Default)]
pub struct MemoryWriteWrap {
    pub buffer: Vec<u8>,
    pub is_open: bool,
}

impl WriteWrap for MemoryWriteWrap {
    fn open(&mut self, _filepath: &str) -> bool {
        self.buffer.clear();
        self.is_open = true;
        true
    }
    fn close(&mut self) -> bool {
        let was_open = self.is_open;
        self.is_open = false;
        was_open
    }
    fn write(&mut self, buf: &[u8]) -> bool {
        if !self.is_open {
            return false;
        }
        self.buffer.extend_from_slice(buf);
        true
    }
    fn bytes_written(&self) -> u64 {
        self.buffer.len() as u64
    }
}

/// `IDNameLib_Map`: set of (ID type, name, library path) already written,
/// so duplicate datablocks from different libraries are detected and
/// renamed/placeholdered instead of silently colliding.
#[derive(Debug, Default)]
pub struct IdNameLibMap {
    entries: HashSet<(i32, String, String)>,
}

impl IdNameLibMap {
    pub fn new() -> Self {
        Self::default()
    }
    /// Insert; returns false if this exact (type, name, library) was
    /// already present.
    pub fn insert(&mut self, id_type: i32, name: &str, library: &str) -> bool {
        self.entries.insert((id_type, name.to_string(), library.to_string()))
    }
    pub fn contains(&self, id_type: i32, name: &str, library: &str) -> bool {
        self.entries.contains(&(id_type, name.to_string(), library.to_string()))
    }
    /// True if the name is taken for this type by *any* library.
    pub fn name_taken(&self, id_type: i32, name: &str) -> bool {
        self.entries.iter().any(|(t, n, _)| *t == id_type && n == name)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Flag bit marking a generated (non-hint) stable address ID on undo.
pub const GENERATED_ADDRESS_ID_ON_UNDO_FLAG: u64 = 1 << 63;

/// `WriteDataStableAddressIDs`: assigns each written address a stable ID so
/// undo steps can diff/reuse unchanged blocks. IDs derived from an ID's
/// session UUID hint stay stable across saves; others are generated.
#[derive(Debug, Default)]
pub struct WriteDataStableAddressIds {
    /// address (stand-in pointer value) -> assigned stable ID.
    pub address_id_map: HashMap<u64, u64>,
    /// IDs already handed out, to avoid collisions.
    pub used_ids: HashSet<u64>,
    pub next_generated_id: u64,
}

impl WriteDataStableAddressIds {
    pub fn new() -> Self {
        WriteDataStableAddressIds {
            address_id_map: HashMap::new(),
            used_ids: HashSet::new(),
            next_generated_id: 1,
        }
    }
    /// Claim `id` if free; returns the claimed ID or the next free one.
    pub fn claim(&mut self, id: u64) -> u64 {
        let mut candidate = id;
        while candidate == 0 || self.used_ids.contains(&candidate) {
            candidate = self.next_generated_id | GENERATED_ADDRESS_ID_ON_UNDO_FLAG;
            self.next_generated_id += 1;
        }
        self.used_ids.insert(candidate);
        candidate
    }
}

/// Stand-in for one ID being written (name/type/library/session hint).
#[derive(Debug, Clone)]
pub struct IdRef {
    pub id_type: i32,
    pub name: String,
    pub library: String,
    pub session_uuid: u64,
}

/// `WriteData`: all state for one blend-file write.
pub struct WriteData {
    /// The sink (`ww`).
    pub ww: Box<dyn WriteWrap>,
    /// Current ID being written, for error reporting (`current_id`).
    pub current_id: Option<IdRef>,
    /// Whether this write is an undo step (`is_undo`).
    pub is_undo: bool,
    /// Buffered bytes not yet flushed to the sink (`buf`/`buf_len`).
    pub buffer: Vec<u8>,
    /// Buffer capacity before an automatic flush.
    pub buffer_capacity: usize,
    /// IDs already written, by (type, name, library).
    pub id_map: IdNameLibMap,
    /// Stable address IDs (undo diffing).
    pub stable_address_ids: WriteDataStableAddressIds,
    /// Addresses already written this session, for validation.
    pub written_addresses: HashSet<u64>,
    /// Set when any write failed; the file must be discarded.
    pub write_error: bool,
}

impl WriteData {
    pub fn new(ww: Box<dyn WriteWrap>, is_undo: bool) -> Self {
        WriteData {
            ww,
            current_id: None,
            is_undo,
            buffer: Vec::new(),
            buffer_capacity: 64 * 1024,
            id_map: IdNameLibMap::new(),
            stable_address_ids: WriteDataStableAddressIds::new(),
            written_addresses: HashSet::new(),
            write_error: false,
        }
    }
    /// `mywrite_flush` equivalent at the declaration level.
    pub fn flush(&mut self) -> bool {
        if self.buffer.is_empty() {
            return !self.write_error;
        }
        let ok = self.ww.write(&self.buffer);
        self.buffer.clear();
        if !ok {
            self.write_error = true;
        }
        ok
    }
    /// Buffer `data`, flushing when the buffer fills.
    pub fn write_buffered(&mut self, data: &[u8]) -> bool {
        if self.write_error {
            return false;
        }
        if self.buffer.len() + data.len() > self.buffer_capacity && !self.flush() {
            return false;
        }
        if data.len() > self.buffer_capacity {
            // Large block: bypass the buffer.
            if !self.ww.write(data) {
                self.write_error = true;
                return false;
            }
            return true;
        }
        self.buffer.extend_from_slice(data);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_wrap_lifecycle() {
        let mut wrap = MemoryWriteWrap::default();
        assert!(!wrap.write(b"x")); // not open yet
        assert!(wrap.open(""));
        assert!(wrap.write(b"BLENDER"));
        assert_eq!(wrap.bytes_written(), 7);
        assert!(wrap.close());
        assert!(!wrap.close());
    }

    #[test]
    fn id_map_detects_duplicates() {
        let mut map = IdNameLibMap::new();
        assert!(map.insert(1, "Cube", ""));
        assert!(!map.insert(1, "Cube", ""));
        assert!(map.insert(1, "Cube", "//lib.blend")); // other library: distinct
        assert!(map.name_taken(1, "Cube"));
        assert!(!map.name_taken(2, "Cube"));
    }

    #[test]
    fn stable_ids_are_unique_and_nonzero() {
        let mut ids = WriteDataStableAddressIds::new();
        let a = ids.claim(42);
        let b = ids.claim(42); // collision -> generated
        assert_eq!(a, 42);
        assert_ne!(b, 42);
        assert!(b & GENERATED_ADDRESS_ID_ON_UNDO_FLAG != 0);
        assert_ne!(ids.claim(0), 0);
    }

    #[test]
    fn write_data_buffers_and_flushes() {
        let mut wd = WriteData::new(Box::new(MemoryWriteWrap::default()), false);
        wd.buffer_capacity = 4;
        assert!(wd.ww.open(""));
        assert!(wd.write_buffered(b"ab"));
        assert!(wd.write_buffered(b"cdef")); // forces flush + buffer
        assert!(wd.flush());
        assert_eq!(wd.ww.bytes_written(), 6);
        assert!(!wd.write_error);
    }
}
