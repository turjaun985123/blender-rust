//! Rust mirror of `source/blender/gpu/opengl/gl_uniform_buffer.cc`.
//! GL calls recorded as actions; lazy-init/upload logic is upstream's.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_uniform_buffer.cc";
pub const ORIGINAL_LINES: u32 = 163;
pub const STATUS: &str =
    "written-partial: real GL buffer objects/context slot masks replaced by recorded actions and stand-in masks";

pub type GlEnum = u32;
pub type GlUint = u32;
pub const GL_UNIFORM_BUFFER: GlEnum = 0x8A11;
pub const GL_SHADER_STORAGE_BUFFER: GlEnum = 0x90D2;
pub const GL_DYNAMIC_DRAW: GlEnum = 0x88E8;
pub const GL_R32UI: GlEnum = 0x8236; // internal format of UINT_32
pub const GL_RED_INTEGER: GlEnum = 0x8D94;
pub const GL_UNSIGNED_INT: GlEnum = 0x1405;
pub const UBO_TRACKING_MAX: i32 = 16;
pub const SSBO_TRACKING_MAX: i32 = 16;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    GenBuffers { ubo: GlUint },
    BufferFree { ubo: GlUint },
    BindBuffer { target: GlEnum, ubo: GlUint },
    BufferData { target: GlEnum, size: usize, usage: GlEnum },
    BufferSubData { target: GlEnum, offset: usize, size: usize },
    ClearNamedBufferData { ubo: GlUint, internal: GlEnum, format: GlEnum, ty: GlEnum, value: u32 },
    ClearBufferData { target: GlEnum, internal: GlEnum, format: GlEnum, ty: GlEnum, value: u32 },
    BindBufferBase { target: GlEnum, slot: i32, ubo: GlUint },
    ObjectLabel { target: GlEnum, ubo: GlUint, name: String },
}

