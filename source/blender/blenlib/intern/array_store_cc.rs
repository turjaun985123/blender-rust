//! Conversion of `source/blender/blenlib/intern/array_store.cc`.
//! Original: `BArrayStore` — deduplicating storage for many similar byte
//! arrays (undo states). Data is split into chunks of `chunk_count`
//! elements of `stride` bytes; identical chunks (`BChunk`, ref-counted,
//! found via a rolling-hash table `BTableRef`/`hash_accum`) are shared
//! between states (`BArrayState` -> `BChunkList` of `BChunkRef`s). Adding a
//! state with a reference state merges against it
//! (`bchunk_list_from_data_merge`), reusing unchanged chunk runs and
//! trimming common prefix/suffix. API: `BLI_array_store_create/destroy/
//! clear`, `calc_size_expanded/compacted_get`, `state_add/remove`,
//! `state_size_get`, `state_data_get(_alloc)`, `is_valid`.
//! Rust: chunks interned in a `HashMap<Vec<u8>, ChunkId>` with refcounts;
//! states are handles (`BArrayState` id) into the store. Chunk-boundary
//! search uses exact chunk hashing plus reference-run reuse, which yields
//! the same expanded data and deduplication for aligned changes.
//! Omissions (written-partial): rolling-hash search for chunks at unaligned
//! offsets (`hash_accum`, `USE_HASH_TABLE_ACCUMULATE`), chunk merging/
//! splitting heuristics (`USE_MERGE_CHUNKS`, min/max chunk sizes, trim
//! lengths), mempool allocation, RLE (separate file `array_store_rle.cc`).

use std::collections::HashMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/array_store.cc";
pub const ORIGINAL_LINES: u32 = 2033;
pub const STATUS: &str = "written-partial";

/// Original: `enum class HashSize` — widest integer the stride divides by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashSize {
    U8 = 1,
    U16 = 2,
    U32 = 4,
    U64 = 8,
    U96 = 12,
    U128 = 16,
}
impl HashSize {
    /// Selection logic from `BLI_array_store_create`.
    fn for_stride(stride: u32) -> Self {
        for size in [Self::U128, Self::U96, Self::U64, Self::U32, Self::U16] {
            if stride % size as u32 == 0 {
                return size;
            }
        }
        Self::U8
    }
}

/// Original: `struct BArrayInfo`.
#[derive(Debug, Clone, Copy)]
pub struct BArrayInfo {
    pub chunk_stride: u32,
    pub hash_size: HashSize,
    pub chunk_byte_size: usize,
}

/// Original: `struct BChunk` — shared, ref-counted chunk data.
#[derive(Debug)]
struct BChunk {
    data: Rc<[u8]>,
    users: usize,
}

/// Original: `struct BChunkList` — one state's chunk sequence.
#[derive(Debug, Clone)]
struct BChunkList {
    chunk_ids: Vec<usize>,
    total_expanded_size: usize,
}

/// Original: `struct BArrayState` — opaque handle returned by `state_add`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BArrayState(pub usize);

/// Original: `struct BArrayStore`.
#[derive(Debug)]
pub struct BArrayStore {
    info: BArrayInfo,
    chunks: Vec<Option<BChunk>>,
    /// Interning table (original: hash table of `BTableRef`).
    chunk_table: HashMap<Rc<[u8]>, usize>,
    states: Vec<Option<BChunkList>>,
}

