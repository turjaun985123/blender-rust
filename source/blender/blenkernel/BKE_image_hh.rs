//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_image.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Image data-block operations: buffers, tiles/UDIM, image users, packing, stamps and render slots.
//! Omissions: ImBuf/MovieReader/OCIO and file IO; buffers are dimensions+flags, paths and tile math are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_image.hh";
pub const ORIGINAL_LINES: u32 = 634;
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;

pub const IMA_MAX_SPACE: usize = 64;
pub const IMA_UDIM_MAX: i32 = 2000;
pub const IMA_SIGNAL_RELOAD: i32 = 0;
pub const IMA_SIGNAL_FREE: i32 = 1;
pub const IMA_SIGNAL_SRC_CHANGE: i32 = 5;
pub const IMA_SIGNAL_USER_NEW_IMAGE: i32 = 6;
pub const IMA_SIGNAL_COLORMANAGE: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageSource { File, Generated, Movie, Sequence, Viewer, Tiled }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBuf {
    pub width: i32, pub height: i32, pub channels: i32,
    pub is_float: bool, pub has_alpha: bool, pub dirty: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageTile { pub tile_number: i32, pub label: String }
#[derive(Clone, Debug, Default)]
pub struct ImageRuntime {
    pub gpu_texture_dirty: bool,
    pub last_frame: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Image {
    pub name: String,
    pub filepath: String,
    pub source: ImageSource,
    pub alpha_mode: i8,
    pub buffers: HashMap<String, ImBuf>,
    pub tiles: Vec<ImageTile>,
    pub packed: bool,
    pub render_slots: Vec<String>,
    pub active_slot: usize,
    pub is_multilayer: bool,
    pub views: Vec<String>,
    pub frame_duration: i32,
    pub runtime: ImageRuntime,
}
impl Default for ImageSource {
    fn default() -> Self { Self::File }
}
impl Image {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), frame_duration: 1, ..Self::default() }
    }
    pub fn first_ibuf(&self) -> Option<&ImBuf> { self.buffers.values().next() }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImageUser {
    pub frame_current: i32,
    pub frame_offset: i32,
    pub frame_duration: i32,
    pub frame_start: i32,
    pub use_cyclic: bool,
    pub tile: i32,
    pub pass: i32,
    pub layer: i32,
    pub view: i32,
}
pub fn bke_imageuser_default(iuser: &mut ImageUser) {
    *iuser = ImageUser { frame_duration: 1, frame_start: 1, tile: 1001, ..ImageUser::default() };
}
pub fn bke_image_init_imageuser(image: &Image, iuser: &mut ImageUser) {
    bke_imageuser_default(iuser);
    iuser.frame_duration = image.frame_duration.max(1);
}
/// Frame within the sequence for a scene frame, honouring offset/cyclic.
pub fn bke_image_user_frame_get(iuser: &ImageUser, cfra: i32) -> (i32, bool) {
    let duration = iuser.frame_duration.max(1);
    let mut frame = cfra - iuser.frame_start + iuser.frame_offset;
    let in_range = (0..duration).contains(&frame);
    if iuser.use_cyclic {
        frame = frame.rem_euclid(duration);
    } else {
        frame = frame.clamp(0, duration - 1);
    }
    (iuser.frame_start + frame, in_range)
}
pub fn bke_image_user_frame_calc(image: &Image, iuser: &mut ImageUser, cfra: i32) {
    iuser.frame_duration = image.frame_duration.max(1);
    iuser.frame_current = bke_image_user_frame_get(iuser, cfra).0;
}
pub fn bke_image_user_match(a: &ImageUser, b: &ImageUser) -> bool { a == b }

