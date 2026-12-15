//! Movie clip data-block: source detection inputs, sequence/proxy path
//! construction, frame mapping, image-buffer cache with distance-based
//! priority, proxy sizing, scopes data and stabilization transform.
//! Actual image/movie decoding, tracking data and GPU textures are
//! caller subsystems; frames here are owned byte buffers.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/movieclip.cc";
pub const ORIGINAL_LINES: usize = 1990;
pub const STATUS: &str = "written-partial: ImBuf/MOV decoding, blend IO, tracking copy/free, color management, undistortion solver and GPU texture creation are caller stages; path/frame/cache/proxy/scope/stabilization kernels are implemented";

use std::collections::HashMap;

// eMovieClipProxy_Size (DNA_movieclip_types.h), kept in sync with IMB.
pub const PROXY_SIZE_25: i16 = 1 << 0;
pub const PROXY_SIZE_50: i16 = 1 << 1;
pub const PROXY_SIZE_75: i16 = 1 << 2;
pub const PROXY_SIZE_100: i16 = 1 << 3;
pub const PROXY_UNDISTORTED_SIZE_25: i16 = 1 << 4;
pub const PROXY_UNDISTORTED_SIZE_50: i16 = 1 << 5;
pub const PROXY_UNDISTORTED_SIZE_75: i16 = 1 << 6;
pub const PROXY_UNDISTORTED_SIZE_100: i16 = 1 << 7;
// MovieClipSource.
pub const SRC_SEQUENCE: i32 = 1;
pub const SRC_MOVIE: i32 = 2;
// MovieClipFlag.
pub const USE_PROXY: i32 = 1 << 0;
pub const USE_PROXY_CUSTOM_DIR: i32 = 1 << 1;
pub const DATA_EXPAND: i32 = 1 << 3;
// eMovieClipProxy_RenderSize.
pub const RENDER_SIZE_FULL: i16 = 0;
pub const RENDER_SIZE_25: i16 = 1;
pub const RENDER_SIZE_50: i16 = 2;
pub const RENDER_SIZE_75: i16 = 3;
pub const RENDER_SIZE_100: i16 = 4;
// eMovieClipProxy_RenderFlag.
pub const RENDER_UNDISTORT: i16 = 1;
pub const RENDER_USE_FALLBACK: i16 = 2;
// IMB proxy sizes.
pub const IMB_PROXY_NONE: i32 = 0;
pub const IMB_PROXY_25: i32 = 1;
pub const IMB_PROXY_50: i32 = 2;
pub const IMB_PROXY_75: i32 = 3;
pub const IMB_PROXY_100: i32 = 4;

pub const IMG_SIZE_FALLBACK: i32 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovieClipUser {
    pub framenr: i32,
    pub render_size: i16,
    pub render_flag: i16,
}
impl Default for MovieClipUser {
    fn default() -> Self {
        Self {
            framenr: 1,
            render_size: RENDER_SIZE_FULL,
            render_flag: 0,
        }
    }
}
impl MovieClipUser {
    pub fn set_frame(&mut self, framenr: i32) {
        self.framenr = framenr;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MovieClipProxy {
    pub dir: String,
    pub quality: i16,
    pub build_size_flag: i16,
}
impl Default for MovieClipProxy {
    fn default() -> Self {
        Self {
            dir: String::new(),
            quality: 50,
            build_size_flag: PROXY_SIZE_25,
        }
    }
}

/// RGBA byte frame (the ImBuf subset this file manipulates).
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}
impl Frame {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            rgba: vec![0; width * height * 4],
        }
    }
    /// Box-downscale to `percent` of the original size (proxy building).
    pub fn scaled_to_percent(&self, percent: i32) -> Frame {
        if percent >= 100 || self.width == 0 || self.height == 0 {
            return self.clone();
        }
        let w = ((self.width as i32 * percent) / 100).max(1) as usize;
        let h = ((self.height as i32 * percent) / 100).max(1) as usize;
        let mut out = Frame::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let sx = x * self.width / w;
                let sy = y * self.height / h;
                let src = (sy * self.width + sx) * 4;
                let dst = (y * w + x) * 4;
                out.rgba[dst..dst + 4].copy_from_slice(&self.rgba[src..src + 4]);
            }
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct MovieClip {
    pub name: String,
    pub filepath: String,
    pub source: i32,
    pub lastsize: [i32; 2],
    pub aspx: f32,
    pub aspy: f32,
    pub flag: i32,
    pub proxy: MovieClipProxy,
    pub start_frame: i32,
    pub frame_offset: i32,
    pub len: i32,
    pub pixel_aspect: f32,
    pub sensor_width: f32,
    pub focal: f32,
    pub cache: Option<MovieClipCache>,
    pub last_update: u64,
}

