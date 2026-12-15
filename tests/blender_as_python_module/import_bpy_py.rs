//! Rust transcription of upstream `tests/blender_as_python_module/import_bpy.py`.
//!
//! Imports `bpy` as a Python module (checking for dynamic-loader errors),
//! exposes the bundled modules, then imports the bundled third-party
//! libraries. The OpenVDB import tries the new name first and falls back
//! to the old names. Module loading is modelled by a stand-in loader.

pub const ORIGINAL_PATH: &str = "tests/blender_as_python_module/import_bpy.py";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written";

/// Stand-in for Python's import system plus `bpy.utils`.
pub trait ModuleLoader {
    /// `import <name>`; `Err` models `ModuleNotFoundError`.
    fn import(&mut self, name: &str) -> Result<(), String>;
    /// `bpy.utils.expose_bundled_modules()`.
    fn expose_bundled_modules(&mut self);
}

/// Bundled libraries imported unconditionally, in script order
/// (`from pxr import Usd` first).
pub const BUNDLED_IMPORTS: &[&str] = &["pxr.Usd", "MaterialX", "OpenImageIO", "PyOpenColorIO"];

/// Run the script body. `argv[1]` is appended to `sys.path` first.
/// Returns the names successfully imported, in order.
pub fn run<L: ModuleLoader>(loader: &mut L, argv: &[String]) -> Result<Vec<String>, String> {
    let _module_dir = argv
        .get(1)
        .ok_or_else(|| "missing install-prefix argument".to_string())?;
    let mut imported = Vec::new();
    // Just import `bpy` and see if there are any dynamic loader errors.
    loader.import("bpy")?;
    imported.push("bpy".to_string());
    loader.expose_bundled_modules();
    for name in BUNDLED_IMPORTS {
        loader.import(name)?;
        imported.push(name.to_string());
    }
    // Test both old and new names, remove when all 4.4 libs have landed.
    match loader.import("pyopenvdb") {
        Ok(()) => imported.push("pyopenvdb".to_string()),
        Err(_) => {
            loader.import("openvdb")?;
            imported.push("openvdb".to_string());
            loader.import("oslquery")?;
            imported.push("oslquery".to_string());
        }
    }
    Ok(imported)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    struct FakeLoader {
        available: HashSet<String>,
        exposed: bool,
        attempted: Vec<String>,
    }
    impl FakeLoader {
        fn with(names: &[&str]) -> Self {
            FakeLoader {
                available: names.iter().map(|s| s.to_string()).collect(),
                exposed: false,
                attempted: Vec::new(),
            }
        }
    }
    impl ModuleLoader for FakeLoader {
        fn import(&mut self, name: &str) -> Result<(), String> {
            self.attempted.push(name.to_string());
            if self.available.contains(name) {
                Ok(())
            } else {
                Err(format!("ModuleNotFoundError: {name}"))
            }
        }
        fn expose_bundled_modules(&mut self) {
            self.exposed = true;
        }
    }

    fn argv() -> Vec<String> {
        vec!["import_bpy.py".into(), "/install".into()]
    }

    #[test]
    fn new_openvdb_name() {
        let mut loader = FakeLoader::with(&[
            "bpy", "pxr.Usd", "MaterialX", "OpenImageIO", "PyOpenColorIO", "pyopenvdb",
        ]);
        let imported = run(&mut loader, &argv()).unwrap();
        assert!(loader.exposed);
        assert_eq!(imported.last().unwrap(), "pyopenvdb");
        assert!(!loader.attempted.contains(&"openvdb".to_string()));
    }

    #[test]
    fn old_openvdb_fallback_imports_oslquery() {
        let mut loader = FakeLoader::with(&[
            "bpy", "pxr.Usd", "MaterialX", "OpenImageIO", "PyOpenColorIO", "openvdb",
            "oslquery",
        ]);
        let imported = run(&mut loader, &argv()).unwrap();
        assert_eq!(&imported[imported.len() - 2..], &["openvdb", "oslquery"]);
    }

    #[test]
    fn missing_bpy_fails_immediately() {
        let mut loader = FakeLoader::with(&[]);
        assert!(run(&mut loader, &argv()).is_err());
        assert_eq!(loader.attempted, vec!["bpy"]);
        assert!(!loader.exposed);
    }
}
