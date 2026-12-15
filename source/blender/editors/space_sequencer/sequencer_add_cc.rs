//! Sequencer add-strip operators and shared placement/overlap logic.
//! Self-contained Rust equivalent over local stand-in types; no upstream code copied.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_add.cc";
pub const ORIGINAL_LINES: u32 = 2421;
pub const STATUS: &str = "written-partial: file loading/decoding, proxy job, scene duplication, multiview and transform-after-add omitted";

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
    OperatorDef{idname:"SEQUENCER_OT_scene_strip_add",name:"Add Scene Strip",description:"Add a strip re-using this scene as the source",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("scene","enum","Scene"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("replace_sel","boolean","Replace Selection"),prop("overlap","boolean","Overlap")]},
    OperatorDef{idname:"SEQUENCER_OT_scene_strip_add_new",name:"Add Strip with a new Scene",description:"Add a strip using a new scene as the source",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("type","enum","Type"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start")]},
    OperatorDef{idname:"SEQUENCER_OT_add_scene_strip_from_scene_asset",name:"Add Scene Asset",description:"Add a strip using a duplicate of this scene asset as the source",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO","OPTYPE_INTERNAL"],properties:&[prop("channel","int","Channel"),prop("frame_start","int","Frame Start")]},
    OperatorDef{idname:"SEQUENCER_OT_movieclip_strip_add",name:"Add MovieClip Strip",description:"Add a movieclip strip to the sequencer",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("clip","enum","Clip"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("replace_sel","boolean","Replace Selection"),prop("overlap","boolean","Overlap")]},
    OperatorDef{idname:"SEQUENCER_OT_mask_strip_add",name:"Add Mask Strip",description:"Add a mask strip to the sequencer",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("mask","enum","Mask"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start")]},
    OperatorDef{idname:"SEQUENCER_OT_movie_strip_add",name:"Add Movie Strip",description:"Add a movie strip to the sequencer",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("filepath","filepath","File Path"),prop("directory","dirpath","Directory"),prop("files","collection","Files"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("relative_path","boolean","Relative Path"),prop("sound","boolean","Sound"),prop("audio_tracks","enum","Audio Tracks"),prop("audio_track_index","int","Audio Track"),prop("use_framerate","boolean","Use Framerate"),prop("set_view_transform","boolean","Set View Transform"),prop("fit_method","enum","Fit Method"),prop("adjust_playback_rate","boolean","Adjust Playback Rate")]},
    OperatorDef{idname:"SEQUENCER_OT_sound_strip_add",name:"Add Sound Strip",description:"Add a sound strip to the sequencer",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("filepath","filepath","File Path"),prop("directory","dirpath","Directory"),prop("files","collection","Files"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("relative_path","boolean","Relative Path"),prop("cache","boolean","Cache"),prop("mono","boolean","Mono")]},
    OperatorDef{idname:"SEQUENCER_OT_image_strip_add",name:"Add Image Strip",description:"Add an image or image sequence to the sequencer",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("directory","dirpath","Directory"),prop("files","collection","Files"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("length","int","Length"),prop("relative_path","boolean","Relative Path"),prop("image_import_type","enum","Image Import"),prop("use_placeholders","boolean","Use Placeholders"),prop("use_sequence_detection","boolean","Detect Sequences"),prop("fit_method","enum","Fit Method"),prop("set_view_transform","boolean","Set View Transform")]},
    OperatorDef{idname:"SEQUENCER_OT_text_strip_add",name:"Add Text Strip",description:"Add a text strip to the sequencer",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("text","string","Text"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("length","int","Length")]},
    OperatorDef{idname:"SEQUENCER_OT_effect_strip_add",name:"Add Effect Strip",description:"Add an effect to the sequencer, most are applied on top of existing strips",
        flags:&["OPTYPE_REGISTER","OPTYPE_UNDO"],properties:&[prop("type","enum","Type"),prop("channel","int","Channel"),prop("frame_start","int","Frame Start"),prop("length","int","Length"),prop("color","float_array","Color"),prop("width","int","Width"),prop("height","int","Height")]},
];
/// How a new scene strip copies its source scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneCopyType { New, Empty, LinkCopy, FullCopy }
pub const SCENE_COPY_ITEMS: &[(&str, &str)] = &[
    ("NEW","New"),("EMPTY","Copy Settings"),("LINK_COPY","Linked Copy"),("FULL_COPY","Full Copy")];
/// Image import detection mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageImport { Detect, Single, Sequence }
/// Movie audio track selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioTracks { Single, All }
/// Strip stand-in for placement logic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripInfo { pub name: String, pub channel: i32, pub start: i32, pub end: i32,
    pub selected: bool, pub locked_channel: bool, pub muted_channel: bool }
impl StripInfo { pub fn overlaps(&self, channel: i32, start: i32, end: i32) -> bool {
    self.channel == channel && start < self.end && self.start < end } }
/// Default strip length: one second at the scene frame rate.
pub fn default_strip_length(frames_per_second: i32) -> i32 { frames_per_second.max(1) }
/// First channel at/above `start_channel` with no overlap in [start,end),
/// optionally skipping locked or muted channels. `None` when none free.
pub fn find_unlocked_unmuted_channel(strips: &[StripInfo], start_channel: i32, start: i32, end: i32,
    skip_locked_or_muted: bool, max_channel: i32) -> Option<i32> {
    (start_channel..=max_channel).find(|&channel| {
        !strips.iter().any(|s| s.overlaps(channel, start, end)
            || (skip_locked_or_muted && s.channel == channel && (s.locked_channel || s.muted_channel)))
    })
}
pub fn have_free_channels(strips: &[StripInfo], start: i32, end: i32, max_channel: i32) -> bool {
    find_unlocked_unmuted_channel(strips, 1, start, end, false, max_channel).is_some()
}
/// Overlap test for a candidate placement (overlap mode off).
pub fn placement_overlaps(strips: &[StripInfo], channel: i32, start: i32, end: i32) -> bool {
    strips.iter().any(|s| s.overlaps(channel, start, end))
}
/// Generic add request resolved from operator properties.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddRequest { pub channel: Option<i32>, pub frame_start: Option<i32>, pub length: Option<i32>,
    pub replace_sel: bool, pub overlap: bool, pub move_strips_after_add: bool }
/// Resolve channel/frame/length defaults: current frame, guessed channel,
/// default length. Explicit properties always win.
pub fn resolve_placement(req: &AddRequest, current_frame: i32, guessed_channel: i32, fps: i32)
    -> (i32, i32, i32) {
    (req.channel.unwrap_or(guessed_channel), req.frame_start.unwrap_or(current_frame),
     req.length.unwrap_or_else(|| default_strip_length(fps)))
}
/// Minimum input strips an effect type needs (0 = standalone, e.g. color/text).
pub fn effect_min_inputs(effect: &str) -> i32 {
    match effect { "COLOR" | "TEXT" | "ADJUSTMENT" => 0,
        "CROSS" | "GAMMA_CROSS" | "WIPE" | "ADD" | "SUBTRACT" | "MULTIPLY" |
        "ALPHA_OVER" | "ALPHA_UNDER" | "COLOR_MIX" => 2, _ => 1 }
}
/// Frame-numbered filename for an image sequence entry.
pub fn frame_filename(directory: &str, base: &str, frame: i32, extension: &str) -> String {
    format!("{}/{base}{frame:04}.{extension}", directory.trim_end_matches('/'))
}
/// Whether the operator was invoked from drag-and-drop (files/filepath set).
pub fn is_drag_and_drop(files_set: bool, filepath_set: bool) -> bool { files_set || filepath_set }
#[cfg(test)] mod tests { use super::*;
 fn strip(channel: i32, start: i32, end: i32) -> StripInfo { StripInfo{name:"S".into(),channel,start,end,
   selected:false,locked_channel:false,muted_channel:false} }
 #[test] fn placement_logic(){
   let strips = vec![strip(1,0,100), strip(2,0,100)];
   assert_eq!(find_unlocked_unmuted_channel(&strips,1,10,50,false,8), Some(3));
   assert!(placement_overlaps(&strips,1,50,60)); assert!(!placement_overlaps(&strips,1,100,120));
   let req = AddRequest{channel:None,frame_start:None,length:None,replace_sel:false,overlap:false,move_strips_after_add:false};
   assert_eq!(resolve_placement(&req, 42, 3, 24), (3,42,24));
   assert_eq!(effect_min_inputs("CROSS"),2); assert_eq!(effect_min_inputs("COLOR"),0);
   assert_eq!(OPERATORS.len(),10);
 }
}