impl BArrayStore {
    /// Original: `BLI_array_store_create(stride, chunk_count)`.
    pub fn create(stride: u32, chunk_count: u32) -> Self {
        assert!(stride > 0 && chunk_count > 0);
        let hash_size = HashSize::for_stride(stride);
        assert_eq!(stride % hash_size as u32, 0);
        Self {
            info: BArrayInfo {
                chunk_stride: stride,
                hash_size,
                chunk_byte_size: chunk_count as usize * stride as usize,
            },
            chunks: Vec::new(),
            chunk_table: HashMap::new(),
            states: Vec::new(),
        }
    }
    pub fn info(&self) -> BArrayInfo {
        self.info
    }
    /// Original: `BLI_array_store_clear` (destroy is Drop).
    pub fn clear(&mut self) {
        self.chunks.clear();
        self.chunk_table.clear();
        self.states.clear();
    }
    /// Original: `BLI_array_store_calc_size_expanded_get`.
    pub fn calc_size_expanded_get(&self) -> usize {
        self.states.iter().flatten().map(|s| s.total_expanded_size).sum()
    }
    /// Original: `BLI_array_store_calc_size_compacted_get` — unique chunk
    /// bytes only.
    pub fn calc_size_compacted_get(&self) -> usize {
        self.chunks.iter().flatten().map(|c| c.data.len()).sum()
    }

    fn intern_chunk(&mut self, data: &[u8]) -> usize {
        if let Some(&id) = self.chunk_table.get(data) {
            if let Some(chunk) = &mut self.chunks[id] {
                chunk.users += 1;
                return id;
            }
        }
        let owned: Rc<[u8]> = Rc::from(data);
        let id = match self.chunks.iter().position(|c| c.is_none()) {
            Some(free) => free,
            None => {
                self.chunks.push(None);
                self.chunks.len() - 1
            }
        };
        self.chunks[id] = Some(BChunk { data: owned.clone(), users: 1 });
        self.chunk_table.insert(owned, id);
        id
    }
    fn decref_chunk(&mut self, id: usize) {
        let chunk = self.chunks[id].as_mut().expect("chunk alive");
        chunk.users -= 1;
        if chunk.users == 0 {
            let data = self.chunks[id].take().unwrap().data;
            self.chunk_table.remove(&data);
        }
    }

