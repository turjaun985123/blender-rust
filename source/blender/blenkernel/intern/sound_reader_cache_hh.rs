//! Reusable sound-reader cache interface.
//!
//! A lease owns one reader exclusively. Dropping the lease returns the
//! reader to a small idle pool (at most two readers); discarding it drops
//! the reader instead, for use after a failed read may have corrupted its
//! position. The shared state outlives the cache object itself, so a lease
//! can still return its reader after the cache was replaced.

use std::sync::{Arc, Mutex};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/sound_reader_cache.hh";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

/// Maximum number of idle readers kept for reuse.
pub const MAX_IDLE_READERS: usize = 2;

/// A readable stream of interleaved float samples (Audaspace `IReader`).
pub trait Reader: Send {
    fn specs(&self) -> (i32, i32); // (rate, channels)
    fn length(&self) -> i64;
    fn seek(&mut self, position: i64);
    /// Fill `buffer` with up to `length` frames; returns frames read and
    /// whether the end of the stream was reached.
    fn read(&mut self, length: usize, buffer: &mut [f32]) -> (usize, bool);
}

/// A sound that can create independent readers (Audaspace `ISound`).
pub trait Sound: Send + Sync {
    type Reader: Reader;
    fn create_reader(&self) -> Option<Self::Reader>;
}

pub struct SoundReaderCacheState<S: Sound> {
    sound: Option<Arc<S>>,
    idle_readers: Mutex<Vec<S::Reader>>,
}

impl<S: Sound> SoundReaderCacheState<S> {
    fn release(&self, reader: Option<S::Reader>) {
        if let Some(reader) = reader {
            let mut idle = self.idle_readers.lock().unwrap();
            if idle.len() < MAX_IDLE_READERS {
                idle.push(reader);
            }
        }
    }
}

/// Exclusive access to a reader; returns it to the cache on drop.
pub struct SoundReaderLease<S: Sound> {
    state: Option<Arc<SoundReaderCacheState<S>>>,
    reader: Option<S::Reader>,
}

impl<S: Sound> Default for SoundReaderLease<S> {
    fn default() -> Self { Self { state: None, reader: None } }
}

impl<S: Sound> SoundReaderLease<S> {
    pub fn is_valid(&self) -> bool { self.reader.is_some() }
    pub fn reader(&self) -> Option<&S::Reader> { self.reader.as_ref() }
    pub fn reader_mut(&mut self) -> Option<&mut S::Reader> { self.reader.as_mut() }
    /// Destroy the reader instead of returning it to the cache.
    pub fn discard(&mut self) { self.reader = None; self.state = None; }
    fn release(&mut self) {
        if let Some(state) = self.state.take() {
            state.release(self.reader.take());
        }
    }
}

impl<S: Sound> Drop for SoundReaderLease<S> {
    fn drop(&mut self) { self.release(); }
}

/// Runtime-only reusable reader state associated with a sound runtime.
/// Active readers belong to leases, not to the idle pool.
pub struct SoundReaderCache<S: Sound> {
    state: Arc<SoundReaderCacheState<S>>,
}

impl<S: Sound> SoundReaderCache<S> {
    pub fn new(sound: Option<Arc<S>>) -> Self {
        Self { state: Arc::new(SoundReaderCacheState { sound, idle_readers: Mutex::new(Vec::new()) }) }
    }
    /// Acquire a reader, reusing an idle one when available. Returns an
    /// empty lease when reader creation fails or there is no sound.
    pub fn acquire(&self) -> SoundReaderLease<S> {
        let state = Arc::clone(&self.state);
        let mut reader = state.idle_readers.lock().unwrap().pop();
        if reader.is_none() {
            if let Some(sound) = &state.sound {
                reader = sound.create_reader();
            }
        }
        match reader {
            Some(reader) => SoundReaderLease { state: Some(state), reader: Some(reader) },
            None => SoundReaderLease::default(),
        }
    }
    pub fn idle_count(&self) -> usize { self.state.idle_readers.lock().unwrap().len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct TestReader;
    impl Reader for TestReader {
        fn specs(&self) -> (i32, i32) { (48000, 1) }
        fn length(&self) -> i64 { 1 }
        fn seek(&mut self, _p: i64) {}
        fn read(&mut self, _l: usize, _b: &mut [f32]) -> (usize, bool) { (0, true) }
    }
    struct TestSound { created: AtomicUsize }
    impl Sound for TestSound {
        type Reader = TestReader;
        fn create_reader(&self) -> Option<TestReader> {
            self.created.fetch_add(1, Ordering::SeqCst);
            Some(TestReader)
        }
    }
    #[test]
    fn lease_reuses_and_empty_without_sound() {
        let sound = Arc::new(TestSound { created: AtomicUsize::new(0) });
        let cache = SoundReaderCache::new(Some(Arc::clone(&sound)));
        assert!(cache.acquire().is_valid());
        assert!(cache.acquire().is_valid());
        assert_eq!(sound.created.load(Ordering::SeqCst), 1);
        let empty: SoundReaderCache<TestSound> = SoundReaderCache::new(None);
        assert!(!empty.acquire().is_valid());
    }
}
