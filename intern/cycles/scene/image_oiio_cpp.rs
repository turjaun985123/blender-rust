//! Rust mirror of upstream `intern/cycles/scene/image_oiio.cpp`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/image_oiio.cpp";
pub const ORIGINAL_LINES: u32 = 479;
pub const STATUS: &str = "written-partial: OpenImageIO decode/tx generation replaced by caller-supplied pixel source; tile padding logic implemented";

//! OIIO loader implementation: metadata flow and tiled pixel padding.
pub const OIIO_CACHE_LIMIT: usize = 128;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageMetaData {
    pub width: i32, pub height: i32, pub channels: i32, pub tile_size: i32 }
#[derive(Clone, Debug, PartialEq)]
pub struct LoaderParams {
    pub use_texture_cache: bool, pub auto_texture_cache: bool,
    pub texture_cache_path: String, pub colorspace: String,
    pub alpha_type: i32, pub load_failure_num: i32,
    pub tx_failure_num: i32, pub metadata_incomplete: bool }
impl Default for LoaderParams {
    fn default() -> Self {
        Self { use_texture_cache: true, auto_texture_cache: true,
            texture_cache_path: String::new(), colorspace: String::new(),
            alpha_type: 4, load_failure_num: 0, tx_failure_num: 0,
            metadata_incomplete: false } } }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OiioImageLoader {
    pub original_filepath: String, pub texture_cache_filepath: String,
    pub texture_cache_file_handle_failed: bool }
impl OiioImageLoader {
    pub fn new(filepath: impl Into<String>) -> Self {
        Self { original_filepath: filepath.into(), ..Default::default() } }
    pub fn get_filepath(&self) -> &str {
        if self.texture_cache_filepath.is_empty() {
            &self.original_filepath } else { &self.texture_cache_filepath } }
    pub fn name(&self) -> String { path_filename(self.get_filepath()) }
    pub fn equals(&self, other: &OiioImageLoader) -> bool {
        self.original_filepath == other.original_filepath }
    /// Metadata flow; closures stand in for resolve_tx / make_tx /
    /// oiio_load_metadata.
    pub fn load_metadata<R, M, L>(&mut self, metadata: &mut ImageMetaData,
        params: &mut LoaderParams, cancelled: bool,
        mut resolve_tx: R, mut make_tx: M, mut load: L) -> bool
    where R: FnMut(&str, &mut String, &mut ImageMetaData) -> bool,
          M: FnMut(&str, &mut String) -> bool,
          L: FnMut(&str, &mut ImageMetaData) -> bool {
        if self.original_filepath.is_empty() { return false; }
        self.texture_cache_filepath.clear();
        if params.use_texture_cache {
            let filepath = self.get_filepath().to_string();
            if resolve_tx(&filepath, &mut self.texture_cache_filepath,
                          metadata) {
                return true;
            }
            if params.auto_texture_cache {
                if !make_tx(&filepath, &mut self.texture_cache_filepath) {
                    self.texture_cache_filepath.clear();
                    if cancelled { params.metadata_incomplete = true; }
                    else { params.tx_failure_num += 1; }
                }
            } else {
                self.texture_cache_filepath.clear();
            }
        }
        if !load(self.get_filepath(), metadata) {
            params.load_failure_num += 1;
            return false;
        }
        true
    }
    pub fn load_pixels<L: FnMut(&str, &mut [u8]) -> bool>(
        &self, _metadata: &ImageMetaData, pixels: &mut [u8],
        mut load: L) -> bool {
        load(self.get_filepath(), pixels) }
}
pub fn path_filename(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string() }
pub fn image_dimension_at_mip_level(dim: i32, miplevel: i32) -> i32 {
    (dim >> miplevel).max(1) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TileRequest {
    pub miplevel: i32, pub x: i64, pub y: i64, pub w: i64, pub h: i64,
    pub x_stride: i64, pub y_stride: i64, pub padding: i64,
    pub extension: i32 }
pub const EXTENSION_REPEAT: i32 = 0;
pub const EXTENSION_EXTEND: i32 = 1;
pub const EXTENSION_CLIP: i32 = 2;
pub const EXTENSION_MIRROR: i32 = 3;
fn wrap_index(mut i: i64, size: i64, extension: i32) -> Option<i64> {
    if size <= 0 { return None; }
    match extension {
        EXTENSION_REPEAT => Some(i.rem_euclid(size)),
        EXTENSION_EXTEND => Some(i.clamp(0, size - 1)),
        EXTENSION_MIRROR => {
            let period = 2 * size;
            i = i.rem_euclid(period);
            Some(if i < size { i } else { period - 1 - i })
        }
        _ => if i >= 0 && i < size { Some(i) } else { None },
    }
}
/// Load a tile with border padding from a full-image pixel source.
/// `source` is row-major RGBA8-like bytes with `channels` per pixel;
/// out-of-range samples follow the extension mode (clip = zero).
pub fn load_pixels_tile(metadata: &ImageMetaData, tile: &TileRequest,
    source: &[u8], channels: usize, pixels: &mut [u8]) -> bool {
    if metadata.tile_size == 0 { return false; }
    let width = image_dimension_at_mip_level(metadata.width, tile.miplevel)
        as i64;
    let height = image_dimension_at_mip_level(metadata.height, tile.miplevel)
        as i64;
    let scale = 1i64 << tile.miplevel.max(0);
    for j in -tile.padding..tile.h + tile.padding {
        for i in -tile.padding..tile.w + tile.padding {
            let dst_x = i + tile.padding;
            let dst_y = j + tile.padding;
            let dst = (dst_y * tile.y_stride + dst_x * tile.x_stride) as usize;
            if dst + channels > pixels.len() { continue; }
            let sx = wrap_index(tile.x + i, width, tile.extension);
            let sy = wrap_index(tile.y + j, height, tile.extension);
            match (sx, sy) {
                (Some(sx), Some(sy)) => {
                    // Source is stored at mip 0 resolution.
                    let src = (((sy * scale) * (metadata.width as i64)
                        + sx * scale) as usize) * channels;
                    if src + channels <= source.len() {
                        pixels[dst..dst+channels]
                            .copy_from_slice(&source[src..src+channels]);
                    }
                }
                _ => pixels[dst..dst+channels].fill(0),
            }
        }
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn metadata_flow() {
        let mut l = OiioImageLoader::new("/a/b.exr");
        let mut md = ImageMetaData::default();
        let mut p = LoaderParams::default();
        let ok = l.load_metadata(&mut md, &mut p, false,
            |_, _, _| false, |_, tx| { *tx = "/c/b.tx".into(); true },
            |path, m| { assert_eq!(path, "/c/b.tx"); m.width = 4; true });
        assert!(ok); assert_eq!(md.width, 4);
        assert_eq!(l.name(), "b.tx");
        let mut empty = OiioImageLoader::new("");
        assert!(!empty.load_metadata(&mut md, &mut p, false,
            |_,_,_| true, |_,_| true, |_,_| true));
    }
    #[test] fn tile_padding_extend() {
        let md = ImageMetaData { width: 2, height: 1, channels: 1,
                                 tile_size: 64 };
        let tile = TileRequest { miplevel: 0, x: 0, y: 0, w: 2, h: 1,
            x_stride: 1, y_stride: 4, padding: 1,
            extension: EXTENSION_EXTEND };
        let mut px = vec![0u8; 12];
        assert!(load_pixels_tile(&md, &tile, &[10, 20], 1, &mut px));
        // Center row: pad(extend=10), 10, 20, pad(extend=20).
        assert_eq!(&px[4..8], &[10, 10, 20, 20]);
    }
}