impl Default for MovieClip {
    fn default() -> Self {
        Self {
            name: String::new(),
            filepath: String::new(),
            source: 0,
            lastsize: [0, 0],
            aspx: 1.0,
            aspy: 1.0,
            flag: 0,
            proxy: MovieClipProxy::default(),
            start_frame: 1,
            frame_offset: 0,
            len: 0,
            pixel_aspect: 1.0,
            sensor_width: 36.0,
            focal: 24.0,
            cache: None,
            last_update: 0,
        }
    }
}

impl MovieClip {
    pub fn runtime_reset(&mut self) {
        self.last_update = 0;
    }
    pub fn proxy_enabled(&self) -> bool {
        self.flag & USE_PROXY != 0
    }
    pub fn remap_scene_to_clip_frame(&self, framenr: f32) -> f32 {
        framenr - self.start_frame as f32 + 1.0
    }
    pub fn remap_clip_to_scene_frame(&self, framenr: f32) -> f32 {
        framenr + self.start_frame as f32 - 1.0
    }
    pub fn aspect(&self) -> (f32, f32) {
        (self.aspx, self.aspy / self.aspx / self.pixel_aspect)
    }
    /// Duration, computing it via `calc` when not yet known.
    pub fn duration(&mut self, calc: &mut dyn FnMut(&MovieClip) -> i32) -> i32 {
        if self.len == 0 {
            self.len = calc(self);
        }
        self.len
    }
    /// FPS is only defined for movie sources with an open reader.
    pub fn fps(&self, reader_fps: Option<f32>) -> f32 {
        if self.source != SRC_MOVIE {
            return 0.0;
        }
        reader_fps.unwrap_or(0.0)
    }
    pub fn clear_cache(&mut self) {
        self.cache = None;
    }
    /// Drop only proxy entries, keeping full-res frames.
    pub fn clear_proxy_cache(&mut self) {
        if let Some(cache) = &mut self.cache {
            cache
                .frames
                .retain(|key, _| key.proxy == IMB_PROXY_NONE && key.render_flag == 0);
            cache.postprocessed = None;
            cache.stabilized = None;
        }
    }
    pub fn reload(&mut self) {
        self.clear_cache();
        self.lastsize = [0, 0];
        self.len = 0;
    }
}

/// Split a sequence path into head / number / tail. The number is the
/// last run of digits before the extension (or at the end).
pub fn path_sequence_decode(filepath: &str) -> (String, String, usize) {
    let (stem, ext) = match filepath.rfind('.') {
        Some(dot) if !filepath[dot..].contains('/') => {
            (&filepath[..dot], &filepath[dot..])
        }
        _ => (filepath, ""),
    };
    let digits_start = stem
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_digit())
        .last()
        .map(|(i, _)| i)
        .unwrap_or(stem.len());
    let numlen = stem.len() - digits_start;
    (
        stem[..digits_start].to_string(),
        ext.to_string(),
        numlen,
    )
}

pub fn sequence_guess_offset(full_name: &str, head_len: usize, numlen: usize) -> i32 {
    if numlen == 0 {
        return 0;
    }
    full_name
        .get(head_len..head_len + numlen)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0)
}

pub fn rendersize_to_proxy(user: &MovieClipUser, flag: i32) -> i32 {
    if flag & USE_PROXY == 0 {
        return IMB_PROXY_NONE;
    }
    match user.render_size {
        RENDER_SIZE_25 => IMB_PROXY_25,
        RENDER_SIZE_50 => IMB_PROXY_50,
        RENDER_SIZE_75 => IMB_PROXY_75,
        RENDER_SIZE_100 => IMB_PROXY_100,
        _ => IMB_PROXY_NONE,
    }
}
pub fn rendersize_to_number(render_size: i16) -> i32 {
    match render_size {
        RENDER_SIZE_25 => 25,
        RENDER_SIZE_50 => 50,
        RENDER_SIZE_75 => 75,
        _ => 100,
    }
}

