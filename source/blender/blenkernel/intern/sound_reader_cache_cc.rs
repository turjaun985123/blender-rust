//! Implementation of the reusable sound-reader cache: a mutex-guarded
//! idle pool capped at two readers, leases that return their reader on
//! drop, and discard for readers left in an invalid state.

use std::sync::{Arc, Mutex};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/sound_reader_cache.cc";
pub const ORIGINAL_LINES: u32 = 121;
pub const STATUS: &str = "written";

pub const MAX_IDLE_READERS: usize = 2;

pub trait Reader: Send {
    fn specs(&self) -> (i32, i32);
    fn length(&self) -> i64;
    fn seek(&mut self, position: i64);
    fn read(&mut self, length: usize, buffer: &mut [f32]) -> (usize, bool);
}

pub trait Sound: Send + Sync {
    type Reader: Reader;
    fn create_reader(&self) -> Option<Self::Reader>;
}

/// Shared cache state; kept alive by leases so they can return readers
/// after the outer cache has been replaced or destroyed.
pub struct SoundReaderCacheState<S: Sound> {
    sound: Option<Arc<S>>,
    idle_readers: Mutex<Vec<S::Reader>>,
}

impl<S: Sound> SoundReaderCacheState<S> {
    pub fn new(sound: Option<Arc<S>>) -> Self {
        Self { sound, idle_readers: Mutex::new(Vec::new()) }
    }
    fn release(&self, reader: Option<S::Reader>) {
        // A null reader (already discarded/moved) is a no-op; readers
        // beyond the idle cap are dropped here.
        if let Some(reader) = reader {
            let mut idle = self.idle_readers.lock().unwrap();
            if idle.len() < MAX_IDLE_READERS {
                idle.push(reader);
            }
        }
    }
}

pub struct SoundReaderLease<S: Sound> {
    state: Option<Arc<SoundReaderCacheState<S>>>,
    reader: Option<S::Reader>,
}

impl<S: Sound> Default for SoundReaderLease<S> {
    fn default() -> Self { Self { state: None, reader: None } }
}

impl<S: Sound> SoundReaderLease<S> {
    fn new(state: Arc<SoundReaderCacheState<S>>, reader: S::Reader) -> Self {
        Self { state: Some(state), reader: Some(reader) }
    }
    pub fn is_valid(&self) -> bool { self.reader.is_some() }
    pub fn reader(&self) -> Option<&S::Reader> { self.reader.as_ref() }
    pub fn reader_mut(&mut self) -> Option<&mut S::Reader> { self.reader.as_mut() }
    /// Destroy the reader instead of returning it to the cache.
    pub fn discard(&mut self) {
        self.reader = None;
        self.state = None;
    }
    fn release(&mut self) {
        if let Some(state) = self.state.take() {
            state.release(self.reader.take());
        }
    }
    /// Move-assign: the previously held reader returns to its cache first
    /// (Rust move of `other` leaves it empty, matching the C++ move).
    pub fn assign(&mut self, mut other: Self) {
        self.release();
        self.state = other.state.take();
        self.reader = other.reader.take();
    }
}

impl<S: Sound> Drop for SoundReaderLease<S> {
    fn drop(&mut self) { self.release(); }
}

pub struct SoundReaderCache<S: Sound> {
    state: Arc<SoundReaderCacheState<S>>,
}

impl<S: Sound> SoundReaderCache<S> {
    pub fn new(sound: Option<Arc<S>>) -> Self {
        Self { state: Arc::new(SoundReaderCacheState::new(sound)) }
    }
    pub fn acquire(&self) -> SoundReaderLease<S> {
        let state = Arc::clone(&self.state);
        // Reuse the most recently returned reader (LIFO).
        let mut reader = state.idle_readers.lock().unwrap().pop();
        if reader.is_none() {
            if let Some(sound) = &state.sound {
                reader = sound.create_reader();
            }
        }
        match reader {
            Some(reader) => SoundReaderLease::new(state, reader),
            None => SoundReaderLease::default(),
        }
    }
    pub fn idle_count(&self) -> usize { self.state.idle_readers.lock().unwrap().len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    struct R;
    impl Reader for R {
        fn specs(&self) -> (i32, i32) { (48000, 1) }
        fn length(&self) -> i64 { 0 }
        fn seek(&mut self, _p: i64) {}
        fn read(&mut self, _l: usize, _b: &mut [f32]) -> (usize, bool) { (0, true) }
    }
    struct S { created: AtomicUsize }
    impl Sound for S {
        type Reader = R;
        fn create_reader(&self) -> Option<R> { self.created.fetch_add(1, Ordering::SeqCst); Some(R) }
    }
    #[test]
    fn idle_pool_is_capped_and_lifo_reused() {
        let sound = Arc::new(S { created: AtomicUsize::new(0) });
        let cache = SoundReaderCache::new(Some(Arc::clone(&sound)));
        let a = cache.acquire(); let b = cache.acquire(); let c = cache.acquire();
        drop(a); drop(b); drop(c);
        assert_eq!(cache.idle_count(), MAX_IDLE_READERS);
        let _x = cache.acquire(); let _y = cache.acquire();
        assert_eq!(sound.created.load(Ordering::SeqCst), 3);
    }
    #[test]
    fn discard_does_not_pool() {
        let sound = Arc::new(S { created: AtomicUsize::new(0) });
        let cache = SoundReaderCache::new(Some(sound));
        let mut lease = cache.acquire();
        lease.discard();
        assert!(!lease.is_valid());
        drop(lease);
        assert_eq!(cache.idle_count(), 0);
    }
}
