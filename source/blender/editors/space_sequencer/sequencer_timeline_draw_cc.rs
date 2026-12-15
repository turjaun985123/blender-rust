//! Sequencer timeline drawing: strip layout decisions, overlays, cache,
//! grid/markers and the blade (split) gizmo, as recorded draw commands.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_timeline_draw.cc";
pub const ORIGINAL_LINES: u32 = 2511;
pub const STATUS: &str = "written-partial: GPU/text/icon/waveform-job rendering recorded as draw commands; layout, visibility, text and blade-split logic implemented over stand-ins";
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum StripType { Image=0, Meta=1, Scene=2, Movie=3, Sound=4, SoundHd=5, MovieClip=6, Mask=7, Cross=8, Add=9, Sub=10, AlphaOver=11, AlphaUnder=12, GammaCross=13, Mul=14, Compositor=16, Wipe=25, Glow=26, TransformLegacy=27, Color=28, Speed=29, Multicam=30, Adjustment=31, GaussianBlur=40, Text=41, ColorMix=42 }
impl StripType {
    pub fn is_effect(self) -> bool { !matches!(self, StripType::Image|StripType::Meta|StripType::Scene|StripType::Movie|StripType::Sound|StripType::SoundHd|StripType::MovieClip|StripType::Mask) }
    pub fn icon_id(self) -> &'static str { match self {
        StripType::Scene=>"ICON_SCENE_DATA", StripType::MovieClip=>"ICON_TRACKER", StripType::Mask=>"ICON_MOD_MASK",
        StripType::Movie=>"ICON_FILE_MOVIE", StripType::Sound|StripType::SoundHd=>"ICON_FILE_SOUND",
        StripType::Image=>"ICON_FILE_IMAGE", StripType::Color|StripType::Adjustment=>"ICON_COLOR",
        StripType::Text=>"ICON_FONT_DATA", StripType::Compositor=>"ICON_NODE_COMPOSITING",
        StripType::Meta=>"ICON_SEQ_SEQUENCER", _=>"ICON_SHADERFX" } }
}
pub const SEQ_SELECT: i32 = 1<<0; pub const SEQ_LEFTSEL: i32 = 1<<1; pub const SEQ_RIGHTSEL: i32 = 1<<2;
pub const SEQ_MUTE: i32 = 1<<4; pub const SEQ_LOCK: i32 = 1<<5;
#[derive(Debug, Clone, PartialEq)]
pub struct Strip { pub name: String, pub strip_type: StripType, pub channel: i32, pub left: f32, pub right: f32,
    pub content_start: f32, pub content_end: f32, pub flag: i32, pub color_tag: i32, pub source: String,
    pub locked: bool, pub missing_media: bool, pub is_single_image: bool, pub retiming_keys: Vec<f32>, pub children: Vec<Strip> }
