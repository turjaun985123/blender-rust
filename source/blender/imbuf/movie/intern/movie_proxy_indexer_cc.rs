//! Movie proxy building: BL_proxy directory layout, H.264 proxy
//! encoder setup (GOP 10, quality-mapped CRF), decode-performance
//! assessment to skip unneeded proxies, and the builder lifecycle.
//! Decoding/encoding sit behind a provider trait.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/intern/movie_proxy_indexer.cc";
pub const ORIGINAL_LINES: u32 = 963;
pub const STATUS: &str =
    "written-partial: FFmpeg decode/encode behind provider trait";

use std::collections::HashSet;

pub const IMB_PROXY_NONE: i32 = 0;
pub const IMB_PROXY_25: i32 = 1;
pub const IMB_PROXY_50: i32 = 2;
pub const IMB_PROXY_75: i32 = 4;
pub const IMB_PROXY_100: i32 = 8;
pub const IMB_PROXY_MAX_SLOT: usize = 4;
pub const PROXY_SIZES: [i32; 4] =
    [IMB_PROXY_25, IMB_PROXY_50, IMB_PROXY_75, IMB_PROXY_100];
pub const PROXY_FAC: [f32; 4] = [0.25, 0.50, 0.75, 1.00];
pub const PROXY_GOP_SIZE: i32 = 10;

#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub filepath: String,
    pub proxy_dir: String,
    pub suffix: String,
    pub streamindex: i32,
    pub proxies_tried: i32,
    pub width: i32,
    pub height: i32,
    pub proxy_anim: [Option<Box<MovieReader>>; IMB_PROXY_MAX_SLOT],
}

pub fn proxy_size_to_array_index(pr_size: i32) -> i32 {
    match pr_size {
        IMB_PROXY_25 => 0,
        IMB_PROXY_50 => 1,
        IMB_PROXY_75 => 2,
        IMB_PROXY_100 => 3,
        _ => -1,
    }
}

fn split_dir_file(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(pos) => (path[..pos + 1].to_string(), path[pos + 1..].to_string()),
        None => (String::new(), path.to_string()),
    }
}

pub fn get_proxy_dir(anim: &MovieReader) -> String {
    if anim.proxy_dir.is_empty() {
        let (dirname, filename) = split_dir_file(&anim.filepath);
        format!("{dirname}BL_proxy/{filename}")
    } else {
        anim.proxy_dir.clone()
    }
}

pub fn get_proxy_filepath(anim: &MovieReader, preview_size: i32,
                          temp: bool) -> Option<String> {
    let i = proxy_size_to_array_index(preview_size);
    assert!(i >= 0);
    let stream_suffix = if anim.streamindex > 0 {
        format!("_st{}", anim.streamindex)
    } else {
        String::new()
    };
    let name = if temp {
        format!("proxy_{}{}_part.avi", (PROXY_FAC[i as usize] * 100.0) as i32,
                stream_suffix)
    } else {
        format!("proxy_{}{}{}.avi", (PROXY_FAC[i as usize] * 100.0) as i32,
                stream_suffix, anim.suffix)
    };
    let proxy_dir = get_proxy_dir(anim);
    if anim.filepath.starts_with(&proxy_dir) {
        return None;
    }
    Some(format!("{proxy_dir}/{name}"))
}

/// Quality 0..100 maps to CRF 32 (lowest) .. 17 (highest).
pub fn proxy_crf_for_quality(quality: i32) -> i32 {
    let crf_range_min = 32.0f32;
    let crf_range_max = 17.0f32;
    ((quality as f32 / 100.0) * (crf_range_max - crf_range_min)
        + crf_range_min).round() as i32
}

