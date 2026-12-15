//! Rust conversion of `image.cc` (core): Image/ImageUser/Tile/View/
//! RenderSlot model, UDIM tile logic, image cache + pool, frame
//! calculation, stamp data, generated-image fill, alpha-mode guessing,
//! tile-token paths and Cycles texture-cache discovery. Self-contained.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/image.cc";
pub const ORIGINAL_LINES: u32 = 6080;
pub const STATUS: &str = "written-partial: file/sequence/movie/OpenEXR loading \
(image_load_*, openanim, multilayer EXR), GPU UDIM textures, depsgraph user \
walking (image_walk_*), blend-file IO, packed-file IO/memorypack, render-result \
acquire/release, preview scaling, OCIO colorspace init, and stamp text drawing \
onto pixels are not duplicated; buffers are an in-memory pixel model";

// eImageSource / eImageType / gen / alpha (DNA_image_types.h).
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
pub const IMA_GENTYPE_BLANK: i8 = 0;
pub const IMA_GENTYPE_GRID: i8 = 1;
pub const IMA_GENTYPE_GRID_COLOR: i8 = 2;
pub const IMA_GEN_FLOAT: i8 = 1 << 0;
pub const IMA_GEN_TILE: i8 = 1 << 1;
pub const IMA_ALPHA_STRAIGHT: i8 = 0;
pub const IMA_ALPHA_PREMUL: i8 = 1;
pub const IMA_ALPHA_CHANNEL_PACKED: i8 = 2;
pub const IMA_ALPHA_IGNORE: i8 = 3;
// eImage_Flag bits used here.
pub const IMA_HIGH_BITDEPTH: i32 = 1 << 0;
pub const IMA_USE_VIEWS: i32 = 1 << 14;
pub const IMA_AUTOSAVE_TEMPPACK: i32 = 1 << 17;
// eImageUser_Flag bits.
pub const IMA_ANIM_ALWAYS: i16 = 1 << 0;
pub const IMA_NEED_FRAME_RECALC: i16 = 1 << 3;
pub const IMA_SHOW_STEREO: i16 = 1 << 4;
pub const IMA_USER_FRAME_IN_RANGE: i16 = 1 << 10;

pub const IMA_UDIM_MAX: i32 = 2000;
pub const IMA_NO_VIEW: i32 = -1;
pub const IMA_NO_INDEX: i32 = -1;
pub const IMG_SIZE_FALLBACK: i32 = 256;
pub const STEREO_LEFT_NAME: &str = "left";
pub const STEREO_RIGHT_NAME: &str = "right";

// Image signals (BKE_image.hh).
pub const IMA_SIGNAL_RELOAD: i32 = 0;
pub const IMA_SIGNAL_FREE: i32 = 1;
pub const IMA_SIGNAL_SRC_CHANGE: i32 = 5;
pub const IMA_SIGNAL_USER_NEW_IMAGE: i32 = 6;
pub const IMA_SIGNAL_COLORMANAGE: i32 = 7;

