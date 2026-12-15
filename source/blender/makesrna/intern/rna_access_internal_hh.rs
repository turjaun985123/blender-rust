//! Internal RNA access helper declarations, modelled over stand-in types.
//! Bodies live in rna_access.cc upstream; this header's contracts are:
//! definition-vs-data pointer checks, IDProperty lookup/touch, resolving a
//! property to either its RNA definition or a custom IDProperty, and finding
//! which property owns a nested struct.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_access_internal.hh";
pub const ORIGINAL_LINES: usize = 51;
pub const STATUS: &str = "written";

pub const STRUCT_RNA_DEFINITION: u32 = 1 << 0;
pub const PROP_INTERN_RNA_DEFINITION: u32 = 1 << 0;

#[derive(Clone, Debug, PartialEq)]
pub struct StructRna {
    pub identifier: String,
    pub flag: u32,
    /// (property identifier, nested struct identifier) pairs.
    pub nested: Vec<(String, String)>,
}
impl StructRna {
    pub fn is_definition(&self) -> bool { self.flag & STRUCT_RNA_DEFINITION != 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertyRna {
    pub identifier: String,
    pub flag_intern: u32,
}
impl PropertyRna {
    pub fn is_definition(&self) -> bool { self.flag_intern & PROP_INTERN_RNA_DEFINITION != 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PointerRna {
    pub type_id: String,
    pub type_flag: u32,
    pub has_data: bool,
}
impl PointerRna {
    pub fn is_definition(&self) -> bool { self.type_flag & STRUCT_RNA_DEFINITION != 0 }
}

/// Both sides must agree on being meta (definition) objects or real data.
pub fn rna_property_can_access_pointer_data(ptr: &PointerRna, prop: &PropertyRna) -> bool {
    ptr.is_definition() == prop.is_definition()
}

#[derive(Clone, Debug, PartialEq)]
pub enum IdPropertyValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Group(Vec<IdProperty>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct IdProperty {
    pub name: String,
    pub value: IdPropertyValue,
    pub touched: bool,
    pub system: bool,
}

pub fn rna_idproperty_touch(idprop: &mut IdProperty) { idprop.touched = true; }

pub fn rna_idproperty_find<'a>(group: &'a [IdProperty], name: &str) -> Option<&'a IdProperty> {
    group.iter().find(|p| p.name == name && !p.system)
}
pub fn rna_system_idproperty_find<'a>(group: &'a [IdProperty], name: &str) -> Option<&'a IdProperty> {
    group.iter().find(|p| p.name == name && p.system)
}

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyRnaOrId {
    Rna { identifier: String },
    Id { name: String },
    None,
}

pub fn rna_property_rna_or_id_get(
    prop: Option<&PropertyRna>,
    ptr: &PointerRna,
    id_group: Option<&[IdProperty]>,
    name: &str,
) -> PropertyRnaOrId {
    if let Some(p) = prop {
        if rna_property_can_access_pointer_data(ptr, p) {
            return PropertyRnaOrId::Rna { identifier: p.identifier.clone() };
        }
        return PropertyRnaOrId::None;
    }
    if let Some(group) = id_group {
        if rna_idproperty_find(group, name).is_some() {
            return PropertyRnaOrId::Id { name: name.to_string() };
        }
    }
    PropertyRnaOrId::None
}

pub fn rna_struct_find_nested<'a>(owner: &'a StructRna, nested_id: &str) -> Option<&'a str> {
    owner.nested.iter().find(|(_, n)| n == nested_id).map(|(p, _)| p.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ptr(def: bool) -> PointerRna {
        PointerRna { type_id: "Object".into(), type_flag: if def { STRUCT_RNA_DEFINITION } else { 0 }, has_data: !def }
    }
    fn prop(def: bool) -> PropertyRna {
        PropertyRna { identifier: "location".into(), flag_intern: if def { PROP_INTERN_RNA_DEFINITION } else { 0 } }
    }
    #[test]
    fn definition_mixing_rejected() {
        assert!(rna_property_can_access_pointer_data(&ptr(false), &prop(false)));
        assert!(rna_property_can_access_pointer_data(&ptr(true), &prop(true)));
        assert!(!rna_property_can_access_pointer_data(&ptr(true), &prop(false)));
        assert!(!rna_property_can_access_pointer_data(&ptr(false), &prop(true)));
    }
    #[test]
    fn id_lookup_touch_and_resolve() {
        let mut g = vec![
            IdProperty { name: "hp".into(), value: IdPropertyValue::Int(3), touched: false, system: false },
            IdProperty { name: "_sys".into(), value: IdPropertyValue::Bool(true), touched: false, system: true },
        ];
        assert!(rna_idproperty_find(&g, "hp").is_some());
        assert!(rna_idproperty_find(&g, "_sys").is_none());
        assert!(rna_system_idproperty_find(&g, "_sys").is_some());
        rna_idproperty_touch(&mut g[0]);
        assert!(g[0].touched);
        assert_eq!(rna_property_rna_or_id_get(None, &ptr(false), Some(&g), "hp"),
                   PropertyRnaOrId::Id { name: "hp".into() });
        assert_eq!(rna_property_rna_or_id_get(Some(&prop(false)), &ptr(false), Some(&g), "hp"),
                   PropertyRnaOrId::Rna { identifier: "location".into() });
        assert_eq!(rna_property_rna_or_id_get(Some(&prop(true)), &ptr(false), Some(&g), "hp"),
                   PropertyRnaOrId::None);
    }
    #[test]
    fn nested_owner() {
        let s = StructRna { identifier: "AnimData".into(), flag: 0,
            nested: vec![("nla_tracks".into(), "NlaTracks".into())] };
        assert_eq!(rna_struct_find_nested(&s, "NlaTracks"), Some("nla_tracks"));
        assert_eq!(rna_struct_find_nested(&s, "Nope"), None);
    }
}
