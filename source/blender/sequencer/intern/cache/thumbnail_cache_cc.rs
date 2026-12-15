//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/thumbnail_cache.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/thumbnail_cache.cc";
pub const ORIGINAL_LINES: u32 = 987;
pub const STATUS: &str = "written-partial: background WM job and image/movie/mask/scene thumbnail generation modelled as request queue + caller-supplied generation; ID copies modelled as generation records";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}


use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

pub const MAX_THUMBNAILS: i64 = 5000;
pub const THUMB_SIZE: i32 = 256;
pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_MOVIECLIP: u32 = 6;
pub const STRIP_TYPE_MASK: u32 = 7;
pub const SEQ_SCENE_STRIPS: u32 = 1 << 30;

/// Cache key: media path, or ID session UID (+ extra bits, e.g. camera).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceKey {
    pub path: String,
    pub id_session_uid: u32,
    pub extra_bits: u32,
}
impl SourceKey {
    pub fn from_path(path: &str) -> Self {
        Self { path: path.to_owned(), id_session_uid: 0, extra_bits: 0 }
    }
    pub fn from_id(session_uid: u32) -> Self {
        Self { path: String::new(), id_session_uid: session_uid, extra_bits: 0 }
    }
    pub fn is_valid(&self) -> bool {
        !self.path.is_empty() || self.id_session_uid != 0
    }
}

#[derive(Clone, Debug)]
pub struct FrameEntry {
    pub frame_index: i32,
    pub stream_index: i32,
    pub thumb: Option<ImBuf>,
    pub used_at: i64,
    pub stale: bool,
}

#[derive(Clone, Debug, Default)]
pub struct SourceEntry {
    pub frames: Vec<FrameEntry>,
    pub used_at: i64,
    pub generation: u64,
}

/// Thumbnail generation request. Uniqueness is (key, frame, stream, type,
/// generation); the rest is payload.
#[derive(Clone, Debug)]
pub struct Request {
    pub source_key: SourceKey,
    pub frame_index: i32,
    pub stream_index: i32,
    pub strip_type: u32,
    pub source_generation: u64,
    pub requested_at: i64,
    pub timeline_frame: f32,
    pub channel: i32,
    pub scene_strip: Option<String>,
}
impl PartialEq for Request {
    fn eq(&self, other: &Self) -> bool {
        self.frame_index == other.frame_index
            && self.stream_index == other.stream_index
            && self.strip_type == other.strip_type
            && self.source_generation == other.source_generation
            && self.source_key == other.source_key
    }
}
impl Eq for Request {}
impl PartialOrd for Request {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Request {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.source_key.cmp(&other.source_key)
            .then(self.frame_index.cmp(&other.frame_index))
            .then(self.stream_index.cmp(&other.stream_index))
            .then(self.strip_type.cmp(&other.strip_type))
            .then(self.source_generation.cmp(&other.source_generation))
    }
}

#[derive(Default)]
pub struct ThumbnailCache {
    pub map: BTreeMap<SourceKey, SourceEntry>,
    pub requests: BTreeSet<Request>,
    /// ID snapshots for the worker, keyed by source generation.
    pub id_copies: HashMap<u64, String>,
    pub scene_requests: BTreeSet<Request>,
    pub logical_time: i64,
    pub next_generation: u64,
    pub job_running: bool,
}
impl ThumbnailCache {
    pub fn new() -> Self {
        Self { next_generation: 1, ..Default::default() }
    }
    /// Mark entry stale, bump generation, drop queued work for it.
    pub fn invalidate_entry(&mut self, key: &SourceKey) -> bool {
        let Some(entry) = self.map.get_mut(key) else { return false };
        let old_generation = entry.generation;
        entry.generation = self.next_generation;
        self.next_generation += 1;
        for frame in &mut entry.frames {
            frame.stale = true;
        }
        self.requests.retain(|r| &r.source_key != key);
        self.scene_requests.retain(|r| &r.source_key != key);
        self.id_copies.remove(&old_generation);
        true
    }
    pub fn clear(&mut self) {
        self.map.clear();
        self.requests.clear();
        self.scene_requests.clear();
        self.id_copies.clear();
        self.logical_time = 0;
    }
    pub fn remove_entry(&mut self, key: &SourceKey) -> bool {
        self.map.remove(key).is_some()
    }
    pub fn total_thumbnails(&self) -> i64 {
        self.map.values().map(|e| e.frames.len() as i64).sum()
    }
}

