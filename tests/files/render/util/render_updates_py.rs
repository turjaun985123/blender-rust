//! Rust transcription of upstream `tests/files/render/util/render_updates.py`:
//! render every frame with persistent data (testing incremental updates),
//! then save the final frame as `0001.png`.

pub const ORIGINAL_PATH: &str = "tests/files/render/util/render_updates.py";
pub const ORIGINAL_LINES: u32 = 26;
pub const STATUS: &str = "written";

/// Stand-in for the `bpy`/scene surface driven here.
pub trait UpdatesContext {
    fn frame_start(&self) -> i32;
    fn frame_end(&self) -> i32;
    /// `scene.render.use_persistent_data = True`.
    fn set_use_persistent_data(&mut self, value: bool);
    /// `scene.frame_set(frame)`.
    fn frame_set(&mut self, frame: i32);
    /// `bpy.ops.render.render()`.
    fn render(&mut self);
    /// `bpy.data.images['Render Result'].save_render(path, scene=scene)`.
    fn save_render_result(&mut self, filepath: &str);
    fn render_filepath(&self) -> &str;
}

/// `render_persistent_data_animation(context)`.
pub fn render_persistent_data_animation<C: UpdatesContext>(context: &mut C) {
    context.set_use_persistent_data(true);
    for frame in context.frame_start()..=context.frame_end() {
        context.frame_set(frame);
        context.render();
    }
    // Save the last rendered frame to the path expected by the tests.
    let filepath = format!("{}0001.png", context.render_filepath());
    context.save_render_result(&filepath);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        start: i32,
        end: i32,
        persistent: bool,
        rendered_frames: Vec<i32>,
        current: i32,
        saved: Vec<String>,
    }
    impl UpdatesContext for Fake {
        fn frame_start(&self) -> i32 {
            self.start
        }
        fn frame_end(&self) -> i32 {
            self.end
        }
        fn set_use_persistent_data(&mut self, value: bool) {
            self.persistent = value;
        }
        fn frame_set(&mut self, frame: i32) {
            self.current = frame;
        }
        fn render(&mut self) {
            assert!(self.persistent, "persistent data must be on while rendering");
            self.rendered_frames.push(self.current);
        }
        fn save_render_result(&mut self, filepath: &str) {
            self.saved.push(filepath.to_string());
        }
        fn render_filepath(&self) -> &str {
            "/out/render"
        }
    }

    #[test]
    fn renders_every_frame_inclusive_then_saves_last() {
        let mut ctx = Fake {
            start: 1,
            end: 3,
            persistent: false,
            rendered_frames: Vec::new(),
            current: 0,
            saved: Vec::new(),
        };
        render_persistent_data_animation(&mut ctx);
        assert_eq!(ctx.rendered_frames, vec![1, 2, 3]);
        assert_eq!(ctx.saved, vec!["/out/render0001.png"]);
    }
}
