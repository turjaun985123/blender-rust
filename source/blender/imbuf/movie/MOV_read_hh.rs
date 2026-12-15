//! Public movie-reading interface: opening, frame decoding, stream
//! queries and proxy building. Declared here as a trait over local
//! stand-in records; the FFmpeg implementation lives in movie_read.

pub const ORIGINAL_PATH: &str = "source/blender/imbuf/movie/MOV_read.hh";
pub const ORIGINAL_LINES: u32 = 196;
pub const STATUS: &str = "written";

use std::collections::HashSet;

pub mod imbuf_flags {
    pub const ZERO: u32 = 0;
    pub const DEINTERLACE: u32 = 1 << 9;
    pub const POOL_PIXELS: u32 = 1 << 19;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ProxySize {
    None = 0,
    P25 = 1,
    P50 = 2,
    P75 = 4,
    P100 = 8,
}
pub const IMB_PROXY_NONE: i32 = 0;
pub const IMB_PROXY_25: i32 = 1;
pub const IMB_PROXY_50: i32 = 2;
pub const IMB_PROXY_75: i32 = 4;
pub const IMB_PROXY_100: i32 = 8;
pub const IMB_PROXY_MAX_SLOT: usize = 4;

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_data: Option<Vec<u8>>,
    pub float_data: Option<Vec<f32>>,
    pub metadata: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct ColorManagedColorspaceSettings {
    pub name: String,
}

#[derive(Clone, Debug, Default)]
pub struct IdProperty {
    pub name: String,
    pub string_value: Option<String>,
    pub children: Vec<IdProperty>,
}

/// Opaque reader handle (concrete state in movie_read).
#[derive(Clone, Debug, Default)]
pub struct MovieReader {
    pub filepath: String,
    pub streamindex: i32,
    pub initialized: bool,
    pub valid: bool,
    pub duration_frames: i32,
    pub fps_num: i16,
    pub fps_denom: f32,
    pub start_offset_seconds: f64,
    pub width: i32,
    pub height: i32,
    pub video_stream_count: i32,
    pub multiview_suffix: String,
    pub custom_proxy_dir: String,
    pub existing_proxies: i32,
}

#[derive(Clone, Debug, Default)]
pub struct MovieProxyBuilder {
    pub proxy_sizes_in_use: i32,
    pub quality: i32,
    pub overwrite: bool,
    pub build_only_on_bad_performance: bool,
    pub finished: bool,
}

pub trait MovieRead {
    /// Open for playback. A valid handle is returned even if the file
    /// does not exist; initialisation is delayed until first decode.
    /// Only Deinterlace and PoolPixels flags are honoured.
    fn open_file(&self, filepath: &str, ib_flags: u32, streamindex: i32,
                 keep_original_colorspace: bool,
                 colorspace_settings: Option<&mut ColorManagedColorspaceSettings>)
                 -> MovieReader;
    fn close(&self, anim: MovieReader);

    /// Fetch a frame; proxy of `preview_size` is used when it exists.
    /// <=8-bit movies come back as byte images, deeper as float.
    fn decode_frame(&self, anim: &mut MovieReader, frame_index: i32,
                    preview_size: ProxySize) -> Option<ImBuf>;
    /// Frame halfway into the duration, with Thumb::Video::* metadata.
    fn decode_preview_frame(&self, anim: &mut MovieReader) -> Option<ImBuf>;

    fn video_stream_count(&self, anim: &mut MovieReader) -> i32;
    fn duration_frames(&self, anim: &MovieReader) -> i32;
    fn start_offset_seconds(&self, anim: &MovieReader) -> f64;
    fn fps(&self, anim: &MovieReader) -> f32 {
        if anim.fps_denom != 0.0 {
            anim.fps_num as f32 / anim.fps_denom
        } else { 0.0 }
    }
    fn fps_num_denom(&self, anim: &MovieReader) -> Option<(i16, f32)> {
        if anim.fps_num == 0 || anim.fps_denom == 0.0 {
            None
        } else {
            Some((anim.fps_num, anim.fps_denom))
        }
    }
    fn image_width(&self, anim: &MovieReader) -> i32 { anim.width }
    fn image_height(&self, anim: &MovieReader) -> i32 { anim.height }
    fn is_initialized_and_valid(&self, anim: &MovieReader) -> bool {
        anim.initialized && anim.valid
    }
    fn filename(&self, anim: &MovieReader) -> String {
        anim.filepath.rsplit('/').next().unwrap_or(&anim.filepath).to_string()
    }
    /// Metadata is only loaded for already-initialized movies.
    fn load_metadata(&self, anim: &mut MovieReader) -> Option<IdProperty>;
    fn set_multiview_suffix(&self, anim: &mut MovieReader, suffix: &str) {
        anim.multiview_suffix = suffix.to_string();
    }

    // Proxy functionality.
    fn close_proxies(&self, anim: &mut MovieReader);
    fn set_custom_proxy_dir(&self, anim: &mut MovieReader, dir: &str) {
        anim.custom_proxy_dir = dir.to_string();
    }
    /// Bitmask of ProxySize flags whose files exist (not checked for
    /// freshness or validity).
    fn existing_proxies(&self, anim: &MovieReader) -> i32 { anim.existing_proxies }
    fn proxy_builder_start(&self, anim: &mut MovieReader, proxy_sizes_in_use: i32,
                           quality: i32, overwrite: bool,
                           processed_paths: Option<&mut HashSet<String>>,
                           build_only_on_bad_performance: bool)
                           -> Option<MovieProxyBuilder>;
    fn proxy_builder_process(&self, builder: &mut MovieProxyBuilder,
                             stop: &dyn Fn() -> bool,
                             do_update: &mut bool,
                             set_progress: &dyn Fn(f32));
    fn proxy_builder_finish(&self, builder: MovieProxyBuilder, stop: bool);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proxy_flags() {
        assert_eq!(ProxySize::P25 as i32 | ProxySize::P50 as i32, 3);
        assert_eq!(IMB_PROXY_MAX_SLOT, 4);
    }
}
