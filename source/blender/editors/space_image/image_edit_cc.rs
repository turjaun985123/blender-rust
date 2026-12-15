//! Space-image state accessors and polls: assigning/syncing the shown
//! image, buffer size/aspect/zoom queries, display-channel mask, slot
//! cycling and the mode polls (paint/mask/UV/cursor).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_image/image_edit.cc";
pub const ORIGINAL_LINES: u32 = 612;
pub const STATUS: &str =
    "written-partial: Main/scene/mesh/material lookups and ImBuf acquisition are stand-in types; notifier/signal side effects returned as flags";

/// DNA `eSpaceImage_Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum Mode {
    View = 0,
    Paint = 1,
    Mask = 2,
    Uv = 3,
}

/// DNA `eImageType` (relevant values).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum ImageType {
    Image = 0,
    Multilayer = 1,
    UvTest = 2,
    RenderResult = 4,
    Composite = 5,
}
impl ImageType {
    pub fn is_render_like(self) -> bool {
        matches!(self, Self::RenderResult | Self::Composite)
    }
}

/// DNA `eSpaceImage_Flag` bits used here.
pub mod flag {
    pub const SI_CLIP_UV: i32 = 1 << 2;
    pub const SI_USE_ALPHA: i32 = 1 << 12;
    pub const SI_SHOW_ALPHA: i32 = 1 << 13;
    pub const SI_SHOW_ZBUF: i32 = 1 << 14;
    pub const SI_SHOW_R: i32 = 1 << 27;
    pub const SI_SHOW_G: i32 = 1 << 28;
    pub const SI_SHOW_B: i32 = 1 << 29;
}