impl Strip {
    pub fn new(name: &str, strip_type: StripType, channel: i32, left: f32, right: f32) -> Self {
        Self{name:name.into(),strip_type,channel,left,right,content_start:left,content_end:right,flag:0,color_tag:0,source:String::new(),locked:false,missing_media:false,is_single_image:false,retiming_keys:Vec::new(),children:Vec::new()}
    }
    pub fn selected(&self) -> bool { self.flag & SEQ_SELECT != 0 }
    pub fn muted(&self) -> bool { self.flag & SEQ_MUTE != 0 }
    pub fn duration(&self) -> f32 { self.right - self.left }
}
#[derive(Debug, Clone, Copy, PartialEq)] pub struct ViewRange { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32, pub pixelx: f32, pub pixely: f32 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimelineFlags { pub show_name: bool, pub show_source: bool, pub show_duration: bool, pub show_grid: bool, pub show_fcurves: bool, pub show_color_tag: bool, pub show_retiming: bool, pub waveforms: bool, pub waveforms_half: bool, pub show_thumbnails: bool, pub strip_end_thumbnails: bool, pub show_cache: bool }
impl Default for TimelineFlags { fn default() -> Self { Self{show_name:true,show_source:true,show_duration:true,show_grid:true,show_fcurves:true,show_color_tag:true,show_retiming:true,waveforms:false,waveforms_half:true,show_thumbnails:true,strip_end_thumbnails:true,show_cache:true} } }
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineDrawContext { pub view: ViewRange, pub flags: TimelineFlags, pub current_frame: i32, pub scene_start: i32, pub scene_end: i32, pub show_markers: bool, pub text_overlay_hidden_first: bool }
pub fn timeline_draw_context_get(view: ViewRange, flags: TimelineFlags, current_frame: i32, scene_start: i32, scene_end: i32) -> TimelineDrawContext {
    TimelineDrawContext{view,flags,current_frame,scene_start,scene_end,show_markers:true,text_overlay_hidden_first:false}
}
pub fn sequencer_visible_strips_get<'a>(strips: &'a [Strip], view: ViewRange) -> Vec<&'a Strip> {
    strips.iter().filter(|s| s.right > view.xmin && s.left < view.xmax && (s.channel as f32) < view.ymax && (s.channel as f32 + 1.0) > view.ymin).collect()
}
pub fn visible_strips_ordered_get<'a>(strips: &'a [Strip], view: ViewRange) -> Vec<&'a Strip> {
    let mut v = sequencer_visible_strips_get(strips, view);
    v.sort_by(|a,b| a.channel.cmp(&b.channel).then(a.left.partial_cmp(&b.left).unwrap_or(std::cmp::Ordering::Equal))); v
}
pub fn seq_draw_waveforms_poll(flags: &TimelineFlags, strip: &Strip) -> bool {
    flags.waveforms && matches!(strip.strip_type, StripType::Sound|StripType::SoundHd)
}
#[derive(Debug, Clone, PartialEq)]
pub struct StripDrawContext { pub name: String, pub channel: i32, pub left: f32, pub right: f32, pub bottom: f32, pub top: f32,
    pub content_top: f32, pub show_text_overlay: bool, pub show_content: bool, pub show_retiming: bool,
    pub header_size: f32, pub selected: bool, pub active: bool, pub locked: bool, pub missing_media: bool, pub color_tag: i32 }
