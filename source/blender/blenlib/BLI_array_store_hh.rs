//! Rust port of upstream Blender file `source/blender/blenlib/BLI_array_store.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_array_store.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 131;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Deduplicating store for many similar arrays (`BArrayStore`): arrays
//! are split into chunks of `chunk_count` elements; identical chunks are
//! stored once and shared between states. Also the RLE codec declared
//! here (format-compatible with `array_store_rle.cc`).

use std::collections::HashMap;
use std::rc::Rc;

struct BChunk {
    data: Rc<[u8]>,
    users: usize,
}

/// Handle to a stored array (`BArrayState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BArrayState(pub usize);

struct State {
    chunks: Vec<usize>,
    size: usize,
}

pub struct BArrayStore {
    stride: usize,
    chunk_count: usize,
    chunks: Vec<Option<BChunk>>,
    chunk_lookup: HashMap<Vec<u8>, usize>,
    states: Vec<Option<State>>,
}

impl BArrayStore {
    pub fn create(stride: u32, chunk_count: u32) -> Self {
        assert!(stride > 0 && chunk_count > 0);
        Self {
            stride: stride as usize,
            chunk_count: chunk_count as usize,
            chunks: Vec::new(),
            chunk_lookup: HashMap::new(),
            states: Vec::new(),
        }
    }
    pub fn clear(&mut self) {
        self.chunks.clear();
        self.chunk_lookup.clear();
        self.states.clear();
    }
    fn chunk_size_bytes(&self) -> usize { self.stride * self.chunk_count }
    /// Total size if every state were expanded.
    pub fn calc_size_expanded_get(&self) -> usize {
        self.states.iter().flatten().map(|s| s.size).sum()
    }
    /// Size of the deduplicated chunk data.
    pub fn calc_size_compacted_get(&self) -> usize {
        self.chunks.iter().flatten().map(|c| c.data.len()).sum()
    }
    fn intern_chunk(&mut self, data: &[u8]) -> usize {
        if let Some(&index) = self.chunk_lookup.get(data) {
            self.chunks[index].as_mut().unwrap().users += 1;
            return index;
        }
        let index = self.chunks.len();
        self.chunks.push(Some(BChunk { data: Rc::from(data), users: 1 }));
        self.chunk_lookup.insert(data.to_vec(), index);
        index
    }
    /// Store `data`; `state_reference` (typically the previous state) is
    /// accepted for API compatibility -- chunk sharing is found by content
    /// here rather than by diffing against the reference.
    pub fn state_add(&mut self, data: &[u8], _state_reference: Option<BArrayState>) -> BArrayState {
        let chunk_bytes = self.chunk_size_bytes();
        let mut chunk_indices = Vec::new();
        for chunk in data.chunks(chunk_bytes) {
            chunk_indices.push(self.intern_chunk(chunk));
        }
        let index = self.states.len();
        self.states.push(Some(State { chunks: chunk_indices, size: data.len() }));
        BArrayState(index)
    }
    pub fn state_remove(&mut self, state: BArrayState) {
        if let Some(state) = self.states[state.0].take() {
            for index in state.chunks {
                let chunk = self.chunks[index].as_mut().unwrap();
                chunk.users -= 1;
                if chunk.users == 0 {
                    let data = chunk.data.to_vec();
                    self.chunks[index] = None;
                    self.chunk_lookup.remove(&data);
                }
            }
        }
    }
    pub fn state_size_get(&self, state: BArrayState) -> usize {
        self.states[state.0].as_ref().expect("live state").size
    }
    pub fn state_data_get(&self, state: BArrayState, data: &mut [u8]) {
        let state = self.states[state.0].as_ref().expect("live state");
        assert!(data.len() >= state.size);
        let mut offset = 0;
        for &index in &state.chunks {
            let chunk = &self.chunks[index].as_ref().unwrap().data;
            data[offset..offset + chunk.len()].copy_from_slice(chunk);
            offset += chunk.len();
        }
    }
    pub fn state_data_get_alloc(&self, state: BArrayState) -> Vec<u8> {
        let mut data = vec![0u8; self.state_size_get(state)];
        self.state_data_get(state, &mut data);
        data
    }
    /// Consistency check (tests only upstream).
    pub fn is_valid(&self) -> bool {
        let mut counted_users = vec![0usize; self.chunks.len()];
        for state in self.states.iter().flatten() {
            let size: usize = state.chunks.iter()
                .map(|&i| self.chunks[i].as_ref().map_or(0, |c| c.data.len()))
                .sum();
            if size != state.size {
                return false;
            }
            for &index in &state.chunks {
                counted_users[index] += 1;
            }
        }
        self.chunks.iter().enumerate().all(|(i, chunk)| match chunk {
            Some(chunk) => chunk.users == counted_users[i] && chunk.users > 0,
            None => counted_users[i] == 0,
        })
    }
}

/// RLE span threshold: runs at least this long are span-encoded
/// (`sizeof(RLE_Literal)` = two `usize` on 64-bit).
pub const RLE_SKIP_THRESHOLD: usize = 2 * std::mem::size_of::<usize>();

