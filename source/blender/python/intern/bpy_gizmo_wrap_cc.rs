//! Conversion of upstream Blender file `source/blender/python/intern/bpy_gizmo_wrap.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_gizmo_wrap.cc";
pub const ORIGINAL_LINES: u32 = 210;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); RNA deferred class registration and WM gizmo type registry";

pub const TARGET_PROPERTY_KEYWORDS: &[&str] = &["id", "type", "array_length"];
pub const BL_TARGET_PROPERTIES: &str = "bl_target_properties";
/// Default target-property type is PROP_FLOAT, array length 1.
pub const DEFAULT_PROP_TYPE: &str = "FLOAT";
pub const DEFAULT_ARRAY_LENGTH: i32 = 1;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetProperty {
    pub id: Option<String>,
    pub prop_type: String,
    pub array_length: i32,
}
impl Default for TargetProperty {
    fn default() -> Self {
        Self { id: None, prop_type: DEFAULT_PROP_TYPE.to_string(),
               array_length: DEFAULT_ARRAY_LENGTH }
    }
}
/// `bpy_gizmotype_target_property_def` validation.
pub fn target_property_def(prop: &TargetProperty) -> Result<TargetProperty, String> {
    if prop.id.is_none() {
        return Err("'id' argument not given".to_string());
    }
    if prop.array_length < 1 {
        return Err("'array_length' out of range".to_string());
    }
    Ok(prop.clone())
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GizmoTypeRecord {
    pub idname: String,
    pub srna_id: u64,
    pub struct_size: usize,
    pub target_properties: Vec<TargetProperty>,
}
/// Wrapper shape: copy userdata over the type, restore the RNA struct,
/// set struct size (gizmo only), then register properties. Target
/// properties are read from the class dict directly (no inheritance);
/// the first failure stops processing (error printed upstream).
pub fn gizmo_wrapper(
    gzt: &mut GizmoTypeRecord, userdata: &GizmoTypeRecord,
    bl_target_properties: Option<&[TargetProperty]>, wm_gizmo_size: usize,
) -> Result<(), String> {
    let srna = gzt.srna_id;
    *gzt = userdata.clone();
    gzt.srna_id = srna;
    gzt.struct_size = wm_gizmo_size;
    if let Some(props) = bl_target_properties {
        for prop in props {
            gzt.target_properties.push(target_property_def(prop)?);
        }
    }
    Ok(())
}
pub fn gizmogroup_wrapper(gzgt: &mut GizmoTypeRecord, userdata: &GizmoTypeRecord) {
    let srna = gzgt.srna_id;
    *gzgt = userdata.clone();
    gzgt.srna_id = srna;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wrapper() {
        let mut gzt = GizmoTypeRecord { srna_id: 7, ..Default::default() };
        let user = GizmoTypeRecord { idname: "GIZMO_GT_x".into(), srna_id: 99,
                                     ..Default::default() };
        let props = [TargetProperty { id: Some("offset".into()), ..Default::default() }];
        gizmo_wrapper(&mut gzt, &user, Some(&props), 128).unwrap();
        assert_eq!(gzt.srna_id, 7);
        assert_eq!(gzt.struct_size, 128);
        assert_eq!(gzt.target_properties.len(), 1);
        assert!(target_property_def(&TargetProperty::default()).is_err());
    }
}