/// Filepath of sequence frame `framenr`: the stored path points at the
/// first image, so its number is the offset base.
pub fn sequence_filepath(clip: &MovieClip, framenr: i32) -> String {
    let (head, tail, numlen) = path_sequence_decode(&clip.filepath);
    if numlen == 0 {
        return clip.filepath.clone();
    }
    let offset = sequence_guess_offset(&clip.filepath, head.len(), numlen);
    let number = offset + framenr - clip.start_frame + clip.frame_offset;
    format!("{head}{number:0numlen$}{tail}")
}

/// Proxy filepath: `<dir>/BL_proxy/<file>/proxy_<size>[_undistorted]/NNNNNNNN.jpg`
/// (or the custom proxy dir instead of `<dir>/BL_proxy`).
pub fn proxy_filepath(
    clip: &MovieClip,
    proxy_render_size: i16,
    undistorted: bool,
    framenr: i32,
) -> String {
    let size = rendersize_to_number(proxy_render_size);
    let proxynr = framenr - clip.start_frame + 1 + clip.frame_offset;
    let (clipdir, clipfile) = match clip.filepath.rfind('/') {
        Some(i) => (&clip.filepath[..i], &clip.filepath[i + 1..]),
        None => ("", clip.filepath.as_str()),
    };
    let dir = if clip.flag & USE_PROXY_CUSTOM_DIR != 0 {
        clip.proxy.dir.clone()
    } else if clipdir.is_empty() {
        "BL_proxy".to_string()
    } else {
        format!("{clipdir}/BL_proxy")
    };
    let kind = if undistorted {
        format!("proxy_{size}_undistorted")
    } else {
        format!("proxy_{size}")
    };
    format!("{dir}/{clipfile}/{kind}/{proxynr:08}.jpg")
}

pub fn filepath_for_frame(clip: &MovieClip, user: &MovieClipUser) -> String {
    if clip.source == SRC_SEQUENCE {
        let use_proxy =
            clip.flag & USE_PROXY != 0 && user.render_size != RENDER_SIZE_FULL;
        if use_proxy {
            let undistort = user.render_flag & RENDER_UNDISTORT != 0;
            return proxy_filepath(clip, user.render_size, undistort, user.framenr);
        }
        return sequence_filepath(clip, user.framenr);
    }
    clip.filepath.clone()
}

/// Sequence length by probing successive frame files (movie length comes
/// from the reader). A path without a number is a single-frame sequence.
pub fn calc_sequence_length(clip: &MovieClip, exists: &dyn Fn(&str) -> bool) -> i32 {
    let (_, _, numlen) = path_sequence_decode(&clip.filepath);
    if numlen == 0 {
        return 1;
    }
    let mut len = 0;
    loop {
        let path = sequence_filepath(clip, len + clip.start_frame);
        if exists(&path) {
            len += 1;
        } else {
            break;
        }
    }
    len
}

/// Detect source from whether the path loads as an image.
pub fn detect_clip_source(loads_as_image: bool) -> i32 {
    if loads_as_image {
        SRC_SEQUENCE
    } else {
        SRC_MOVIE
    }
}

/// Focal length seeded from frame width on load.
pub fn initial_focal(width: i32, sensor_width: f32) -> f32 {
    24.0 * width as f32 / sensor_width
}

// ---------------------------------------------------------------- cache

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImBufCacheKey {
    pub framenr: i32,
    pub proxy: i32,
    pub render_flag: i16,
}
impl ImBufCacheKey {
    /// Upstream hash is just the frame number.
    pub fn hash(&self) -> u32 {
        self.framenr as u32
    }
    /// Priority relative to the most recently requested frame: nearer is
    /// higher (less negative).
    pub fn priority(&self, last_requested_framenr: i32) -> i32 {
        -(last_requested_framenr - self.framenr).abs()
    }
    pub fn is_proxy_entry(&self) -> bool {
        !(self.proxy == IMB_PROXY_NONE && self.render_flag == 0)
    }
}

#[derive(Clone, Debug)]
pub struct PostprocessedCache {
    pub frame: Frame,
    pub framenr: i32,
    pub postproc_flag: i32,
    pub focal_length: f32,
    pub principal_point: [f32; 2],
    pub polynomial_k: [f32; 3],
    pub division_k: [f32; 2],
    pub proxy: i32,
    pub render_flag: i16,
    pub undistortion_used: bool,
}