/// Encode `data_dec`. Format: sequence of records, each either
/// `[span_size: usize != 0][value: u8]` for a run, or
/// `[0: usize][literal_len: usize][bytes]`; terminated by two zero
/// `usize`s. `extra_size` zero bytes are prepended (not counted in the
/// returned length, matching upstream's contract).
pub fn array_store_rle_encode(data_dec: &[u8], extra_size: usize) -> (Vec<u8>, usize) {
    let mut out = vec![0u8; extra_size];
    let mut i = 0usize;
    while i < data_dec.len() {
        // Measure the run starting at i.
        let value = data_dec[i];
        let mut run_end = i + 1;
        while run_end < data_dec.len() && data_dec[run_end] == value {
            run_end += 1;
        }
        if run_end - i >= RLE_SKIP_THRESHOLD {
            out.extend_from_slice(&(run_end - i).to_ne_bytes());
            out.push(value);
            i = run_end;
        } else {
            // Literal until the next long run (or end).
            let literal_start = i;
            i = run_end;
            while i < data_dec.len() {
                let v = data_dec[i];
                let mut end = i + 1;
                while end < data_dec.len() && data_dec[end] == v {
                    end += 1;
                }
                if end - i >= RLE_SKIP_THRESHOLD {
                    break;
                }
                i = end;
            }
            let literal = &data_dec[literal_start..i];
            out.extend_from_slice(&0usize.to_ne_bytes());
            out.extend_from_slice(&literal.len().to_ne_bytes());
            out.extend_from_slice(literal);
        }
    }
    out.extend_from_slice(&0usize.to_ne_bytes());
    out.extend_from_slice(&0usize.to_ne_bytes());
    let enc_len = out.len() - extra_size;
    (out, enc_len)
}

/// Decode into `data_dec` (exact decoded length). Panics on corrupt input
/// in debug checks of the consumed lengths, like upstream asserts.
pub fn array_store_rle_decode(data_enc: &[u8], data_dec: &mut [u8]) {
    let mut ofs_enc = 0usize;
    let mut ofs_dec = 0usize;
    loop {
        let span_size = usize::from_ne_bytes(
            data_enc[ofs_enc..ofs_enc + 8].try_into().unwrap());
        ofs_enc += std::mem::size_of::<usize>();
        if span_size != 0 {
            let value = data_enc[ofs_enc];
            ofs_enc += 1;
            data_dec[ofs_dec..ofs_dec + span_size].fill(value);
            ofs_dec += span_size;
        } else {
            let literal_len = usize::from_ne_bytes(
                data_enc[ofs_enc..ofs_enc + 8].try_into().unwrap());
            ofs_enc += std::mem::size_of::<usize>();
            if literal_len == 0 {
                break;
            }
            data_dec[ofs_dec..ofs_dec + literal_len]
                .copy_from_slice(&data_enc[ofs_enc..ofs_enc + literal_len]);
            ofs_enc += literal_len;
            ofs_dec += literal_len;
        }
    }
    debug_assert_eq!(ofs_enc, data_enc.len());
    debug_assert_eq!(ofs_dec, data_dec.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedup_store() {
        let mut store = BArrayStore::create(4, 2); // 8-byte chunks
        let a = store.state_add(&[1u8; 16], None);
        let b = store.state_add(&[1u8; 8].iter().chain(&[2u8; 8]).cloned().collect::<Vec<_>>(),
                                Some(a));
        assert_eq!(store.calc_size_expanded_get(), 32);
        assert_eq!(store.calc_size_compacted_get(), 16); // [1;8] shared
        assert!(store.is_valid());
        assert_eq!(store.state_data_get_alloc(b)[8], 2);
        store.state_remove(a);
        assert_eq!(store.calc_size_compacted_get(), 16);
        store.state_remove(b);
        assert_eq!(store.calc_size_compacted_get(), 0);
        assert!(store.is_valid());
    }
    #[test]
    fn rle_round_trip() {
        let mut data = vec![7u8; 100];
        data.extend_from_slice(b"hello world, hello");
        data.extend_from_slice(&[9u8; 3]);
        data.extend_from_slice(&[0u8; 1000]);
        let (encoded, enc_len) = array_store_rle_encode(&data, 0);
        assert_eq!(enc_len, encoded.len());
        assert!(encoded.len() < data.len());
        let mut decoded = vec![0u8; data.len()];
        array_store_rle_decode(&encoded, &mut decoded);
        assert_eq!(decoded, data);
        // Single value: header + span record + terminator.
        let (encoded, _) = array_store_rle_encode(&[5u8; 50], 4);
        assert_eq!(encoded.len(), 4 + 9 + 16);
        let mut decoded = vec![0u8; 50];
        array_store_rle_decode(&encoded[4..], &mut decoded);
        assert_eq!(decoded, vec![5u8; 50]);
        // Empty input is just the terminator.
        let (encoded, _) = array_store_rle_encode(&[], 0);
        assert_eq!(encoded.len(), 16);
    }
}
