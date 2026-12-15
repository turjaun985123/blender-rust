//! Rust conversion of upstream Blender `source/blender/gpu/metal/mtl_framebuffer.mm` (commit 7d892b4e).
//! Backend logic over stand-in handles; native Metal calls recorded as actions.
//! No verbatim upstream code.
#![allow(dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_framebuffer.mm";
pub const ORIGINAL_LINES: u32 = 1965;
pub const STATUS: &str = "written-partial: native render-pass descriptor/blit encoder calls recorded as actions; attachment, clear, load/store and validation logic mirrored on CPU";

//! Framebuffer implementation: attachment management, clear state,
//! load/store configuration caching, validation, readback/blit recording.
pub const GPU_FB_MAX_COLOR_ATTACHMENT: usize = 8;
pub const MTL_FB_CONFIG_MAX: usize = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuLoadOp { DontCare, Load, Clear }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuStoreOp { DontCare, Store }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuAttachmentType { Color(u32), Depth, Stencil }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuLoadStore { pub load: Option<GpuLoadOp>, pub store: Option<GpuStoreOp> }
pub mod fb_bits { pub const COLOR: u32 = 1; pub const DEPTH: u32 = 2;
    pub const STENCIL: u32 = 4; }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MtlAttachment { pub used: bool, pub ignored: bool,
    pub load_action: GpuLoadOp, pub store_action: GpuStoreOp,
    pub mip: u32, pub slice: u32, pub texture: u64,
    pub width: i32, pub height: i32, pub format: u32, pub sample_count: u32,
    pub clear_color: [f64; 4], pub clear_depth: f32, pub clear_stencil: u32 }
