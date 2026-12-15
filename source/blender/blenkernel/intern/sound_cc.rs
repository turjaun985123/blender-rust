// Sound data-blocks and scene audio: runtime generations, framed audio
// animation cache (automatic/explicit), recording of sequence state for
// render mixdown, device lifecycle, waveform extraction, and the FFT
// frequency sampler used by the Sample Sound node.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex, Weak};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/sound.cc";
pub const ORIGINAL_LINES: u32 = 5491;
pub const STATUS: &str = "written-partial: Audaspace device/sequence/reader objects, depsgraph/RNA/F-Curve evaluation, sequencer strip evaluation, packed-file and blend IO, Python frame-change handlers, RubberBand time-stretch and FFTW are local state machines/kernels/traits; read-file lowpass/highpass/resample filters omitted";

pub const SOUND_WAVE_SAMPLES_PER_SECOND: i32 = 250;
pub const SOUND_ANIMATION_FRAMES_AHEAD: i32 = 3;
pub const SOUND_FLAGS_CACHING: i16 = 1 << 4;
pub const SOUND_FLAGS_MONO: i16 = 1 << 5;
pub const SPK_MUTED: i16 = 1 << 1;
pub const AUDIO_MUTE: i32 = 1 << 0;
pub const AUDIO_SYNC: i32 = 1 << 1;
pub const AUDIO_SCRUB: i32 = 1 << 2;
pub const AUDIO_VOLUME_ANIMATED: i32 = 1 << 3;
pub const STRIP_TYPE_SCENE: i32 = 2;
pub const STRIP_TYPE_SOUND: i32 = 4;
pub const SEQ_SCENE_STRIPS: i32 = 1 << 30;
pub const ID_SO: i32 = (b'O' as i32) << 8 | (b'S' as i32);
pub const FILTER_ID_SO: u64 = 1 << 22;
pub const IDTYPE_FLAGS_NO_ANIMDATA: i32 = 1 << 4;
pub const IDTYPE_FLAGS_APPEND_IS_REUSABLE: i32 = 1 << 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundChannels {
    Invalid = 0, Mono = 1, Stereo = 2, StereoLfe = 3, Surround4 = 4,
    Surround5 = 5, Surround51 = 6, Surround61 = 7, Surround71 = 8,
}
impl SoundChannels {
    pub fn from_raw(value: i32) -> Self {
        match value {
            1 => Self::Mono, 2 => Self::Stereo, 3 => Self::StereoLfe,
            4 => Self::Surround4, 5 => Self::Surround5, 6 => Self::Surround51,
            7 => Self::Surround61, 8 => Self::Surround71, _ => Self::Invalid,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundInfo {
    pub channels: SoundChannels,
    pub samplerate: i32,
    pub length: f32,
}
impl Default for SoundInfo {
    fn default() -> Self { Self { channels: SoundChannels::Invalid, samplerate: 0, length: 0.0 } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundStreamInfo { pub duration: f64, pub start: f64 }

pub fn sound_info_from_reader(channels: i32, rate: i32, length_samples: i64) -> SoundInfo {
    SoundInfo { channels: SoundChannels::from_raw(channels), samplerate: rate,
                length: if rate != 0 { length_samples as f32 / rate as f32 } else { 0.0 } }
}
pub fn stream_info_get(streams: &[SoundStreamInfo], stream: i32) -> Option<SoundStreamInfo> {
    if stream < 0 { return None; }
    streams.get(stream as usize).copied()
}

// ---- bSound data-block and runtime ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundTags(pub u32);
impl SoundTags {
    pub const NONE: Self = Self(0);
    pub const WAVEFORM_NO_RELOAD: Self = Self(1 << 0);
    pub const WAVEFORM_LOADING: Self = Self(1 << 1);
    pub fn contains(&self, other: Self) -> bool { self.0 & other.0 != 0 }
    pub fn insert(&mut self, other: Self) { self.0 |= other.0; }
    pub fn remove(&mut self, other: Self) { self.0 &= !other.0; }
}

/// One loaded generation of a sound: handle identity, reader-cache and
/// sampler/info caches are invalidated together when audio reloads.
pub struct SoundRuntimeGeneration {
    pub handle_id: u64,
    pub info: Mutex<Option<SoundInfo>>,
    pub sampler_keys: Mutex<HashSet<(u8, i32, i32)>>,
}
impl SoundRuntimeGeneration {
    pub fn new(handle_id: u64) -> Self {
        Self { handle_id, info: Mutex::new(None), sampler_keys: Mutex::new(HashSet::new()) }
    }
    pub fn info_cached<F: FnOnce() -> SoundInfo>(&self, load: F) -> SoundInfo {
        let mut info = self.info.lock().unwrap();
        *info.get_or_insert_with(load)
    }
}

#[derive(Default)]
pub struct SoundRuntime {
    pub handle_id: Option<u64>,
    pub cache_id: Option<u64>,
    pub playback_handle_id: Option<u64>,
    pub waveform: Option<Vec<f32>>,
    pub tags: SoundTags,
    generation: Mutex<Option<Arc<SoundRuntimeGeneration>>>,
}
impl SoundRuntime {
    pub fn generation_replace(&self, generation: Option<Arc<SoundRuntimeGeneration>>) {
        *self.generation.lock().unwrap() = generation;
    }
    pub fn generation_get(&self) -> Option<Arc<SoundRuntimeGeneration>> {
        self.generation.lock().unwrap().clone()
    }
    pub fn free_audio(&mut self) {
        self.generation_replace(None);
        self.handle_id = None;
        self.playback_handle_id = None;
        self.cache_id = None;
    }
    /// Free waveform unless the one-shot no-reload (undo) tag is set;
    /// the tag is always consumed.
    pub fn free_waveform(&mut self) {
        if !self.tags.contains(SoundTags::WAVEFORM_NO_RELOAD) {
            self.waveform = None;
        }
        self.tags.remove(SoundTags::WAVEFORM_NO_RELOAD);
    }
    pub fn start_waveform_loading(&mut self) -> bool {
        if self.waveform.is_none() && !self.tags.contains(SoundTags::WAVEFORM_LOADING) {
            self.tags.insert(SoundTags::WAVEFORM_LOADING);
            return true;
        }
        false
    }
    pub fn clear_waveform_loading_tag(&mut self) {
        self.tags.remove(SoundTags::WAVEFORM_LOADING);
    }
}

#[derive(Clone, Debug, Default)]
pub struct PackedFile { pub data: Vec<u8> }

pub struct BSound {
    pub name: String,
    pub filepath: String,
    pub packedfile: Option<PackedFile>,
    pub newpackedfile: Option<PackedFile>,
    pub offset_time: f64,
    pub volume: f32,
    pub attenuation: f32,
    pub pitch: f32,
    pub min_gain: f32,
    pub max_gain: f32,
    pub distance: f32,
    pub audio_channels: i32,
    pub samplerate: i32,
    pub flags: i16,
    pub stream_index: i16,
    pub runtime: SoundRuntime,
    pub users: i32,
}
impl BSound {
    pub fn new(name: &str, filepath: &str, stream_index: i16) -> Self {
        Self { name: name.to_string(), filepath: filepath.to_string(),
               packedfile: None, newpackedfile: None, offset_time: 0.0,
               volume: 0.0, attenuation: 0.0, pitch: 0.0, min_gain: 0.0,
               max_gain: 0.0, distance: 0.0, audio_channels: 0, samplerate: 0,
               flags: 0, stream_index, runtime: SoundRuntime::default(), users: 1 }
    }
    pub fn copy_data(&self) -> Self {
        let mut dst = BSound::new(&self.name, &self.filepath, self.stream_index);
        dst.packedfile = self.packedfile.clone();
        dst.newpackedfile = None;
        dst.offset_time = self.offset_time;
        dst.volume = self.volume;
        dst.flags = self.flags;
        dst.audio_channels = self.audio_channels;
        dst.samplerate = self.samplerate;
        dst
    }
    pub fn free_data(&mut self) {
        self.packedfile = None;
        self.runtime.free_audio();
        self.runtime.free_waveform();
    }
    /// Foreach-cache key component: (session uid, waveform slot 1).
    pub fn foreach_cache_key(&self, session_uid: u64) -> (u64, i32) { (session_uid, 1) }
    /// Path is visited unless packed and packed paths are skipped.
    pub fn foreach_path(&self, skip_packed: bool) -> Option<&str> {
        if self.packedfile.is_some() && skip_packed { None } else { Some(&self.filepath) }
    }
    /// Blend-write preparation: runtime cleared; packed file dropped for
    /// library-override IDs outside undo.
    pub fn blend_write_prepare(&mut self, is_override_library: bool, is_undo: bool) {
        self.runtime = SoundRuntime::default();
        if is_override_library && !is_undo {
            self.packedfile = None;
        }
    }
    pub fn blend_read_data(&mut self, is_undo: bool) {
        self.runtime = SoundRuntime::default();
        if is_undo {
            self.runtime.tags.insert(SoundTags::WAVEFORM_NO_RELOAD);
        }
    }
    /// Pack from filepath unless already packed.
    pub fn packfile_ensure<F: FnOnce(&str) -> Option<PackedFile>>(&mut self, load: F) -> bool {
        if self.packedfile.is_some() { return false; }
        self.packedfile = load(&self.filepath);
        self.packedfile.is_some()
    }
}

pub struct SoundIdTypeInfo {
    pub id_code: i32, pub id_filter: u64, pub name: &'static str,
    pub name_plural: &'static str, pub flags: i32,
}
pub const ID_TYPE_ID_SO: SoundIdTypeInfo = SoundIdTypeInfo {
    id_code: ID_SO, id_filter: FILTER_ID_SO, name: "Sound", name_plural: "sounds",
    flags: IDTYPE_FLAGS_NO_ANIMDATA | IDTYPE_FLAGS_APPEND_IS_REUSABLE,
};

/// Resolve `path` against a blend-file directory, normalising `.`/`..`.
pub fn path_absolute(path: &str, blend_dir: &str) -> String {
    let joined = if path.starts_with('/') || blend_dir.is_empty() {
        path.to_string()
    } else {
        format!("{}/{}", blend_dir.trim_end_matches('/'), path)
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in joined.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop(); }
            other => parts.push(other),
        }
    }
    format!("/{}", parts.join("/"))
}
pub fn path_basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Create a sound, filling samplerate/channels from probed info.
pub fn sound_new_file(sounds: &mut Vec<BSound>, filepath: &str, stream_index: i16,
                      info: Option<SoundInfo>) -> usize {
    let mut sound = BSound::new(path_basename(filepath), filepath, stream_index);
    if let Some(info) = info {
        sound.samplerate = info.samplerate;
        sound.audio_channels = info.channels as i32;
    }
    sounds.push(sound);
    sounds.len() - 1
}

/// Find an existing sound by (absolute filepath, stream index), bumping
/// its user count, or create a new one.
pub fn sound_new_file_exists(sounds: &mut Vec<BSound>, filepath: &str, stream_index: i16,
                             blend_dir: &str, info: Option<SoundInfo>) -> usize {
    let filepath_abs = path_absolute(filepath, blend_dir);
    for (i, sound) in sounds.iter_mut().enumerate() {
        if sound.stream_index != stream_index { continue; }
        if path_absolute(&sound.filepath, blend_dir) == filepath_abs {
            sound.users += 1;
            return i;
        }
    }
    sound_new_file(sounds, filepath, stream_index, info)
}

/// Load decision: mono channel mapping, caching stream buffer, and which
/// handle plays back (cache when present).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundLoadPlan {
    pub mono_map: bool,
    pub try_cache: bool,
    pub playback_is_cache: bool,
}
pub fn sound_load_plan(flags: i16, cache_succeeded: bool) -> SoundLoadPlan {
    SoundLoadPlan {
        mono_map: flags & SOUND_FLAGS_MONO != 0,
        try_cache: flags & SOUND_FLAGS_CACHING != 0,
        playback_is_cache: cache_succeeded,
    }
}
pub fn sound_load_audio(sound: &mut BSound, handle_id: u64, cache_succeeded: bool,
                        free_waveform: bool) {
    sound.runtime.generation_replace(None);
    sound.runtime.cache_id = None;
    sound.runtime.handle_id = None;
    sound.runtime.playback_handle_id = None;
    if free_waveform {
        sound.runtime.free_waveform();
    }
    let plan = sound_load_plan(sound.flags, cache_succeeded);
    sound.runtime.handle_id = Some(handle_id);
    if plan.try_cache && cache_succeeded {
        sound.runtime.cache_id = Some(handle_id + 1);
    }
    sound.runtime.playback_handle_id = if plan.playback_is_cache && sound.runtime.cache_id.is_some() {
        sound.runtime.cache_id
    } else {
        sound.runtime.handle_id
    };
    sound.runtime.generation_replace(Some(Arc::new(SoundRuntimeGeneration::new(handle_id))));
}

// ---- Frame ranges and animation cache state ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bounds { pub min: i32, pub max: i32 }
impl Bounds {
    pub fn new(min: i32, max: i32) -> Self { Self { min, max } }
    pub fn merge(self, other: Self) -> Self {
        Self::new(self.min.min(other.min), self.max.max(other.max))
    }
    pub fn overlaps(&self, other: &Self) -> bool {
        self.max >= other.min && self.min <= other.max
    }
}

pub fn frame_ranges_contain(ranges: &[Bounds], frames: Bounds) -> bool {
    ranges.iter().any(|r| r.min <= frames.min && r.max >= frames.max)
}

/// Add frames to sorted ranges, joining overlapping/adjacent ones.
pub fn frame_ranges_add(ranges: &mut Vec<Bounds>, frames: Bounds) {
    ranges.push(frames);
    ranges.sort_by_key(|r| r.min);
    let mut last = 0usize;
    for i in 1..ranges.len() {
        if ranges[i].min as i64 <= ranges[last].max as i64 + 1 {
            ranges[last].max = ranges[last].max.max(ranges[i].max);
        } else {
            last += 1;
            ranges[last] = ranges[i];
        }
    }
    ranges.truncate(last + 1);
}

/// Parts of `frames` not contained in sorted `ranges`.
pub fn frame_ranges_missing(ranges: &[Bounds], frames: Bounds) -> Vec<Bounds> {
    let mut missing = Vec::new();
    let mut start = frames.min as i64;
    for range in ranges {
        if (range.max as i64) < start { continue; }
        if range.min > frames.max { break; }
        if (range.min as i64) > start {
            missing.push(Bounds::new(start as i32, range.min - 1));
        }
        start = range.max as i64 + 1;
    }
    if start <= frames.max as i64 {
        missing.push(Bounds::new(start as i32, frames.max));
    }
    missing
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioAnimationCacheType { #[default] None, Automatic, Explicit }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AudioAnimationWriteState { #[default] Normal, Bake }

#[derive(Clone, Debug, Default)]
pub struct SceneAudioCache {
    pub dirty: bool,
    pub write_state: AudioAnimationWriteState,
    pub cache_type: AudioAnimationCacheType,
    pub frame_change_handlers_hash: Option<u64>,
    pub cached_frames: Vec<Bounds>,
    pub recording_alive: bool,
    pub animation_use_alive: bool,
}
impl SceneAudioCache {
    pub fn new() -> Self { Self { dirty: true, ..Default::default() } }
    pub fn has_data(&self) -> bool { !self.cached_frames.is_empty() }
    pub fn is_read(&self) -> bool { self.recording_alive || self.animation_use_alive }
    pub fn clear_state(&mut self) {
        self.dirty = true;
        self.cache_type = AudioAnimationCacheType::None;
        self.frame_change_handlers_hash = None;
        self.cached_frames.clear();
    }
    pub fn invalidate(&mut self) { self.dirty = true; }
    pub fn is_compatible(&self, hash: Option<u64>, frames: &[Bounds]) -> bool {
        !self.dirty
            && matches!(self.cache_type,
                        AudioAnimationCacheType::Automatic | AudioAnimationCacheType::Explicit)
            && frames.iter().all(|f| frame_ranges_contain(&self.cached_frames, *f))
            && self.frame_change_handlers_hash == hash
    }
    pub fn can_extend(&self, hash: Option<u64>) -> bool {
        !self.dirty && self.cache_type == AudioAnimationCacheType::Automatic
            && self.frame_change_handlers_hash == hash
    }
    pub fn store(&mut self, frames: Bounds, extend: bool, hash: Option<u64>,
                 cache_type: AudioAnimationCacheType) {
        self.dirty = false;
        self.cache_type = cache_type;
        self.frame_change_handlers_hash = hash;
        if !extend { self.cached_frames.clear(); }
        if frames.min <= frames.max {
            frame_ranges_add(&mut self.cached_frames, frames);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundAnimationBakeRequest {
    pub scene_id: i64,
    pub frame_start: i32,
    pub frame_end: i32,
    pub extend: bool,
    pub reset: bool,
}

/// Requests needed for a scene cache to cover `frames`.
pub fn scene_audio_animation_requests(cache: &SceneAudioCache, scene_id: i64, evaluated: bool,
                                      frames: &[Bounds], hash: Option<u64>)
    -> Vec<SoundAnimationBakeRequest>
{
    if !evaluated || cache.is_compatible(hash, frames) {
        return Vec::new();
    }
    if !cache.can_extend(hash) {
        let reset = !cache.is_read();
        return frames.iter().enumerate().map(|(i, f)| SoundAnimationBakeRequest {
            scene_id, frame_start: f.min, frame_end: f.max,
            extend: i > 0, reset: reset && i == 0,
        }).collect();
    }
    let mut requests = Vec::new();
    for range in frames {
        for missing in frame_ranges_missing(&cache.cached_frames, *range) {
            requests.push(SoundAnimationBakeRequest {
                scene_id, frame_start: missing.min, frame_end: missing.max,
                extend: true, reset: false,
            });
        }
    }
    requests
}

/// Frame at which evaluated audio properties are written, or -1.
pub fn scene_audio_frame(is_graph_scene: bool, cache_type: AudioAnimationCacheType,
                         subframe: f32, current_frame: i32) -> i32 {
    if !is_graph_scene
        || (cache_type != AudioAnimationCacheType::None && subframe != 0.0) {
        -1
    } else {
        current_frame
    }
}

/// Collect frame ranges for a scene and nested sequencer scenes.
/// `children` maps a scene + played frames to (child scene, child frames)
/// already converted through strip timing; cycles are cut by the path set.
pub fn collect_scene_audio_animation_ranges<F>(
    scene_id: i64, frames: Bounds,
    ranges: &mut HashMap<i64, Vec<Bounds>>,
    path: &mut HashSet<i64>,
    children: &F,
) -> bool
where F: Fn(i64, Bounds) -> Option<Vec<(i64, Bounds)>> {
    if !path.insert(scene_id) {
        return true;
    }
    let scene_ranges = ranges.entry(scene_id).or_default();
    let missing = frame_ranges_missing(scene_ranges, frames);
    frame_ranges_add(scene_ranges, frames);
    let mut success = true;
    for missing_frames in missing {
        match children(scene_id, missing_frames) {
            Some(child_list) => {
                for (child, child_frames) in child_list {
                    if child_frames.min < i32::MIN + 1 || child_frames.max >= i32::MAX {
                        success = false;
                        break;
                    }
                    if !collect_scene_audio_animation_ranges(
                        child, child_frames, ranges, path, children) {
                        success = false;
                        break;
                    }
                }
            }
            None => { success = false; }
        }
        if !success { break; }
    }
    path.remove(&scene_id);
    success
}

/// Child frame range from sound times in a strip.
pub fn child_frames_from_sound_range(sound_start: f64, sound_end: f64, child_fps: f64)
    -> Option<Bounds>
{
    let start = (sound_start * child_fps).floor();
    let end = (sound_end * child_fps).ceil();
    if !start.is_finite() || !end.is_finite()
        || start < i32::MIN as f64 || end >= i32::MAX as f64 {
        return None;
    }
    Some(Bounds::new(start as i32, end as i32))
}

// ---- Animated property classification ----

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SoundAudioPropertyAnimation { #[default] None, Direct, Driven }
impl SoundAudioPropertyAnimation {
    pub fn combine(self, other: Self) -> Self {
        if self == Self::Driven || other == Self::Driven { Self::Driven }
        else if self == Self::Direct || other == Self::Direct { Self::Direct }
        else { Self::None }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SoundSceneAnimatedPaths {
    pub animated: HashSet<String>,
    pub driven: HashSet<String>,
    pub fcurves_num: i32,
}
impl SoundSceneAnimatedPaths {
    /// Record an F-Curve: non-driven curves count; array index 0 paths
    /// enter the animated/driven sets.
    pub fn add_fcurve(&mut self, rna_path: &str, array_index: i32, has_driver: bool) {
        if !has_driver { self.fcurves_num += 1; }
        if array_index == 0 {
            self.animated.insert(rna_path.to_string());
            if has_driver { self.driven.insert(rna_path.to_string()); }
        }
    }
    pub fn animation_of(&self, path: Option<&str>) -> SoundAudioPropertyAnimation {
        let Some(path) = path else { return SoundAudioPropertyAnimation::None; };
        if self.driven.contains(path) { SoundAudioPropertyAnimation::Driven }
        else if self.animated.contains(path) { SoundAudioPropertyAnimation::Direct }
        else { SoundAudioPropertyAnimation::None }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SoundSceneAudioProperties {
    pub scene_volume: bool,
    pub strip_volumes: HashSet<i64>,
    pub strip_pans: HashSet<i64>,
}
impl SoundSceneAudioProperties {
    pub fn is_empty(&self) -> bool {
        !self.scene_volume && self.strip_volumes.is_empty() && self.strip_pans.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub struct SoundSceneAudioAnimationClassification {
    pub direct: SoundSceneAudioProperties,
    pub driven: SoundSceneAudioProperties,
    pub direct_paths: HashSet<String>,
}

#[derive(Clone, Debug)]
pub struct StripAudioInfo {
    pub handle_id: i64,
    pub strip_type: i32,
    pub has_sound: bool,
    pub has_scene: bool,
    pub audible_frames: Bounds,
    pub volume_path: Option<String>,
    pub meta_volume_path: Option<String>,
    pub pan_path: Option<String>,
    pub volume: f32,
    pub meta_volume: Option<f32>,
    pub pan: f32,
}
impl StripAudioInfo {
    pub fn has_audio(&self) -> bool {
        match self.strip_type {
            STRIP_TYPE_SOUND => self.has_sound,
            STRIP_TYPE_SCENE => self.has_scene,
            _ => false,
        }
    }
    pub fn effective_volume(&self) -> f32 {
        self.volume * self.meta_volume.unwrap_or(1.0)
    }
}
pub fn strip_uses_sequencer(strip_type: i32, has_scene: bool, flag: i32,
                            scene_has_editor: bool) -> bool {
    strip_type == STRIP_TYPE_SCENE && has_scene
        && flag & SEQ_SCENE_STRIPS != 0 && scene_has_editor
}
/// Audible frames including interpolation padding.
pub fn strip_audible_frames(sound_bounds: Bounds) -> Bounds {
    Bounds::new(sound_bounds.min - 1, sound_bounds.max + 1)
}

pub fn classify_scene_audio(paths: &SoundSceneAnimatedPaths,
                            scene_volume_path: Option<&str>,
                            strips: &[StripAudioInfo],
                            frames: Option<Bounds>)
    -> SoundSceneAudioAnimationClassification
{
    let mut classification = SoundSceneAudioAnimationClassification::default();
    let scene_volume = paths.animation_of(scene_volume_path);
    classification.direct.scene_volume = scene_volume == SoundAudioPropertyAnimation::Direct;
    classification.driven.scene_volume = scene_volume == SoundAudioPropertyAnimation::Driven;
    if scene_volume == SoundAudioPropertyAnimation::Direct {
        if let Some(path) = scene_volume_path {
            classification.direct_paths.insert(path.to_string());
        }
    }
    for strip in strips {
        if !strip.has_audio() { continue; }
        if let Some(frames) = frames {
            if !strip.audible_frames.overlaps(&frames) { continue; }
        }
        let strip_volume = paths.animation_of(strip.volume_path.as_deref());
        let meta_volume = paths.animation_of(strip.meta_volume_path.as_deref());
        let volume = strip_volume.combine(meta_volume);
        if volume == SoundAudioPropertyAnimation::Direct {
            if strip_volume == SoundAudioPropertyAnimation::Direct {
                if let Some(p) = &strip.volume_path {
                    classification.direct_paths.insert(p.clone());
                }
            }
            if meta_volume == SoundAudioPropertyAnimation::Direct {
                if let Some(p) = &strip.meta_volume_path {
                    classification.direct_paths.insert(p.clone());
                }
            }
        }
        let pan = paths.animation_of(strip.pan_path.as_deref());
        if pan == SoundAudioPropertyAnimation::Direct {
            if let Some(p) = &strip.pan_path {
                classification.direct_paths.insert(p.clone());
            }
        }
        for (animation, is_volume) in [(volume, true), (pan, false)] {
            let properties = match animation {
                SoundAudioPropertyAnimation::Direct => &mut classification.direct,
                SoundAudioPropertyAnimation::Driven => &mut classification.driven,
                SoundAudioPropertyAnimation::None => continue,
            };
            if is_volume {
                properties.strip_volumes.insert(strip.handle_id);
            } else {
                properties.strip_pans.insert(strip.handle_id);
            }
        }
    }
    classification
}

// ---- Animateable property (local Audaspace property model) ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimPropertyType { Volume, Panning, Pitch, Location, Orientation, TimeStretch }

#[derive(Clone, Debug)]
pub struct AnimateableProperty {
    pub count: usize,
    static_value: Vec<f32>,
    framed: BTreeMap<i32, Vec<f32>>,
    /// Frames after this point may be unknown (filled on write upstream).
    pub unknown_after: Option<i32>,
}
impl AnimateableProperty {
    pub fn new(count: usize, value: f32) -> Self {
        Self { count, static_value: vec![value; count],
               framed: BTreeMap::new(), unknown_after: None }
    }
    pub fn is_animated(&self) -> bool { !self.framed.is_empty() }
    pub fn buffer_position(&self) -> i32 {
        self.framed.keys().next().copied().unwrap_or(0)
    }
    pub fn buffer_length(&self) -> i32 {
        match (self.framed.keys().next(), self.framed.keys().next_back()) {
            (Some(&first), Some(&last)) => last - first + 1,
            _ => 0,
        }
    }
    pub fn write_static(&mut self, value: &[f32]) {
        self.static_value = value.to_vec();
        self.framed.clear();
        self.unknown_after = None;
    }
    pub fn write(&mut self, values: &[f32], frame: i32, frames: i32) {
        for i in 0..frames.max(0) {
            let start = (i as usize) * self.count;
            if start + self.count <= values.len() {
                self.framed.insert(frame + i, values[start..start + self.count].to_vec());
            }
        }
    }
    pub fn write_constant_range(&mut self, value: &[f32], frame_start: i32, frame_end: i32) {
        for frame in frame_start..frame_end {
            self.framed.insert(frame, value.to_vec());
        }
    }
    /// Read with hold interpolation: before the buffer the first value,
    /// between frames the earlier frame's value (cubic upstream).
    pub fn read(&self, frame: i32, out: &mut [f32]) {
        let value = self.framed.range(..=frame).next_back().map(|(_, v)| v)
            .or_else(|| self.framed.values().next())
            .unwrap_or(&self.static_value);
        let dest_len = self.count.min(out.len());
        let src_len = self.count.min(value.len());
        out[..dest_len].copy_from_slice(&value[..src_len]);
    }
    pub fn read_frames(&self, frame: i32, frames: i32) -> Vec<f32> {
        let mut result = Vec::new();
        for i in 0..frames.max(0) {
            let mut value = vec![0.0; self.count];
            self.read(frame + i, &mut value);
            result.extend(value);
        }
        result
    }
    pub fn discard_before(&mut self, frame: i32) {
        self.framed.retain(|&f, _| f >= frame);
    }
    /// Reset keeps the first value as the static value.
    pub fn reset(&mut self) {
        if let Some(first) = self.framed.values().next() {
            self.static_value = first.clone();
        }
        self.framed.clear();
        self.unknown_after = None;
    }
    pub fn unknown_frames_after(&self, frame: i32) -> i32 {
        match self.unknown_after {
            Some(unknown_start) if frame >= unknown_start => {
                // Unknown until the last stored frame.
                let last = self.framed.keys().next_back().copied().unwrap_or(frame);
                (last - frame).max(0)
            }
            _ => 0,
        }
    }
    pub fn copy_to(&self, dst: &mut AnimateableProperty) {
        let frames = if self.is_animated() { self.buffer_length() } else { 1 };
        let values = self.read_frames(self.buffer_position(), frames);
        dst.write_static(&values[..dst.count.min(values.len())]);
        if self.is_animated() {
            dst.write(&values, self.buffer_position(), frames);
        }
    }
}

/// Write decision for framed vs static values (set_audaspace_anim_property).
pub fn set_anim_property(property: &mut AnimateableProperty, frame: i32,
                         value: &[f32], animated: bool) {
    if frame >= 0 && (animated || property.is_animated()) {
        property.write(value, frame, 1);
    } else if !property.is_animated() {
        property.write_static(value);
    }
}

/// Hold the value at `frame` for the frames before it.
pub fn hold_recorded_frame(property: &mut AnimateableProperty, frame: i32, frames_before: i32) {
    if !property.is_animated() { return; }
    let mut value = vec![0.0; property.count];
    property.read(frame, &mut value);
    for held in (frame - frames_before).max(0)..frame {
        property.write(&value, held, 1);
    }
}

// ---- Sampling work budget / held frames ----

pub const SOUND_ANIMATION_SKIPPED_FCURVES_PER_VALUE: i64 = 16;
pub const SOUND_ANIMATION_FILLED_FRAMES_PER_VALUE: i64 = 64;
pub const SOUND_ANIMATION_PLAYBACK_SECONDS: f64 = 1.0;
pub const SOUND_ANIMATION_PLAYBACK_WORK: i64 = 16384;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeldFrames {
    pub property_id: i64,
    pub frame: i32,
    pub frames: Bounds,
}

/// Frames writing `frames` would fill, held with their read values as far
/// as `work` allows. Returns whether samples may be written now.
pub fn hold_filled_frames(property_id: i64, frames: Bounds, stored: Bounds,
                          unknown_after_frames_max: i32, work: &mut i64,
                          stored_map: &mut HashMap<i64, Bounds>,
                          held: &mut Vec<HeldFrames>) -> bool {
    let (filled, frame, from_end) = if frames.min as i64 > stored.max as i64 + 1 {
        (Bounds::new(stored.max + 1, frames.min - 1), stored.max, false)
    } else if (frames.max as i64) < stored.min as i64 - 1 {
        (Bounds::new(frames.max + 1, stored.min - 1), stored.min, true)
    } else if frames.max >= stored.min && frames.max < stored.max {
        if unknown_after_frames_max == 0 { return true; }
        let filled = Bounds::new(frames.max + 1, frames.max + unknown_after_frames_max);
        (filled, filled.max, true)
    } else {
        return true;
    };
    let count = filled.max as i64 - filled.min as i64 + 1;
    let held_count = count.min((*work).max(0).min(count)
        * SOUND_ANIMATION_FILLED_FRAMES_PER_VALUE);
    if held_count == 0 { return false; }
    let held_frames = if from_end {
        Bounds::new((filled.max as i64 - held_count + 1) as i32, filled.max)
    } else {
        Bounds::new(filled.min, (filled.min as i64 + held_count - 1) as i32)
    };
    held.push(HeldFrames { property_id, frame, frames: held_frames });
    *work -= (held_count + SOUND_ANIMATION_FILLED_FRAMES_PER_VALUE - 1)
        / SOUND_ANIMATION_FILLED_FRAMES_PER_VALUE;
    stored_map.insert(property_id, stored.merge(held_frames));
    held_count == count
}

/// Bake frame window for a request, with overflow validation.
pub fn bake_window(frame_start: i32, frame_end: i32) -> Option<(i32, i32)> {
    let bake_start = if frame_start > 0 { frame_start - 1 } else { 0 };
    let buffer_frames = (frame_end as i64 + 2).max(0);
    if buffer_frames > i32::MAX as i64 {
        return None;
    }
    Some((bake_start, buffer_frames as i32 - 1))
}

/// Shorten a request end so sampling fits the work budget. At least the
/// first requested frame (plus padding) is always sampled.
pub fn shorten_request_for_work(request: Bounds, sample_ranges: &[Bounds],
                                fcurves_num: i32, work: &mut i64) -> i32 {
    let Some((bake_start, bake_end)) = bake_window(request.min, request.max) else {
        return request.min - 1;
    };
    let frame_work = fcurves_num as i64 / SOUND_ANIMATION_SKIPPED_FCURVES_PER_VALUE;
    let mut ends: Vec<i32> = sample_ranges.iter().map(|r| r.max).collect();
    ends.sort_unstable();
    let mut frame_end = request.max;
    for frame in bake_start..=bake_end {
        if *work <= 0 && frame > request.min + 1 {
            frame_end = frame - 2;
            break;
        }
        let active = sample_ranges.iter()
            .filter(|r| frame >= r.min.max(bake_start) && frame <= r.max.min(bake_end))
            .count() as i64;
        if active > 0 {
            *work -= frame_work + active;
        }
        if ends.last().map(|&last| frame >= last).unwrap_or(true) {
            break;
        }
    }
    frame_end
}

// ---- Recording of sequence state ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundEntryBounds { pub begin: f64, pub end: f64, pub skip: f64 }

/// Entry bounds from strip frames and audio offset.
pub fn entry_bounds(start_frame: i32, end_frame: i32, frame_skip: i32,
                    audio_offset: f64, fps: f64) -> SoundEntryBounds {
    let offset_time = audio_offset - frame_skip as f64 / fps;
    if offset_time >= 0.0 {
        SoundEntryBounds { begin: start_frame as f64 / fps + offset_time,
                           end: end_frame as f64 / fps, skip: 0.0 }
    } else {
        SoundEntryBounds { begin: start_frame as f64 / fps,
                           end: end_frame as f64 / fps, skip: -offset_time }
    }
}
pub fn scene_strip_bounds(start_frame: i32, end_frame: i32, frame_skip: i32, fps: f64)
    -> SoundEntryBounds {
    SoundEntryBounds { begin: start_frame as f64 / fps, end: end_frame as f64 / fps,
                       skip: frame_skip as f64 / fps }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundEntryState {
    pub bounds: Option<SoundEntryBounds>,
    pub removed: bool,
    pub sound_id: Option<u64>,
    pub muted: bool,
    /// volume_max, volume_min, distance_max, distance_reference,
    /// attenuation, cone_angle_outer, cone_angle_inner, cone_volume_outer.
    pub speaker: Option<[f32; 8]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundListener {
    pub speed_of_sound: f32,
    pub doppler_factor: f32,
    pub distance_model: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundSequenceState {
    pub muted: Option<bool>,
    pub listener: Option<SoundListener>,
    pub fps: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundPropertyWrite {
    pub frame_start: i32,
    pub frame_end: i32,
    pub value: f32,
    pub constant_range: bool,
}
pub fn property_write_apply(property: &mut AnimateableProperty, write: &SoundPropertyWrite) {
    if write.constant_range {
        property.write_constant_range(&[write.value], write.frame_start, write.frame_end);
    } else {
        property.write(&[write.value], write.frame_start, 1);
    }
}
pub fn pitch_write(frame: i32, pitch: f32) -> Option<SoundPropertyWrite> {
    if frame >= 0 {
        Some(SoundPropertyWrite { frame_start: frame, frame_end: frame + 1,
                                  value: pitch, constant_range: false })
    } else { None }
}
pub fn pitch_constant_range(frame_start: i32, frame_end: i32, pitch: f32) -> SoundPropertyWrite {
    SoundPropertyWrite { frame_start: frame_start.max(0), frame_end: frame_end.max(0),
                         value: pitch, constant_range: true }
}

#[derive(Clone, Debug)]
pub struct SoundRecordedEntry {
    pub sequence_id: i64,
    pub recorded: Option<SoundEntryState>,
    pub state: SoundEntryState,
}
#[derive(Clone, Debug, Default)]
pub struct SoundRecordedSequence {
    pub recorded: SoundSequenceState,
    pub state: SoundSequenceState,
}
#[derive(Clone, Debug, Default)]
pub struct SoundRecordedProperty {
    pub recorded: Vec<SoundPropertyWrite>,
    pub writes: Vec<SoundPropertyWrite>,
}
#[derive(Clone, Debug, Default)]
pub struct SoundRecordedChanges {
    pub frame: i32,
    pub entries: Vec<(i64, i64, SoundEntryState)>,
    pub sequences: Vec<(i64, SoundSequenceState)>,
    pub properties: Vec<(i64, Vec<SoundPropertyWrite>)>,
}

#[derive(Clone, Debug)]
pub struct SoundRecordedReference {
    pub last_frame: i32,
    pub read_frame: i32,
    pub started_frames: Vec<(Bounds, i32)>,
}

#[derive(Clone, Debug, Default)]
pub struct SoundMixedBlock {
    pub sample: i64,
    pub readers: i32,
    pub data: Vec<u8>,
}

/// Recording state: changes collected during evaluation, applied when
/// mixdown readers reach their frame.
#[derive(Default)]
pub struct SoundRecording {
    pub entries: HashMap<i64, SoundRecordedEntry>,
    pub sequences: HashMap<i64, SoundRecordedSequence>,
    pub properties: HashMap<i64, SoundRecordedProperty>,
    pub changes: Vec<SoundRecordedChanges>,
    pub has_recorded_frame: bool,
    pub references: HashMap<(i64, Vec<i32>), SoundRecordedReference>,
    pub references_recorded_time: f64,
    pub mixdown_readers: i32,
    pub mixdown_sample: i64,
    pub mixed_blocks: Vec<SoundMixedBlock>,
}

impl SoundRecording {
    pub fn new() -> Self {
        Self { references_recorded_time: f64::INFINITY, ..Default::default() }
    }
    pub fn entry_update<F: FnOnce(&mut SoundEntryState)>(
        &mut self, sequence_id: i64, entry_id: i64,
        current: SoundEntryState, update: F) {
        let recorded = self.entries.entry(entry_id).or_insert_with(|| {
            SoundRecordedEntry { sequence_id, recorded: Some(current.clone()), state: current }
        });
        update(&mut recorded.state);
    }
    pub fn entry_add(&mut self, sequence_id: i64, entry_id: i64, state: SoundEntryState) {
        self.entries.insert(entry_id, SoundRecordedEntry {
            sequence_id, recorded: None, state,
        });
    }
    pub fn sequence_update<F: FnOnce(&mut SoundSequenceState)>(&mut self, sequence_id: i64, update: F) {
        update(&mut self.sequences.entry(sequence_id).or_default().state);
    }
    pub fn property_write(&mut self, property_id: i64, write: SoundPropertyWrite) {
        self.properties.entry(property_id).or_default().writes.push(write);
    }

    /// Record changes of the evaluated frame; returns added entry ids.
    pub fn record_changes(&mut self, frame: i32) -> Vec<i64> {
        let mut changes = SoundRecordedChanges { frame, ..Default::default() };
        let mut added = Vec::new();
        self.entries.retain(|&entry_id, entry| {
            if entry.recorded.as_ref() == Some(&entry.state) {
                return true;
            }
            if entry.recorded.is_none() {
                added.push(entry_id);
            }
            changes.entries.push((entry.sequence_id, entry_id, entry.state.clone()));
            entry.recorded = Some(entry.state.clone());
            !entry.state.removed
        });
        for (&sequence_id, sequence) in self.sequences.iter_mut() {
            if sequence.recorded != sequence.state {
                changes.sequences.push((sequence_id, sequence.state.clone()));
                sequence.recorded = sequence.state.clone();
            }
        }
        self.properties.retain(|&property_id, property| {
            if property.writes.is_empty() {
                return false;
            }
            if property.writes != property.recorded {
                changes.properties.push((property_id, property.writes.clone()));
                property.recorded = property.writes.clone();
            }
            property.writes.clear();
            true
        });
        if !changes.entries.is_empty() || !changes.sequences.is_empty()
            || !changes.properties.is_empty() {
            self.changes.push(changes);
        }
        added
    }

    /// Apply recorded state up to `frame`, returning what was applied in
    /// application order (properties, entries, sequences per frame).
    pub fn apply_up_to(&mut self, frame: i32) -> Vec<SoundRecordedChanges> {
        let mut applied = Vec::new();
        while self.changes.first().map(|c| c.frame <= frame).unwrap_or(false) {
            applied.push(self.changes.remove(0));
        }
        applied
    }

    pub fn record_reference(&mut self, sequence_id: i64, reference: &[i32],
                            frames: Bounds, frame: i32) {
        let recorded = self.references
            .entry((sequence_id, reference.to_vec()))
            .or_insert(SoundRecordedReference {
                last_frame: frame, read_frame: frame, started_frames: Vec::new(),
            });
        recorded.last_frame = frame;
        if frames.min <= frames.max
            && recorded.started_frames.last().map(|(_, f)| *f != frame).unwrap_or(true) {
            recorded.started_frames.push((frames, frame));
        }
    }

    /// Update references_recorded_time after recording `frame`.
    pub fn update_references(&mut self, frame: i32, fps: f64) {
        self.references_recorded_time = f64::INFINITY;
        let mut recorded_time = f64::INFINITY;
        self.references.retain(|_, recorded| {
            if recorded.last_frame != frame {
                return false;
            }
            if !recorded.started_frames.is_empty() {
                let read_until = recorded.started_frames.last().unwrap().0.max
                    - (SOUND_ANIMATION_FRAMES_AHEAD - 1);
                let index = recorded.started_frames.iter()
                    .position(|(frames, _)| frames.max >= read_until)
                    .unwrap_or(recorded.started_frames.len() - 1);
                if index > 0 || read_until >= recorded.started_frames[index].0.min {
                    recorded.read_frame = recorded.read_frame
                        .max(recorded.started_frames[index].1);
                    recorded.started_frames.drain(..index);
                }
            }
            recorded_time = recorded_time.min(recorded.read_frame as f64 / fps);
            true
        });
        self.references_recorded_time = recorded_time;
    }

    pub fn references_recorded(&self, time: f64) -> bool {
        time <= self.references_recorded_time
    }

    /// Frame before which single-frame values may be discarded.
    pub fn discard_read_frame(&self, sample_rate: f64, fps: f64,
                              cache_type: AudioAnimationCacheType) -> Option<i32> {
        if self.mixdown_readers == 0 || cache_type == AudioAnimationCacheType::Explicit {
            return None;
        }
        Some((self.mixdown_sample as f64 / sample_rate * fps).floor() as i32 - 2)
    }

    // Mixdown block sharing between readers.
    pub fn mixdown_open(&mut self, sample: i64) -> bool {
        let first = self.mixdown_readers == 0;
        if first {
            self.mixdown_sample = sample;
        }
        self.mixdown_readers += 1;
        first
    }
    /// Take a previously mixed block for `sample`/`size`, if present.
    pub fn mixdown_take_block(&mut self, sample: i64, size: usize) -> Option<Vec<u8>> {
        let index = self.mixed_blocks.iter()
            .position(|b| b.sample == sample && b.data.len() == size)?;
        let data = self.mixed_blocks[index].data.clone();
        self.mixed_blocks[index].readers -= 1;
        if self.mixed_blocks[index].readers == 0 {
            self.mixed_blocks.remove(index);
        }
        Some(data)
    }
    pub fn mixdown_store_block(&mut self, sample: i64, length: i64, data: Vec<u8>) {
        self.mixdown_sample += length;
        if self.mixdown_readers > 1 {
            self.mixed_blocks.push(SoundMixedBlock {
                sample, readers: self.mixdown_readers - 1, data,
            });
        }
    }
    pub fn mixdown_close(&mut self, sample: i64) -> bool {
        self.mixdown_readers -= 1;
        self.mixed_blocks.retain_mut(|block| {
            !(block.sample >= sample && { block.readers -= 1; block.readers == 0 })
        });
        self.mixdown_readers == 0
    }
}

/// Whether a reference property needs a new version (frames played again).
pub fn reference_property_again(frames: Bounds, last_frame: i32) -> bool {
    if frames.min <= frames.max { frames.min <= last_frame } else { frames.max < last_frame }
}

pub struct SoundAnimationUse;
pub type SoundAnimationUseHandle = Arc<SoundAnimationUse>;
pub fn animation_use_alive(handle: &Weak<SoundAnimationUse>) -> bool {
    handle.upgrade().is_some()
}

// ---- Device lifecycle ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeviceSpecs {
    pub channels: i32,
    pub format: i32,
    pub rate: i32,
}
pub const FORMAT_INVALID: i32 = 0;
pub const FORMAT_S16: i32 = 1;
pub const RATE_8000: i32 = 8000;
pub const RATE_48000: i32 = 48000;

/// Normalise requested specs from user preferences.
pub fn normalize_device_specs(mut specs: DeviceSpecs, mix_buffer_size: i32) -> (DeviceSpecs, i32) {
    if specs.rate < RATE_8000 { specs.rate = RATE_48000; }
    if specs.format <= FORMAT_INVALID { specs.format = FORMAT_S16; }
    if specs.channels <= SoundChannels::Invalid as i32 {
        specs.channels = SoundChannels::Stereo as i32;
    }
    let buffer_size = if mix_buffer_size < 128 { 1024 } else { mix_buffer_size };
    (specs, buffer_size)
}

pub fn select_device_name<'a>(names: &[&'a str], preferred_index: i32,
                              forced: Option<&'a str>) -> Option<&'a str> {
    if let Some(forced) = forced {
        return Some(forced);
    }
    let mut selected = names.first().copied();
    for (i, name) in names.iter().enumerate() {
        if i as i32 == preferred_index {
            selected = Some(name);
        }
    }
    selected
}

/// Devices that must stay open (no delayed close).
pub fn device_keeps_open(name: &str) -> bool {
    matches!(name, "JACK" | "PulseAudio" | "PipeWire")
}
pub fn use_close_thread(forced_device: Option<&str>, background: bool, headless: bool) -> bool {
    if forced_device == Some("None") && (headless || background) {
        return false;
    }
    true
}

pub const DEVICE_CLOSE_DELAY_MS: i64 = 30000;

#[derive(Clone, Debug, Default)]
pub struct GlobalSoundState {
    pub force_device: Option<String>,
    pub device_name: Option<String>,
    pub initialized_specs: Option<DeviceSpecs>,
    pub device_open: bool,
    pub buffer_size: i32,
    pub need_exit: bool,
    pub use_delayed_close: bool,
    pub num_device_users: i32,
    pub last_disconnect_ms: i64,
}
impl GlobalSoundState {
    /// Begin using the device; returns true when it must be opened.
    pub fn device_use_begin(&mut self) -> bool {
        self.num_device_users += 1;
        if self.device_open { return false; }
        self.device_open = true;
        true
    }
    pub fn device_use_end_after(&mut self, now_ms: i64, after_ms: i64) {
        if self.num_device_users == 0 { return; }
        self.num_device_users -= 1;
        if self.num_device_users == 0 {
            self.last_disconnect_ms = now_ms + after_ms;
        }
    }
    pub fn device_use_end(&mut self, now_ms: i64) {
        self.device_use_end_after(now_ms, 0);
    }
    /// Delayed-close thread decision at `now_ms`.
    pub fn should_close_device(&self, now_ms: i64) -> bool {
        !self.need_exit && self.use_delayed_close && self.device_open
            && self.num_device_users == 0
            && now_ms - self.last_disconnect_ms >= DEVICE_CLOSE_DELAY_MS
    }
    pub fn close_device(&mut self) { self.device_open = false; }
    /// Initialise from preferences; returns whether the device stays open.
    pub fn init(&mut self, names: &[&str], preferred_index: i32,
                requested: DeviceSpecs, mix_buffer_size: i32) -> bool {
        self.close_device();
        let (specs, buffer_size) = normalize_device_specs(requested, mix_buffer_size);
        self.initialized_specs = Some(specs);
        self.buffer_size = buffer_size;
        self.device_name = select_device_name(
            names, preferred_index, self.force_device.as_deref())
            .map(|s| s.to_string());
        self.device_open = true;
        if self.device_name.as_deref().map(device_keeps_open).unwrap_or(false) {
            self.use_delayed_close = false;
            true
        } else {
            self.use_delayed_close = true;
            self.close_device();
            false
        }
    }
}

// ---- Scene audio state ----

#[derive(Clone, Debug, Default)]
pub struct SceneAudioState {
    pub has_sequence: bool,
    pub muted: bool,
    pub speed_of_sound: f32,
    pub doppler_factor: f32,
    pub distance_model: i32,
    pub fps: f64,
    pub playback_status: PlaybackStatus,
    pub scrub_active: bool,
    pub speaker_handles: HashSet<i64>,
    pub cache: SceneAudioCache,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackStatus { #[default] Invalid, Playing, Paused }

impl SceneAudioState {
    pub fn create(&mut self, fps: f64, audio_flag: i32, speed_of_sound: f32,
                  doppler_factor: f32, distance_model: i32) {
        self.has_sequence = true;
        self.muted = audio_flag & AUDIO_MUTE != 0;
        self.fps = if fps == 0.0 { 1.0 } else { fps };
        self.speed_of_sound = speed_of_sound;
        self.doppler_factor = doppler_factor;
        self.distance_model = distance_model;
        self.playback_status = PlaybackStatus::Invalid;
        self.scrub_active = false;
        self.speaker_handles.clear();
        self.cache = SceneAudioCache::new();
    }
    pub fn destroy(&mut self) {
        self.playback_status = PlaybackStatus::Invalid;
        self.scrub_active = false;
        self.speaker_handles.clear();
        self.has_sequence = false;
        self.cache.clear_state();
        self.cache.write_state = AudioAnimationWriteState::Normal;
    }
    pub fn ensure(&mut self, fps: f64, audio_flag: i32) {
        if !self.has_sequence {
            self.create(fps, audio_flag, 343.3, 1.0, 0);
        }
    }
    /// Play decision: start handle if invalid, seek+resume if not playing.
    pub fn play(&mut self, audio_flag: i32) -> (bool, bool, bool) {
        let start = self.playback_status == PlaybackStatus::Invalid;
        let seek_resume = self.playback_status != PlaybackStatus::Playing;
        if self.scrub_active {
            self.scrub_active = false;
            self.playback_status = PlaybackStatus::Paused;
        }
        self.playback_status = PlaybackStatus::Playing;
        (start, seek_resume, audio_flag & AUDIO_SYNC != 0)
    }
    pub fn stop(&mut self, audio_flag: i32) -> bool {
        if self.playback_status != PlaybackStatus::Invalid {
            self.playback_status = PlaybackStatus::Paused;
        }
        audio_flag & AUDIO_SYNC != 0
    }
    /// Seek/scrub decision; returns (scrub, one_frame_seconds).
    pub fn seek(&mut self, audio_flag: i32, animation_playing: bool,
                device_open: bool, audio_rate: i32, mix_buffer_size: i32) -> Option<(bool, f64)> {
        let scrub = audio_flag & AUDIO_SCRUB != 0 && !animation_playing;
        if !scrub && !device_open {
            return None;
        }
        if self.playback_status == PlaybackStatus::Invalid {
            self.playback_status = PlaybackStatus::Paused;
        }
        let one_frame = 1.0 / self.fps
            + if audio_rate > 0 { mix_buffer_size as f64 / audio_rate as f64 } else { 0.0 };
        Some((scrub, one_frame))
    }
    pub fn sync_position(&self, is_rendering: bool, audio_flag: i32,
                         synchronizer_position: f64, handle_position: f64) -> f64 {
        if is_rendering || self.playback_status == PlaybackStatus::Invalid {
            return f64::NAN;
        }
        if audio_flag & AUDIO_SYNC != 0 { synchronizer_position } else { handle_position }
    }
    /// Speaker handles that disappeared and must be removed.
    pub fn update_speaker_handles(&mut self, new_handles: HashSet<i64>) -> Vec<i64> {
        let removed: Vec<i64> = self.speaker_handles.difference(&new_handles).copied().collect();
        self.speaker_handles = new_handles;
        removed
    }
}

/// Speaker entry state from speaker/strip values.
pub fn speaker_entry_state(sound_id: Option<u64>, strip_start_frame: f64, fps: f64,
                           strip_muted: bool, speaker_flag: i16,
                           speaker_values: [f32; 8]) -> SoundEntryState {
    SoundEntryState {
        bounds: Some(SoundEntryBounds {
            begin: strip_start_frame / fps, end: f32::MAX as f64, skip: 0.0,
        }),
        removed: false,
        sound_id,
        muted: strip_muted || speaker_flag & SPK_MUTED != 0,
        speaker: Some(speaker_values),
    }
}

/// Defaults written when resetting scene audio animation.
pub struct ResetDefaults {
    pub location: [f32; 3],
    pub orientation: [f32; 4],
    pub value: f32,
}
pub fn reset_defaults() -> ResetDefaults {
    ResetDefaults { location: [0.0; 3], orientation: [1.0, 0.0, 0.0, 0.0], value: 1.0 }
}
pub fn reset_property(property: &mut AnimateableProperty, default: &[f32]) {
    property.reset();
    property.write_static(default);
}

/// Split-channel mixdown file name: `name_1.ext`, or `name_1` without a
/// usable extension.
pub fn mixdown_split_filename(filename: &str, channel: i32) -> String {
    let dot = filename.rfind('.');
    let slash = filename.rfind('/');
    let backslash = filename.rfind('\\');
    let usable = match dot {
        None => false,
        Some(d) => !(slash.map(|s| d < s).unwrap_or(false)
                     || backslash.map(|s| d < s).unwrap_or(false)),
    };
    if !usable {
        format!("{filename}_{}", channel + 1)
    } else {
        let d = dot.unwrap();
        format!("{}_{}{}", &filename[..d], channel + 1, &filename[d..])
    }
}

// ---- Waveform ----

/// Min/max/RMS triplets at `samples_per_second` from mono samples.
/// Stops early (truncating) at end-of-stream or when interrupted, and
/// normalises when the overall peak exceeds 1.
pub fn sound_read_waveform(samples: &[f32], sample_rate: f32, length: usize,
                           samples_per_second: i32, interrupt: bool) -> Vec<f32> {
    if interrupt {
        return Vec::new();
    }
    let sample_jump = sample_rate / samples_per_second as f32;
    let mut buffer = vec![0.0f32; length * 3];
    let mut overall_max = 0.0f32;
    let mut produced = length;
    for i in 0..length {
        let start = (sample_jump * i as f32).floor() as usize;
        let end = (sample_jump * (i + 1) as f32).floor() as usize;
        let len = end.saturating_sub(start);
        if len == 0 || start >= samples.len() {
            produced = i;
            break;
        }
        let chunk = &samples[start..end.min(samples.len())];
        let mut min = chunk[0];
        let mut max = chunk[0];
        let mut power = chunk[0] * chunk[0];
        for &sample in &chunk[1..] {
            min = min.min(sample);
            max = max.max(sample);
            power += sample * sample;
        }
        buffer[i * 3] = min;
        buffer[i * 3 + 1] = max;
        buffer[i * 3 + 2] = (power / len as f32).sqrt();
        overall_max = overall_max.max(max).max(-min);
        if end >= samples.len() {
            produced = i + 1;
            // Upstream breaks with length = i on EOS during this chunk;
            // a chunk fully inside the stream is kept.
            if end > samples.len() {
                produced = i;
            }
            break;
        }
    }
    buffer.truncate(produced * 3);
    if overall_max > 1.0 {
        for value in &mut buffer {
            *value /= overall_max;
        }
    }
    buffer
}

pub fn waveform_length(info_length: f32) -> usize {
    if info_length > 0.0 {
        (info_length * SOUND_WAVE_SAMPLES_PER_SECOND as f32) as usize
    } else { 0 }
}

// ---- Read-file buffer effect chain (sample-domain kernels) ----

#[derive(Clone, Copy, Debug)]
pub struct ReadFileBufferParams {
    pub low: f32,
    pub high: f32,
    pub attack: f32,
    pub release: f32,
    pub threshold: f32,
    pub accumulate: bool,
    pub additive: bool,
    pub square: bool,
    pub sthreshold: f32,
}
/// Which Audaspace effects the chain would insert, in order.
pub fn read_file_buffer_chain(params: &ReadFileBufferParams, rate: f32) -> Vec<&'static str> {
    let mut chain = vec!["ChannelMapper"];
    if params.high < rate { chain.push("Lowpass"); }
    if params.low > 0.0 { chain.push("Highpass"); }
    chain.push("Envelope");
    chain.push("LinearResample");
    if params.square { chain.push("Threshold"); }
    if params.accumulate { chain.push("Accumulator"); }
    else if params.additive { chain.push("Sum"); }
    chain
}

/// Envelope follower + optional threshold/accumulate/sum, applied to
/// mono samples. Attack/release are per-sample coefficients derived
/// from the Audaspace envelope parameters as given.
pub fn apply_envelope_chain(samples: &[f32], params: &ReadFileBufferParams) -> Vec<f32> {
    let mut envelope = 0.0f32;
    let mut accumulated = 0.0f32;
    let mut summed = 0.0f32;
    samples.iter().map(|&sample| {
        let target = sample.abs();
        let coeff = if target > envelope { params.attack } else { params.release };
        envelope += coeff.clamp(0.0, 1.0) * (target - envelope);
        let mut value = if envelope > params.threshold { envelope } else { 0.0 };
        if params.square {
            value = if value > params.sthreshold { 1.0 } else { 0.0 };
        }
        if params.accumulate {
            accumulated += value;
            if params.additive { accumulated } else { value }
        } else if params.additive {
            summed += value;
            summed
        } else {
            value
        }
    }).collect()
}

// ---- Frequency sampler ----

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowFunction { Hann, Hamming, Blackman, Rectangular }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpolationMethod { Linear, CatmullRom, BSpline }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SamplerKey {
    pub window_function: WindowFunction,
    pub fft_size: i32,
    pub channel: Option<i32>,
}

pub fn compute_window_weights(window: WindowFunction, size: usize) -> (Vec<f32>, f32) {
    let mut weights = vec![0.0f32; size];
    let pi = std::f32::consts::PI;
    for (i, weight) in weights.iter_mut().enumerate() {
        let phase = 2.0 * pi * i as f32 / (size - 1) as f32;
        *weight = match window {
            WindowFunction::Hann => 0.5 - 0.5 * phase.cos(),
            WindowFunction::Hamming => 0.54 - 0.46 * phase.cos(),
            WindowFunction::Blackman => 0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos(),
            WindowFunction::Rectangular => 1.0,
        };
    }
    let sum = weights.iter().sum();
    (weights, sum)
}

pub fn catmull_rom(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1) + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}
pub fn bspline(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
    let t2 = t * t;
    let t3 = t2 * t;
    let b0 = (1.0 - t).powi(3) / 6.0;
    let b1 = (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0;
    let b2 = (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0;
    let b3 = t3 / 6.0;
    b0 * p0 + b1 * p1 + b2 * p2 + b3 * p3
}
fn interpolate4(p: [f32; 4], t: f32, method: InterpolationMethod) -> f32 {
    match method {
        InterpolationMethod::Linear => p[1] + (p[2] - p[1]) * t,
        InterpolationMethod::CatmullRom => catmull_rom(p[0], p[1], p[2], p[3], t),
        InterpolationMethod::BSpline => bspline(p[0], p[1], p[2], p[3], t),
    }
}

/// Radix-2 FFT magnitudes for the first half of the spectrum.
pub fn fft_magnitudes(buffer: &[f32]) -> Vec<f32> {
    let n = buffer.len();
    if n < 2 || !n.is_power_of_two() {
        return vec![0.0; n / 2];
    }
    let mut real = buffer.to_vec();
    let mut imag = vec![0.0f32; n];
    // Bit-reversal permutation.
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = (i as u32).reverse_bits() >> (32 - bits);
        if (i as u32) < j {
            real.swap(i, j as usize);
            imag.swap(i, j as usize);
        }
    }
    let mut len = 2;
    while len <= n {
        let angle = -2.0 * std::f32::consts::PI / len as f32;
        let (wr, wi) = (angle.cos(), angle.sin());
        for start in (0..n).step_by(len) {
            let (mut cwr, mut cwi) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (ur, ui) = (real[start + k], imag[start + k]);
                let (vr, vi) = (real[start + k + len / 2], imag[start + k + len / 2]);
                let (tr, ti) = (vr * cwr - vi * cwi, vr * cwi + vi * cwr);
                real[start + k] = ur + tr;
                imag[start + k] = ui + ti;
                real[start + k + len / 2] = ur - tr;
                imag[start + k + len / 2] = ui - ti;
                let next_wr = cwr * wr - cwi * wi;
                cwi = cwr * wi + cwi * wr;
                cwr = next_wr;
            }
        }
        len *= 2;
    }
    (0..n / 2).map(|i| (real[i] * real[i] + imag[i] * imag[i]).sqrt()).collect()
}

/// Frequency sampler over an in-memory interleaved sample buffer.
pub struct SoundFrequencySampler {
    pub key: SamplerKey,
    pub samples_per_second: i32,
    pub window_cache_stride: i32,
    samples: Vec<f32>,
    channels: i32,
    window_weights: Vec<f32>,
    weights_sum: f32,
    window_caches: Mutex<Vec<Option<Vec<f32>>>>,
}

impl SoundFrequencySampler {
    pub fn new(info: &SoundInfo, key: SamplerKey, samples: Vec<f32>, channels: i32)
        -> Option<Self>
    {
        if let Some(channel) = key.channel {
            if channel < 0 || channel >= info.channels as i32 {
                return None;
            }
        }
        let (window_weights, weights_sum) =
            compute_window_weights(key.window_function, key.fft_size as usize);
        let stride = key.fft_size / 8;
        let window_count = ((info.length * info.samplerate as f32 / stride as f32).ceil() as i32)
            .max(0) as usize;
        Some(Self {
            key, samples_per_second: info.samplerate, window_cache_stride: stride,
            samples, channels, window_weights, weights_sum,
            window_caches: Mutex::new(vec![None; window_count]),
        })
    }

    fn compute_fft(&self, start_sample: i32) -> Option<Vec<f32>> {
        let frequencies_num = (self.key.fft_size / 2) as usize;
        let channels = self.channels.max(1) as usize;
        let mut buffer = vec![0.0f32; self.key.fft_size as usize];
        if let Some(channel) = self.key.channel {
            if channel < 0 || channel as usize >= channels {
                return None;
            }
            for i in 0..buffer.len() {
                let index = (start_sample as usize + i) * channels + channel as usize;
                if index < self.samples.len() {
                    buffer[i] = self.samples[index];
                }
            }
        } else {
            for i in 0..buffer.len() {
                let mut sum = 0.0;
                for c in 0..channels {
                    let index = (start_sample as usize + i) * channels + c;
                    if index < self.samples.len() {
                        sum += self.samples[index];
                    }
                }
                buffer[i] = sum / channels as f32;
            }
        }
        for (sample, weight) in buffer.iter_mut().zip(&self.window_weights) {
            *sample *= weight;
        }
        let scaling = 1.0 / self.weights_sum;
        let mut magnitudes = fft_magnitudes(&buffer);
        magnitudes.resize(frequencies_num, 0.0);
        for magnitude in &mut magnitudes {
            *magnitude *= scaling;
        }
        Some(magnitudes)
    }

    fn ensure_window_cache(&self, window_i: i32) -> Option<Vec<f32>> {
        let mut caches = self.window_caches.lock().unwrap();
        if caches.is_empty() {
            return None;
        }
        let index = window_i.clamp(0, caches.len() as i32 - 1) as usize;
        if caches[index].is_none() {
            let fft = self.compute_fft(index as i32 * self.window_cache_stride)?;
            // Prefix sum of amplitudes for constant-time range lookup.
            let mut cumulative = vec![0.0f32; fft.len() + 1];
            let mut sum = 0.0;
            for (i, value) in fft.iter().enumerate() {
                cumulative[i] = sum;
                sum += value.abs();
            }
            cumulative[fft.len()] = sum;
            caches[index] = Some(cumulative);
        }
        caches[index].clone()
    }

    fn sample_cumulative(&self, window_values: &[f32], frequency: f32,
                         method: InterpolationMethod) -> f32 {
        let max_i = window_values.len() as i32 - 1;
        let i_float = frequency * self.key.fft_size as f32 / self.samples_per_second as f32;
        let i_pre = (i_float.floor() as i32).clamp(0, max_i);
        let i_post = (i_pre + 1).min(max_i);
        let t = i_float - i_float.floor();
        let at = |i: i32| window_values[i.clamp(0, max_i) as usize];
        interpolate4([at(i_pre - 1), at(i_pre), at(i_post), at(i_post + 1)], t, method)
    }

    fn sample_range_in_window(&self, window_i: i32, low: f32, high: f32,
                              method: InterpolationMethod) -> f32 {
        let Some(window) = self.ensure_window_cache(window_i) else { return 0.0; };
        self.sample_cumulative(&window, high, method)
            - self.sample_cumulative(&window, low, method)
    }

    pub fn sample(&self, time: f32, low: f32, high: f32,
                  time_interpolation: InterpolationMethod,
                  frequency_interpolation: InterpolationMethod) -> f32 {
        if low >= high {
            return 0.0;
        }
        let i_float = ((time * self.samples_per_second as f32
            - self.key.fft_size as f32 / 2.0) / self.window_cache_stride as f32).max(0.0);
        let i_pre = i_float.floor() as i32;
        let t = i_float - i_float.floor();
        let values = [
            self.sample_range_in_window(i_pre - 1, low, high, frequency_interpolation),
            self.sample_range_in_window(i_pre, low, high, frequency_interpolation),
            self.sample_range_in_window(i_pre + 1, low, high, frequency_interpolation),
            self.sample_range_in_window(i_pre + 2, low, high, frequency_interpolation),
        ];
        interpolate4(values, t, time_interpolation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_ranges_add_missing_contain() {
        let mut ranges = vec![Bounds::new(10, 20)];
        frame_ranges_add(&mut ranges, Bounds::new(21, 25));
        assert_eq!(ranges, [Bounds::new(10, 25)]);
        frame_ranges_add(&mut ranges, Bounds::new(0, 5));
        assert_eq!(ranges, [Bounds::new(0, 5), Bounds::new(10, 25)]);
        assert!(frame_ranges_contain(&ranges, Bounds::new(12, 20)));
        assert_eq!(frame_ranges_missing(&ranges, Bounds::new(3, 12)),
                   [Bounds::new(6, 9)]);
    }
    #[test]
    fn cache_requests_extend_and_reset() {
        let mut cache = SceneAudioCache::new();
        cache.store(Bounds::new(0, 10), false, None, AudioAnimationCacheType::Automatic);
        let requests = scene_audio_animation_requests(
            &cache, 1, true, &[Bounds::new(5, 15)], None);
        assert_eq!(requests.len(), 1);
        assert_eq!((requests[0].frame_start, requests[0].frame_end), (11, 15));
        assert!(requests[0].extend && !requests[0].reset);
        // Dirty cache that is being read resets without discarding.
        cache.dirty = true;
        cache.recording_alive = true;
        let requests = scene_audio_animation_requests(
            &cache, 1, true, &[Bounds::new(0, 10)], None);
        assert_eq!(requests.len(), 1);
        assert!(!requests[0].reset);
        assert_eq!(scene_audio_frame(true, AudioAnimationCacheType::Automatic, 0.5, 7), -1);
        assert_eq!(scene_audio_frame(true, AudioAnimationCacheType::None, 0.5, 7), 7);
    }
    #[test]
    fn classification_combines_meta_volume() {
        let mut paths = SoundSceneAnimatedPaths::default();
        paths.add_fcurve("audio_volume", 0, false);
        paths.add_fcurve("strip.volume", 0, false);
        paths.add_fcurve("meta.volume", 0, true);
        paths.add_fcurve("strip.pan", 0, false);
        assert_eq!(paths.fcurves_num, 3);
        let strip = StripAudioInfo {
            handle_id: 9, strip_type: STRIP_TYPE_SOUND, has_sound: true, has_scene: false,
            audible_frames: Bounds::new(0, 10),
            volume_path: Some("strip.volume".into()),
            meta_volume_path: Some("meta.volume".into()),
            pan_path: Some("strip.pan".into()),
            volume: 0.5, meta_volume: Some(0.5), pan: 0.0,
        };
        let class = classify_scene_audio(&paths, Some("audio_volume"), &[strip], None);
        assert!(class.direct.scene_volume);
        // Driven meta volume makes strip volume driven overall.
        assert!(class.driven.strip_volumes.contains(&9));
        assert!(class.direct.strip_pans.contains(&9));
    }
    #[test]
    fn recording_record_and_apply() {
        let mut recording = SoundRecording::new();
        recording.entry_add(1, 10, SoundEntryState { muted: false, ..Default::default() });
        recording.sequence_update(1, |s| s.muted = Some(true));
        recording.property_write(5, pitch_write(3, 1.5).unwrap());
        let added = recording.record_changes(3);
        assert_eq!(added, [10]);
        assert_eq!(recording.changes.len(), 1);
        // Same state again: no new changes.
        recording.property_write(5, pitch_write(3, 1.5).unwrap());
        assert!(recording.record_changes(4).is_empty());
        assert_eq!(recording.changes.len(), 1);
        let applied = recording.apply_up_to(3);
        assert_eq!(applied.len(), 1);
        assert!(recording.changes.is_empty());
        // Mixdown block sharing.
        assert!(recording.mixdown_open(0));
        assert!(!recording.mixdown_open(0));
        recording.mixdown_store_block(0, 4, vec![1, 2, 3, 4]);
        assert_eq!(recording.mixdown_take_block(0, 4), Some(vec![1, 2, 3, 4]));
        assert!(!recording.mixdown_close(0));
        assert!(recording.mixdown_close(0));
    }
    #[test]
    fn entry_bounds_and_device_state() {
        let bounds = entry_bounds(24, 48, 12, 0.0, 24.0);
        assert_eq!(bounds.begin, 1.0);
        assert_eq!(bounds.skip, 0.5);
        let bounds = entry_bounds(24, 48, 0, 0.5, 24.0);
        assert_eq!(bounds.begin, 1.5);
        assert_eq!(bounds.skip, 0.0);
        let (specs, buffer) = normalize_device_specs(
            DeviceSpecs { channels: 0, format: 0, rate: 100 }, 64);
        assert_eq!((specs.channels, specs.format, specs.rate, buffer), (2, 1, 48000, 1024));
        let mut state = GlobalSoundState::default();
        assert!(state.device_use_begin());
        assert!(!state.device_use_begin());
        state.device_use_end(0);
        state.use_delayed_close = true;
        assert!(!state.should_close_device(1000));
        state.device_use_end(0);
        assert!(state.should_close_device(DEVICE_CLOSE_DELAY_MS));
        assert_eq!(mixdown_split_filename("mix.wav", 0), "mix_1.wav");
        assert_eq!(mixdown_split_filename("dir.name/mix", 1), "dir.name/mix_2");
    }
    #[test]
    fn waveform_and_sampler() {
        let samples = vec![0.5f32; 480];
        let waveform = sound_read_waveform(&samples, 480.0, 2, 250, false);
        assert!(!waveform.is_empty());
        assert!((waveform[1] - 0.5).abs() < 1e-6);
        assert!((waveform[2] - 0.5).abs() < 1e-6);
        // Loud samples normalise.
        let loud = sound_read_waveform(&vec![2.0f32; 480], 480.0, 1, 250, false);
        assert!((loud[1] - 1.0).abs() < 1e-6);

        // Sine at bin 8 of a 256 FFT, 8000 Hz sample rate -> 250 Hz.
        let info = SoundInfo { channels: SoundChannels::Mono, samplerate: 8000, length: 0.128 };
        let sine: Vec<f32> = (0..1024).map(|i| {
            (2.0 * std::f32::consts::PI * 250.0 * i as f32 / 8000.0).sin()
        }).collect();
        let key = SamplerKey { window_function: WindowFunction::Rectangular,
                               fft_size: 256, channel: None };
        let sampler = SoundFrequencySampler::new(&info, key, sine, 1).unwrap();
        let near = sampler.sample(0.05, 200.0, 300.0,
                                  InterpolationMethod::Linear, InterpolationMethod::Linear);
        let far = sampler.sample(0.05, 1000.0, 1100.0,
                                 InterpolationMethod::Linear, InterpolationMethod::Linear);
        assert!(near > far + 0.1, "near={near} far={far}");
        assert_eq!(sampler.sample(0.05, 300.0, 200.0,
                                  InterpolationMethod::Linear, InterpolationMethod::Linear), 0.0);
    }
    #[test]
    fn sound_file_exists_and_runtime_tags() {
        let mut sounds = Vec::new();
        let info = SoundInfo { channels: SoundChannels::Stereo, samplerate: 44100, length: 1.0 };
        let a = sound_new_file_exists(&mut sounds, "audio/tone.wav", 0, "/blend", Some(info));
        let b = sound_new_file_exists(&mut sounds, "./audio/tone.wav", 0, "/blend", Some(info));
        assert_eq!(a, b);
        assert_eq!(sounds[a].users, 2);
        assert_eq!(sounds[a].samplerate, 44100);
        let c = sound_new_file_exists(&mut sounds, "audio/tone.wav", 1, "/blend", Some(info));
        assert_ne!(a, c);
        // Waveform no-reload tag is one-shot.
        sounds[a].runtime.waveform = Some(vec![1.0]);
        sounds[a].runtime.tags.insert(SoundTags::WAVEFORM_NO_RELOAD);
        sounds[a].runtime.free_waveform();
        assert!(sounds[a].runtime.waveform.is_some());
        sounds[a].runtime.free_waveform();
        assert!(sounds[a].runtime.waveform.is_none());
    }
    #[test]
    fn held_frames_and_work_shortening() {
        let mut work = 10i64;
        let mut stored_map = HashMap::new();
        let mut held = Vec::new();
        // Stored 0..10, writing 20..30 fills 11..19 (9 frames).
        let ok = hold_filled_frames(1, Bounds::new(20, 30), Bounds::new(0, 10),
                                    0, &mut work, &mut stored_map, &mut held);
        assert!(ok);
        assert_eq!(held[0].frames, Bounds::new(11, 19));
        assert_eq!(held[0].frame, 10);
        let mut work = 0i64;
        let end = shorten_request_for_work(
            Bounds::new(10, 100), &[Bounds::new(9, 101)], 0, &mut work);
        assert!(end < 100);
    }
}
