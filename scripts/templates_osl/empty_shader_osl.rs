//! Rust equivalent of upstream OSL template `scripts/templates_osl/empty_shader.osl`.
pub const ORIGINAL_PATH: &str = "scripts/templates_osl/empty_shader.osl";
pub const ORIGINAL_LINES: u32 = 6;
pub const STATUS: &str = "written";


/// Shader name declared by the template.
pub const SHADER_NAME: &str = "name";

/// The template body is empty: evaluation has no outputs or effects.
pub fn evaluate() {}

#[cfg(test)]
mod tests {
    #[test]
    fn empty_evaluation() { super::evaluate(); assert_eq!(super::SHADER_NAME, "name"); }
}