pub fn strip_header_size_get(ctx: &TimelineDrawContext) -> f32 { 0.25_f32.min(18.0 * ctx.view.pixely) }
pub fn strip_is_too_small_for_retiming(view: ViewRange, strip: &Strip) -> bool { strip.duration() / view.pixelx < 40.0 }
pub fn strip_hides_text_overlay_first(ctx: &TimelineDrawContext, strip: &Strip) -> bool {
    // Very narrow strips drop the text overlay before dropping content.
    strip.duration() / ctx.view.pixelx < 24.0
}
pub fn strip_draw_context_get(ctx: &TimelineDrawContext, strip: &Strip, active_name: Option<&str>) -> StripDrawContext {
    let bottom = strip.channel as f32; let top = bottom + 1.0;
    let header = strip_header_size_get(ctx);
    let mut d = StripDrawContext { name: strip.name.clone(), channel: strip.channel, left: strip.left, right: strip.right,
        bottom, top, content_top: top - header, show_text_overlay: true, show_content: true, show_retiming: false,
        header_size: header, selected: strip.selected(), active: active_name == Some(strip.name.as_str()),
        locked: strip.locked, missing_media: strip.missing_media, color_tag: strip.color_tag };
    strip_draw_context_set_text_overlay_visibility(ctx, strip, &mut d);
    strip_draw_context_set_strip_content_visibility(ctx, strip, &mut d);
    strip_draw_context_set_retiming_overlay_visibility(ctx, strip, &mut d); d
}
pub fn strip_draw_context_set_text_overlay_visibility(ctx: &TimelineDrawContext, strip: &Strip, d: &mut StripDrawContext) {
    d.show_text_overlay = (ctx.flags.show_name || ctx.flags.show_source || ctx.flags.show_duration) && !strip_hides_text_overlay_first(ctx, strip);
}
pub fn strip_draw_context_set_strip_content_visibility(ctx: &TimelineDrawContext, strip: &Strip, d: &mut StripDrawContext) {
    let height_px = (d.content_top - d.bottom) / ctx.view.pixely;
    d.show_content = height_px > 8.0 && strip.strip_type != StripType::Meta;
}
pub fn strip_draw_context_set_retiming_overlay_visibility(ctx: &TimelineDrawContext, strip: &Strip, d: &mut StripDrawContext) {
    d.show_retiming = ctx.flags.show_retiming && !strip.retiming_keys.is_empty() && !strip_is_too_small_for_retiming(ctx.view, strip);
}
pub fn color3ubv_from_seq(color_tag: i32, selected: bool, active: bool) -> [u8;3] {
    const TAGS: [[u8;3];9] = [[90,90,90],[200,60,60],[220,140,40],[220,200,60],[80,180,80],[60,160,200],[80,100,220],[160,80,200],[200,100,160]];
    let mut c = TAGS[(color_tag.clamp(0,8)) as usize];
    if selected { for v in &mut c { *v = v.saturating_add(40); } }
    if active { for v in &mut c { *v = v.saturating_add(30); } } c
}
pub fn get_strip_text_color(d: &StripDrawContext, muted: bool) -> [u8;4] {
    if muted { [160,160,160,180] } else if d.selected { [255,255,255,255] } else { [230,230,230,255] }
}
pub fn draw_seq_text_get_name(strip: &Strip) -> &str { &strip.name }
pub fn draw_seq_text_get_source(strip: &Strip) -> String { strip.source.clone() }
pub fn draw_seq_text_get_overlay_string(ctx: &TimelineDrawContext, strip: &Strip) -> String {
    let mut parts: Vec<String> = Vec::new();
    if ctx.flags.show_name { parts.push(strip.name.clone()); }
    if ctx.flags.show_source && !strip.source.is_empty() { parts.push(strip.source.clone()); }
    if ctx.flags.show_duration { parts.push(format!("{}", strip.duration().round() as i32)); }
    parts.join("  ")
}
pub fn get_icon_id_from_strip_type(strip: &Strip) -> &'static str { strip.strip_type.icon_id() }
pub fn strip_handle_draw_size_get(strip: &Strip, pixelx: f32) -> f32 {
    if strip.is_single_image { 0.0 } else { (6.0 * pixelx).min(strip.duration() / 2.0) }
}
pub fn align_frame_with_pixel(frame: f32, frames_per_pixel: f32) -> f32 {
    if frames_per_pixel <= 0.0 { frame } else { (frame / frames_per_pixel).round() * frames_per_pixel }
}
#[derive(Debug, Clone, PartialEq)]
pub enum DrawCommand { StripBackground(StripDrawContext), StripForeground(StripDrawContext), TextOverlay(String,[u8;4]), Icon(&'static str,f32,f32), Waveform(String,bool), Fcurve(String), Thumbnails(String), Retiming(String,Vec<f32>), MetaContents(String,usize), Offsets(String,f32,f32), Channel(i32), Grid, Markers, CurrentFrame(i32), SceneRange(i32,i32), CacheStripe(i32,bool), MulticamHighlight(String), HandleText(String) }
pub fn draw_strip_icons(d: &StripDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    out.push(DrawCommand::Icon(get_icon_id_from_strip_type(strip), d.left, d.top));
    if strip.locked { out.push(DrawCommand::Icon("ICON_LOCKED", d.right, d.top)); }
    if strip.missing_media { out.push(DrawCommand::Icon("ICON_ERROR", d.right, d.bottom)); }
}
pub fn draw_icon_centered(icon: &'static str, x: f32, y: f32) -> DrawCommand { DrawCommand::Icon(icon,x,y) }
pub fn draw_seq_text_overlay(ctx: &TimelineDrawContext, d: &StripDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    if d.show_text_overlay { out.push(DrawCommand::TextOverlay(draw_seq_text_get_overlay_string(ctx,strip), get_strip_text_color(d,strip.muted()))); }
}
pub fn draw_strip_offsets(d: &StripDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    if strip.content_start > strip.left || strip.content_end < strip.right { out.push(DrawCommand::Offsets(d.name.clone(), strip.content_start-strip.left, strip.right-strip.content_end)); }
}
pub fn draw_seq_waveform_overlay(ctx: &TimelineDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    if seq_draw_waveforms_poll(&ctx.flags, strip) { out.push(DrawCommand::Waveform(strip.name.clone(), ctx.flags.waveforms_half)); }
}
pub fn waveform_job_start_if_needed(ctx: &TimelineDrawContext, strip: &Strip, jobs: &mut Vec<String>) {
    if seq_draw_waveforms_poll(&ctx.flags, strip) && !jobs.contains(&strip.name) { jobs.push(strip.name.clone()); }
}
pub fn drawmeta_contents(d: &StripDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    if strip.strip_type == StripType::Meta { out.push(DrawCommand::MetaContents(d.name.clone(), strip.children.len())); }
}
pub fn draw_handle_transform_text(strip: &Strip, frame: f32) -> DrawCommand { DrawCommand::HandleText(format!("{} {}", strip.name, frame.round() as i32)) }
pub fn draw_seq_fcurve_overlay(ctx: &TimelineDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    if ctx.flags.show_fcurves { out.push(DrawCommand::Fcurve(strip.name.clone())); }
}
pub fn draw_multicam_highlight(strip: &Strip, out: &mut Vec<DrawCommand>) {
    if strip.strip_type == StripType::Multicam { out.push(DrawCommand::MulticamHighlight(strip.name.clone())); }
}
pub fn draw_retiming_segments(d: &StripDrawContext, strip: &Strip, out: &mut Vec<DrawCommand>) {
    if d.show_retiming { out.push(DrawCommand::Retiming(d.name.clone(), strip.retiming_keys.clone())); }
}
pub fn strip_data_missing_media_flags_set(d: &mut StripDrawContext, strip: &Strip) { d.missing_media = strip.missing_media; }
pub fn strip_data_lock_flags_set(d: &mut StripDrawContext, strip: &Strip) { d.locked = strip.locked; }
pub fn strip_data_outline_params_set(d: &mut StripDrawContext, strip: &Strip) { d.color_tag = strip.color_tag; }
pub fn strip_data_highlight_flags_set(d: &mut StripDrawContext, strip: &Strip, active: bool) { d.selected = strip.selected(); d.active = active; }
pub fn strip_data_handle_flags_set(strip: &Strip) -> (bool,bool) { (strip.flag & SEQ_LEFTSEL != 0, strip.flag & SEQ_RIGHTSEL != 0) }
pub fn draw_timeline_seq(ctx: &TimelineDrawContext, strips: &[Strip], active_name: Option<&str>) -> Vec<DrawCommand> {
    let mut out = Vec::new();
    draw_timeline_grid(ctx, &mut out);
    for ch in (ctx.view.ymin.floor() as i32)..=(ctx.view.ymax.ceil() as i32) { out.push(DrawCommand::Channel(ch)); }
    let visible = visible_strips_ordered_get(strips, ctx.view);
    for s in &visible { let d = strip_draw_context_get(ctx, s, active_name); out.push(DrawCommand::StripBackground(d)); }
    for s in &visible {
        let d = strip_draw_context_get(ctx, s, active_name);
        draw_seq_waveform_overlay(ctx, s, &mut out);
        if ctx.flags.show_thumbnails && d.show_content { out.push(DrawCommand::Thumbnails(s.name.clone())); }
        drawmeta_contents(&d, s, &mut out); draw_retiming_segments(&d, s, &mut out);
        draw_seq_fcurve_overlay(ctx, s, &mut out); draw_multicam_highlight(s, &mut out);
        out.push(DrawCommand::StripForeground(d.clone()));
        draw_strip_icons(&d, s, &mut out); draw_seq_text_overlay(ctx, &d, s, &mut out); draw_strip_offsets(&d, s, &mut out);
    }
    draw_timeline_sfra_efra(ctx, &mut out); draw_timeline_markers(ctx, &mut out);
    out.push(DrawCommand::CurrentFrame(ctx.current_frame)); out
}
pub fn draw_timeline_seq_display(ctx: &TimelineDrawContext, strips: &[Strip]) -> Vec<DrawCommand> { draw_timeline_seq(ctx, strips, None) }
pub fn draw_timeline_grid(ctx: &TimelineDrawContext, out: &mut Vec<DrawCommand>) { if ctx.flags.show_grid { out.push(DrawCommand::Grid); } }
pub fn draw_timeline_markers(ctx: &TimelineDrawContext, out: &mut Vec<DrawCommand>) { if ctx.show_markers { out.push(DrawCommand::Markers); } }
pub fn draw_timeline_sfra_efra(ctx: &TimelineDrawContext, out: &mut Vec<DrawCommand>) { out.push(DrawCommand::SceneRange(ctx.scene_start, ctx.scene_end)); }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheDrawData { pub final_frames: Vec<i32>, pub source_frames: Vec<(String,i32)> }
pub fn draw_cache_final_iter_fn(data: &mut CacheDrawData, frame: i32) { data.final_frames.push(frame); }
pub fn draw_cache_source_iter_fn(data: &mut CacheDrawData, strip_name: &str, frame: i32) { data.source_frames.push((strip_name.into(),frame)); }
pub fn draw_cache_view(ctx: &TimelineDrawContext, data: &CacheDrawData) -> Vec<DrawCommand> {
    if !ctx.flags.show_cache { return Vec::new(); }
    data.final_frames.iter().map(|f| DrawCommand::CacheStripe(*f,true)).collect()
}
pub fn draw_overlay_frame_indicator(ctx: &TimelineDrawContext) -> DrawCommand { DrawCommand::CurrentFrame(ctx.current_frame) }
// Blade (split) gizmo.
#[derive(Debug, Clone, PartialEq)]
pub struct BladeSplit { pub strip_name: String, pub frame: i32, pub channel: i32, pub hard: bool }
pub fn blade_split_get(strips: &[Strip], frame: f32, channel: f32) -> Option<BladeSplit> {
    strips.iter().find(|s| frame > s.left && frame < s.right && channel >= s.channel as f32 && channel < s.channel as f32 + 1.0)
        .map(|s| BladeSplit{strip_name:s.name.clone(), frame:frame.round() as i32, channel:s.channel, hard:false})
}
pub fn blade_frame_str_get(frame: i32, timecode: bool, fps: i32) -> String {
    if !timecode || fps <= 0 { return frame.to_string(); }
    let s = frame / fps; format!("{:02}:{:02}:{:02}:{:02}", s/3600, (s/60)%60, s%60, frame % fps)
}
pub fn split_expand_strips(strips: &mut Vec<Strip>, split: &BladeSplit) -> bool {
    if let Some(pos) = strips.iter().position(|s| s.name == split.strip_name) {
        let orig = strips[pos].clone(); let f = split.frame as f32;
        if f <= orig.left || f >= orig.right { return false; }
        let mut right = orig.clone(); right.left = f; right.content_start = orig.content_start + (f - orig.left);
        strips[pos].right = f; strips[pos].content_end = orig.content_start + (f - orig.left);
        strips.insert(pos+1, right); true
    } else { false }
}
pub const SEQUENCER_GGT_BLADE: &str = "SEQUENCER_GGT_blade";
#[cfg(test)]
mod tests { use super::*; #[test] fn draw_and_blade() {
    let view = ViewRange{xmin:0.0,xmax:200.0,ymin:0.0,ymax:5.0,pixelx:0.5,pixely:0.02};
    let ctx = timeline_draw_context_get(view, TimelineFlags::default(), 10, 1, 250);
    let mut s = Strip::new("Clip", StripType::Movie, 1, 0.0, 100.0); s.source="clip.mp4".into(); s.flag=SEQ_SELECT;
    let cmds = draw_timeline_seq(&ctx, &[s.clone()], Some("Clip"));
    assert!(cmds.iter().any(|c| matches!(c, DrawCommand::TextOverlay(t,_) if t.contains("clip.mp4"))));
    let split = blade_split_get(&[s.clone()], 40.0, 1.5).unwrap();
    let mut strips = vec![s]; assert!(split_expand_strips(&mut strips,&split)); assert_eq!(strips.len(),2); assert_eq!(strips[1].left,40.0);
    assert_eq!(align_frame_with_pixel(10.3,0.5),10.5);
} }
