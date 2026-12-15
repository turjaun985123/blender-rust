//! Rust transcription of upstream `tests/blender_as_python_module/cleanup_bpy.py`.
//!
//! The script imports `bpy` as a module and registers a custom property
//! with an update handler on `bpy.types.Object`. That used to leak memory
//! and crash because `bpy/__init__.so` cleanup is not guaranteed by
//! CPython (see #148959); the test passing is simply reaching interpreter
//! shutdown cleanly. `bpy` is modelled by a recording stand-in.

pub const ORIGINAL_PATH: &str = "tests/blender_as_python_module/cleanup_bpy.py";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

/// Stand-in for the `bpy` module surface this script touches.
pub trait Bpy {
    /// `bpy.props.FloatProperty(update=handler)`, assigned to
    /// `bpy.types.Object.custom_property`.
    fn set_object_custom_property_float(&mut self, update_handler: fn());
}

/// The `_update_handler(self, context)` callback: deliberately a no-op;
/// only its registration (and later cleanup) matters.
pub fn update_handler() {}

/// `main()`: register the custom property with the update handler.
pub fn main<B: Bpy>(bpy: &mut B) {
    bpy.set_object_custom_property_float(update_handler);
}

/// Module setup: `sys.path.append(sys.argv[1])` then `import bpy`.
/// Returns the directory appended (the install prefix passed by CTest).
pub fn module_search_path(argv: &[String]) -> Option<&str> {
    argv.get(1).map(|s| s.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct FakeBpy {
        registered: Vec<fn()>,
    }
    impl Bpy for FakeBpy {
        fn set_object_custom_property_float(&mut self, update_handler: fn()) {
            self.registered.push(update_handler);
        }
    }

    #[test]
    fn main_registers_float_property_with_handler() {
        let mut bpy = FakeBpy::default();
        main(&mut bpy);
        assert_eq!(bpy.registered.len(), 1);
        // Handler is callable and does nothing (must not panic).
        bpy.registered[0]();
    }

    #[test]
    fn argv1_is_module_dir() {
        let argv = vec!["cleanup_bpy.py".into(), "/install".into()];
        assert_eq!(module_search_path(&argv), Some("/install"));
        assert_eq!(module_search_path(&argv[..1]), None);
    }
}
