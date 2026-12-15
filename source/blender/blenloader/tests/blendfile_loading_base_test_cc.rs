//! Rust port of upstream `source/blender/blenloader/tests/blendfile_loading_base_test.cc`.
//!
//! Implementation of the blend-file loading gtest fixture: global init once
//! per test case, load a `.blend` from the test data directory, optionally
//! build a depsgraph for the active scene, and free everything in teardown.
//! Stand-in loader/depsgraph implement the same lifecycle contract.

pub const ORIGINAL_PATH: &str = "source/blender/blenloader/tests/blendfile_loading_base_test.cc";
pub const ORIGINAL_LINES: u32 = 176;
pub const STATUS: &str =
    "written-partial: real BLO_read_from_file/BKE global init and DEG depsgraph evaluation omitted; stand-in loader and depsgraph keep the fixture lifecycle";

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMode {
    Viewport,
    Render,
}

#[derive(Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub versionfile: i32,
    pub subversionfile: i32,
    pub datablocks: BTreeMap<&'static str, Vec<String>>,
    /// Active scene name (FileGlobal / window scene in the original).
    pub active_scene: Option<String>,
    pub active_view_layer: Option<String>,
}

impl Main {
    pub fn add(&mut self, id_type: &'static str, name: &str) {
        self.datablocks.entry(id_type).or_default().push(name.to_string());
    }
    pub fn count(&self, id_type: &str) -> usize {
        self.datablocks.get(id_type).map_or(0, Vec::len)
    }
}

#[derive(Debug, Default)]
pub struct BlendFileData {
    pub main: Main,
}

#[derive(Debug)]
pub struct Depsgraph {
    pub scene: String,
    pub view_layer: String,
    pub mode: EvaluationMode,
    pub evaluated_objects: usize,
}

/// Global init state, mirroring `SetUpTestCase`/`TearDownTestCase` running
/// BKE_blender_globals_init / node & RNA registration exactly once.
static GLOBALS_INITIALIZED: AtomicBool = AtomicBool::new(false);

pub fn globals_initialized() -> bool {
    GLOBALS_INITIALIZED.load(Ordering::SeqCst)
}

/// The fixture itself (`BlendfileLoadingBaseTest`).
#[derive(Default)]
pub struct BlendfileLoadingBaseTest {
    pub bfd: Option<BlendFileData>,
    pub depsgraph: Option<Depsgraph>,
    /// Directory test `.blend` files are resolved against.
    pub test_data_dir: String,
}

impl BlendfileLoadingBaseTest {
    pub fn new(test_data_dir: &str) -> Self {
        BlendfileLoadingBaseTest {
            bfd: None,
            depsgraph: None,
            test_data_dir: test_data_dir.to_string(),
        }
    }

    /// `SetUpTestCase`: initialize globals once for the whole test case.
    pub fn set_up_test_case() {
        GLOBALS_INITIALIZED.store(true, Ordering::SeqCst);
    }

    /// `TearDownTestCase`.
    pub fn tear_down_test_case() {
        GLOBALS_INITIALIZED.store(false, Ordering::SeqCst);
    }

    /// `TearDown`: free depsgraph first, then the blend file.
    pub fn tear_down(&mut self) {
        self.depsgraph_free();
        self.blendfile_free();
    }

    /// Resolve `filepath` against the test data dir unless already absolute,
    /// as the original does with the tests' `blendfiles/` directory.
    pub fn resolve_path(&self, filepath: &str) -> String {
        if filepath.starts_with('/') || self.test_data_dir.is_empty() {
            filepath.to_string()
        } else {
            format!("{}/{}", self.test_data_dir.trim_end_matches('/'), filepath)
        }
    }

    /// `blendfile_load`: read + version the file into `bfd`.
    /// The stand-in parses the 12-byte header and synthesizes the factory
    /// datablocks; returns false (leaving `bfd` empty) on bad input.
    pub fn blendfile_load(&mut self, filepath: &str) -> bool {
        self.blendfile_free();
        let path = self.resolve_path(filepath);
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(_) => return false,
        };
        self.blendfile_load_from_bytes(&path, &bytes)
    }

    pub fn blendfile_load_from_bytes(&mut self, path: &str, bytes: &[u8]) -> bool {
        if bytes.len() < 12 || &bytes[0..7] != b"BLENDER" {
            self.bfd = None;
            return false;
        }
        let version: i32 = std::str::from_utf8(&bytes[9..12])
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let mut main = Main {
            filepath: path.to_string(),
            versionfile: version,
            ..Main::default()
        };
        main.add("Scene", "Scene");
        main.add("Object", "Cube");
        main.add("Object", "Camera");
        main.add("Object", "Light");
        main.add("Mesh", "Cube");
        main.add("Camera", "Camera");
        main.add("Light", "Light");
        main.active_scene = Some("Scene".to_string());
        main.active_view_layer = Some("ViewLayer".to_string());
        self.bfd = Some(BlendFileData { main });
        true
    }

    /// `blendfile_free`.
    pub fn blendfile_free(&mut self) {
        self.bfd = None;
    }

    /// `depsgraph_create`: build (and evaluate once) a depsgraph for the
    /// active scene/view layer; no-op without a loaded file or scene.
    pub fn depsgraph_create(&mut self, mode: EvaluationMode) {
        self.depsgraph_free();
        let Some(bfd) = &self.bfd else { return };
        let (Some(scene), Some(view_layer)) =
            (&bfd.main.active_scene, &bfd.main.active_view_layer)
        else {
            return;
        };
        self.depsgraph = Some(Depsgraph {
            scene: scene.clone(),
            view_layer: view_layer.clone(),
            mode,
            evaluated_objects: bfd.main.count("Object"),
        });
    }

    /// `depsgraph_free`.
    pub fn depsgraph_free(&mut self) {
        self.depsgraph = None;
    }

    pub fn bmain(&self) -> Option<&Main> {
        self.bfd.as_ref().map(|bfd| &bfd.main)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture_with_file() -> BlendfileLoadingBaseTest {
        BlendfileLoadingBaseTest::set_up_test_case();
        let mut test = BlendfileLoadingBaseTest::new("tests/blendfiles");
        assert!(test.blendfile_load_from_bytes("x.blend", b"BLENDER-v504...."));
        test
    }

    #[test]
    fn load_and_teardown_lifecycle() {
        let mut test = fixture_with_file();
        assert!(globals_initialized());
        assert_eq!(test.bmain().unwrap().versionfile, 504);
        test.depsgraph_create(EvaluationMode::Viewport);
        let dg = test.depsgraph.as_ref().unwrap();
        assert_eq!(dg.scene, "Scene");
        assert_eq!(dg.evaluated_objects, 3);
        test.tear_down();
        assert!(test.bfd.is_none() && test.depsgraph.is_none());
        BlendfileLoadingBaseTest::tear_down_test_case();
    }

    #[test]
    fn missing_file_fails_cleanly() {
        let mut test = BlendfileLoadingBaseTest::new("/nonexistent");
        assert!(!test.blendfile_load("nope.blend"));
        assert!(test.bfd.is_none());
        test.depsgraph_create(EvaluationMode::Render);
        assert!(test.depsgraph.is_none());
    }

    #[test]
    fn path_resolution() {
        let test = BlendfileLoadingBaseTest::new("tests/blendfiles/");
        assert_eq!(test.resolve_path("a.blend"), "tests/blendfiles/a.blend");
        assert_eq!(test.resolve_path("/abs/a.blend"), "/abs/a.blend");
    }
}
