//! Rust mirror of `source/blender/gpu/opengl/gl_framebuffer.cc`.
//! Attachment management, subpass transitions, clear/read/blit logic
//! over stand-ins; GL calls recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_framebuffer.cc";
pub const ORIGINAL_LINES: u32 = 637;
pub const STATUS: &str =
    "written-partial: real GL FBO/context/state-manager interaction replaced by recorded actions over stand-in attachments";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_NONE: GlEnum = 0;
pub const GL_FRAMEBUFFER: GlEnum = 0x8D40;
pub const GL_READ_FRAMEBUFFER: GlEnum = 0x8CA8;
pub const GL_DRAW_FRAMEBUFFER: GlEnum = 0x8CA9;
pub const GL_COLOR: GlEnum = 0x1800;
pub const GL_DEPTH_ATTACHMENT: GlEnum = 0x8D00;
pub const GL_DEPTH_STENCIL_ATTACHMENT: GlEnum = 0x821A;
pub const GL_COLOR_ATTACHMENT0: GlEnum = 0x8CE0;
pub const GL_TEXTURE_CUBE_MAP_POSITIVE_X: GlEnum = 0x8515;
pub const GL_FRAMEBUFFER_DEFAULT_WIDTH: GlEnum = 0x9310;
pub const GL_FRAMEBUFFER_DEFAULT_HEIGHT: GlEnum = 0x9311;
pub const GL_FRAMEBUFFER_SRGB: GlEnum = 0x8DB9;
pub const GL_SCISSOR_TEST: GlEnum = 0x0C11;
pub const GL_DEPTH_BUFFER_BIT: u32 = 0x0100;
pub const GL_STENCIL_BUFFER_BIT: u32 = 0x0400;
pub const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
pub const GL_NEAREST: GlEnum = 0x2600;
pub const GL_RED: GlEnum = 0x1903;
pub const GL_RG: GlEnum = 0x8227;
pub const GL_RGB: GlEnum = 0x1907;
pub const GL_RGBA: GlEnum = 0x1908;
pub const GL_RED_INTEGER: GlEnum = 0x8D94;
pub const GL_DEPTH_COMPONENT: GlEnum = 0x1902;
pub const GL_UNSIGNED_INT: GlEnum = 0x1405;
pub const GL_FRAMEBUFFER_COMPLETE: GlEnum = 0x8CD5;
pub const FB_MAX_ATTACHMENT: usize = 10;
pub const FB_MAX_COLOR: usize = 8;
pub const MAX_VIEWPORTS: usize = 16;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum AttachmentType {
    #[default] Depth = 0, DepthStencil = 1,
    Color0 = 2, Color1 = 3, Color2 = 4, Color3 = 5,
    Color4 = 6, Color5 = 7, Color6 = 8, Color7 = 9, Max = 10,
}
impl AttachmentType {
    pub fn from_index(i: usize) -> Option<Self> {
        [Self::Depth, Self::DepthStencil, Self::Color0, Self::Color1, Self::Color2,
         Self::Color3, Self::Color4, Self::Color5, Self::Color6, Self::Color7]
            .get(i).copied()
    }
    pub fn to_gl(self) -> GlEnum {
        match self {
            Self::Depth => GL_DEPTH_ATTACHMENT,
            Self::DepthStencil => GL_DEPTH_STENCIL_ATTACHMENT,
            Self::Max => GL_COLOR_ATTACHMENT0,
            c => GL_COLOR_ATTACHMENT0 + (c as u32 - 2),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bits(pub u32);
impl Bits {
    pub const DEPTH: Self = Self(1); pub const STENCIL: Self = Self(2); pub const COLOR: Self = Self(4);
    pub fn has(self, o: Self) -> bool { self.0 & o.0 != 0 }
    pub fn to_gl(self) -> u32 {
        (if self.has(Self::DEPTH) { GL_DEPTH_BUFFER_BIT } else { 0 })
            | (if self.has(Self::STENCIL) { GL_STENCIL_BUFFER_BIT } else { 0 })
            | (if self.has(Self::COLOR) { GL_COLOR_BUFFER_BIT } else { 0 })
    }
}
impl std::ops::BitOr for Bits { type Output = Self;
    fn bitor(self, r: Self) -> Self { Self(self.0 | r.0) } }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attachment { pub tex_id: GlUint, pub mip: i32, pub layer: i32,
    pub is_cube: bool, pub is_array: bool, pub is_srgb: bool, pub mip_size: [i32; 2],
    pub format_flag: u32 }
impl Attachment { pub const NONE: Self = Self { tex_id: 0, mip: 0, layer: -1,
    is_cube: false, is_array: false, is_srgb: false, mip_size: [0, 0], format_flag: 0 }; }
pub const FORMAT_FLOAT: u32 = 1 << 0;
pub const FORMAT_NORMALIZED_INTEGER: u32 = 1 << 1;
pub const FORMAT_INTEGER: u32 = 1 << 2;
pub const FORMAT_SIGNED: u32 = 1 << 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AttachmentState { #[default] None, Read, Write }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoadAction { #[default] Load, Clear, DontCare }
#[derive(Clone, Copy, Debug, Default)]
pub struct LoadStore { pub load_action: LoadAction, pub clear_value: [f64; 4] }

/// Saved draw state clear operations restore afterwards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SavedState { pub write_mask: u32, pub stencil_mask: u32, pub stencil_test: i32 }

#[derive(Clone, Debug, PartialEq)]
pub enum GlAction {
    GenFramebuffers { fbo: GlUint },
    DeleteFramebuffers { fbo: GlUint },
    ContextFboFree { fbo: GlUint },
    RestoreDefaultFramebuffer,
    BindFramebuffer { target: GlEnum, fbo: GlUint },
    ObjectLabel { fbo: GlUint, name: String },
    CheckFramebufferStatus { target: GlEnum },
    FramebufferTexture { attachment: GlEnum, tex: GlUint, mip: i32 },
    FramebufferTexture2D { attachment: GlEnum, tex_target: GlEnum, tex: GlUint, mip: i32 },
    FramebufferTextureLayer { attachment: GlEnum, tex: GlUint, mip: i32, layer: i32 },
    FramebufferParameteri { pname: GlEnum, value: i32 },
    DrawBuffers { buffers: [GlEnum; FB_MAX_COLOR] },
    DrawBuffer { buffer: GlEnum },
    ReadBuffer { buffer: GlEnum },
    Viewport { rect: [i32; 4] },
    ViewportArray { rects: [[f32; 4]; MAX_VIEWPORTS] },
    Scissor { rect: [i32; 4] },
    Enable { cap: GlEnum },
    Disable { cap: GlEnum },
    SetFramebufferSrgbTarget { enabled: bool },
    DepthMask { write: bool },
    ColorMask { rgba: [bool; 4] },
    WriteMask { mask: u32 },
    StencilWriteMask { mask: u32 },
    StencilTest { test: i32 },
    ClearColor { rgba: [f32; 4] },
    ClearDepth { depth: f32 },
    ClearStencil { stencil: i32 },
    Clear { mask: u32 },
    ClearBufferFv { slot: i32, value: [f32; 4] },
    ClearBufferIv { slot: i32, value: [i32; 4] },
    ClearBufferUiv { slot: i32, value: [u32; 4] },
    ApplyState,
    ReadPixels { area: [i32; 4], format: GlEnum, ty: GlEnum },
    BlitFramebuffer { src: [i32; 4], dst: [i32; 4], mask: u32, filter: GlEnum },
    FramebufferFetchBarrier,
    TextureBarrier,
    TextureBind { tex: GlUint, unit: i32 },
    DetachTexture { tex: GlUint },
}

/// Context capabilities the upstream branches on.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContextCaps {
    pub unused_fb_slot_workaround: bool,
    pub framebuffer_fetch_support: bool,
    pub texture_barrier_support: bool,
    pub debug_gpu: bool,
}

/// `GLFrameBuffer`.
#[derive(Clone, Debug)]
pub struct GlFrameBuffer {
    pub name: String,
    fbo_id: GlUint,
    pub context_id: i32,
    gl_attachments: [GlEnum; FB_MAX_COLOR],
    pub attachments: [Attachment; FB_MAX_ATTACHMENT],
    tmp_detached: [Attachment; FB_MAX_ATTACHMENT],
    immutable: bool,
    srgb: bool,
    enabled_srgb: bool,
    pub width: i32,
    pub height: i32,
    pub viewport: [[i32; 4]; MAX_VIEWPORTS],
    pub scissor: [i32; 4],
    pub multi_viewport: bool,
    pub scissor_test: bool,
    dirty_attachments: bool,
    dirty_state: bool,
    color_attachment_bits: u32,
    pub actions: Vec<GlAction>,
}
impl GlFrameBuffer {
    /// Conventional framebuffer; GL object created just-in-time.
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), fbo_id: 0, context_id: -1,
               gl_attachments: [0; FB_MAX_COLOR],
               attachments: [Attachment::NONE; FB_MAX_ATTACHMENT],
               tmp_detached: [Attachment::NONE; FB_MAX_ATTACHMENT],
               immutable: false, srgb: false, enabled_srgb: false,
               width: 0, height: 0, viewport: [[0; 4]; MAX_VIEWPORTS],
               scissor: [0; 4], multi_viewport: false, scissor_test: false,
               dirty_attachments: true, dirty_state: true,
               color_attachment_bits: 0, actions: Vec::new() }
    }
    /// Internal window framebuffer (immutable).
    pub fn new_internal(name: &str, context_id: i32, target: GlEnum,
                        fbo: GlUint, w: i32, h: i32) -> Self {
        let mut fb = Self::new(name);
        fb.context_id = context_id;
        fb.immutable = true;
        fb.fbo_id = fbo;
        fb.gl_attachments[0] = target;
        fb.color_attachment_bits |= 1 << (AttachmentType::Color0 as u32);
        fb.dirty_attachments = false;
        fb.width = w; fb.height = h; fb.srgb = false;
        fb.viewport[0] = [0, 0, w, h];
        fb.scissor = [0, 0, w, h];
        if fbo != 0 {
            fb.actions.push(GlAction::ObjectLabel { fbo, name: name.into() });
        }
        fb
    }
    /// Destructor: context may be gone, foreign, or current; restore the
    /// default framebuffer if this one was active (and not back-left).
    pub fn destroy(&mut self, has_context: bool, context_valid: bool,
                   is_current_context: bool, is_active: bool, is_back_left: bool) {
        if !has_context || !context_valid { return; }
        if is_current_context {
            self.actions.push(GlAction::DeleteFramebuffers { fbo: self.fbo_id });
        } else {
            self.actions.push(GlAction::ContextFboFree { fbo: self.fbo_id });
        }
        if is_active && !is_back_left {
            debug_assert!(is_current_context);
            self.actions.push(GlAction::RestoreDefaultFramebuffer);
        }
    }
    fn init(&mut self, context_id: i32, next_id: &mut dyn FnMut() -> GlUint) {
        self.context_id = context_id;
        self.fbo_id = next_id();
        self.actions.push(GlAction::GenFramebuffers { fbo: self.fbo_id });
        // Binding before labelling is needed on some drivers.
        self.actions.push(GlAction::BindFramebuffer { target: GL_FRAMEBUFFER, fbo: self.fbo_id });
        self.actions.push(GlAction::ObjectLabel { fbo: self.fbo_id, name: self.name.clone() });
    }
    pub fn attachment_set(&mut self, ty: AttachmentType, att: Attachment) {
        self.attachments[ty as usize] = att;
        self.dirty_attachments = true;
    }
    pub fn fbo_id(&self) -> GlUint { self.fbo_id }
    pub fn gl_attachments(&self) -> [GlEnum; FB_MAX_COLOR] { self.gl_attachments }
    pub fn is_immutable(&self) -> bool { self.immutable }
    pub fn is_srgb(&self) -> bool { self.srgb }

