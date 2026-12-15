//! Render context file outputs: views, passes, metadata and saving.
//!
//! Ported from the upstream Blender file named by [`ORIGINAL_PATH`]
//! (upstream commit 7d892b4e). Written, not yet verified: this program
//! writes all code before any build is allowed.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/compositor/intern/render_context.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 199;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: image file writing modelled as an in-memory save plan";

use std::collections::HashMap;

/// One pass of a file output (a named layer/channel set).
#[derive(Clone, Debug, PartialEq)]
pub struct FileOutputPass {
    pub name: String,
    pub channels: Vec<String>,
    pub texels: Vec<[f32; 4]>,
    pub size: [i32; 2],
}

/// A file output collecting views and passes to be written at the end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileOutput {
    pub path: String,
    pub views: Vec<String>,
    pub passes: Vec<FileOutputPass>,
    pub meta_data: HashMap<String, String>,
    pub saved: bool,
}

impl FileOutput {
    pub fn new(path: &str) -> Self {
        Self { path: path.to_string(), ..Self::default() }
    }
    pub fn add_view(&mut self, view: &str) {
        if !self.views.iter().any(|v| v == view) {
            self.views.push(view.to_string());
        }
    }
    pub fn add_pass(&mut self, name: &str, channels: Vec<String>,
                    texels: Vec<[f32; 4]>, size: [i32; 2]) {
        self.passes.retain(|p| p.name != name);
        self.passes.push(FileOutputPass { name: name.to_string(), channels, texels, size });
    }
    pub fn add_meta_data(&mut self, key: &str, value: &str) {
        self.meta_data.insert(key.to_string(), value.to_string());
    }
    /// Plan the save: one entry per view/pass pair, then mark saved.
    pub fn save(&mut self) -> Vec<String> {
        let views = if self.views.is_empty() { vec!["".to_string()] } else { self.views.clone() };
        let mut written = Vec::new();
        for view in &views {
            for pass in &self.passes {
                written.push(if view.is_empty() {
                    format!("{}:{}", self.path, pass.name)
                } else {
                    format!("{}:{}:{}", self.path, view, pass.name)
                });
            }
        }
        self.saved = true;
        written
    }
}

/// Owns every file output created during a render evaluation.
#[derive(Clone, Debug, Default)]
pub struct RenderContext {
    pub file_outputs: HashMap<String, FileOutput>,
    pub frame: i32,
    pub use_gpu: bool,
    pub cancelled: bool,
}

impl RenderContext {
    pub fn new(frame: i32, use_gpu: bool) -> Self {
        Self { file_outputs: HashMap::new(), frame, use_gpu, cancelled: false }
    }
    pub fn get_file_output(&mut self, path: &str) -> &mut FileOutput {
        self.file_outputs.entry(path.to_string())
            .or_insert_with(|| FileOutput::new(path))
    }
    pub fn save_file_outputs(&mut self) -> Vec<String> {
        if self.cancelled { return Vec::new(); }
        let mut written = Vec::new();
        for output in self.file_outputs.values_mut() {
            written.extend(output.save());
        }
        written.sort();
        written
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn views_passes_and_save() {
        let mut ctx = RenderContext::new(1, true);
        let output = ctx.get_file_output("/tmp/out.exr");
        output.add_view("left");
        output.add_view("left");
        output.add_pass("Combined", vec!["R".into(), "G".into(), "B".into(), "A".into()],
                        vec![[1.0, 0.0, 0.0, 1.0]], [1, 1]);
        output.add_meta_data("Date", "2026-12-15");
        assert_eq!(ctx.file_outputs["/tmp/out.exr"].views.len(), 1);
        assert_eq!(ctx.save_file_outputs(), vec!["/tmp/out.exr:left:Combined".to_string()]);
        ctx.cancelled = true;
        assert!(ctx.save_file_outputs().is_empty());
    }
}
