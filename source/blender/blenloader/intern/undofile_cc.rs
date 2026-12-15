//! Rust port of upstream `source/blender/blenloader/intern/undofile.cc`.
//!
//! Memory-write support for undo buffers: a [`MemFile`] is the
//! sequence of chunks a `.blend` write produced, deduplicated
//! against the previous undo step. A chunk whose bytes match the
//! corresponding reference chunk shares that buffer
//! (`is_identical`); `is_identical_future` records the same fact
//! seen from the *next* step, which is what an undo (as opposed to
//! redo) read must consult. Buffers are `Rc<[u8]>`: sharing is the
//! ownership transfer upstream does by hand in `BLO_memfile_merge`,
//! and dropping the last chunk frees the buffer.

use std::collections::HashMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/intern/undofile.cc";
pub const ORIGINAL_LINES: u32 = 286;
pub const STATUS: &str = "written";

/// `MAIN_ID_SESSION_UID_UNSET`.
pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;

/// Undo step direction (`eUndoStepDir`): redo consults
/// `is_identical`, undo consults `is_identical_future`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UndoStepDir {
    Undo,
    Redo,
}

impl UndoStepDir {
    pub fn from_sign(direction: i32) -> Self {
        if direction > 0 { Self::Redo } else { Self::Undo }
    }
}

/// One written block. `buf` is shared with the reference step iff
/// `is_identical`; upstream tracks that with a raw pointer plus the
/// flag, here the `Rc` *is* the sharing and the flag is kept for
/// the reader's unchanged-data detection.
#[derive(Debug, Clone)]
pub struct MemFileChunk {
    pub buf: Rc<[u8]>,
    pub is_identical: bool,
    pub is_identical_future: bool,
    /// Session UID of the ID this chunk belongs to (0 = global data).
    pub id_session_uid: u32,
}

impl MemFileChunk {
    pub fn size(&self) -> usize {
        self.buf.len()
    }
    /// Whether this chunk is unchanged relative to the step the
    /// reader is coming *from*, given the travel direction.
    pub fn unchanged(&self, dir: UndoStepDir) -> bool {
        match dir {
            UndoStepDir::Redo => self.is_identical,
            UndoStepDir::Undo => self.is_identical_future,
        }
    }
}

/// Implicit-sharing storage kept alive for the undo step
/// (`MemFileSharedStorage`): address-id -> shared payload. Dropping
/// the map drops the last user of each payload, which is upstream's
/// `remove_user_and_delete_if_last` loop.
#[derive(Debug, Default)]
pub struct MemFileSharedStorage {
    pub sharing_info_by_address_id: HashMap<u64, Rc<[u8]>>,
}

#[derive(Debug, Default)]
pub struct MemFile {
    pub chunks: Vec<MemFileChunk>,
    /// Bytes owned by this step (identical/shared chunks excluded,
    /// matching upstream's accounting in `BLO_memfile_chunk_add`).
    pub size: usize,
    pub shared_storage: Option<MemFileSharedStorage>,
}

impl MemFile {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn total_len(&self) -> usize {
        self.chunks.iter().map(|c| c.size()).sum()
    }

    /// The whole memfile as one byte stream (what a reader sees).
    pub fn flatten(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.total_len());
        for chunk in &self.chunks {
            out.extend_from_slice(&chunk.buf);
        }
        out
    }
}

/// `BLO_memfile_free`: drop every chunk (shared buffers survive in
/// the steps still referencing them) and the shared storage.
pub fn blo_memfile_free(memfile: &mut MemFile) {
    memfile.chunks.clear();
    memfile.shared_storage = None;
    memfile.size = 0;
}

