//! Rust port of upstream Blender file `source/blender/gpu/GPU_viewport.hh`.
//! Upstream commit: 7d892b4e. Viewport descriptor: stereo views, bind/draw actions, colorspace and update flag.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_viewport.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 97;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend framebuffers/textures and colorspace conversion omitted";

pub const PIXEL_OFS: f32 = 0.375;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI { pub xmin: i32, pub ymin: i32, pub xmax: i32, pub ymax: i32 }
impl RectI {
    pub fn width(self) -> i32 { self.xmax - self.xmin }
    pub fn height(self) -> i32 { self.ymax - self.ymin }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameBufferId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OffScreenId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum ViewportAction {
    Create { stereo: bool },
    Bind { view: i32, rect: RectI },
    Unbind,
    DrawToScreen { view: i32, rect: RectI, display_colorspace: bool,
                   overlay_merge: bool },
    Free,
    ColorspaceSet { dither: f32 },
    ColorspaceClear,
    BindFromOffscreen { offscreen: OffScreenId, xr_surface: bool },
    UnbindFromOffscreen { offscreen: OffScreenId,
                          display_colorspace: bool, overlay_merge: bool },
    StereoComposite,
    TagUpdate,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ColorspaceSettings {
    pub view_settings: Option<u32>,
    pub display_settings: Option<u32>,
    pub dither: f32,
}

/// One view's render/overlay targets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewTargets {
    pub color_texture: Option<TextureId>,
    pub overlay_texture: Option<TextureId>,
}

#[derive(Clone, Debug)]
pub struct Viewport {
    pub stereo: bool,
    pub views: Vec<ViewTargets>,
    pub depth_texture: Option<TextureId>,
    pub framebuffer_render: Option<FrameBufferId>,
    pub framebuffer_overlay: Option<FrameBufferId>,
    pub active_view: i32,
    pub bound: bool,
    pub colorspace: Option<ColorspaceSettings>,
    pub do_update: bool,
    pub draw_data: Option<u64>,
    pub actions: Vec<ViewportAction>,
}
impl Viewport {
    pub fn create() -> Self { Self::create_ex(false) }
    pub fn stereo_create() -> Self { Self::create_ex(true) }
    fn create_ex(stereo: bool) -> Self {
        Self {
            stereo,
            views: vec![ViewTargets::default(); if stereo { 2 } else { 1 }],
            depth_texture: None, framebuffer_render: None,
            framebuffer_overlay: None, active_view: 0, bound: false,
            colorspace: None, do_update: true, draw_data: None,
            actions: vec![ViewportAction::Create { stereo }],
        }
    }
    fn view_index(&self, view: i32) -> Option<usize> {
        usize::try_from(view).ok().filter(|i| *i < self.views.len())
    }
    pub fn bind(&mut self, view: i32, rect: RectI) {
        self.active_view = view;
        self.bound = true;
        self.actions.push(ViewportAction::Bind { view, rect });
    }
    pub fn unbind(&mut self) {
        self.bound = false;
        self.actions.push(ViewportAction::Unbind);
    }
    pub fn draw_to_screen(&mut self, view: i32, rect: RectI) {
        self.draw_to_screen_ex(view, rect, false, false);
    }
    pub fn draw_to_screen_ex(&mut self, view: i32, rect: RectI,
                             display_colorspace: bool, overlay_merge: bool) {
        self.actions.push(ViewportAction::DrawToScreen {
            view, rect, display_colorspace, overlay_merge });
    }
    pub fn free(&mut self) {
        self.bound = false;
        self.views.clear();
        self.actions.push(ViewportAction::Free);
    }
    pub fn colorspace_set(&mut self, view_settings: Option<u32>,
                          display_settings: Option<u32>, dither: f32) {
        self.colorspace = Some(ColorspaceSettings {
            view_settings, display_settings, dither });
        self.actions.push(ViewportAction::ColorspaceSet { dither });
    }
    pub fn colorspace_clear(&mut self) {
        self.colorspace = None;
        self.actions.push(ViewportAction::ColorspaceClear);
    }
    pub fn bind_from_offscreen(&mut self, offscreen: OffScreenId,
                               is_xr_surface: bool) {
        self.bound = true;
        self.actions.push(ViewportAction::BindFromOffscreen {
            offscreen, xr_surface: is_xr_surface });
    }
    pub fn unbind_from_offscreen(&mut self, offscreen: OffScreenId,
                                 display_colorspace: bool,
                                 overlay_merge: bool) {
        self.bound = false;
        self.actions.push(ViewportAction::UnbindFromOffscreen {
            offscreen, display_colorspace, overlay_merge });
    }
    pub fn data_get(&self) -> Option<u64> { self.draw_data }
    pub fn data_set(&mut self, data: Option<u64>) { self.draw_data = data; }
    pub fn stereo_composite(&mut self, _stereo_format: Option<u32>) {
        self.actions.push(ViewportAction::StereoComposite);
    }
    pub fn tag_update(&mut self) {
        self.do_update = true;
        self.actions.push(ViewportAction::TagUpdate);
    }
    pub fn do_update(&mut self) -> bool {
        let update = self.do_update;
        self.do_update = false;
        update
    }
    pub fn active_view_get(&self) -> i32 { self.active_view }
    pub fn is_stereo_get(&self) -> bool { self.stereo }
    pub fn color_texture(&self, view: i32) -> Option<TextureId> {
        self.view_index(view).and_then(|i| self.views[i].color_texture)
    }
    pub fn overlay_texture(&self, view: i32) -> Option<TextureId> {
        self.view_index(view).and_then(|i| self.views[i].overlay_texture)
    }
    pub fn depth_texture(&self) -> Option<TextureId> { self.depth_texture }
    pub fn framebuffer_render_get(&self) -> Option<FrameBufferId> {
        self.framebuffer_render
    }
    pub fn framebuffer_overlay_get(&self) -> Option<FrameBufferId> {
        self.framebuffer_overlay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_flow() {
        let mut vp = Viewport::stereo_create();
        assert!(vp.is_stereo_get());
        assert_eq!(vp.views.len(), 2);
        vp.bind(1, RectI { xmin: 0, ymin: 0, xmax: 100, ymax: 50 });
        assert_eq!(vp.active_view_get(), 1);
        assert!(vp.do_update());
        assert!(!vp.do_update());
        vp.tag_update();
        assert!(vp.do_update());
        vp.colorspace_set(Some(1), Some(2), 0.5);
        assert!(vp.colorspace.is_some());
        vp.colorspace_clear();
        assert!(vp.colorspace.is_none());
    }
}
