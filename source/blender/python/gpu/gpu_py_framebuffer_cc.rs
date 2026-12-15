//! `GPUFrameBuffer` type and its bind context manager.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_framebuffer.cc";
pub const ORIGINAL_LINES: u32 = 968;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_framebuffer_*, GPU_context_active_get)";

pub const TYPE_NAME: &str = "GPUFrameBuffer";
pub const CONTEXT_TYPE_NAME: &str = "GPUFrameBufferStackContext";
pub const METHODS: &[&str] = &[
    "bind", "clear", "viewport_set", "viewport_get", "read_color",
    "read_depth",
];
/// `free` exists only under `BPYGPU_USE_GPUOBJ_FREE_METHOD` (disabled).
pub const USE_GPUOBJ_FREE_METHOD: bool = false;
pub const ATTRIBUTES: &[&str] = &["is_bound"];
pub const NEW_KEYWORDS: &[&str] = &["depth_slot", "color_slots"];
/// Keep at or below the backend framebuffer stack depth.
pub const STACK_LEN: i32 = 16;
pub const MAX_COLOR_ATTACHMENT: usize = 6;
pub const DATA_FLOAT: i32 = 0;
pub const DATA_UINT_24_8: i32 = 5;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Attachment {
    pub texture: Option<String>,
    pub layer: i32,
    pub mip: i32,
}
/// Attachment argument: `None`, a texture, or a dict with `texture`
/// plus optional `layer`/`mip` (each key consumed at most once).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentInput {
    None,
    Texture(String),
    Dict(Vec<(String, AttachmentValue)>),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttachmentValue { Texture(String), Int(i32), Other(String) }
