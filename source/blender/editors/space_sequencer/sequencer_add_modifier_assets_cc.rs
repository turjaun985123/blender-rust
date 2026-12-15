//! Add strip modifier from a node-group asset.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_add_modifier_assets.cc";
pub const ORIGINAL_LINES: u32 = 355;
pub const STATUS: &str = "written-partial: asset catalog loading, node-group import and menu drawing omitted";

/// Operator property definition (stand-in for an RNA operator property).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef { pub identifier: &'static str, pub kind: &'static str, pub label: &'static str }
pub const fn prop(identifier: &'static str, kind: &'static str, label: &'static str) -> PropertyDef {
    PropertyDef { identifier, kind, label }
}
/// Operator type definition table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str, pub name: &'static str, pub description: &'static str,
    pub flags: &'static [&'static str], pub properties: &'static [PropertyDef],
}
pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    OPERATORS.iter().find(|op| op.idname == idname)
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef{idname:"SEQUENCER_OT_strip_modifier_add_node_group",name:"Add Strip Modifier",
        description:"Add a modifier to the strip",flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],
        properties:&[prop("asset_library_type","enum","Asset Library"),prop("asset_library_identifier","string","Asset Library Identifier")]},
];
/// Strip modifier stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripModifier { pub name: String, pub node_group_name: String, pub persistent_uid: u64 }
/// Unique modifier name within a strip: base, base.001, base.002, ...
pub fn modifier_unique_name(existing: &[String], base: &str) -> String {
    if !existing.iter().any(|n| n == base) { return base.to_string(); }
    for i in 1.. { let cand = format!("{base}.{i:03}");
        if !existing.iter().any(|n| *n == cand) { return cand; } }
    unreachable!()
}
/// Add a node-group modifier to the active strip. Fails without an active strip.
pub fn add_modifier(modifiers: &mut Vec<StripModifier>, has_active_strip: bool,
    node_group_name: &str, next_uid: u64) -> Option<String> {
    if !has_active_strip || node_group_name.is_empty() { return None; }
    let existing: Vec<String> = modifiers.iter().map(|m| m.name.clone()).collect();
    let name = modifier_unique_name(&existing, node_group_name);
    modifiers.push(StripModifier{name:name.clone(), node_group_name:node_group_name.to_string(),
        persistent_uid:next_uid});
    Some(name)
}
/// Registration entry point name for the asset-add operator + menu.
pub const REGISTER_FUNCTION: &str = "sequencer_strip_modifier_add_asset_register";
pub fn all_loading_finished(pending_libraries: usize) -> bool { pending_libraries == 0 }
/// Unassigned local node groups are offered when any exist.
pub fn unassigned_local_poll(local_node_groups: usize) -> bool { local_node_groups > 0 }
#[cfg(test)] mod tests { use super::*;
 #[test] fn add_and_unique_names(){
   let mut mods = Vec::new();
   assert_eq!(add_modifier(&mut mods,true,"Blur",1).as_deref(),Some("Blur"));
   assert_eq!(add_modifier(&mut mods,true,"Blur",2).as_deref(),Some("Blur.001"));
   assert!(add_modifier(&mut mods,false,"Blur",3).is_none());
 }
}
