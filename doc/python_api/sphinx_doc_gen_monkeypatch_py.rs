//! Monkey-patch: give bpy.types.Operator a documented bl_property attribute.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/sphinx_doc_gen_monkeypatch.py";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written-partial: bpy.types.Operator class mutation (patch data/logic over a registry stand-in)";
pub const BL_PROPERTY_DOC: &str = "\nThe name of a property to use as this operators primary property.\nCurrently this is only used to select the default property when\nexpanding an operator into a menu.\n\n:type: str\n";
#[derive(Clone, Debug, PartialEq)] pub struct PropertyPatch { pub class_name: &'static str,
    pub attribute: &'static str, pub doc: &'static str,
    pub fget: &'static str, pub fset: &'static str, pub fdel: &'static str }
/// main(): Operator.bl_property = property(doc=..., fget=fset=fdel=dummy_func).
/// Registration normally handles this; the base class only checks for it.
pub fn patch() -> PropertyPatch { PropertyPatch { class_name: "bpy.types.Operator",
    attribute: "bl_property", doc: BL_PROPERTY_DOC,
    fget: "dummy_func", fset: "dummy_func", fdel: "dummy_func" } }
pub fn apply(registry: &mut std::collections::BTreeMap<String, PropertyPatch>) {
    let p = patch(); registry.insert(format!("{}.{}", p.class_name, p.attribute), p); }
#[cfg(test)] mod tests { use super::*;
    #[test] fn applies() { let mut registry = std::collections::BTreeMap::new(); apply(&mut registry);
        assert!(registry["bpy.types.Operator.bl_property"].doc.contains(":type: str")); } }