/// `GLUniformBuf`.
#[derive(Clone, Debug)]
pub struct GlUniformBuf {
    slot: i32,
    ubo_id: GlUint,
    pub size_in_bytes: usize,
    pub name: String,
    pub cpu_data: Option<Vec<u8>>,
    pub actions: Vec<GlAction>,
    pub bound_ubo_slots: u32,
    pub bound_ssbo_slots: u32,
}
impl GlUniformBuf {
    /// No GL object yet: allocation may happen on any thread.
    pub fn new(size: usize, name: &str, max_uniform_buffer_size: usize) -> Self {
        debug_assert!(size <= max_uniform_buffer_size);
        Self { slot: -1, ubo_id: 0, size_in_bytes: size, name: name.into(),
               cpu_data: None, actions: Vec::new(), bound_ubo_slots: 0, bound_ssbo_slots: 0 }
    }
    pub fn destroy(&mut self) {
        self.actions.push(GlAction::BufferFree { ubo: self.ubo_id });
    }
    fn init(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        self.ubo_id = next_id();
        self.actions.push(GlAction::GenBuffers { ubo: self.ubo_id });
        self.actions.push(GlAction::BindBuffer { target: GL_UNIFORM_BUFFER, ubo: self.ubo_id });
        self.actions.push(GlAction::BufferData { target: GL_UNIFORM_BUFFER,
            size: self.size_in_bytes, usage: GL_DYNAMIC_DRAW });
        self.actions.push(GlAction::ObjectLabel { target: GL_UNIFORM_BUFFER,
            ubo: self.ubo_id, name: self.name.clone() });
    }
    fn ensure_init(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        if self.ubo_id == 0 { self.init(next_id); }
    }
    pub fn update(&mut self, data_len: usize, next_id: &mut dyn FnMut() -> GlUint) {
        debug_assert_eq!(data_len, self.size_in_bytes);
        self.ensure_init(next_id);
        self.actions.push(GlAction::BindBuffer { target: GL_UNIFORM_BUFFER, ubo: self.ubo_id });
        self.actions.push(GlAction::BufferSubData { target: GL_UNIFORM_BUFFER,
            offset: 0, size: self.size_in_bytes });
        self.actions.push(GlAction::BindBuffer { target: GL_UNIFORM_BUFFER, ubo: 0 });
    }
    /// Clear via a `UINT_32` view of the buffer.
    pub fn clear_to_zero(&mut self, direct_state_access: bool,
                         next_id: &mut dyn FnMut() -> GlUint) {
        self.ensure_init(next_id);
        if direct_state_access {
            self.actions.push(GlAction::ClearNamedBufferData { ubo: self.ubo_id,
                internal: GL_R32UI, format: GL_RED_INTEGER, ty: GL_UNSIGNED_INT, value: 0 });
        } else {
            self.actions.push(GlAction::BindBuffer { target: GL_UNIFORM_BUFFER, ubo: self.ubo_id });
            self.actions.push(GlAction::ClearBufferData { target: GL_UNIFORM_BUFFER,
                internal: GL_R32UI, format: GL_RED_INTEGER, ty: GL_UNSIGNED_INT, value: 0 });
            self.actions.push(GlAction::BindBuffer { target: GL_UNIFORM_BUFFER, ubo: 0 });
        }
    }
    fn flush_cpu_data(&mut self, next_id: &mut dyn FnMut() -> GlUint) {
        if let Some(data) = self.cpu_data.take() {
            self.update(data.len(), next_id);
        }
    }
    /// `bind`: refuses slots at/above the reported limit (returns the
    /// upstream error message instead of printing it).
    pub fn bind(&mut self, slot: i32, max_ubo_binds: i32,
                next_id: &mut dyn FnMut() -> GlUint) -> Result<(), String> {
        if slot >= max_ubo_binds {
            return Err(format!(
                "Error: Trying to bind \"{}\" ubo to slot {} which is above the reported limit of {}.",
                self.name, slot, max_ubo_binds));
        }
        self.ensure_init(next_id);
        self.flush_cpu_data(next_id);
        self.slot = slot;
        self.actions.push(GlAction::BindBufferBase {
            target: GL_UNIFORM_BUFFER, slot, ubo: self.ubo_id });
        debug_assert!(slot < UBO_TRACKING_MAX);
        if slot < UBO_TRACKING_MAX { self.bound_ubo_slots |= 1 << slot; }
        Ok(())
    }
    pub fn bind_as_ssbo(&mut self, slot: i32, next_id: &mut dyn FnMut() -> GlUint) {
        self.ensure_init(next_id);
        self.flush_cpu_data(next_id);
        self.actions.push(GlAction::BindBufferBase {
            target: GL_SHADER_STORAGE_BUFFER, slot, ubo: self.ubo_id });
        debug_assert!(slot < SSBO_TRACKING_MAX);
        if slot < SSBO_TRACKING_MAX { self.bound_ssbo_slots |= 1 << slot; }
    }
    /// `unbind`: only the last bound slot (debug builds also unbind in GL).
    pub fn unbind(&mut self, debug_build: bool) {
        if debug_build {
            self.actions.push(GlAction::BindBufferBase {
                target: GL_UNIFORM_BUFFER, slot: self.slot, ubo: 0 });
        }
        if self.slot >= 0 && self.slot < UBO_TRACKING_MAX {
            self.bound_ubo_slots &= !(1 << self.slot);
        }
        self.slot = 0; // upstream quirk: 0, not -1
    }
    pub fn slot(&self) -> i32 { self.slot }
    pub fn ubo_id(&self) -> GlUint { self.ubo_id }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_init_limit_and_unbind_quirk() {
        let mut b = GlUniformBuf::new(64, "test", 65536);
        assert_eq!(b.ubo_id(), 0);
        assert!(b.bind(16, 16, &mut || 7).is_err());
        b.cpu_data = Some(vec![0; 64]);
        b.bind(3, 16, &mut || 7).unwrap();
        assert_eq!(b.ubo_id(), 7);
        assert!(b.cpu_data.is_none());
        assert_eq!(b.bound_ubo_slots, 1 << 3);
        b.unbind(true);
        assert_eq!(b.bound_ubo_slots, 0);
        assert_eq!(b.slot(), 0);
    }
    #[test]
    fn clear_paths() {
        let mut b = GlUniformBuf::new(16, "c", 65536);
        b.clear_to_zero(true, &mut || 1);
        assert!(matches!(b.actions.last(), Some(GlAction::ClearNamedBufferData { .. })));
        b.clear_to_zero(false, &mut || 2);
        assert!(matches!(b.actions.last(),
            Some(GlAction::BindBuffer { target: GL_UNIFORM_BUFFER, ubo: 0 })));
    }
}