    /// `check`: status name table; error text is
    /// `gpu::FrameBuffer: <name> status <STATUS>`.
    pub fn check(&mut self, status: GlEnum) -> Result<(), String> {
        self.actions.push(GlAction::CheckFramebufferStatus { target: GL_FRAMEBUFFER });
        if status == GL_FRAMEBUFFER_COMPLETE { return Ok(()); }
        let err = match status {
            0x8CD6 => "GL_FRAMEBUFFER_INCOMPLETE_ATTACHMENT",
            0x8CD7 => "GL_FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT",
            0x8CDD => "GL_FRAMEBUFFER_UNSUPPORTED",
            0x8CDB => "GL_FRAMEBUFFER_INCOMPLETE_DRAW_BUFFER",
            0x8CDC => "GL_FRAMEBUFFER_INCOMPLETE_READ_BUFFER",
            0x8D56 => "GL_FRAMEBUFFER_INCOMPLETE_MULTISAMPLE",
            0x8DA8 => "GL_FRAMEBUFFER_INCOMPLETE_LAYER_TARGETS",
            0x8219 => "GL_FRAMEBUFFER_UNDEFINED",
            _ => "unknown",
        };
        Err(format!("gpu::FrameBuffer: {} status {}\n", self.name, err))
    }

    /// `update_attachments`: reverse iteration finds the first color
    /// texture (depth only if no color) for size/sRGB; cube faces attach
    /// via Texture2D, layers via TextureLayer; depth-stencil stops the
    /// scan so depth does not override it.
    pub fn update_attachments(&mut self, caps: ContextCaps) {
        debug_assert!(!self.immutable);
        let mut first: Option<AttachmentType> = None;
        for idx in (0..FB_MAX_ATTACHMENT).rev() {
            let ty = AttachmentType::from_index(idx).unwrap();
            let att = self.attachments[idx];
            let gl_att = ty.to_gl();
            if idx >= AttachmentType::Color0 as usize {
                self.gl_attachments[idx - 2] = if att.tex_id != 0 { gl_att } else { GL_NONE };
                if att.tex_id != 0 { first = Some(ty); }
            } else if first.is_none() && att.tex_id != 0 {
                first = Some(ty);
            }
            if att.tex_id == 0 {
                self.actions.push(GlAction::FramebufferTexture {
                    attachment: gl_att, tex: 0, mip: 0 });
                continue;
            }
            if att.layer > -1 && att.is_cube && !att.is_array {
                self.actions.push(GlAction::FramebufferTexture2D { attachment: gl_att,
                    tex_target: GL_TEXTURE_CUBE_MAP_POSITIVE_X + att.layer as u32,
                    tex: att.tex_id, mip: att.mip });
            } else if att.layer > -1 {
                self.actions.push(GlAction::FramebufferTextureLayer { attachment: gl_att,
                    tex: att.tex_id, mip: att.mip, layer: att.layer });
            } else {
                self.actions.push(GlAction::FramebufferTexture {
                    attachment: gl_att, tex: att.tex_id, mip: att.mip });
            }
            if ty == AttachmentType::DepthStencil { break; }
        }
        if caps.unused_fb_slot_workaround {
            // Fill empty slots with the next occupied texture (artifacts
            // on some hardware otherwise).
            let mut gl_tex = 0;
            for i in (0..FB_MAX_COLOR).rev() {
                let att = self.attachments[i + 2];
                if att.tex_id != 0 {
                    gl_tex = att.tex_id;
                } else if gl_tex != 0 {
                    let gl_att = AttachmentType::from_index(i + 2).unwrap().to_gl();
                    self.gl_attachments[i] = gl_att;
                    self.actions.push(GlAction::FramebufferTexture {
                        attachment: gl_att, tex: gl_tex, mip: 0 });
                }
            }
        }
        if let Some(ty) = first {
            let att = self.attachments[ty as usize];
            self.width = att.mip_size[0];
            self.height = att.mip_size[1];
            self.srgb = att.is_srgb;
        } else {
            self.actions.push(GlAction::FramebufferParameteri {
                pname: GL_FRAMEBUFFER_DEFAULT_WIDTH, value: self.width });
            self.actions.push(GlAction::FramebufferParameteri {
                pname: GL_FRAMEBUFFER_DEFAULT_HEIGHT, value: self.height });
        }
        self.dirty_attachments = false;
        self.actions.push(GlAction::DrawBuffers { buffers: self.gl_attachments });
    }

