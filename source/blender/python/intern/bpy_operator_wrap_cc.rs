//! Conversion of upstream Blender file `source/blender/python/intern/bpy_operator_wrap.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_operator_wrap.cc";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); RNA deferred class registration and WM macro registration";

use std::collections::BTreeSet;
/// Stand-in `wmOperatorType` fields this file reads/writes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OperatorType {
    pub name: String, pub idname: String, pub description: String,
    pub flag: u32, pub srna: String, pub rna_ext_srna: Option<String>,
    pub translation_context: Option<String>,
    pub prop: Option<String>, pub pyop_poll: bool, pub ui: bool,
    pub properties: BTreeSet<String>,
}
/// What the Python class dict may carry for `bl_property`.
#[derive(Clone, Debug, PartialEq)]
pub enum BlProperty { Missing, Str(String), Other(String) }

/// `operator_properties_init`: register deferred properties, then resolve
/// `bl_property` (read straight from the class dict, so inheritance does
/// not apply) to the operator's default property. Errors are reported
/// (printed upstream) but do not abort registration.
pub fn operator_properties_init(ot: &mut OperatorType, bl_property: &BlProperty,
                                register: impl FnOnce(&str) -> i32) -> Vec<String> {
    let mut errors = Vec::new();
    if register(&ot.srna) != 0 { errors.push("failed to register operator props".into()); }
    match bl_property {
        BlProperty::Missing => {}
        BlProperty::Str(prop_id) => {
            if ot.properties.contains(prop_id) { ot.prop = Some(prop_id.clone()); }
            else { errors.push(format!("{:.200}.bl_property '{:.200}' not found", ot.idname, prop_id)); }
        }
        BlProperty::Other(type_name) => errors.push(format!(
            "{:.200}.bl_property should be a string, not {:.200}", ot.idname, type_name)),
    }
    errors
}

fn inherit_translation_context(ot: &mut OperatorType, ext_context: Option<&str>) {
    if ot.rna_ext_srna.is_some() {
        ot.translation_context = ext_context.map(str::to_owned);
    }
}

/// `BPY_RNA_operator_wrapper`: replace the operator type with the Python
/// supplied one, restoring the pre-created `srna`, then init properties.
pub fn rna_operator_wrapper(ot: &mut OperatorType, userdata: OperatorType,
                            bl_property: &BlProperty, ext_context: Option<&str>,
                            register: impl FnOnce(&str) -> i32) -> Vec<String> {
    let srna = ot.srna.clone();
    *ot = userdata;
    ot.srna = srna;
    inherit_translation_context(ot, ext_context);
    operator_properties_init(ot, bl_property, register)
}

/// `BPY_RNA_operator_macro_wrapper`: copy only name/idname/description,
/// OR the flags into registration's, plus poll/ui/rna_ext.
pub fn rna_operator_macro_wrapper(ot: &mut OperatorType, data: &OperatorType,
                                  bl_property: &BlProperty, ext_context: Option<&str>,
                                  register: impl FnOnce(&str) -> i32) -> Vec<String> {
    ot.name = data.name.clone();
    ot.idname = data.idname.clone();
    ot.description = data.description.clone();
    ot.flag |= data.flag;
    ot.pyop_poll = data.pyop_poll;
    ot.ui = data.ui;
    ot.rna_ext_srna = data.rna_ext_srna.clone();
    inherit_translation_context(ot, ext_context);
    operator_properties_init(ot, bl_property, register)
}

/// `WM_operator_bl_idname`: accept `foo.bar` and `FOO_OT_bar` spellings.
pub fn operator_bl_idname(idname_py: &str) -> String {
    match idname_py.split_once('.') {
        Some((m, f)) => format!("{}_OT_{}", m.to_ascii_uppercase(), f),
        None => idname_py.to_owned(),
    }
}
pub fn operator_bl_idname_is_valid(idname: &str) -> bool {
    match idname.split_once("_OT_") {
        Some((m, f)) => !m.is_empty() && !f.is_empty()
            && m.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            && f.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
        None => false,
    }
}

/// `PYOP_wrap_macro_define(macro, idname)`: validate the new id-name,
/// resolve the macro class to its operator type, define the macro.
pub fn wrap_macro_define(idname_py: &str, macro_srna: Option<&str>,
                         known_macros: &BTreeSet<String>) -> Result<String, String> {
    let idname = operator_bl_idname(idname_py);
    if !operator_bl_idname_is_valid(&idname) {
        return Err(format!("Macro Define: '{idname}' is not a valid operator id name"));
    }
    let macro_idname = macro_srna.ok_or("Macro Define: not an RNA struct")?;
    if !known_macros.contains(macro_idname) {
        return Err(format!("Macro Define: '{macro_idname}' is not a valid macro"));
    }
    Ok(idname) // identifier of the created OperatorMacro
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn bl_property_resolution() {
        let mut ot = OperatorType { idname: "OBJECT_OT_x".into(), ..Default::default() };
        ot.properties.insert("action".into());
        assert!(operator_properties_init(&mut ot, &BlProperty::Str("action".into()), |_| 0).is_empty());
        assert_eq!(ot.prop.as_deref(), Some("action"));
        assert_eq!(operator_properties_init(&mut ot, &BlProperty::Str("nope".into()), |_| 0).len(), 1);
        assert_eq!(operator_properties_init(&mut ot, &BlProperty::Other("int".into()), |_| 0).len(), 1);
    }
    #[test] fn wrapper_restores_srna_and_macro_ors_flags() {
        let mut ot = OperatorType { srna: "keep".into(), flag: 0b001, ..Default::default() };
        let data = OperatorType { srna: "drop".into(), flag: 0b110, idname: "M_OT_a".into(), ..Default::default() };
        rna_operator_wrapper(&mut ot, data.clone(), &BlProperty::Missing, None, |_| 0);
        assert_eq!(ot.srna, "keep");
        let mut ot2 = OperatorType { flag: 0b001, ..Default::default() };
        rna_operator_macro_wrapper(&mut ot2, &data, &BlProperty::Missing, None, |_| 0);
        assert_eq!(ot2.flag, 0b111);
    }
    #[test] fn macro_define_validation() {
        let known = BTreeSet::from(["OBJECT_OT_macro".to_string()]);
        assert_eq!(wrap_macro_define("object.my_macro", Some("OBJECT_OT_macro"), &known).unwrap(),
                   "OBJECT_OT_my_macro");
        assert!(wrap_macro_define("bad name!", Some("OBJECT_OT_macro"), &known).is_err());
        assert!(wrap_macro_define("object.x", Some("OBJECT_OT_other"), &known).is_err());
    }
}
