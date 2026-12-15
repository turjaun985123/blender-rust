//! Rust port of upstream `source/blender/blenloader/tests/blendfile_loading_base_test.h`.
//!
//! Declaration of the shared gtest fixture for blend-file loading tests:
//! class-level setup/teardown, per-test teardown, blendfile load/free and
//! depsgraph create/free, holding the loaded `BlendFileData` and depsgraph.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/tests/blendfile_loading_base_test.h";
pub const ORIGINAL_LINES: u32 = 50;
pub const STATUS: &str = "written";

use std::collections::BTreeMap;

/// `eEvaluationMode` (DEG_depsgraph.h), reduced to the modes tests use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode {
    Viewport,
    Render,
}

/// Stand-in for `Main` inside `BlendFileData`.
#[derive(Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub versionfile: i32,
    pub subversionfile: i32,
    pub datablocks: BTreeMap<&'static str, Vec<String>>,
}

impl Main {
    pub fn add(&mut self, id_type: &'static str, name: &str) {
        self.datablocks.entry(id_type).or_default().push(name.to_string());
    }
    pub fn find(&self, id_type: &str, name: &str) -> bool {
        self.datablocks.get(id_type).is_some_and(|v| v.iter().any(|n| n == name))
    }
    pub fn first_scene(&self) -> Option<&str> {
        self.datablocks.get("Scene")?.first().map(String::as_str)
    }
}

/// Stand-in for `BlendFileData` (BLO_readfile.h).
#[derive(Debug, Default)]
pub struct BlendFileData {
    pub main: Main,
    pub user: Option<String>,
}

/// Stand-in for `Depsgraph`: bound to a scene + view layer in a mode.
#[derive(Debug)]
pub struct Depsgraph {
    pub scene: String,
    pub view_layer: String,
    pub mode: EvaluationMode,
    pub evaluated_objects: usize,
}

/// `BlendfileLoadingBaseTest`: the fixture interface. Implementations live
/// in the `_cc` counterpart; derived fixtures (e.g. `BlendfileLoadingTest`)
/// only add test cases.
pub trait BlendfileLoadingBaseTest {
    /// `SetUpTestCase`: one-time global init (BKE, node types, RNA...).
    fn set_up_test_case();
    /// `TearDownTestCase`: matching global shutdown.
    fn tear_down_test_case();
    /// `TearDown`: per-test cleanup — free depsgraph and blend file.
    fn tear_down(&mut self);
    /// `blendfile_load(filepath)`: false when the file cannot be read.
    fn blendfile_load(&mut self, filepath: &str) -> bool;
    /// `blendfile_free`.
    fn blendfile_free(&mut self);
    /// `depsgraph_create(mode)` for the active scene/view layer.
    fn depsgraph_create(&mut self, mode: EvaluationMode);
    /// `depsgraph_free`.
    fn depsgraph_free(&mut self);
    /// The loaded data, if any (`bfd` member in the original).
    fn blend_file_data(&self) -> Option<&BlendFileData>;
    /// The depsgraph, if created (`depsgraph` member in the original).
    fn depsgraph(&self) -> Option<&Depsgraph>;
    /// Convenience mirroring tests reaching `bfd->main`.
    fn bmain(&self) -> Option<&Main> {
        self.blend_file_data().map(|bfd| &bfd.main)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_lookup_helpers() {
        let mut main = Main::default();
        main.add("Scene", "Scene");
        main.add("Object", "Cube");
        assert!(main.find("Object", "Cube"));
        assert!(!main.find("Object", "Sphere"));
        assert_eq!(main.first_scene(), Some("Scene"));
    }
}
