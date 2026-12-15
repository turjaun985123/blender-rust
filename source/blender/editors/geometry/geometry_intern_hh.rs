//! Internal declarations: geometry operator registration functions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/geometry/geometry_intern.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

/// One declared `GEOMETRY_OT_*` registration function and the file
/// that defines it (all in geometry_attributes.cc except the last).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDecl {
    pub function: &'static str,
    pub idname: &'static str,
    pub defined_in: &'static str,
}
pub const DECLARED_OPERATORS: [OperatorDecl; 9] = [
    OperatorDecl { function: "GEOMETRY_OT_attribute_add", idname: "GEOMETRY_OT_attribute_add", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_attribute_remove", idname: "GEOMETRY_OT_attribute_remove", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_color_attribute_add", idname: "GEOMETRY_OT_color_attribute_add", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_color_attribute_remove", idname: "GEOMETRY_OT_color_attribute_remove", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_color_attribute_render_set", idname: "GEOMETRY_OT_color_attribute_render_set", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_color_attribute_duplicate", idname: "GEOMETRY_OT_color_attribute_duplicate", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_attribute_convert", idname: "GEOMETRY_OT_attribute_convert", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_color_attribute_convert", idname: "GEOMETRY_OT_color_attribute_convert", defined_in: "geometry_attributes.cc" },
    OperatorDecl { function: "GEOMETRY_OT_geometry_randomization", idname: "GEOMETRY_OT_geometry_randomization", defined_in: "geometry_randomization.cc" },
];
pub fn find_decl(idname: &str) -> Option<&'static OperatorDecl> {
    DECLARED_OPERATORS.iter().find(|d| d.idname == idname)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declarations_are_unique() {
        let mut names: Vec<_> = DECLARED_OPERATORS.iter().map(|d| d.idname).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 9);
        assert_eq!(find_decl("GEOMETRY_OT_attribute_add").unwrap().defined_in,
                   "geometry_attributes.cc");
    }
}
