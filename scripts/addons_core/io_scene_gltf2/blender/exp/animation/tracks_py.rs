//! NLA track animation gathering and range preparation.
//!
//! Conversion of the upstream glTF exporter module. Blender (`bpy`)
//! objects are represented by plain data structs supplied by the caller;
//! where that boundary loses behaviour it is named in `STATUS`.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_gltf2/blender/exp/animation/tracks.py";
pub const ORIGINAL_LINES: u32 = 863;
pub const STATUS: &str = "written-partial: bpy NLA/action switching, depsgraph evaluation and hook calls omitted; track data model and range preparation implemented";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrackType { Object, ShapeKeys, Material, Light, Camera, NodeTree, Extras }
#[derive(Debug, Clone, PartialEq)]
pub struct NLATrack { pub idx:usize, pub frame_start:f64, pub frame_end:f64,
    pub default_solo:bool, pub default_muted:bool }
#[derive(Debug, Clone, PartialEq)]
pub struct TrackData { pub tracks:Vec<NLATrack>, pub track_name:String, pub on_type:TrackType }
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TracksData { pub items:Vec<TrackData> }
impl TracksData {
    pub fn add(&mut self, t:TrackData) { self.items.push(t); }
    pub fn extend(&mut self, other:TracksData) { self.items.extend(other.items); }
    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn loop_on_type(&self, t:TrackType) -> impl Iterator<Item=&TrackData> {
        self.items.iter().filter(move |i| i.on_type==t) }
    pub fn values(&self) -> &[TrackData] { &self.items }
}
pub const HOOKS: &[&str] = &["pre_gather_tracks_hook","gather_tracks_hook",
    "pre_animation_track_switch_hook","animation_track_switch_loop_hook",
    "post_animation_track_switch_hook"];
/// Solo/mute state to apply while gathering one track: solo the target,
/// mute the rest, then restore defaults afterwards.
pub fn track_switch_state(tracks:&[NLATrack], active:usize) -> Vec<(bool,bool)> {
    tracks.iter().enumerate().map(|(i,_)| (i==active, i!=active)).collect() }
pub fn restore_state(tracks:&[NLATrack]) -> Vec<(bool,bool)> {
    tracks.iter().map(|t| (t.default_solo,t.default_muted)).collect() }
/// Frame range for a track set: union of strip ranges, cropped to the
/// scene range / non-negative frames per settings, slid to zero when
/// requested. Returns (start,end,offset).
pub fn prepare_tracks_range(tracks:&[NLATrack], frame_range:Option<(f64,f64)>,
        negative_frames:&str, slide_to_zero:bool, with_driver:bool) -> Option<(f64,f64,f64)> {
    if tracks.is_empty() && !with_driver { return None; }
    let mut start=tracks.iter().map(|t| t.frame_start).fold(f64::INFINITY,f64::min);
    let mut end=tracks.iter().map(|t| t.frame_end).fold(f64::NEG_INFINITY,f64::max);
    if !start.is_finite() { start=0.0; end=0.0; }
    if let Some((s,e))=frame_range { start=start.max(s); end=end.min(e); }
    if negative_frames=="CROP" { start=start.max(0.0); }
    if end<start { return None; }
    let offset=if slide_to_zero { -start } else { 0.0 };
    Some((start,end,offset))
}
pub fn is_stash_track(name:&str) -> bool { name=="[Action Stash]" }
/// Names of animations produced from tracks, skipping stash tracks and
/// merging same-named tracks when merge-animation is on.
pub fn gather_track_names(data:&TracksData, merge:bool) -> Vec<String> {
    let mut names:Vec<String>=Vec::new();
    for item in &data.items {
        if is_stash_track(&item.track_name) { continue; }
        if merge && names.contains(&item.track_name) { continue; }
        names.push(item.track_name.clone());
    }
    names
}
pub fn gather_tracks_animations(data:&TracksData, merge:bool) -> Vec<String> {
    gather_track_names(data,merge) }
pub fn gather_data_track_animations(data:&TracksData, merge:bool) -> Vec<String> {
    gather_track_names(data,merge) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn range_crop_slide() {
        let t=vec![NLATrack{idx:0,frame_start:-10.0,frame_end:30.0,default_solo:false,default_muted:false}];
        assert_eq!(prepare_tracks_range(&t,None,"CROP",true,false),Some((0.0,30.0,0.0)));
        assert_eq!(prepare_tracks_range(&t,Some((5.0,20.0)),"KEEP",true,false),Some((5.0,20.0,-5.0)));
    } }

