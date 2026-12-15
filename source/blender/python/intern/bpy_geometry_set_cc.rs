//! Conversion of upstream Blender file `source/blender/python/intern/bpy_geometry_set.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_geometry_set.cc";
pub const ORIGINAL_LINES: u32 = 498;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE GeometrySet/components, depsgraph evaluation, RNA ID wrapping";

pub const TYPE_NAME: &str = "GeometrySet";
pub const METHODS: &[&str] = &["from_evaluated_object", "instances_pointcloud", "instance_references"];
pub const GETSET: &[&str] = &[
    "name", "mesh", "mesh_base", "pointcloud", "curves", "volume", "grease_pencil" ];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GeometrySetRecord {
    pub name: String,
    pub mesh: Option<String>,
    pub pointcloud: Option<String>,
    pub curves: Option<String>,
    pub volume: Option<String>,
    pub grease_pencil: Option<String>,
    pub instance_references: Vec<Option<String>>,
    pub instances_num: usize,
    pub instances_pointcloud_cached: bool,
}
impl GeometrySetRecord {
    pub fn new() -> Self { Self::default() }
    pub fn set_name(&mut self, name: Option<&str>) -> Result<(), String> {
        match name {
            Some(n) => { self.name = n.to_string(); Ok(()) }
            None => Err("expected a string".to_string()),
        }
    }
    /// `mesh` ensures final subdivision; `mesh_base` does not. Both are
    /// None when the set has no mesh.
    pub fn mesh(&self, subdivided: impl FnOnce(&str) -> String) -> Option<String> {
        self.mesh.as_deref().map(subdivided)
    }
    pub fn mesh_base(&self) -> Option<&str> { self.mesh.as_deref() }
    /// Lazily built (and cached) pointcloud encoding the instances;
    /// None when there are no instances.
    pub fn instances_pointcloud(&mut self) -> Option<usize> {
        if self.instances_num == 0 && self.instance_references.is_empty() {
            return None;
        }
        self.instances_pointcloud_cached = true;
        Some(self.instances_num)
    }
    pub fn instance_references(&self) -> &[Option<String>] { &self.instance_references }
    pub fn repr(&self) -> String {
        format!("<GeometrySet '{}' mesh={} instances={}>",
                self.name, self.mesh.is_some(), self.instances_num)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvaluatedObjectCheck {
    pub is_object: bool,
    pub type_name: String,
    pub is_evaluated: bool,
    pub has_geometry_component: bool,
    pub geometry_evaluated: bool,
    pub has_depsgraph: bool,
    pub is_instance_collection: bool,
}
/// `from_evaluated_object` validation chain, upstream error messages.
pub fn from_evaluated_object(check: &EvaluatedObjectCheck) -> Result<bool, String> {
    if !check.is_object {
        return Err(format!("Expected an Object, not {}", check.type_name));
    }
    if !check.is_evaluated {
        return Err("Expected an evaluated object".to_string());
    }
    if !check.has_geometry_component {
        return Err(format!("Expected a geometry object, not {}", check.type_name));
    }
    if !check.geometry_evaluated {
        return Err("Object geometry is not yet evaluated, is the depsgraph evaluated?"
            .to_string());
    }
    if !check.has_depsgraph {
        return Err("Object is not owned by a depsgraph".to_string());
    }
    // Instance collections become a single identity-transform instance.
    Ok(check.is_instance_collection)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn record() {
        let mut g = GeometrySetRecord::new();
        assert!(g.set_name(None).is_err());
        g.set_name(Some("geo")).unwrap();
        assert!(g.instances_pointcloud().is_none());
        g.instances_num = 3;
        assert_eq!(g.instances_pointcloud(), Some(3));
        assert!(g.instances_pointcloud_cached);
        let bad = EvaluatedObjectCheck { is_object: true, type_name: "Mesh".into(),
            is_evaluated: false, has_geometry_component: true,
            geometry_evaluated: true, has_depsgraph: true, is_instance_collection: false };
        assert!(from_evaluated_object(&bad).is_err());
    }
}