/// `BLO_memfile_merge`: `first` is about to be removed; any buffer
/// it owns that `second` shares (identical chunk) must stay alive
/// under `second`'s ownership. With `Rc` the buffer already
/// survives; what must transfer is the *flag*: second's chunk
/// becomes the owner (`is_identical = false`) and first's becomes
/// the borrower, so a later merge/free pair stays consistent.
pub fn blo_memfile_merge(first: &mut MemFile, second: &mut MemFile) {
    // Buffers second borrows, by identity (pointer), as upstream
    // keys its map on the buffer address.
    let borrowed: Vec<*const u8> = second
        .chunks
        .iter()
        .filter(|c| c.is_identical)
        .map(|c| Rc::as_ptr(&c.buf) as *const u8)
        .collect();

    for fc in first.chunks.iter_mut() {
        if fc.is_identical {
            continue;
        }
        let ptr = Rc::as_ptr(&fc.buf) as *const u8;
        if borrowed.contains(&ptr) {
            if let Some(sc) = second
                .chunks
                .iter_mut()
                .find(|c| c.is_identical && Rc::as_ptr(&c.buf) as *const u8 == ptr)
            {
                sc.is_identical = false;
                fc.is_identical = true;
            }
        }
        // Not used by second: owned solely by first, freed with it.
    }
    blo_memfile_free(first);
}

/// `BLO_memfile_clear_future`: a new step written after undoing
/// invalidates every "identical to the future" claim.
pub fn blo_memfile_clear_future(memfile: &mut MemFile) {
    for chunk in &mut memfile.chunks {
        chunk.is_identical_future = false;
    }
}

/// Write-side state (`MemFileWriteData`): the step being written,
/// the reference step to deduplicate against, the positional cursor
/// into the reference, and first-chunk-per-session-UID lookup so ID
/// storage is found even if Main ordering changed between steps.
#[derive(Debug, Default)]
pub struct MemFileWriteData {
    pub reference_current_chunk: Option<usize>,
    pub id_session_uid_mapping: HashMap<u32, usize>,
    pub current_id_session_uid: u32,
}

/// `WriteData` fields this file touches.
#[derive(Debug, Default)]
pub struct WriteData {
    pub use_memfile: bool,
}

/// `BLO_memfile_write_init`. Returns the write state; the written
/// memfile itself is caller-owned (upstream stores pointers to both
/// memfiles in the state, here they are passed to `chunk_add`).
pub fn blo_memfile_write_init(
    wd: &mut WriteData,
    reference_memfile: Option<&MemFile>,
) -> MemFileWriteData {
    wd.use_memfile = true;
    let mut mem_data = MemFileWriteData {
        reference_current_chunk: reference_memfile.and_then(|m| {
            if m.chunks.is_empty() { None } else { Some(0) }
        }),
        ..Default::default()
    };
    if let Some(reference) = reference_memfile {
        let mut current_uid = MAIN_ID_SESSION_UID_UNSET;
        for (index, chunk) in reference.chunks.iter().enumerate() {
            if chunk.id_session_uid != MAIN_ID_SESSION_UID_UNSET
                && chunk.id_session_uid != current_uid
            {
                current_uid = chunk.id_session_uid;
                mem_data.id_session_uid_mapping.insert(current_uid, index);
            }
        }
    }
    mem_data
}

/// `BLO_memfile_write_finalize`.
pub fn blo_memfile_write_finalize(mem_data: &mut MemFileWriteData) {
    mem_data.id_session_uid_mapping.clear();
}

/// `BLO_memfile_chunk_add`: append `buf` to the written step,
/// sharing the reference chunk's buffer when the positionally
/// corresponding reference chunk has identical size and bytes.
/// The reference cursor advances one chunk per call regardless of
/// match, exactly as upstream (positional comparison; the UID map
/// above is for the ID-level lookup done by the writer).
pub fn blo_memfile_chunk_add(
    mem_data: &mut MemFileWriteData,
    written: &mut MemFile,
    reference: Option<&MemFile>,
    buf: &[u8],
) {
    let mut chunk = MemFileChunk {
        buf: Rc::from(&[][..]),
        is_identical: false,
        // Optimistic: a future step may prove identical. (Upstream
        // notes this can miss changes made without an undo push.)
        is_identical_future: true,
        id_session_uid: mem_data.current_id_session_uid,
    };

    if let (Some(reference), Some(cursor)) = (reference, mem_data.reference_current_chunk) {
        if let Some(comp) = reference.chunks.get(cursor) {
            if comp.size() == buf.len() && &*comp.buf == buf {
                chunk.buf = Rc::clone(&comp.buf);
                chunk.is_identical = true;
            }
        }
        mem_data.reference_current_chunk = if cursor + 1 < reference.chunks.len() {
            Some(cursor + 1)
        } else {
            None
        };
    }

    if !chunk.is_identical {
        chunk.buf = Rc::from(buf);
        written.size += buf.len();
    }
    written.chunks.push(chunk);
}

