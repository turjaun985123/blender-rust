//! Preview images: two icon sizes per data-block, deferred thumbnail
//! loading, a name-keyed cache with user counting, and render-job state.
//!
//! Pixel buffers are owned `Vec<u32>` (RGBA8 packed). GPU textures, the icon
//! registry, ImBuf thumbnail generation and blend IO are external; the
//! thumbnail step is a caller-supplied loader that returns a decoded image,
//! and this file performs the premultiply/scale-to-icon logic around it.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/preview_image.cc";
pub const ORIGINAL_LINES: u32 = 634;
pub const STATUS: &str = "written-partial: GPU texture freeing, icon registry, ImBuf thumbnail decode/scale filter and blend write/read are external; cache, deferred loading, user counting, render state and icon sizing are implemented";

pub const ICON_SIZE_ICON: usize = 0;
pub const ICON_SIZE_PREVIEW: usize = 1;
pub const NUM_ICON_SIZES: usize = 2;
pub const ICON_RENDER_DEFAULT_HEIGHT: u32 = 32;

/// `PreviewImage.flag` bits (DNA_ID.h).
pub mod prv_flag {
    pub const CHANGED: i16 = 1 << 0;
    pub const USER_EDITED: i16 = 1 << 1;
    pub const RENDERING: i16 = 1 << 2;
}

/// Runtime tag bits (DNA_ID.h).
pub mod prv_tag {
    pub const DEFERRED_RENDERING: i16 = 1 << 1;
    pub const DEFERRED_DELETE: i16 = 1 << 2;
    pub const DEFERRED_INVALID: i16 = 1 << 3;
    pub const RESTART_RENDERING: i16 = 1 << 4;
}