pub fn entry_add_or_replace_frame(
    entry: &mut SourceEntry, frame_index: i32, stream_index: i32,
    thumb: Option<ImBuf>, used_at: i64,
) {
    for frame in &mut entry.frames {
        if frame.frame_index == frame_index && frame.stream_index == stream_index {
            frame.thumb = thumb;
            frame.used_at = frame.used_at.max(used_at);
            frame.stale = false;
            return;
        }
    }
    entry.frames.push(FrameEntry {
        frame_index, stream_index, thumb, used_at, stale: false,
    });
}

/// Scene runtime slot holding the cache.
#[derive(Default)]
pub struct SceneRuntime {
    pub thumbnail_cache: Option<ThumbnailCache>,
}
pub fn ensure_thumbnail_cache(runtime: &mut SceneRuntime) -> &mut ThumbnailCache {
    runtime.thumbnail_cache.get_or_insert_with(ThumbnailCache::new)
}
pub fn query_thumbnail_cache(runtime: &SceneRuntime) -> Option<&ThumbnailCache> {
    runtime.thumbnail_cache.as_ref()
}

/// Fit (width, height) inside `size` on the long side, keeping aspect.
pub fn image_size_to_thumb_size(width: i32, height: i32, size: i32) -> (i32, i32) {
    let aspect = width as f32 / height as f32;
    if width > height {
        (size, ((size as f32 / aspect).round() as i32).max(1))
    } else {
        (((size as f32 * aspect).round() as i32).max(1), size)
    }
}

#[derive(Clone, Debug, Default)]
pub struct ThumbStrip {
    pub name: String,
    pub strip_type: u32,
    pub flag: u32,
    pub channel: i32,
    pub streamindex: i32,
    pub dirpath: String,
    pub filenames: Vec<String>,
    pub orig_width: i32,
    pub orig_height: i32,
    pub has_data: bool,
    pub clip_uid: Option<u32>,
    pub mask_uid: Option<u32>,
    pub scene_uid: Option<u32>,
    pub scene_is_self: bool,
    pub scene_camera_uid: Option<u32>,
    pub scene_view_layer_name: Option<String>,
    pub anim_startofs: i32,
}

pub fn strip_can_have_thumbnail(has_scene_editing: bool, strip: Option<&ThumbStrip>) -> bool {
    if !has_scene_editing {
        return false;
    }
    let Some(strip) = strip else { return false };
    if matches!(strip.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE) && strip.has_data {
        return strip.orig_width != 0 && strip.orig_height != 0;
    }
    if strip.strip_type == STRIP_TYPE_MOVIECLIP && strip.clip_uid.is_some() {
        return true;
    }
    if strip.strip_type == STRIP_TYPE_MASK && strip.mask_uid.is_some() {
        return true;
    }
    if strip.strip_type == STRIP_TYPE_SCENE
        && strip.flag & SEQ_SCENE_STRIPS == 0
        && strip.scene_uid.is_some()
        && !strip.scene_is_self
    {
        return true;
    }
    false
}

fn hash_string(s: &str) -> u32 {
    let mut hash: u32 = 5381;
    for byte in s.bytes() {
        hash = hash.wrapping_mul(33) ^ byte as u32;
    }
    hash
}

pub fn get_key_from_scene_strip(strip: &ThumbStrip) -> SourceKey {
    let mut key = SourceKey::from_id(strip.scene_uid.unwrap_or(0));
    if let Some(camera_uid) = strip.scene_camera_uid {
        key.extra_bits = key.extra_bits.wrapping_mul(33) ^ camera_uid;
    }
    if let Some(view_layer) = &strip.scene_view_layer_name {
        key.extra_bits = key.extra_bits.wrapping_mul(33) ^ hash_string(view_layer);
    }
    key
}

fn absolutize(path: &Path, blend_dir: &str) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix("//") {
        return Path::new(blend_dir).join(rest);
    }
    if path.is_absolute() { path.to_path_buf() } else { Path::new(blend_dir).join(path) }
}

