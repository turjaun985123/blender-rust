//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_cachefile.hh` (commit 7d892b4e).
//! Cache files (Alembic/USD): layers, readers, time offsets.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_cachefile.hh";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written-partial: Alembic/USD cache reading reduced to layer/path bookkeeping; reader is an opaque handle";

pub const FILE_MAX: usize = 1024;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CacheFileLayer {
    pub filepath: String,
    pub is_active: bool,
    pub scale: f32,
    pub frame_offset: f32,
}
#[derive(Clone, Debug, Default)]
pub struct CacheFile {
    pub name: String,
    pub filepath: String,
    pub layers: Vec<CacheFileLayer>,
    pub active_layer_index: Option<usize>,
    pub frame: f32,
    pub frame_offset: f32,
    pub override_frame: bool,
    pub is_sequence: bool,
    pub scale: f32,
    pub velocity_scale: f32,
    pub up_axis: i8,
    pub forward_axis: i8,
    pub reload_needed: bool,
}
/// Open cache reader handle (Alembic archive upstream).
#[derive(Clone, Debug, Default)]
pub struct CacheReader { pub object_path: String, pub filepath: String }
#[derive(Clone, Debug, Default)]
pub struct Main { pub cache_files: Vec<CacheFile>, pub filepath: String }
#[derive(Clone, Debug, Default)]
pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String }

/// Add a cache file to Main; returns its index.
pub fn bke_cachefile_add(bmain: &mut Main, name: &str) -> usize {
    bmain.cache_files.push(CacheFile {
        name: name.to_owned(), scale: 1.0, velocity_scale: 1.0, ..Default::default()
    });
    bmain.cache_files.len() - 1
}
pub fn bke_cachefile_reload(_depsgraph: &Depsgraph, cache_file: &mut CacheFile) {
    cache_file.reload_needed = false;
}
pub fn bke_cachefile_eval(_bmain: &Main, depsgraph: &Depsgraph, cache_file: &mut CacheFile) {
    if !cache_file.override_frame {
        cache_file.frame = depsgraph.frame_current;
    }
    if cache_file.reload_needed { cache_file.reload_needed = false; }
}
/// Resolve the cache file path (relative to the blend-file upstream).
pub fn bke_cachefile_filepath_get(
    _bmain: &Main, _depsgraph: &Depsgraph, cache_file: &CacheFile,
) -> Option<String> {
    if cache_file.filepath.is_empty() { None } else { Some(cache_file.filepath.clone()) }
}
/// Time offset in seconds for evaluating the cache at `time`.
pub fn bke_cachefile_time_offset(cache_file: &CacheFile, time: f64, fps: f64) -> f64 {
    if fps == 0.0 { return time; }
    time + cache_file.frame_offset as f64 / fps
}
/// Frame offset for evaluating the cache at `time` (in frames).
pub fn bke_cachefile_frame_offset(cache_file: &CacheFile, time: f64) -> f64 {
    time + cache_file.frame_offset as f64
}
pub fn bke_cachefile_reader_open(
    cache_file: &CacheFile, reader: &mut Option<CacheReader>,
    _object: Option<&Object>, object_path: &str,
) {
    *reader = Some(CacheReader {
        object_path: object_path.to_owned(), filepath: cache_file.filepath.clone(),
    });
}
pub fn bke_cachefile_reader_free(_cache_file: &CacheFile, reader: &mut Option<CacheReader>) {
    *reader = None;
}
/// Add a layer for `filepath`; returns its index and makes it active
/// when it is the first layer.
pub fn bke_cachefile_add_layer(cache_file: &mut CacheFile, filepath: &str) -> usize {
    cache_file.layers.push(CacheFileLayer {
        filepath: filepath.to_owned(), scale: 1.0, ..Default::default()
    });
    let i = cache_file.layers.len() - 1;
    if cache_file.active_layer_index.is_none() {
        cache_file.active_layer_index = Some(i);
        cache_file.layers[i].is_active = true;
    }
    i
}
pub fn bke_cachefile_get_active_layer(cache_file: &CacheFile) -> Option<&CacheFileLayer> {
    cache_file.active_layer_index.and_then(|i| cache_file.layers.get(i))
}
pub fn bke_cachefile_remove_layer(cache_file: &mut CacheFile, layer_index: usize) {
    if layer_index < cache_file.layers.len() {
        cache_file.layers.remove(layer_index);
        cache_file.active_layer_index = match cache_file.active_layer_index {
            Some(i) if i == layer_index => None,
            Some(i) if i > layer_index => Some(i - 1),
            other => other,
        };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layers_and_offsets() {
        let mut main = Main::default();
        let i = bke_cachefile_add(&mut main, "sim.abc");
        let cache = &mut main.cache_files[i];
        cache.filepath = "/tmp/sim.abc".into();
        cache.frame_offset = 24.0;
        bke_cachefile_add_layer(cache, "/tmp/sim.abc");
        assert!(bke_cachefile_get_active_layer(cache).is_some());
        assert_eq!(bke_cachefile_frame_offset(cache, 10.0), 34.0);
        assert_eq!(bke_cachefile_time_offset(cache, 1.0, 24.0), 2.0);
        let mut reader = None;
        bke_cachefile_reader_open(cache, &mut reader, None, "/Cube");
        assert!(reader.is_some());
        bke_cachefile_reader_free(cache, &mut reader);
        assert!(reader.is_none());
    }
}