// Stamp flags (DNA_scene_types.h).
pub const R_STAMP_TIME: i32 = 1 << 0;
pub const R_STAMP_FRAME: i32 = 1 << 1;
pub const R_STAMP_DATE: i32 = 1 << 2;
pub const R_STAMP_CAMERA: i32 = 1 << 3;
pub const R_STAMP_SCENE: i32 = 1 << 4;
pub const R_STAMP_NOTE: i32 = 1 << 5;
pub const R_STAMP_DRAW: i32 = 1 << 6;
pub const R_STAMP_MARKER: i32 = 1 << 7;
pub const R_STAMP_FILENAME: i32 = 1 << 8;
pub const R_STAMP_SEQSTRIP: i32 = 1 << 9;
pub const R_STAMP_RENDERTIME: i32 = 1 << 10;
pub const R_STAMP_CAMERALENS: i32 = 1 << 11;
pub const R_STAMP_STRIPMETA: i32 = 1 << 12;
pub const R_STAMP_MEMORY: i32 = 1 << 13;
pub const R_STAMP_HIDE_LABELS: i32 = 1 << 14;
pub const R_STAMP_FRAME_RANGE: i32 = 1 << 15;
pub const R_STAMP_HOSTNAME: i32 = 1 << 16;
pub const R_STAMP_ALL: i32 = R_STAMP_TIME
    | R_STAMP_FRAME
    | R_STAMP_DATE
    | R_STAMP_CAMERA
    | R_STAMP_SCENE
    | R_STAMP_NOTE
    | R_STAMP_MARKER
    | R_STAMP_FILENAME
    | R_STAMP_SEQSTRIP
    | R_STAMP_RENDERTIME
    | R_STAMP_CAMERALENS
    | R_STAMP_MEMORY
    | R_STAMP_HIDE_LABELS
    | R_STAMP_FRAME_RANGE
    | R_STAMP_HOSTNAME;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageUser {
    pub layer: i16,
    pub pass: i16,
    pub view: i16,
    pub multi_index: i16,
    pub tile: i32,
    pub frames: i32,
    pub offset: i32,
    pub sfra: i32,
    pub cycl: i8,
    pub flag: i16,
    pub framenr: i32,
    pub multiview_eye: i8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageTile {
    pub tile_number: i32,
    pub gen_x: i32,
    pub gen_y: i32,
    pub gen_type: i8,
    pub gen_flag: i8,
    pub gen_depth: i16,
    pub gen_color: [f32; 4],
    pub label: String,
}

impl ImageTile {
    fn alloc(tile_number: i32) -> Self {
        Self {
            tile_number,
            gen_x: 0,
            gen_y: 0,
            gen_type: IMA_GENTYPE_BLANK,
            gen_flag: 0,
            gen_depth: 0,
            gen_color: [0.0; 4],
            label: String::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageView {
    pub name: String,
    pub filepath: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImagePackedFile {
    pub view: i32,
    pub tile_number: i32,
    pub filepath: String,
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderSlot {
    pub name: String,
    pub has_render: bool,
}

/// In-memory pixel buffer stand-in for ImBuf.
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub byte_pixels: Option<Vec<u8>>,
    pub float_pixels: Option<Vec<f32>>,
    pub filepath: String,
    pub ftype: i8,
    pub dirty: bool,
    pub lastused: i64,
    pub metadata: Vec<(String, String)>,
}

impl ImBuf {
    pub fn new_byte(x: i32, y: i32, channels: i32) -> Self {
        Self {
            x,
            y,
            channels,
            byte_pixels: Some(vec![0; (x.max(0) * y.max(0) * channels.max(0)) as usize]),
            float_pixels: None,
            filepath: String::new(),
            ftype: 0,
            dirty: false,
            lastused: 0,
            metadata: Vec::new(),
        }
    }
    pub fn new_float(x: i32, y: i32, channels: i32) -> Self {
        let mut buf = Self::new_byte(x, y, channels);
        buf.byte_pixels = None;
        buf.float_pixels =
            Some(vec![0.0; (x.max(0) * y.max(0) * channels.max(0)) as usize]);
        buf
    }
    pub fn can_contain_alpha(&self) -> bool {
        self.channels == 4 || self.channels == 2
    }
    pub fn mem_size(&self) -> usize {
        self.byte_pixels.as_ref().map(|p| p.len()).unwrap_or(0)
            + self.float_pixels.as_ref().map(|p| p.len() * 4).unwrap_or(0)
    }
}

/// Cache key: which buffer of an image (frame/tile/view/pass).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ImageCacheKey {
    pub udim_type: i32,
    pub frame: i32,
    pub tile_number: i32,
    pub view: i32,
    pub multi_index: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub name: String,
    pub filepath: String,
    pub source: i16,
    pub image_type: i16,
    pub flag: i32,
    pub lastframe: i32,
    pub aspx: f32,
    pub aspy: f32,
    pub alpha_mode: i8,
    pub colorspace: String,
    pub eye: i8,
    pub views_format: i8,
    pub active_tile_index: i32,
    pub tiles: Vec<ImageTile>,
    pub views: Vec<ImageView>,
    pub packedfiles: Vec<ImagePackedFile>,
    pub autosave_packedfiles: Vec<ImagePackedFile>,
    pub renderslots: Vec<RenderSlot>,
    pub render_slot: i16,
    pub last_render_slot: i16,
    pub anim_count: usize,
    /// Cached buffers; `None` value = cached load failure.
    pub cache: HashMap<ImageCacheKey, Option<ImBuf>>,
}

impl Image {
    /// `image_init` + `image_alloc` essentials.
    pub fn new(name: &str, source: i16, image_type: i16) -> Self {
        let mut image = Self {
            name: name.to_string(),
            filepath: String::new(),
            source,
            image_type,
            flag: 0,
            lastframe: 0,
            aspx: 1.0,
            aspy: 1.0,
            alpha_mode: IMA_ALPHA_STRAIGHT,
            colorspace: String::new(),
            eye: 0,
            views_format: 0,
            active_tile_index: 0,
            tiles: Vec::new(),
            views: Vec::new(),
            packedfiles: Vec::new(),
            autosave_packedfiles: Vec::new(),
            renderslots: Vec::new(),
            render_slot: 0,
            last_render_slot: 0,
            anim_count: 0,
            cache: HashMap::new(),
        };
        image_init(&mut image, source, image_type);
        image
    }
}

fn image_init(image: &mut Image, source: i16, image_type: i16) {
    image.source = source;
    image.image_type = image_type;
    image.tiles.clear();
    image.tiles.push(ImageTile::alloc(1001));
    if source == IMA_SRC_VIEWER {
        image.renderslots = vec![RenderSlot { name: "Slot 1".into(), has_render: false }];
        image.render_slot = 0;
        image.last_render_slot = 0;
    }
}

/// Deep copy (`image_copy_data`): packed files duplicated, cache dropped.
pub fn image_copy(src: &Image) -> Image {
    let mut dst = src.clone();
    dst.cache.clear();
    dst.anim_count = 0;
    dst
}

// ---------------------------------------------------------------- cache

pub fn imagecache_put(image: &mut Image, key: ImageCacheKey, ibuf: Option<ImBuf>, now: i64) {
    let mut ibuf = ibuf;
    if let Some(buf) = &mut ibuf {
        buf.lastused = now;
    }
    image.cache.insert(key, ibuf);
}

pub fn imagecache_remove(image: &mut Image, key: &ImageCacheKey) {
    image.cache.remove(key);
}

/// Returns the buffer plus whether a cached-empty (failed) entry exists.
pub fn imagecache_get<'a>(
    image: &'a mut Image,
    key: &ImageCacheKey,
    now: i64,
) -> (Option<&'a ImBuf>, bool) {
    match image.cache.get_mut(key) {
        Some(Some(buf)) => {
            buf.lastused = now;
            (Some(buf), false)
        }
        Some(None) => (None, true),
        None => (None, false),
    }
}

pub fn bke_image_free_buffers(image: &mut Image) {
    image.cache.clear();
    image.anim_count = 0;
}

pub fn bke_image_free_packedfiles(image: &mut Image) {
    image.packedfiles.clear();
}

pub fn bke_image_clear_autosave(image: &mut Image) {
    image.autosave_packedfiles.clear();
    image.flag &= !IMA_AUTOSAVE_TEMPPACK;
}

pub fn bke_image_free_views(image: &mut Image) {
    image.views.clear();
}

pub fn image_mem_size(image: &Image) -> usize {
    image
        .cache
        .values()
        .filter_map(|b| b.as_ref())
        .map(|b| b.mem_size())
        .sum()
}

// ---------------------------------------------------------------- tiles

fn tile_number_from_iuser(image: &Image, iuser: Option<&ImageUser>) -> i32 {
    match iuser {
        Some(user) if user.tile != 0 => user.tile,
        _ => image.tiles.first().map(|t| t.tile_number).unwrap_or(1001),
    }
}

pub fn bke_image_get_tile(image: &Image, tile_number: i32) -> Option<&ImageTile> {
    // 0 and 1001 refer to the first tile (non-UDIM-aware callers).
    if tile_number == 0 || tile_number == 1001 {
        return image.tiles.first();
    }
    if image.source != IMA_SRC_TILED || !(1001..=IMA_UDIM_MAX).contains(&tile_number) {
        return None;
    }
    image.tiles.iter().find(|t| t.tile_number == tile_number)
}

pub fn bke_image_get_tile_from_iuser<'a>(
    image: &'a Image,
    iuser: Option<&ImageUser>,
) -> Option<&'a ImageTile> {
    bke_image_get_tile(image, tile_number_from_iuser(image, iuser))
}

/// Tile at a UV position; returns (tile_number, local_uv, offset).
pub fn bke_image_get_tile_from_pos(image: &Image, uv: [f32; 2]) -> (i32, [f32; 2], [f32; 2]) {
    if image.source != IMA_SRC_TILED || uv[0] < 0.0 || uv[1] < 0.0 || uv[0] >= 10.0 {
        return (0, uv, [0.0, 0.0]);
    }
    let ix = uv[0] as i32;
    let iy = uv[1] as i32;
    let tile_number = 1001 + 10 * iy + ix;
    if bke_image_get_tile(image, tile_number).is_none() {
        return (0, uv, [0.0, 0.0]);
    }
    let ofs = [ix as f32, iy as f32];
    (tile_number, [uv[0] - ofs[0], uv[1] - ofs[1]], ofs)
}

pub fn bke_image_get_tile_uv(image: &Image, tile_number: i32) -> [f32; 2] {
    if image.source != IMA_SRC_TILED {
        [0.0, 0.0]
    } else {
        let index = tile_number - 1001;
        [(index % 10) as f32, (index / 10) as f32]
    }
}

fn distance_to_unit_interval(x: f32) -> f32 {
    if x <= 0.0 {
        -x
    } else if x <= 1.0 {
        0.0
    } else {
        x - 1.0
    }
}

fn distance_squared_to_udim(co: [f32; 2], udim: [f32; 2]) -> f32 {
    let dx = distance_to_unit_interval(co[0] - udim[0]);
    let dy = distance_to_unit_interval(co[1] - udim[1]);
    dx * dx + dy * dy
}

fn nearest_tie_break(best_dist_sq: f32, best_uv: [f32; 2], dist_sq: f32, uv: [f32; 2]) -> bool {
    if best_dist_sq == dist_sq {
        if best_uv[0] == uv[0] {
            uv[1] > best_uv[1]
        } else {
            uv[0] > best_uv[0]
        }
    } else {
        dist_sq < best_dist_sq
    }
}

/// Nearest UDIM tile; returns (tile_number, uv_offset). Faithful to
/// upstream, including returning the previous best (-1 initially) when
/// the point lies inside a tile's half-open square.
pub fn bke_image_find_nearest_tile_with_offset(
    image: &Image,
    co: [f32; 2],
) -> (i32, [f32; 2]) {
    let mut offset = [0.0, 0.0];
    let mut best_tile = -1;
    if image.source != IMA_SRC_TILED {
        return (best_tile, offset);
    }
    let mut best_dist_sq = f32::MAX;
    for tile in &image.tiles {
        let uv_offset = bke_image_get_tile_uv(image, tile.tile_number);
        let dist_sq = distance_squared_to_udim(co, uv_offset);
        if dist_sq == 0.0
            && co[0].floor() == uv_offset[0]
            && co[1].floor() == uv_offset[1]
        {
            return (best_tile, uv_offset);
        }
        if nearest_tie_break(best_dist_sq, offset, dist_sq, uv_offset) {
            best_dist_sq = dist_sq;
            offset = uv_offset;
            best_tile = tile.tile_number;
        }
    }
    (best_tile, offset)
}

pub fn bke_image_find_nearest_tile(image: &Image, co: [f32; 2]) -> i32 {
    bke_image_find_nearest_tile_with_offset(image, co).0
}

pub fn bke_image_get_tile_label(image: &Image, tile: Option<&ImageTile>) -> String {
    match tile {
        None => String::new(),
        Some(tile) => {
            let _ = image;
            if tile.label.is_empty() {
                tile.tile_number.to_string()
            } else {
                tile.label.clone()
            }
        }
    }
}

/// Insert keeping tiles sorted; `None` if not tiled/out of range/exists.
pub fn bke_image_add_tile(
    image: &mut Image,
    tile_number: i32,
    label: Option<&str>,
) -> Option<usize> {
    if image.source != IMA_SRC_TILED || !(1001..=IMA_UDIM_MAX).contains(&tile_number) {
        return None;
    }
    let pos = image.tiles.iter().position(|t| t.tile_number >= tile_number);
    if let Some(p) = pos {
        if image.tiles[p].tile_number == tile_number {
            return None;
        }
    }
    let mut tile = ImageTile::alloc(tile_number);
    if let Some(label) = label {
        tile.label = label.to_string();
    }
    // Inherit generation settings from the first tile.
    if let Some(first) = image.tiles.first() {
        tile.gen_x = first.gen_x;
        tile.gen_y = first.gen_y;
        tile.gen_type = first.gen_type;
        tile.gen_flag = first.gen_flag;
        tile.gen_depth = first.gen_depth;
        tile.gen_color = first.gen_color;
    }
    let index = pos.unwrap_or(image.tiles.len());
    image.tiles.insert(index, tile);
    Some(index)
}

/// The last remaining tile cannot be removed.
pub fn bke_image_remove_tile(image: &mut Image, tile_number: i32) -> bool {
    if image.source != IMA_SRC_TILED || image.tiles.len() <= 1 {
        return false;
    }
    let Some(pos) = image.tiles.iter().position(|t| t.tile_number == tile_number)
    else {
        return false;
    };
    image.tiles.remove(pos);
    image.cache.retain(|key, _| !(key.udim_type == 0 && key.tile_number == tile_number));
    true
}

pub fn bke_image_reassign_tile(image: &mut Image, old_number: i32, new_number: i32) {
    if image.source != IMA_SRC_TILED || !(1001..=IMA_UDIM_MAX).contains(&new_number) {
        return;
    }
    if let Some(tile) = image.tiles.iter_mut().find(|t| t.tile_number == old_number) {
        tile.tile_number = new_number;
    } else {
        return;
    }
    // Move cached buffers to the new number, dropping cached failures.
    let keys: Vec<ImageCacheKey> = image
        .cache
        .keys()
        .filter(|k| k.udim_type == 0 && k.tile_number == old_number)
        .copied()
        .collect();
    for key in keys {
        if let Some(Some(buf)) = image.cache.remove(&key) {
            let mut new_key = key;
            new_key.tile_number = new_number;
            image.cache.insert(new_key, Some(buf));
        }
    }
}

pub fn bke_image_sort_tiles(image: &mut Image) {
    if image.source == IMA_SRC_TILED {
        image.tiles.sort_by_key(|t| t.tile_number);
    }
}

// ------------------------------------------------------- tile token paths

pub fn bke_image_is_filename_tokenized(filepath: &str) -> bool {
    let filename = filepath.rsplit(['/', '\\']).next().unwrap_or(filepath);
    filename.contains("<UDIM>") || filename.contains("<UVTILE>")
}

/// Replace a `.<digits>.`-style UDIM number or `u#_v#` pattern in a bare
/// filename with the corresponding token.
pub fn bke_image_ensure_tile_token_filename_only(filename: &str) -> String {
    if bke_image_is_filename_tokenized(filename) {
        return filename.to_string();
    }
    // UDIM: [._-]([12]\d{3})([._-]...)
    let bytes = filename.as_bytes();
    for start in 0..bytes.len() {
        if matches!(bytes[start], b'.' | b'_' | b'-')
            && start + 6 < bytes.len()
            && matches!(bytes[start + 1], b'1' | b'2')
            && bytes[start + 2..start + 5].iter().all(|c| c.is_ascii_digit())
            && matches!(bytes[start + 5], b'.' | b'_' | b'-')
        {
            // Greedy prefix: upstream regex takes the last such match.
            let mut best = start;
            for later in start + 1..bytes.len() {
                if matches!(bytes[later], b'.' | b'_' | b'-')
                    && later + 6 < bytes.len()
                    && matches!(bytes[later + 1], b'1' | b'2')
                    && bytes[later + 2..later + 5].iter().all(|c| c.is_ascii_digit())
                    && matches!(bytes[later + 5], b'.' | b'_' | b'-')
                {
                    best = later;
                }
            }
            return format!(
                "{}<UDIM>{}",
                &filename[..best + 1],
                &filename[best + 5..]
            );
        }
    }
    // UVTILE: u\d{1,2}_v\d{1,3} followed by a non-digit.
    for start in 0..bytes.len() {
        if bytes[start] != b'u' {
            continue;
        }
        let mut i = start + 1;
        let u_digits = count_digits(bytes, &mut i);
        if !(1..=2).contains(&u_digits) || bytes.get(i) != Some(&b'_') {
            continue;
        }
        i += 1;
        if bytes.get(i) != Some(&b'v') {
            continue;
        }
        i += 1;
        let v_digits = count_digits(bytes, &mut i);
        if !(1..=3).contains(&v_digits) {
            continue;
        }
        if i < bytes.len() && !bytes[i].is_ascii_digit() {
            return format!("{}<UVTILE>{}", &filename[..start], &filename[i..]);
        }
    }
    filename.to_string()
}

fn count_digits(bytes: &[u8], i: &mut usize) -> usize {
    let start = *i;
    while *i < bytes.len() && bytes[*i].is_ascii_digit() {
        *i += 1;
    }
    *i - start
}

pub fn bke_image_ensure_tile_token(filepath: &str) -> String {
    match filepath.rfind(['/', '\\']) {
        Some(sep) => format!(
            "{}{}",
            &filepath[..sep + 1],
            bke_image_ensure_tile_token_filename_only(&filepath[sep + 1..])
        ),
        None => bke_image_ensure_tile_token_filename_only(filepath),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UdimTileFormat {
    None,
    Udim,
    UvTile,
}

/// Token -> printf-style pattern plus its format kind.
pub fn bke_image_get_tile_strformat(filepath: &str) -> Option<(String, UdimTileFormat)> {
    if filepath.contains("<UDIM>") {
        Some((filepath.replace("<UDIM>", "%d"), UdimTileFormat::Udim))
    } else if filepath.contains("<UVTILE>") {
        Some((filepath.replace("<UVTILE>", "u%d_v%d"), UdimTileFormat::UvTile))
    } else {
        None
    }
}

/// Match a concrete path against a `%d` / `u%d_v%d` pattern.
pub fn bke_image_get_tile_number_from_filepath(
    filepath: &str,
    pattern: &str,
    format: UdimTileFormat,
) -> Option<i32> {
    match format {
        UdimTileFormat::None => None,
        UdimTileFormat::Udim => {
            let (pre, post) = pattern.split_once("%d")?;
            let rest = filepath.strip_prefix(pre)?.strip_suffix(post)?;
            rest.parse::<i32>().ok()
        }
        UdimTileFormat::UvTile => {
            let (pre, rest_pat) = pattern.split_once("u%d_v%d")?;
            let rest = filepath.strip_prefix(pre)?.strip_suffix(rest_pat)?;
            let (u, v) = rest.split_once("_v")?;
            let u: i32 = u.strip_prefix('u')?.parse().ok()?;
            let v: i32 = v.parse().ok()?;
            Some(1001 + (u - 1) + (v - 1) * 10)
        }
    }
}

pub fn bke_image_set_filepath_from_tile_number(
    pattern: &str,
    format: UdimTileFormat,
    tile_number: i32,
) -> String {
    match format {
        UdimTileFormat::Udim => pattern.replacen("%d", &tile_number.to_string(), 1),
        UdimTileFormat::UvTile => {
            let u = (tile_number - 1001) % 10 + 1;
            let v = (tile_number - 1001) / 10 + 1;
            pattern.replacen("u%d_v%d", &format!("u{}_v{}", u, v), 1)
        }
        UdimTileFormat::None => pattern.to_string(),
    }
}

/// Scan a directory listing (names) for tiles matching the tokenized
/// path; returns (tokenized_path, tiles, start, range) like
/// `BKE_image_get_tile_info` minus the filesystem walk.
pub fn image_get_tile_info_from_names(
    filepath: &str,
    dir_names: &[&str],
) -> Option<(String, Vec<i32>, i32, i32)> {
    let (dir, filename) = match filepath.rfind(['/', '\\']) {
        Some(sep) => (&filepath[..sep + 1], &filepath[sep + 1..]),
        None => ("", filepath),
    };
    let filename = if bke_image_is_filename_tokenized(filename) {
        filename.to_string()
    } else {
        bke_image_ensure_tile_token_filename_only(filename)
    };
    let (pattern, format) = bke_image_get_tile_strformat(&filename)?;
    let mut tiles = Vec::new();
    let mut min_udim = IMA_UDIM_MAX + 1;
    let mut max_udim = 0;
    for name in dir_names {
        let Some(id) = bke_image_get_tile_number_from_filepath(name, &pattern, format)
        else {
            continue;
        };
        if !(1001..=IMA_UDIM_MAX).contains(&id) {
            return None;
        }
        tiles.push(id);
        min_udim = min_udim.min(id);
        max_udim = max_udim.max(id);
    }
    if min_udim <= IMA_UDIM_MAX {
        Some((
            format!("{}{}", dir, filename),
            tiles,
            min_udim,
            max_udim - min_udim + 1,
        ))
    } else {
        None
    }
}

// ------------------------------------------------------------- predicates

pub fn bke_image_alpha_mode_from_extension_ex(filepath: &str) -> i8 {
    let lower = filepath.to_ascii_lowercase();
    if [".exr", ".cin", ".dpx", ".hdr"].iter().any(|e| lower.ends_with(e)) {
        IMA_ALPHA_PREMUL
    } else {
        IMA_ALPHA_STRAIGHT
    }
}

pub fn bke_image_alpha_mode_from_extension(image: &mut Image) {
    image.alpha_mode = bke_image_alpha_mode_from_extension_ex(&image.filepath.clone());
}

pub fn bke_image_is_multilayer(image: &Image) -> bool {
    match image.source {
        IMA_SRC_FILE | IMA_SRC_SEQUENCE | IMA_SRC_TILED => {
            image.image_type == IMA_TYPE_MULTILAYER
        }
        IMA_SRC_VIEWER => image.image_type == IMA_TYPE_R_RESULT,
        _ => false,
    }
}

pub fn bke_image_is_multiview(image: &Image) -> bool {
    match image.views.first() {
        Some(view) => image.views.len() > 1 || !view.name.is_empty(),
        None => false,
    }
}

pub fn bke_image_is_stereo(image: &Image) -> bool {
    bke_image_is_multiview(image)
        && image.views.iter().any(|v| v.name == STEREO_LEFT_NAME)
        && image.views.iter().any(|v| v.name == STEREO_RIGHT_NAME)
}

pub fn bke_image_is_openexr(image: &Image) -> bool {
    image.filepath.to_ascii_lowercase().ends_with(".exr")
        || image.image_type == IMA_TYPE_MULTILAYER
}

pub fn bke_image_has_anim(image: &Image) -> bool {
    image.anim_count > 0
}
pub fn bke_image_has_packedfile(image: &Image) -> bool {
    !image.packedfiles.is_empty()
}
pub fn bke_image_has_filepath(image: &Image) -> bool {
    !image.filepath.is_empty()
}
pub fn bke_image_source_is_file(image: &Image) -> bool {
    matches!(
        image.source,
        IMA_SRC_FILE | IMA_SRC_MOVIE | IMA_SRC_SEQUENCE | IMA_SRC_TILED
    )
}
pub fn bke_image_is_animated(image: &Image) -> bool {
    matches!(image.source, IMA_SRC_MOVIE | IMA_SRC_SEQUENCE)
}
pub fn bke_image_has_multiple_ibufs(image: &Image) -> bool {
    matches!(image.source, IMA_SRC_MOVIE | IMA_SRC_SEQUENCE | IMA_SRC_TILED)
}

pub fn bke_image_is_dirty_writable(image: &Image) -> (bool, bool) {
    for buf in image.cache.values().flatten() {
        if buf.dirty {
            return (true, buf.ftype != 0);
        }
    }
    (false, false)
}
pub fn bke_image_is_dirty(image: &Image) -> bool {
    bke_image_is_dirty_writable(image).0
}
pub fn bke_image_has_loaded_ibuf(image: &Image) -> bool {
    image
        .cache
        .iter()
        .any(|(key, buf)| buf.is_some() && key.udim_type == 0)
}

pub fn bke_image_get_aspect(image: Option<&Image>) -> (f32, f32) {
    match image {
        Some(image) => (1.0, image.aspy / image.aspx),
        None => (1.0, 1.0),
    }
}

/// Size from the cached buffer for the user, else fallback.
pub fn bke_image_get_size(image: &Image, iuser: Option<&ImageUser>) -> (i32, i32) {
    let key = image_get_cache_key(image, iuser);
    if let Some(Some(buf)) = image.cache.get(&key) {
        if buf.x > 0 && buf.y > 0 {
            return (buf.x, buf.y);
        }
    }
    (IMG_SIZE_FALLBACK, IMG_SIZE_FALLBACK)
}

pub fn image_get_cache_key(image: &Image, iuser: Option<&ImageUser>) -> ImageCacheKey {
    let default_user = ImageUser::default();
    let user = iuser.unwrap_or(&default_user);
    ImageCacheKey {
        udim_type: 0,
        frame: if bke_image_is_animated(image) { user.framenr } else { 0 },
        tile_number: tile_number_from_iuser(image, iuser),
        view: if bke_image_is_multiview(image) { user.view as i32 } else { IMA_NO_VIEW },
        multi_index: if bke_image_is_multilayer(image) {
            user.multi_index as i32
        } else {
            IMA_NO_INDEX
        },
    }
}

// ------------------------------------------------------------ image user

pub fn bke_imageuser_default() -> ImageUser {
    ImageUser { frames: 100, sfra: 1, ..ImageUser::default() }
}

pub fn bke_image_init_imageuser(user: &mut ImageUser) {
    user.layer = 0;
    user.pass = 0;
    user.view = 0;
}

pub fn bke_image_user_match(a: &ImageUser, b: &ImageUser) -> bool {
    a.frames == b.frames
        && a.offset == b.offset
        && a.sfra == b.sfra
        && a.cycl == b.cycl
        && a.multi_index == b.multi_index
        && a.view == b.view
        && a.layer == b.layer
        && a.pass == b.pass
        && a.tile == b.tile
}

/// Sequence/movie frame for a scene frame; also reports in-range.
pub fn bke_image_user_frame_get(iuser: &ImageUser, cfra_in: i32) -> (i32, bool) {
    let len = iuser.frames;
    if len == 0 {
        return (0, false);
    }
    let mut in_range = false;
    let mut cfra = cfra_in - iuser.sfra + 1;
    if iuser.cycl != 0 {
        cfra %= len;
        if cfra < 0 {
            cfra += len;
        }
        if cfra == 0 {
            cfra = len;
        }
        in_range = true;
    }
    if cfra < 0 {
        cfra = 0;
    } else if cfra > len {
        cfra = len;
    } else {
        in_range = true;
    }
    let mut framenr = cfra.min(iuser.frames);
    if iuser.cycl != 0 {
        framenr %= len;
        while framenr < 0 {
            framenr += len;
        }
        if framenr == 0 {
            framenr = len;
        }
    }
    framenr += iuser.offset;
    (framenr, in_range)
}

pub fn bke_image_user_frame_calc(image: &Image, iuser: &mut ImageUser, cfra: i32) {
    if bke_image_is_animated(image) {
        let (framenr, in_range) = bke_image_user_frame_get(iuser, cfra);
        if in_range {
            iuser.flag |= IMA_USER_FRAME_IN_RANGE;
        } else {
            iuser.flag &= !IMA_USER_FRAME_IN_RANGE;
        }
        iuser.framenr = framenr;
    } else {
        iuser.framenr = 0;
        iuser.flag |= IMA_USER_FRAME_IN_RANGE;
    }
    iuser.flag &= !IMA_NEED_FRAME_RECALC;
}

pub fn bke_image_multiview_index(image: &Image, iuser: &mut ImageUser) {
    let is_stereo = bke_image_is_stereo(image) && iuser.flag & IMA_SHOW_STEREO != 0;
    if is_stereo {
        iuser.multi_index = iuser.multiview_eye as i16;
    } else if iuser.view < 0 || iuser.view as usize >= image.views.len() {
        iuser.multi_index = 0;
        iuser.view = 0;
    } else {
        iuser.multi_index = iuser.view;
    }
}

/// Effective view index, clamped to existing views.
pub fn image_effective_view(image: &Image, iuser: Option<&ImageUser>) -> i32 {
    let view = iuser.map(|u| u.view as i32).unwrap_or(0);
    if view < 0 || view as usize >= image.views.len() {
        0
    } else {
        view
    }
}

/// Sequence path decode: split head/tail around the trailing frame
/// number; returns (head, tail, numlen, frame).
pub fn path_sequence_decode(filepath: &str) -> (String, String, usize, i32) {
    let comp_start = filepath.rfind(['/', '\\']).map(|i| i + 1).unwrap_or(0);
    let comp = &filepath[comp_start..];
    let ext_start = comp.rfind('.').map(|i| comp_start + i).unwrap_or(filepath.len());
    let stem = &filepath[..ext_start];
    let digits_start = stem
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_ascii_digit())
        .last()
        .map(|(i, _)| i)
        .unwrap_or(stem.len());
    let numlen = stem.len() - digits_start;
    let frame = if numlen > 0 {
        stem[digits_start..].parse::<i32>().unwrap_or(0)
    } else {
        0
    };
    (
        filepath[..digits_start].to_string(),
        filepath[ext_start..].to_string(),
        numlen,
        frame,
    )
}

pub fn path_sequence_encode(head: &str, tail: &str, numlen: usize, frame: i32) -> String {
    if numlen == 0 {
        format!("{}{}", head, tail)
    } else {
        format!("{}{:0width$}{}", head, frame, tail, width = numlen)
    }
}

pub fn bke_image_sequence_guess_offset(image: &Image) -> i32 {
    path_sequence_decode(&image.filepath).3
}

/// Resolve the file path for a user: multiview filepath, sequence frame
/// or UDIM tile substitution. (`//` absolutizing is the caller's step.)
pub fn bke_image_user_file_path(
    image: &Image,
    iuser: Option<&ImageUser>,
    resolve_udim: bool,
    resolve_multiview: bool,
) -> String {
    let mut filepath = image.filepath.clone();
    if resolve_multiview && bke_image_is_multiview(image) {
        if let Some(user) = iuser {
            if let Some(view) = image.views.get(user.view.max(0) as usize) {
                if !view.filepath.is_empty() {
                    filepath = view.filepath.clone();
                }
            }
        }
    }
    match image.source {
        IMA_SRC_SEQUENCE => {
            let index = iuser.map(|u| u.framenr).unwrap_or(image.lastframe);
            let (head, tail, numlen, _) = path_sequence_decode(&filepath);
            filepath = path_sequence_encode(&head, &tail, numlen, index);
        }
        IMA_SRC_TILED if resolve_udim => {
            if let Some((pattern, format)) = bke_image_get_tile_strformat(&filepath) {
                let index = tile_number_from_iuser(image, iuser);
                filepath =
                    bke_image_set_filepath_from_tile_number(&pattern, format, index);
            }
        }
        _ => {}
    }
    filepath
}

// -------------------------------------------------------- generated fill

/// Fill a generated tile buffer: blank color, UV grid, or color grid.
pub fn image_buf_fill(tile: &ImageTile) -> ImBuf {
    let x = tile.gen_x.max(1);
    let y = tile.gen_y.max(1);
    let float = tile.gen_flag & IMA_GEN_FLOAT != 0;
    let mut buf = if float { ImBuf::new_float(x, y, 4) } else { ImBuf::new_byte(x, y, 4) };
    let color = tile.gen_color;
    for py in 0..y {
        for px in 0..x {
            let rgba = match tile.gen_type {
                IMA_GENTYPE_GRID | IMA_GENTYPE_GRID_COLOR => {
                    // 8x8 checker with colored axes, in the spirit of the
                    // upstream UV test pattern.
                    let cell = 32.max(1);
                    let checker = ((px / cell) + (py / cell)) % 2 == 0;
                    let base = if checker { 0.8 } else { 0.2 };
                    if tile.gen_type == IMA_GENTYPE_GRID_COLOR {
                        [px as f32 / x as f32, py as f32 / y as f32, base, 1.0]
                    } else {
                        [base, base, base, 1.0]
                    }
                }
                _ => color,
            };
            let idx = ((py * x + px) * 4) as usize;
            if let Some(pixels) = &mut buf.float_pixels {
                pixels[idx..idx + 4].copy_from_slice(&rgba);
            }
            if let Some(pixels) = &mut buf.byte_pixels {
                for (i, c) in rgba.iter().enumerate() {
                    pixels[idx + i] = (c.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
    }
    buf
}

/// `BKE_image_add_generated` essentials.
pub fn bke_image_add_generated(
    name: &str,
    width: i32,
    height: i32,
    gen_type: i8,
    gen_flag: i8,
    color: [f32; 4],
) -> Image {
    let mut image = Image::new(name, IMA_SRC_GENERATED, IMA_TYPE_IMAGE);
    if let Some(tile) = image.tiles.first_mut() {
        tile.gen_x = width;
        tile.gen_y = height;
        tile.gen_type = gen_type;
        tile.gen_flag = gen_flag;
        tile.gen_color = color;
    }
    let key = image_get_cache_key(&image, None);
    let buf = image_buf_fill(&image.tiles[0].clone());
    imagecache_put(&mut image, key, Some(buf), 0);
    image
}

/// Fill (or refill) one tile's buffer.
pub fn bke_image_fill_tile(image: &mut Image, tile_number: i32) -> bool {
    if image.source != IMA_SRC_TILED {
        return false;
    }
    let Some(tile) = image.tiles.iter().find(|t| t.tile_number == tile_number).cloned()
    else {
        return false;
    };
    let key = ImageCacheKey {
        udim_type: 0,
        frame: 0,
        tile_number,
        view: if bke_image_is_multiview(image) { 0 } else { IMA_NO_VIEW },
        multi_index: if bke_image_is_multilayer(image) { 0 } else { IMA_NO_INDEX },
    };
    imagecache_put(image, key, Some(image_buf_fill(&tile)), 0);
    true
}

/// Scale the cached buffer (nearest-neighbour stand-in for box filter).
pub fn bke_image_scale(image: &mut Image, width: i32, height: i32, iuser: Option<&ImageUser>) -> bool {
    let key = image_get_cache_key(image, iuser);
    let Some(Some(old)) = image.cache.get(&key).cloned() else {
        return false;
    };
    let mut buf = if old.float_pixels.is_some() {
        ImBuf::new_float(width, height, old.channels)
    } else {
        ImBuf::new_byte(width, height, old.channels)
    };
    buf.filepath = old.filepath.clone();
    buf.ftype = old.ftype;
    let ch = old.channels.max(1) as usize;
    for py in 0..height.max(0) {
        for px in 0..width.max(0) {
            let sx = if width > 0 { px * old.x.max(1) / width } else { 0 };
            let sy = if height > 0 { py * old.y.max(1) / height } else { 0 };
            let src = ((sy * old.x + sx) as usize) * ch;
            let dst = ((py * width + px) as usize) * ch;
            if let (Some(sp), Some(dp)) = (&old.byte_pixels, &mut buf.byte_pixels) {
                if src + ch <= sp.len() && dst + ch <= dp.len() {
                    dp[dst..dst + ch].copy_from_slice(&sp[src..src + ch]);
                }
            }
            if let (Some(sp), Some(dp)) = (&old.float_pixels, &mut buf.float_pixels) {
                if src + ch <= sp.len() && dst + ch <= dp.len() {
                    dp[dst..dst + ch].copy_from_slice(&sp[src..src + ch]);
                }
            }
        }
    }
    buf.dirty = true;
    image.cache.insert(key, Some(buf));
    true
}

/// Any non-opaque alpha?
pub fn bke_imbuf_alpha_test(buf: &ImBuf) -> bool {
    if !buf.can_contain_alpha() {
        return false;
    }
    let ch = buf.channels as usize;
    if let Some(pixels) = &buf.byte_pixels {
        return pixels.iter().skip(ch - 1).step_by(ch).any(|&a| a != 255);
    }
    if let Some(pixels) = &buf.float_pixels {
        return pixels.iter().skip(ch - 1).step_by(ch).any(|&a| a != 1.0);
    }
    false
}

// ------------------------------------------------------------------ stamp

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StampData {
    pub file: String,
    pub note: String,
    pub date: String,
    pub marker: String,
    pub time: String,
    pub frame: String,
    pub frame_range: String,
    pub camera: String,
    pub cameralens: String,
    pub scene: String,
    pub strip: String,
    pub rendertime: String,
    pub memory: String,
    pub hostname: String,
    pub custom_fields: Vec<(String, String)>,
}

pub const STAMP_METADATA_FIELDS: &[&str] = &[
    "File", "Note", "Date", "Marker", "Time", "Frame", "FrameRange", "Camera",
    "Lens", "Scene", "Strip", "RenderTime", "Memory", "Hostname",
];

pub fn bke_stamp_is_known_field(field_name: &str) -> bool {
    STAMP_METADATA_FIELDS.contains(&field_name)
}

/// Inputs `stampdata()` reads from the scene/camera/stats.
#[derive(Clone, Debug, Default)]
pub struct StampInputs {
    pub stamp_flags: i32,
    pub blendfile_path: String,
    pub note: String,
    /// (year, month, day, hour, minute, second)
    pub datetime: (i32, u32, u32, u32, u32, u32),
    pub marker: Option<String>,
    pub timecode: String,
    pub frame: i32,
    pub frame_digits: usize,
    pub frame_start: i32,
    pub frame_end: i32,
    pub camera_name: Option<String>,
    pub camera_lens: Option<f32>,
    pub scene_name: String,
    pub strip_name: Option<String>,
    pub render_time: Option<String>,
    pub mem_peak_mb: Option<i32>,
    pub hostname: String,
}

fn prefixed(do_prefix: bool, label: &str, value: &str) -> String {
    if do_prefix {
        format!("{} {}", label, value)
    } else {
        value.to_string()
    }
}

/// `stampdata()`: fill fields whose flag is set (dynamic ones only when
/// `use_dynamic`), optionally with labels.
pub fn stampdata(inputs: &StampInputs, do_prefix: bool, use_dynamic: bool) -> StampData {
    let flags = inputs.stamp_flags;
    let mut data = StampData::default();
    if flags & R_STAMP_FILENAME != 0 {
        let path = if inputs.blendfile_path.is_empty() {
            "<untitled>"
        } else {
            &inputs.blendfile_path
        };
        data.file = prefixed(do_prefix, "File", path);
    }
    if flags & R_STAMP_NOTE != 0 {
        data.note = inputs.note.clone();
    }
    if flags & R_STAMP_DATE != 0 {
        let (y, mo, d, h, mi, s) = inputs.datetime;
        let text = format!("{:04}/{:02}/{:02} {:02}:{:02}:{:02}", y, mo, d, h, mi, s);
        data.date = prefixed(do_prefix, "Date", &text);
    }
    if use_dynamic && flags & R_STAMP_MARKER != 0 {
        data.marker =
            prefixed(do_prefix, "Marker", inputs.marker.as_deref().unwrap_or("<none>"));
    }
    if use_dynamic && flags & R_STAMP_TIME != 0 {
        data.time = prefixed(do_prefix, "Timecode", &inputs.timecode);
    }
    if use_dynamic && flags & R_STAMP_FRAME != 0 {
        let text = format!("{:0width$}", inputs.frame, width = inputs.frame_digits.max(1));
        data.frame = prefixed(do_prefix, "Frame", &text);
    }
    if flags & R_STAMP_FRAME_RANGE != 0 {
        let text = format!("{}:{}", inputs.frame_start, inputs.frame_end);
        data.frame_range = prefixed(do_prefix, "Frame Range", &text);
    }
    if use_dynamic && flags & R_STAMP_CAMERA != 0 {
        data.camera =
            prefixed(do_prefix, "Camera", inputs.camera_name.as_deref().unwrap_or("<none>"));
    }
    if use_dynamic && flags & R_STAMP_CAMERALENS != 0 {
        let text = match inputs.camera_lens {
            Some(lens) => format!("{:.2}", lens),
            None => "<none>".to_string(),
        };
        data.cameralens = prefixed(do_prefix, "Lens", &text);
    }
    if flags & R_STAMP_SCENE != 0 {
        data.scene = prefixed(do_prefix, "Scene", &inputs.scene_name);
    }
    if use_dynamic && flags & R_STAMP_SEQSTRIP != 0 {
        data.strip =
            prefixed(do_prefix, "Strip", inputs.strip_name.as_deref().unwrap_or("<none>"));
    }
    if use_dynamic && flags & R_STAMP_RENDERTIME != 0 {
        if let Some(text) = &inputs.render_time {
            data.rendertime = prefixed(do_prefix, "RenderTime", text);
        }
    }
    if use_dynamic && flags & R_STAMP_MEMORY != 0 {
        if let Some(mb) = inputs.mem_peak_mb {
            let text = format!("{}M", mb);
            data.memory = prefixed(do_prefix, "Peak Memory", &text);
        }
    }
    if flags & R_STAMP_HOSTNAME != 0 {
        data.hostname = prefixed(do_prefix, "Hostname", &inputs.hostname);
    }
    data
}

/// `stampdata_from_template`: re-apply flags/prefixes to stored values.
pub fn stampdata_from_template(
    template: &StampData,
    stamp_flags: i32,
    do_prefix: bool,
) -> StampData {
    let mut data = StampData::default();
    let mut set = |dst: &mut String, flag: i32, label: &str, value: &str| {
        if stamp_flags & flag != 0 {
            *dst = prefixed(do_prefix, label, value);
        }
    };
    set(&mut data.file, R_STAMP_FILENAME, "File", &template.file);
    if stamp_flags & R_STAMP_NOTE != 0 {
        data.note = template.note.clone();
    }
    set(&mut data.date, R_STAMP_DATE, "Date", &template.date);
    set(&mut data.marker, R_STAMP_MARKER, "Marker", &template.marker);
    set(&mut data.time, R_STAMP_TIME, "Timecode", &template.time);
    set(&mut data.frame, R_STAMP_FRAME, "Frame", &template.frame);
    set(&mut data.frame_range, R_STAMP_FRAME_RANGE, "Frame Range", &template.frame_range);
    set(&mut data.camera, R_STAMP_CAMERA, "Camera", &template.camera);
    set(&mut data.cameralens, R_STAMP_CAMERALENS, "Lens", &template.cameralens);
    set(&mut data.scene, R_STAMP_SCENE, "Scene", &template.scene);
    set(&mut data.strip, R_STAMP_SEQSTRIP, "Strip", &template.strip);
    set(&mut data.rendertime, R_STAMP_RENDERTIME, "RenderTime", &template.rendertime);
    set(&mut data.memory, R_STAMP_MEMORY, "Peak Memory", &template.memory);
    set(&mut data.hostname, R_STAMP_HOSTNAME, "Hostname", &template.hostname);
    data.custom_fields = template.custom_fields.clone();
    data
}

/// `BKE_stamp_info_callback`: known fields in order, then custom fields;
/// empty values skipped unless `noskip`.
pub fn bke_stamp_info_callback(
    data: &StampData,
    noskip: bool,
    mut callback: impl FnMut(&str, &str),
) {
    let fields: [(&str, &str); 14] = [
        ("File", &data.file),
        ("Note", &data.note),
        ("Date", &data.date),
        ("Marker", &data.marker),
        ("Time", &data.time),
        ("Frame", &data.frame),
        ("FrameRange", &data.frame_range),
        ("Camera", &data.camera),
        ("Lens", &data.cameralens),
        ("Scene", &data.scene),
        ("Strip", &data.strip),
        ("RenderTime", &data.rendertime),
        ("Memory", &data.memory),
        ("Hostname", &data.hostname),
    ];
    for (key, value) in fields {
        if noskip || !value.is_empty() {
            callback(key, value);
        }
    }
    for (key, value) in &data.custom_fields {
        if noskip || !value.is_empty() {
            callback(key, value);
        }
    }
}

/// `BKE_render_result_stamp_data`: append a custom field.
pub fn stamp_data_add_custom(data: &mut StampData, key: &str, value: &str) {
    data.custom_fields.push((key.to_string(), value.to_string()));
}

/// Copy stamp fields into buffer metadata (`BKE_imbuf_stamp_info`).
pub fn bke_imbuf_stamp_info(data: &StampData, buf: &mut ImBuf) {
    bke_stamp_info_callback(data, false, |key, value| {
        match buf.metadata.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value.to_string(),
            None => buf.metadata.push((key.to_string(), value.to_string())),
        }
    });
}

/// Read stamp fields back from buffer metadata; unknown metadata keys
/// become custom fields (`BKE_stamp_info_from_imbuf`).
pub fn bke_stamp_info_from_imbuf(buf: &ImBuf) -> StampData {
    let mut data = StampData::default();
    for (key, value) in &buf.metadata {
        match key.as_str() {
            "File" => data.file = value.clone(),
            "Note" => data.note = value.clone(),
            "Date" => data.date = value.clone(),
            "Marker" => data.marker = value.clone(),
            "Time" => data.time = value.clone(),
            "Frame" => data.frame = value.clone(),
            "FrameRange" => data.frame_range = value.clone(),
            "Camera" => data.camera = value.clone(),
            "Lens" => data.cameralens = value.clone(),
            "Scene" => data.scene = value.clone(),
            "Strip" => data.strip = value.clone(),
            "RenderTime" => data.rendertime = value.clone(),
            "Memory" => data.memory = value.clone(),
            "Hostname" => data.hostname = value.clone(),
            _ => data.custom_fields.push((key.clone(), value.clone())),
        }
    }
    data
}

// ------------------------------------------------------------ render slots

pub fn bke_image_add_renderslot(image: &mut Image, name: Option<&str>) -> usize {
    let slot_name = match name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => format!("Slot {}", image.renderslots.len() + 1),
    };
    image.renderslots.push(RenderSlot { name: slot_name, has_render: false });
    image.renderslots.len() - 1
}

/// Remove a slot, fixing current/last indices. Refuses while rendering
/// into the last slot, for the only slot, or out of range. When the
/// last-render slot is removed, `has_scene` mirrors the upstream need
/// for a scene render to swap results with.
pub fn bke_image_remove_renderslot(
    image: &mut Image,
    slot: i32,
    is_rendering: bool,
    has_scene: bool,
) -> bool {
    if slot == image.last_render_slot as i32 && is_rendering {
        return false;
    }
    let num_slots = image.renderslots.len() as i32;
    if slot < 0 || slot >= num_slots || num_slots == 1 {
        return false;
    }
    let current = image.render_slot as i32;
    let last = image.last_render_slot as i32;
    let next_current = if current == slot {
        if slot == num_slots - 1 {
            slot - 1
        } else {
            slot + 1
        }
    } else {
        current
    };
    let mut next_last = last;
    if slot == last {
        next_last = next_current;
        if !has_scene {
            return false;
        }
    }
    image.renderslots.remove(slot as usize);
    let adjust = |index: i32| if index > slot { index - 1 } else { index };
    image.render_slot = adjust(next_current) as i16;
    image.last_render_slot = adjust(next_last) as i16;
    true
}

pub fn bke_image_clear_renderslot(
    image: &mut Image,
    slot: i32,
    is_rendering: bool,
    has_scene_render: bool,
) -> bool {
    if slot == image.last_render_slot as i32 {
        if is_rendering || !has_scene_render {
            return false;
        }
        if let Some(s) = image.renderslots.get_mut(slot as usize) {
            s.has_render = false;
        }
        return true;
    }
    match image.renderslots.get_mut(slot as usize) {
        Some(s) => {
            s.has_render = false;
            true
        }
        None => false,
    }
}

pub fn bke_image_get_renderslot(image: &Image, index: i32) -> Option<&RenderSlot> {
    if index < 0 {
        None
    } else {
        image.renderslots.get(index as usize)
    }
}

// ------------------------------------------------------------------- pool

#[derive(Clone, Debug, Default)]
pub struct ImagePool {
    /// (image name, key) -> buffer; `None` caches a failed load.
    pub items: Vec<(String, ImageCacheKey, Option<ImBuf>)>,
}

impl ImagePool {
    pub fn new() -> Self {
        Self::default()
    }
    fn find(&self, image_name: &str, key: &ImageCacheKey) -> Option<Option<&ImBuf>> {
        self.items
            .iter()
            .find(|(name, k, _)| name == image_name && k == key)
            .map(|(_, _, buf)| buf.as_ref())
    }
    /// Acquire through the pool, loading via `load` on first use.
    pub fn acquire(
        &mut self,
        image: &Image,
        iuser: Option<&ImageUser>,
        load: impl FnOnce(&Image, ImageCacheKey) -> Option<ImBuf>,
    ) -> Option<&ImBuf> {
        let key = image_get_cache_key(image, iuser);
        if self.find(&image.name, &key).is_none() {
            let buf = load(image, key);
            self.items.push((image.name.clone(), key, buf));
        }
        self.find(&image.name, &key).flatten()
    }
}

// ------------------------------------------------------- texture cache tx

/// Cycles `.tx` cache filename: `<basename>.<digits>-<32 upper hex>.tx`.
pub fn is_texture_cache_filename(relname: &str, source_basename: &str) -> bool {
    let Some(rest) = relname.strip_suffix(".tx") else { return false };
    let Some(rest) = rest.strip_prefix(source_basename) else { return false };
    let Some(rest) = rest.strip_prefix('.') else { return false };
    let dash = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    if dash == 0 || rest.as_bytes().get(dash) != Some(&b'-') {
        return false;
    }
    let hex = &rest[dash + 1..];
    hex.len() == 32
        && hex.bytes().all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(&c))
}

/// Directories scanned for `.tx` files, in order: default `blender_tx`
/// next to the source, then the user cache dir if different.
pub fn texture_cache_dirs(source_filepath_abs: &str, texture_cache_dir: &str) -> Vec<String> {
    let (source_dir, _) = split_dir_file(source_filepath_abs);
    let mut dirs = vec![join_path(&source_dir, "blender_tx")];
    if !texture_cache_dir.is_empty() {
        let user_dir = if texture_cache_dir.starts_with('/') {
            texture_cache_dir.to_string()
        } else {
            join_path(&source_dir, texture_cache_dir)
        };
        let user_dir = normalize_path(&user_dir);
        if user_dir != dirs[0] {
            dirs.push(user_dir);
        }
    }
    dirs
}

/// `BKE_image_texture_cache_filepaths_foreach` over directory listings
/// supplied by the caller: (dir, entry names) pairs.
pub fn bke_image_texture_cache_filepaths_foreach(
    source_filepath_abs: &str,
    texture_cache_dir: &str,
    listings: &[(String, Vec<String>)],
    mut callback: impl FnMut(&str),
) {
    let (_, basename) = split_dir_file(source_filepath_abs);
    if basename.is_empty() {
        return;
    }
    for dir in texture_cache_dirs(source_filepath_abs, texture_cache_dir) {
        if let Some((_, names)) = listings.iter().find(|(d, _)| *d == dir) {
            for name in names {
                if is_texture_cache_filename(name, &basename) {
                    let path = join_path(&dir, name);
                    if path != source_filepath_abs {
                        callback(&path);
                    }
                }
            }
        }
    }
}

fn split_dir_file(path: &str) -> (String, String) {
    match path.rfind('/') {
        Some(sep) => (path[..sep].to_string(), path[sep + 1..].to_string()),
        None => (String::new(), path.to_string()),
    }
}

fn join_path(dir: &str, file: &str) -> String {
    if dir.is_empty() {
        file.to_string()
    } else {
        format!("{}/{}", dir.trim_end_matches('/'), file)
    }
}

fn normalize_path(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {
                if parts.is_empty() && path.starts_with('/') {
                    parts.push("");
                }
            }
            ".." => {
                if parts.len() > 1 {
                    parts.pop();
                }
            }
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    if joined.is_empty() && path.starts_with('/') {
        "/".to_string()
    } else {
        joined
    }
}

/// Signal handling for the in-memory model (`BKE_image_signal` subset).
pub fn bke_image_signal(image: &mut Image, signal: i32) {
    match signal {
        IMA_SIGNAL_FREE | IMA_SIGNAL_RELOAD | IMA_SIGNAL_SRC_CHANGE => {
            bke_image_free_buffers(image);
        }
        IMA_SIGNAL_COLORMANAGE => {
            bke_image_alpha_mode_from_extension(image);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiled() -> Image {
        let mut image = Image::new("IMTiles", IMA_SRC_TILED, IMA_TYPE_IMAGE);
        bke_image_add_tile(&mut image, 1011, None);
        bke_image_add_tile(&mut image, 1002, Some("second"));
        image
    }

    #[test]
    fn tile_lookup_and_labels() {
        let image = tiled();
        assert_eq!(
            image.tiles.iter().map(|t| t.tile_number).collect::<Vec<_>>(),
            vec![1001, 1002, 1011]
        );
        assert_eq!(bke_image_get_tile(&image, 0).unwrap().tile_number, 1001);
        assert_eq!(bke_image_get_tile(&image, 1003), None);
        assert_eq!(
            bke_image_get_tile_label(&image, bke_image_get_tile(&image, 1002)),
            "second"
        );
        assert_eq!(
            bke_image_get_tile_label(&image, bke_image_get_tile(&image, 1011)),
            "1011"
        );
        // Duplicate and out-of-range adds fail.
        let mut image = image;
        assert_eq!(bke_image_add_tile(&mut image, 1002, None), None);
        assert_eq!(bke_image_add_tile(&mut image, 999, None), None);
        assert_eq!(bke_image_add_tile(&mut image, 2001, None), None);
    }

    #[test]
    fn tile_from_pos_and_uv() {
        let image = tiled();
        let (tile, local, ofs) = bke_image_get_tile_from_pos(&image, [0.25, 1.5]);
        assert_eq!(tile, 1011);
        assert_eq!(local, [0.25, 0.5]);
        assert_eq!(ofs, [0.0, 1.0]);
        // Missing tile and out-of-range UV.
        assert_eq!(bke_image_get_tile_from_pos(&image, [5.5, 0.5]).0, 0);
        assert_eq!(bke_image_get_tile_from_pos(&image, [-0.5, 0.5]).0, 0);
        assert_eq!(bke_image_get_tile_from_pos(&image, [10.0, 0.5]).0, 0);
        assert_eq!(bke_image_get_tile_uv(&image, 1011), [0.0, 1.0]);
        assert_eq!(bke_image_get_tile_uv(&image, 1002), [1.0, 0.0]);
    }

    #[test]
    fn nearest_tile() {
        let image = tiled();
        // Outside all tiles: closest is 1011 (above) vs 1002 (right).
        let (tile, offset) = bke_image_find_nearest_tile_with_offset(&image, [0.5, 3.0]);
        assert_eq!(tile, 1011);
        assert_eq!(offset, [0.0, 1.0]);
        let (tile, _) = bke_image_find_nearest_tile_with_offset(&image, [5.0, 0.5]);
        assert_eq!(tile, 1002);
        // Non-tiled image.
        let plain = Image::new("IMPlain", IMA_SRC_FILE, IMA_TYPE_IMAGE);
        assert_eq!(bke_image_find_nearest_tile(&plain, [0.5, 0.5]), -1);
    }

    #[test]
    fn tile_token_paths() {
        assert!(bke_image_is_filename_tokenized("/tex/wood.<UDIM>.png"));
        assert!(!bke_image_is_filename_tokenized("/tex/wood.1001.png"));
        assert_eq!(
            bke_image_ensure_tile_token("/tex/wood.1001.png"),
            "/tex/wood.<UDIM>.png"
        );
        assert_eq!(
            bke_image_ensure_tile_token("/tex/wood_u1_v2.png"),
            "/tex/wood_<UVTILE>.png"
        );
        assert_eq!(
            bke_image_ensure_tile_token("/tex/wood.png"),
            "/tex/wood.png"
        );
        let (pattern, format) = bke_image_get_tile_strformat("wood.<UDIM>.png").unwrap();
        assert_eq!(pattern, "wood.%d.png");
        assert_eq!(
            bke_image_get_tile_number_from_filepath("wood.1011.png", &pattern, format),
            Some(1011)
        );
        assert_eq!(
            bke_image_set_filepath_from_tile_number(&pattern, format, 1002),
            "wood.1002.png"
        );
        let (pattern, format) =
            bke_image_get_tile_strformat("wood_<UVTILE>.png").unwrap();
        assert_eq!(
            bke_image_get_tile_number_from_filepath("wood_u2_v3.png", &pattern, format),
            Some(1022)
        );
        assert_eq!(
            bke_image_set_filepath_from_tile_number(&pattern, format, 1022),
            "wood_u2_v3.png"
        );
    }

    #[test]
    fn tile_info_from_names() {
        let (path, tiles, start, range) = image_get_tile_info_from_names(
            "/tex/wood.1001.png",
            &["wood.1001.png", "wood.1002.png", "wood.1011.png", "other.png"],
        )
        .unwrap();
        assert_eq!(path, "/tex/wood.<UDIM>.png");
        assert_eq!(tiles, vec![1001, 1002, 1011]);
        assert_eq!((start, range), (1001, 11));
    }

    #[test]
    fn user_frame_calc() {
        let mut image = Image::new("IMSeq", IMA_SRC_SEQUENCE, IMA_TYPE_IMAGE);
        image.filepath = "/seq/frame_0001.png".into();
        let mut user = bke_imageuser_default();
        user.frames = 10;
        user.sfra = 1;
        bke_image_user_frame_calc(&image, &mut user, 5);
        assert_eq!(user.framenr, 5);
        assert_ne!(user.flag & IMA_USER_FRAME_IN_RANGE, 0);
        bke_image_user_frame_calc(&image, &mut user, 50);
        assert_eq!(user.framenr, 10);
        assert_eq!(user.flag & IMA_USER_FRAME_IN_RANGE, 0);
        // Cyclic wraps.
        user.cycl = 1;
        bke_image_user_frame_calc(&image, &mut user, 11);
        assert_eq!(user.framenr, 1);
        bke_image_user_frame_calc(&image, &mut user, 0);
        assert_eq!(user.framenr, 10);
        // Offset applies after wrapping.
        user.offset = 100;
        bke_image_user_frame_calc(&image, &mut user, 11);
        assert_eq!(user.framenr, 101);
        // Still image: fixed frame 0, always in range.
        let still = Image::new("IMStill", IMA_SRC_FILE, IMA_TYPE_IMAGE);
        bke_image_user_frame_calc(&still, &mut user, 42);
        assert_eq!(user.framenr, 0);
        assert_ne!(user.flag & IMA_USER_FRAME_IN_RANGE, 0);
    }

    #[test]
    fn user_file_path() {
        let mut image = Image::new("IMSeq", IMA_SRC_SEQUENCE, IMA_TYPE_IMAGE);
        image.filepath = "/seq/frame_0001.png".into();
        let mut user = bke_imageuser_default();
        user.framenr = 42;
        assert_eq!(
            bke_image_user_file_path(&image, Some(&user), true, true),
            "/seq/frame_0042.png"
        );
        assert_eq!(bke_image_sequence_guess_offset(&image), 1);

        let mut image = tiled();
        image.filepath = "/tex/wood.<UDIM>.png".into();
        user.tile = 1011;
        assert_eq!(
            bke_image_user_file_path(&image, Some(&user), true, true),
            "/tex/wood.1011.png"
        );
    }

    #[test]
    fn alpha_mode_and_predicates() {
        assert_eq!(bke_image_alpha_mode_from_extension_ex("a.exr"), IMA_ALPHA_PREMUL);
        assert_eq!(bke_image_alpha_mode_from_extension_ex("a.PNG"), IMA_ALPHA_STRAIGHT);
        let mut image = Image::new("IMViews", IMA_SRC_FILE, IMA_TYPE_IMAGE);
        assert!(!bke_image_is_multiview(&image));
        image.views = vec![
            ImageView { name: "left".into(), filepath: "l.png".into() },
            ImageView { name: "right".into(), filepath: "r.png".into() },
        ];
        assert!(bke_image_is_multiview(&image));
        assert!(bke_image_is_stereo(&image));
        assert!(bke_image_source_is_file(&image));
        assert!(!bke_image_is_animated(&image));
    }

    #[test]
    fn generated_and_scale() {
        let mut image = bke_image_add_generated(
            "IMGen", 4, 4, IMA_GENTYPE_BLANK, 0, [1.0, 0.0, 0.0, 1.0],
        );
        assert_eq!(bke_image_get_size(&image, None), (4, 4));
        let key = image_get_cache_key(&image, None);
        let buf = image.cache.get(&key).unwrap().as_ref().unwrap();
        assert_eq!(&buf.byte_pixels.as_ref().unwrap()[..4], &[255, 0, 0, 255]);
        assert!(!bke_imbuf_alpha_test(buf));
        assert!(bke_image_scale(&mut image, 2, 2, None));
        assert_eq!(bke_image_get_size(&image, None), (2, 2));
        assert!(bke_image_is_dirty(&image));
    }

    #[test]
    fn stamp_roundtrip() {
        let inputs = StampInputs {
            stamp_flags: R_STAMP_ALL,
            blendfile_path: "/tmp/test.blend".into(),
            note: "hello".into(),
            datetime: (2026, 12, 15, 10, 30, 5),
            marker: None,
            timecode: "00:00:01:00".into(),
            frame: 42,
            frame_digits: 4,
            frame_start: 1,
            frame_end: 250,
            camera_name: Some("Camera".into()),
            camera_lens: Some(50.0),
            scene_name: "Scene".into(),
            strip_name: None,
            render_time: Some("00:01.23".into()),
            mem_peak_mb: Some(512),
            hostname: "host".into(),
        };
        let data = stampdata(&inputs, true, true);
        assert_eq!(data.file, "File /tmp/test.blend");
        assert_eq!(data.date, "Date 2026/12/15 10:30:05");
        assert_eq!(data.frame, "Frame 0042");
        assert_eq!(data.frame_range, "Frame Range 1:250");
        assert_eq!(data.cameralens, "Lens 50.00");
        assert_eq!(data.memory, "Peak Memory 512M");
        assert!(bke_stamp_is_known_field("FrameRange"));
        assert!(!bke_stamp_is_known_field("Bogus"));

        let mut buf = ImBuf::new_byte(1, 1, 4);
        let mut data = data;
        stamp_data_add_custom(&mut data, "Engine", "Cycles");
        bke_imbuf_stamp_info(&data, &mut buf);
        let back = bke_stamp_info_from_imbuf(&buf);
        assert_eq!(back.file, data.file);
        assert_eq!(back.custom_fields, vec![("Engine".into(), "Cycles".into())]);
    }

    #[test]
    fn render_slots() {
        let mut image = Image::new("IMViewer", IMA_SRC_VIEWER, IMA_TYPE_R_RESULT);
        assert_eq!(image.renderslots.len(), 1);
        assert_eq!(bke_image_add_renderslot(&mut image, None), 1);
        assert_eq!(image.renderslots[1].name, "Slot 2");
        bke_image_add_renderslot(&mut image, Some("Alt"));
        image.render_slot = 2;
        image.last_render_slot = 0;
        assert!(bke_image_remove_renderslot(&mut image, 2, false, true));
        assert_eq!(image.render_slot, 1);
        assert_eq!(image.renderslots.len(), 2);
        // Only slot cannot be removed; rendering into last blocks removal.
        assert!(!bke_image_remove_renderslot(&mut image, 0, true, true));
        assert!(bke_image_remove_renderslot(&mut image, 1, false, true));
        assert!(!bke_image_remove_renderslot(&mut image, 0, false, true));
    }

    #[test]
    fn pool_caches_failures() {
        let image = Image::new("IMPool", IMA_SRC_FILE, IMA_TYPE_IMAGE);
        let mut pool = ImagePool::new();
        let mut loads = 0;
        for _ in 0..2 {
            let buf = pool.acquire(&image, None, |_, _| {
                loads += 1;
                None
            });
            assert!(buf.is_none());
        }
        assert_eq!(loads, 1);
    }

    #[test]
    fn texture_cache_names() {
        let hex = "0123456789ABCDEF0123456789ABCDEF";
        assert!(is_texture_cache_filename(
            &format!("wood.png.123-{}.tx", hex),
            "wood.png"
        ));
        assert!(!is_texture_cache_filename("wood.png.tx", "wood.png"));
        assert!(!is_texture_cache_filename(
            &format!("wood.png.123-{}.tx", hex.to_lowercase()),
            "wood.png"
        ));
        let dirs = texture_cache_dirs("/tex/wood.png", "cache");
        assert_eq!(dirs, vec!["/tex/blender_tx".to_string(), "/tex/cache".to_string()]);
        let mut found = Vec::new();
        bke_image_texture_cache_filepaths_foreach(
            "/tex/wood.png",
            "",
            &[(
                "/tex/blender_tx".to_string(),
                vec![format!("wood.png.1-{}.tx", hex), "junk.tx".to_string()],
            )],
            |p| found.push(p.to_string()),
        );
        assert_eq!(found.len(), 1);
    }
}