/// `elem_filename` is the strip element at the timeline frame (images).
pub fn get_key_from_strip(
    strip: &ThumbStrip, blend_dir: &str, elem_filename: Option<&str>,
) -> SourceKey {
    match strip.strip_type {
        STRIP_TYPE_IMAGE => match elem_filename {
            Some(filename) => {
                let joined = Path::new(&strip.dirpath).join(filename);
                SourceKey::from_path(&absolutize(&joined, blend_dir).to_string_lossy())
            }
            None => SourceKey::default(),
        },
        STRIP_TYPE_MOVIE => {
            let filename = strip.filenames.first().map_or("", String::as_str);
            let joined = Path::new(&strip.dirpath).join(filename);
            SourceKey::from_path(&absolutize(&joined, blend_dir).to_string_lossy())
        }
        STRIP_TYPE_MOVIECLIP => SourceKey::from_id(strip.clip_uid.unwrap_or(0)),
        STRIP_TYPE_MASK => SourceKey::from_id(strip.mask_uid.unwrap_or(0)),
        STRIP_TYPE_SCENE => get_key_from_scene_strip(strip),
        _ => SourceKey::default(),
    }
}

/// Image thumbnail plan: load at THUMB_SIZE, keep float-only if both
/// buffers exist, convert to sequencer space. `loaded` is the raw load.
pub fn make_thumb_for_image(loaded: Option<ImBuf>, sequencer_colorspace: &str)
    -> Option<ImBuf>
{
    let mut image = loaded?;
    image.colorspace = sequencer_colorspace.to_owned();
    Some(image)
}

/// Scale an image record to thumbnail size (byte-only result).
pub fn scale_to_thumbnail_size(image: Option<ImBuf>) -> Option<ImBuf> {
    let image = image?;
    let (width, height) = image_size_to_thumb_size(image.x, image.y, THUMB_SIZE);
    Some(nearest_scale(&image, width, height))
}

fn nearest_scale(image: &ImBuf, width: i32, height: i32) -> ImBuf {
    let mut out = ImBuf::new_byte(width, height);
    out.colorspace = image.colorspace.clone();
    if width <= 0 || height <= 0 || image.x <= 0 || image.y <= 0 {
        return out;
    }
    let src_byte: Vec<u8> = match &image.data {
        ImageData::Byte(px) => px.clone(),
        ImageData::Float(px) => px.iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8).collect(),
    };
    if let ImageData::Byte(dst) = &mut out.data {
        for y in 0..height {
            let src_y = y * image.y / height;
            for x in 0..width {
                let src_x = x * image.x / width;
                let src_i = ((src_y * image.x + src_x) * 4) as usize;
                let dst_i = ((y * width + x) * 4) as usize;
                dst[dst_i..dst_i + 4].copy_from_slice(&src_byte[src_i..src_i + 4]);
            }
        }
    }
    out
}

/// Mask thumbnail from a rasterized alpha buffer (THUMB_SIZE square).
pub fn render_mask_thumb(mask_buffer: Option<&[f32]>) -> Option<ImBuf> {
    let buffer = mask_buffer?;
    let mut image = ImBuf::new_byte(THUMB_SIZE, THUMB_SIZE);
    if let ImageData::Byte(dst) = &mut image.data {
        for (i, value) in buffer.iter().take((THUMB_SIZE * THUMB_SIZE) as usize).enumerate() {
            let v = (value.clamp(0.0, 1.0) * 255.0) as u8;
            dst[i * 4] = v;
            dst[i * 4 + 1] = v;
            dst[i * 4 + 2] = v;
            dst[i * 4 + 3] = 255;
        }
    }
    Some(image)
}

/// Background generation job state.
#[derive(Clone, Debug, Default)]
pub struct ThumbGenerationJob {
    pub scene_name: String,
    pub running: bool,
    pub stop: bool,
}
impl ThumbGenerationJob {
    /// Start the job if not already running.
    pub fn ensure_job(&mut self, cache: &mut ThumbnailCache) {
        if !self.running {
            self.running = true;
            cache.job_running = true;
        }
    }
    pub fn free_fn(&mut self) {
        self.running = false;
    }
    pub fn end_fn(&mut self) -> &'static str {
        // Main-thread notifier for sequencer redraw upstream.
        "NC_SCENE|ND_SEQUENCER"
    }
}

/// ID snapshot for a request, refreshing when generation changes.
pub fn get_id_copy<'a>(
    cache: &'a mut ThumbnailCache,
    request: &Request,
    current: &'a mut Option<(u64, String)>,
) -> Option<&'a str> {
    let stale = current.as_ref().is_none_or(|(gen, _)| *gen != request.source_generation);
    if stale {
        *current = cache.id_copies.remove(&request.source_generation)
            .map(|id| (request.source_generation, id));
    }
    current.as_ref().map(|(_, id)| id.as_str())
}