#[derive(Clone, Debug)]
pub struct StabilizedCache {
    pub frame: Frame,
    pub framenr: i32,
    pub postprocess_flag: i32,
    pub loc: [f32; 2],
    pub scale: f32,
    pub angle: f32,
    pub aspect: f32,
    pub proxy: i32,
    pub filter: i32,
    pub render_flag: i16,
}

#[derive(Clone, Debug, Default)]
pub struct MovieClipCache {
    pub frames: HashMap<ImBufCacheKey, Frame>,
    pub postprocessed: Option<PostprocessedCache>,
    pub stabilized: Option<StabilizedCache>,
    pub sequence_offset: i32,
    pub is_still_sequence: bool,
    pub last_requested_framenr: i32,
}

impl MovieClipCache {
    pub fn new_for_clip(clip: &MovieClip) -> Self {
        let is_still_sequence = clip.source == SRC_SEQUENCE
            && path_sequence_decode(&clip.filepath).2 == 0;
        Self {
            sequence_offset: -1,
            is_still_sequence,
            ..Default::default()
        }
    }
}

/// Map a user frame to the cache frame, folding in the sequence number
/// offset; frames before the sequence start clamp back to themselves.
pub fn user_frame_to_cache_frame(
    clip: &MovieClip,
    cache: &mut MovieClipCache,
    framenr: i32,
) -> i32 {
    let mut index = framenr - clip.start_frame + clip.frame_offset;
    if clip.source == SRC_SEQUENCE {
        if cache.sequence_offset == -1 {
            let (head, _, numlen) = path_sequence_decode(&clip.filepath);
            cache.sequence_offset =
                sequence_guess_offset(&clip.filepath, head.len(), numlen);
        }
        index += cache.sequence_offset;
    }
    if index < 0 {
        framenr - index
    } else {
        framenr
    }
}

fn cache_key(
    clip: &MovieClip,
    cache: &mut MovieClipCache,
    user: &MovieClipUser,
    flag: i32,
    for_put: bool,
) -> ImBufCacheKey {
    let framenr = if cache.is_still_sequence && (for_put || true) {
        // Still sequences always cache under frame 1 on put/get; the
        // has-frame probe upstream does not special-case it.
        if for_put {
            1
        } else {
            user_frame_to_cache_frame(clip, cache, user.framenr)
        }
    } else {
        user_frame_to_cache_frame(clip, cache, user.framenr)
    };
    let (proxy, render_flag) = if flag & USE_PROXY != 0 {
        (rendersize_to_proxy(user, flag), user.render_flag)
    } else {
        (IMB_PROXY_NONE, 0)
    };
    ImBufCacheKey {
        framenr,
        proxy,
        render_flag,
    }
}

pub fn get_imbuf_cache<'a>(
    clip: &MovieClip,
    cache: &'a mut MovieClipCache,
    user: &MovieClipUser,
    flag: i32,
) -> Option<&'a Frame> {
    cache.last_requested_framenr = user.framenr;
    let mut key = cache_key(clip, cache, user, flag, false);
    if cache.is_still_sequence {
        key.framenr = 1;
    }
    cache.frames.get(&key)
}
pub fn has_imbuf_cache(
    clip: &MovieClip,
    cache: &mut MovieClipCache,
    user: &MovieClipUser,
    flag: i32,
) -> bool {
    let key = cache_key(clip, cache, user, flag, false);
    cache.frames.contains_key(&key)
}
/// Insert a frame; non-destructive inserts fail when the key exists.
pub fn put_imbuf_cache(
    clip: &MovieClip,
    cache: &mut MovieClipCache,
    user: &MovieClipUser,
    frame: Frame,
    flag: i32,
    destructive: bool,
) -> bool {
    let key = cache_key(clip, cache, user, flag, true);
    if !destructive && cache.frames.contains_key(&key) {
        return false;
    }
    cache.frames.insert(key, frame);
    true
}

/// Cached frame segments for the timeline: contiguous runs of cached
/// frame numbers at the user's proxy/render settings.
pub fn cache_segments(
    clip: &MovieClip,
    cache: &MovieClipCache,
    user: &MovieClipUser,
) -> Vec<(i32, i32)> {
    let proxy = rendersize_to_proxy(user, clip.flag);
    let mut frames: Vec<i32> = cache
        .frames
        .keys()
        .filter(|k| k.proxy == proxy && k.render_flag == user.render_flag)
        .map(|k| k.framenr)
        .collect();
    frames.sort_unstable();
    let mut segments: Vec<(i32, i32)> = Vec::new();
    for f in frames {
        match segments.last_mut() {
            Some((_, end)) if f == *end + 1 => *end = f,
            _ => segments.push((f, f)),
        }
    }
    segments
}

