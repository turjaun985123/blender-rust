//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/movie_reader_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: MOV_* decoding, mutex/thread-local owner and timestamp as explicit state; scoring/eviction/reservation ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/movie_reader_cache.cc";
pub const ORIGINAL_LINES: u32 = 539;
pub const STATUS: &str = "written-partial";

pub const MAX_ENTRIES: usize = 16;
pub const STALE_AFTER_TIMESTAMPS: u64 = 8;
pub const BACKWARD_SEEK_PENALTY: i32 = 32;
pub const IMB_PROXY_NONE: i32 = 0;
pub const SEQ_USE_VIEWS: u32 = 1 << 29;
pub const SEQ_DEINTERLACE: u32 = 1 << 4;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBuf { pub width: i32, pub height: i32, pub frame_index: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovieReader {
    pub filepath: String,
    pub initialized: bool,
    pub valid: bool,
    pub frame_index: i32,
    pub multiview_suffix: String,
    pub proxy_dir: String,
    pub deinterlace: bool,
    pub stream_index: i32,
    pub colorspace: String,
}
impl MovieReader {
    pub fn open(filepath: &str, deinterlace: bool, stream_index: i32,
                colorspace: &str, file_exists: bool) -> Option<Self> {
        if !file_exists { return None; }
        Some(Self { filepath: filepath.to_string(), initialized: false, valid: true,
                    frame_index: -1, multiview_suffix: String::new(),
                    proxy_dir: String::new(), deinterlace, stream_index,
                    colorspace: colorspace.to_string() })
    }
    pub fn is_initialized_and_valid(&self) -> bool { self.initialized && self.valid }
    pub fn decode_frame(&mut self, frame_index: i32, _proxy_size: i32) -> Option<ImBuf> {
        if !self.valid { return None; }
        self.initialized = true;
        self.frame_index = frame_index;
        Some(ImBuf { width: 0, height: 0, frame_index })
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovieReaderKey {
    pub source_filepath: String,
    pub multiview_filepath: String,
    pub colorspace: String,
    pub proxy_dir: String,
    pub multiview_suffix: String,
    pub deinterlace: bool,
    pub stream_index: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovieReaderCacheEntry {
    pub key: MovieReaderKey,
    pub reader: Option<MovieReader>,
    pub frame_index: i32,
    pub timestamp: u64,
    pub owner: u64,
    pub is_accessed: bool,
    pub invalidated: bool,
}
#[derive(Clone, Debug, Default)]
pub struct MovieReaderCache {
    pub entries: Vec<MovieReaderCacheEntry>,
    pub timestamp_counter: u64,
}
impl MovieReaderCache {
    pub fn new() -> Self { Self::default() }
    fn remove_oldest_stale_entry(&mut self) -> bool {
        let mut oldest: Option<usize> = None;
        for (i, entry) in self.entries.iter().enumerate() {
            let age = self.timestamp_counter.saturating_sub(entry.timestamp);
            if entry.is_accessed || age < STALE_AFTER_TIMESTAMPS { continue; }
            if oldest.map_or(true, |o| entry.timestamp < self.entries[o].timestamp) {
                oldest = Some(i);
            }
        }
        match oldest {
            Some(i) => { self.entries.remove(i); true }
            None => false,
        }
    }
    fn remove_excess_entries(&mut self) {
        while self.entries.len() > MAX_ENTRIES {
            if !self.remove_oldest_stale_entry() { break; }
        }
    }
    fn reader_open(&mut self, index: usize, file_exists: bool) {
        let entry = &mut self.entries[index];
        if entry.reader.is_some() { return; }
        let filepath = if entry.key.multiview_filepath.is_empty() {
            entry.key.source_filepath.clone()
        } else {
            entry.key.multiview_filepath.clone()
        };
        entry.reader = MovieReader::open(&filepath, entry.key.deinterlace,
                                         entry.key.stream_index,
                                         &entry.key.colorspace, file_exists);
        if let Some(reader) = &mut entry.reader {
            reader.proxy_dir = entry.key.proxy_dir.clone();
            reader.multiview_suffix = entry.key.multiview_suffix.clone();
        }
        // Multiview readers must prove initialization at open time.
        let needs_init_check = !entry.key.multiview_filepath.is_empty();
        if needs_init_check && !self.reader_ensure_initialized(index) {
            self.entries[index].reader = None;
        }
    }
    fn reader_ensure_initialized(&mut self, index: usize) -> bool {
        let entry = &mut self.entries[index];
        match &mut entry.reader {
            None => false,
            Some(reader) => {
                if reader.is_initialized_and_valid() { return true; }
                if reader.decode_frame(0, IMB_PROXY_NONE).is_none() { return false; }
                entry.frame_index = 0;
                reader.is_initialized_and_valid()
            }
        }
    }
    /// Acquire reserved reader for this owner/timestamp: prefer closest
    /// frame position, backward seeks penalized 32x. Entries used in the
    /// current timestamp stay reserved for other strips of this frame.
    pub fn acquire(&mut self, key: &MovieReaderKey, frame_index: i32, timestamp: u64,
                   owner: u64, file_exists: bool) -> Option<usize> {
        if self.timestamp_counter != timestamp {
            self.timestamp_counter = timestamp;
            self.remove_excess_entries();
        }
        let mut best: Option<usize> = None;
        let mut best_score = i32::MAX;
        for (i, candidate) in self.entries.iter().enumerate() {
            if candidate.is_accessed || candidate.invalidated
                || candidate.owner != owner
                || candidate.timestamp == self.timestamp_counter
                || &candidate.key != key {
                continue;
            }
            let distance = frame_index - candidate.frame_index;
            let score = if distance >= 0 { distance }
                        else { -distance * BACKWARD_SEEK_PENALTY };
            if score < best_score {
                best = Some(i);
                best_score = score;
            }
        }
        let index = match best {
            Some(i) => i,
            None => {
                if self.entries.len() >= MAX_ENTRIES {
                    self.remove_oldest_stale_entry();
                }
                self.entries.push(MovieReaderCacheEntry {
                    key: key.clone(), owner, frame_index: -1, ..Default::default() });
                self.entries.len() - 1
            }
        };
        self.entries[index].is_accessed = true;
        self.entries[index].timestamp = self.timestamp_counter;
        self.reader_open(index, file_exists);
        Some(index)
    }
    /// Frame-independent acquire: any free matching reader, preferring
    /// initialized ones, then most recently used.
    pub fn acquire_any(&mut self, key: &MovieReaderKey, owner: u64,
                       file_exists: bool) -> Option<usize> {
        let mut best: Option<usize> = None;
        let mut best_initialized = false;
        for (i, candidate) in self.entries.iter().enumerate() {
            if candidate.is_accessed || candidate.invalidated
                || &candidate.key != key {
                continue;
            }
            let initialized = candidate.reader.as_ref()
                .map_or(false, |r| r.is_initialized_and_valid());
            let better = match best {
                None => true,
                Some(b) => (initialized && !best_initialized)
                    || (initialized == best_initialized
                        && candidate.timestamp > self.entries[b].timestamp),
            };
            if better {
                best = Some(i);
                best_initialized = initialized;
            }
        }
        let index = match best {
            Some(i) => i,
            None => {
                self.entries.push(MovieReaderCacheEntry {
                    key: key.clone(), owner, frame_index: -1, ..Default::default() });
                self.entries.len() - 1
            }
        };
        self.entries[index].is_accessed = true;
        self.reader_open(index, file_exists);
        if !self.reader_ensure_initialized(index) {
            self.entries[index].reader = None;
            self.entries[index].invalidated = true;
        }
        Some(index)
    }
    pub fn release(&mut self, index: usize) {
        if index >= self.entries.len() { return; }
        self.entries[index].is_accessed = false;
        if self.entries[index].invalidated {
            self.entries.remove(index);
        }
    }
    pub fn invalidate(&mut self, source_filepath: &str) {
        let mut i = self.entries.len();
        while i > 0 {
            i -= 1;
            if self.entries[i].key.source_filepath != source_filepath { continue; }
            if self.entries[i].is_accessed {
                self.entries[i].invalidated = true;
            } else {
                self.entries.remove(i);
            }
        }
    }
    pub fn clear(&mut self) {
        let mut i = self.entries.len();
        while i > 0 {
            i -= 1;
            if self.entries[i].is_accessed {
                self.entries[i].invalidated = true;
            } else {
                self.entries.remove(i);
            }
        }
    }
    pub fn decode_frame(&mut self, index: usize, frame_index: i32, proxy_size: i32)
        -> Option<ImBuf> {
        let entry = self.entries.get_mut(index)?;
        let result = entry.reader.as_mut()?.decode_frame(frame_index, proxy_size);
        if result.is_some() { entry.frame_index = frame_index; }
        result
    }
    pub fn accessor_valid(&self, index: usize) -> bool {
        self.entries.get(index).map_or(false, |e| e.reader.is_some())
    }
    pub fn uses_multiview_filepath(&self, index: usize) -> bool {
        self.entries.get(index)
            .map_or(false, |e| !e.key.multiview_filepath.is_empty())
    }
}
/// Global timestamp/owner counters (atomics + thread-locals upstream).
#[derive(Clone, Debug, Default)]
pub struct MovieReaderGlobals {
    pub next_timestamp: u64,
    pub current_timestamp: u64,
    pub next_owner: u64,
    pub current_owner: u64,
}
impl MovieReaderGlobals {
    pub fn timestamp_bump(&mut self) {
        self.next_timestamp += 1;
        self.current_timestamp = self.next_timestamp;
    }
    pub fn current_owner_get(&mut self) -> u64 {
        if self.current_owner == 0 {
            self.next_owner += 1;
            self.current_owner = self.next_owner;
        }
        self.current_owner
    }
}
pub fn movie_reader_key_get(source_filepath: &str, multiview_filepath: &str,
                            multiview_suffix: &str, colorspace: &str, proxy_dir: &str,
                            strip_flag: u32, stream_index: i32) -> MovieReaderKey {
    MovieReaderKey {
        source_filepath: source_filepath.to_string(),
        multiview_filepath: multiview_filepath.to_string(),
        colorspace: colorspace.to_string(),
        proxy_dir: proxy_dir.to_string(),
        multiview_suffix: multiview_suffix.to_string(),
        deinterlace: strip_flag & SEQ_DEINTERLACE != 0,
        stream_index,
    }
}
/// Can all required readers open? Multiview-individual checks every view,
/// falling back to the base filepath.
pub fn movie_reader_cache_can_produce_frames(cache: &mut MovieReaderCache,
                                             base_key: &MovieReaderKey,
                                             view_keys: &[MovieReaderKey],
                                             owner: u64, files_exist: bool) -> bool {
    if !view_keys.is_empty() {
        let mut all_open = true;
        let mut held = Vec::new();
        for key in view_keys {
            match cache.acquire_any(key, owner, files_exist) {
                Some(i) => {
                    if !cache.uses_multiview_filepath(i) {
                        let valid = cache.accessor_valid(i);
                        cache.release(i);
                        return valid;
                    }
                    all_open = all_open && cache.accessor_valid(i);
                    held.push(i);
                    if !all_open { break; }
                }
                None => { all_open = false; break; }
            }
        }
        for i in held.into_iter().rev() { cache.release(i); }
        if all_open { return true; }
    }
    match cache.acquire_any(base_key, owner, files_exist) {
        Some(i) => {
            let valid = cache.accessor_valid(i);
            cache.release(i);
            valid
        }
        None => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn key() -> MovieReaderKey {
        movie_reader_key_get("/a.mov", "", "", "sRGB", "", 0, 0)
    }
    #[test]
    fn reservation_and_scoring() {
        let mut cache = MovieReaderCache::new();
        let k = key();
        let first = cache.acquire(&k, 100, 1, 1, true).unwrap();
        cache.decode_frame(first, 100, IMB_PROXY_NONE);
        cache.release(first);
        // Same timestamp: entry reserved, a second reader is created.
        let second = cache.acquire(&k, 101, 1, 1, true).unwrap();
        assert_ne!(first, second);
        cache.release(second);
        // Next timestamp: closest reader (frame 100) wins for frame 102.
        let third = cache.acquire(&k, 102, 2, 1, true).unwrap();
        assert_eq!(third, first);
        cache.release(third);
        cache.invalidate("/a.mov");
        assert!(cache.entries.is_empty());
    }
    #[test]
    fn acquire_any_initializes() {
        let mut cache = MovieReaderCache::new();
        let i = cache.acquire_any(&key(), 1, true).unwrap();
        assert!(cache.accessor_valid(i));
        cache.release(i);
        assert!(movie_reader_cache_can_produce_frames(
            &mut cache, &key(), &[], 1, true));
    }
}