pub fn bke_image_has_ibuf(image: &Image, _iuser: &ImageUser) -> bool {
    !image.buffers.is_empty()
}
pub fn bke_image_acquire_ibuf<'a>(image: &'a Image, _iuser: &ImageUser) -> Option<&'a ImBuf> {
    image.first_ibuf()
}
pub fn bke_image_get_first_ibuf(image: &Image) -> Option<&ImBuf> { image.first_ibuf() }
pub fn bke_image_get_ibuf_with_name<'a>(image: &'a Image, filepath: &str) -> Option<&'a ImBuf> {
    image.buffers.get(filepath)
}
pub fn bke_image_replace_imbuf(image: &mut Image, ibuf: ImBuf) {
    image.buffers.clear();
    image.buffers.insert(image.filepath.clone(), ibuf);
}
pub fn bke_image_free_buffers(image: &mut Image) { image.buffers.clear(); }
pub fn bke_image_free_data(image: &mut Image) {
    image.buffers.clear(); image.tiles.clear(); image.packed = false;
}
pub fn bke_image_free_packedfiles(image: &mut Image) { image.packed = false; }
pub fn bke_image_free_views(image: &mut Image) { image.views.clear(); }
pub fn bke_image_clear_autosave(image: &mut Image) { image.runtime.last_frame = 0; }
pub fn bke_image_signal(image: &mut Image, signal: i32) {
    match signal {
        IMA_SIGNAL_FREE => bke_image_free_buffers(image),
        IMA_SIGNAL_RELOAD | IMA_SIGNAL_SRC_CHANGE => {
            image.buffers.clear();
            image.runtime.gpu_texture_dirty = true;
        }
        IMA_SIGNAL_COLORMANAGE => image.runtime.gpu_texture_dirty = true,
        _ => {}
    }
}
pub fn bke_image_add_generated(name: &str, width: i32, height: i32, float_buffer: bool) -> Image {
    let mut image = Image::new(name);
    image.source = ImageSource::Generated;
    image.buffers.insert(String::new(), ImBuf { width, height, channels: 4,
        is_float: float_buffer, has_alpha: true, dirty: false });
    image
}
pub fn bke_image_load(filepath: &str) -> Image {
    let mut image = Image::new(filepath.rsplit('/').next().unwrap_or(filepath));
    image.filepath = filepath.to_string();
    image
}
pub fn bke_image_has_alpha(image: &Image) -> bool {
    image.first_ibuf().map(|b| b.has_alpha).unwrap_or(false)
}
pub fn bke_image_is_float(image: &Image) -> bool {
    image.first_ibuf().map(|b| b.is_float).unwrap_or(false)
}
pub fn bke_image_is_dirty(image: &Image) -> bool {
    image.buffers.values().any(|b| b.dirty)
}
pub fn bke_image_has_packedfile(image: &Image) -> bool { image.packed }
pub fn bke_image_has_filepath(image: &Image) -> bool { !image.filepath.is_empty() }
pub fn bke_image_source_is_file(image: &Image) -> bool { image.source == ImageSource::File }
pub fn bke_image_is_animated(image: &Image) -> bool {
    matches!(image.source, ImageSource::Movie | ImageSource::Sequence)
}
pub fn bke_image_has_anim(image: &Image) -> bool { bke_image_is_animated(image) }
pub fn bke_image_has_multiple_ibufs(image: &Image) -> bool { image.buffers.len() > 1 }
pub fn bke_image_is_multilayer(image: &Image) -> bool { image.is_multilayer }
pub fn bke_image_is_multiview(image: &Image) -> bool { image.views.len() > 1 }
pub fn bke_image_is_stereo(image: &Image) -> bool { image.views.len() == 2 }
pub fn bke_image_get_size(image: &Image, _iuser: &ImageUser) -> (i32, i32) {
    image.first_ibuf().map(|b| (b.width, b.height)).unwrap_or((0, 0))
}
pub fn bke_image_scale(image: &mut Image, width: i32, height: i32) -> bool {
    if width <= 0 || height <= 0 { return false; }
    for buffer in image.buffers.values_mut() {
        buffer.width = width; buffer.height = height; buffer.dirty = true;
    }
    !image.buffers.is_empty()
}
pub fn bke_image_memorypack(image: &mut Image) -> bool {
    if image.buffers.is_empty() { return false; }
    image.packed = true;
    true
}
pub fn bke_image_alpha_mode_from_extension_ex(filepath: &str) -> i8 {
    let lower = filepath.to_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") { 0 } else { 1 }
}

