//! RNA outliner elements: struct, property and array-element expansion.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_outliner/tree/tree_element_rna.cc";
pub const ORIGINAL_LINES: u32 = 278;
pub const STATUS: &str = "written-partial: live RNA struct/property iteration and name/icon lookup omitted";

pub type IconId = &'static str;
pub const MAX_INDEX: i32 = i16::MAX as i32;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RnaPropertyType { Boolean, Int, Float, String, Enum, Pointer, Collection, Other }
/// RNA pointer stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaPointer { pub owner_id_name: Option<String>, pub struct_name: String, pub ui_name: String,
    pub ui_icon: Option<IconId>, pub is_id: bool, pub is_linked: bool, pub has_data: bool }
impl RnaPointer {
    pub fn is_valid(&self) -> bool { self.has_data }
    /// Struct label: instance name when available, else the UI name.
    pub fn struct_label(&self, instance_name: Option<&str>) -> String {
        instance_name.map(|s| s.to_string()).unwrap_or_else(|| self.ui_name.clone())
    }
    /// ID structs show a package icon when linked, else their UI icon.
    pub fn struct_icon(&self) -> Option<IconId> {
        if self.is_id && self.is_linked { Some("ICON_PACKAGE") } else { self.ui_icon }
    }
}
/// One RNA property of a struct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaProperty { pub identifier: String, pub ui_name: String, pub prop_type: RnaPropertyType,
    pub hidden: bool, pub array_length: i32, pub collection_length: i32 }
/// Child produced by expansion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RnaChild { pub kind: &'static str, pub name: String, pub index: i32 }
/// Expansion is suppressed while searching the outliner.
pub fn expand_poll(is_searching: bool, pointer_valid: bool) -> bool { !is_searching && pointer_valid }
/// Struct expansion: non-hidden properties, capped at the storable index range.
/// When the parent property is not a pointer, collection items are not recursed
/// into here (handled by the property element instead).
pub fn expand_struct(properties: &[RnaProperty]) -> Vec<RnaChild> {
    properties.iter().enumerate()
        .filter(|(i, p)| !p.hidden && (*i as i32) <= MAX_INDEX)
        .map(|(i, p)| RnaChild{kind:"TreeElementRNAProperty", name:p.ui_name.clone(), index:i as i32})
        .collect()
}
/// Property expansion by type: pointer -> struct child, collection -> item
/// structs, numeric/bool array -> one array element per item, else nothing.
pub fn expand_property(property: &RnaProperty, pointer_has_data: bool) -> Vec<RnaChild> {
    match property.prop_type {
        RnaPropertyType::Pointer if pointer_has_data =>
            vec![RnaChild{kind:"TreeElementRNAStruct", name:property.ui_name.clone(), index:0}],
        RnaPropertyType::Collection =>
            (0..property.collection_length.min(MAX_INDEX + 1)).map(|i|
                RnaChild{kind:"TreeElementRNAStruct", name:format!("{}[{}]", property.identifier, i), index:i}).collect(),
        RnaPropertyType::Boolean | RnaPropertyType::Int | RnaPropertyType::Float if property.array_length > 1 =>
            (0..property.array_length).map(|i|
                RnaChild{kind:"TreeElementRNAArrayElement", name:array_item_label(property, i), index:i}).collect(),
        _ => Vec::new(),
    }
}
/// Array item label uses the axis character for vector-like properties.
pub fn array_item_label(property: &RnaProperty, index: i32) -> String {
    let axis = match index { 0 => 'X', 1 => 'Y', 2 => 'Z', 3 => 'W', _ => ' ' };
    if axis == ' ' { format!("{}[{}]", property.ui_name, index) }
    else { format!("{} {}", property.ui_name, axis) }
}
#[cfg(test)] mod tests { use super::*;
 fn prop(t: RnaPropertyType) -> RnaProperty { RnaProperty{identifier:"location".into(),ui_name:"Location".into(),
   prop_type:t,hidden:false,array_length:3,collection_length:2} }
 #[test] fn expansion_by_type(){
   assert_eq!(expand_property(&prop(RnaPropertyType::Float),false).len(),3);
   assert_eq!(expand_property(&prop(RnaPropertyType::Float),false)[1].name,"Location Y");
   assert_eq!(expand_property(&prop(RnaPropertyType::Collection),false).len(),2);
   assert!(expand_property(&prop(RnaPropertyType::String),false).is_empty());
   assert!(!expand_poll(true,true));
   let mut hidden=prop(RnaPropertyType::Int); hidden.hidden=true;
   assert!(expand_struct(&[hidden]).is_empty());
 }
}
