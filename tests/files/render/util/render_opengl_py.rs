//! Rust transcription of upstream `tests/files/render/util/render_opengl.py`:
//! render frame 1 with OpenGL (animation mode) and quit Blender.

pub const ORIGINAL_PATH: &str = "tests/files/render/util/render_opengl.py";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

/// Stand-in for the `bpy`/scene surface `render` drives.
pub trait OpenGlContext {
    fn set_frame_start(&mut self, frame: i32);
    fn set_frame_end(&mut self, frame: i32);
    /// `bpy.ops.render.opengl(animation=True)`.
    fn render_opengl_animation(&mut self);
    /// `bpy.ops.wm.quit_blender()`.
    fn quit_blender(&mut self);
}

/// `render(context)`.
pub fn render<C: OpenGlContext>(context: &mut C) {
    context.set_frame_start(1);
    context.set_frame_end(1);
    context.render_opengl_animation();
    context.quit_blender();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        frame_start: i32,
        frame_end: i32,
        calls: Vec<String>,
    }
    impl OpenGlContext for Fake {
        fn set_frame_start(&mut self, frame: i32) {
            self.frame_start = frame;
        }
        fn set_frame_end(&mut self, frame: i32) {
            self.frame_end = frame;
        }
        fn render_opengl_animation(&mut self) {
            self.calls.push("opengl animation=True".into());
        }
        fn quit_blender(&mut self) {
            self.calls.push("quit".into());
        }
    }

    #[test]
    fn renders_single_frame_then_quits() {
        let mut ctx = Fake {
            frame_start: 10,
            frame_end: 250,
            ..Default::default()
        };
        render(&mut ctx);
        assert_eq!((ctx.frame_start, ctx.frame_end), (1, 1));
        assert_eq!(ctx.calls, vec!["opengl animation=True", "quit"]);
    }
}