/// Mark, on the reference step, which chunks the just-written step
/// proved identical to its future. Upstream sets
/// `compchunk->is_identical_future` inside chunk_add through a raw
/// pointer into the reference; with borrowed slices that write is
/// this explicit pass, run once after writing.
pub fn blo_memfile_mark_future_identical(reference: &mut MemFile, written: &MemFile) {
    for (rc, wc) in reference.chunks.iter_mut().zip(&written.chunks) {
        if wc.is_identical && Rc::ptr_eq(&rc.buf, &wc.buf) {
            rc.is_identical_future = true;
        }
    }
}

/// Result of `BLO_memfile_main_get`: the restored Main plus its
/// current scene, when the read succeeded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemFileMain {
    pub main_name: String,
    pub curscene: Option<String>,
}

/// `BLO_memfile_main_get`: read a Main back out of a memfile via
/// the caller's blend reader (`BLO_read_from_memfile` upstream).
/// `None` (read failure) propagates as `None`.
pub fn blo_memfile_main_get<F>(memfile: &MemFile, read: F) -> Option<MemFileMain>
where
    F: FnOnce(&MemFile) -> Option<MemFileMain>,
{
    read(memfile)
}

/// File-reader over a memfile (`UndoReader` + `undo_read`).
/// Sequential reads cross chunk boundaries; `memchunk_identical`
/// accumulates (AND) the unchanged flag of every chunk touched by
/// the last read, in the direction-appropriate sense. Upstream
/// keeps seek state in function statics; here it is reader state,
/// which also fixes the upstream single-reader-at-a-time limit.
#[derive(Debug)]
pub struct UndoReader<'a> {
    pub memfile: &'a MemFile,
    pub undo_direction: UndoStepDir,
    pub offset: usize,
    pub memchunk_identical: bool,
}

impl<'a> UndoReader<'a> {
    /// `BLO_memfile_new_filereader`.
    pub fn new(memfile: &'a MemFile, undo_direction: i32) -> Self {
        Self {
            memfile,
            undo_direction: UndoStepDir::from_sign(undo_direction),
            offset: 0,
            memchunk_identical: true,
        }
    }

    pub fn seek(&mut self, offset: usize) {
        self.offset = offset;
    }

    /// `undo_read`: fill `buffer` from the current offset, spanning
    /// chunks. Returns bytes read; 0 at/past end or for empty
    /// requests (upstream returns 0 on the illegal past-end read).
    pub fn read(&mut self, buffer: &mut [u8]) -> usize {
        self.memchunk_identical = true;
        if buffer.is_empty() {
            return 0;
        }
        // Locate the chunk containing the offset.
        let mut chunk_start = 0usize;
        let mut index = 0usize;
        while index < self.memfile.chunks.len() {
            let size = self.memfile.chunks[index].size();
            if chunk_start + size > self.offset {
                break;
            }
            chunk_start += size;
            index += 1;
        }
        if index >= self.memfile.chunks.len() {
            return 0;
        }

        let mut totread = 0usize;
        while totread < buffer.len() {
            let chunk = &self.memfile.chunks[index];
            let chunk_offset = self.offset - chunk_start;
            if chunk_offset == chunk.size() {
                // Exactly at a chunk end: step to the next chunk.
                chunk_start += chunk.size();
                index += 1;
                if index >= self.memfile.chunks.len() {
                    break;
                }
                continue;
            }
            let readsize = (buffer.len() - totread).min(chunk.size() - chunk_offset);
            buffer[totread..totread + readsize]
                .copy_from_slice(&chunk.buf[chunk_offset..chunk_offset + readsize]);
            totread += readsize;
            self.offset += readsize;
            self.memchunk_identical &= chunk.unchanged(self.undo_direction);
            if self.offset - chunk_start == chunk.size() && totread < buffer.len() {
                chunk_start += chunk.size();
                index += 1;
                if index >= self.memfile.chunks.len() {
                    break;
                }
            }
        }
        totread
    }

