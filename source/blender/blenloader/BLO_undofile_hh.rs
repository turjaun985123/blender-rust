//! Memfile (undo buffer) data structures and operations.
//! A memfile is an ordered list of chunks; unchanged chunks are shared
//! with the previous undo step instead of being copied.
use std::collections::HashMap;
pub const ORIGINAL_PATH: &str = "source/blender/blenloader/BLO_undofile.hh";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written";

pub const FILE_MAX: usize = 1024;
pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;

#[derive(Clone, Debug, Default)]
pub struct MemFileChunk {
    pub buf: Vec<u8>,
    /// Shared with a previous chunk (does not own distinct data).
    pub is_identical: bool,
    /// Also identical to the next step's chunk; set when writing that step.
    pub is_identical_future: bool,
    /// Session UID of the ID being written, or unset for non-ID data.
    pub id_session_uid: u32,
}
impl MemFileChunk {
    pub fn size(&self) -> usize { self.buf.len() }
}

/// Shared (implicit-sharing) payloads keyed by stable address id.
#[derive(Clone, Debug, Default)]
pub struct MemFileSharedStorage {
    pub sharing_info_by_address_id: HashMap<u64, Vec<u8>>,
}

#[derive(Clone, Debug, Default)]
pub struct MemFile {
    pub chunks: Vec<MemFileChunk>,
    pub size: usize,
    pub shared_storage: Option<MemFileSharedStorage>,
}
impl MemFile {
    pub fn recompute_size(&mut self) {
        self.size = self.chunks.iter().map(|c| c.size()).sum();
    }
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.size);
        for c in &self.chunks { out.extend_from_slice(&c.buf); }
        out
    }
    /// First chunk written for an ID session UID, if any.
    pub fn first_chunk_for_id(&self, uid: u32) -> Option<usize> {
        self.chunks.iter().position(|c| c.id_session_uid == uid)
    }
}

#[derive(Debug, Default)]
pub struct MemFileWriteData {
    pub current_id_session_uid: u32,
    /// Reference chunk cursor (index into the reference memfile).
    pub reference_current_chunk: Option<usize>,
    /// ID session UID -> first reference chunk index.
    pub id_session_uid_mapping: HashMap<u32, usize>,
}

#[derive(Clone, Debug, Default)]
pub struct MemFileUndoData {
    pub filepath: String, // FILE_MAX bytes upstream
    pub memfile: MemFile,
    pub undo_size: usize,
}

/// FileReader-compatible cursor over a memfile.
#[derive(Debug)]
pub struct UndoReader<'a> {
    pub memfile: &'a MemFile,
    pub undo_direction: i32,
    pub memchunk_identical: bool,
    chunk: usize,
    offset: usize,
}
impl<'a> UndoReader<'a> {
    pub fn new(memfile: &'a MemFile, undo_direction: i32) -> Self {
        Self { memfile, undo_direction, memchunk_identical: false, chunk: 0, offset: 0 }
    }
    pub fn read(&mut self, out: &mut [u8]) -> usize {
        let mut done = 0;
        while done < out.len() {
            let Some(c) = self.memfile.chunks.get(self.chunk) else { break };
            self.memchunk_identical = c.is_identical;
            let avail = c.buf.len() - self.offset;
            if avail == 0 { self.chunk += 1; self.offset = 0; continue; }
            let n = avail.min(out.len() - done);
            out[done..done + n].copy_from_slice(&c.buf[self.offset..self.offset + n]);
            self.offset += n; done += n;
            if self.offset == c.buf.len() { self.chunk += 1; self.offset = 0; }
        }
        done
    }
    pub fn eof(&self) -> bool { self.chunk >= self.memfile.chunks.len() }
}

/// Begin writing `written`, reusing identical chunks from `reference`.
pub fn blo_memfile_write_init(reference: Option<&MemFile>) -> MemFileWriteData {
    let mut data = MemFileWriteData::default();
    if let Some(r) = reference {
        for (i, c) in r.chunks.iter().enumerate() {
            if c.id_session_uid != MAIN_ID_SESSION_UID_UNSET {
                data.id_session_uid_mapping.entry(c.id_session_uid).or_insert(i);
            }
        }
    }
    data
}

/// Add a chunk; if the reference chunk at the cursor is byte-identical,
/// mark both sides identical (sharing) instead of treating it as new data.
pub fn blo_memfile_chunk_add(
    data: &mut MemFileWriteData, written: &mut MemFile,
    reference: Option<&mut MemFile>, buf: &[u8],
) {
    let mut identical = false;
    if let Some(r) = reference {
        if let Some(idx) = data.reference_current_chunk {
            if let Some(rc) = r.chunks.get_mut(idx) {
                if rc.buf == buf && rc.id_session_uid == data.current_id_session_uid {
                    identical = true;
                    rc.is_identical_future = true;
                }
            }
            data.reference_current_chunk = Some(idx + 1);
        }
    }
    written.chunks.push(MemFileChunk {
        buf: buf.to_vec(), is_identical: identical,
        is_identical_future: false, id_session_uid: data.current_id_session_uid,
    });
    written.size += buf.len();
}

pub fn blo_memfile_write_finalize(written: &mut MemFile) { written.recompute_size(); }

pub fn blo_memfile_free(memfile: &mut MemFile) {
    memfile.chunks.clear(); memfile.size = 0; memfile.shared_storage = None;
}

/// Merge `second` into `first`; `second` is left empty (freed upstream).
pub fn blo_memfile_merge(first: &mut MemFile, second: &mut MemFile) {
    first.chunks.append(&mut second.chunks);
    if first.shared_storage.is_none() { first.shared_storage = second.shared_storage.take(); }
    first.recompute_size();
    blo_memfile_free(second);
}

/// Clear `is_identical_future` before adding the next memfile.
pub fn blo_memfile_clear_future(memfile: &mut MemFile) {
    for c in &mut memfile.chunks { c.is_identical_future = false; }
}

pub fn blo_memfile_new_filereader<'a>(memfile: &'a MemFile, undo_direction: i32) -> UndoReader<'a> {
    UndoReader::new(memfile, undo_direction)
}

/// `BLO_memfile_main_get` seam: reading a Main back is readfile's job;
/// this reports whether the memfile holds any data to read.
pub fn blo_memfile_has_main(memfile: &MemFile) -> bool { memfile.size > 0 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identical_chunk_detected_and_read_back() {
        let mut reference = MemFile::default();
        reference.chunks.push(MemFileChunk { buf: b"abcd".to_vec(), ..Default::default() });
        reference.recompute_size();
        let mut data = blo_memfile_write_init(Some(&reference));
        data.reference_current_chunk = Some(0);
        let mut written = MemFile::default();
        blo_memfile_chunk_add(&mut data, &mut written, Some(&mut reference), b"abcd");
        assert!(written.chunks[0].is_identical);
        assert!(reference.chunks[0].is_identical_future);
        let mut reader = blo_memfile_new_filereader(&written, 1);
        let mut out = [0u8; 4];
        assert_eq!(reader.read(&mut out), 4);
        assert_eq!(&out, b"abcd");
    }
    #[test]
    fn merge_and_clear_future() {
        let mut a = MemFile::default();
        let mut b = MemFile::default();
        b.chunks.push(MemFileChunk { buf: vec![1, 2], is_identical_future: true, ..Default::default() });
        blo_memfile_merge(&mut a, &mut b);
        assert_eq!(a.size, 2); assert_eq!(b.size, 0);
        blo_memfile_clear_future(&mut a);
        assert!(!a.chunks[0].is_identical_future);
    }
}
