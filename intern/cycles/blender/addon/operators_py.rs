//! Cycles operators: use-nodes, denoise animation, merge images.
//! bpy Operator registration and `_cycles.denoise/merge` are stand-ins.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/addon/operators.py";
pub const ORIGINAL_LINES: u32 = 167;
pub const STATUS: &str = "written-partial: bpy Operator registration and _cycles denoise/merge are stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorResult { Finished, Cancelled }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StringPropertyDecl {
    pub attr: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub default: &'static str,
    pub subtype: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDecl {
    pub class_name: &'static str,
    pub doc: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub properties: &'static [StringPropertyDecl],
}

pub const USE_SHADING_NODES: OperatorDecl = OperatorDecl {
    class_name: "CYCLES_OT_use_shading_nodes",
    doc: "Enable nodes on a light",
    bl_idname: "cycles.use_shading_nodes", bl_label: "Use Nodes",
    properties: &[],
};
pub const DENOISE_ANIMATION: OperatorDecl = OperatorDecl {
    class_name: "CYCLES_OT_denoise_animation",
    doc: "Denoise rendered animation sequence using current scene and view layer settings. Requires denoising data passes and output to OpenEXR multilayer files",
    bl_idname: "cycles.denoise_animation", bl_label: "Denoise Animation",
    properties: &[
        StringPropertyDecl { attr: "input_filepath", name: "Input Filepath",
            description: "File path for image to denoise. If not specified, uses the render file path and frame range from the scene",
            default: "", subtype: "FILE_PATH" },
        StringPropertyDecl { attr: "output_filepath", name: "Output Filepath",
            description: "If not specified, renders will be denoised in-place",
            default: "", subtype: "FILE_PATH" },
    ],
};
pub const MERGE_IMAGES: OperatorDecl = OperatorDecl {
    class_name: "CYCLES_OT_merge_images",
    doc: "Combine OpenEXR multi-layer images rendered with different sample ranges into one image with reduced noise",
    bl_idname: "cycles.merge_images", bl_label: "Merge Images",
    properties: &[
        StringPropertyDecl { attr: "input_filepath1", name: "Input Filepath",
            description: "File path for image to merge",
            default: "", subtype: "FILE_PATH" },
        StringPropertyDecl { attr: "input_filepath2", name: "Input Filepath",
            description: "File path for image to merge",
            default: "", subtype: "FILE_PATH" },
        StringPropertyDecl { attr: "output_filepath", name: "Output Filepath",
            description: "File path for merged image",
            default: "", subtype: "FILE_PATH" },
    ],
};
pub const CLASSES: &[OperatorDecl] =
    &[USE_SHADING_NODES, DENOISE_ANIMATION, MERGE_IMAGES];

pub fn register() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.class_name).collect()
}
pub fn unregister(registered: &mut Vec<&'static str>) {
    registered.retain(|n| !CLASSES.iter().any(|c| c.class_name == *n));
}

// ---- use shading nodes --------------------------------------------------

pub fn use_shading_nodes_poll(has_light: bool) -> bool { has_light }

pub fn use_shading_nodes_execute(light_use_nodes: Option<&mut bool>)
    -> OperatorResult {
    if let Some(use_nodes) = light_use_nodes { *use_nodes = true; }
    OperatorResult::Finished
}

// ---- denoise animation --------------------------------------------------

#[derive(Clone, Debug)]
pub struct SceneRender {
    pub filepath: String,
    pub frame_start: i32,
    pub frame_end: i32,
}

impl SceneRender {
    /// `scene.render.frame_path(frame=...)` stand-in: `####` frame
    /// placeholders, else the frame number is appended before the ext.
    pub fn frame_path(&self, frame: i32) -> String {
        frame_path(&self.filepath, frame)
    }
}

pub fn frame_path(filepath: &str, frame: i32) -> String {
    if filepath.contains('#') {
        let mut out = String::new();
        let mut chars = filepath.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '#' {
                let mut count = 1;
                while chars.peek() == Some(&'#') { chars.next(); count += 1; }
                out.push_str(&format!("{frame:0count$}"));
            } else { out.push(c); }
        }
        out
    } else if let Some(dot) = filepath.rfind('.') {
        format!("{}{:04}{}", &filepath[..dot], frame, &filepath[dot..])
    } else {
        format!("{filepath}{frame:04}")
    }
}