/// Thumbnail sources (`ThumbSource`); only the values this file passes on.
pub mod thumb_source {
    pub const IMAGE: i32 = 0;
    pub const MOVIE: i32 = 1;
    pub const BLEND: i32 = 2;
    pub const FONT: i32 = 3;
    pub const OBJECT_IO: i32 = 4;
    pub const DIRECT: i32 = 5;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderEndStatus {
    Finished,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviewDeferredLoadingData {
    pub filepath: String,
    pub source: i32,
    pub is_online: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PreviewImageRuntime {
    pub deferred_loading_data: Option<PreviewDeferredLoadingData>,
    pub tag: [i16; NUM_ICON_SIZES],
    pub user_count: i32,
    pub icon_id: i32,
    /// Whether a GPU texture exists per size (freed externally).
    pub has_gpu_texture: [bool; NUM_ICON_SIZES],
}

#[derive(Debug, Clone)]
pub struct PreviewImage {
    pub w: [u32; NUM_ICON_SIZES],
    pub h: [u32; NUM_ICON_SIZES],
    pub flag: [i16; NUM_ICON_SIZES],
    pub changed_timestamp: [i16; NUM_ICON_SIZES],
    pub rect: [Option<Vec<u32>>; NUM_ICON_SIZES],
    pub runtime: PreviewImageRuntime,
}

impl Default for PreviewImage {
    fn default() -> Self {
        Self::create()
    }
}

impl PreviewImage {
    pub fn create() -> Self {
        Self {
            w: [0; NUM_ICON_SIZES],
            h: [0; NUM_ICON_SIZES],
            flag: [prv_flag::CHANGED; NUM_ICON_SIZES],
            changed_timestamp: [0; NUM_ICON_SIZES],
            rect: [None, None],
            runtime: PreviewImageRuntime::default(),
        }
    }

    pub fn deferred_create(filepath: &str, source: i32) -> Self {
        let mut prv = Self::create();
        prv.runtime.deferred_loading_data = Some(PreviewDeferredLoadingData {
            filepath: filepath.to_owned(),
            source,
            is_online: false,
        });
        prv
    }

    pub fn clear_single(&mut self, size: usize) {
        self.rect[size] = None;
        self.runtime.has_gpu_texture[size] = false;
        self.w[size] = 0;
        self.h[size] = 0;
        self.flag[size] |= prv_flag::CHANGED;
        self.flag[size] &= !prv_flag::USER_EDITED;
        self.changed_timestamp[size] = 0;
    }

    pub fn clear(&mut self) {
        for size in 0..NUM_ICON_SIZES {
            self.clear_single(size);
        }
    }

    /// Deep copy: pixels duplicated, GPU textures not carried over, deferred
    /// loading data cloned.
    pub fn copy(&self) -> Self {
        let mut copy = self.clone();
        copy.runtime.has_gpu_texture = [false; NUM_ICON_SIZES];
        copy
    }

    pub fn is_online(&self) -> bool {
        self.runtime
            .deferred_loading_data
            .as_ref()
            .map_or(false, |data| data.is_online)
    }

    pub fn deferred_filepath(&self) -> Option<&str> {
        self.runtime
            .deferred_loading_data
            .as_ref()
            .map(|data| data.filepath.as_str())
    }

    pub fn deferred_thumb_source(&self) -> Option<i32> {
        self.runtime
            .deferred_loading_data
            .as_ref()
            .map(|data| data.source)
    }

    /// Copy one size out as a standalone image buffer, if present.
    pub fn to_image(&self, size: usize) -> Option<DecodedImage> {
        let (w, h) = (self.w[size], self.h[size]);
        let rect = self.rect[size].as_ref()?;
        if w == 0 || h == 0 {
            return None;
        }
        Some(DecodedImage {
            w,
            h,
            pixels: rect.clone(),
        })
    }

    pub fn render_start(&mut self, size: usize, using_job: bool) {
        self.flag[size] |= prv_flag::RENDERING;
        self.runtime.tag[size] &= !prv_tag::RESTART_RENDERING;
        if using_job {
            self.runtime.tag[size] |= prv_tag::DEFERRED_RENDERING;
        }
    }

    /// Finish a render. Returns true when the preview was tagged for
    /// deferred deletion and no size is still rendering, i.e. the caller
    /// should now drop it.
    pub fn render_end(&mut self, size: usize, status: RenderEndStatus) -> bool {
        self.runtime.tag[size] &= !prv_tag::DEFERRED_RENDERING;
        if status == RenderEndStatus::Failed {
            self.runtime.tag[size] |= prv_tag::DEFERRED_INVALID;
        }
        if status == RenderEndStatus::Cancelled {
            // Keep RENDERING so undo can resume it; tag for restart unless
            // the user edited this preview.
            if self.flag[size] & prv_flag::USER_EDITED == 0 {
                self.runtime.tag[size] |= prv_tag::RESTART_RENDERING;
            }
        } else {
            self.flag[size] &= !prv_flag::RENDERING;
        }
        let mut do_delete = false;
        for i in 0..NUM_ICON_SIZES {
            if self.runtime.tag[i] & prv_tag::DEFERRED_RENDERING != 0 {
                return false; // Another size is still rendering.
            }
            if self.runtime.tag[i] & prv_tag::DEFERRED_DELETE != 0 {
                do_delete = true;
            }
        }
        do_delete
    }

    /// Consume a pending restart tag. Custom previews never restart.
    pub fn render_restart(&mut self, size: usize) -> bool {
        if self.flag[size] & prv_flag::USER_EDITED != 0 {
            return false;
        }
        if self.runtime.tag[size] & prv_tag::RESTART_RENDERING != 0 {
            self.runtime.tag[size] &= !prv_tag::RESTART_RENDERING;
            return true;
        }
        false
    }

    pub fn is_rendering(&self, size: usize) -> bool {
        self.flag[size] & prv_flag::RENDERING != 0
    }

    pub fn is_finished(&self, size: usize) -> bool {
        !self.is_rendering(size) && self.runtime.tag[size] & prv_tag::RESTART_RENDERING == 0
    }

    pub fn is_invalid(&self, size: usize) -> bool {
        self.runtime.tag[size] & prv_tag::DEFERRED_INVALID != 0
    }

    /// Blend-read fixups: a missing rect zeroes the size; on undo, a
    /// rendering non-custom preview is tagged for restart (reported via the
    /// return value) and the rendering flag is always cleared.
    pub fn blend_read_fixup(&mut self, is_undo: bool) -> bool {
        let mut need_restart = false;
        for i in 0..NUM_ICON_SIZES {
            if self.rect[i].is_none() {
                self.w[i] = 0;
                self.h[i] = 0;
            }
            if is_undo
                && self.flag[i] & prv_flag::RENDERING != 0
                && self.flag[i] & prv_flag::USER_EDITED == 0
            {
                self.runtime.tag[i] |= prv_tag::RESTART_RENDERING;
                need_restart = true;
            }
            self.flag[i] &= !prv_flag::RENDERING;
        }
        need_restart
    }
}

/// Free-or-defer: decrement the user count; if users remain, keep the
/// preview. If a render job is running, tag for deferred deletion instead
/// of dropping now. Returns true when the slot was emptied (deleted or
/// marked), matching upstream's return contract.
pub fn previewimg_free_or_defer(slot: &mut Option<PreviewImage>) -> bool {
    let Some(prv) = slot.as_mut() else {
        return false;
    };
    if prv.runtime.user_count > 0 {
        prv.runtime.user_count -= 1;
        if prv.runtime.user_count > 0 {
            return false;
        }
    }
    let mut do_delete = true;
    for i in 0..NUM_ICON_SIZES {
        if prv.runtime.tag[i] & prv_tag::DEFERRED_RENDERING != 0 {
            prv.runtime.tag[i] |= prv_tag::DEFERRED_DELETE;
            do_delete = false;
        }
    }
    if do_delete {
        *slot = None;
    }
    // Upstream nulls the caller's pointer either way; with owned storage
    // the deferred preview must stay reachable for render_end, so it is
    // kept in the slot when deletion is deferred.
    true
}

/// A decoded thumbnail: RGBA8 packed into u32s, straight alpha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedImage {
    pub w: u32,
    pub h: u32,
    pub pixels: Vec<u32>,
}

impl DecodedImage {
    pub fn premultiply_alpha(&mut self) {
        for pixel in &mut self.pixels {
            let a = (*pixel >> 24) & 0xff;
            if a == 0xff {
                continue;
            }
            let mut out = a << 24;
            for shift in [0u32, 8, 16] {
                let channel = (*pixel >> shift) & 0xff;
                out |= ((channel * a + 127) / 255) << shift;
            }
            *pixel = out;
        }
    }

    /// Box-filter downscale (nearest when upscaling) to the icon size.
    pub fn scaled(&self, new_w: u32, new_h: u32) -> DecodedImage {
        let mut pixels = vec![0u32; (new_w * new_h) as usize];
        for y in 0..new_h {
            let src_y = (y as u64 * self.h as u64 / new_h.max(1) as u64) as u32;
            for x in 0..new_w {
                let src_x = (x as u64 * self.w as u64 / new_w.max(1) as u64) as u32;
                let index = (src_y.min(self.h - 1) * self.w + src_x.min(self.w - 1)) as usize;
                pixels[(y * new_w + x) as usize] = self.pixels.get(index).copied().unwrap_or(0);
            }
        }
        DecodedImage {
            w: new_w,
            h: new_h,
            pixels,
        }
    }
}

/// Icon dimensions for a thumbnail: longest side becomes the default icon
/// height, the other scales proportionally (rounded up by one, upstream).
pub fn icon_dimensions(thumb_w: u32, thumb_h: u32) -> (u32, u32) {
    let base = ICON_RENDER_DEFAULT_HEIGHT;
    if thumb_w > thumb_h {
        (base, thumb_h * base / thumb_w + 1)
    } else if thumb_w < thumb_h {
        (thumb_w * base / thumb_h + 1, base)
    } else {
        (base, base)
    }
}

/// Materialise a deferred preview at `size` using `load` to decode the
/// thumbnail. No-op without deferred data or when the size already exists.
pub fn previewimg_ensure<F: FnOnce(&str, i32) -> Option<DecodedImage>>(
    prv: &mut PreviewImage,
    size: usize,
    load: F,
) {
    let Some(deferred) = prv.runtime.deferred_loading_data.clone() else {
        return;
    };
    let do_icon = size == ICON_SIZE_ICON && prv.rect[ICON_SIZE_ICON].is_none();
    let do_preview = size == ICON_SIZE_PREVIEW && prv.rect[ICON_SIZE_PREVIEW].is_none();
    if !do_icon && !do_preview {
        return;
    }
    let Some(mut thumb) = load(&deferred.filepath, deferred.source) else {
        return;
    };
    thumb.premultiply_alpha();
    if do_preview {
        prv.w[ICON_SIZE_PREVIEW] = thumb.w;
        prv.h[ICON_SIZE_PREVIEW] = thumb.h;
        prv.rect[ICON_SIZE_PREVIEW] = Some(thumb.pixels.clone());
        prv.flag[ICON_SIZE_PREVIEW] &=
            !(prv_flag::CHANGED | prv_flag::USER_EDITED | prv_flag::RENDERING);
    }
    if do_icon {
        let (icon_w, icon_h) = icon_dimensions(thumb.w, thumb.h);
        let icon = thumb.scaled(icon_w, icon_h);
        prv.w[ICON_SIZE_ICON] = icon_w;
        prv.h[ICON_SIZE_ICON] = icon_h;
        prv.rect[ICON_SIZE_ICON] = Some(icon.pixels);
        prv.flag[ICON_SIZE_ICON] &=
            !(prv_flag::CHANGED | prv_flag::USER_EDITED | prv_flag::RENDERING);
    }
}

/// ID types that carry a preview, by two-letter ID code.
pub fn id_supports_preview(id_code: &str) -> bool {
    matches!(
        id_code,
        "OB" | "MA" | "TE" | "WO" | "LA" | "IM" | "BR" | "GR" | "SC" | "SR" | "AC" | "NT"
    )
}

/// ID types whose previews can be rendered by background jobs (a subset:
/// no screen, action or node tree).
pub fn id_supports_jobs(id_code: &str) -> bool {
    matches!(
        id_code,
        "OB" | "MA" | "TE" | "LA" | "WO" | "IM" | "BR" | "GR" | "SC"
    )
}

/// An ID's preview slot plus its icon id.
#[derive(Debug, Clone, Default)]
pub struct IdPreview {
    pub preview: Option<PreviewImage>,
    pub icon_id: i32,
}

impl IdPreview {
    pub fn ensure(&mut self) -> &mut PreviewImage {
        self.preview.get_or_insert_with(PreviewImage::create)
    }

    pub fn free(&mut self) {
        previewimg_free_or_defer(&mut self.preview);
    }

    /// Copy another ID's preview into this slot, resetting icon ids.
    pub fn copy_from(&mut self, other: &IdPreview) {
        if let Some(prv) = &other.preview {
            let mut copy = prv.copy();
            copy.runtime.icon_id = 0;
            self.preview = Some(copy);
            self.icon_id = 0;
        }
    }

    /// Set a custom preview from a file: generated immediately at both
    /// sizes and marked user-edited so it is not auto-updated.
    pub fn custom_set<F: Fn(&str, i32) -> Option<DecodedImage>>(
        &mut self,
        filepath: &str,
        load: F,
    ) {
        previewimg_free_or_defer(&mut self.preview);
        let mut prv = PreviewImage::deferred_create(filepath, thumb_source::IMAGE);
        for size in 0..NUM_ICON_SIZES {
            previewimg_ensure(&mut prv, size, &load);
            prv.flag[size] |= prv_flag::USER_EDITED;
        }
        self.preview = Some(prv);
    }
}

/// Name-keyed cache of deferred previews (file-browser thumbnails etc.).
#[derive(Debug, Default)]
pub struct CachedPreviews {
    map: HashMap<String, PreviewImage>,
}

impl CachedPreviews {
    pub fn get(&self, name: &str) -> Option<&PreviewImage> {
        self.map.get(name)
    }

    pub fn ensure(&mut self, name: &str) -> &mut PreviewImage {
        self.map
            .entry(name.to_owned())
            .or_insert_with(PreviewImage::create)
    }

    /// Get or create the deferred preview for `name`. With `force_update`,
    /// an existing preview for the same file/source is cleared and reused;
    /// a different one is replaced. `count_users` bumps the user count.
    pub fn thumbnail_read(
        &mut self,
        name: &str,
        filepath: &str,
        source: i32,
        force_update: bool,
        count_users: bool,
    ) -> &mut PreviewImage {
        let reuse = match self.map.get(name) {
            Some(existing) if force_update => existing
                .runtime
                .deferred_loading_data
                .as_ref()
                .map_or(false, |d| d.source == source && d.filepath == filepath),
            _ => false,
        };
        if reuse {
            self.map.get_mut(name).unwrap().clear();
        } else if force_update || !self.map.contains_key(name) {
            self.map.insert(
                name.to_owned(),
                PreviewImage::deferred_create(filepath, source),
            );
        }
        let prv = self.map.get_mut(name).unwrap();
        if count_users {
            prv.runtime.user_count += 1;
        }
        prv
    }

    pub fn online_thumbnail_read(
        &mut self,
        name: &str,
        dst_filepath: &str,
        force_update: bool,
        count_users: bool,
    ) -> &mut PreviewImage {
        let prv = self.thumbnail_read(
            name,
            dst_filepath,
            thumb_source::DIRECT,
            force_update,
            count_users,
        );
        if let Some(data) = &mut prv.runtime.deferred_loading_data {
            data.is_online = true;
        }
        prv
    }

    /// Release one user; the entry leaves the cache only when actually
    /// freed (not while other users remain).
    pub fn release(&mut self, name: &str) {
        let freed = match self.map.get_mut(name) {
            Some(prv) => {
                let mut slot = Some(std::mem::replace(prv, PreviewImage::create()));
                let result = previewimg_free_or_defer(&mut slot);
                match slot {
                    Some(kept) => *prv = kept,
                    None => {
                        // Mark for removal below.
                        prv.runtime.user_count = i32::MIN;
                    }
                }
                result && prv.runtime.user_count == i32::MIN
            }
            None => false,
        };
        if freed {
            self.map.remove(name);
        }
    }

    pub fn free_all(&mut self) {
        self.map.clear();
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn thumb(w: u32, h: u32) -> DecodedImage {
        DecodedImage {
            w,
            h,
            pixels: vec![0x80_00_00_ff; (w * h) as usize],
        }
    }

    #[test]
    fn create_and_clear() {
        let mut prv = PreviewImage::create();
        assert_eq!(prv.flag, [prv_flag::CHANGED; 2]);
        prv.rect[0] = Some(vec![1; 4]);
        prv.w[0] = 2;
        prv.h[0] = 2;
        prv.flag[0] |= prv_flag::USER_EDITED;
        prv.clear_single(0);
        assert!(prv.rect[0].is_none());
        assert_eq!(prv.flag[0] & prv_flag::USER_EDITED, 0);
        assert_ne!(prv.flag[0] & prv_flag::CHANGED, 0);
    }

    #[test]
    fn ensure_loads_preview_and_icon() {
        let mut prv = PreviewImage::deferred_create("/tmp/a.png", thumb_source::IMAGE);
        previewimg_ensure(&mut prv, ICON_SIZE_PREVIEW, |_, _| Some(thumb(64, 32)));
        assert_eq!((prv.w[1], prv.h[1]), (64, 32));
        // Premultiplied: red 0xff at alpha 0x80 becomes 0x80.
        assert_eq!(prv.rect[1].as_ref().unwrap()[0], 0x80_00_00_80);
        previewimg_ensure(&mut prv, ICON_SIZE_ICON, |_, _| Some(thumb(64, 32)));
        assert_eq!((prv.w[0], prv.h[0]), (32, 17));
        assert_eq!(icon_dimensions(10, 10), (32, 32));
        assert_eq!(icon_dimensions(32, 64), (17, 32));
    }

    #[test]
    fn user_counting_and_deferred_delete() {
        let mut cache = CachedPreviews::default();
        cache.thumbnail_read("a", "/tmp/a.png", thumb_source::IMAGE, false, true);
        cache.thumbnail_read("a", "/tmp/a.png", thumb_source::IMAGE, false, true);
        cache.release("a");
        assert_eq!(cache.len(), 1); // One user remains.
        cache.release("a");
        assert_eq!(cache.len(), 0);

        let mut slot = Some(PreviewImage::create());
        slot.as_mut().unwrap().render_start(0, true);
        assert!(previewimg_free_or_defer(&mut slot));
        assert!(slot.is_some()); // Deferred until the job ends.
        assert!(slot.as_mut().unwrap().render_end(0, RenderEndStatus::Finished));
    }

    #[test]
    fn render_cancel_restart_rules() {
        let mut prv = PreviewImage::create();
        prv.render_start(1, true);
        assert!(prv.is_rendering(1));
        prv.render_end(1, RenderEndStatus::Cancelled);
        assert!(prv.is_rendering(1)); // Kept for undo resume.
        assert!(!prv.is_finished(1));
        assert!(prv.render_restart(1));
        assert!(!prv.render_restart(1));

        prv.flag[1] |= prv_flag::USER_EDITED;
        prv.render_start(1, false);
        prv.render_end(1, RenderEndStatus::Failed);
        assert!(prv.is_invalid(1));
        assert!(!prv.is_rendering(1));
    }

    #[test]
    fn cache_force_update_and_online() {
        let mut cache = CachedPreviews::default();
        cache.thumbnail_read("x", "/tmp/x.png", thumb_source::IMAGE, false, false);
        cache.get("x").unwrap();
        let prv = cache.thumbnail_read("x", "/tmp/y.png", thumb_source::IMAGE, true, false);
        assert_eq!(prv.deferred_filepath(), Some("/tmp/y.png"));
        let prv = cache.online_thumbnail_read("y", "/tmp/z.png", false, false);
        assert!(prv.is_online());
        assert_eq!(prv.deferred_thumb_source(), Some(thumb_source::DIRECT));
    }

    #[test]
    fn id_support_sets() {
        assert!(id_supports_preview("NT"));
        assert!(!id_supports_jobs("NT"));
        assert!(id_supports_jobs("OB"));
        assert!(!id_supports_preview("ME"));
    }
}