    /// `subpass_transition_impl`: three strategies by capability —
    /// framebuffer-fetch barrier, texture barrier + draw-buffer masking,
    /// or detach/reattach emulation.
    pub fn subpass_transition(&mut self, depth_state: AttachmentState,
                              color_states: &[AttachmentState], caps: ContextCaps) {
        self.actions.push(GlAction::DepthMask {
            write: depth_state == AttachmentState::Write });
        let any_read = color_states.contains(&AttachmentState::Read);
        if caps.framebuffer_fetch_support {
            if any_read { self.actions.push(GlAction::FramebufferFetchBarrier); }
        } else if caps.texture_barrier_support {
            if any_read { self.actions.push(GlAction::TextureBarrier); }
            let mut buffers = [GL_NONE; FB_MAX_COLOR];
            for (i, state) in color_states.iter().enumerate() {
                let ty = AttachmentType::from_index(i + 2).unwrap();
                let att = self.attachments[i + 2];
                if *state == AttachmentState::Read {
                    self.tmp_detached[i + 2] = att; // bypass feedback check
                    self.actions.push(GlAction::TextureBind { tex: att.tex_id, unit: i as i32 });
                } else {
                    self.tmp_detached[i + 2] = Attachment::NONE;
                }
                buffers[i] = if att.tex_id != 0 && *state == AttachmentState::Write {
                    ty.to_gl()
                } else { GL_NONE };
            }
            self.actions.push(GlAction::DrawBuffers { buffers });
        } else {
            for (i, state) in color_states.iter().enumerate() {
                match state {
                    AttachmentState::Write => {
                        if self.tmp_detached[i + 2].tex_id != 0 {
                            let att = self.tmp_detached[i + 2];
                            self.attachment_set(
                                AttachmentType::from_index(i + 2).unwrap(), att);
                            self.tmp_detached[i + 2] = Attachment::NONE;
                        }
                    }
                    AttachmentState::Read => {
                        self.tmp_detached[i + 2] = self.attachments[i + 2];
                        let tex = self.tmp_detached[i + 2].tex_id;
                        self.actions.push(GlAction::DetachTexture { tex });
                        self.actions.push(GlAction::TextureBind { tex, unit: i as i32 });
                        self.dirty_attachments = true;
                    }
                    AttachmentState::None => {}
                }
            }
            if self.dirty_attachments { self.update_attachments(caps); }
        }
    }

