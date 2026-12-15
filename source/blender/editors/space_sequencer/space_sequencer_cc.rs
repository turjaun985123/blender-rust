//! Sequencer space type: creation, regions, listeners, gizmos, clamping.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/space_sequencer.cc";
pub const ORIGINAL_LINES: u32 = 1406;
pub const STATUS: &str = "written-partial: area/region/gizmo registration, preview drawing, IME and message-bus subscription recorded as data/commands; space state and view clamping implemented";
pub const SPACE_SEQ: i32 = 8;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum RegionType { Window, Preview, Ui, Tools, Channels, ToolHeader, Header, Footer, Scrubbing, Hud }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Alignment { Top, Bottom, Left, Right, None }
#[derive(Debug, Clone, PartialEq)]
pub struct Region { pub region_type: RegionType, pub alignment: Alignment, pub hidden: bool, pub hidden_by_user: bool, pub pref_size_x: f32, pub pref_size_y: f32 }
impl Region { fn new(t:RegionType,a:Alignment)->Self{Self{region_type:t,alignment:a,hidden:false,hidden_by_user:false,pref_size_x:0.0,pref_size_y:0.0}} }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SeqView { Sequence, Preview, SequencerPreview }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SeqDrawImg { ImBuf, Waveform, Scope }
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceSeq { pub spacetype: i32, pub regions: Vec<Region>, pub view: SeqView, pub mainb: SeqDrawImg,
    pub flag: i32, pub draw_flag: i32, pub gizmo_flag: i32, pub overlay_frame_type: i32, pub render_size: i32,
    pub preview_overlay_flag: i32, pub timeline_overlay_flag: i32, pub cache_overlay_flag: i32,
    pub scopes_tagged_refresh: bool, pub has_annotations: bool, pub xof: f32, pub yof: f32, pub zoom: f32 }