// ------------------------------------------------------- proxy building

/// Which (render size, undistorted) proxies to build for the clip's
/// build flags.
pub fn proxy_build_sizes(build_size_flag: i16) -> Vec<(i16, bool)> {
    let mut out = Vec::new();
    for (flag, size, undistorted) in [
        (PROXY_SIZE_25, RENDER_SIZE_25, false),
        (PROXY_SIZE_50, RENDER_SIZE_50, false),
        (PROXY_SIZE_75, RENDER_SIZE_75, false),
        (PROXY_SIZE_100, RENDER_SIZE_100, false),
        (PROXY_UNDISTORTED_SIZE_25, RENDER_SIZE_25, true),
        (PROXY_UNDISTORTED_SIZE_50, RENDER_SIZE_50, true),
        (PROXY_UNDISTORTED_SIZE_75, RENDER_SIZE_75, true),
        (PROXY_UNDISTORTED_SIZE_100, RENDER_SIZE_100, true),
    ] {
        if build_size_flag & flag != 0 {
            out.push((size, undistorted));
        }
    }
    out
}

/// Build one proxy frame: downscale (undistortion, when requested, is
/// applied by the caller before scaling).
pub fn build_proxy_frame(frame: &Frame, render_size: i16) -> Frame {
    frame.scaled_to_percent(rendersize_to_number(render_size))
}

// ---------------------------------------------------------------- scopes

/// Histogram + waveform data computed from a frame (clip scopes).
#[derive(Clone, Debug, PartialEq)]
pub struct Scopes {
    pub histogram: [[u32; 256]; 3],
    /// Per-column min/max luminance, normalized 0..1.
    pub waveform_min: Vec<f32>,
    pub waveform_max: Vec<f32>,
    pub ok: bool,
    pub scene_framenr: i32,
}
pub fn update_scopes(frame: &Frame, scene_framenr: i32) -> Scopes {
    let mut histogram = [[0u32; 256]; 3];
    let mut waveform_min = vec![1.0f32; frame.width];
    let mut waveform_max = vec![0.0f32; frame.width];
    for y in 0..frame.height {
        for x in 0..frame.width {
            let i = (y * frame.width + x) * 4;
            for c in 0..3 {
                histogram[c][frame.rgba[i + c] as usize] += 1;
            }
            let lum = (0.2126 * frame.rgba[i] as f32
                + 0.7152 * frame.rgba[i + 1] as f32
                + 0.0722 * frame.rgba[i + 2] as f32)
                / 255.0;
            waveform_min[x] = waveform_min[x].min(lum);
            waveform_max[x] = waveform_max[x].max(lum);
        }
    }
    Scopes {
        histogram,
        waveform_min,
        waveform_max,
        ok: true,
        scene_framenr,
    }
}

// ---------------------------------------------------------- stabilization

/// 2D stabilization transform applied to a frame: translate by `loc`
/// (normalized), scale and rotate about the center, nearest neighbour.
pub fn stabilize_frame(
    frame: &Frame,
    loc: [f32; 2],
    scale: f32,
    angle: f32,
    aspect: f32,
) -> Frame {
    let mut out = Frame::new(frame.width, frame.height);
    let (sin, cos) = angle.sin_cos();
    let cx = frame.width as f32 / 2.0;
    let cy = frame.height as f32 / 2.0;
    for y in 0..frame.height {
        for x in 0..frame.width {
            // Inverse-map output pixel to source.
            let dx = (x as f32 - cx) / scale.max(1e-6);
            let dy = (y as f32 - cy) / scale.max(1e-6) * aspect;
            let rx = dx * cos + dy * sin;
            let ry = -dx * sin + dy * cos;
            let sx = (cx + rx - loc[0] * frame.width as f32).round() as i32;
            let sy = (cy + ry / aspect.max(1e-6) - loc[1] * frame.height as f32).round() as i32;
            if sx >= 0 && sy >= 0 && (sx as usize) < frame.width && (sy as usize) < frame.height {
                let src = (sy as usize * frame.width + sx as usize) * 4;
                let dst = (y * frame.width + x) * 4;
                out.rgba[dst..dst + 4].copy_from_slice(&frame.rgba[src..src + 4]);
            }
        }
    }
    out
}