    /// `attachment_set_loadstore_op`: only clear-on-load is implemented.
    pub fn attachment_set_loadstore_op(&mut self, ty: AttachmentType, ls: LoadStore,
                                       caps: ContextCaps, saved: SavedState) {
        if ls.load_action != LoadAction::Clear { return; }
        if self.tmp_detached[ty as usize].tex_id != 0 {
            if caps.framebuffer_fetch_support {
                // No-op.
            } else if caps.texture_barrier_support {
                self.tmp_detached = [Attachment::NONE; FB_MAX_ATTACHMENT];
                self.actions.push(GlAction::DrawBuffers { buffers: self.gl_attachments });
            } else {
                self.tmp_detached[ty as usize] = Attachment::NONE;
                self.attachment_set(ty, Attachment::NONE);
                self.update_attachments(caps);
            }
        }
        self.clear_attachment(ty, ls.clear_value, saved);
    }

    /// `apply_state`: viewport(s) + scissor when dirty.
    pub fn apply_state(&mut self) {
        if !self.dirty_state { return; }
        if !self.multi_viewport {
            self.actions.push(GlAction::Viewport { rect: self.viewport[0] });
        } else {
            let mut rects = [[0f32; 4]; MAX_VIEWPORTS];
            for i in 0..MAX_VIEWPORTS {
                for j in 0..4 { rects[i][j] = self.viewport[i][j] as f32; }
            }
            self.actions.push(GlAction::ViewportArray { rects });
        }
        self.actions.push(GlAction::Scissor { rect: self.scissor });
        self.actions.push(if self.scissor_test {
            GlAction::Enable { cap: GL_SCISSOR_TEST }
        } else {
            GlAction::Disable { cap: GL_SCISSOR_TEST }
        });
        self.dirty_state = false;
    }
    pub fn mark_dirty_state(&mut self) { self.dirty_state = true; }
    pub fn viewport_reset(&mut self) {
        self.viewport[0] = [0, 0, self.width, self.height];
        self.dirty_state = true;
    }
    pub fn scissor_reset(&mut self) {
        self.scissor = [0, 0, self.width, self.height];
        self.dirty_state = true;
    }

