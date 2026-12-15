//! libswscale context cache. Creating contexts is expensive, so up
//! to 32 are pooled keyed by every creation parameter; the oldest
//! unused entry is evicted when the pool grows past the cap. The
//! context itself is a parameter record (no libswscale calls).

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/ffmpeg_swscale.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str =
    "written-partial: SwsContext modelled as parameter record, no libswscale calls";

use std::sync::{Mutex, OnceLock};

pub const SWSCALE_CACHE_MAX_ENTRIES: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwsContext {
    pub id: u64,
    pub src_width: i32,
    pub src_height: i32,
    pub dst_width: i32,
    pub dst_height: i32,
    pub src_format: i32,
    pub dst_format: i32,
    pub src_full_range: bool,
    pub dst_full_range: bool,
    pub src_colorspace: i32,
    pub dst_colorspace: i32,
    pub flags: i32,
    pub threads: i32,
    /// Resolved colorspace coefficients table indices (-1 = default),
    /// mirroring the sws_setColorspaceDetails step.
    pub inv_table_colorspace: i32,
    pub table_colorspace: i32,
    pub src_range: i32,
    pub dst_range: i32,
}

#[derive(Clone, Debug)]
struct SwscaleContext {
    context: SwsContext,
    last_use_timestamp: i64,
    is_used: bool,
}

#[derive(Default)]
struct Cache {
    entries: Vec<SwscaleContext>,
    timestamp: i64,
    next_id: u64,
}

fn cache() -> &'static Mutex<Option<Cache>> {
    static CACHE: OnceLock<Mutex<Option<Cache>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn init_cache_if_needed(cache: &mut Option<Cache>) -> &mut Cache {
    cache.get_or_insert_with(Cache::default)
}

fn thread_count() -> i32 {
    let n = std::thread::available_parallelism()
        .map(|v| v.get() as i32).unwrap_or(1);
    n.min(16)
}

#[allow(clippy::too_many_arguments)]
fn sws_create_context(cache: &mut Cache, src_width: i32, src_height: i32,
                      src_format: i32, src_full_range: bool, src_colorspace: i32,
                      dst_width: i32, dst_height: i32, dst_format: i32,
                      dst_full_range: bool, dst_colorspace: i32,
                      flags: i32) -> Option<SwsContext> {
    if src_width <= 0 || src_height <= 0 || dst_width <= 0 || dst_height <= 0 {
        return None;
    }
    cache.next_id += 1;
    Some(SwsContext {
        id: cache.next_id,
        src_width, src_height, dst_width, dst_height,
        src_format, dst_format, src_full_range, dst_full_range,
        src_colorspace, dst_colorspace, flags,
        threads: thread_count(),
        // Colorspace details: full range forces range=1, explicit
        // colorspaces replace the coefficient tables.
        inv_table_colorspace: src_colorspace,
        table_colorspace: dst_colorspace,
        src_range: if src_full_range { 1 } else { 0 },
        dst_range: if dst_full_range { 1 } else { 0 },
    })
}

fn remove_oldest(cache: &mut Cache) -> bool {
    let mut oldest_index: Option<usize> = None;
    let mut oldest_time = 0i64;
    for (index, ctx) in cache.entries.iter().enumerate() {
        if ctx.is_used { continue; }
        let time = cache.timestamp - ctx.last_use_timestamp;
        if time > oldest_time {
            oldest_time = time;
            oldest_index = Some(index);
        }
    }
    match oldest_index {
        Some(index) => {
            cache.entries.swap_remove(index);
            true
        }
        None => false,
    }
}

fn maintain_cache_size(cache: &mut Cache) {
    while cache.entries.len() > SWSCALE_CACHE_MAX_ENTRIES {
        if !remove_oldest(cache) {
            // Everything is in use; stop trying.
            break;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn ffmpeg_sws_get_context(src_width: i32, src_height: i32, src_format: i32,
                              src_full_range: bool, src_color_space: i32,
                              dst_width: i32, dst_height: i32, dst_format: i32,
                              dst_full_range: bool, dst_color_space: i32,
                              flags: i32) -> Option<SwsContext> {
    let mut guard = cache().lock().unwrap();
    let cache = init_cache_if_needed(&mut guard);
    cache.timestamp += 1;
    let timestamp = cache.timestamp;
    for entry in cache.entries.iter_mut() {
        let c = &entry.context;
        if !entry.is_used
            && c.src_width == src_width && c.src_height == src_height
            && c.src_format == src_format && c.src_full_range == src_full_range
            && c.src_colorspace == src_color_space
            && c.dst_width == dst_width && c.dst_height == dst_height
            && c.dst_format == dst_format && c.dst_full_range == dst_full_range
            && c.dst_colorspace == dst_color_space && c.flags == flags {
            entry.is_used = true;
            entry.last_use_timestamp = timestamp;
            return Some(entry.context.clone());
        }
    }
    let context = sws_create_context(
        cache, src_width, src_height, src_format, src_full_range,
        src_color_space, dst_width, dst_height, dst_format, dst_full_range,
        dst_color_space, flags)?;
    cache.entries.push(SwscaleContext {
        context: context.clone(),
        last_use_timestamp: timestamp,
        is_used: true,
    });
    maintain_cache_size(cache);
    Some(context)
}

pub fn ffmpeg_sws_release_context(ctx: &SwsContext) {
    let mut guard = cache().lock().unwrap();
    let cache = init_cache_if_needed(&mut guard);
    let mut found = false;
    for entry in cache.entries.iter_mut() {
        if entry.context.id == ctx.id {
            assert!(entry.is_used, "releasing swscale context not in use");
            entry.is_used = false;
            found = true;
            break;
        }
    }
    assert!(found, "releasing swscale context not in cache");
    maintain_cache_size(cache);
}

pub fn ffmpeg_sws_exit() {
    let mut guard = cache().lock().unwrap();
    *guard = None;
}

/// Number of pooled contexts (for tests/diagnostics).
pub fn ffmpeg_sws_cache_len() -> usize {
    let guard = cache().lock().unwrap();
    guard.as_ref().map(|c| c.entries.len()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_reuse_and_release() {
        ffmpeg_sws_exit();
        let a = ffmpeg_sws_get_context(1920, 1080, 0, false, -1,
                                       960, 540, 26, true, -1, 2).unwrap();
        // Same params while in use: a second context is created.
        let b = ffmpeg_sws_get_context(1920, 1080, 0, false, -1,
                                       960, 540, 26, true, -1, 2).unwrap();
        assert_ne!(a.id, b.id);
        ffmpeg_sws_release_context(&a);
        ffmpeg_sws_release_context(&b);
        // Now the pooled one is reused.
        let c = ffmpeg_sws_get_context(1920, 1080, 0, false, -1,
                                       960, 540, 26, true, -1, 2).unwrap();
        assert!(c.id == a.id || c.id == b.id);
        ffmpeg_sws_release_context(&c);
        ffmpeg_sws_exit();
        assert_eq!(ffmpeg_sws_cache_len(), 0);
    }
}
