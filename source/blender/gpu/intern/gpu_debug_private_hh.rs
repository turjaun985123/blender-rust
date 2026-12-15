//! Private debug interface: the debug-group name stack type and the image
//! binding-format validator shared with compute/draw submission.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_debug_private.hh";
pub const ORIGINAL_LINES: u32 = 22;
pub const STATUS: &str = "written-partial: validator body lives with the debug unit; backend formats are stand-ins";

pub type DebugStack = Vec<String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureWriteFormat { Invalid, Rgba8, Rgba16F, R32F, Rgba32F }
impl TextureWriteFormat {
    pub fn name(self) -> &'static str {
        match self { Self::Invalid => "invalid", Self::Rgba8 => "RGBA8",
            Self::Rgba16F => "RGBA16F", Self::R32F => "R32F", Self::Rgba32F => "RGBA32F" }
    }
}

pub const IMAGE_SLOT_MAX: usize = 8;

/// Compare bound image formats against the shader's declared formats.
/// A bound unit the shader does not declare is fine; any other mismatch
/// is reported with its binding index.
pub fn debug_validate_binding_image_format(debug_enabled: bool,
                                           state: &[TextureWriteFormat],
                                           shader: &[TextureWriteFormat])
                                           -> Vec<(usize, TextureWriteFormat, TextureWriteFormat)> {
    if !debug_enabled { return Vec::new(); }
    let mut mismatches = Vec::new();
    for unit in 0..IMAGE_SLOT_MAX {
        let state_format = state.get(unit).copied().unwrap_or(TextureWriteFormat::Invalid);
        let shader_format = shader.get(unit).copied().unwrap_or(TextureWriteFormat::Invalid);
        if state_format != TextureWriteFormat::Invalid
            && shader_format == TextureWriteFormat::Invalid { continue; }
        if state_format != shader_format {
            mismatches.push((unit, shader_format, state_format));
        }
    }
    mismatches
}

pub fn stack_push(stack: &mut DebugStack, name: &str) { stack.push(name.into()); }
pub fn stack_pop(stack: &mut DebugStack) -> Option<String> { stack.pop() }
pub fn stack_path(stack: &DebugStack) -> String { stack.join(" > ") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_rules() {
        use TextureWriteFormat::*;
        assert!(debug_validate_binding_image_format(false, &[Rgba8], &[R32F]).is_empty());
        assert!(debug_validate_binding_image_format(true, &[Rgba8], &[Invalid]).is_empty());
        let bad = debug_validate_binding_image_format(true, &[Rgba8], &[R32F]);
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].0, 0);
    }
    #[test]
    fn stack_path_joins() {
        let mut stack = DebugStack::new();
        stack_push(&mut stack, "a");
        stack_push(&mut stack, "b");
        assert_eq!(stack_path(&stack), "a > b");
        assert_eq!(stack_pop(&mut stack).as_deref(), Some("b"));
    }
}
