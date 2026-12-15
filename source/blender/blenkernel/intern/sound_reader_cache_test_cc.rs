//! Tests for the sound-reader cache, mirroring the upstream cases:
//! reuse with an idle cap, discard, move semantics, lease outliving cache.

use std::sync::{Arc, Mutex};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/sound_reader_cache_test.cc";
pub const ORIGINAL_LINES: u32 = 147;
pub const STATUS: &str = "written";

const MAX_IDLE_READERS: usize = 2;

#[derive(Default)]
pub struct ReaderControl {
    pub readers_created: usize,
    pub live_readers: usize,
}

/// Reader whose destruction decrements the live counter, like the
/// upstream counting wrapper around a one-sample mono stream buffer.
pub struct CountingReader {
    control: Arc<Mutex<ReaderControl>>,
    pub sample: f32,
}
impl Drop for CountingReader {
    fn drop(&mut self) { self.control.lock().unwrap().live_readers -= 1; }
}

pub struct CountingSound {
    pub control: Arc<Mutex<ReaderControl>>,
}
impl CountingSound {
    pub fn new() -> Self { Self { control: Arc::new(Mutex::new(ReaderControl::default())) } }
    fn create_reader(&self) -> CountingReader {
        let mut control = self.control.lock().unwrap();
        control.readers_created += 1;
        control.live_readers += 1;
        CountingReader { control: Arc::clone(&self.control), sample: 0.0 }
    }
    pub fn created(&self) -> usize { self.control.lock().unwrap().readers_created }
    pub fn live(&self) -> usize { self.control.lock().unwrap().live_readers }
}

struct CacheState {
    sound: Arc<CountingSound>,
    idle: Mutex<Vec<CountingReader>>,
}
impl CacheState {
    fn release(&self, reader: Option<CountingReader>) {
        if let Some(reader) = reader {
            let mut idle = self.idle.lock().unwrap();
            if idle.len() < MAX_IDLE_READERS { idle.push(reader); }
        }
    }
}

pub struct Lease {
    state: Option<Arc<CacheState>>,
    reader: Option<CountingReader>,
}
impl Default for Lease {
    fn default() -> Self { Self { state: None, reader: None } }
}
impl Lease {
    pub fn is_valid(&self) -> bool { self.reader.is_some() }
    pub fn discard(&mut self) { self.reader = None; self.state = None; }
    fn release(&mut self) {
        if let Some(state) = self.state.take() { state.release(self.reader.take()); }
    }
    pub fn assign(&mut self, mut other: Self) {
        self.release();
        self.state = other.state.take();
        self.reader = other.reader.take();
    }
}
impl Drop for Lease {
    fn drop(&mut self) { self.release(); }
}

pub struct Cache { state: Arc<CacheState> }
impl Cache {
    pub fn new(sound: Arc<CountingSound>) -> Self {
        Self { state: Arc::new(CacheState { sound, idle: Mutex::new(Vec::new()) }) }
    }
    pub fn acquire(&self) -> Lease {
        let state = Arc::clone(&self.state);
        let reader = state.idle.lock().unwrap().pop()
            .unwrap_or_else(|| state.sound.create_reader());
        Lease { state: Some(state), reader: Some(reader) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reuses_reader_and_limits_idle_readers() {
        let sound = Arc::new(CountingSound::new());
        let cache = Cache::new(Arc::clone(&sound));
        { assert!(cache.acquire().is_valid()); }
        { assert!(cache.acquire().is_valid()); }
        assert_eq!(sound.created(), 1);
        let first = cache.acquire();
        let second = cache.acquire();
        let third = cache.acquire();
        assert!(first.is_valid() && second.is_valid() && third.is_valid());
        assert_eq!(sound.created(), 3);
        drop(first); drop(second); drop(third);
        assert_eq!(sound.live(), 2);
        let reused_first = cache.acquire();
        let reused_second = cache.acquire();
        assert!(reused_first.is_valid() && reused_second.is_valid());
        assert_eq!(sound.created(), 3);
    }
    #[test]
    fn discard_destroys_reader() {
        let sound = Arc::new(CountingSound::new());
        let cache = Cache::new(Arc::clone(&sound));
        {
            let mut lease = cache.acquire();
            assert!(lease.is_valid());
            lease.discard();
            assert!(!lease.is_valid());
        }
        assert_eq!(sound.live(), 0);
        assert!(cache.acquire().is_valid());
        assert_eq!(sound.created(), 2);
    }
    #[test]
    fn move_operations_return_each_reader_once() {
        let sound = Arc::new(CountingSound::new());
        let cache = Cache::new(Arc::clone(&sound));
        let mut first = cache.acquire();
        assert!(first.is_valid());
        let mut moved = Lease::default();
        moved.assign(std::mem::take(&mut first));
        assert!(!first.is_valid());
        let mut second = cache.acquire();
        assert!(second.is_valid());
        moved.assign(std::mem::take(&mut second));
        assert!(!second.is_valid());
        drop(moved);
        let reused_first = cache.acquire();
        let reused_second = cache.acquire();
        assert!(reused_first.is_valid() && reused_second.is_valid());
        assert_eq!(sound.created(), 2);
    }
    #[test]
    fn lease_outlives_cache() {
        let sound = Arc::new(CountingSound::new());
        let cache = Arc::new(Cache::new(Arc::clone(&sound)));
        let lease = cache.acquire();
        assert!(lease.is_valid());
        drop(cache);
        assert_eq!(sound.live(), 1);
        drop(lease);
        assert_eq!(sound.live(), 0);
    }
}
