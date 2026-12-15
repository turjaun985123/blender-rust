//! Rust port of the per-view draw data declarations.
//!
//! One `DrwViewData` exists per viewport/render: it owns the default
//! framebuffers/textures, one instance slot per draw engine, the
//! compositor pass textures, and the draw manager.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_view_data.hh";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written";

pub const GPU_INFO_SIZE: usize = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameBuffer {
    pub id: u64,
    pub depth_attachment: Option<u64>,
    pub color_attachment: Option<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Texture {
    pub id: u64,
    pub width: i32,
    pub height: i32,
}

/// Texture borrowed from the pool; releasing returns it.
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

/// Draw manager identity (the manager itself is its own module).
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

/// One engine slot: an optional instance and whether it was used
/// during the last draw.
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

/// Engine slots in upstream declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineKind {
    Eevee,
    Workbench,
    External,
    Image,
    GreasePencil,
    Overlay,
    ObjectSelect,
    EditSelect,
    EditSelectDebug,
    Compositor,
}

/// Iteration order of `foreach_engine`. Note this differs from
/// declaration order: grease pencil and compositor run before the
/// overlay/select engines.
pub const FOREACH_ENGINE_ORDER: [EngineKind; 10] = [
    EngineKind::Eevee,
    EngineKind::Workbench,
    EngineKind::External,
    EngineKind::Image,
    EngineKind::EditSelectDebug,
    EngineKind::GreasePencil,
    EngineKind::Compositor,
    EngineKind::Overlay,
    EngineKind::ObjectSelect,
    EngineKind::EditSelect,
];

#[derive(Clone, Debug, Default)]
pub struct DrwViewData {
    pub dfbl: DefaultFramebufferList,
    pub dtxl: DefaultTextureList,
    /// Textures belong to the viewport and must not be freed here.
    pub from_viewport: bool,
    pub texture_list_size: [i32; 2],

    pub eevee: EnginePointer,
    pub workbench: EnginePointer,
    pub external: EnginePointer,
    pub image: EnginePointer,
    pub grease_pencil: EnginePointer,
    pub overlay: EnginePointer,
    pub object_select: EnginePointer,
    pub edit_select: EnginePointer,
    pub edit_select_debug: EnginePointer,
    pub compositor: EnginePointer,

    pub viewport_compositor_passes: Vec<(String, TextureFromPool)>,
    pub manager: Option<Manager>,
}

impl DrwViewData {
    pub fn new(manager_id: u64) -> Self {
        Self { manager: Some(Manager { id: manager_id }), ..Default::default() }
    }

    pub fn engine(&self, kind: EngineKind) -> &EnginePointer {
        match kind {
            EngineKind::Eevee => &self.eevee,
            EngineKind::Workbench => &self.workbench,
            EngineKind::External => &self.external,
            EngineKind::Image => &self.image,
            EngineKind::GreasePencil => &self.grease_pencil,
            EngineKind::Overlay => &self.overlay,
            EngineKind::ObjectSelect => &self.object_select,
            EngineKind::EditSelect => &self.edit_select,
            EngineKind::EditSelectDebug => &self.edit_select_debug,
            EngineKind::Compositor => &self.compositor,
        }
    }

    pub fn engine_mut(&mut self, kind: EngineKind) -> &mut EnginePointer {
        match kind {
            EngineKind::Eevee => &mut self.eevee,
            EngineKind::Workbench => &mut self.workbench,
            EngineKind::External => &mut self.external,
            EngineKind::Image => &mut self.image,
            EngineKind::GreasePencil => &mut self.grease_pencil,
            EngineKind::Overlay => &mut self.overlay,
            EngineKind::ObjectSelect => &mut self.object_select,
            EngineKind::EditSelect => &mut self.edit_select,
            EngineKind::EditSelectDebug => &mut self.edit_select_debug,
            EngineKind::Compositor => &mut self.compositor,
        }
    }

    /// Visit every engine slot in upstream iteration order.
    pub fn foreach_engine<F: FnMut(EngineKind, &mut EnginePointer)>(&mut self, mut callback: F) {
        for kind in FOREACH_ENGINE_ORDER {
            // Split the borrow by going through a raw slot lookup each
            // time; kinds are distinct so no slot is visited twice.
            let slot = self.engine_mut(kind);
            callback(kind, slot);
        }
    }

    /// Visit only engines with a live, used instance.
    pub fn foreach_enabled_engine<F: FnMut(EngineKind, &mut EnginePointer)>(
        &mut self,
        mut callback: F,
    ) {
        self.foreach_engine(|kind, slot| {
            if slot.instance_id.is_none() || !slot.used {
                return;
            }
            callback(kind, slot);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foreach_order_and_enabled_filter() {
        let mut data = DrwViewData::new(1);
        data.eevee = EnginePointer { instance_id: Some(1), used: true };
        data.overlay = EnginePointer { instance_id: Some(2), used: false };
        data.compositor = EnginePointer { instance_id: Some(3), used: true };

        let mut visited = Vec::new();
        data.foreach_engine(|kind, _| visited.push(kind));
        assert_eq!(visited, FOREACH_ENGINE_ORDER.to_vec());

        let mut enabled = Vec::new();
        data.foreach_enabled_engine(|kind, _| enabled.push(kind));
        assert_eq!(enabled, vec![EngineKind::Eevee, EngineKind::Compositor]);
    }
}
