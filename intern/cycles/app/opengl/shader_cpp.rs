//! Compiles and binds the fullscreen display shader. Epoxy/OpenGL
//! calls go through a stand-in trait; compile/link error handling
//! and lazy one-shot creation match the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/app/opengl/shader.cpp";
pub const ORIGINAL_LINES: u32 = 198;
pub const STATUS: &str = "written-partial: epoxy/OpenGL calls are a stand-in trait";

pub const VERTEX_SHADER: &str = "\
#version 330
uniform vec2 fullscreen;
in vec2 texCoord;
in vec2 pos;
out vec2 texCoord_interp;

vec2 normalize_coordinates()
{
   return (vec2(2.0) * (pos / fullscreen)) - vec2(1.0);
}

void main()
{
   gl_Position = vec4(normalize_coordinates(), 0.0, 1.0);
   texCoord_interp = texCoord;
}
";

pub const FRAGMENT_SHADER: &str = "\
#version 330
uniform sampler2D image_texture;
in vec2 texCoord_interp;
out vec4 fragColor;

void main()
{
   vec4 rgba = texture(image_texture, texCoord_interp);
   fragColor = pow(rgba, vec4(0.45, 0.45, 0.45, 1.0));
}
";
// Fragment gamma is a hard-coded Rec.709 approximation; upstream
// notes OpenColorIO should replace it eventually.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderKind { Vertex, Fragment }

/// OpenGL entry points used here.
pub trait Gl {
    fn create_program(&mut self) -> u32;
    fn create_shader(&mut self, kind: ShaderKind) -> u32;
    fn shader_source(&mut self, shader: u32, source: &str);
    fn compile_shader(&mut self, shader: u32);
    fn shader_compile_status(&mut self, shader: u32) -> bool;
    fn shader_info_log(&mut self, shader: u32) -> String;
    fn attach_shader(&mut self, program: u32, shader: u32);
    fn bind_frag_data_location(&mut self, program: u32, color: u32,
                               name: &str);
    fn link_program(&mut self, program: u32);
    fn program_link_status(&mut self, program: u32) -> bool;
    fn program_info_log(&mut self, program: u32) -> String;
    fn get_attrib_location(&mut self, program: u32, name: &str) -> i32;
    fn get_uniform_location(&mut self, program: u32, name: &str) -> i32;
    fn use_program(&mut self, program: u32);
    fn uniform_1i(&mut self, location: i32, value: i32);
    fn uniform_2f(&mut self, location: i32, x: f32, y: f32);
    fn delete_program(&mut self, program: u32);
}

/// Numbered shader source + log, as logged on compile/link errors.
pub fn shader_error_report(task: &str, log: &str, code: &str) -> String {
    let mut out = format!("Shader: {task} error:\n===== shader string ====\n");
    for (index, line) in code.lines().enumerate() {
        let number = index + 1;
        if number < 10 {
            out.push_str(&format!(" {number} {line}\n"));
        } else {
            out.push_str(&format!("{number} {line}\n"));
        }
    }
    out.push_str(log);
    out
}

pub fn compile_shader_program(gl: &mut dyn Gl,
                              log_error: &mut dyn FnMut(&str)) -> u32 {
    let shaders = [(VERTEX_SHADER, ShaderKind::Vertex),
                   (FRAGMENT_SHADER, ShaderKind::Fragment)];
    let program = gl.create_program();
    for (source, kind) in shaders {
        let shader = gl.create_shader(kind);
        gl.shader_source(shader, source);
        gl.compile_shader(shader);
        if !gl.shader_compile_status(shader) {
            let log = gl.shader_info_log(shader);
            log_error(&shader_error_report("compile", &log, source));
            return 0;
        }
        gl.attach_shader(program, shader);
    }
    gl.bind_frag_data_location(program, 0, "fragColor");
    gl.link_program(program);
    if !gl.program_link_status(program) {
        let log = gl.program_info_log(program);
        log_error(&shader_error_report("linking", &log, VERTEX_SHADER));
        log_error(&shader_error_report("linking", &log, FRAGMENT_SHADER));
        return 0;
    }
    program
}

#[derive(Clone, Debug)]
pub struct OpenGlShader {
    pub position_attribute_location: i32,
    pub tex_coord_attribute_location: i32,
    pub shader_program: u32,
    pub image_texture_location: i32,
    pub fullscreen_location: i32,
    pub shader_compile_attempted: bool,
}

impl Default for OpenGlShader {
    fn default() -> Self {
        Self { position_attribute_location: -1,
            tex_coord_attribute_location: -1, shader_program: 0,
            image_texture_location: -1, fullscreen_location: -1,
            shader_compile_attempted: false }
    }
}

impl OpenGlShader {
    pub const POSITION_ATTRIBUTE_NAME: &'static str = "pos";
    pub const TEX_COORD_ATTRIBUTE_NAME: &'static str = "texCoord";

