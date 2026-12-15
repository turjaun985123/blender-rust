//! Rust transcription of upstream
//! `tests/files/render/util/render_denoise.py`: test for the denoising
//! Python API — merge and/or denoise EXR files next to the blend file,
//! depending on its name, then save the result as `0001.png`.

pub const ORIGINAL_PATH: &str = "tests/files/render/util/render_denoise.py";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

use std::path::Path;

/// Stand-in for the `bpy`/scene surface `denoise` drives.
pub trait DenoiseContext {
    /// `bpy.data.filepath`.
    fn data_filepath(&self) -> &str;
    /// `scene.render.filepath`.
    fn render_filepath(&self) -> &str;
    /// `bpy.ops.cycles.merge_images(...)`.
    fn merge_images(&mut self, input1: &str, input2: &str, output: &str);
    /// `bpy.ops.cycles.denoise_animation(...)`.
    fn denoise_animation(&mut self, input: &str, output: &str);
    /// `bpy.data.images.load(filepath=output)` then
    /// `image.save_render(render_filepath + '0001.png', scene=scene)`.
    fn load_and_save_render(&mut self, output_filepath: &str, save_filepath: &str);
    /// `os.remove(output_filepath)`.
    fn remove_file(&mut self, filepath: &str);
}

/// `denoise(context)`.
pub fn denoise<C: DenoiseContext>(context: &mut C) {
    let filepath = context.data_filepath().to_string();
    let output_filepath = format!("{}.output.exr", context.render_filepath());
    let basename = Path::new(&filepath)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    let input_filepath;
    if basename.contains("merge") {
        // Merge Images.
        let input_filepath1 = format!("{filepath}.input1.exr");
        let input_filepath2 = format!("{filepath}.input2.exr");
        context.merge_images(&input_filepath1, &input_filepath2, &output_filepath);
        input_filepath = output_filepath.clone();
    } else {
        input_filepath = format!("{filepath}.input.exr");
    }

    if basename.contains("denoise") {
        context.denoise_animation(&input_filepath, &output_filepath);
    }

    let save_filepath = format!("{}0001.png", context.render_filepath());
    context.load_and_save_render(&output_filepath, &save_filepath);
    context.remove_file(&output_filepath);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        filepath: String,
        calls: Vec<String>,
    }
    impl DenoiseContext for Fake {
        fn data_filepath(&self) -> &str {
            &self.filepath
        }
        fn render_filepath(&self) -> &str {
            "/out/render"
        }
        fn merge_images(&mut self, i1: &str, i2: &str, out: &str) {
            self.calls.push(format!("merge {i1} {i2} {out}"));
        }
        fn denoise_animation(&mut self, input: &str, out: &str) {
            self.calls.push(format!("denoise {input} {out}"));
        }
        fn load_and_save_render(&mut self, output: &str, save: &str) {
            self.calls.push(format!("save {output} {save}"));
        }
        fn remove_file(&mut self, filepath: &str) {
            self.calls.push(format!("remove {filepath}"));
        }
    }

    fn run(name: &str) -> Vec<String> {
        let mut ctx = Fake {
            filepath: format!("/tests/{name}.blend"),
            calls: Vec::new(),
        };
        denoise(&mut ctx);
        ctx.calls
    }

    #[test]
    fn denoise_only() {
        assert_eq!(
            run("denoise_test"),
            vec![
                "denoise /tests/denoise_test.blend.input.exr /out/render.output.exr",
                "save /out/render.output.exr /out/render0001.png",
                "remove /out/render.output.exr",
            ]
        );
    }

    #[test]
    fn merge_then_denoise_uses_merged_output_as_input() {
        assert_eq!(
            run("merge_denoise"),
            vec![
                "merge /tests/merge_denoise.blend.input1.exr \
                 /tests/merge_denoise.blend.input2.exr /out/render.output.exr",
                "denoise /out/render.output.exr /out/render.output.exr",
                "save /out/render.output.exr /out/render0001.png",
                "remove /out/render.output.exr",
            ]
        );
    }

    #[test]
    fn neither_keyword_just_saves() {
        let calls = run("plain");
        assert_eq!(calls.len(), 2);
        assert!(calls[0].starts_with("save "));
    }
}
