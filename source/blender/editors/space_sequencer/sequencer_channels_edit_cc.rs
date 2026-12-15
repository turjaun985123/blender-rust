//! Rename sequencer channel operator (invoke side).
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_channels_edit.cc";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";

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
    OperatorDef{idname:"SEQUENCER_OT_rename_channel",name:"Rename Channel",description:"Rename channel",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO","OPTYPE_INTERNAL"],properties:&[]},
];
/// Channel stand-in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeqChannel { pub index: i32, pub name: String }
/// Channel index from a region Y coordinate, given the view transform:
/// view Y is divided by channel height; channels are 1-based.
pub fn channel_from_view_y(view_y: f32, channel_height: f32) -> Option<i32> {
    if channel_height <= 0.0 || view_y < 0.0 { return None; }
    Some((view_y / channel_height).floor() as i32 + 1)
}
/// Invoke: start renaming the channel under the cursor. Returns its index.
pub fn rename_channel_invoke(channels: &[SeqChannel], view_y: f32, channel_height: f32) -> Option<i32> {
    let index = channel_from_view_y(view_y, channel_height)?;
    channels.iter().any(|c| c.index == index).then_some(index)
}
/// Apply a new name; empty names fall back to the default label handling
/// (stored as empty, displayed as "Channel N" elsewhere).
pub fn rename_channel(channels: &mut [SeqChannel], index: i32, new_name: &str) -> bool {
    match channels.iter_mut().find(|c| c.index == index) {
        Some(c) => { c.name = new_name.trim().to_string(); true } None => false }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn rename_flow(){
   let mut channels = vec![SeqChannel{index:1,name:String::new()},SeqChannel{index:2,name:String::new()}];
   assert_eq!(rename_channel_invoke(&channels, 25.0, 20.0), Some(2));
   assert!(rename_channel(&mut channels, 2, " Audio "));
   assert_eq!(channels[1].name, "Audio");
   assert_eq!(channel_from_view_y(-1.0, 20.0), None);
 }
}