    /// `bind`: JIT init, cross-context guard, attachment refresh,
    /// sRGB toggle. Returns whether this became the active framebuffer.
    pub fn bind(&mut self, enabled_srgb: bool, current_context_id: i32,
                is_active: bool, caps: ContextCaps,
                next_id: &mut dyn FnMut() -> GlUint) -> bool {
        if !self.immutable && self.fbo_id == 0 {
            self.init(current_context_id, next_id);
        }
        if self.context_id != current_context_id {
            debug_assert!(false, "framebuffer used in multiple contexts");
            return false;
        }
        if !is_active {
            self.actions.push(GlAction::BindFramebuffer {
                target: GL_FRAMEBUFFER, fbo: self.fbo_id });
            if self.immutable && self.fbo_id == 0 {
                self.actions.push(GlAction::DrawBuffer { buffer: self.gl_attachments[0] });
            }
        }
        if !caps.texture_barrier_support && !caps.framebuffer_fetch_support {
            self.tmp_detached = [Attachment::NONE; FB_MAX_ATTACHMENT];
        }
        if self.dirty_attachments {
            self.update_attachments(caps);
            self.viewport_reset();
            self.scissor_reset();
        }
        if !is_active || self.enabled_srgb != enabled_srgb {
            self.enabled_srgb = enabled_srgb;
            let on = enabled_srgb && self.srgb;
            self.actions.push(if on {
                GlAction::Enable { cap: GL_FRAMEBUFFER_SRGB }
            } else {
                GlAction::Disable { cap: GL_FRAMEBUFFER_SRGB }
            });
            self.actions.push(GlAction::SetFramebufferSrgbTarget { enabled: on });
        }
        if !is_active { self.dirty_state = true; }
        !is_active
    }