pub fn parse_attachment(input: &AttachmentInput,
                        texture_ok: &dyn Fn(&str) -> bool)
    -> Result<Attachment, String>
{
    let mut attach = Attachment::default();
    match input {
        AttachmentInput::None => Ok(attach),
        AttachmentInput::Texture(name) => {
            if !texture_ok(name) {
                return Err(format!("expected a GPUTexture, got {name}"));
            }
            attach.texture = Some(name.clone());
            Ok(attach)
        }
        AttachmentInput::Dict(entries) => {
            let (mut seen_texture, mut seen_layer, mut seen_mip) =
                (false, false, false);
            for (key, value) in entries {
                match (key.as_str(), value) {
                    ("texture", AttachmentValue::Texture(name))
                        if !seen_texture => {
                        seen_texture = true;
                        if !texture_ok(name) {
                            return Err(
                                "expected a GPUTexture".to_string());
                        }
                        attach.texture = Some(name.clone());
                    }
                    ("layer", AttachmentValue::Int(v)) if !seen_layer => {
                        seen_layer = true;
                        attach.layer = *v;
                    }
                    ("mip", AttachmentValue::Int(v)) if !seen_mip => {
                        seen_mip = true;
                        attach.mip = *v;
                    }
                    _ => return Err(format!(
                        "'{key}' is an invalid keyword argument for this \
                         attribute")),
                }
            }
            Ok(attach)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrameBuffer {
    pub alive: bool,
    pub shared_reference: bool,
    pub depth: Attachment,
    pub color: Vec<Attachment>,
    pub bound: bool,
    pub viewport: [i32; 4],
    pub extent: (i32, i32),
}
impl FrameBuffer {
    pub fn valid_check(&self) -> Result<(), &'static str> {
        if self.alive { Ok(()) }
        else { Err("GPU framebuffer was freed, no further access is valid") }
    }
    /// Free unless shared; after context destruction upstream only
    /// prints a message instead of freeing.
    pub fn free_safe(&mut self, gpu_is_init: bool) -> Option<&'static str> {
        if !self.alive { return None; }
        let message = if !self.shared_reference && !gpu_is_init {
            Some("PyFramebuffer freed after the context has been destroyed.")
        } else { None };
        self.alive = false;
        message
    }
    pub fn is_bound(&self) -> Result<bool, &'static str> {
        self.valid_check()?;
        Ok(self.bound)
    }
    pub fn bind(&self) -> StackContext {
        StackContext { level: -1 }
    }
    /// Clear with optional color (3 or 4 floats), depth and stencil.
    /// Upstream quirk: an unbound framebuffer returns null with no
    /// exception set.
    pub fn clear(&self, color: Option<&[f32]>, depth: Option<f64>,
                 stencil: Option<u32>) -> Result<ClearBits, String> {
        self.valid_check().map_err(str::to_string)?;
        if !self.bound {
            return Err(String::new());
        }
        let mut bits = ClearBits { color: [0.0, 0.0, 0.0, 1.0],
                                   depth: 1.0, stencil: 0,
                                   clear_color: false, clear_depth: false,
                                   clear_stencil: false };
        if let Some(color) = color {
            if !(3..=4).contains(&color.len()) {
                return Err("gpu::FrameBuffer.clear(), invalid 'color' arg"
                           .to_string());
            }
            bits.color[..color.len()].copy_from_slice(color);
            bits.clear_color = true;
        }
        if let Some(depth) = depth {
            bits.depth = depth as f32;
            bits.clear_depth = true;
        }
        if let Some(stencil) = stencil {
            bits.stencil = stencil;
            bits.clear_stencil = true;
        }
        Ok(bits)
    }
    /// Note: no validity check upstream, and viewport state is not
    /// saved on rebind.
    pub fn viewport_set(&mut self, x: i32, y: i32, xsize: i32, ysize: i32) {
        self.viewport = [x, y, xsize, ysize];
    }
    pub fn viewport_get(&self) -> Result<[i32; 4], &'static str> {
        self.valid_check()?;
        Ok(self.viewport)
    }
    fn check_read_rect(&self, x: i32, y: i32, w: i32, h: i32,
                       kind: &str) -> Result<(), String> {
        if x < 0 || w < 0 || x + w > self.extent.0
            || y < 0 || h < 0 || y + h > self.extent.1 {
            return Err(format!(
                "Trying to read {kind} outside the extent of the framebuffer"));
        }
        Ok(())
    }
    /// Read color pixels; shape of a fresh buffer is `(h, w, channels)`.
    pub fn read_color(&self, x: i32, y: i32, w: i32, h: i32,
                      channels: i32, slot: u32, format: i32,
                      data: Option<&BufferInfo>)
        -> Result<ReadResult, String>
    {
        self.valid_check().map_err(str::to_string)?;
        let warning = if format == DATA_UINT_24_8 {
            Some("`UINT_24_8` is deprecated, use `FLOAT` instead")
        } else { None };
        if !(1..=4).contains(&channels) {
            return Err("Color channels must be 1, 2, 3 or 4".to_string());
        }
        if slot as usize >= MAX_COLOR_ATTACHMENT {
            return Err("slot overflow".to_string());
        }
        self.check_read_rect(x, y, w, h, "color")?;
        let expected = w as usize * h as usize * channels as usize
            * dataformat_size(format);
        if let Some(buffer) = data {
            if buffer.format != format {
                return Err("the format of the buffer is different from \
                            that specified".to_string());
            }
            if buffer.size_bytes < expected {
                return Err("the buffer size is smaller than expected"
                           .to_string());
            }
            return Ok(ReadResult { shape: buffer.shape.clone(),
                                   reused: true, warning });
        }
        Ok(ReadResult { shape: vec![h as isize, w as isize,
                                    channels as isize],
                        reused: false, warning })
    }
    /// Read depth pixels as floats; fresh buffer shape is `(h, w)`.
    pub fn read_depth(&self, x: i32, y: i32, w: i32, h: i32,
                      data: Option<&BufferInfo>)
        -> Result<ReadResult, String>
    {
        self.valid_check().map_err(str::to_string)?;
        self.check_read_rect(x, y, w, h, "depth")?;
        let expected = w as usize * h as usize * dataformat_size(DATA_FLOAT);
        if let Some(buffer) = data {
            if buffer.format != DATA_FLOAT {
                return Err("the format of the buffer must be \
                            'GPU_DATA_FLOAT'".to_string());
            }
            if buffer.size_bytes < expected {
                return Err("the buffer size is smaller than expected"
                           .to_string());
            }
            return Ok(ReadResult { shape: buffer.shape.clone(),
                                   reused: true, warning: None });
        }
        Ok(ReadResult { shape: vec![h as isize, w as isize],
                        reused: false, warning: None })
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClearBits {
    pub color: [f32; 4],
    pub depth: f32,
    pub stencil: u32,
    pub clear_color: bool,
    pub clear_depth: bool,
    pub clear_stencil: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BufferInfo {
    pub format: i32,
    pub size_bytes: usize,
    pub shape: Vec<isize>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadResult {
    pub shape: Vec<isize>,
    pub reused: bool,
    pub warning: Option<&'static str>,
}
pub fn dataformat_size(format: i32) -> usize {
    if format == 4 { 1 } else { 4 }
}

/// `GPUFrameBuffer(depth_slot=None, color_slots=None)`, keyword-only.
/// `color_slots` is one attachment or a sequence of at most 6.
pub fn new_framebuffer(gpu_is_init: bool, has_context: bool,
                       depth: &AttachmentInput,
                       depth_has_depth_format: bool,
                       color: Option<&ColorInput>,
                       texture_ok: &dyn Fn(&str) -> bool)
    -> Result<FrameBuffer, String>
{
    if !gpu_is_init {
        return Err("GPU functions for drawing requires the gpu module to be \
                    initialized. See gpu.init.".to_string());
    }
    if !has_context {
        return Err("No active GPU context found".to_string());
    }
    let depth_attach = parse_attachment(depth, texture_ok)?;
    if depth_attach.texture.is_some() && !depth_has_depth_format {
        return Err("Depth texture with incompatible format".to_string());
    }
    let mut color_attach = Vec::new();
    match color {
        None => {}
        Some(ColorInput::Single(input)) => {
            color_attach.push(parse_attachment(input, texture_ok)?);
        }
        Some(ColorInput::Sequence(inputs)) => {
            if inputs.len() > MAX_COLOR_ATTACHMENT {
                return Err(format!(
                    "too many attachments, max is {MAX_COLOR_ATTACHMENT}"));
            }
            for input in inputs {
                color_attach.push(parse_attachment(input, texture_ok)?);
            }
        }
    }
    Ok(FrameBuffer { alive: true, shared_reference: false,
                     depth: depth_attach, color: color_attach,
                     ..FrameBuffer::default() })
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColorInput {
    Single(AttachmentInput),
    Sequence(Vec<AttachmentInput>),
}
/// Shared-reference creation reuses the existing wrapper when the
/// framebuffer already has a Python reference.
pub fn create_py_object(shared_reference: bool, existing_wrapper: bool)
    -> &'static str
{
    if shared_reference && existing_wrapper { "existing" } else { "new" }
}

/// Bind stack modelled as levels of framebuffer ids.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrameBufferStack {
    pub levels: Vec<i32>,
    pub active: i32,
}
impl FrameBufferStack {
    pub fn level(&self) -> i32 { self.levels.len() as i32 }
    pub fn push_and_bind(&mut self, fb: i32) -> Result<(), String> {
        if self.level() >= STACK_LEN {
            return Err(format!(
                "Maximum framebuffer stack depth {STACK_LEN} reached"));
        }
        self.levels.push(self.active);
        self.active = fb;
        Ok(())
    }
    pub fn pop_and_restore(&mut self, fb: Option<i32>) -> Result<(), String> {
        if self.level() == 0 {
            return Err("Minimum framebuffer stack depth reached".to_string());
        }
        if let Some(fb) = fb {
            if self.active != fb {
                return Err("Framebuffer is not bound".to_string());
            }
        }
        self.active = self.levels.pop().unwrap();
        Ok(())
    }
}
/// Context manager ensuring balanced push/pop, even on error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackContext { pub level: i32 }
impl StackContext {
    pub fn enter(&mut self, fb_alive: bool, fb_id: i32,
                 stack: &mut FrameBufferStack) -> Result<(), String> {
        if !fb_alive {
            return Err("GPU framebuffer was freed, no further access is \
                        valid".to_string());
        }
        if self.level != -1 {
            return Err("Already in use".to_string());
        }
        stack.push_and_bind(fb_id)?;
        self.level = stack.level();
        Ok(())
    }
    /// Level mismatch only prints upstream; the pop still happens.
    pub fn exit(&mut self, fb_alive: bool, fb_id: i32,
                stack: &mut FrameBufferStack) -> Result<Option<String>, String> {
        if !fb_alive {
            return Err("GPU framebuffer was freed, no further access is \
                        valid".to_string());
        }
        if self.level == -1 {
            return Err("Not yet in use".to_string());
        }
        let warning = if stack.level() != self.level {
            Some(format!("Level of bind mismatch, expected {}, got {}",
                         self.level, stack.level()))
        } else { None };
        stack.pop_and_restore(Some(fb_id))?;
        Ok(warning)
    }
}
#[cfg(test)]
mod tests { use super::*;
    fn fb() -> FrameBuffer {
        new_framebuffer(true, true,
            &AttachmentInput::Texture("depth".into()), true,
            Some(&ColorInput::Sequence(vec![
                AttachmentInput::Texture("color".into())])),
            &|_| true).unwrap()
    }
    #[test] fn construction() {
        let f = fb();
        assert_eq!(f.color.len(), 1);
        assert!(new_framebuffer(true, false, &AttachmentInput::None,
                                true, None, &|_| true).is_err());
        let many = ColorInput::Sequence(
            vec![AttachmentInput::None; MAX_COLOR_ATTACHMENT + 1]);
        assert!(new_framebuffer(true, true, &AttachmentInput::None, true,
                                Some(&many), &|_| true).is_err());
        let dict = AttachmentInput::Dict(vec![
            ("texture".into(), AttachmentValue::Texture("t".into())),
            ("layer".into(), AttachmentValue::Int(2))]);
        assert_eq!(parse_attachment(&dict, &|_| true).unwrap().layer, 2);
        let bad = AttachmentInput::Dict(vec![
            ("bogus".into(), AttachmentValue::Int(1))]);
        assert!(parse_attachment(&bad, &|_| true).is_err());
    }
    #[test] fn stack_context() {
        let mut stack = FrameBufferStack { levels: vec![], active: 0 };
        let mut ctx = StackContext { level: -1 };
        ctx.enter(true, 7, &mut stack).unwrap();
        assert_eq!(stack.active, 7);
        assert!(ctx.enter(true, 7, &mut stack).is_err());
        ctx.exit(true, 7, &mut stack).unwrap();
        assert_eq!(stack.active, 0);
        assert!(stack.pop_and_restore(None).is_err());
    }
    #[test] fn clear_and_read() {
        let mut f = fb();
        f.extent = (8, 8);
        assert_eq!(f.clear(Some(&[1.0, 0.0, 0.0]), None, None),
                   Err(String::new()));
        f.bound = true;
        let bits = f.clear(Some(&[1.0, 0.0, 0.0]), Some(0.5), Some(3))
            .unwrap();
        assert!(bits.clear_color && bits.clear_depth && bits.clear_stencil);
        assert_eq!(bits.color[3], 1.0);
        let read = f.read_color(0, 0, 4, 2, 4, 0, DATA_FLOAT, None).unwrap();
        assert_eq!(read.shape, vec![2, 4, 4]);
        assert!(f.read_color(0, 0, 4, 2, 5, 0, DATA_FLOAT, None).is_err());
        assert!(f.read_depth(0, 0, 99, 2, None).is_err());
        assert_eq!(f.read_depth(0, 0, 4, 2, None).unwrap().shape, vec![2, 4]);
    }
}