/// Process queued requests in sorted order (by key, stream, frame),
/// generating thumbnails through `generate`. Returns count generated.
/// Generation results are dropped if the source generation moved on.
pub fn thumb_job_run_fn(
    cache: &mut ThumbnailCache,
    stop: bool,
    generate: &dyn Fn(&Request) -> Option<ImBuf>,
) -> usize {
    let mut generated = 0;
    loop {
        if stop {
            break;
        }
        let requests: Vec<Request> = cache.requests.iter().cloned().collect();
        if requests.is_empty() {
            break;
        }
        // BTreeSet order is key/frame/stream; upstream sorts key/stream/frame.
        let mut sorted = requests;
        sorted.sort_by(|a, b| {
            a.source_key.cmp(&b.source_key)
                .then(a.stream_index.cmp(&b.stream_index))
                .then(a.frame_index.cmp(&b.frame_index))
        });
        for request in sorted {
            if stop {
                break;
            }
            let thumb = generate(&request);
            if let Some(entry) = cache.map.get_mut(&request.source_key) {
                if entry.generation == request.source_generation {
                    entry.used_at = entry.used_at.max(request.requested_at);
                    entry_add_or_replace_frame(
                        entry, request.frame_index, request.stream_index,
                        thumb, request.requested_at);
                    generated += 1;
                }
            }
            cache.requests.remove(&request);
        }
    }
    cache.job_running = false;
    generated
}

/// Closest cached thumbnail for a frame; queues generation when the exact
/// frame is missing or stale. Returns the best available thumbnail.
pub fn query_thumbnail(
    cache: &mut ThumbnailCache,
    key: &SourceKey,
    frame_index: i32,
    timeline_frame: f32,
    strip: &ThumbStrip,
) -> Option<ImBuf> {
    let cur_time = cache.logical_time;
    if !cache.map.contains_key(key) {
        let generation = cache.next_generation;
        cache.next_generation += 1;
        cache.map.insert(key.clone(), SourceEntry {
            frames: Vec::new(), used_at: cur_time, generation,
        });
    }
    let entry = cache.map.get(key).unwrap();
    let mut best_index: Option<usize> = None;
    let mut best_score = i32::MAX;
    for (index, frame) in entry.frames.iter().enumerate() {
        if strip.streamindex != frame.stream_index {
            continue;
        }
        let score = (frame_index - frame.frame_index).abs();
        if score < best_score {
            best_score = score;
            best_index = Some(index);
            if score == 0 {
                break;
            }
        }
    }
    let generation = entry.generation;
    let needs_new_thumb = best_score > 0
        || best_index.is_some_and(|i| entry.frames[i].stale);
    if needs_new_thumb {
        let mut request = Request {
            source_key: key.clone(),
            frame_index,
            stream_index: strip.streamindex,
            strip_type: strip.strip_type,
            source_generation: generation,
            requested_at: cur_time,
            timeline_frame,
            channel: strip.channel,
            scene_strip: None,
        };
        if strip.strip_type == STRIP_TYPE_SCENE {
            request.scene_strip = Some(strip.name.clone());
            cache.scene_requests.insert(request);
        } else {
            // Snapshot ID sources so the worker is isolated from edits.
            let source_id = match strip.strip_type {
                STRIP_TYPE_MOVIECLIP => strip.clip_uid.map(|uid| format!("clip:{uid}")),
                STRIP_TYPE_MASK => strip.mask_uid.map(|uid| format!("mask:{uid}")),
                _ => None,
            };
            if let Some(id) = source_id {
                cache.id_copies.entry(generation).or_insert(id);
            }
            cache.requests.insert(request);
            cache.job_running = true;
        }
    }
    let best_index = best_index?;
    let entry = cache.map.get_mut(key).unwrap();
    entry.used_at = entry.used_at.max(cur_time);
    entry.frames[best_index].used_at = entry.frames[best_index].used_at.max(cur_time);
    entry.frames[best_index].thumb.clone()
}