#[derive(Clone, Debug, Default)]
pub struct ProxyOutputCtx {
    pub filepath: String,
    pub temp_filepath: String,
    pub proxy_size: i32,
    pub width: i32,
    pub height: i32,
    pub orig_height: i32,
    pub gop_size: i32,
    pub max_b_frames: i32,
    pub crf: i32,
    pub preset: String,
    pub tune: String,
    pub container: String,
    pub needs_scaling: bool,
    pub cfra: i64,
    pub frames_written: i64,
    pub finished: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MovieProxyBuilder {
    pub filepath: String,
    pub num_proxy_sizes: usize,
    pub proxy_ctx: [Option<ProxyOutputCtx>; IMB_PROXY_MAX_SLOT],
    pub proxy_sizes_in_use: i32,
    pub quality: i32,
    pub build_only_on_bad_performance: bool,
    pub building_cancelled: bool,
    pub input_width: i32,
    pub input_height: i32,
}

pub trait ProxyProvider {
    fn ensure_parent_dir(&self, filepath: &str) -> bool;
    fn encoder_available(&self) -> bool;
    fn open_output(&self, ctx: &ProxyOutputCtx) -> bool;
    /// Decode the whole input, feeding each frame to `on_frame`;
    /// reports progress 0..1 by byte position. Returns false on error.
    fn decode_all(&self, filepath: &str, stop: &dyn Fn() -> bool,
                  on_progress: &mut dyn FnMut(f32),
                  on_frame: &mut dyn FnMut(i64)) -> bool;
    /// Frames decodable within the time period (seconds).
    fn decode_rate(&self, filepath: &str, time_period: f64) -> i32;
    /// Key-frame flags of up to 10000 video packets.
    fn packet_key_flags(&self, filepath: &str) -> Vec<bool>;
    fn rename_overwrite(&self, from: &str, to: &str) -> bool;
    fn delete_file(&self, path: &str);
    fn exists(&self, path: &str) -> bool;
    fn open_movie(&self, filepath: &str) -> Option<MovieReader>;
}

fn alloc_proxy_output<P: ProxyProvider>(
    provider: &P, anim: &MovieReader, proxy_size: i32, width: i32,
    height: i32, quality: i32) -> Option<ProxyOutputCtx> {
    let temp_filepath = get_proxy_filepath(anim, proxy_size, true)?;
    if !provider.ensure_parent_dir(&temp_filepath) { return None; }
    if !provider.encoder_available() { return None; }
    let filepath = get_proxy_filepath(anim, proxy_size, false)?;
    let ctx = ProxyOutputCtx {
        filepath,
        temp_filepath,
        proxy_size,
        width,
        height,
        orig_height: anim.height,
        gop_size: PROXY_GOP_SIZE,
        max_b_frames: 0,
        crf: proxy_crf_for_quality(quality),
        preset: "veryfast".to_string(),
        tune: "fastdecode".to_string(),
        // .avi name kept for compatibility; container is MP4 so that
        // rotation metadata can be stored.
        container: "mp4".to_string(),
        needs_scaling: anim.width != width || anim.height != height,
        cfra: 0,
        frames_written: 0,
        finished: false,
    };
    if !provider.open_output(&ctx) { return None; }
    Some(ctx)
}

fn add_to_proxy_output(ctx: &mut Option<ProxyOutputCtx>, frame_pts: Option<i64>) {
    if let Some(ctx) = ctx {
        ctx.cfra = frame_pts.unwrap_or(ctx.cfra + 1);
        ctx.frames_written += 1;
    }
}

fn free_proxy_output<P: ProxyProvider>(provider: &P,
                                       ctx: &mut Option<ProxyOutputCtx>,
                                       rollback: bool) {
    if let Some(mut ctx) = ctx.take() {
        if !rollback {
            // Flush encoder, then rename _part file into place.
            add_to_proxy_output(&mut Some(ctx.clone()), None);
            provider.rename_overwrite(&ctx.temp_filepath, &ctx.filepath);
        } else {
            provider.delete_file(&ctx.temp_filepath);
        }
        ctx.finished = true;
    }
}

fn proxy_builder_create<P: ProxyProvider>(
    provider: &P, anim: &MovieReader, proxy_sizes_in_use: i32,
    quality: i32, build_only_on_bad_performance: bool)
    -> Option<MovieProxyBuilder> {
    let mut builder = MovieProxyBuilder {
        filepath: anim.filepath.clone(),
        num_proxy_sizes: IMB_PROXY_MAX_SLOT,
        proxy_ctx: [None, None, None, None],
        proxy_sizes_in_use,
        quality,
        build_only_on_bad_performance,
        building_cancelled: false,
        input_width: anim.width,
        input_height: anim.height,
    };
    let mut sizes = proxy_sizes_in_use;
    for i in 0..IMB_PROXY_MAX_SLOT {
        if sizes & PROXY_SIZES[i] != 0 {
            let width = (anim.width as f32 * PROXY_FAC[i]) as i32;
            let height = (anim.height as f32 * PROXY_FAC[i]) as i32;
            builder.proxy_ctx[i] = alloc_proxy_output(
                provider, anim, PROXY_SIZES[i], width, height, quality);
            if builder.proxy_ctx[i].is_none() {
                sizes &= !PROXY_SIZES[i];
            }
        }
    }
    builder.proxy_sizes_in_use = sizes;
    if builder.proxy_ctx.iter().all(|c| c.is_none()) {
        return None;
    }
    Some(builder)
}

fn proxy_builder_finish<P: ProxyProvider>(provider: &P,
                                          builder: &mut MovieProxyBuilder,
                                          stop: bool) {
    let rollback = stop || builder.building_cancelled;
    for i in 0..builder.num_proxy_sizes {
        if builder.proxy_sizes_in_use & PROXY_SIZES[i] != 0 {
            free_proxy_output(provider, &mut builder.proxy_ctx[i], rollback);
        }
    }
}

fn proxy_builder_process<P: ProxyProvider>(
    provider: &P, builder: &mut MovieProxyBuilder, stop: &dyn Fn() -> bool,
    do_update: &mut bool, set_progress: &dyn Fn(f32)) -> i32 {
    let mut progress = 0.0f32;
    let filepath = builder.filepath.clone();
    // Collect frame timestamps first so the builder can be mutated
    // while feeding outputs.
    let mut frames: Vec<i64> = Vec::new();
    let ok = {
        let mut on_progress = |p: f32| {
            let rounded = (p * 100.0).floor() / 100.0;
            if progress != rounded {
                progress = rounded;
                set_progress(progress);
            }
        };
        let mut on_frame = |pts: i64| frames.push(pts);
        provider.decode_all(&filepath, stop, &mut on_progress, &mut on_frame)
    };
    if progress != 0.0 { *do_update = true; }
    for pts in frames {
        for i in 0..builder.num_proxy_sizes {
            add_to_proxy_output(&mut builder.proxy_ctx[i], Some(pts));
        }
    }
    if ok { 1 } else { 0 }
}

pub fn performance_get_max_gop_size(key_flags: &[bool]) -> i32 {
    let mut max_gop = 0;
    let mut cur_gop = 0;
    for (index, &is_key) in key_flags.iter().enumerate() {
        cur_gop += 1;
        if is_key {
            max_gop = max_gop.max(cur_gop);
            cur_gop = 0;
        }
        if index + 1 > 10000 { break; }
    }
    max_gop
}

fn need_to_build_proxy<P: ProxyProvider>(provider: &P,
                                         builder: &mut MovieProxyBuilder) -> bool {
    if !builder.build_only_on_bad_performance { return true; }
    // Warm-up pass so the file is not cold-read, then measure.
    provider.decode_rate(&builder.filepath, 0.1);
    let decode_rate = provider.decode_rate(&builder.filepath, 0.1);
    let max_gop_size =
        performance_get_max_gop_size(&provider.packet_key_flags(&builder.filepath));
    if max_gop_size <= PROXY_GOP_SIZE || max_gop_size < decode_rate {
        builder.building_cancelled = true;
        return false;
    }
    true
}

// ---- public API --------------------------------------------------------------

pub fn mov_proxy_builder_start<P: ProxyProvider>(
    provider: &P, anim: &MovieReader, proxy_sizes_in_use: i32, quality: i32,
    overwrite: bool, processed_paths: Option<&mut HashSet<String>>,
    build_only_on_bad_performance: bool) -> Option<MovieProxyBuilder> {
    let mut sizes_to_build = proxy_sizes_in_use;
    if let Some(processed) = processed_paths {
        for i in 0..IMB_PROXY_MAX_SLOT {
            let size = PROXY_SIZES[i];
            if size & sizes_to_build == 0 { continue; }
            if let Some(filepath) = get_proxy_filepath(anim, size, false) {
                if processed.contains(&filepath) {
                    sizes_to_build &= !size;
                } else {
                    processed.insert(filepath);
                }
            }
        }
    }
    if !overwrite {
        let built = mov_get_existing_proxies(provider, anim);
        sizes_to_build &= !built;
    }
    if sizes_to_build == 0 { return None; }
    proxy_builder_create(provider, anim, sizes_to_build, quality,
                         build_only_on_bad_performance)
}

pub fn mov_proxy_builder_process<P: ProxyProvider>(
    provider: &P, builder: &mut MovieProxyBuilder, stop: &dyn Fn() -> bool,
    do_update: &mut bool, set_progress: &dyn Fn(f32)) {
    if need_to_build_proxy(provider, builder) {
        proxy_builder_process(provider, builder, stop, do_update, set_progress);
    }
}

pub fn mov_proxy_builder_finish<P: ProxyProvider>(
    provider: &P, builder: &mut MovieProxyBuilder, stop: bool) {
    proxy_builder_finish(provider, builder, stop);
}

pub fn mov_close_proxies(anim: &mut MovieReader) {
    for slot in anim.proxy_anim.iter_mut() {
        *slot = None;
    }
}

pub fn mov_set_custom_proxy_dir(anim: &mut MovieReader, dir: &str) {
    if anim.proxy_dir == dir { return; }
    mov_close_proxies(anim);
    anim.proxy_dir = dir.to_string();
    anim.proxies_tried = 0;
}

pub fn movie_open_proxy<'a, P: ProxyProvider>(
    provider: &P, anim: &'a mut MovieReader, preview_size: i32)
    -> Option<&'a mut MovieReader> {
    let i = proxy_size_to_array_index(preview_size);
    if i < 0 { return None; }
    let i = i as usize;
    if anim.proxy_anim[i].is_none() {
        if anim.proxies_tried & preview_size != 0 {
            return None;
        }
        anim.proxies_tried |= preview_size;
        let filepath = get_proxy_filepath(anim, preview_size, false)?;
        let proxy = provider.open_movie(&filepath)?;
        anim.proxy_anim[i] = Some(Box::new(proxy));
    }
    anim.proxy_anim[i].as_deref_mut()
}

