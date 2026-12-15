//! Registration of all geometry operators (operatortypes_geometry).
pub const ORIGINAL_PATH: &str = "source/blender/editors/geometry/geometry_ops.cc";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

/// Operator idnames in registration order.
pub const OPERATOR_IDNAMES: [&str; 9] = [
    "GEOMETRY_OT_attribute_add",
    "GEOMETRY_OT_attribute_remove",
    "GEOMETRY_OT_color_attribute_add",
    "GEOMETRY_OT_color_attribute_remove",
    "GEOMETRY_OT_color_attribute_render_set",
    "GEOMETRY_OT_color_attribute_duplicate",
    "GEOMETRY_OT_attribute_convert",
    "GEOMETRY_OT_color_attribute_convert",
    "GEOMETRY_OT_geometry_randomization",
];
/// Minimal operator-type registry stand-in (WM_operatortype_append).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorRegistry { pub registered: Vec<&'static str> }
impl OperatorRegistry {
    pub fn append(&mut self, idname: &'static str) -> bool {
        if self.registered.contains(&idname) { return false; }
        self.registered.push(idname);
        true
    }
    pub fn find(&self, idname: &str) -> bool { self.registered.contains(&idname) }
}
pub fn operatortypes_geometry(registry: &mut OperatorRegistry) -> usize {
    OPERATOR_IDNAMES.iter().filter(|&&id| registry.append(id)).count()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_is_idempotent() {
        let mut reg = OperatorRegistry::default();
        assert_eq!(operatortypes_geometry(&mut reg), 9);
        assert_eq!(operatortypes_geometry(&mut reg), 0);
        assert!(reg.find("GEOMETRY_OT_attribute_convert"));
    }
}