    /// `clear`: per-attachment color clears for mutable framebuffers,
    /// `glClearColor` for immutable ones; state saved/restored.
    pub fn clear(&mut self, buffers: Bits, clear_col: [f64; 4], clear_depth: f32,
                 clear_stencil: u32, saved: SavedState) {
        if buffers.has(Bits::COLOR) {
            if self.immutable {
                self.actions.push(GlAction::ColorMask { rgba: [true; 4] });
                self.actions.push(GlAction::ClearColor {
                    rgba: clear_col.map(|v| v as f32) });
            } else {
                for i in 0..FB_MAX_COLOR {
                    if self.attachments[i + 2].tex_id != 0 {
                        self.clear_attachment(
                            AttachmentType::from_index(i + 2).unwrap(), clear_col, saved);
                    }
                }
            }
        }
        if buffers.has(Bits::DEPTH) {
            self.actions.push(GlAction::DepthMask { write: true });
            self.actions.push(GlAction::ClearDepth { depth: clear_depth });
        }
        if buffers.has(Bits::STENCIL) {
            self.actions.push(GlAction::StencilWriteMask { mask: 0xFF });
            self.actions.push(GlAction::StencilTest { test: 1 }); // ALWAYS
            self.actions.push(GlAction::ClearStencil { stencil: clear_stencil as i32 });
        }
        self.actions.push(GlAction::ApplyState);
        let glclear = if self.immutable { buffers } else { Bits(buffers.0 & !Bits::COLOR.0) };
        self.actions.push(GlAction::Clear { mask: glclear.to_gl() });
        if buffers.has(Bits::COLOR) || buffers.has(Bits::DEPTH) {
            self.actions.push(GlAction::WriteMask { mask: saved.write_mask });
        }
        if buffers.has(Bits::STENCIL) {
            self.actions.push(GlAction::StencilWriteMask { mask: saved.stencil_mask });
            self.actions.push(GlAction::StencilTest { test: saved.stencil_test });
        }
    }