/// Public entry: thumbnail for a strip at a timeline frame.
pub fn thumbnail_cache_get(
    runtime: &mut SceneRuntime,
    has_scene_editing: bool,
    strip: &ThumbStrip,
    timeline_frame: f32,
    blend_dir: &str,
    elem_filename: Option<&str>,
    frame_index: i32,
) -> Option<ImBuf> {
    if !strip_can_have_thumbnail(has_scene_editing, Some(strip)) {
        return None;
    }
    let timeline_frame = timeline_frame.round();
    let key = get_key_from_strip(strip, blend_dir, elem_filename);
    let mut frame_index = frame_index;
    if matches!(strip.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_MOVIECLIP | STRIP_TYPE_SCENE) {
        frame_index += strip.anim_startofs;
    }
    let cache = ensure_thumbnail_cache(runtime);
    query_thumbnail(cache, &key, frame_index, timeline_frame, strip)
}

pub fn thumbnail_cache_has_pending_scene_requests(runtime: &SceneRuntime) -> bool {
    query_thumbnail_cache(runtime)
        .is_some_and(|cache| !cache.scene_requests.is_empty())
}

/// Process one scene-strip request on the main thread. `render` produces
/// the thumbnail for (strip name, frame). Returns whether more work or a
/// rendered thumbnail resulted.
pub fn thumbnail_cache_update_scene_thumbs(
    runtime: &mut SceneRuntime,
    render: &dyn Fn(&str, i32) -> Option<ImBuf>,
) -> bool {
    let Some(cache) = &mut runtime.thumbnail_cache else { return false };
    let Some(request) = cache.scene_requests.iter().next().cloned() else {
        return false;
    };
    cache.scene_requests.remove(&request);
    let more_pending = !cache.scene_requests.is_empty();
    let strip_name = request.scene_strip.clone().unwrap_or_default();
    let thumb = render(&strip_name, request.frame_index);
    let mut rendered = false;
    if let Some(thumb) = thumb {
        if let Some(entry) = cache.map.get_mut(&request.source_key) {
            if entry.generation == request.source_generation {
                entry.used_at = entry.used_at.max(cache.logical_time);
                let used_at = cache.logical_time;
                entry_add_or_replace_frame(
                    entry, request.frame_index, 0, Some(thumb), used_at);
                rendered = true;
            }
        }
    }
    rendered || more_pending
}

/// Invalidate every source key belonging to a strip.
pub fn thumbnail_cache_invalidate_strip(
    runtime: &mut SceneRuntime,
    has_scene_editing: bool,
    strip: &ThumbStrip,
    blend_dir: &str,
) -> bool {
    if !strip_can_have_thumbnail(has_scene_editing, Some(strip)) {
        return false;
    }
    let Some(cache) = &mut runtime.thumbnail_cache else { return false };
    let mut invalidated = false;
    match strip.strip_type {
        STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE => {
            let count = if strip.strip_type == STRIP_TYPE_IMAGE {
                strip.filenames.len()
            } else {
                usize::min(1, strip.filenames.len())
            };
            for filename in &strip.filenames[..count] {
                let joined = Path::new(&strip.dirpath).join(filename);
                let key = SourceKey::from_path(
                    &absolutize(&joined, blend_dir).to_string_lossy());
                invalidated |= cache.invalidate_entry(&key);
            }
        }
        STRIP_TYPE_MOVIECLIP => {
            if let Some(uid) = strip.clip_uid {
                invalidated |= cache.invalidate_entry(&SourceKey::from_id(uid));
            }
        }
        STRIP_TYPE_MASK => {
            if let Some(uid) = strip.mask_uid {
                invalidated |= cache.invalidate_entry(&SourceKey::from_id(uid));
            }
        }
        STRIP_TYPE_SCENE => {
            if strip.scene_uid.is_some() {
                invalidated |= cache.invalidate_entry(&get_key_from_scene_strip(strip));
            }
        }
        _ => {}
    }
    invalidated
}

/// Advance logical time and evict least-recently-used entries over capacity.
pub fn thumbnail_cache_maintain_capacity(runtime: &mut SceneRuntime) {
    let Some(cache) = &mut runtime.thumbnail_cache else { return };
    cache.logical_time += 1;
    let mut entries = cache.total_thumbnails();
    // Oldest source not used within the last 10 updates.
    let mut oldest_key: Option<SourceKey> = None;
    let mut oldest_time = cache.logical_time - 10;
    let mut oldest_entries = 0i64;
    for (key, entry) in &cache.map {
        if entry.used_at < oldest_time {
            oldest_key = Some(key.clone());
            oldest_time = entry.used_at;
            oldest_entries = entry.frames.len() as i64;
        }
    }
    if entries > MAX_THUMBNAILS {
        if let Some(key) = oldest_key {
            if key.is_valid() {
                cache.remove_entry(&key);
                entries -= oldest_entries;
            }
        }
    }
    if entries > MAX_THUMBNAILS {
        let cutoff = cache.logical_time - 100;
        for entry in cache.map.values_mut() {
            entry.frames.retain(|frame| frame.used_at >= cutoff);
        }
    }
}

