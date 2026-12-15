//! Rust equivalent of upstream `intern/cycles/session/cache_eviction.cpp`.
//! Final renders evict before each tile after the first; viewport renders
//! evict once idle for the delay after navigation stops.
pub const ORIGINAL_PATH: &str = "intern/cycles/session/cache_eviction.cpp";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written";
use std::time::Duration;
#[derive(Debug)]
pub struct CacheEvictionManager {
    pub background: bool, navigating: bool,
    pub viewport_last_activity: f64, pub viewport_was_navigating: bool,
    pub render_tile_count: i32,
}
impl CacheEvictionManager {
    pub const VIEWPORT_EVICTION_DELAY: f64 = 2.0;
    pub fn new(background: bool) -> Self {
        Self { background, navigating: false, viewport_last_activity: 0.0,
               viewport_was_navigating: false, render_tile_count: 0 }
    }
    pub fn reset(&mut self) {
        self.render_tile_count = 0; self.viewport_last_activity = 0.0;
        self.viewport_was_navigating = false;
    }
    pub fn set_navigating(&mut self, n: bool) { self.navigating = n; }
    pub fn is_navigating(&self) -> bool { if self.background { false } else { self.navigating } }
    pub fn need_eviction(&mut self, idle: bool, switched: bool) -> bool {
        self.need_eviction_at(idle, switched, now_seconds())
    }
    pub fn wait_time(&self, idle: bool) -> Duration { self.wait_time_at(idle, now_seconds()) }
    pub fn need_eviction_at(&mut self, idle: bool, switched: bool, now: f64) -> bool {
        if self.background {
            if idle || !switched { return false; }
            self.render_tile_count += 1;
            return self.render_tile_count >= 2;
        }
        let navigating = self.navigating;
        if navigating { self.viewport_last_activity = 0.0; }
        else if self.viewport_was_navigating { self.viewport_last_activity = now; }
        self.viewport_was_navigating = navigating;
        if !idle { self.viewport_last_activity = now; return false; }
        if self.wait_time_at(idle, now) != Duration::ZERO { return false; }
        self.viewport_last_activity = 0.0; true
    }
    pub fn wait_time_at(&self, idle: bool, now: f64) -> Duration {
        if !idle || self.background || self.viewport_last_activity == 0.0 || self.viewport_was_navigating {
            return Duration::MAX;
        }
        let remaining = Self::VIEWPORT_EVICTION_DELAY - (now - self.viewport_last_activity);
        Duration::from_millis((remaining.max(0.0) * 1000.0) as u64)
    }
}
pub fn now_seconds() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64()).unwrap_or(0.0)
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn background_from_second_tile() {
        let mut m = CacheEvictionManager::new(true);
        assert!(!m.need_eviction_at(false, true, 0.0));
        assert!(m.need_eviction_at(false, true, 0.0));
        assert!(!m.need_eviction_at(true, true, 0.0));
    }
    #[test] fn viewport_waits_delay() {
        let mut m = CacheEvictionManager::new(false);
        m.set_navigating(true); assert!(!m.need_eviction_at(true, false, 10.0));
        m.set_navigating(false); assert!(!m.need_eviction_at(true, false, 11.0));
        assert_eq!(m.wait_time_at(true, 12.0), Duration::from_millis(1000));
        assert!(m.need_eviction_at(true, false, 13.5));
    }
}