impl Default for MtlAttachment {
    fn default() -> Self { Self { used: false, ignored: false,
        load_action: GpuLoadOp::DontCare, store_action: GpuStoreOp::DontCare,
        mip: 0, slice: 0, texture: 0, width: 0, height: 0, format: 0,
        sample_count: 1, clear_color: [0.0; 4], clear_depth: 1.0, clear_stencil: 0 } }
}
impl MtlAttachment {
    fn sized_width(&self) -> i32 { (self.width >> self.mip).max(1) }
    fn sized_height(&self) -> i32 { (self.height >> self.mip).max(1) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderPassConfig { pub color: Vec<Option<MtlAttachment>>,
    pub depth: Option<MtlAttachment>, pub stencil: Option<MtlAttachment>,
    pub width: i32, pub height: i32, pub sample_count: u32, pub load_contents: bool }
#[derive(Clone, Debug, PartialEq)]
pub enum MtlFbAction {
    BindFramebuffer { name: String, srgb: bool },
    BeginRenderPass { width: i32, height: i32, color_count: u32 },
    EndRenderPass,
    ClearColor { slot: u32, color: [f64; 4] },
    ClearDepthStencil { depth: Option<f32>, stencil: Option<u32> },
    ReadPixels { planes: u32, x: i32, y: i32, w: i32, h: i32 },
    Blit { read_slot: u32, dst: String, planes: u32 },
    SetViewport { viewport: [i32; 4] },
}

#[derive(Clone, Debug)]
pub struct MtlFrameBuffer {
    pub context: u64, pub name: String, pub colour_attachment_count: u32,
    pub color_attachments: [MtlAttachment; GPU_FB_MAX_COLOR_ATTACHMENT],
    pub depth_attachment: MtlAttachment, pub stencil_attachment: MtlAttachment,
    pub use_multilayered_rendering: bool,
    pub is_dirty: bool, pub is_loadstore_dirty: bool, pub dirty_state_ctx: u64,
    pub has_pending_clear: bool,
    pub descriptors: [Option<RenderPassConfig>; MTL_FB_CONFIG_MAX],
    pub descriptor_dirty: [bool; MTL_FB_CONFIG_MAX],
    pub enabled_srgb: bool, pub srgb: bool,
    pub attachment_width: i32, pub attachment_height: i32,
    pub viewport: [i32; 4], pub bound: bool,
    pub actions: Vec<MtlFbAction>,
}
impl MtlFrameBuffer {
    pub fn new(context: u64, name: &str) -> Self { Self { context, name: name.into(),
        colour_attachment_count: 0,
        color_attachments: [MtlAttachment::default(); GPU_FB_MAX_COLOR_ATTACHMENT],
        depth_attachment: MtlAttachment::default(),
        stencil_attachment: MtlAttachment::default(),
        use_multilayered_rendering: false, is_dirty: true, is_loadstore_dirty: true,
        dirty_state_ctx: 0, has_pending_clear: false,
        descriptors: [None, None, None, None], descriptor_dirty: [true; MTL_FB_CONFIG_MAX],
        enabled_srgb: false, srgb: false, attachment_width: 0, attachment_height: 0,
        viewport: [0; 4], bound: false, actions: Vec::new() } }

    // -- attachment management -------------------------------------------
    fn make_attachment(texture: u64, w: i32, h: i32, format: u32,
                       mip: i32, layer: i32) -> Option<MtlAttachment> {
        if texture == 0 { return None; }
        Some(MtlAttachment { used: true, texture, width: w, height: h, format,
            mip: mip.max(0) as u32, slice: layer.max(0) as u32,
            load_action: GpuLoadOp::Load, store_action: GpuStoreOp::Store,
            ..MtlAttachment::default() })
    }
    pub fn add_color_attachment(&mut self, texture: u64, w: i32, h: i32, format: u32,
                                slot: u32, miplevel: i32, layer: i32) -> bool {
        if slot as usize >= GPU_FB_MAX_COLOR_ATTACHMENT { return false; }
        let Some(att) = Self::make_attachment(texture, w, h, format, miplevel, layer)
            else { return false };
        if !self.color_attachments[slot as usize].used {
            self.colour_attachment_count += 1;
        }
        self.color_attachments[slot as usize] = att;
        self.mark_dirty(); true
    }
    pub fn add_depth_attachment(&mut self, texture: u64, w: i32, h: i32, format: u32,
                                miplevel: i32, layer: i32) -> bool {
        let Some(att) = Self::make_attachment(texture, w, h, format, miplevel, layer)
            else { return false };
        self.depth_attachment = att; self.mark_dirty(); true
    }
    pub fn add_stencil_attachment(&mut self, texture: u64, w: i32, h: i32, format: u32,
                                  miplevel: i32, layer: i32) -> bool {
        let Some(att) = Self::make_attachment(texture, w, h, format, miplevel, layer)
            else { return false };
        self.stencil_attachment = att; self.mark_dirty(); true
    }
    pub fn remove_color_attachment(&mut self, slot: u32) -> bool {
        let Some(att) = self.color_attachments.get_mut(slot as usize) else { return false };
        if !att.used { return false; }
        *att = MtlAttachment::default();
        self.colour_attachment_count = self.colour_attachment_count.saturating_sub(1);
        self.mark_dirty(); true
    }
    pub fn remove_depth_attachment(&mut self) -> bool {
        if !self.depth_attachment.used { return false; }
        self.depth_attachment = MtlAttachment::default(); self.mark_dirty(); true
    }
    pub fn remove_stencil_attachment(&mut self) -> bool {
        if !self.stencil_attachment.used { return false; }
        self.stencil_attachment = MtlAttachment::default(); self.mark_dirty(); true
    }
    pub fn remove_all_attachments(&mut self) {
        self.color_attachments = [MtlAttachment::default(); GPU_FB_MAX_COLOR_ATTACHMENT];
        self.depth_attachment = MtlAttachment::default();
        self.stencil_attachment = MtlAttachment::default();
        self.colour_attachment_count = 0; self.mark_dirty();
    }
    pub fn has_attachment_at_slot(&self, slot: u32) -> bool {
        self.color_attachments.get(slot as usize).is_some_and(|a| a.used) }
    pub fn has_color_attachment_with_texture(&self, texture: u64) -> bool {
        self.get_color_attachment_slot_from_texture(texture) >= 0 }
    pub fn get_color_attachment_slot_from_texture(&self, texture: u64) -> i32 {
        self.color_attachments.iter().position(|a| a.used && a.texture == texture)
            .map(|i| i as i32).unwrap_or(-1) }
    pub fn has_depth_attachment(&self) -> bool { self.depth_attachment.used }
    pub fn has_stencil_attachment(&self) -> bool { self.stencil_attachment.used }
    pub fn get_attachment_count(&self) -> u32 {
        self.colour_attachment_count
            + self.depth_attachment.used as u32 + self.stencil_attachment.used as u32 }
    pub fn get_color_attachment(&self, slot: u32) -> Option<MtlAttachment> {
        self.color_attachments.get(slot as usize).copied() }
    pub fn get_depth_attachment(&self) -> MtlAttachment { self.depth_attachment }
    pub fn get_stencil_attachment(&self) -> MtlAttachment { self.stencil_attachment }

    // -- dirty / clear state ---------------------------------------------
    pub fn mark_dirty(&mut self) {
        self.is_dirty = true; self.descriptor_dirty = [true; MTL_FB_CONFIG_MAX];
        self.ensure_render_target_size();
    }
    pub fn mark_loadstore_dirty(&mut self) {
        self.is_loadstore_dirty = true; self.descriptor_dirty = [true; MTL_FB_CONFIG_MAX]; }
    pub fn mark_cleared(&mut self) { self.has_pending_clear = false; }
    pub fn mark_do_clear(&mut self) { self.has_pending_clear = true; }
    pub fn force_clear(&mut self) {
        for att in self.color_attachments.iter_mut().filter(|a| a.used) {
            att.load_action = GpuLoadOp::Clear; }
        if self.depth_attachment.used { self.depth_attachment.load_action = GpuLoadOp::Clear; }
        if self.stencil_attachment.used {
            self.stencil_attachment.load_action = GpuLoadOp::Clear; }
        self.mark_do_clear(); self.mark_loadstore_dirty();
    }
    pub fn reset_clear_state(&mut self) -> bool {
        let was = self.has_pending_clear;
        for att in self.color_attachments.iter_mut().filter(|a| a.used) {
            if att.load_action == GpuLoadOp::Clear { att.load_action = GpuLoadOp::Load; } }
        for att in [&mut self.depth_attachment, &mut self.stencil_attachment] {
            if att.used && att.load_action == GpuLoadOp::Clear {
                att.load_action = GpuLoadOp::Load; } }
        self.mark_cleared(); self.mark_loadstore_dirty();
        was
    }
    pub fn set_color_attachment_clear_color(&mut self, slot: u32,
                                            color: [f64; 4]) -> bool {
        let Some(att) = self.color_attachments.get_mut(slot as usize) else { return false };
        if !att.used { return false; }
        att.clear_color = color; att.load_action = GpuLoadOp::Clear;
        self.mark_do_clear(); true
    }
    pub fn set_depth_attachment_clear_value(&mut self, depth: f32) -> bool {
        if !self.depth_attachment.used { return false; }
        self.depth_attachment.clear_depth = depth.clamp(0.0, 1.0);
        self.depth_attachment.load_action = GpuLoadOp::Clear;
        self.mark_do_clear(); true
    }
    pub fn set_stencil_attachment_clear_value(&mut self, stencil: u32) -> bool {
        if !self.stencil_attachment.used { return false; }
        self.stencil_attachment.clear_stencil = stencil;
        self.stencil_attachment.load_action = GpuLoadOp::Clear;
        self.mark_do_clear(); true
    }
    pub fn clear(&mut self, buffers: u32, color: [f64; 4], depth: f32, stencil: u32) {
        if buffers & fb_bits::COLOR != 0 {
            for slot in 0..GPU_FB_MAX_COLOR_ATTACHMENT as u32 {
                if self.has_attachment_at_slot(slot) {
                    self.set_color_attachment_clear_color(slot, color);
                    self.actions.push(MtlFbAction::ClearColor { slot, color });
                }
            }
        }
        let d = (buffers & fb_bits::DEPTH != 0 && self.has_depth_attachment())
            .then(|| { self.set_depth_attachment_clear_value(depth); depth });
        let s = (buffers & fb_bits::STENCIL != 0 && self.has_stencil_attachment())
            .then(|| { self.set_stencil_attachment_clear_value(stencil); stencil });
        if d.is_some() || s.is_some() {
            self.actions.push(MtlFbAction::ClearDepthStencil { depth: d, stencil: s });
        }
    }
    pub fn clear_multi(&mut self, colors: &[[f64; 4]]) {
        for (slot, color) in colors.iter().enumerate() {
            if self.set_color_attachment_clear_color(slot as u32, *color) {
                self.actions.push(MtlFbAction::ClearColor {
                    slot: slot as u32, color: *color });
            }
        }
    }
    pub fn clear_attachment(&mut self, ty: GpuAttachmentType, value: [f64; 4]) {
        match ty {
            GpuAttachmentType::Color(slot) => {
                if self.set_color_attachment_clear_color(slot, value) {
                    self.actions.push(MtlFbAction::ClearColor { slot, color: value }); } }
            GpuAttachmentType::Depth => self.clear(fb_bits::DEPTH, value, value[0] as f32, 0),
            GpuAttachmentType::Stencil => self.clear(fb_bits::STENCIL, value, 1.0, value[0] as u32),
        }
    }
    // -- load/store ops ----------------------------------------------------
    pub fn set_color_loadstore_op(&mut self, slot: u32, load: GpuLoadOp,
                                  store: GpuStoreOp) -> bool {
        let Some(att) = self.color_attachments.get_mut(slot as usize) else { return false };
        if !att.used { return false; }
        att.load_action = load; att.store_action = store;
        self.mark_loadstore_dirty(); true
    }
    pub fn set_depth_loadstore_op(&mut self, load: GpuLoadOp, store: GpuStoreOp) -> bool {
        if !self.depth_attachment.used { return false; }
        self.depth_attachment.load_action = load;
        self.depth_attachment.store_action = store;
        self.mark_loadstore_dirty(); true
    }
    pub fn set_stencil_loadstore_op(&mut self, load: GpuLoadOp, store: GpuStoreOp) -> bool {
        if !self.stencil_attachment.used { return false; }
        self.stencil_attachment.load_action = load;
        self.stencil_attachment.store_action = store;
        self.mark_loadstore_dirty(); true
    }
    pub fn attachment_set_loadstore_op(&mut self, ty: GpuAttachmentType, ls: GpuLoadStore) {
        let apply = |att: &mut MtlAttachment| {
            if let Some(l) = ls.load { att.load_action = l; }
            if let Some(s) = ls.store { att.store_action = s; }
        };
        match ty {
            GpuAttachmentType::Color(slot) => {
                if let Some(att) = self.color_attachments.get_mut(slot as usize) {
                    if att.used { apply(att); } } }
            GpuAttachmentType::Depth => apply(&mut self.depth_attachment),
            GpuAttachmentType::Stencil => apply(&mut self.stencil_attachment),
        }
        self.mark_loadstore_dirty();
    }
    pub fn subpass_transition_impl(&mut self, _depth_state: u32) {
        // Metal has no subpasses: transition is a load/store refresh.
        self.mark_loadstore_dirty();
    }
    // -- sizing / validation ----------------------------------------------
    pub fn ensure_render_target_size(&mut self) {
        let first = self.color_attachments.iter().find(|a| a.used)
            .or(if self.depth_attachment.used { Some(&self.depth_attachment) } else { None });
        if let Some(att) = first {
            self.attachment_width = att.sized_width();
            self.attachment_height = att.sized_height();
            self.use_multilayered_rendering = att.slice > 0;
        } else { self.attachment_width = 0; self.attachment_height = 0; }
    }
    pub fn get_width(&self) -> i32 { self.attachment_width }
    pub fn get_height(&self) -> i32 { self.attachment_height }
    pub fn get_attachment_width(&self) -> i32 { self.attachment_width }
    pub fn get_attachment_height(&self) -> i32 { self.attachment_height }
    pub fn attachment_size_set(&mut self, w: i32, h: i32) {
        self.attachment_width = w; self.attachment_height = h; }
    pub fn validate_render_pass(&self) -> bool { self.check().is_ok() }
    pub fn check(&self) -> Result<(), String> {
        if self.get_attachment_count() == 0 {
            return Err("framebuffer has no attachments".into()); }
        let (w, h) = (self.attachment_width, self.attachment_height);
        for att in self.color_attachments.iter().filter(|a| a.used && !a.ignored) {
            if att.sized_width() != w || att.sized_height() != h {
                return Err("color attachment size mismatch".into()); }
        }
        for att in [&self.depth_attachment, &self.stencil_attachment] {
            if att.used && (att.sized_width() != w || att.sized_height() != h) {
                return Err("depth/stencil attachment size mismatch".into()); }
        }
        Ok(())
    }
    // -- bind / descriptor --------------------------------------------------
    pub fn ensure_attachments_and_viewport(&mut self) {
        self.ensure_render_target_size();
        self.viewport = [0, 0, self.attachment_width, self.attachment_height];
    }
    pub fn update_attachments(&mut self, update_viewport: bool) {
        self.ensure_render_target_size();
        if update_viewport { self.ensure_attachments_and_viewport(); }
        self.is_dirty = false;
    }
    pub fn apply_state(&mut self) {
        self.actions.push(MtlFbAction::SetViewport { viewport: self.viewport });
        self.is_loadstore_dirty = false;
    }
    fn config_index(&self, load_contents: bool) -> usize {
        (load_contents as usize) | ((self.has_pending_clear as usize) << 1) }
    pub fn bake_render_pass_descriptor(&mut self, load_contents: bool)
        -> RenderPassConfig {
        let idx = self.config_index(load_contents);
        if !self.descriptor_dirty[idx] {
            if let Some(cfg) = &self.descriptors[idx] { return cfg.clone(); }
        }
        let cfg = RenderPassConfig {
            color: self.color_attachments.iter()
                .map(|a| a.used.then_some(*a)).collect(),
            depth: self.depth_attachment.used.then_some(self.depth_attachment),
            stencil: self.stencil_attachment.used.then_some(self.stencil_attachment),
            width: self.attachment_width, height: self.attachment_height,
            sample_count: self.color_attachments.iter().find(|a| a.used)
                .map(|a| a.sample_count).unwrap_or(1),
            load_contents };
        self.descriptors[idx] = Some(cfg.clone());
        self.descriptor_dirty[idx] = false;
        cfg
    }
    pub fn bind(&mut self, enabled_srgb: bool) {
        self.enabled_srgb = enabled_srgb; self.bound = true;
        self.ensure_attachments_and_viewport();
        let cfg = self.bake_render_pass_descriptor(!self.has_pending_clear);
        self.actions.push(MtlFbAction::BindFramebuffer {
            name: self.name.clone(), srgb: enabled_srgb });
        self.actions.push(MtlFbAction::BeginRenderPass { width: cfg.width,
            height: cfg.height, color_count: self.colour_attachment_count });
        self.apply_state();
        self.is_dirty = false;
    }
    // -- readback / blit -----------------------------------------------------
    pub fn read(&mut self, planes: u32, x: i32, y: i32, w: i32, h: i32) {
        self.actions.push(MtlFbAction::ReadPixels { planes, x, y, w, h }); }
    pub fn blit(&mut self, read_slot: u32, dst_name: &str, planes: u32) {
        self.actions.push(MtlFbAction::Blit {
            read_slot, dst: dst_name.into(), planes }); }
    pub fn blit_to(&mut self, planes: u32, dst: &mut MtlFrameBuffer) {
        let name = dst.name.clone();
        self.blit(0, &name, planes);
        dst.mark_dirty();
    }
}
impl Drop for MtlFrameBuffer { fn drop(&mut self) { /* stand-in handles */ } }

#[cfg(test)]
mod tests { use super::*;
    fn fb() -> MtlFrameBuffer {
        let mut fb = MtlFrameBuffer::new(1, "fb");
        assert!(fb.add_color_attachment(10, 64, 32, 80, 0, 0, 0));
        assert!(fb.add_depth_attachment(11, 64, 32, 252, 0, 0));
        fb
    }
    #[test] fn attachments_and_check() {
        let mut fb = fb();
        assert_eq!(fb.get_attachment_count(), 2);
        assert_eq!((fb.get_width(), fb.get_height()), (64, 32));
        assert!(fb.check().is_ok());
        assert_eq!(fb.get_color_attachment_slot_from_texture(10), 0);
        assert!(!fb.add_color_attachment(0, 64, 32, 80, 1, 0, 0)); // null texture
        fb.add_color_attachment(12, 16, 16, 80, 1, 0, 0);
        assert!(fb.check().is_err()); // size mismatch
        assert!(fb.remove_color_attachment(1)); assert!(fb.check().is_ok());
    }
    #[test] fn clear_and_descriptor_cache() {
        let mut fb = fb();
        fb.clear(fb_bits::COLOR | fb_bits::DEPTH, [1.0, 0.0, 0.0, 1.0], 0.5, 0);
        assert!(fb.has_pending_clear);
        assert_eq!(fb.color_attachments[0].clear_color, [1.0, 0.0, 0.0, 1.0]);
        fb.bind(true); assert!(fb.bound && fb.enabled_srgb);
        let cfg = fb.bake_render_pass_descriptor(false);
        assert_eq!(cfg.color.len(), 8); assert!(cfg.depth.is_some());
        assert!(fb.reset_clear_state()); assert!(!fb.has_pending_clear);
        fb.clear_multi(&[[0.0; 4]]);
        assert!(fb.has_pending_clear);
    }
}