    /// `clear_attachment`: typed clear by format flags.
    pub fn clear_attachment(&mut self, ty: AttachmentType, value: [f64; 4],
                            saved: SavedState) {
        self.actions.push(GlAction::DepthMask { write: true });
        self.actions.push(GlAction::ColorMask { rgba: [true; 4] });
        self.actions.push(GlAction::ApplyState);
        if matches!(ty, AttachmentType::Depth | AttachmentType::DepthStencil) {
            self.actions.push(GlAction::ClearDepth { depth: value[0] as f32 });
            let mut mask = GL_DEPTH_BUFFER_BIT;
            if ty == AttachmentType::DepthStencil {
                self.actions.push(GlAction::StencilWriteMask { mask: 0xFF });
                self.actions.push(GlAction::StencilTest { test: 1 });
                self.actions.push(GlAction::ClearStencil {
                    stencil: value[1] as u32 as i32 });
                mask |= GL_STENCIL_BUFFER_BIT;
            }
            self.actions.push(GlAction::ApplyState);
            self.actions.push(GlAction::Clear { mask });
        } else {
            let slot = ty as i32 - 2;
            let flag = self.attachments[ty as usize].format_flag;
            self.actions.push(GlAction::ApplyState);
            if flag & FORMAT_FLOAT != 0 || flag & FORMAT_NORMALIZED_INTEGER != 0 {
                self.actions.push(GlAction::ClearBufferFv {
                    slot, value: value.map(|v| v as f32) });
            } else if flag & FORMAT_INTEGER != 0 && flag & FORMAT_SIGNED != 0 {
                self.actions.push(GlAction::ClearBufferIv {
                    slot, value: value.map(|v| v as i32) });
            } else if flag & FORMAT_INTEGER != 0 {
                self.actions.push(GlAction::ClearBufferUiv {
                    slot, value: value.map(|v| v as u32) });
            } else {
                debug_assert!(false, "unhandled data format");
            }
        }
        self.actions.push(GlAction::WriteMask { mask: saved.write_mask });
        self.actions.push(GlAction::StencilWriteMask { mask: saved.stencil_mask });
        self.actions.push(GlAction::StencilTest { test: saved.stencil_test });
    }

    pub fn clear_multi(&mut self, clear_cols: &[[f64; 4]], saved: SavedState) {
        for i in 0..FB_MAX_COLOR {
            if self.attachments[i + 2].tex_id != 0 {
                self.clear_attachment(AttachmentType::from_index(i + 2).unwrap(),
                                      clear_cols[i], saved);
            }
        }
    }