    /// Original: `BLI_array_store_state_add(bs, data, data_len, reference)`.
    /// `data.len()` must be a multiple of the stride. When `reference` is
    /// given, unchanged aligned chunk runs are reused from it directly
    /// (original: `bchunk_list_from_data_merge`); all other chunks are
    /// deduplicated through the interning table.
    pub fn state_add(&mut self, data: &[u8], reference: Option<BArrayState>) -> BArrayState {
        assert_eq!(data.len() % self.info.chunk_stride as usize, 0);
        let chunk_size = self.info.chunk_byte_size;
        // Snapshot reference chunk ids + their byte ranges for run reuse.
        let ref_chunks: Vec<(usize, usize, usize)> = reference
            .and_then(|r| self.states.get(r.0).and_then(|s| s.as_ref()))
            .map(|list| {
                let mut offset = 0;
                list.chunk_ids
                    .iter()
                    .map(|&id| {
                        let len = self.chunks[id].as_ref().unwrap().data.len();
                        let entry = (id, offset, len);
                        offset += len;
                        entry
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut chunk_ids = Vec::new();
        let mut offset = 0;
        while offset < data.len() {
            // Reuse a reference chunk starting exactly here if bytes match.
            let reused = ref_chunks.iter().find(|&&(id, ref_offset, len)| {
                ref_offset == offset
                    && offset + len <= data.len()
                    && &*self.chunks[id].as_ref().unwrap().data == &data[offset..offset + len]
            });
            match reused {
                Some(&(id, _, len)) => {
                    self.chunks[id].as_mut().unwrap().users += 1;
                    chunk_ids.push(id);
                    offset += len;
                }
                None => {
                    let end = (offset + chunk_size).min(data.len());
                    let id = self.intern_chunk(&data[offset..end]);
                    chunk_ids.push(id);
                    offset = end;
                }
            }
        }
        let list = BChunkList { chunk_ids, total_expanded_size: data.len() };
        let state_id = match self.states.iter().position(|s| s.is_none()) {
            Some(free) => free,
            None => {
                self.states.push(None);
                self.states.len() - 1
            }
        };
        self.states[state_id] = Some(list);
        BArrayState(state_id)
    }

    /// Original: `BLI_array_store_state_remove` — frees unused chunks;
    /// states may be removed in any order.
    pub fn state_remove(&mut self, state: BArrayState) {
        let list = self.states[state.0].take().expect("state exists");
        for id in list.chunk_ids {
            self.decref_chunk(id);
        }
    }
    fn state_list(&self, state: BArrayState) -> &BChunkList {
        self.states[state.0].as_ref().expect("state exists")
    }
    /// Original: `BLI_array_store_state_size_get`.
    pub fn state_size_get(&self, state: BArrayState) -> usize {
        self.state_list(state).total_expanded_size
    }
    /// Original: `BLI_array_store_state_data_get(state, data)`.
    pub fn state_data_get(&self, state: BArrayState, data: &mut [u8]) {
        assert_eq!(data.len(), self.state_size_get(state));
        let mut offset = 0;
        for &id in &self.state_list(state).chunk_ids.clone() {
            let chunk = &self.chunks[id].as_ref().unwrap().data;
            data[offset..offset + chunk.len()].copy_from_slice(chunk);
            offset += chunk.len();
        }
    }
    /// Original: `BLI_array_store_state_data_get_alloc(state, &r_data_len)`.
    pub fn state_data_get_alloc(&self, state: BArrayState) -> Vec<u8> {
        let mut data = vec![0u8; self.state_size_get(state)];
        self.state_data_get(state, &mut data);
        data
    }
    /// Original: `BLI_array_store_is_valid` (test helper): chunk refcounts
    /// match state references and expanded sizes add up.
    pub fn is_valid(&self) -> bool {
        let mut expected_users = vec![0usize; self.chunks.len()];
        for list in self.states.iter().flatten() {
            let mut total = 0;
            for &id in &list.chunk_ids {
                match &self.chunks[id] {
                    Some(chunk) => {
                        expected_users[id] += 1;
                        total += chunk.data.len();
                    }
                    None => return false,
                }
            }
            if total != list.total_expanded_size {
                return false;
            }
        }
        self.chunks.iter().enumerate().all(|(id, chunk)| match chunk {
            Some(chunk) => chunk.users == expected_users[id] && chunk.users > 0,
            None => expected_users[id] == 0,
        })
    }
    /// Number of live unique chunks (diagnostic; original mempool count).
    pub fn chunk_count_live(&self) -> usize {
        self.chunks.iter().flatten().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedup_and_roundtrip() {
        let mut store = BArrayStore::create(4, 4); // 16-byte chunks
        let a: Vec<u8> = (0..64u8).collect();
        let mut b = a.clone();
        b[20] = 255; // one chunk differs
        let sa = store.state_add(&a, None);
        let sb = store.state_add(&b, Some(sa));
        assert_eq!(store.state_data_get_alloc(sa), a);
        assert_eq!(store.state_data_get_alloc(sb), b);
        assert_eq!(store.calc_size_expanded_get(), 128);
        // 4 chunks for a + 1 new chunk for b.
        assert_eq!(store.calc_size_compacted_get(), 5 * 16);
        assert!(store.is_valid());
        store.state_remove(sa);
        assert_eq!(store.state_data_get_alloc(sb), b);
        assert_eq!(store.calc_size_compacted_get(), 4 * 16);
        assert!(store.is_valid());
        store.clear();
        assert_eq!(store.calc_size_expanded_get(), 0);
    }
    #[test]
    fn empty_and_partial_chunk() {
        let mut store = BArrayStore::create(1, 8);
        let empty = store.state_add(&[], None);
        assert_eq!(store.state_size_get(empty), 0);
        let s = store.state_add(&[1, 2, 3], None);
        assert_eq!(store.state_data_get_alloc(s), vec![1, 2, 3]);
        assert_eq!(store.info().hash_size, HashSize::U8);
        assert_eq!(BArrayStore::create(12, 2).info().hash_size, HashSize::U96);
    }
}
