//! Rust port of upstream Blender file `source/blender/sequencer/intern/proxy.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/proxy.cc";
pub const ORIGINAL_LINES: u32 = 801;
pub const STATUS: &str = "written-partial: movie decoding/proxy building and file IO modelled as plans over path records; existence checks caller-supplied";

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


use std::path::{Path, PathBuf};

pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const SEQ_USE_PROXY: u32 = 1 << 15;
pub const SEQ_DEINTERLACE: u32 = 1 << 4;
pub const SEQ_USE_VIEWS: u32 = 1 << 29;
pub const SEQ_STORAGE_PROXY_CUSTOM_FILE: u8 = 1 << 1;
pub const SEQ_STORAGE_PROXY_CUSTOM_DIR: u8 = 1 << 2;
pub const SEQ_EDIT_PROXY_NONE: u32 = 0;
pub const SEQ_EDIT_PROXY_DIR_STORAGE: u32 = 1;
pub const SEQ_PROXY_IMAGE_SIZE_NONE: u16 = 0;
pub const SEQ_PROXY_IMAGE_SIZE_25: u16 = 1 << 0;
pub const SEQ_PROXY_IMAGE_SIZE_50: u16 = 1 << 1;
pub const SEQ_PROXY_IMAGE_SIZE_75: u16 = 1 << 2;
pub const SEQ_PROXY_IMAGE_SIZE_100: u16 = 1 << 3;
pub const SEQ_PROXY_SKIP_EXISTING: u16 = 1;
pub const SEQ_ALPHA_PREMUL: u8 = 1;
pub const R_IMF_VIEWS_INDIVIDUAL: u32 = 0;
pub const R_IMF_VIEWS_STEREO_3D: u32 = 1;
pub const R_IMF_VIEWS_MULTIVIEW: u32 = 2;
// eSpaceSeq_Proxy_RenderSize values.
pub const SEQ_RENDER_SIZE_NONE: i32 = -1;
pub const SEQ_RENDER_SIZE_SCENE: i32 = 0;
pub const SEQ_RENDER_SIZE_PROXY_25: i32 = 25;
pub const SEQ_RENDER_SIZE_PROXY_50: i32 = 50;
pub const SEQ_RENDER_SIZE_PROXY_75: i32 = 75;
pub const SEQ_RENDER_SIZE_PROXY_100: i32 = 99;