/// Drop queued requests outside the visible timeline rectangle.
pub fn thumbnail_cache_discard_requests_outside(
    runtime: &mut SceneRuntime, rect: [f32; 4], // xmin, xmax, ymin, ymax
) {
    let Some(cache) = &mut runtime.thumbnail_cache else { return };
    let is_outside = |request: &Request| {
        request.timeline_frame < rect[0] || request.timeline_frame > rect[1]
            || (request.channel as f32) < rect[2]
            || (request.channel as f32) > rect[3]
    };
    cache.requests.retain(|r| !is_outside(r));
    cache.scene_requests.retain(|r| !is_outside(r));
}

pub fn thumbnail_cache_clear(runtime: &mut SceneRuntime) {
    if let Some(cache) = &mut runtime.thumbnail_cache {
        cache.clear();
    }
}
pub fn thumbnail_cache_destroy(runtime: &mut SceneRuntime) {
    runtime.thumbnail_cache = None;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn movie_strip() -> ThumbStrip {
        ThumbStrip { name: "mov".into(), strip_type: STRIP_TYPE_MOVIE, channel: 1,
            dirpath: "//media".into(), filenames: vec!["clip.mp4".into()],
            orig_width: 1920, orig_height: 1080, has_data: true,
            ..Default::default() }
    }
    #[test]
    fn thumb_size_keeps_aspect() {
        assert_eq!(image_size_to_thumb_size(1920, 1080, THUMB_SIZE), (256, 144));
        assert_eq!(image_size_to_thumb_size(1080, 1920, THUMB_SIZE), (144, 256));
        assert_eq!(image_size_to_thumb_size(100, 100, THUMB_SIZE), (256, 256));
    }
    #[test]
    fn query_queues_then_serves_closest() {
        let strip = movie_strip();
        let mut runtime = SceneRuntime::default();
        let none = thumbnail_cache_get(&mut runtime, true, &strip, 10.0, "/proj", None, 10);
        assert!(none.is_none());
        let cache = runtime.thumbnail_cache.as_mut().unwrap();
        assert_eq!(cache.requests.len(), 1);
        let generated = thumb_job_run_fn(cache, false, &|_| Some(ImBuf::new_byte(4, 4)));
        assert_eq!(generated, 1);
        // Nearby frame returns closest thumb but queues the exact frame.
        let thumb = thumbnail_cache_get(&mut runtime, true, &strip, 12.0, "/proj", None, 12);
        assert!(thumb.is_some());
        assert_eq!(runtime.thumbnail_cache.as_ref().unwrap().requests.len(), 1);
    }
    #[test]
    fn invalidate_marks_stale_and_requeues() {
        let strip = movie_strip();
        let mut runtime = SceneRuntime::default();
        thumbnail_cache_get(&mut runtime, true, &strip, 1.0, "/proj", None, 1);
        let cache = runtime.thumbnail_cache.as_mut().unwrap();
        thumb_job_run_fn(cache, false, &|_| Some(ImBuf::new_byte(2, 2)));
        assert!(thumbnail_cache_invalidate_strip(&mut runtime, true, &strip, "/proj"));
        let thumb = thumbnail_cache_get(&mut runtime, true, &strip, 1.0, "/proj", None, 1);
        assert!(thumb.is_some()); // stale thumb still shown
        assert_eq!(runtime.thumbnail_cache.as_ref().unwrap().requests.len(), 1);
    }
    #[test]
    fn discard_outside_rect() {
        let strip = movie_strip();
        let mut runtime = SceneRuntime::default();
        thumbnail_cache_get(&mut runtime, true, &strip, 100.0, "/proj", None, 100);
        thumbnail_cache_discard_requests_outside(&mut runtime, [0.0, 50.0, 0.0, 10.0]);
        assert!(runtime.thumbnail_cache.as_ref().unwrap().requests.is_empty());
    }
}