#[derive(Debug, Clone, PartialEq)]
pub struct Image {
    pub name: String,
    pub image_type: ImageType,
    pub size: (i32, i32),
    pub aspx: f32,
    pub aspy: f32,
    pub render_slot: i32,
    pub has_buffer: bool,
    pub packed: bool,
}
impl Default for Image {
    fn default() -> Self {
        Self {
            name: String::new(),
            image_type: ImageType::Image,
            size: (0, 0),
            aspx: 1.0,
            aspy: 1.0,
            render_slot: 0,
            has_buffer: false,
            packed: false,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageUser {
    pub frame: i32,
    pub tile: i32,
    pub layer: i32,
    pub pass: i32,
    pub view: i32,
    pub need_frame_recalc: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpaceImage {
    pub image: Option<Image>,
    pub iuser: ImageUser,
    pub mode: Mode,
    pub pin: bool,
    pub flag: i32,
    pub cursor: (f32, f32),
    pub xof: f32,
    pub yof: f32,
    pub zoom: f32,
    pub mask_name: Option<String>,
    pub mask_draw_spline: bool,
}
impl Default for SpaceImage {
    fn default() -> Self {
        Self {
            image: None,
            iuser: ImageUser::default(),
            mode: Mode::View,
            pin: false,
            flag: 0,
            cursor: (0.0, 0.0),
            xof: 0.0,
            yof: 0.0,
            zoom: 1.0,
            mask_name: None,
            mask_draw_spline: true,
        }
    }
}

/// Side effects the caller must perform after an assignment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SetEffects {
    pub signal_user_new_image: bool,
    pub mode_changed_to_view: bool,
}

pub fn space_image(sima: &SpaceImage) -> Option<&Image> {
    sima.image.as_ref()
}

/// Assign an image. In UV mode a manual change is ignored when the space
/// is pinned by an automatic assignment path; render/composite images
/// force paint mode back to view.
pub fn space_image_set(
    sima: &mut SpaceImage,
    image: Option<Image>,
    automatic: bool,
) -> SetEffects {
    let mut fx = SetEffects::default();
    if !automatic
        && sima.mode == Mode::Uv
        && sima.image.as_ref().map(|i| &i.name) != image.as_ref().map(|i| &i.name)
        && sima.pin
    {
        return fx;
    }
    let render_like = image.as_ref().map(|i| i.image_type.is_render_like()).unwrap_or(true);
    if render_like && sima.mode == Mode::Paint {
        sima.mode = Mode::View;
        fx.mode_changed_to_view = true;
    }
    sima.image = image;
    if sima.image.is_some() {
        fx.signal_user_new_image = true;
        sima.iuser.need_frame_recalc = true;
    }
    fx
}

/// Sync the space with the scene's render result when showing render.
pub fn space_image_sync(sima: &mut SpaceImage, render_image: Option<Image>) -> bool {
    if sima.mode == Mode::Paint {
        return false;
    }
    let showing_render = sima
        .image
        .as_ref()
        .map(|i| i.image_type.is_render_like())
        .unwrap_or(false);
    if showing_render || sima.image.is_none() {
        sima.image = render_image;
        sima.iuser.need_frame_recalc = true;
        return true;
    }
    false
}

/// Material index of the active face, from edit-mesh data when present,
/// else from the stored per-face indices.
pub fn mesh_active_face_material_index(
    edit_face_mat_nr: Option<i32>,
    face_indices: &[i32],
    active_face: Option<usize>,
) -> Option<i32> {
    if let Some(nr) = edit_face_mat_nr {
        return Some(nr);
    }
    active_face.and_then(|f| face_indices.get(f).copied())
}

/// Auto-assign the image of the active face's material (UV mode, unpinned).
pub fn space_image_auto_set(
    sima: &mut SpaceImage,
    material_image: Option<Image>,
) -> SetEffects {
    if sima.mode != Mode::Uv || sima.pin {
        return SetEffects::default();
    }
    match material_image {
        Some(img) => space_image_set(sima, Some(img), true),
        None => SetEffects::default(),
    }
}

pub fn get_mask(sima: &SpaceImage) -> Option<&str> {
    sima.mask_name.as_deref()
}
pub fn set_mask(sima: &mut SpaceImage, mask: Option<String>) {
    sima.mask_name = mask;
    if sima.mask_name.is_some() && sima.mode == Mode::View {
        sima.mode = Mode::Mask;
    }
}

/// Buffer acquisition result: dimensions, or `None` without a buffer.
/// A spare render buffer is preferred for render results when present.
pub fn acquire_buffer(
    sima: &SpaceImage,
    spare_render_size: Option<(i32, i32)>,
) -> Option<(i32, i32)> {
    let image = sima.image.as_ref()?;
    if image.image_type == ImageType::RenderResult {
        if let Some(size) = spare_render_size {
            return Some(size);
        }
    }
    if image.has_buffer && image.size.0 != 0 && image.size.1 != 0 {
        Some(image.size)
    } else {
        None
    }
}
pub fn release_buffer(_sima: &SpaceImage) {}

/// Display channel mask: alpha/z/RGB bits cleared by image capabilities.
pub fn display_channel_mask(
    sima: &SpaceImage,
    has_alpha: bool,
    has_zbuf: bool,
    is_color: bool,
) -> i32 {
    let mut result = flag::SI_USE_ALPHA
        | flag::SI_SHOW_ALPHA
        | flag::SI_SHOW_ZBUF
        | flag::SI_SHOW_R
        | flag::SI_SHOW_G
        | flag::SI_SHOW_B;
    result &= sima.flag | result; // space flags select within the full set
    if !has_alpha {
        result &= !(flag::SI_USE_ALPHA | flag::SI_SHOW_ALPHA);
    }
    if !has_zbuf {
        result &= !flag::SI_SHOW_ZBUF;
    }
    if !is_color {
        result &= !(flag::SI_SHOW_R | flag::SI_SHOW_G | flag::SI_SHOW_B);
    }
    result
}

pub fn has_buffer(sima: &SpaceImage, spare_render: bool) -> bool {
    match &sima.image {
        None => false,
        Some(img) => {
            img.has_buffer
                || (img.image_type == ImageType::RenderResult && spare_render)
        }
    }
}

/// Image size, falling back to the scene render size for render results.
pub fn get_size(sima: &SpaceImage, scene_render_size: Option<(i32, i32)>) -> (i32, i32) {
    match &sima.image {
        Some(img) if img.size != (0, 0) => img.size,
        Some(img) if img.image_type == ImageType::RenderResult => {
            scene_render_size.unwrap_or((0, 0))
        }
        _ => (0, 0),
    }
}
pub fn get_size_fl(sima: &SpaceImage, scene: Option<(i32, i32)>) -> (f32, f32) {
    let (x, y) = get_size(sima, scene);
    (x as f32, y as f32)
}
pub fn get_aspect(sima: &SpaceImage) -> (f32, f32) {
    sima.image.as_ref().map(|i| (i.aspx, i.aspy)).unwrap_or((1.0, 1.0))
}
/// Zoom per axis from region size and view rectangle.
pub fn get_zoom(region_size: (f32, f32), view_rect: [f32; 4]) -> (f32, f32) {
    (
        region_size.0 / (view_rect[1] - view_rect[0]).max(f32::EPSILON),
        region_size.1 / (view_rect[3] - view_rect[2]).max(f32::EPSILON),
    )
}
/// UV aspect: image aspect ratio normalized so the longer side is 1.
pub fn image_uv_aspect(image: Option<&Image>) -> (f32, f32) {
    match image {
        Some(img) if img.aspx > 0.0 && img.aspy > 0.0 => {
            if img.aspx > img.aspy {
                (1.0, img.aspy / img.aspx)
            } else {
                (img.aspx / img.aspy, 1.0)
            }
        }
        _ => (1.0, 1.0),
    }
}
pub fn space_uv_aspect(sima: &SpaceImage) -> (f32, f32) {
    image_uv_aspect(sima.image.as_ref())
}

/// Mouse position in image (0..1) coordinates.
pub fn mouse_pos(region_mouse: (f32, f32), region_size: (f32, f32), view_rect: [f32; 4]) -> (f32, f32) {
    let fx = region_mouse.0 / region_size.0.max(1.0);
    let fy = region_mouse.1 / region_size.1.max(1.0);
    (
        view_rect[0] + fx * (view_rect[1] - view_rect[0]),
        view_rect[2] + fy * (view_rect[3] - view_rect[2]),
    )
}
/// Center the view on a point: new offsets for the given zoom.
pub fn view_center_to_point(point: (f32, f32), _zoom: f32) -> (f32, f32) {
    (0.5 - point.0, 0.5 - point.1)
}
/// Point position in region pixels; reverse converts back.
pub fn point_pos(point: (f32, f32), region_size: (f32, f32), view_rect: [f32; 4]) -> (f32, f32) {
    (
        (point.0 - view_rect[0]) / (view_rect[1] - view_rect[0]) * region_size.0,
        (point.1 - view_rect[2]) / (view_rect[3] - view_rect[2]) * region_size.1,
    )
}
pub fn point_pos_reverse(
    pixel: (f32, f32),
    region_size: (f32, f32),
    view_rect: [f32; 4],
) -> (f32, f32) {
    mouse_pos(pixel, region_size, view_rect)
}

/// Cycle render slot among non-empty slots; returns true when it changed.
pub fn slot_cycle(image: &mut Image, occupied: &[bool], reverse: bool) -> bool {
    if occupied.is_empty() {
        return false;
    }
    let cur = image.render_slot;
    let n = occupied.len() as i32;
    for step in 1..=n {
        let cand = if reverse {
            (cur - step).rem_euclid(n)
        } else {
            (cur + step).rem_euclid(n)
        };
        if occupied[cand as usize] {
            image.render_slot = cand;
            return cand != cur;
        }
    }
    false
}

pub fn scopes_update_needed(sima: &SpaceImage) -> bool {
    sima.image.is_some()
}
pub fn show_render(sima: &SpaceImage) -> bool {
    sima.image.as_ref().map(|i| i.image_type.is_render_like()).unwrap_or(false)
}
pub fn show_paint(sima: &SpaceImage) -> bool {
    sima.mode == Mode::Paint
}
pub fn show_mask(sima: &SpaceImage) -> bool {
    sima.mode == Mode::Mask
}
pub fn show_uvedit(sima: &SpaceImage, edit_object_has_uv: bool) -> bool {
    sima.mode == Mode::Uv && edit_object_has_uv
}
pub fn check_show_maskedit(sima: &SpaceImage, edit_object: bool) -> bool {
    sima.mode == Mode::Mask && !edit_object
}
pub fn maskedit_poll(sima: Option<&SpaceImage>, edit_object: bool) -> bool {
    sima.map(|s| check_show_maskedit(s, edit_object)).unwrap_or(false)
}
pub fn maskedit_visible_splines_poll(sima: Option<&SpaceImage>, edit_object: bool) -> bool {
    sima.map(|s| check_show_maskedit(s, edit_object) && s.mask_draw_spline)
        .unwrap_or(false)
}
pub fn paint_curve_poll(sima: Option<&SpaceImage>) -> bool {
    sima.map(|s| s.mode == Mode::Paint).unwrap_or(false)
}
pub fn maskedit_mask_poll(sima: Option<&SpaceImage>, edit_object: bool) -> bool {
    sima.map(|s| check_show_maskedit(s, edit_object) && s.mask_name.is_some())
        .unwrap_or(false)
}
pub fn maskedit_mask_visible_splines_poll(
    sima: Option<&SpaceImage>,
    edit_object: bool,
) -> bool {
    sima.map(|s| {
        check_show_maskedit(s, edit_object) && s.mask_name.is_some() && s.mask_draw_spline
    })
    .unwrap_or(false)
}
/// Cursor poll: UV-edit space, mask-edit space, or paint space.
pub fn cursor_poll(sima: Option<&SpaceImage>, uvedit_space: bool, edit_object: bool) -> bool {
    uvedit_space
        || maskedit_poll(sima, edit_object)
        || sima.map(|s| s.mode == Mode::Paint).unwrap_or(false)
}
pub fn region_cursor_poll(
    sima: Option<&SpaceImage>,
    in_main_region: bool,
    uvedit_space: bool,
    edit_object: bool,
) -> bool {
    in_main_region && cursor_poll(sima, uvedit_space, edit_object)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(t: ImageType) -> Image {
        Image { name: "im".into(), image_type: t, size: (64, 32), has_buffer: true, ..Default::default() }
    }

    #[test]
    fn set_render_forces_view_from_paint() {
        let mut s = SpaceImage { mode: Mode::Paint, ..Default::default() };
        let fx = space_image_set(&mut s, Some(img(ImageType::RenderResult)), false);
        assert_eq!(s.mode, Mode::View);
        assert!(fx.mode_changed_to_view && fx.signal_user_new_image);
        assert!(s.iuser.need_frame_recalc);
    }

    #[test]
    fn channel_mask_and_size() {
        let mut s = SpaceImage::default();
        s.flag = flag::SI_SHOW_R | flag::SI_USE_ALPHA | flag::SI_SHOW_ZBUF;
        space_image_set(&mut s, Some(img(ImageType::Image)), false);
        assert_eq!(get_size(&s, None), (64, 32));
        let m = display_channel_mask(&s, false, true, true);
        assert_eq!(m & flag::SI_USE_ALPHA, 0);
        assert_ne!(m & flag::SI_SHOW_ZBUF, 0);
    }

    #[test]
    fn slot_cycle_skips_empty() {
        let mut i = img(ImageType::RenderResult);
        i.render_slot = 0;
        assert!(slot_cycle(&mut i, &[true, false, true], false));
        assert_eq!(i.render_slot, 2);
        assert!(slot_cycle(&mut i, &[true, false, true], true));
        assert_eq!(i.render_slot, 0);
    }

    #[test]
    fn polls_and_aspect() {
        let mut s = SpaceImage { mode: Mode::Mask, ..Default::default() };
        set_mask(&mut s, Some("m".into()));
        assert!(maskedit_mask_visible_splines_poll(Some(&s), false));
        assert!(!maskedit_poll(Some(&s), true));
        let mut wide = img(ImageType::Image);
        wide.aspx = 2.0;
        assert_eq!(image_uv_aspect(Some(&wide)), (1.0, 0.5));
        assert_eq!(mesh_active_face_material_index(None, &[3, 4], Some(1)), Some(4));
    }
}
