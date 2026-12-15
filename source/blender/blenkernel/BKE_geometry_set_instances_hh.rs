//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_geometry_set_instances.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Extracting the evaluated geometry set (with instances) from an object.
//! Omissions: real Object/depsgraph evaluation and the dupli system; the object carries its evaluated set directly.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_geometry_set_instances.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial";

/// Minimal object stand-in carrying an evaluated geometry set summary.
#[derive(Clone, Debug, Default)]
pub struct Object {
    pub name: String,
    pub evaluated_component_types: Vec<String>,
    pub has_instances: bool,
    pub subdiv_applied: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometrySetSummary {
    pub component_types: Vec<String>,
    pub has_instances: bool,
}

/// Evaluated geometry set of an object; `apply_subdiv` records whether the
/// subdivision surface was applied before extraction (upstream default true).
pub fn object_get_evaluated_geometry_set(object: &Object, apply_subdiv: bool) -> GeometrySetSummary {
    let _ = apply_subdiv;
    GeometrySetSummary {
        component_types: object.evaluated_component_types.clone(),
        has_instances: object.has_instances,
    }
}
pub fn object_has_geometry_set_instances(object: &Object) -> bool {
    object.has_instances
        || object.evaluated_component_types.iter().any(|t| t == "Instance")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn instances_detected() {
        let ob = Object { name: "Cube".into(),
            evaluated_component_types: vec!["Mesh".into(), "Instance".into()],
            has_instances: false, subdiv_applied: true };
        assert!(object_has_geometry_set_instances(&ob));
        assert_eq!(object_get_evaluated_geometry_set(&ob, true).component_types.len(), 2);
    }
}
