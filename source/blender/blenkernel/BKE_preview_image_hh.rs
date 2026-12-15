//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_preview_image.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Preview images (thumbnails) per ID, icon sizes, deferred loading
//! and render job state.
//! Omissions: GPU textures, image loading and preview render jobs;
//! buffers and state transitions are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_preview_image.hh";
pub const ORIGINAL_LINES: u32 = 220;
pub const STATUS: &str = "written-partial";


pub const NUM_ICON_SIZES: usize = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EIconSizes { Small = 0, Large = 1, ExtraLarge = 2, Huge = 3 }
impl EIconSizes {
    pub fn pixel_size(&self) -> i32 {
        match self { Self::Small => 32, Self::Large => 64, Self::ExtraLarge => 128, Self::Huge => 256 }
    }
    pub fn index(&self) -> usize { *self as usize }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ThumbSource { Blend = 0, Image = 1, Movie = 2, Font = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewImageRenderEndStatus { Finished, Failed, Cancelled }
#[derive(Clone, Debug, Default)]
pub struct PreviewDeferredLoadingData {
    pub filepath: String,
    pub thumb_source: Option<ThumbSource>,
}
#[derive(Clone, Debug, Default)]
pub struct PreviewImageRuntime {
    pub icon_id: i32,
    pub tag: [i16; NUM_ICON_SIZES],
    pub user_count: i32,
    pub has_gpu_texture: [bool; NUM_ICON_SIZES],
    pub deferred_loading_data: Option<PreviewDeferredLoadingData>,
}
#[derive(Clone, Debug)]
pub struct PreviewImage {
    pub width: [i32; NUM_ICON_SIZES],
    pub height: [i32; NUM_ICON_SIZES],
    pub rect: [Vec<u8>; NUM_ICON_SIZES],
    pub runtime: PreviewImageRuntime,
    pub rendering: [bool; NUM_ICON_SIZES],
    pub finished: [bool; NUM_ICON_SIZES],
    pub invalid: bool,
    pub online: bool,
}
impl Default for PreviewImage {
    fn default() -> Self {
        Self { width: [0; NUM_ICON_SIZES], height: [0; NUM_ICON_SIZES],
            rect: Default::default(), runtime: PreviewImageRuntime::default(),
            rendering: [false; NUM_ICON_SIZES], finished: [false; NUM_ICON_SIZES],
            invalid: false, online: false }
    }
}
impl PreviewImage {
    pub fn create() -> Self { Self::default() }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn ensure(&mut self, size: EIconSizes) {
        let i = size.index();
        if self.width[i] == 0 {
            let px = size.pixel_size();
            self.width[i] = px; self.height[i] = px;
            self.rect[i] = vec![0; (px * px * 4) as usize];
        }
    }
    pub fn clear_single(&mut self, size: EIconSizes) {
        let i = size.index();
        self.width[i] = 0; self.height[i] = 0; self.rect[i].clear();
        self.finished[i] = false; self.runtime.has_gpu_texture[i] = false;
    }
    pub fn clear(&mut self) {
        for size in [EIconSizes::Small, EIconSizes::Large, EIconSizes::ExtraLarge, EIconSizes::Huge] {
            self.clear_single(size);
        }
        self.invalid = false;
    }
    pub fn is_online(&self) -> bool { self.online }
    pub fn deferred_filepath_get(&self) -> Option<&str> {
        self.runtime.deferred_loading_data.as_ref().map(|d| d.filepath.as_str())
    }
    pub fn deferred_thumb_source_get(&self) -> Option<ThumbSource> {
        self.runtime.deferred_loading_data.as_ref().and_then(|d| d.thumb_source)
    }
    pub fn render_start(&mut self, size: EIconSizes) {
        self.ensure(size);
        self.rendering[size.index()] = true;
        self.finished[size.index()] = false;
    }
    pub fn render_end(&mut self, size: EIconSizes, status: PreviewImageRenderEndStatus) {
        self.rendering[size.index()] = false;
        self.finished[size.index()] = status == PreviewImageRenderEndStatus::Finished;
        if status == PreviewImageRenderEndStatus::Failed { self.invalid = true; }
    }
    pub fn render_restart(&mut self, size: EIconSizes) -> bool {
        if self.rendering[size.index()] { return false; }
        self.render_start(size); true
    }
    pub fn is_rendering(&self, size: EIconSizes) -> bool { self.rendering[size.index()] }
    pub fn is_finished(&self, size: EIconSizes) -> bool { self.finished[size.index()] }
    pub fn is_invalid(&self) -> bool { self.invalid }
    /// Copy of the pixel buffer at a size (upstream `to_imbuf`).
    pub fn to_buffer(&self, size: EIconSizes) -> Option<(i32, i32, Vec<u8>)> {
        let i = size.index();
        if self.width[i] == 0 { None }
        else { Some((self.width[i], self.height[i], self.rect[i].clone())) }
    }
    pub fn user_acquire(&mut self) { self.runtime.user_count += 1; }
    pub fn user_release(&mut self) -> bool {
        self.runtime.user_count -= 1;
        self.runtime.user_count <= 0
    }
}
/// Which ID types support preview jobs (subset).
pub fn previewimg_id_supports_jobs(id_type: &str) -> bool {
    matches!(id_type, "Object" | "Material" | "Texture" | "World" | "Scene"
        | "Mesh" | "Image" | "NodeTree" | "Action" | "Brush")
}
#[cfg(test)]
mod tests { use super::*; #[test] fn preview_lifecycle() {
    let mut prv = PreviewImage::create();
    prv.render_start(EIconSizes::Large);
    assert!(prv.is_rendering(EIconSizes::Large));
    assert!(!prv.render_restart(EIconSizes::Large));
    prv.render_end(EIconSizes::Large, PreviewImageRenderEndStatus::Finished);
    assert!(prv.is_finished(EIconSizes::Large));
    let (w, h, buf) = prv.to_buffer(EIconSizes::Large).unwrap();
    assert_eq!((w, h), (64, 64)); assert_eq!(buf.len(), 64 * 64 * 4);
    prv.clear();
    assert!(prv.to_buffer(EIconSizes::Large).is_none());
} }