// UDIM tiles.
pub fn bke_image_add_tile(image: &mut Image, tile_number: i32, label: &str) -> Option<usize> {
    if !(1001..=IMA_UDIM_MAX).contains(&tile_number) { return None; }
    if image.tiles.iter().any(|t| t.tile_number == tile_number) { return None; }
    image.tiles.push(ImageTile { tile_number, label: label.to_string() });
    bke_image_sort_tiles(image);
    image.tiles.iter().position(|t| t.tile_number == tile_number)
}
pub fn bke_image_remove_tile(image: &mut Image, tile_number: i32) -> bool {
    let before = image.tiles.len();
    image.tiles.retain(|t| t.tile_number != tile_number);
    image.tiles.len() != before
}
pub fn bke_image_reassign_tile(image: &mut Image, tile_number: i32, new_tile_number: i32) {
    if let Some(tile) = image.tiles.iter_mut().find(|t| t.tile_number == tile_number) {
        tile.tile_number = new_tile_number;
    }
    bke_image_sort_tiles(image);
}
pub fn bke_image_sort_tiles(image: &mut Image) {
    image.tiles.sort_by_key(|t| t.tile_number);
}
pub fn bke_image_get_tile(image: &Image, tile_number: i32) -> Option<&ImageTile> {
    image.tiles.iter().find(|t| t.tile_number == tile_number)
}
pub fn bke_image_get_tile_label(tile: &ImageTile) -> String {
    if tile.label.is_empty() { tile.tile_number.to_string() } else { tile.label.clone() }
}
pub fn bke_image_is_filename_tokenized(filepath: &str) -> bool {
    filepath.contains("<UDIM>") || filepath.contains("<UVTILE>")
}
pub fn bke_image_ensure_tile_token(filepath: &mut String) {
    if bke_image_is_filename_tokenized(filepath) { return; }
    if let Some(dot) = filepath.rfind('.') {
        filepath.insert_str(dot, ".<UDIM>");
    } else {
        filepath.push_str(".<UDIM>");
    }
}
pub fn bke_image_get_tile_number_from_filepath(filepath: &str) -> Option<i32> {
    let digits: String = filepath.chars().rev()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit()).collect::<String>()
        .chars().rev().collect();
    let number: i32 = digits.parse().ok()?;
    if (1001..=IMA_UDIM_MAX).contains(&number) { Some(number) } else { None }
}
pub fn bke_image_set_filepath_from_tile_number(filepath: &str, tile_number: i32) -> String {
    filepath.replace("<UDIM>", &tile_number.to_string())
        .replace("<UVTILE>", &format!("u{}_v{}",
            (tile_number - 1001) % 10 + 1, (tile_number - 1001) / 10 + 1))
}
pub fn bke_image_get_tile_from_pos(image: &Image, uv: [f32; 2]) -> (i32, [f32; 2], [f32; 2]) {
    let x = uv[0].floor() as i32;
    let y = uv[1].floor() as i32;
    let tile_number = 1001 + x + y * 10;
    let found = if bke_image_get_tile(image, tile_number).is_some() { tile_number } else { -1 };
    (found, [uv[0] - x as f32, uv[1] - y as f32], [x as f32, y as f32])
}
pub fn bke_image_get_tile_uv(tile_number: i32) -> [f32; 2] {
    [((tile_number - 1001) % 10) as f32, ((tile_number - 1001) / 10) as f32]
}
pub fn bke_image_find_nearest_tile(image: &Image, co: [f32; 2]) -> i32 {
    image.tiles.iter().min_by(|a, b| {
        let da = tile_distance(a.tile_number, co);
        let db = tile_distance(b.tile_number, co);
        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
    }).map(|t| t.tile_number).unwrap_or(-1)
}
fn tile_distance(tile_number: i32, co: [f32; 2]) -> f32 {
    let uv = bke_image_get_tile_uv(tile_number);
    (uv[0] + 0.5 - co[0]).powi(2) + (uv[1] + 0.5 - co[1]).powi(2)
}

// Checker fill and stamps.
pub fn bke_image_buf_fill_checker(rect: &mut [u8], width: i32, height: i32) {
    for y in 0..height {
        for x in 0..width {
            let value = if (x / 8 + y / 8) % 2 == 0 { 204 } else { 128 };
            let offset = ((y * width + x) * 4) as usize;
            if offset + 4 <= rect.len() {
                rect[offset..offset + 4].copy_from_slice(&[value, value, value, 255]);
            }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StampData { pub fields: HashMap<String, String> }
pub fn bke_stamp_is_known_field(field_name: &str) -> bool {
    matches!(field_name, "Date" | "Time" | "Frame" | "Camera" | "Scene"
        | "RenderTime" | "File" | "Note" | "Marker" | "SequencerStrip")
}
pub fn bke_render_result_stamp_data(stamp: &mut StampData, key: &str, value: &str) {
    stamp.fields.insert(key.to_string(), value.to_string());
}
pub fn bke_stamp_data_copy(stamp: &StampData) -> StampData { stamp.clone() }

// Render slots.
pub fn bke_image_add_renderslot(image: &mut Image, name: &str) -> usize {
    image.render_slots.push(name.to_string());
    image.render_slots.len() - 1
}
pub fn bke_image_remove_renderslot(image: &mut Image, slot: usize) -> bool {
    if slot >= image.render_slots.len() || image.render_slots.len() <= 1 { return false; }
    image.render_slots.remove(slot);
    image.active_slot = image.active_slot.min(image.render_slots.len() - 1);
    true
}
pub fn bke_image_get_renderslot(image: &Image, index: usize) -> Option<&str> {
    image.render_slots.get(index).map(|s| s.as_str())
}
pub fn bke_image_clear_renderslot(image: &mut Image, slot: usize) -> bool {
    if slot >= image.render_slots.len() { return false; }
    image.buffers.clear();
    true
}
pub fn bke_image_sequence_guess_offset(image: &Image) -> i32 {
    bke_image_get_tile_number_from_filepath(&image.filepath).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiles_and_frames() {
        let mut image = bke_image_add_generated("tex", 64, 64, false);
        image.source = ImageSource::Tiled;
        assert!(bke_image_add_tile(&mut image, 1002, "").is_some());
        assert!(bke_image_add_tile(&mut image, 1001, "").is_some());
        assert_eq!(image.tiles[0].tile_number, 1001);
        assert_eq!(bke_image_find_nearest_tile(&image, [1.4, 0.4]), 1002);
        let mut path = "tex.png".to_string();
        bke_image_ensure_tile_token(&mut path);
        assert_eq!(bke_image_set_filepath_from_tile_number(&path, 1002), "tex.1002.png");
        let mut iuser = ImageUser::default();
        bke_image_init_imageuser(&image, &mut iuser);
        iuser.frame_duration = 10; iuser.use_cyclic = true;
        assert_eq!(bke_image_user_frame_get(&iuser, 12).0, 2);
    }
}