/// Whether a stabilized cache entry still matches the request.
pub fn stabilized_cache_valid(
    cache: &StabilizedCache,
    framenr: i32,
    proxy: i32,
    render_flag: i16,
    postprocess_flag: i32,
    aspect: f32,
    filter: i32,
    loc: [f32; 2],
    scale: f32,
    angle: f32,
) -> bool {
    cache.framenr == framenr
        && cache.proxy == proxy
        && cache.render_flag == render_flag
        && cache.postprocess_flag == postprocess_flag
        && cache.aspect == aspect
        && cache.filter == filter
        && cache.loc == loc
        && cache.scale == scale
        && cache.angle == angle
}

/// GPU texture slot lookup by exact user match, capped list with oldest
/// evicted (texture objects themselves are caller-owned ids here).
pub fn gpu_texture_slot(
    slots: &mut Vec<(MovieClipUser, Option<i32>)>,
    user: &MovieClipUser,
    max_textures: usize,
) -> usize {
    if let Some(i) = slots.iter().position(|(u, _)| u == user) {
        return i;
    }
    slots.push((*user, None));
    while slots.len() > max_textures.max(1) {
        slots.remove(0);
    }
    slots.len() - 1
}

#[cfg(test)]
mod tests {
    use super::*;
    fn clip() -> MovieClip {
        MovieClip {
            filepath: "/shots/frame_0001.png".to_string(),
            source: SRC_SEQUENCE,
            start_frame: 1,
            ..Default::default()
        }
    }
    #[test]
    fn sequence_paths() {
        let c = clip();
        assert_eq!(sequence_filepath(&c, 5), "/shots/frame_0005.png");
        let (head, tail, numlen) = path_sequence_decode(&c.filepath);
        assert_eq!((head.as_str(), tail.as_str(), numlen), ("/shots/frame_", ".png", 4));
        assert_eq!(calc_sequence_length(&c, &|p| !p.ends_with("0004.png")), 3);
    }
    #[test]
    fn proxy_paths_and_sizes() {
        let mut c = clip();
        c.flag = USE_PROXY;
        assert_eq!(
            proxy_filepath(&c, RENDER_SIZE_50, false, 3),
            "/shots/BL_proxy/frame_0001.png/proxy_50/00000003.jpg"
        );
        assert_eq!(
            proxy_build_sizes(PROXY_SIZE_25 | PROXY_UNDISTORTED_SIZE_50),
            vec![(RENDER_SIZE_25, false), (RENDER_SIZE_50, true)]
        );
        let user = MovieClipUser {
            render_size: RENDER_SIZE_25,
            ..Default::default()
        };
        assert_eq!(rendersize_to_proxy(&user, USE_PROXY), IMB_PROXY_25);
        assert_eq!(rendersize_to_proxy(&user, 0), IMB_PROXY_NONE);
    }
    #[test]
    fn cache_round_trip_and_segments() {
        let c = clip();
        let mut cache = MovieClipCache::new_for_clip(&c);
        let user = MovieClipUser {
            framenr: 7,
            ..Default::default()
        };
        assert!(put_imbuf_cache(&c, &mut cache, &user, Frame::new(2, 2), 0, false));
        assert!(!put_imbuf_cache(&c, &mut cache, &user, Frame::new(2, 2), 0, false));
        assert!(has_imbuf_cache(&c, &mut cache, &user, 0));
        assert!(get_imbuf_cache(&c, &mut cache, &user, 0).is_some());
        assert_eq!(cache_segments(&c, &cache, &user), vec![(7, 7)]);
    }
    #[test]
    fn frame_mapping_and_scopes() {
        let c = clip();
        assert_eq!(c.remap_scene_to_clip_frame(1.0), 1.0);
        assert_eq!(c.remap_clip_to_scene_frame(1.0), 1.0);
        let mut frame = Frame::new(2, 1);
        frame.rgba = vec![255, 0, 0, 255, 0, 0, 255, 255];
        let scopes = update_scopes(&frame, 3);
        assert_eq!(scopes.histogram[0][255], 1);
        assert!(scopes.waveform_max[0] > scopes.waveform_max[1]);
        assert_eq!(frame.scaled_to_percent(50).width, 1);
    }
}
