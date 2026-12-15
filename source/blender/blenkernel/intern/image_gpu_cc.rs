//! GPU texture management for images: UDIM atlas + tile mapping, single
//! textures, error fallback, partial updates and cache freeing. Texture
//! objects are local stand-ins; the decision logic is implemented.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image_gpu.cc";
pub const ORIGINAL_LINES: u32 = 895;
pub const STATUS: &str = "written-partial: GPU texture creation/upload/mipmaps, IMB cache refcounting and partial-update chunk application are modelled with local texture/cache types; packing, tile-mapping data, premultiply and load-error logic implemented";

// DNA_image_types.h values.
pub const IMA_SRC_FILE: i16 = 1;
pub const IMA_SRC_SEQUENCE: i16 = 2;
pub const IMA_SRC_MOVIE: i16 = 3;
pub const IMA_SRC_GENERATED: i16 = 4;
pub const IMA_SRC_VIEWER: i16 = 5;
pub const IMA_SRC_TILED: i16 = 6;
pub const IMA_TYPE_IMAGE: i16 = 0;
pub const IMA_TYPE_MULTILAYER: i16 = 1;
pub const IMA_TYPE_UV_TEST: i16 = 2;
pub const IMA_TYPE_R_RESULT: i16 = 4;
pub const IMA_TYPE_COMPOSITE: i16 = 5;
pub const IMA_ALPHA_STRAIGHT: i16 = 0;
pub const IMA_ALPHA_PREMUL: i16 = 1;
pub const IMA_HIGH_BITDEPTH: i32 = 1 << 0;
pub const IMA_NO_INDEX: i32 = 0x7FEF_EFEF;
pub const IMA_NO_VIEW: i32 = 0x7FEF_EFEF;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum ImageUdimTexture {
    #[default]
    None = 0,
    Atlas = 1,
    TileMapping = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ImageCacheKey {
    pub udim_type: ImageUdimTexture,
    pub tile_number: i32,
    pub frame: i32,
    pub view: i32,
    pub multi_index: i32,
}
impl Default for ImageCacheKey {
    fn default() -> Self {
        Self {
            udim_type: ImageUdimTexture::None,
            tile_number: 0,
            frame: 0,
            view: IMA_NO_VIEW,
            multi_index: IMA_NO_INDEX,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GpuTexture {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub layers: i32,
    pub original_size: (i32, i32),
    pub is_error: bool,
    pub refcount: i32,
    /// Tile-mapping payload (two RGBA rows) when this is a mapping texture.
    pub mapping_data: Vec<f32>,
}

impl GpuTexture {
    pub fn new(name: &str, width: i32, height: i32, layers: i32) -> Self {
        Self {
            name: name.to_string(),
            width,
            height,
            layers,
            original_size: (width, height),
            is_error: false,
            refcount: 1,
            mapping_data: Vec::new(),
        }
    }
    pub fn error(dimensions: i32) -> Self {
        Self { is_error: true, ..Self::new("error", 2, if dimensions > 1 { 2 } else { 1 }, 1) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub has_float: bool,
    pub has_byte: bool,
    pub grayscale: bool,
    pub fileframe: i32,
    pub refcounter: i32,
    pub last_used: i64,
    pub gpu_texture: Option<GpuTexture>,
    pub gpu_last_used: i64,
    pub gpu_load_failed: bool,
    pub partial_update_changeset_id: i64,
}

impl ImBuf {
    pub fn new(width: i32, height: i32) -> Self {
        Self { width, height, ..Self::default() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ImageTile {
    pub tile_number: i32,
    pub tilearray_layer: i32,
    pub tilearray_offset: [i32; 2],
    pub tilearray_size: [i32; 2],
    /// Buffer for this tile, when loaded.
    pub ibuf: Option<ImBuf>,
}

#[derive(Clone, Debug, Default)]
pub struct Image {
    pub name: String,
    pub source: i16,
    pub ty: i16,
    pub alpha_mode: i16,
    pub flag: i32,
    pub filepath: String,
    pub has_packedfile: bool,
    pub lastframe: i32,
    pub tiles: Vec<ImageTile>,
    pub cache: Option<HashMap<ImageCacheKey, ImBuf>>,
    pub gpu_load_error_logged: bool,
    pub is_animated: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ImageUser {
    pub tile: i32,
    pub frame: i32,
    pub view: i32,
    pub layer: i32,
}

#[derive(Clone, Debug, Default)]
pub struct ImageGpuTextures {
    pub texture: Option<GpuTexture>,
    pub tile_mapping: Option<GpuTexture>,
    pub need_tile_mapping: bool,
}

fn image_udim_gpu_cache_get<'a>(
    image: &'a mut Image,
    key: ImageCacheKey,
    now: i64,
) -> Option<&'a mut ImBuf> {
    let ibuf = image.cache.as_mut()?.get_mut(&key)?;
    ibuf.last_used = now;
    Some(ibuf)
}

fn udim_key(udim_type: ImageUdimTexture) -> ImageCacheKey {
    ImageCacheKey { udim_type, ..ImageCacheKey::default() }
}

pub fn image_udim_gpu_ibuf_ensure(image: &mut Image, udim_type: ImageUdimTexture) -> &mut ImBuf {
    let key = udim_key(udim_type);
    image
        .cache
        .get_or_insert_with(HashMap::new)
        .entry(key)
        .or_insert_with(|| ImBuf::new(1, 1))
}

pub fn image_udim_gpu_ibuf_remove(image: &mut Image, udim_type: ImageUdimTexture) {
    if let Some(cache) = &mut image.cache {
        cache.remove(&udim_key(udim_type));
    }
}

pub fn bke_image_has_gpu_texture(image: &Image) -> bool {
    image
        .cache
        .as_ref()
        .is_some_and(|cache| cache.values().any(|ibuf| ibuf.gpu_texture.is_some()))
}

pub fn bke_image_has_gpu_texture_premultiplied_alpha(
    image: Option<&Image>,
    ibuf: Option<&ImBuf>,
) -> bool {
    if let Some(image) = image {
        if image.ty == IMA_TYPE_R_RESULT || image.ty == IMA_TYPE_COMPOSITE {
            return true;
        }
        if image.ty == IMA_TYPE_UV_TEST {
            if let Some(ibuf) = ibuf {
                return ibuf.has_float;
            }
        }
    }
    if let Some(ibuf) = ibuf {
        if ibuf.has_float {
            return image.is_some_and(|im| im.alpha_mode != IMA_ALPHA_STRAIGHT);
        }
        return image.map_or(true, |im| im.alpha_mode == IMA_ALPHA_PREMUL);
    }
    false
}

pub fn texture_size_with_limit(size: i32, limit: i32) -> i32 {
    size.min(limit)
}
pub fn is_over_resolution_limit(w: i32, h: i32, limit: i32) -> bool {
    w > texture_size_with_limit(w, limit) || h > texture_size_with_limit(h, limit)
}
pub fn smaller_power_of_2_limit(num: i32, limit: i32) -> i32 {
    let capped = texture_size_with_limit(num, limit);
    let mut p = 1;
    while p * 2 <= capped {
        p *= 2;
    }
    p
}

/// Build the tile-mapping payload: row 0 holds the atlas layer per tile
/// (-1 when absent), row 1 the normalized offset/size.
pub fn gpu_texture_create_tile_mapping(
    image: &Image,
    tilearray: Option<&GpuTexture>,
) -> Option<GpuTexture> {
    let tilearray = tilearray?;
    let mut tiles: Vec<&ImageTile> = image.tiles.iter().collect();
    tiles.sort_by_key(|t| t.tile_number);
    let max_tile = tiles.last()?.tile_number - 1001;
    let width = (max_tile + 1).max(0) as usize;
    let mut data = vec![0.0f32; width * 8];
    for i in 0..width {
        data[4 * i] = -1.0;
    }
    let (array_w, array_h) = (tilearray.width as f32, tilearray.height as f32);
    for tile in tiles {
        let i = (tile.tile_number - 1001) as usize;
        data[4 * i] = tile.tilearray_layer as f32;
        let info = 4 * width + 4 * i;
        data[info] = tile.tilearray_offset[0] as f32 / array_w;
        data[info + 1] = tile.tilearray_offset[1] as f32 / array_h;
        data[info + 2] = tile.tilearray_size[0] as f32 / array_w;
        data[info + 3] = tile.tilearray_size[1] as f32 / array_h;
    }
    let mut tex = GpuTexture::new(&image.name, width as i32, 2, 1);
    tex.mapping_data = data;
    Some(tex)
}

#[derive(Clone, Debug)]
pub struct PackTile {
    pub tile_index: usize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub pack_score: f32,
}

/// Sort by decreasing pack score (size weighted by aspect penalty).
pub fn compare_packtile(a: &PackTile, b: &PackTile) -> std::cmp::Ordering {
    b.pack_score.partial_cmp(&a.pack_score).unwrap_or(std::cmp::Ordering::Equal)
}

/// Shelf-pack tiles into atlas layers of `array_w` x `array_h`; returns the
/// layer count and writes layer/offset/size back into the image tiles.
pub fn pack_tiles(image: &mut Image, limit: i32) -> Option<(i32, i32, i32, bool)> {
    let mut boxes: Vec<PackTile> = Vec::new();
    let (mut array_w, mut array_h) = (0, 0);
    let mut all_grayscale = true;
    for (index, tile) in image.tiles.iter().enumerate() {
        if let Some(ibuf) = &tile.ibuf {
            let (mut w, mut h) = (ibuf.width, ibuf.height);
            if is_over_resolution_limit(w, h, limit) {
                w = smaller_power_of_2_limit(w, limit);
                h = smaller_power_of_2_limit(h, limit);
            }
            array_w = array_w.max(w);
            array_h = array_h.max(h);
            let (wf, hf) = (w as f32, h as f32);
            boxes.push(PackTile {
                tile_index: index,
                x: 0,
                y: 0,
                w,
                h,
                pack_score: wf.max(hf) / wf.min(hf) * wf * hf,
            });
            if !ibuf.grayscale {
                all_grayscale = false;
            }
        }
    }
    if array_w == 0 || array_h == 0 {
        return None;
    }
    boxes.sort_by(compare_packtile);
    let mut layers = 0;
    let mut remaining = boxes;
    while !remaining.is_empty() {
        // One layer: shelf packing in score order.
        let (mut shelf_y, mut shelf_h, mut cursor_x) = (0, 0, 0);
        let mut next = Vec::new();
        for mut tile in remaining {
            if cursor_x + tile.w > array_w {
                shelf_y += shelf_h;
                shelf_h = 0;
                cursor_x = 0;
            }
            if shelf_y + tile.h > array_h {
                next.push(tile);
                continue;
            }
            tile.x = cursor_x;
            tile.y = shelf_y;
            cursor_x += tile.w;
            shelf_h = shelf_h.max(tile.h);
            let image_tile = &mut image.tiles[tile.tile_index];
            image_tile.tilearray_offset = [tile.x, tile.y];
            image_tile.tilearray_size = [tile.w, tile.h];
            image_tile.tilearray_layer = layers;
        }
        remaining = next;
        layers += 1;
    }
    Some((array_w, array_h, layers, all_grayscale))
}

pub fn gpu_texture_create_tile_array(
    image: &mut Image,
    main_ibuf: &ImBuf,
    limit: i32,
) -> Option<GpuTexture> {
    let (w, h, layers, _grayscale) = pack_tiles(image, limit)?;
    let mut tex = GpuTexture::new(&image.name, w, h, layers);
    tex.original_size = (main_ibuf.width, main_ibuf.height);
    Some(tex)
}

pub fn image_cache_free_inactive_frame_gpu_textures(image: &mut Image, current: &ImBuf) {
    if image.source != IMA_SRC_MOVIE && image.source != IMA_SRC_SEQUENCE {
        return;
    }
    if let Some(cache) = &mut image.cache {
        for ibuf in cache.values_mut() {
            if ibuf.gpu_texture.is_some()
                && ibuf.fileframe != current.fileframe
                && ibuf.refcounter == 0
            {
                ibuf.gpu_texture = None;
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageLoadError {
    LoadFailed,
    FileMissing,
    GpuTextureFailed,
}

/// Log-once state machine; returns the message to emit, if any.
pub fn image_gpu_log_load_error_once(
    image: &mut Image,
    mut error: ImageLoadError,
    file_exists: bool,
) -> Option<String> {
    if image.ty == IMA_TYPE_R_RESULT || image.ty == IMA_TYPE_COMPOSITE {
        return None;
    }
    if image.gpu_load_error_logged {
        return None;
    }
    image.gpu_load_error_logged = true;
    let is_file = matches!(
        image.source,
        IMA_SRC_FILE | IMA_SRC_SEQUENCE | IMA_SRC_MOVIE | IMA_SRC_TILED
    );
    let filepath = if is_file && !image.filepath.is_empty() {
        if !image.has_packedfile && error == ImageLoadError::LoadFailed && !file_exists {
            error = ImageLoadError::FileMissing;
        }
        image.filepath.clone()
    } else {
        image.name.clone()
    };
    Some(match error {
        ImageLoadError::LoadFailed => format!("Failed to load image \"{filepath}\""),
        ImageLoadError::FileMissing => format!("Image file \"{filepath}\" does not exist"),
        ImageLoadError::GpuTextureFailed => format!("Failed to create texture for \"{filepath}\""),
    })
}

pub fn image_gpu_clear_load_error(image: &mut Image) {
    image.gpu_load_error_logged = false;
}

/// Shared error-texture fallback.
#[derive(Default)]
pub struct GpuFallback {
    pub error_ibuf: Option<ImBuf>,
}
impl GpuFallback {
    pub fn ensure(&mut self) -> &mut ImBuf {
        let ibuf = self.error_ibuf.get_or_insert_with(|| ImBuf::new(1, 1));
        if ibuf.gpu_texture.is_none() {
            ibuf.gpu_texture = Some(GpuTexture::error(2));
        }
        ibuf
    }
    pub fn free(&mut self) {
        self.error_ibuf = None;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartialChangeKind {
    None,
    Partial,
    Full,
    Resized,
}

/// Decide the atlas partial-update outcome from per-tile change kinds.
/// Returns true when a full rebuild is required.
pub fn atlas_partial_update_needs_rebuild(
    source: i16,
    has_atlas: bool,
    changes: &[PartialChangeKind],
) -> bool {
    if source != IMA_SRC_TILED || !has_atlas {
        return false;
    }
    changes.iter().any(|c| *c == PartialChangeKind::Resized)
}

pub fn image_gpu_texture_fits_full_resolution(ibuf: &ImBuf, limit: i32, safe_size: bool) -> bool {
    let has_cpu = ibuf.has_float || ibuf.has_byte;
    !has_cpu
        || (safe_size
            && texture_size_with_limit(ibuf.width, limit) == ibuf.width
            && texture_size_with_limit(ibuf.height, limit) == ibuf.height)
}

#[derive(Clone, Copy, Debug, Default)]
pub struct GpuTextureCreateFlags {
    pub enable_mipmaps: bool,
    pub limit_size: bool,
    pub high_bitdepth: bool,
    pub premultiplied: bool,
}

pub fn texture_create_flags(image: &Image, ibuf: &ImBuf) -> GpuTextureCreateFlags {
    GpuTextureCreateFlags {
        enable_mipmaps: true,
        limit_size: true,
        high_bitdepth: image.flag & IMA_HIGH_BITDEPTH != 0,
        premultiplied: bke_image_has_gpu_texture_premultiplied_alpha(Some(image), Some(ibuf)),
    }
}

/// Acquire the tiled (atlas + mapping) textures, creating them through
/// `create` when not cached and not `try_only`.
pub fn image_get_gpu_texture_tiled(
    image: &mut Image,
    main_ibuf: Option<&ImBuf>,
    try_only: bool,
    limit: i32,
    now: i64,
) -> ImageGpuTextures {
    let mut result = ImageGpuTextures { need_tile_mapping: true, ..Default::default() };
    for udim_type in [ImageUdimTexture::Atlas, ImageUdimTexture::TileMapping] {
        let ibuf = image_udim_gpu_ibuf_ensure(image, udim_type);
        ibuf.gpu_last_used = now;
    }
    let cached_atlas = image_udim_gpu_cache_get(image, udim_key(ImageUdimTexture::Atlas), now)
        .and_then(|ibuf| ibuf.gpu_texture.clone());
    let cached_mapping =
        image_udim_gpu_cache_get(image, udim_key(ImageUdimTexture::TileMapping), now)
            .and_then(|ibuf| ibuf.gpu_texture.clone());
    if try_only || (cached_atlas.is_some() && cached_mapping.is_some()) {
        result.texture = cached_atlas;
        result.tile_mapping = cached_mapping;
        return result;
    }
    let (mut atlas, mut mapping) = (None, None);
    match main_ibuf {
        None => {
            image_gpu_log_load_error_once(image, ImageLoadError::LoadFailed, false);
        }
        Some(main_ibuf) => {
            atlas = gpu_texture_create_tile_array(image, main_ibuf, limit);
            if let Some(atlas_tex) = &atlas {
                mapping = gpu_texture_create_tile_mapping(image, Some(atlas_tex));
            }
            if atlas.is_some() && mapping.is_some() {
                image_gpu_clear_load_error(image);
            } else {
                image_gpu_log_load_error_once(image, ImageLoadError::GpuTextureFailed, true);
            }
        }
    }
    if atlas.is_none() || mapping.is_none() {
        atlas = Some(GpuTexture::error(2));
        mapping = Some(GpuTexture::error(1));
    }
    if let Some(ibuf) = image_udim_gpu_cache_get(image, udim_key(ImageUdimTexture::Atlas), now) {
        ibuf.gpu_texture = atlas.clone();
    }
    if let Some(ibuf) =
        image_udim_gpu_cache_get(image, udim_key(ImageUdimTexture::TileMapping), now)
    {
        ibuf.gpu_texture = mapping.clone();
    }
    result.texture = atlas;
    result.tile_mapping = mapping;
    result
}

/// Single-image acquire: `ibuf` is the acquired buffer (None on load
/// failure); error texture is substituted unless `try_only` with no
/// recorded failure, or `only_full_resolution` rejects the buffer.
#[allow(clippy::too_many_arguments)]
pub fn image_get_gpu_texture_single(
    image: &mut Image,
    ibuf: Option<&ImBuf>,
    cpu_load_failed: bool,
    only_full_resolution: bool,
    try_only: bool,
    limit: i32,
    fallback: &mut GpuFallback,
) -> ImageGpuTextures {
    let mut result = ImageGpuTextures::default();
    let mut gpu_load_failed = false;
    if let Some(ibuf) = ibuf {
        if !only_full_resolution || image_gpu_texture_fits_full_resolution(ibuf, limit, true) {
            let tex = if try_only {
                ibuf.gpu_texture.clone()
            } else if ibuf.gpu_load_failed {
                None
            } else {
                let mut tex = GpuTexture::new(&image.name, ibuf.width, ibuf.height, 1);
                tex.original_size = (ibuf.width, ibuf.height);
                Some(tex)
            };
            if tex.is_some() {
                image_gpu_clear_load_error(image);
            } else if !try_only {
                image_gpu_log_load_error_once(image, ImageLoadError::GpuTextureFailed, true);
            }
            gpu_load_failed = tex.is_none() && ibuf.gpu_load_failed;
            result.texture = tex;
        }
    }
    if result.texture.is_none()
        && (!try_only || cpu_load_failed || gpu_load_failed)
        && !only_full_resolution
    {
        let error = if gpu_load_failed {
            ImageLoadError::GpuTextureFailed
        } else {
            ImageLoadError::LoadFailed
        };
        image_gpu_log_load_error_once(image, error, false);
        result.texture = fallback.ensure().gpu_texture.clone();
    }
    result
}

pub fn bke_image_assign_gpu_texture(ibuf: Option<&mut ImBuf>, texture: GpuTexture) {
    if let Some(ibuf) = ibuf {
        ibuf.gpu_texture = Some(texture);
    }
}

pub fn bke_image_free_gpu_udim_textures(image: &mut Image) {
    image_udim_gpu_ibuf_remove(image, ImageUdimTexture::Atlas);
    image_udim_gpu_ibuf_remove(image, ImageUdimTexture::TileMapping);
}

pub fn bke_image_free_gpu_texture_caches(image: &mut Image) {
    if image.source == IMA_SRC_VIEWER {
        return;
    }
    if image.cache.is_some() {
        bke_image_free_gpu_udim_textures(image);
        if let Some(cache) = &mut image.cache {
            for ibuf in cache.values_mut() {
                ibuf.gpu_texture = None;
            }
        }
    }
}

pub fn bke_image_free_all_gpu_texture_caches(images: &mut [Image]) {
    for image in images {
        bke_image_free_gpu_texture_caches(image);
    }
}

pub fn bke_image_free_anim_gpu_texture_caches(images: &mut [Image]) {
    for image in images {
        if image.is_animated {
            bke_image_free_gpu_texture_caches(image);
        }
    }
}

/// Flush partial updates for every tile; returns the current changeset id
/// (the maximum flushed id here).
pub fn bke_image_partial_update_flush(image: &mut Image, current_changeset: i64) -> i64 {
    for tile in &mut image.tiles {
        if let Some(ibuf) = &mut tile.ibuf {
            ibuf.partial_update_changeset_id = current_changeset;
        }
    }
    current_changeset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiled_image() -> Image {
        let mut image = Image {
            name: "tex".into(),
            source: IMA_SRC_TILED,
            ..Image::default()
        };
        for (i, number) in [1001, 1002, 1011].iter().enumerate() {
            image.tiles.push(ImageTile {
                tile_number: *number,
                ibuf: Some(ImBuf { width: 64, height: 64, has_byte: true, ..ImBuf::default() }),
                ..ImageTile::default()
            });
            let _ = i;
        }
        image
    }

    #[test]
    fn premultiplied_rules() {
        let mut image = Image { ty: IMA_TYPE_R_RESULT, ..Image::default() };
        assert!(bke_image_has_gpu_texture_premultiplied_alpha(Some(&image), None));
        image.ty = IMA_TYPE_IMAGE;
        image.alpha_mode = IMA_ALPHA_STRAIGHT;
        let float_ibuf = ImBuf { has_float: true, ..ImBuf::default() };
        let byte_ibuf = ImBuf { has_byte: true, ..ImBuf::default() };
        assert!(!bke_image_has_gpu_texture_premultiplied_alpha(Some(&image), Some(&float_ibuf)));
        assert!(!bke_image_has_gpu_texture_premultiplied_alpha(Some(&image), Some(&byte_ibuf)));
        image.alpha_mode = IMA_ALPHA_PREMUL;
        assert!(bke_image_has_gpu_texture_premultiplied_alpha(Some(&image), Some(&byte_ibuf)));
        assert!(bke_image_has_gpu_texture_premultiplied_alpha(None, Some(&byte_ibuf)));
        assert!(!bke_image_has_gpu_texture_premultiplied_alpha(None, None));
    }

    #[test]
    fn atlas_pack_and_mapping() {
        let mut image = tiled_image();
        let main = ImBuf::new(64, 64);
        let result = image_get_gpu_texture_tiled(&mut image, Some(&main), false, 8192, 10);
        let atlas = result.texture.unwrap();
        assert_eq!((atlas.width, atlas.height), (64, 64));
        // Three 64x64 tiles cannot share a 64x64 layer.
        assert_eq!(atlas.layers, 3);
        let mapping = result.tile_mapping.unwrap();
        assert_eq!(mapping.width, 11); // tiles 1001..1011
        assert_eq!(mapping.mapping_data[0], 0.0); // layer of 1001
        assert_eq!(mapping.mapping_data[4 * 2], -1.0); // 1003 absent
        assert!(result.need_tile_mapping);
        assert!(bke_image_has_gpu_texture(&image));
        // Second call hits the cache.
        let again = image_get_gpu_texture_tiled(&mut image, None, true, 8192, 11);
        assert!(again.texture.is_some() && again.tile_mapping.is_some());
    }

    #[test]
    fn resolution_limit_helpers() {
        assert!(is_over_resolution_limit(16384, 10, 8192));
        assert!(!is_over_resolution_limit(100, 100, 8192));
        assert_eq!(smaller_power_of_2_limit(16384, 8192), 8192);
        assert_eq!(smaller_power_of_2_limit(5000, 8192), 4096);
    }

    #[test]
    fn load_error_logged_once_and_missing_file() {
        let mut image = Image {
            name: "img".into(),
            source: IMA_SRC_FILE,
            filepath: "/nope.png".into(),
            ..Image::default()
        };
        let msg = image_gpu_log_load_error_once(&mut image, ImageLoadError::LoadFailed, false);
        assert_eq!(msg.as_deref(), Some("Image file \"/nope.png\" does not exist"));
        assert!(image_gpu_log_load_error_once(&mut image, ImageLoadError::LoadFailed, false).is_none());
        image_gpu_clear_load_error(&mut image);
        assert!(image_gpu_log_load_error_once(&mut image, ImageLoadError::GpuTextureFailed, true).is_some());
    }

    #[test]
    fn single_texture_error_fallback_and_free() {
        let mut image = Image { name: "img".into(), source: IMA_SRC_FILE, ..Image::default() };
        let mut fallback = GpuFallback::default();
        let result = image_get_gpu_texture_single(&mut image, None, true, false, false, 8192, &mut fallback);
        assert!(result.texture.unwrap().is_error);
        // try_only without failure: no error texture.
        let result = image_get_gpu_texture_single(&mut image, None, false, false, true, 8192, &mut fallback);
        assert!(result.texture.is_none());
        fallback.free();
        assert!(fallback.error_ibuf.is_none());

        image.cache = Some(HashMap::new());
        image_udim_gpu_ibuf_ensure(&mut image, ImageUdimTexture::Atlas).gpu_texture =
            Some(GpuTexture::new("a", 4, 4, 1));
        assert!(bke_image_has_gpu_texture(&image));
        bke_image_free_gpu_texture_caches(&mut image);
        assert!(!bke_image_has_gpu_texture(&image));
        // Viewer images keep their texture.
        image.source = IMA_SRC_VIEWER;
        image_udim_gpu_ibuf_ensure(&mut image, ImageUdimTexture::Atlas).gpu_texture =
            Some(GpuTexture::new("a", 4, 4, 1));
        bke_image_free_gpu_texture_caches(&mut image);
        assert!(bke_image_has_gpu_texture(&image));
    }

    #[test]
    fn inactive_frame_textures_freed() {
        let mut image = Image { source: IMA_SRC_SEQUENCE, cache: Some(HashMap::new()), ..Image::default() };
        for frame in [1, 2] {
            let key = ImageCacheKey { frame, ..ImageCacheKey::default() };
            image.cache.as_mut().unwrap().insert(
                key,
                ImBuf {
                    fileframe: frame,
                    gpu_texture: Some(GpuTexture::new("f", 2, 2, 1)),
                    ..ImBuf::default()
                },
            );
        }
        let current = ImBuf { fileframe: 2, ..ImBuf::default() };
        image_cache_free_inactive_frame_gpu_textures(&mut image, &current);
        let cache = image.cache.unwrap();
        assert!(cache.values().filter(|b| b.gpu_texture.is_some()).count() == 1);
    }
}