pub fn mov_get_existing_proxies<P: ProxyProvider>(provider: &P,
                                                  anim: &MovieReader) -> i32 {
    let mut existing = 0;
    for i in 0..IMB_PROXY_MAX_SLOT {
        if let Some(filepath) = get_proxy_filepath(anim, PROXY_SIZES[i], false) {
            if provider.exists(&filepath) {
                existing |= PROXY_SIZES[i];
            }
        }
    }
    existing
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proxy_paths() {
        let anim = MovieReader { filepath: "/movies/clip.mp4".to_string(),
                                 streamindex: 0, suffix: String::new(),
                                 ..Default::default() };
        assert_eq!(get_proxy_dir(&anim), "/movies/BL_proxy/clip.mp4");
        assert_eq!(get_proxy_filepath(&anim, IMB_PROXY_50, false).unwrap(),
                   "/movies/BL_proxy/clip.mp4/proxy_50.avi");
        assert_eq!(get_proxy_filepath(&anim, IMB_PROXY_25, true).unwrap(),
                   "/movies/BL_proxy/clip.mp4/proxy_25_part.avi");
    }
    #[test]
    fn crf_mapping_and_gop() {
        assert_eq!(proxy_crf_for_quality(0), 32);
        assert_eq!(proxy_crf_for_quality(100), 17);
        assert_eq!(performance_get_max_gop_size(
            &[true, false, false, true, false]), 3);
    }
}
