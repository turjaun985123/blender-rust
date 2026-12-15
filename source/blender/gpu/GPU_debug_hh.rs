//! Rust port of upstream Blender file `source/blender/gpu/GPU_debug.hh`.
//! Upstream commit: 7d892b4e. Debug group stack, group-name queries and capture scopes.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_debug.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 164;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend debug markers and external capture-tool scopes omitted";

pub const DEBUG_SHADER_COMPILATION_GROUP: &str = "Shader Compilation";
pub const DEBUG_SHADER_SPECIALIZATION_GROUP: &str = "Shader Specialization";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DebugAction {
    GroupBegin(String),
    GroupEnd(String),
    CaptureBegin(String),
    CaptureEnd,
    ScopeCreate { id: u32, name: String },
    ScopeBegin(u32),
    ScopeEnd(u32),
}

/// Nested debug-group stack plus capture bookkeeping. Group names are
/// kept in full so the level-sliced name query can be answered locally.
#[derive(Clone, Debug, Default)]
pub struct DebugState {
    pub groups: Vec<String>,
    pub capturing: Option<String>,
    pub scopes: Vec<(u32, String)>,
    next_scope: u32,
    pub actions: Vec<DebugAction>,
}
impl DebugState {
    pub fn new() -> Self { Self { next_scope: 1, ..Self::default() } }
    pub fn group_begin(&mut self, name: &str) {
        self.groups.push(name.to_string());
        self.actions.push(DebugAction::GroupBegin(name.to_string()));
    }
    /// Ends the innermost group; returns its name, `None` if unbalanced.
    pub fn group_end(&mut self) -> Option<String> {
        let name = self.groups.pop()?;
        self.actions.push(DebugAction::GroupEnd(name.clone()));
        Some(name)
    }
    /// Group path for levels `[start, start + len)`, joined with " > "
    /// (the upstream default range covers the whole stack).
    pub fn groups_names(&self, start: usize, len: usize) -> String {
        let end = (start + len).min(self.groups.len());
        if start >= end { return String::new(); }
        self.groups[start..end].join(" > ")
    }
    pub fn groups_names_all(&self) -> String { self.groups_names(0, 9999) }
    /// Writes the full group path into a fixed buffer, truncating with a
    /// NUL terminator like the C-string variant; returns bytes written.
    pub fn groups_names_into(&self, buf: &mut [u8]) -> usize {
        if buf.is_empty() { return 0; }
        let text = self.groups_names_all();
        let n = text.len().min(buf.len() - 1);
        buf[..n].copy_from_slice(&text.as_bytes()[..n]);
        buf[n] = 0;
        n
    }
    /// True when any open group equals the reference name.
    pub fn group_match(&self, reference: &str) -> bool {
        self.groups.iter().any(|g| g == reference)
    }
    pub fn capture_begin(&mut self, title: &str) {
        self.capturing = Some(title.to_string());
        self.actions.push(DebugAction::CaptureBegin(title.to_string()));
    }
    pub fn capture_end(&mut self) {
        self.capturing = None;
        self.actions.push(DebugAction::CaptureEnd);
    }
    pub fn capture_scope_create(&mut self, name: &str) -> u32 {
        let id = self.next_scope;
        self.next_scope += 1;
        self.scopes.push((id, name.to_string()));
        self.actions.push(DebugAction::ScopeCreate { id, name: name.to_string() });
        id
    }
    pub fn capture_scope_begin(&mut self, scope: u32) -> bool {
        if !self.scopes.iter().any(|(id, _)| *id == scope) { return false; }
        self.actions.push(DebugAction::ScopeBegin(scope));
        true
    }
    pub fn capture_scope_end(&mut self, scope: u32) {
        self.actions.push(DebugAction::ScopeEnd(scope));
    }
}

/// Named capture scope handle (upstream creates the scope eagerly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DebugScope {
    pub scope: u32,
}
impl DebugScope {
    pub fn new(state: &mut DebugState, identifier: &str) -> Self {
        Self { scope: state.capture_scope_create(identifier) }
    }
    pub fn begin_capture(&self, state: &mut DebugState) -> bool {
        state.capture_scope_begin(self.scope)
    }
    pub fn end_capture(&self, state: &mut DebugState) {
        state.capture_scope_end(self.scope);
    }
    /// Begin now; the returned guard ends the capture on `finish`.
    pub fn scoped_capture(&self, state: &mut DebugState) -> ScopedCapture {
        state.capture_scope_begin(self.scope);
        ScopedCapture { scope: self.scope, finished: false }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ScopedCapture {
    pub scope: u32,
    finished: bool,
}
impl ScopedCapture {
    pub fn finish(&mut self, state: &mut DebugState) {
        if !self.finished {
            state.capture_scope_end(self.scope);
            self.finished = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_stack() {
        let mut d = DebugState::new();
        d.group_begin("EEVEE");
        d.group_begin(DEBUG_SHADER_COMPILATION_GROUP);
        assert_eq!(d.groups_names_all(), "EEVEE > Shader Compilation");
        assert_eq!(d.groups_names(1, 1), "Shader Compilation");
        assert!(d.group_match("EEVEE"));
        assert_eq!(d.group_end().as_deref(), Some("Shader Compilation"));
        let mut buf = [0u8; 8];
        assert_eq!(d.groups_names_into(&mut buf), 5);
        assert_eq!(&buf[..6], b"EEVEE\0");
    }
}