    pub fn get_position_attrib_location(&mut self, gl: &mut dyn Gl) -> i32 {
        if self.position_attribute_location == -1 {
            self.position_attribute_location = gl.get_attrib_location(
                self.shader_program, Self::POSITION_ATTRIBUTE_NAME);
        }
        self.position_attribute_location
    }
    pub fn get_tex_coord_attrib_location(&mut self, gl: &mut dyn Gl) -> i32 {
        if self.tex_coord_attribute_location == -1 {
            self.tex_coord_attribute_location = gl.get_attrib_location(
                self.shader_program, Self::TEX_COORD_ATTRIBUTE_NAME);
        }
        self.tex_coord_attribute_location
    }
    pub fn bind(&mut self, gl: &mut dyn Gl, width: i32, height: i32,
                log_error: &mut dyn FnMut(&str)) {
        self.create_shader_if_needed(gl, log_error);
        if self.shader_program == 0 { return; }
        gl.use_program(self.shader_program);
        gl.uniform_1i(self.image_texture_location, 0);
        gl.uniform_2f(self.fullscreen_location, width as f32, height as f32);
    }
    pub fn unbind(&mut self) {}
    pub fn get_shader_program(&self) -> u32 { self.shader_program }

    pub fn create_shader_if_needed(&mut self, gl: &mut dyn Gl,
                                   log_error: &mut dyn FnMut(&str)) {
        if self.shader_program != 0 || self.shader_compile_attempted {
            return;
        }
        self.shader_compile_attempted = true;
        self.shader_program = compile_shader_program(gl, log_error);
        if self.shader_program == 0 { return; }
        gl.use_program(self.shader_program);
        self.image_texture_location =
            gl.get_uniform_location(self.shader_program, "image_texture");
        if self.image_texture_location < 0 {
            log_error("Shader doesn't contain the 'image_texture' uniform.");
            self.destroy_shader(gl);
            return;
        }
        self.fullscreen_location =
            gl.get_uniform_location(self.shader_program, "fullscreen");
        if self.fullscreen_location < 0 {
            log_error("Shader doesn't contain the 'fullscreen' uniform.");
            self.destroy_shader(gl);
        }
    }

    pub fn destroy_shader(&mut self, gl: &mut dyn Gl) {
        gl.delete_program(self.shader_program);
        self.shader_program = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct FakeGl {
        compile_ok: bool, link_ok: bool,
        uniforms: Vec<(String, i32)>, calls: Vec<String>,
    }
    impl Gl for FakeGl {
        fn create_program(&mut self) -> u32 { 7 }
        fn create_shader(&mut self, _k: ShaderKind) -> u32 { 3 }
        fn shader_source(&mut self, _s: u32, _src: &str) {}
        fn compile_shader(&mut self, _s: u32) {}
        fn shader_compile_status(&mut self, _s: u32) -> bool { self.compile_ok }
        fn shader_info_log(&mut self, _s: u32) -> String { "bad".into() }
        fn attach_shader(&mut self, _p: u32, _s: u32) {}
        fn bind_frag_data_location(&mut self, _p: u32, _c: u32, _n: &str) {}
        fn link_program(&mut self, _p: u32) {}
        fn program_link_status(&mut self, _p: u32) -> bool { self.link_ok }
        fn program_info_log(&mut self, _p: u32) -> String { "link bad".into() }
        fn get_attrib_location(&mut self, _p: u32, name: &str) -> i32 {
            if name == "pos" { 1 } else { 0 }
        }
        fn get_uniform_location(&mut self, _p: u32, name: &str) -> i32 {
            self.uniforms.iter().find(|(n, _)| n == name)
                .map(|(_, l)| *l).unwrap_or(-1)
        }
        fn use_program(&mut self, p: u32) { self.calls.push(format!("use:{p}")); }
        fn uniform_1i(&mut self, l: i32, v: i32) {
            self.calls.push(format!("u1i:{l}={v}"));
        }
        fn uniform_2f(&mut self, l: i32, x: f32, y: f32) {
            self.calls.push(format!("u2f:{l}={x}x{y}"));
        }
        fn delete_program(&mut self, p: u32) {
            self.calls.push(format!("delete:{p}"));
        }
    }
    #[test]
    fn compile_bind_and_cache() {
        let mut gl = FakeGl { compile_ok: true, link_ok: true,
            uniforms: vec![("image_texture".into(), 5),
                           ("fullscreen".into(), 6)],
            ..Default::default() };
        let mut shader = OpenGlShader::default();
        shader.bind(&mut gl, 800, 600, &mut |_| panic!("no error expected"));
        assert_eq!(shader.get_shader_program(), 7);
        assert!(gl.calls.contains(&"u2f:6=800x600".to_string()));
        assert_eq!(shader.get_position_attrib_location(&mut gl), 1);
        // Second bind does not recompile.
        shader.bind(&mut gl, 800, 600, &mut |_| {});
        assert_eq!(gl.calls.iter().filter(|c| c.starts_with("use:")).count(), 3);
    }
    #[test]
    fn compile_failure_not_retried() {
        let mut gl = FakeGl::default();
        let mut shader = OpenGlShader::default();
        let mut errors = Vec::new();
        shader.bind(&mut gl, 10, 10, &mut |e| errors.push(e.to_string()));
        assert_eq!(shader.get_shader_program(), 0);
        assert!(errors[0].contains("compile error"));
        shader.bind(&mut gl, 10, 10, &mut |e| errors.push(e.to_string()));
        assert_eq!(errors.len(), 1);
    }
    #[test]
    fn missing_uniform_destroys_program() {
        let mut gl = FakeGl { compile_ok: true, link_ok: true,
            ..Default::default() };
        let mut shader = OpenGlShader::default();
        let mut errors = Vec::new();
        shader.create_shader_if_needed(&mut gl,
            &mut |e| errors.push(e.to_string()));
        assert_eq!(shader.get_shader_program(), 0);
        assert!(errors[0].contains("image_texture"));
    }
}