pub trait DenoiseBackend {
    fn denoise(&mut self, input: &[String], output: &[String])
        -> Result<(), String>;
    fn merge(&mut self, input: &[String], output: &str)
        -> Result<(), String>;
}

pub type Report<'a> = &'a mut dyn FnMut(&str, &str);

/// Returns (result, in_filepaths, out_filepaths). The scene filepath
/// is restored even on the missing-frame error path.
pub fn denoise_animation_execute(
    input_filepath: &str, output_filepath: &str,
    scene: &mut SceneRender,
    file_exists: &dyn Fn(&str) -> bool,
    backend: &mut dyn DenoiseBackend,
    report: Report,
) -> OperatorResult {
    let mut in_filepaths = Vec::new();
    let mut out_filepaths = Vec::new();
    if !input_filepath.is_empty() {
        let out = if output_filepath.is_empty() { input_filepath }
            else { output_filepath };
        in_filepaths.push(input_filepath.to_string());
        out_filepaths.push(out.to_string());
    } else {
        let in_filepath = scene.filepath.clone();
        let out_filepath = if output_filepath.is_empty() {
            in_filepath.clone()
        } else { output_filepath.to_string() };
        let original_filepath = scene.filepath.clone();
        for frame in scene.frame_start..=scene.frame_end {
            scene.filepath = in_filepath.clone();
            let filepath = scene.frame_path(frame);
            in_filepaths.push(filepath.clone());
            if !file_exists(&filepath) {
                scene.filepath = original_filepath;
                report("ERROR", &format!(
                    "Frame '{filepath}' not found, animation must be complete"));
                return OperatorResult::Cancelled;
            }
            scene.filepath = out_filepath.clone();
            out_filepaths.push(scene.frame_path(frame));
        }
        scene.filepath = original_filepath;
    }
    match backend.denoise(&in_filepaths, &out_filepaths) {
        Ok(()) => report("INFO", "Denoising completed"),
        Err(e) => report("ERROR", &e),
    }
    // Upstream returns FINISHED even when denoising raised.
    OperatorResult::Finished
}

pub fn merge_images_execute(input1: &str, input2: &str, output: &str,
                            backend: &mut dyn DenoiseBackend,
                            report: Report) -> OperatorResult {
    let inputs = vec![input1.to_string(), input2.to_string()];
    if let Err(e) = backend.merge(&inputs, output) {
        report("ERROR", &e);
    }
    OperatorResult::Finished
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Backend { denoised: Vec<(Vec<String>, Vec<String>)>, fail: bool }
    impl DenoiseBackend for Backend {
        fn denoise(&mut self, input: &[String], output: &[String])
            -> Result<(), String> {
            if self.fail { return Err("boom".into()); }
            self.denoised.push((input.to_vec(), output.to_vec())); Ok(())
        }
        fn merge(&mut self, _i: &[String], _o: &str) -> Result<(), String> { Ok(()) }
    }
    #[test]
    fn frame_paths() {
        assert_eq!(frame_path("/tmp/frame_####.exr", 7), "/tmp/frame_0007.exr");
        assert_eq!(frame_path("/tmp/frame.exr", 7), "/tmp/frame0007.exr");
    }
    #[test]
    fn denoise_sequence_and_missing_frame() {
        let mut scene = SceneRender { filepath: "/r/####.exr".into(),
            frame_start: 1, frame_end: 2 };
        let mut backend = Backend::default();
        let mut reports = Vec::new();
        let result = denoise_animation_execute("", "", &mut scene,
            &|_| true, &mut backend,
            &mut |kind, msg| reports.push((kind.to_string(), msg.to_string())));
        assert_eq!(result, OperatorResult::Finished);
        assert_eq!(backend.denoised[0].0, vec!["/r/0001.exr", "/r/0002.exr"]);
        assert_eq!(scene.filepath, "/r/####.exr");
        let result = denoise_animation_execute("", "", &mut scene,
            &|p| !p.contains("0002"), &mut backend, &mut |_, _| {});
        assert_eq!(result, OperatorResult::Cancelled);
        assert_eq!(scene.filepath, "/r/####.exr");
    }
    #[test]
    fn use_nodes_and_registration() {
        let mut flag = false;
        assert_eq!(use_shading_nodes_execute(Some(&mut flag)),
            OperatorResult::Finished);
        assert!(flag);
        let mut registered = register();
        assert_eq!(registered.len(), 3);
        unregister(&mut registered);
        assert!(registered.is_empty());
    }
}