    /// `read`: single plane only; stencil unsupported. Returns the
    /// upstream error string on misuse.
    pub fn read(&mut self, plane: Bits, data_type_gl: GlEnum, area: [i32; 4],
                channel_len: i32, slot: usize) -> Result<(), &'static str> {
        let mode = self.gl_attachments[slot];
        let format = match plane {
            Bits::DEPTH => {
                debug_assert!(self.attachments[0].tex_id != 0
                    || self.attachments[1].tex_id != 0);
                GL_DEPTH_COMPONENT
            }
            Bits::COLOR => {
                debug_assert!(mode != GL_NONE);
                let f = match channel_len { 1 => GL_RED, 2 => GL_RG, 3 => GL_RGB, _ => GL_RGBA };
                // Selection buffers: RED + UINT must be RED_INTEGER.
                if f == GL_RED && data_type_gl == GL_UNSIGNED_INT { GL_RED_INTEGER } else { f }
            }
            Bits::STENCIL => return Err(
                "GPUFramebuffer: Error: Trying to read stencil bit. Unsupported."),
            _ => return Err(
                "GPUFramebuffer: Error: Trying to read more than one frame-buffer plane."),
        };
        self.actions.push(GlAction::BindFramebuffer {
            target: GL_READ_FRAMEBUFFER, fbo: self.fbo_id });
        self.actions.push(GlAction::ReadBuffer { buffer: mode });
        self.actions.push(GlAction::ReadPixels { area, format, ty: data_type_gl });
        Ok(())
    }

    /// `blit_to`: whole-surface nearest blit at a destination offset;
    /// restores draw buffers of a mutable destination.
    pub fn blit_to(&mut self, planes: Bits, src_slot: usize, dst: &mut GlFrameBuffer,
                   dst_slot: usize, x: i32, y: i32, caps: ContextCaps,
                   next_id: &mut dyn FnMut() -> GlUint) {
        if self.dirty_attachments {
            let ctx = self.context_id;
            self.bind(true, ctx, false, caps, next_id);
        }
        if dst.dirty_attachments {
            let ctx = dst.context_id;
            dst.bind(true, ctx, false, caps, next_id);
        }
        self.actions.push(GlAction::BindFramebuffer {
            target: GL_READ_FRAMEBUFFER, fbo: self.fbo_id });
        self.actions.push(GlAction::BindFramebuffer {
            target: GL_DRAW_FRAMEBUFFER, fbo: dst.fbo_id });
        if planes.has(Bits::COLOR) {
            debug_assert!(!self.immutable || src_slot == 0);
            debug_assert!(!dst.immutable || dst_slot == 0);
            debug_assert!(self.gl_attachments[src_slot] != GL_NONE);
            debug_assert!(dst.gl_attachments[dst_slot] != GL_NONE);
            self.actions.push(GlAction::ReadBuffer { buffer: self.gl_attachments[src_slot] });
            self.actions.push(GlAction::DrawBuffer { buffer: dst.gl_attachments[dst_slot] });
        }
        self.actions.push(GlAction::ApplyState);
        let (w, h) = (self.width, self.height);
        self.actions.push(GlAction::BlitFramebuffer { src: [0, 0, w, h],
            dst: [x, y, x + w, y + h], mask: planes.to_gl(), filter: GL_NEAREST });
        if !dst.immutable {
            self.actions.push(GlAction::DrawBuffers { buffers: dst.gl_attachments });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn att(tex: u32, srgb: bool) -> Attachment {
        Attachment { tex_id: tex, mip_size: [64, 32], is_srgb: srgb,
                     format_flag: FORMAT_FLOAT, ..Attachment::NONE }
    }
    #[test]
    fn update_attachments_size_srgb_and_drawbuffers() {
        let mut fb = GlFrameBuffer::new("fb");
        fb.attachment_set(AttachmentType::Color1, att(11, true));
        fb.attachment_set(AttachmentType::Depth, att(12, false));
        fb.update_attachments(ContextCaps::default());
        assert_eq!((fb.width, fb.height), (64, 32));
        assert!(fb.is_srgb());
        assert_eq!(fb.gl_attachments()[0], GL_NONE);
        assert_eq!(fb.gl_attachments()[1], GL_COLOR_ATTACHMENT0 + 1);
    }
    #[test]
    fn depth_stencil_stops_scan() {
        let mut fb = GlFrameBuffer::new("fb");
        fb.attachment_set(AttachmentType::DepthStencil, att(5, false));
        fb.update_attachments(ContextCaps::default());
        // Depth slot never attached (scan breaks at depth-stencil).
        assert!(!fb.actions.iter().any(|a| matches!(a,
            GlAction::FramebufferTexture { attachment: GL_DEPTH_ATTACHMENT, tex: 5, .. })));
    }
    #[test]
    fn clear_and_read_errors() {
        let mut fb = GlFrameBuffer::new("fb");
        fb.attachment_set(AttachmentType::Color0, att(3, false));
        fb.update_attachments(ContextCaps::default());
        fb.clear(Bits::COLOR | Bits::DEPTH, [1.0, 0.0, 0.0, 1.0], 1.0, 0, SavedState::default());
        // Mutable: glClear excludes color (done per-attachment).
        assert!(fb.actions.contains(&GlAction::Clear { mask: GL_DEPTH_BUFFER_BIT }));
        assert!(fb.read(Bits::STENCIL, GL_UNSIGNED_INT, [0, 0, 4, 4], 1, 0).is_err());
        fb.read(Bits::COLOR, GL_UNSIGNED_INT, [0, 0, 4, 4], 1, 0).unwrap();
        assert!(fb.actions.iter().any(|a| matches!(a,
            GlAction::ReadPixels { format: GL_RED_INTEGER, .. })));
        assert!(fb.check(0x8CD6).unwrap_err().contains("INCOMPLETE_ATTACHMENT"));
    }
}
