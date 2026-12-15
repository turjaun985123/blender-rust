//! Sequencer strip copy/paste: selection capture and paste placement.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_clipboard.cc";
pub const ORIGINAL_LINES: u32 = 571;
pub const STATUS: &str = "written-partial: blend-file copy buffer IO, animation (fcurve/driver) remapping omitted";

/// Strip stand-in for clipboard operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardStrip { pub name: String, pub channel: i32, pub start: i32, pub end: i32,
    pub selected: bool, pub is_meta_child: bool }
impl ClipboardStrip { pub fn length(&self) -> i32 { self.end - self.start } }
/// Copy buffer: strips plus the frame/channel they were copied relative to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CopyBuffer { pub strips: Vec<ClipboardStrip>, pub base_frame: i32, pub base_channel: i32 }
/// Copy selected strips (meta children ride along with their parent selection
/// in the full implementation; here selection is taken as given).
pub fn clipboard_copy(strips: &[ClipboardStrip], current_frame: i32) -> CopyBuffer {
    let selected: Vec<ClipboardStrip> = strips.iter().filter(|s| s.selected).cloned().collect();
    let base_channel = selected.iter().map(|s| s.channel).min().unwrap_or(1);
    CopyBuffer{strips:selected, base_frame:current_frame, base_channel}
}
/// Paste at the current frame on/above the active channel, preserving relative
/// offsets. Names are made unique against existing strips.
pub fn clipboard_paste(buffer: &CopyBuffer, existing: &[ClipboardStrip],
    paste_frame: i32, paste_channel: i32) -> Vec<ClipboardStrip> {
    let frame_offset = paste_frame - buffer.base_frame;
    let channel_offset = paste_channel - buffer.base_channel;
    let mut taken: Vec<String> = existing.iter().map(|s| s.name.clone()).collect();
    buffer.strips.iter().map(|s| {
        let name = unique_name(&taken, &s.name);
        taken.push(name.clone());
        ClipboardStrip{name, channel:(s.channel + channel_offset).max(1),
            start:s.start + frame_offset, end:s.end + frame_offset,
            selected:true, is_meta_child:s.is_meta_child}
    }).collect()
}
/// Unique strip name: base, base.001, ...
pub fn unique_name(existing: &[String], base: &str) -> String {
    if !existing.iter().any(|n| n == base) { return base.to_string(); }
    for i in 1.. { let cand = format!("{base}.{i:03}");
        if !existing.iter().any(|n| *n == cand) { return cand; } }
    unreachable!()
}
/// Whether pasted strips would overlap existing ones (paste then shuffles
/// vertically / offsets according to the overlap mode in the full code).
pub fn paste_overlaps(pasted: &[ClipboardStrip], existing: &[ClipboardStrip]) -> bool {
    pasted.iter().any(|p| existing.iter().any(|e|
        e.channel == p.channel && p.start < e.end && e.start < p.end))
}
/// Copy-buffer file name used for cross-instance paste.
pub fn copybuffer_filename() -> &'static str { "copybuffer_sequencer.blend" }
/// Animation data is copied only for strips that have keyframes or drivers.
pub fn should_copy_animation(has_keyframes: bool, has_drivers: bool) -> bool {
    has_keyframes || has_drivers
}
#[cfg(test)] mod tests { use super::*;
 fn s(name:&str,ch:i32,start:i32,end:i32,sel:bool)->ClipboardStrip{
   ClipboardStrip{name:name.into(),channel:ch,start,end,selected:sel,is_meta_child:false} }
 #[test] fn copy_paste_offsets_and_names(){
   let strips = vec![s("A",1,0,50,true), s("B",2,10,60,true), s("C",1,0,10,false)];
   let buffer = clipboard_copy(&strips, 0);
   assert_eq!(buffer.strips.len(),2);
   let pasted = clipboard_paste(&buffer, &strips, 100, 3);
   assert_eq!(pasted[0].start,100); assert_eq!(pasted[0].channel,3);
   assert_eq!(pasted[1].channel,4); assert_eq!(pasted[0].name,"A.001");
   assert!(!paste_overlaps(&pasted,&strips));
 }
}