    /// `undo_close`: consuming self drops the reader.
    pub fn close(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_step(reference: Option<&MemFile>, blocks: &[&[u8]]) -> MemFile {
        let mut wd = WriteData::default();
        let mut state = blo_memfile_write_init(&mut wd, reference);
        assert!(wd.use_memfile);
        let mut written = MemFile::new();
        for block in blocks {
            blo_memfile_chunk_add(&mut state, &mut written, reference, block);
        }
        blo_memfile_write_finalize(&mut state);
        written
    }

    #[test]
    fn identical_chunks_are_shared_and_not_counted() {
        let first = write_step(None, &[b"aaaa", b"bbbb"]);
        assert_eq!(first.size, 8);
        let second = write_step(Some(&first), &[b"aaaa", b"cccc"]);
        assert!(second.chunks[0].is_identical);
        assert!(!second.chunks[1].is_identical);
        assert_eq!(second.size, 4);
        assert!(Rc::ptr_eq(&first.chunks[0].buf, &second.chunks[0].buf));
    }

    #[test]
    fn merge_transfers_ownership_flag_then_free_is_safe() {
        let mut first = write_step(None, &[b"aaaa"]);
        let mut second = write_step(Some(&first), &[b"aaaa"]);
        blo_memfile_merge(&mut first, &mut second);
        assert!(first.chunks.is_empty() && first.size == 0);
        assert!(!second.chunks[0].is_identical);
        assert_eq!(&*second.chunks[0].buf, b"aaaa");
    }

    #[test]
    fn reader_spans_chunks_and_tracks_identical_by_direction() {
        let mut first = write_step(None, &[b"aa", b"bb", b"cc"]);
        let second = write_step(Some(&first), &[b"aa", b"XX", b"cc"]);
        blo_memfile_mark_future_identical(&mut first, &second);

        let mut redo = UndoReader::new(&second, 1);
        let mut buf = [0u8; 6];
        assert_eq!(redo.read(&mut buf), 6);
        assert_eq!(&buf, b"aaXXcc");
        assert!(!redo.memchunk_identical); // middle chunk changed

        // Undoing into `first`: chunks 0,2 identical-to-future,
        // chunk 1 is not (future step changed it).
        let mut undo = UndoReader::new(&first, -1);
        assert_eq!(undo.read(&mut buf), 6);
        assert!(!undo.memchunk_identical);
        let mut undo = UndoReader::new(&first, -1);
        let mut two = [0u8; 2];
        assert_eq!(undo.read(&mut two), 2);
        assert!(undo.memchunk_identical);

        blo_memfile_clear_future(&mut first);
        assert!(first.chunks.iter().all(|c| !c.is_identical_future));
    }

    #[test]
    fn reader_seek_and_past_end() {
        let mem = write_step(None, &[b"abcd", b"efgh"]);
        let mut reader = UndoReader::new(&mem, 1);
        reader.seek(3);
        let mut buf = [0u8; 4];
        assert_eq!(reader.read(&mut buf), 4);
        assert_eq!(&buf, b"defg");
        reader.seek(100);
        assert_eq!(reader.read(&mut buf), 0);
        reader.close();
    }

    #[test]
    fn uid_mapping_records_first_chunk_per_id() {
        let mut mem = MemFile::new();
        for uid in [0, 7, 7, 9, 7] {
            mem.chunks.push(MemFileChunk {
                buf: Rc::from(&b"x"[..]),
                is_identical: false,
                is_identical_future: true,
                id_session_uid: uid,
            });
        }
        let mut wd = WriteData::default();
        let state = blo_memfile_write_init(&mut wd, Some(&mem));
        assert_eq!(state.id_session_uid_mapping.get(&7), Some(&1));
        assert_eq!(state.id_session_uid_mapping.get(&9), Some(&3));
        assert!(!state.id_session_uid_mapping.contains_key(&0));
    }
}
