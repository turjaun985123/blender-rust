//! GPU debug groups and frame capture: a per-context name stack gated by
//! the debug/profiling flags, capture begin/end with a finish at each
//! boundary, capture scopes, and image-format binding validation.
//!
//! Backend debug markers are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_debug.cc";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str = "written-partial: backend debug markers and frame capture are recorded as actions";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    GroupBegin { name: String, index: usize },
    GroupEnd,
    CaptureBegin { title: String },
    CaptureEnd,
    ScopeCreate { name: String },
    ScopeBegin(u64),
    ScopeEnd(u64),
    Finish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat { Invalid, Rgba8, Rgba16F, R32F, Rgba32F, Depth24 }
impl ImageFormat {
    pub fn name(self) -> &'static str {
        match self { Self::Invalid => "invalid", Self::Rgba8 => "RGBA8",
            Self::Rgba16F => "RGBA16F", Self::R32F => "R32F",
            Self::Rgba32F => "RGBA32F", Self::Depth24 => "DEPTH24" }
    }
}

#[derive(Debug, Default)]
pub struct DebugState {
    pub debug_gpu: bool,
    pub profile_gpu: bool,
    pub has_context: bool,
    pub stack: Vec<String>,
    pub is_capturing: bool,
    next_scope: u64,
    pub actions: Vec<Action>,
}
impl DebugState {
    pub fn new(debug_gpu: bool, profile_gpu: bool) -> Self {
        Self { debug_gpu, profile_gpu, has_context: true, ..Default::default() }
    }
    fn groups_enabled(&self) -> bool { self.debug_gpu || self.profile_gpu }

    pub fn group_begin(&mut self, name: &str) {
        if !self.groups_enabled() || !self.has_context { return; }
        self.stack.push(name.into());
        self.actions.push(Action::GroupBegin { name: name.into(), index: self.stack.len() });
    }
    pub fn group_end(&mut self) {
        if !self.groups_enabled() || !self.has_context { return; }
        self.stack.pop();
        self.actions.push(Action::GroupEnd);
    }
    pub fn groups_names(&self) -> String {
        if !self.has_context { return String::new(); }
        self.stack.join(" > ")
    }
    pub fn groups_names_levels(&self, levels: std::ops::Range<usize>) -> String {
        if !self.has_context { return String::new(); }
        self.stack.iter().enumerate()
            .filter(|(i, _)| levels.contains(i))
            .map(|(_, name)| name.as_str())
            .collect::<Vec<_>>().join(" > ")
    }
    pub fn group_match(&self, reference: &str) -> bool {
        self.has_context && self.stack.iter().any(|name| name == reference)
    }

    pub fn capture_begin(&mut self, title: &str, backend_accepts: bool) {
        if !self.debug_gpu || !self.has_context || self.is_capturing { return; }
        self.is_capturing = backend_accepts;
        if backend_accepts {
            self.actions.push(Action::CaptureBegin { title: title.into() });
            self.actions.push(Action::Finish);
        }
    }
    pub fn capture_end(&mut self) {
        if !self.debug_gpu || !self.has_context || !self.is_capturing { return; }
        self.actions.push(Action::Finish);
        self.actions.push(Action::CaptureEnd);
        self.is_capturing = false;
    }
    pub fn capture_scope_create(&mut self, name: &str) -> Option<u64> {
        if !self.debug_gpu || !self.has_context { return None; }
        self.next_scope += 1;
        self.actions.push(Action::ScopeCreate { name: name.into() });
        Some(self.next_scope)
    }
    pub fn capture_scope_begin(&mut self, scope: Option<u64>, backend_accepts: bool) -> bool {
        if !self.debug_gpu || !self.has_context { return false; }
        let Some(scope) = scope else { return false };
        if backend_accepts && !self.is_capturing {
            self.actions.push(Action::ScopeBegin(scope));
            self.actions.push(Action::Finish);
            self.is_capturing = true;
        }
        self.is_capturing
    }
    pub fn capture_scope_end(&mut self, scope: Option<u64>) {
        if !self.debug_gpu || !self.has_context { return; }
        let Some(scope) = scope else { return };
        if self.is_capturing {
            self.actions.push(Action::Finish);
            self.is_capturing = false;
        }
        self.actions.push(Action::ScopeEnd(scope));
    }

    /// Every image unit the shader declares must have a texture bound with
    /// the same format; bound-but-undeclared units are allowed.
    pub fn validate_binding_image_format(&self, shader_name: &str,
                                         state_formats: &[ImageFormat],
                                         shader_formats: &[ImageFormat])
                                         -> Vec<String> {
        if !self.debug_gpu { return Vec::new(); }
        let mut errors = Vec::new();
        for (unit, shader_format) in shader_formats.iter().enumerate() {
            let state_format = state_formats.get(unit).copied().unwrap_or(ImageFormat::Invalid);
            if state_format != ImageFormat::Invalid && *shader_format == ImageFormat::Invalid {
                continue;
            }
            if *shader_format != state_format {
                errors.push(format!(
                    "image format mismatch in shader {shader_name} at binding {unit}: \
                     shader {} vs bound {}",
                    shader_format.name(), state_format.name()));
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_gate_and_join() {
        let mut off = DebugState::new(false, false);
        off.group_begin("a");
        assert!(off.stack.is_empty());
        let mut on = DebugState::new(true, false);
        on.group_begin("outer");
        on.group_begin("inner");
        assert_eq!(on.groups_names(), "outer > inner");
        assert_eq!(on.groups_names_levels(1..2), "inner");
        assert!(on.group_match("outer"));
        on.group_end();
        assert_eq!(on.groups_names(), "outer");
    }
    #[test]
    fn capture_and_validation() {
        let mut dbg = DebugState::new(true, false);
        dbg.capture_begin("frame", true);
        assert!(dbg.is_capturing);
        dbg.capture_end();
        assert!(!dbg.is_capturing);
        let errors = dbg.validate_binding_image_format("s",
            &[ImageFormat::Rgba8, ImageFormat::Rgba8],
            &[ImageFormat::Rgba16F, ImageFormat::Invalid]);
        assert_eq!(errors.len(), 1);
    }
}
