//! Rust port of upstream Blender file `source/blender/sequencer/intern/media_presence.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/media_presence.cc";
pub const ORIGINAL_LINES: u32 = 185;
pub const STATUS: &str = "written-partial: filesystem existence checks modelled as a caller-supplied predicate; path absolutization modelled as join with blend dir";

//! Cache of "is this strip's media missing on disk" answers.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_IMAGE: u32 = 0;

#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub dirpath: String,
    /// Element filenames; movies use only the first, images use all.
    pub filenames: Vec<String>,
    pub has_data: bool,
    pub sound: Option<Sound>,
    pub children: Vec<Strip>,
}

#[derive(Clone, Debug, Default)]
pub struct Sound {
    pub name: String,
    pub filepath: String,
    pub packed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub blend_dir: String,
    pub has_editing: bool,
}

fn absolutize(path: &Path, blend_dir: &str) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix("//") {
        return Path::new(blend_dir).join(rest);
    }
    if path.is_absolute() { path.to_path_buf() } else { Path::new(blend_dir).join(path) }
}

fn check_sound_media_missing<F: Fn(&Path) -> bool>(
    sound: Option<&Sound>, blend_dir: &str, exists: &F,
) -> bool {
    let Some(sound) = sound else { return false };
    !exists(&absolutize(Path::new(&sound.filepath), blend_dir))
}

fn check_media_missing<F: Fn(&Path) -> bool>(
    scene: &Scene, strip: Option<&Strip>, exists: &F,
) -> bool {
    let Some(strip) = strip else { return false };
    if !strip.has_data && strip.strip_type != STRIP_TYPE_META { return false; }
    if matches!(strip.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE) && strip.has_data {
        let count = if strip.strip_type == STRIP_TYPE_IMAGE {
            strip.filenames.len()
        } else {
            usize::min(1, strip.filenames.len())
        };
        for filename in &strip.filenames[..count] {
            let joined = Path::new(&strip.dirpath).join(filename);
            if !exists(&absolutize(&joined, &scene.blend_dir)) { return true; }
        }
    }
    if strip.strip_type == STRIP_TYPE_META {
        for child in &strip.children {
            if check_media_missing(scene, Some(child), exists) { return true; }
        }
    }
    false
}

/// Presence cache: strip name and sound name keyed maps, as upstream keys
/// sound strips by their shared sound datablock instead of the strip.
#[derive(Default)]
pub struct MediaPresence {
    pub map_seq: HashMap<String, bool>,
    pub map_sound: HashMap<String, bool>,
}

/// Scene runtime slot holding the cache (upstream: Editing runtime).
#[derive(Default)]
pub struct SceneRuntime {
    pub media_presence: Option<MediaPresence>,
}

static PRESENCE_LOCK: Mutex<()> = Mutex::new(());

fn get_media_presence_cache(runtime: &mut SceneRuntime) -> &mut MediaPresence {
    runtime.media_presence.get_or_insert_with(MediaPresence::default)
}

pub fn media_presence_is_missing<F: Fn(&Path) -> bool>(
    scene: Option<&Scene>,
    runtime: &mut SceneRuntime,
    strip: Option<&Strip>,
    exists: &F,
) -> bool {
    let (Some(scene), Some(strip)) = (scene, strip) else { return false };
    if !scene.has_editing { return false; }
    let _guard = PRESENCE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if strip.strip_type == STRIP_TYPE_SOUND {
        if let Some(sound) = &strip.sound {
            if sound.packed { return false; }
            let key = sound.name.clone();
            let cache = get_media_presence_cache(runtime);
            if let Some(v) = cache.map_sound.get(&key) { return *v; }
            let missing = check_sound_media_missing(strip.sound.as_ref(), &scene.blend_dir, exists);
            cache.map_sound.insert(key, missing);
            return missing;
        }
        return check_sound_media_missing(None, &scene.blend_dir, exists);
    }
    let key = strip.name.clone();
    let cache = get_media_presence_cache(runtime);
    if let Some(v) = cache.map_seq.get(&key) { return *v; }
    let missing = check_media_missing(scene, Some(strip), exists);
    cache.map_seq.insert(key, missing);
    missing
}

pub fn media_presence_set_missing(
    scene: Option<&Scene>, runtime: &mut SceneRuntime, strip: Option<&Strip>, missing: bool,
) {
    let (Some(scene), Some(strip)) = (scene, strip) else { return };
    if !scene.has_editing { return; }
    let _guard = PRESENCE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let cache = get_media_presence_cache(runtime);
    if strip.strip_type == STRIP_TYPE_SOUND {
        if let Some(sound) = &strip.sound {
            cache.map_sound.insert(sound.name.clone(), missing);
        }
    } else {
        cache.map_seq.insert(strip.name.clone(), missing);
    }
}

pub fn media_presence_invalidate_strip(
    scene: Option<&Scene>, runtime: &mut SceneRuntime, strip: Option<&Strip>,
) {
    let _guard = PRESENCE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if scene.is_some_and(|s| s.has_editing) {
        if let (Some(cache), Some(strip)) = (&mut runtime.media_presence, strip) {
            cache.map_seq.remove(&strip.name);
        }
    }
}

pub fn media_presence_invalidate_sound(
    scene: Option<&Scene>, runtime: &mut SceneRuntime, sound: Option<&Sound>,
) {
    let _guard = PRESENCE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if scene.is_some_and(|s| s.has_editing) {
        if let (Some(cache), Some(sound)) = (&mut runtime.media_presence, sound) {
            cache.map_sound.remove(&sound.name);
        }
    }
}

pub fn media_presence_free(scene: Option<&Scene>, runtime: &mut SceneRuntime) {
    let _guard = PRESENCE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if scene.is_some_and(|s| s.has_editing) {
        runtime.media_presence = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn image_sequence_any_missing_counts() {
        let scene = Scene { blend_dir: "/proj".into(), has_editing: true, ..Default::default() };
        let strip = Strip { name: "img".into(), strip_type: STRIP_TYPE_IMAGE, has_data: true,
            dirpath: "//frames".into(), filenames: vec!["a.png".into(), "b.png".into()],
            ..Default::default() };
        let mut rt = SceneRuntime::default();
        let exists = |p: &Path| p.ends_with("a.png");
        assert!(media_presence_is_missing(Some(&scene), &mut rt, Some(&strip), &exists));
        // Cached: even an all-exists predicate keeps the old answer.
        assert!(media_presence_is_missing(Some(&scene), &mut rt, Some(&strip), &|_| true));
        media_presence_invalidate_strip(Some(&scene), &mut rt, Some(&strip));
        assert!(!media_presence_is_missing(Some(&scene), &mut rt, Some(&strip), &|_| true));
    }
    #[test]
    fn packed_sound_never_missing() {
        let scene = Scene { has_editing: true, ..Default::default() };
        let strip = Strip { name: "s".into(), strip_type: STRIP_TYPE_SOUND, has_data: true,
            sound: Some(Sound { name: "snd".into(), filepath: "x.wav".into(), packed: true }),
            ..Default::default() };
        let mut rt = SceneRuntime::default();
        assert!(!media_presence_is_missing(Some(&scene), &mut rt, Some(&strip), &|_| false));
    }
}
