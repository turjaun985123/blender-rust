// Rust port of per-view draw data lifetime management.
//
// Framebuffers/textures are records; "freeing" clears the slot and
// records which attachments were configured, preserving the
// ownership rules (viewport textures are borrowed, the in-front
// depth texture is always owned).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_view_data.cc";
pub const ORIGINAL_LINES: u32 = 138;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameBuffer {
    pub id: u64,
    pub depth_attachment: Option<u64>,
    pub color_attachment: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Texture {
    pub id: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextureFromPool {
    pub texture: Option<Texture>,
    pub released: bool,
}

impl TextureFromPool {
    pub fn release(&mut self) {
        self.released = true;
        self.texture = None;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Manager {
    pub id: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefaultFramebufferList {
    pub default_fb: Option<FrameBuffer>,
    pub overlay_fb: Option<FrameBuffer>,
    pub in_front_fb: Option<FrameBuffer>,
    pub color_only_fb: Option<FrameBuffer>,
    pub depth_only_fb: Option<FrameBuffer>,
    pub overlay_only_fb: Option<FrameBuffer>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DefaultTextureList {
    pub color: Option<Texture>,
    pub color_overlay: Option<Texture>,
    pub depth: Option<Texture>,
    pub depth_in_front: Option<Texture>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnginePointer {
    pub instance_id: Option<u64>,
    pub used: bool,
}

impl EnginePointer {
    pub fn free_instance(&mut self) {
        self.instance_id = None;
        self.used = false;
    }
}

pub const ENGINE_COUNT: usize = 10;

#[derive(Clone, Debug, Default)]
pub struct DrwViewData {
    pub dfbl: DefaultFramebufferList,
    pub dtxl: DefaultTextureList,
    pub from_viewport: bool,
    pub texture_list_size: [i32; 2],
    /// Engine slots in `foreach_engine` order.
    pub engines: [EnginePointer; ENGINE_COUNT],
    pub viewport_compositor_passes: Vec<(String, TextureFromPool)>,
    pub manager: Option<Manager>,
    next_framebuffer_id: u64,
}

impl DrwViewData {
    /// Construction creates the draw manager.
    pub fn new(manager_id: u64) -> Self {
        Self {
            dfbl: DefaultFramebufferList::default(),
            dtxl: DefaultTextureList::default(),
            from_viewport: false,
            texture_list_size: [0; 2],
            engines: [EnginePointer::default(); ENGINE_COUNT],
            viewport_compositor_passes: Vec::new(),
            manager: Some(Manager { id: manager_id }),
            next_framebuffer_id: 1,
        }
    }

    fn ensure_framebuffer(
        &mut self,
        slot: fn(&mut DefaultFramebufferList) -> &mut Option<FrameBuffer>,
        depth: Option<Texture>,
        color: Option<Texture>,
    ) {
        let id = self.next_framebuffer_id;
        self.next_framebuffer_id += 1;
        let existing_id = slot(&mut self.dfbl).map(|fb| fb.id);
        *slot(&mut self.dfbl) = Some(FrameBuffer {
            id: existing_id.unwrap_or(id),
            depth_attachment: depth.map(|t| t.id),
            color_attachment: color.map(|t| t.id),
        });
    }

    /// Free framebuffers and owned textures; optionally free engine
    /// instances too. Viewport-owned color/overlay/depth textures
    /// survive; in-front depth is always freed.
    pub fn clear(&mut self, free_instance_data: bool) {
        self.dfbl = DefaultFramebufferList::default();
        if !self.from_viewport {
            self.dtxl.color = None;
            self.dtxl.color_overlay = None;
            self.dtxl.depth = None;
        }
        self.dtxl.depth_in_front = None;
        if free_instance_data {
            for engine in &mut self.engines {
                if engine.instance_id.is_some() {
                    engine.free_instance();
                }
            }
        }
    }

    /// Resize guard: a size change invalidates the texture list
    /// (but not engine instances).
    pub fn texture_list_size_validate(&mut self, size: [i32; 2]) {
        if self.texture_list_size != size {
            self.clear(false);
            self.texture_list_size = size;
        }
    }
}

impl Drop for DrwViewData {
    fn drop(&mut self) {
        self.clear(true);
        self.manager = None;
    }
}

/// Viewport textures for the active (stereo) view. Depth is shared
/// between both views.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuViewport {
    pub active_view: i32,
    pub depth_texture: Texture,
    pub color_textures: [Texture; 2],
    pub overlay_textures: [Texture; 2],
}

impl GpuViewport {
    pub fn color_texture(&self) -> Texture {
        self.color_textures[self.active_view as usize]
    }
    pub fn overlay_texture(&self) -> Texture {
        self.overlay_textures[self.active_view as usize]
    }
}

/// Adopt the viewport's textures and configure the default
/// framebuffers around them. Note the in-front framebuffer is not
/// configured here; it is built on demand elsewhere.
pub fn drw_view_data_default_lists_from_viewport(
    view_data: &mut DrwViewData,
    viewport: &GpuViewport,
) {
    view_data.from_viewport = true;
    view_data.dtxl.depth = Some(viewport.depth_texture);
    view_data.dtxl.color = Some(viewport.color_texture());
    view_data.dtxl.color_overlay = Some(viewport.overlay_texture());

    let (depth, color, overlay) = (view_data.dtxl.depth, view_data.dtxl.color, view_data.dtxl.color_overlay);
    view_data.ensure_framebuffer(|l| &mut l.default_fb, depth, color);
    view_data.ensure_framebuffer(|l| &mut l.overlay_fb, depth, overlay);
    view_data.ensure_framebuffer(|l| &mut l.depth_only_fb, depth, None);
    view_data.ensure_framebuffer(|l| &mut l.color_only_fb, None, color);
    view_data.ensure_framebuffer(|l| &mut l.overlay_only_fb, None, overlay);
}

/// Per-frame reset: engines become unused, compositor pass textures
/// return to the pool.
pub fn drw_view_data_reset(view_data: &mut DrwViewData) {
    for engine in &mut view_data.engines {
        if engine.instance_id.is_some() && engine.used {
            engine.used = false;
        }
    }
    for (_, texture) in &mut view_data.viewport_compositor_passes {
        texture.release();
    }
    view_data.viewport_compositor_passes.clear();
}

/// Free engine instances that were not used this frame.
pub fn drw_view_data_free_unused(view_data: &mut DrwViewData) {
    for engine in &mut view_data.engines {
        if engine.instance_id.is_some() && !engine.used {
            engine.free_instance();
        }
    }
}

/// The active view data's manager. Upstream asserts it exists.
pub fn drw_manager_get(active: &DrwViewData) -> Manager {
    active.manager.expect("active view data has a manager")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn viewport() -> GpuViewport {
        GpuViewport {
            active_view: 1,
            depth_texture: Texture { id: 10 },
            color_textures: [Texture { id: 11 }, Texture { id: 12 }],
            overlay_textures: [Texture { id: 13 }, Texture { id: 14 }],
        }
    }

    #[test]
    fn viewport_lists_configure_framebuffers() {
        let mut data = DrwViewData::new(1);
        drw_view_data_default_lists_from_viewport(&mut data, &viewport());
        assert!(data.from_viewport);
        assert_eq!(data.dtxl.color.unwrap().id, 12);
        assert_eq!(data.dfbl.default_fb.unwrap().depth_attachment, Some(10));
        assert_eq!(data.dfbl.default_fb.unwrap().color_attachment, Some(12));
        assert_eq!(data.dfbl.overlay_fb.unwrap().color_attachment, Some(14));
        assert_eq!(data.dfbl.depth_only_fb.unwrap().color_attachment, None);
        assert_eq!(data.dfbl.color_only_fb.unwrap().depth_attachment, None);
        assert_eq!(data.dfbl.overlay_only_fb.unwrap().color_attachment, Some(14));
        assert!(data.dfbl.in_front_fb.is_none());
    }

    #[test]
    fn clear_respects_viewport_ownership() {
        let mut data = DrwViewData::new(1);
        drw_view_data_default_lists_from_viewport(&mut data, &viewport());
        data.dtxl.depth_in_front = Some(Texture { id: 99 });
        data.clear(false);
        assert!(data.dfbl.default_fb.is_none());
        assert!(data.dtxl.color.is_some());
        assert!(data.dtxl.depth_in_front.is_none());

        data.from_viewport = false;
        data.clear(false);
        assert!(data.dtxl.color.is_none());
    }

    #[test]
    fn size_validate_and_engine_lifetime() {
        let mut data = DrwViewData::new(7);
        data.texture_list_size_validate([800, 600]);
        assert_eq!(data.texture_list_size, [800, 600]);
        data.engines[0] = EnginePointer { instance_id: Some(1), used: true };
        data.engines[1] = EnginePointer { instance_id: Some(2), used: false };
        data.viewport_compositor_passes
            .push(("pass".into(), TextureFromPool { texture: Some(Texture { id: 5 }), released: false }));

        drw_view_data_reset(&mut data);
        assert!(!data.engines[0].used);
        assert!(data.viewport_compositor_passes.is_empty());

        drw_view_data_free_unused(&mut data);
        assert!(data.engines[0].instance_id.is_none());
        assert!(data.engines[1].instance_id.is_none());
        assert_eq!(drw_manager_get(&data).id, 7);
    }
}
