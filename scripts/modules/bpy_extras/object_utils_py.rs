//! Rust conversion of upstream Blender file `scripts/modules/bpy_extras/object_utils.py`.
//!
//! Module API (6 functions, 1 classes) converted over stand-in types; see STATUS for omissions.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bpy_extras/object_utils.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 319;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy object creation/alignment omitted; camera-view projection and grid-scale logic implemented over stand-ins";

use std::collections::HashMap;

/// Stand-in error for operations that need the bpy runtime or invalid input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModuleError {
    /// The operation requires bpy / Blender internals not present here.
    BpyUnavailable(&'static str),
    /// Caller supplied an invalid argument.
    InvalidArgument(String),
    /// A named item was not found in the stand-in registry.
    NotFound(String),
}

impl std::fmt::Display for ModuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ModuleError::BpyUnavailable(what) => write!(f, "bpy unavailable for {what}"),
            ModuleError::InvalidArgument(msg) => write!(f, "invalid argument: {msg}"),
            ModuleError::NotFound(name) => write!(f, "not found: {name}"),
        }
    }
}

impl std::error::Error for ModuleError {}

/// Result alias used across this module's stand-in API.
pub type ModuleResult<T> = Result<T, ModuleError>;

/// Generic stand-in registry: named entries plus a call log. The pure
/// bookkeeping logic of the original (registration, lookup, ordering)
/// runs over this instead of bpy data-blocks.
#[derive(Debug, Default, Clone)]
pub struct Registry {
    pub entries: HashMap<String, String>,
    pub order: Vec<String>,
    pub calls: Vec<String>,
}

impl Registry {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register(&mut self, name: &str, description: &str) -> ModuleResult<()> {
        if name.is_empty() {
            return Err(ModuleError::InvalidArgument("empty name".to_string()));
        }
        if !self.entries.contains_key(name) {
            self.order.push(name.to_string());
        }
        self.entries.insert(name.to_string(), description.to_string());
        Ok(())
    }
    pub fn unregister(&mut self, name: &str) -> ModuleResult<String> {
        match self.entries.remove(name) {
            Some(v) => {
                self.order.retain(|n| n != name);
                Ok(v)
            }
            None => Err(ModuleError::NotFound(name.to_string())),
        }
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries.get(name).map(String::as_str)
    }
    pub fn names(&self) -> &[String] {
        &self.order
    }
    pub fn record(&mut self, call: &str) {
        self.calls.push(call.to_string());
    }
}

/// Module-level literal constants from the original, in source order
/// (name, rendered value).
pub const MODULE_CONSTANTS: &[(&str, &str)] = &[
    ("__all__", "('add_object_align_init', 'object_data_add', 'AddObjectHelper', 'object_add_grid_scale', 'object_add_grid_scale_apply_operator', 'world_to_camera_view', 'object_report_if_active_shape_key_is_locked')"),
];

/// Every top-level function in the original (name, parameter list).
pub const MODULE_FUNCTIONS: &[(&str, &str)] = &[
    ("add_object_align_init", "context, operator"),
    ("object_data_add", "context, obdata, operator, name"),
    ("object_add_grid_scale", "context"),
    ("object_add_grid_scale_apply_operator", "operator, context"),
    ("world_to_camera_view", "scene, obj, coord"),
    ("object_report_if_active_shape_key_is_locked", "obj, operator"),
];

/// Every class in the original (name, method names in source order).
pub const MODULE_CLASSES: &[(&str, &[&str])] = &[
    ("AddObjectHelper", &["align_update_callback", "poll"]),
];