pub const SEQ_USE_ALPHA:i32=1<<0; pub const SEQ_SHOW_MARKERS:i32=1<<1; pub const SEQ_ZOOM_TO_FIT:i32=1<<2; pub const SEQ_SHOW_OVERLAY:i32=1<<3;
pub fn sequencer_create(header_bottom: bool) -> SpaceSeq {
    let header_align = if header_bottom { Alignment::Bottom } else { Alignment::Top };
    let footer_align = if header_bottom { Alignment::Top } else { Alignment::Bottom };
    let mut regions = vec![
        Region::new(RegionType::Header, header_align),
        Region::new(RegionType::ToolHeader, header_align),
        Region::new(RegionType::Footer, footer_align),
        Region::new(RegionType::Ui, Alignment::Right),
        Region::new(RegionType::Tools, Alignment::Left),
        Region::new(RegionType::Channels, Alignment::Left),
        Region::new(RegionType::Window, Alignment::None),
        Region::new(RegionType::Preview, Alignment::None),
        Region::new(RegionType::Scrubbing, Alignment::Bottom),
    ];
    regions[2].hidden = true; regions[2].hidden_by_user = true; regions[3].hidden = true;
    SpaceSeq { spacetype: SPACE_SEQ, regions, view: SeqView::Sequence, mainb: SeqDrawImg::ImBuf,
        flag: SEQ_USE_ALPHA|SEQ_SHOW_MARKERS|SEQ_ZOOM_TO_FIT|SEQ_SHOW_OVERLAY, draw_flag: 1, gizmo_flag: 0,
        overlay_frame_type: 0, render_size: 0, preview_overlay_flag: 0, timeline_overlay_flag: 0,
        cache_overlay_flag: 0, scopes_tagged_refresh: false, has_annotations: false, xof: 0.0, yof: 0.0, zoom: 1.0 }
}
pub fn sequencer_free(space: SpaceSeq) { drop(space); }
pub fn sequencer_duplicate(space: &SpaceSeq) -> SpaceSeq { space.clone() }
pub fn sequencer_deactivate(space: &mut SpaceSeq) { space.scopes_tagged_refresh = false; }
pub fn sequencer_scopes_tag_refresh(space: &mut SpaceSeq) { space.scopes_tagged_refresh = true; }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Notifier { SceneSequencer, SceneFrame, SpaceChanged, Annotations, Other }
pub fn sequencer_listener(space: &mut SpaceSeq, note: Notifier) -> bool {
    match note { Notifier::SceneSequencer|Notifier::SceneFrame => { sequencer_scopes_tag_refresh(space); true }
        Notifier::SpaceChanged|Notifier::Annotations => true, Notifier::Other => false }
}
pub fn sequencer_refresh(space: &mut SpaceSeq, scene_has_editing: bool) -> bool {
    if !scene_has_editing && space.view == SeqView::Preview { space.view = SeqView::Sequence; return true; } false
}
pub fn sequencer_context(space: &SpaceSeq, member: &str) -> Option<String> {
    match member { "space_data" => Some("SpaceSeq".into()), "sequencer_strips" => Some("strips".into()),
        "active_strip" => Some("active".into()), _ => { let _ = space; None } }
}
#[derive(Debug, Clone, PartialEq)]
pub struct GizmoGroupDef { pub idname: &'static str, pub name: &'static str, pub poll: &'static str }
pub const GIZMO_GROUPS: &[GizmoGroupDef] = &[
    GizmoGroupDef{idname:"SEQUENCER_GGT_navigate",name:"Navigate",poll:"sequencer_main_region_poll"},
    GizmoGroupDef{idname:"SEQUENCER_GGT_gizmo2d",name:"Gizmo 2D",poll:"sequencer_preview_region_poll"},
    GizmoGroupDef{idname:"SEQUENCER_GGT_gizmo2d_translate",name:"Translate",poll:"sequencer_preview_region_poll"},
    GizmoGroupDef{idname:"SEQUENCER_GGT_gizmo2d_resize",name:"Resize",poll:"sequencer_preview_region_poll"},
    GizmoGroupDef{idname:"SEQUENCER_GGT_gizmo2d_rotate",name:"Rotate",poll:"sequencer_preview_region_poll"},
    GizmoGroupDef{idname:"SEQUENCER_GGT_blade",name:"Blade",poll:"blade_paint_cursor_poll"},
];
pub fn sequencer_gizmos() -> &'static [GizmoGroupDef] { GIZMO_GROUPS }
#[derive(Debug, Clone, PartialEq)]
pub struct RegionTypeDef { pub region_type: RegionType, pub poll: &'static str, pub draw: &'static str, pub keymap_flags: &'static [&'static str] }
pub const REGION_TYPES: &[RegionTypeDef] = &[
    RegionTypeDef{region_type:RegionType::Window,poll:"sequencer_main_region_poll",draw:"sequencer_main_region_draw",keymap_flags:&["TOOL","GIZMO","VIEW2D","FRAMES"]},
    RegionTypeDef{region_type:RegionType::Preview,poll:"sequencer_preview_region_poll",draw:"sequencer_preview_region_draw",keymap_flags:&["TOOL","GIZMO","GPENCIL"]},
    RegionTypeDef{region_type:RegionType::Ui,poll:"",draw:"sequencer_buttons_region_draw",keymap_flags:&["UI","FRAMES"]},
    RegionTypeDef{region_type:RegionType::Tools,poll:"",draw:"sequencer_tools_region_draw",keymap_flags:&["UI","FRAMES"]},
    RegionTypeDef{region_type:RegionType::Channels,poll:"sequencer_channel_region_poll",draw:"sequencer_channel_region_draw",keymap_flags:&["UI"]},
    RegionTypeDef{region_type:RegionType::ToolHeader,poll:"",draw:"sequencer_header_region_draw",keymap_flags:&["UI","VIEW2D","FRAMES","HEADER"]},
    RegionTypeDef{region_type:RegionType::Header,poll:"",draw:"sequencer_header_region_draw",keymap_flags:&["UI","VIEW2D","FRAMES","HEADER"]},
    RegionTypeDef{region_type:RegionType::Footer,poll:"sequencer_footer_region_poll",draw:"sequencer_header_region_draw",keymap_flags:&["UI","VIEW2D","FOOTER","FRAMES"]},
    RegionTypeDef{region_type:RegionType::Scrubbing,poll:"sequencer_scrubbing_region_poll",draw:"sequencer_scrubbing_region_draw",keymap_flags:&["UI","VIEW2D","FOOTER","FRAMES"]},
    RegionTypeDef{region_type:RegionType::Hud,poll:"",draw:"hud",keymap_flags:&[]},
];
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceTypeDef { pub spaceid: i32, pub name: &'static str, pub create: &'static str, pub free: &'static str, pub duplicate: &'static str, pub operatortypes: &'static str, pub keymap: &'static str, pub regions: &'static [RegionTypeDef] }
pub fn ed_spacetype_sequencer() -> SpaceTypeDef {
    SpaceTypeDef{spaceid:SPACE_SEQ,name:"Sequencer",create:"sequencer_create",free:"sequencer_free",duplicate:"sequencer_duplicate",operatortypes:"sequencer_operatortypes",keymap:"sequencer_keymap",regions:REGION_TYPES}
}
pub fn sequencer_main_region_poll(space: &SpaceSeq) -> bool { space.view != SeqView::Preview }
pub fn sequencer_preview_region_poll(space: &SpaceSeq) -> bool { space.view != SeqView::Sequence }
pub fn sequencer_footer_region_poll(space: &SpaceSeq) -> bool { space.view == SeqView::SequencerPreview }
pub fn sequencer_channel_region_poll(space: &SpaceSeq) -> bool { sequencer_main_region_poll(space) }
pub fn sequencer_scrubbing_region_poll(space: &SpaceSeq) -> bool { space.view != SeqView::Preview }
#[derive(Debug, Clone, Copy, Default, PartialEq)] pub struct RectF{pub xmin:f32,pub xmax:f32,pub ymin:f32,pub ymax:f32}
pub fn sequencer_clamped_view_bounds_get(scene_start: f32, scene_end: f32, max_channel: f32) -> RectF {
    RectF{xmin:scene_start.min(0.0)-100.0,xmax:scene_end.max(250.0)+100.0,ymin:-1.0,ymax:max_channel.max(8.0)+1.0}
}
pub fn sequencer_main_clamp_view(cur: &mut RectF, bounds: RectF) {
    let w=cur.xmax-cur.xmin; let h=cur.ymax-cur.ymin;
    if cur.xmin<bounds.xmin{cur.xmin=bounds.xmin;cur.xmax=cur.xmin+w;}
    if cur.xmax>bounds.xmax{cur.xmax=bounds.xmax;cur.xmin=cur.xmax-w;}
    if cur.ymin<bounds.ymin{cur.ymin=bounds.ymin;cur.ymax=cur.ymin+h;}
    if cur.ymax>bounds.ymax{cur.ymax=bounds.ymax;cur.ymin=cur.ymax-h;}
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Cursor { Default, Hand, Crosshair, Text, Move }
pub fn sequencer_main_cursor(over_handle: bool, over_strip: bool, blade_tool: bool) -> Cursor {
    if blade_tool { Cursor::Crosshair } else if over_handle { Cursor::Move } else if over_strip { Cursor::Hand } else { Cursor::Default }
}
pub fn sequencer_id_remap(ids: &mut Vec<String>, old: &str, new: &str) { for id in ids.iter_mut() { if id==old { *id=new.to_owned(); } } }
pub fn sequencer_foreach_id(space: &SpaceSeq) -> Vec<String> { let _=space; Vec::new() }
#[derive(Debug, Clone, PartialEq)] pub struct BlendRecord{pub fields:Vec<(String,String)>}
pub fn sequencer_space_blend_write(space:&SpaceSeq)->BlendRecord{
    BlendRecord{fields:vec![("view".into(),format!("{:?}",space.view)),("flag".into(),space.flag.to_string())]}}
pub fn sequencer_space_blend_read_data(rec:&BlendRecord,space:&mut SpaceSeq){
    for (k,v) in &rec.fields{ if k=="flag"{space.flag=v.parse().unwrap_or(space.flag);} } }
#[cfg(test)]
mod tests{use super::*;#[test]fn space(){
    let mut s=sequencer_create(false);assert_eq!(s.regions.len(),9);assert!(sequencer_main_region_poll(&s));
    let dup=sequencer_duplicate(&s);assert_eq!(dup.spacetype,SPACE_SEQ);
    let mut cur=RectF{xmin:-500.0,xmax:-400.0,ymin:-5.0,ymax:0.0};
    sequencer_main_clamp_view(&mut cur,sequencer_clamped_view_bounds_get(1.0,250.0,8.0));
    assert_eq!(cur.xmin,-99.0);assert_eq!(ed_spacetype_sequencer().regions.len(),10);
    sequencer_listener(&mut s,Notifier::SceneFrame);assert!(s.scopes_tagged_refresh);
}}