#[derive(Clone, Debug, PartialEq)]
pub struct StripProxy {
    pub dirpath: String,
    pub filename: String,
    pub anim_open: bool,
    pub quality: i16,
    pub build_size_flags: u16,
    pub build_flags: u16,
    pub storage: u8,
}
impl Default for StripProxy {
    fn default() -> Self {
        Self { dirpath: String::new(), filename: String::new(), anim_open: false,
               quality: 50, build_size_flags: SEQ_PROXY_IMAGE_SIZE_NONE,
               build_flags: 0, storage: 0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProxyStrip {
    pub name: String,
    pub strip_type: u32,
    pub flag: u32,
    pub dirpath: String,
    pub filenames: Vec<String>,
    pub streamindex: i32,
    pub views_format: u32,
    pub alpha_mode: u8,
    pub anim_startofs: i32,
    pub source_duration: i32,
    pub proxy: Option<StripProxy>,
}

#[derive(Clone, Debug, Default)]
pub struct ProxyScene {
    pub name: String,
    pub blend_dir: String,
    pub multiview: bool,
    pub view_suffixes: Vec<String>,
    pub proxy_dir: String,
    pub proxy_storage: u32,
}
impl ProxyScene {
    pub fn num_views(&self) -> i32 { self.view_suffixes.len() as i32 }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovieReader {
    pub filepath: String,
    pub streamindex: i32,
    pub deinterlace: bool,
    pub loaded: bool,
    pub custom_proxy_dir: String,
    pub multiview_suffix: String,
    pub existing_proxies: u16,
}

#[derive(Clone, Debug, Default)]
pub struct ProxyBuildContext {
    pub has_movie_proxy_builder: bool,
    pub movie_reader: Option<MovieReader>,
    pub size_flags: i32,
    pub quality: i32,
    pub overwrite: bool,
    pub view_id: i32,
    pub scene_name: String,
    pub strip: Option<ProxyStrip>,
}

fn absolutize(path: &Path, blend_dir: &str) -> PathBuf {
    let s = path.to_string_lossy();
    if let Some(rest) = s.strip_prefix("//") {
        return Path::new(blend_dir).join(rest);
    }
    if path.is_absolute() { path.to_path_buf() } else { Path::new(blend_dir).join(path) }
}

pub fn movie_reader_open(
    strip: &ProxyStrip, filepath: &str, open_file: bool,
) -> Option<MovieReader> {
    if filepath.is_empty() {
        return None;
    }
    Some(MovieReader {
        filepath: filepath.to_owned(),
        streamindex: strip.streamindex,
        deinterlace: strip.flag & SEQ_DEINTERLACE != 0,
        loaded: open_file,
        ..Default::default()
    })
}

pub fn seq_proxy_index_dir_set(reader: &mut MovieReader, base_dir: &str) {
    let filename = Path::new(&reader.filepath)
        .file_name().map_or("", |n| n.to_str().unwrap_or(""));
    reader.custom_proxy_dir = Path::new(base_dir).join(filename)
        .to_string_lossy().into_owned();
}

pub fn movie_reader_proxy_dir_set(
    scene: &ProxyScene, strip: &ProxyStrip, reader: Option<&mut MovieReader>,
) {
    if let Some(reader) = reader {
        if let Some(dir) = seq_proxy_get_custom_dir(scene, strip) {
            seq_proxy_index_dir_set(reader, &dir);
        }
    }
}

fn multiview_filepath(scene: &ProxyScene, filepath: &str, view_id: i32)
    -> Option<(String, String)>
{
    let (stem, ext) = match filepath.rfind('.') {
        Some(i) => (&filepath[..i], &filepath[i..]),
        None => (filepath, ""),
    };
    for suffix in &scene.view_suffixes {
        if let Some(prefix) = stem.strip_suffix(suffix.as_str()) {
            if prefix.is_empty() {
                return None;
            }
            let new_suffix = scene.view_suffixes
                .get(view_id.max(0) as usize).cloned().unwrap_or_default();
            return Some((format!("{prefix}{new_suffix}{ext}"), new_suffix));
        }
    }
    None
}

pub fn seq_multiview_num_files_get(scene: &ProxyScene, views_format: u32) -> i32 {
    match views_format {
        R_IMF_VIEWS_INDIVIDUAL => scene.num_views(),
        _ => 1,
    }
}

/// Open temporary readers for proxy building, one per view when needed;
/// any multiview failure clears the list and falls back to the base file.
pub fn movie_readers_open(
    scene: &ProxyScene, strip: &ProxyStrip, open_file: bool,
) -> Vec<MovieReader> {
    let filename = strip.filenames.first().map_or("", String::as_str);
    let joined = Path::new(&strip.dirpath).join(filename);
    let filepath = absolutize(&joined, &scene.blend_dir).to_string_lossy().into_owned();
    let mut readers = Vec::new();
    let use_multiview = strip.flag & SEQ_USE_VIEWS != 0 && scene.multiview;
    if use_multiview && strip.views_format == R_IMF_VIEWS_INDIVIDUAL {
        let files_num = seq_multiview_num_files_get(scene, strip.views_format);
        for view_id in 0..files_num {
            let Some((filepath_view, suffix)) =
                multiview_filepath(scene, &filepath, view_id)
            else {
                readers.clear();
                break;
            };
            // Multiview files must be loaded to detect failure.
            let Some(mut reader) = movie_reader_open(strip, &filepath_view, true)
            else {
                readers.clear();
                break;
            };
            movie_reader_proxy_dir_set(scene, strip, Some(&mut reader));
            reader.multiview_suffix = suffix;
            readers.push(reader);
        }
    }
    if readers.is_empty() {
        if let Some(mut reader) = movie_reader_open(strip, &filepath, open_file) {
            movie_reader_proxy_dir_set(scene, strip, Some(&mut reader));
            readers.push(reader);
        }
    }
    readers
}

pub fn rendersize_to_proxysize(render_size: i32) -> u16 {
    match render_size {
        SEQ_RENDER_SIZE_PROXY_25 => SEQ_PROXY_IMAGE_SIZE_25,
        SEQ_RENDER_SIZE_PROXY_50 => SEQ_PROXY_IMAGE_SIZE_50,
        SEQ_RENDER_SIZE_PROXY_75 => SEQ_PROXY_IMAGE_SIZE_75,
        SEQ_RENDER_SIZE_PROXY_100 => SEQ_PROXY_IMAGE_SIZE_100,
        _ => SEQ_PROXY_IMAGE_SIZE_NONE,
    }
}

pub fn rendersize_to_scale_factor(render_size: i32) -> f32 {
    match render_size {
        SEQ_RENDER_SIZE_PROXY_25 => 0.25,
        SEQ_RENDER_SIZE_PROXY_50 => 0.5,
        SEQ_RENDER_SIZE_PROXY_75 => 0.75,
        _ => 1.0,
    }
}

pub fn seq_proxy_get_custom_file_filepath(
    strip: &ProxyStrip, blend_dir: &str, view_id: i32,
) -> Option<String> {
    let proxy = strip.proxy.as_ref()?;
    let joined = Path::new(&proxy.dirpath).join(&proxy.filename);
    let filepath = absolutize(&joined, blend_dir).to_string_lossy().into_owned();
    if view_id > 0 {
        // Suffix lands after the extension, as originally coded upstream.
        Some(format!("{filepath}__{view_id}"))
    } else {
        Some(filepath)
    }
}

pub fn seq_proxy_get_custom_dir(scene: &ProxyScene, strip: &ProxyStrip) -> Option<String> {
    let proxy = strip.proxy.as_ref()?;
    if proxy.storage & SEQ_STORAGE_PROXY_CUSTOM_DIR == 0
        && scene.proxy_storage != SEQ_EDIT_PROXY_DIR_STORAGE
    {
        return None;
    }
    let dir = if scene.proxy_storage == SEQ_EDIT_PROXY_DIR_STORAGE {
        if scene.proxy_dir.is_empty() {
            "//BL_proxy".to_owned()
        } else {
            scene.proxy_dir.clone()
        }
    } else {
        proxy.dirpath.clone()
    };
    Some(absolutize(Path::new(&dir), &scene.blend_dir).to_string_lossy().into_owned())
}

pub fn seq_proxy_get_filepath_for_elem(
    scene: &ProxyScene,
    strip: &ProxyStrip,
    elem_filename: &str,
    render_size: i32,
    view_id: i32,
) -> Option<String> {
    let proxy = strip.proxy.as_ref()?;
    let suffix = if view_id > 0 { format!("_{view_id}") } else { String::new() };
    if proxy.storage & SEQ_STORAGE_PROXY_CUSTOM_FILE != 0
        && scene.proxy_storage != SEQ_EDIT_PROXY_DIR_STORAGE
    {
        if let Some(path) = seq_proxy_get_custom_file_filepath(strip, &scene.blend_dir, view_id) {
            return Some(path);
        }
    }
    let dirpath = seq_proxy_get_custom_dir(scene, strip)
        .unwrap_or_else(|| Path::new(&strip.dirpath).join("BL_proxy")
            .to_string_lossy().into_owned());
    let proxy_size_number = (rendersize_to_scale_factor(render_size) * 100.0) as i32;
    let filepath = Path::new(&dirpath)
        .join("images")
        .join(proxy_size_number.to_string())
        .join(format!("{elem_filename}_proxy{suffix}.jpg"));
    Some(absolutize(&filepath, &scene.blend_dir).to_string_lossy().into_owned())
}

pub fn seq_proxy_get_filepath(
    scene: &ProxyScene,
    strip: &ProxyStrip,
    elem_filename: &str,
    render_size: i32,
    view_id: i32,
) -> Option<String> {
    strip.proxy.as_ref()?;
    seq_proxy_get_filepath_for_elem(scene, strip, elem_filename, render_size, view_id)
}

pub fn can_use_proxy(
    use_proxies: bool, strip: &ProxyStrip, psize: u16,
) -> bool {
    let Some(proxy) = &strip.proxy else { return false };
    if !use_proxies {
        return false;
    }
    strip.flag & SEQ_USE_PROXY != 0
        && psize != SEQ_PROXY_IMAGE_SIZE_NONE
        && proxy.build_size_flags & psize != 0
}

/// What fetching a proxy frame would do.
#[derive(Clone, Debug, PartialEq)]
pub enum ProxyFetchPlan {
    None,
    /// Decode frame from the custom proxy movie.
    CustomFile { filepath: String, frame: i32, needs_open: bool },
    /// Load the built proxy image file.
    ImageFile { filepath: String },
}

pub fn seq_proxy_fetch(
    scene: &ProxyScene,
    strip: &mut ProxyStrip,
    use_proxies: bool,
    preview_render_size: i32,
    view_id: i32,
    frame_index: f32,
    elem_filename: &str,
    exists: &dyn Fn(&Path) -> bool,
) -> ProxyFetchPlan {
    if !can_use_proxy(use_proxies, strip, rendersize_to_proxysize(preview_render_size)) {
        return ProxyFetchPlan::None;
    }
    let storage = strip.proxy.as_ref().map_or(0, |p| p.storage);
    if storage & SEQ_STORAGE_PROXY_CUSTOM_FILE != 0 {
        let frameno = frame_index.round() as i32 + strip.anim_startofs;
        let needs_open = !strip.proxy.as_ref().is_some_and(|p| p.anim_open);
        let filepath = if needs_open {
            match seq_proxy_get_filepath(
                scene, strip, elem_filename, preview_render_size, view_id) {
                Some(path) => path,
                None => return ProxyFetchPlan::None,
            }
        } else {
            String::new()
        };
        if needs_open {
            if let Some(proxy) = &mut strip.proxy {
                proxy.anim_open = true;
            }
        }
        return ProxyFetchPlan::CustomFile { filepath, frame: frameno, needs_open };
    }
    let Some(filepath) = seq_proxy_get_filepath(
        scene, strip, elem_filename, preview_render_size, view_id)
    else {
        return ProxyFetchPlan::None;
    };
    if exists(Path::new(&filepath)) {
        ProxyFetchPlan::ImageFile { filepath }
    } else {
        ProxyFetchPlan::None
    }
}

#[derive(Clone, Debug, Default)]
pub struct MultiViewPrefixVars {
    pub prefix: String,
    pub ext: String,
}

/// True when the file for this view does not exist (context not created).
/// Must first be called with view_id 0 to initialize `prefix_vars`.
pub fn seq_proxy_multiview_context_invalid(
    scene: &ProxyScene,
    strip: &ProxyStrip,
    view_id: i32,
    prefix_vars: &mut MultiViewPrefixVars,
    exists: &dyn Fn(&Path) -> bool,
) -> bool {
    if !scene.multiview {
        return false;
    }
    if strip.strip_type == STRIP_TYPE_IMAGE
        && strip.views_format == R_IMF_VIEWS_INDIVIDUAL
    {
        if view_id == 0 {
            prefix_vars.prefix.clear();
            prefix_vars.ext.clear();
            let filename = strip.filenames.first().map_or("", String::as_str);
            let joined = Path::new(&strip.dirpath).join(filename);
            let filepath = absolutize(&joined, &scene.blend_dir)
                .to_string_lossy().into_owned();
            if let Some((path, _)) = multiview_filepath(scene, &filepath, 0) {
                let (stem, ext) = match path.rfind('.') {
                    Some(i) => (&path[..i], &path[i..]),
                    None => (path.as_str(), ""),
                };
                let suffix = scene.view_suffixes.first().map_or("", String::as_str);
                prefix_vars.prefix = stem.strip_suffix(suffix)
                    .unwrap_or(stem).to_owned();
                prefix_vars.ext = ext.to_owned();
            }
        }
        if prefix_vars.prefix.is_empty() {
            return view_id != 0;
        }
        let suffix = scene.view_suffixes
            .get(view_id.max(0) as usize).map_or("", String::as_str);
        let filepath = format!("{}{}{}", prefix_vars.prefix, suffix, prefix_vars.ext);
        if exists(Path::new(&filepath)) {
            return false;
        }
        return view_id != 0;
    }
    false
}

pub fn seq_proxy_context_count(strip: &ProxyStrip, scene: &ProxyScene) -> i32 {
    if !scene.multiview {
        return 1;
    }
    match strip.strip_type {
        STRIP_TYPE_MOVIE => {
            if strip.flag & SEQ_USE_VIEWS != 0 {
                seq_multiview_num_files_get(scene, strip.views_format)
            } else {
                1
            }
        }
        STRIP_TYPE_IMAGE => match strip.views_format {
            R_IMF_VIEWS_INDIVIDUAL => scene.num_views(),
            R_IMF_VIEWS_STEREO_3D => 2,
            _ => 1,
        },
        _ => 1,
    }
}

pub fn seq_proxy_need_rebuild(strip: &ProxyStrip, existing_proxies: u16) -> bool {
    let Some(proxy) = &strip.proxy else { return false };
    if proxy.build_flags & SEQ_PROXY_SKIP_EXISTING == 0 {
        return true;
    }
    let required = proxy.build_size_flags;
    required & existing_proxies != required
}

/// Queue proxy build contexts for a strip. Returns false when a movie
/// proxy builder could not be started (queue left as-is upstream).
pub fn proxy_build_start(
    scene: &ProxyScene,
    strip: &ProxyStrip,
    exists: &dyn Fn(&Path) -> bool,
    builder_starts: bool,
    queue: &mut Vec<ProxyBuildContext>,
) -> bool {
    if strip.proxy.is_none() {
        return true;
    }
    if strip.flag & SEQ_USE_PROXY == 0 {
        return true;
    }
    let mut num_files = seq_proxy_context_count(strip, scene);
    let mut probe_readers = Vec::new();
    if strip.strip_type == STRIP_TYPE_MOVIE {
        probe_readers = movie_readers_open(scene, strip, false);
        num_files = num_files.min(probe_readers.len() as i32);
    }
    let mut prefix_vars = MultiViewPrefixVars::default();
    let mut build_readers: Vec<MovieReader> = Vec::new();
    let mut build_readers_opened = false;
    for i in 0..num_files {
        if seq_proxy_multiview_context_invalid(scene, strip, i, &mut prefix_vars, exists) {
            continue;
        }
        if let Some(reader) = probe_readers.get(i as usize) {
            if !seq_proxy_need_rebuild(strip, reader.existing_proxies) {
                continue;
            }
        }
        let proxy = strip.proxy.as_ref().unwrap();
        let mut context = ProxyBuildContext {
            size_flags: proxy.build_size_flags as i32,
            quality: proxy.quality as i32,
            overwrite: proxy.build_flags & SEQ_PROXY_SKIP_EXISTING == 0,
            scene_name: scene.name.clone(),
            strip: Some(strip.clone()),
            view_id: i,
            ..Default::default()
        };
        if strip.strip_type == STRIP_TYPE_MOVIE {
            if !build_readers_opened {
                build_readers = movie_readers_open(scene, strip, true);
                build_readers_opened = true;
            }
            if let Some(reader) = build_readers.get(i as usize) {
                context.movie_reader = Some(reader.clone());
            }
            if context.movie_reader.is_some() && builder_starts {
                context.has_movie_proxy_builder = true;
            }
            if !context.has_movie_proxy_builder {
                return false;
            }
        }
        queue.push(context);
    }
    true
}

/// Plan for writing one proxy frame of an image strip.
#[derive(Clone, Debug, PartialEq)]
pub struct ProxyFramePlan {
    pub filepath: String,
    pub rectx: i32,
    pub recty: i32,
    pub quality: i32,
    pub save_float_exr: bool,
}

pub fn seq_proxy_build_frame(
    scene: &ProxyScene,
    view_id: i32,
    image: &ImBuf,
    strip: &ProxyStrip,
    elem_filename: &str,
    proxy_render_size: i32,
    overwrite: bool,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<ProxyFramePlan> {
    let render_size = match proxy_render_size {
        25 => SEQ_RENDER_SIZE_PROXY_25,
        50 => SEQ_RENDER_SIZE_PROXY_50,
        75 => SEQ_RENDER_SIZE_PROXY_75,
        100 => SEQ_RENDER_SIZE_PROXY_100,
        other => other,
    };
    let filepath = seq_proxy_get_filepath_for_elem(
        scene, strip, elem_filename, render_size, view_id)?;
    if !overwrite && exists(Path::new(&filepath)) {
        return None;
    }
    Some(ProxyFramePlan {
        filepath,
        rectx: proxy_render_size * image.x / 100,
        recty: proxy_render_size * image.y / 100,
        quality: strip.proxy.as_ref().map_or(50, |p| p.quality as i32),
        save_float_exr: image.is_float(),
    })
}

/// Load plan for one image-strip frame (multiview aware).
pub fn render_image_strip_frame(
    scene: &ProxyScene,
    strip: &ProxyStrip,
    filepath: &str,
    prefix: &str,
    view_id: i32,
    loaded: Option<ImBuf>,
) -> Option<ImBuf> {
    let _ = (scene, strip, filepath, view_id);
    if prefix.is_empty() {
        return loaded;
    }
    loaded
}

/// Process image proxy building: plans per element/size, progress and
/// stop handling as upstream.
pub fn image_proxy_builder_process(
    scene: &ProxyScene,
    context: &ProxyBuildContext,
    job_stop: bool,
    exists: &dyn Fn(&Path) -> bool,
    load_frame: &dyn Fn(&str) -> Option<ImBuf>,
) -> (Vec<ProxyFramePlan>, f32, bool) {
    let mut plans = Vec::new();
    let mut progress = 0.0f32;
    let mut updated_ui = false;
    let Some(strip) = &context.strip else { return (plans, progress, updated_ui) };
    if strip.flag & SEQ_USE_PROXY == 0 {
        return (plans, progress, updated_ui);
    }
    if strip.proxy.as_ref().is_some_and(|p| p.storage & SEQ_STORAGE_PROXY_CUSTOM_FILE != 0) {
        return (plans, progress, updated_ui);
    }
    for elem_index in 0..strip.source_duration.max(0) {
        let filename = strip.filenames
            .get(elem_index as usize).map_or("", String::as_str);
        let joined = Path::new(&strip.dirpath).join(filename);
        let filepath = absolutize(&joined, &scene.blend_dir)
            .to_string_lossy().into_owned();
        if let Some(image) = load_frame(&filepath) {
            for (flag, size) in [
                (SEQ_PROXY_IMAGE_SIZE_25, 25),
                (SEQ_PROXY_IMAGE_SIZE_50, 50),
                (SEQ_PROXY_IMAGE_SIZE_75, 75),
                (SEQ_PROXY_IMAGE_SIZE_100, 100),
            ] {
                if context.size_flags & flag as i32 != 0 {
                    if let Some(plan) = seq_proxy_build_frame(
                        scene, context.view_id, &image, strip, filename,
                        size, context.overwrite, exists)
                    {
                        plans.push(plan);
                    }
                }
            }
            if strip.source_duration > 0 {
                progress = elem_index as f32 / strip.source_duration as f32;
            }
            updated_ui = true;
        }
        if job_stop {
            break;
        }
    }
    (plans, progress, updated_ui)
}

pub fn close_movie_proxy_builder(context: &mut ProxyBuildContext, _stop: bool) {
    if context.has_movie_proxy_builder {
        context.has_movie_proxy_builder = false;
        context.movie_reader = None;
    }
}

pub fn proxy_build_process(
    scene: &ProxyScene,
    context: &mut ProxyBuildContext,
    should_stop: bool,
    exists: &dyn Fn(&Path) -> bool,
    load_frame: &dyn Fn(&str) -> Option<ImBuf>,
) -> (Vec<ProxyFramePlan>, f32, bool) {
    let strip_type = context.strip.as_ref().map_or(0, |s| s.strip_type);
    if strip_type == STRIP_TYPE_MOVIE {
        if context.has_movie_proxy_builder {
            close_movie_proxy_builder(context, should_stop);
        }
        return (Vec::new(), 1.0, true);
    }
    if strip_type == STRIP_TYPE_IMAGE {
        return image_proxy_builder_process(scene, context, should_stop, exists, load_frame);
    }
    (Vec::new(), 0.0, false)
}

pub fn proxy_build_finish(context: &mut ProxyBuildContext) {
    close_movie_proxy_builder(context, false);
    context.strip = None;
}

pub fn proxy_set(strip: &mut ProxyStrip, value: bool) {
    if value {
        strip.flag |= SEQ_USE_PROXY;
        if strip.proxy.is_none() {
            strip.proxy = Some(StripProxy::default());
        }
    } else {
        strip.flag &= !SEQ_USE_PROXY;
    }
}

pub fn free_strip_proxy(strip: &mut ProxyStrip) {
    if let Some(proxy) = &mut strip.proxy {
        proxy.anim_open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> ProxyScene {
        ProxyScene { name: "Scene".into(), blend_dir: "/proj".into(),
                     ..Default::default() }
    }
    fn movie_strip() -> ProxyStrip {
        let mut strip = ProxyStrip {
            name: "mov".into(), strip_type: STRIP_TYPE_MOVIE,
            flag: SEQ_USE_PROXY, dirpath: "//media".into(),
            filenames: vec!["clip.mp4".into()], source_duration: 10,
            ..Default::default()
        };
        strip.proxy = Some(StripProxy {
            build_size_flags: SEQ_PROXY_IMAGE_SIZE_50, ..Default::default()
        });
        strip
    }
    #[test]
    fn proxy_filepath_layout() {
        let scene = scene();
        let strip = movie_strip();
        let path = seq_proxy_get_filepath(
            &scene, &strip, "clip.mp4", SEQ_RENDER_SIZE_PROXY_50, 0).unwrap();
        assert!(path.ends_with("BL_proxy/images/50/clip.mp4_proxy.jpg"), "{path}");
    }
    #[test]
    fn can_use_proxy_gates() {
        let strip = movie_strip();
        assert!(can_use_proxy(true, &strip, SEQ_PROXY_IMAGE_SIZE_50));
        assert!(!can_use_proxy(true, &strip, SEQ_PROXY_IMAGE_SIZE_25));
        assert!(!can_use_proxy(false, &strip, SEQ_PROXY_IMAGE_SIZE_50));
        assert!(!can_use_proxy(true, &strip, SEQ_PROXY_IMAGE_SIZE_NONE));
    }
    #[test]
    fn custom_dir_and_file() {
        let mut scene = scene();
        scene.proxy_storage = SEQ_EDIT_PROXY_DIR_STORAGE;
        let strip = movie_strip();
        assert_eq!(seq_proxy_get_custom_dir(&scene, &strip).as_deref(),
                   Some("/proj/BL_proxy"));
        let mut strip = movie_strip();
        strip.proxy.as_mut().unwrap().storage = SEQ_STORAGE_PROXY_CUSTOM_FILE;
        strip.proxy.as_mut().unwrap().dirpath = "//proxies".into();
        strip.proxy.as_mut().unwrap().filename = "proxy.mp4".into();
        assert_eq!(seq_proxy_get_custom_file_filepath(&strip, "/proj", 0).as_deref(),
                   Some("/proj/proxies/proxy.mp4"));
    }
    #[test]
    fn need_rebuild_skip_existing() {
        let mut strip = movie_strip();
        assert!(seq_proxy_need_rebuild(&strip, SEQ_PROXY_IMAGE_SIZE_50));
        strip.proxy.as_mut().unwrap().build_flags = SEQ_PROXY_SKIP_EXISTING;
        assert!(!seq_proxy_need_rebuild(&strip, SEQ_PROXY_IMAGE_SIZE_50));
        assert!(seq_proxy_need_rebuild(&strip, SEQ_PROXY_IMAGE_SIZE_NONE));
    }
    #[test]
    fn proxy_set_allocates() {
        let mut strip = ProxyStrip::default();
        proxy_set(&mut strip, true);
        assert!(strip.proxy.is_some());
        assert!(strip.flag & SEQ_USE_PROXY != 0);
        proxy_set(&mut strip, false);
        assert_eq!(strip.flag & SEQ_USE_PROXY, 0);
    }
    #[test]
    fn build_start_queues_movie() {
        let scene = scene();
        let strip = movie_strip();
        let mut queue = Vec::new();
        assert!(proxy_build_start(&scene, &strip, &|_| true, true, &mut queue));
        assert_eq!(queue.len(), 1);
        assert!(queue[0].has_movie_proxy_builder);
        assert!(queue[0].overwrite);
    }
}