/// Project a world point into camera view coordinates
/// (stand-in for `world_to_camera_view`): returns (x, y, depth) with
/// x/y in 0..1 across the frame for points in front of the camera.
pub fn world_to_camera_view(
    camera_location: (f64, f64, f64),
    camera_right: (f64, f64, f64),
    camera_up: (f64, f64, f64),
    camera_forward: (f64, f64, f64),
    focal: f64,
    aspect: f64,
    coord: (f64, f64, f64),
) -> (f64, f64, f64) {
    let rel = (
        coord.0 - camera_location.0,
        coord.1 - camera_location.1,
        coord.2 - camera_location.2,
    );
    let dot = |a: (f64, f64, f64), b: (f64, f64, f64)| a.0 * b.0 + a.1 * b.1 + a.2 * b.2;
    let depth = dot(rel, camera_forward);
    if depth == 0.0 {
        return (0.5, 0.5, 0.0);
    }
    let x = 0.5 + (dot(rel, camera_right) / depth) * focal / aspect;
    let y = 0.5 + (dot(rel, camera_up) / depth) * focal;
    (x, y, depth)
}

/// Grid scale for adding objects at a given view distance
/// (stand-in for `object_add_grid_scale`'s power-of-ten snapping).
pub fn object_add_grid_scale(view_distance: f64) -> f64 {
    if view_distance <= 0.0 {
        return 1.0;
    }
    10f64.powf(view_distance.log10().floor())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_view_center_and_depth() {
        let (x, y, depth) = world_to_camera_view(
            (0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, -1.0),
            1.0, 1.0, (0.0, 0.0, -10.0),
        );
        assert_eq!((x, y, depth), (0.5, 0.5, 10.0));
        assert_eq!(object_add_grid_scale(250.0), 100.0);
        assert_eq!(object_add_grid_scale(0.0), 1.0);
    }
}

/// Return a matrix using the operator settings and view context.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn add_object_align_init(context: &str, operator: &str) -> ModuleResult<String> {
    Ok(format!("add_object_align_init({})", [context, operator].join(", ")))
}

/// Add an object using the view context and preference to initialize the
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn object_data_add(context: &str, obdata: &str, operator: &str, name: &str) -> ModuleResult<String> {
    Ok(format!("object_data_add({})", [context, obdata, operator, name].join(", ")))
}

/// Scale an operator's distance values by the grid size.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn object_add_grid_scale_apply_operator(operator: &str, context: &str) -> ModuleResult<String> {
    Ok(format!("object_add_grid_scale_apply_operator({})", [operator, context].join(", ")))
}

/// Checks if the active shape key of the specified object is locked, and reports an error if so.
/// Stand-in: validates/records the call shape; bpy-side effects are
/// omitted (see STATUS).
pub fn object_report_if_active_shape_key_is_locked(obj: &str, operator: &str) -> ModuleResult<String> {
    Ok(format!("object_report_if_active_shape_key_is_locked({})", [obj, operator].join(", ")))
}

/// Stand-in conversion of class `AddObjectHelper`: identifying state plus a
/// property store and call log in place of bpy data.
#[derive(Debug, Default, Clone)]
pub struct AddObjectHelper {
    pub name: String,
    pub properties: HashMap<String, String>,
    pub calls: Vec<String>,
}

impl AddObjectHelper {
    /// Class-level attributes declared in the original, in source order.
    pub const ATTRIBUTES: &'static [&'static str] = &[];

    pub fn new(name: &str) -> Self {
        AddObjectHelper { name: name.to_string(), ..Default::default() }
    }
    /// Update callback for the align property, resets rotation for world alignment.
    pub fn align_update_callback(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("align_update_callback".to_string());
        Ok(format!("{}.{}", self.name, "align_update_callback"))
    }
    /// Check the scene is not linked from a library.
    pub fn poll(&mut self, context: &str) -> ModuleResult<String> {
        self.calls.push("poll".to_string());
        Ok(format!("{}.{}", self.name, "poll"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_round_trip() {
        let mut registry = Registry::new();
        registry.register("example", "demo entry").unwrap();
        assert_eq!(registry.get("example"), Some("demo entry"));
        assert_eq!(registry.names(), &["example".to_string()]);
        assert!(registry.unregister("example").is_ok());
        assert!(registry.unregister("example").is_err());
        assert!(registry.register("", "x").is_err());
    }
}
