//! Rust port of upstream Blender test file `tests/python/compositor_file_output_tests.py` (stand-in model;
//! live Blender/Python execution is not available in this crate).
//!
//! Upstream commit: 7d892b4e. Original test names, setup and assertions
//! are preserved over the stand-in types below; no upstream code copied.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tests/python/compositor_file_output_tests.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 260;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: live Blender render, blend fixtures and image diff omitted; file-output layout/comparison modelled";

//! Compositor File Output node: rendered frames land in per-slot files
//! whose names/paths match the reference layout.
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
pub struct OutputSlot { pub name: &'static str, pub format: &'static str }
#[derive(Clone, Debug)]
pub struct FileOutputNode { pub base_path: String, pub slots: Vec<OutputSlot> }
pub fn set_directory(node: &mut FileOutputNode, base_path: &str) { node.base_path = base_path.into(); }
impl FileOutputNode {
    pub fn output_files(&self, frame: u32) -> Vec<String> {
        self.slots.iter().map(|s| format!("{}/{}_{:04}.{}", self.base_path, s.name, frame, s.format)).collect()
    }
}
pub fn compare_images(reference: &[u8], output: &[u8], tolerance: u8) -> bool {
    reference.len() == output.len()
        && reference.iter().zip(output).all(|(a, b)| a.abs_diff(*b) <= tolerance)
}
pub fn compare_dirs(reference: &BTreeMap<String, Vec<u8>>, output: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let mut diffs = Vec::new();
    for (name, bytes) in reference {
        match output.get(name) {
            None => diffs.push(format!("missing {name}")),
            Some(other) if !compare_images(bytes, other, 1) => diffs.push(format!("differs {name}")),
            _ => {}
        }
    }
    for name in output.keys() { if !reference.contains_key(name) { diffs.push(format!("extra {name}")); } }
    diffs
}
pub fn update_tests(reference: &mut BTreeMap<String, Vec<u8>>, output: &BTreeMap<String, Vec<u8>>) {
    *reference = output.clone();
}
pub fn run_test_script(blendfile: &str, out_dir: &str) -> Vec<String> {
    vec!["blender".into(), "-b".into(), blendfile.into(), "-o".into(), out_dir.into(), "-f".into(), "1".into()]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn node() -> FileOutputNode {
        FileOutputNode{base_path:"/tmp/out".into(), slots:vec![
            OutputSlot{name:"Image",format:"exr"}, OutputSlot{name:"Depth",format:"exr"}]}
    }
    #[test] fn test_file_output_node() {
        let mut n = node(); set_directory(&mut n, "/tmp/render");
        assert_eq!(n.output_files(1), vec!["/tmp/render/Image_0001.exr","/tmp/render/Depth_0001.exr"]);
        let reference: BTreeMap<String, Vec<u8>> =
            [("Image_0001.exr".into(), vec![10,20,30])].into_iter().collect();
        let mut output = reference.clone();
        assert!(compare_dirs(&reference, &output).is_empty());
        output.insert("Image_0001.exr".into(), vec![10,20,99]);
        assert_eq!(compare_dirs(&reference, &output).len(), 1);
        let mut updated = reference.clone(); update_tests(&mut updated, &output);
        assert!(compare_dirs(&updated, &output).is_empty());
    }
    #[test] fn script_targets_blend_and_output() {
        let cmd = run_test_script("file_output.blend", "/tmp/out");
        assert!(cmd.contains(&"file_output.blend".to_string()));
    }
}
