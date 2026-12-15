//! Fullscreen-quad OpenGL shader used by the standalone display driver.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/opengl/shader.h";
pub const ORIGINAL_LINES: u32 = 46;
pub const STATUS: &str = "written";

#[derive(Clone, Debug)]
pub struct OpenGlShader {
    pub position_attribute_location: i32,
    pub tex_coord_attribute_location: i32,
    pub shader_program: u32,
    pub image_texture_location: i32,
    pub fullscreen_location: i32,
    /// Compilation was attempted; a zero program then means failure and
    /// must not be retried.
    pub shader_compile_attempted: bool,
}

impl Default for OpenGlShader {
    fn default() -> Self {
        Self { position_attribute_location: -1, tex_coord_attribute_location: -1,
            shader_program: 0, image_texture_location: -1,
            fullscreen_location: -1, shader_compile_attempted: false }
    }
}

impl OpenGlShader {
    pub const POSITION_ATTRIBUTE_NAME: &'static str = "pos";
    pub const TEX_COORD_ATTRIBUTE_NAME: &'static str = "texCoord";
    pub fn new() -> Self { Self::default() }
    pub fn shader_program(&self) -> u32 { self.shader_program }
    pub fn needs_compile(&self) -> bool {
        self.shader_program == 0 && !self.shader_compile_attempted
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let shader = OpenGlShader::new();
        assert!(shader.needs_compile());
        assert_eq!(shader.position_attribute_location, -1);
        assert_eq!(OpenGlShader::POSITION_ATTRIBUTE_NAME, "pos");
    }
}
