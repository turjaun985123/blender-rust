//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_utils.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: driver/animation rename remapping omitted; naming/media-presence logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_utils.hh";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial";

pub const STRIP_TYPE_IMAGE: u32 = 0;
pub const STRIP_TYPE_META: u32 = 1;
pub const STRIP_TYPE_SCENE: u32 = 2;
pub const STRIP_TYPE_MOVIE: u32 = 3;
pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_SOUND_HD: u32 = 5;
pub const STRIP_TYPE_MOVIECLIP: u32 = 6;
pub const STRIP_TYPE_MASK: u32 = 7;
pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_ADD: u32 = 9;
pub const STRIP_TYPE_SUB: u32 = 10;
pub const STRIP_TYPE_ALPHAOVER: u32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: u32 = 12;
pub const STRIP_TYPE_GAMCROSS: u32 = 13;
pub const STRIP_TYPE_MUL: u32 = 14;
pub const STRIP_TYPE_OVERDROP_REMOVED: u32 = 15;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_GLOW: u32 = 26;
pub const STRIP_TYPE_TRANSFORM_LEGACY: u32 = 27;
pub const STRIP_TYPE_COLOR: u32 = 28;
pub const STRIP_TYPE_SPEED: u32 = 29;
pub const STRIP_TYPE_MULTICAM: u32 = 30;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const STRIP_TYPE_COLORMIX: u32 = 42;

/// Stand-in for DNA `Strip` (identity by `id`, inputs by id).
#[derive(Clone, Debug, PartialEq)]
pub struct Strip {
    pub id: u64,
    pub name: String,
    pub strip_type: u32,
    pub channel: i32,
    pub start: f32,
    pub length: f32,
    pub start_offset: f32,
    pub end_offset: f32,
    pub anim_start_offset: f32,
    pub input1: Option<u64>,
    pub input2: Option<u64>,
    pub selected: bool,
    pub muted: bool,
    pub locked: bool,
    pub seqbase: Vec<Strip>,
}
impl Strip {
    pub fn new(id: u64, name: &str, strip_type: u32, start: f32, channel: i32, length: f32) -> Self {
        Self { id, name: name.to_string(), strip_type, channel, start, length,
               start_offset: 0.0, end_offset: 0.0, anim_start_offset: 0.0,
               input1: None, input2: None, selected: false, muted: false,
               locked: false, seqbase: Vec::new() }
    }
    pub fn end(&self) -> f32 { self.start + self.length }
    pub fn content_start(&self) -> f32 { self.start + self.start_offset }
    pub fn content_end(&self) -> f32 { self.end() - self.end_offset }
    pub fn contains_frame(&self, frame: f32) -> bool {
        frame >= self.content_start() && frame < self.content_end()
    }
    pub fn is_effect(&self) -> bool {
        matches!(self.strip_type, 8..=16 | 25..=31 | 40..=42)
    }
    pub fn has_path(&self) -> bool {
        matches!(self.strip_type, STRIP_TYPE_MOVIE | STRIP_TYPE_IMAGE
                 | STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD)
    }
}
pub type SeqBase = Vec<Strip>;

pub const SEQ_SCALE_TO_FIT: i32 = 0;
pub const SEQ_SCALE_TO_FILL: i32 = 1;
pub const SEQ_STRETCH_TO_FILL: i32 = 2;

pub fn get_default_stripname_by_type(strip_type: u32) -> &'static str {
    match strip_type {
        STRIP_TYPE_IMAGE => "Image",
        STRIP_TYPE_META => "Meta",
        STRIP_TYPE_SCENE => "Scene",
        STRIP_TYPE_MOVIE => "Movie",
        STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD => "Sound",
        STRIP_TYPE_MOVIECLIP => "Movie Clip",
        STRIP_TYPE_MASK => "Mask",
        STRIP_TYPE_CROSS => "Cross",
        STRIP_TYPE_ADD => "Add",
        STRIP_TYPE_SUB => "Subtract",
        STRIP_TYPE_ALPHAOVER => "Alpha Over",
        STRIP_TYPE_ALPHAUNDER => "Alpha Under",
        STRIP_TYPE_GAMCROSS => "Gamma Cross",
        STRIP_TYPE_MUL => "Multiply",
        STRIP_TYPE_WIPE => "Wipe",
        STRIP_TYPE_GLOW => "Glow",
        STRIP_TYPE_COLOR => "Color",
        STRIP_TYPE_SPEED => "Speed Control",
        STRIP_TYPE_MULTICAM => "Multicam Selector",
        STRIP_TYPE_ADJUSTMENT => "Adjustment Layer",
        STRIP_TYPE_GAUSSIAN_BLUR => "Gaussian Blur",
        STRIP_TYPE_TEXT => "Text",
        STRIP_TYPE_COLORMIX => "Color Mix",
        STRIP_TYPE_COMPOSITOR => "Compositor",
        _ => "Strip",
    }
}
pub fn strip_give_name(strip: &Strip) -> &str {
    if strip.name.is_empty() { get_default_stripname_by_type(strip.strip_type) }
    else { &strip.name }
}
pub fn strip_unique_name_set(seqbase: &mut SeqBase, strip_id: u64) {
    let Some(i) = seqbase.iter().position(|s| s.id == strip_id) else { return };
    let base = strip_give_name(&seqbase[i]).to_string();
    let taken = |name: &str, base_list: &[Strip]| {
        base_list.iter().any(|s| s.id != strip_id && s.name == name)
    };
    if !taken(&base, seqbase) { seqbase[i].name = base; return; }
    for n in 1.. {
        let candidate = format!("{base}.{n:03}");
        if !taken(&candidate, seqbase) { seqbase[i].name = candidate; return; }
    }
}
pub fn ensure_unique_name(seqbase: &mut SeqBase, strip_id: u64, _is_copy: bool) {
    strip_unique_name_set(seqbase, strip_id);
}
pub fn get_strip_by_name(seqbase: &[Strip], name: &str, recursive: bool) -> Option<u64> {
    for s in seqbase {
        if s.name == name { return Some(s.id); }
        if recursive {
            if let Some(id) = get_strip_by_name(&s.seqbase, name, true) { return Some(id); }
        }
    }
    None
}
pub fn strip_topmost_get(seqbase: &[Strip], frame: i32) -> Option<u64> {
    seqbase.iter().filter(|s| s.contains_frame(frame as f32) && !s.muted)
        .max_by_key(|s| s.channel).map(|s| s.id)
}
/// Owning seqbase path: meta ids from outermost to innermost containing strip.
pub fn get_seqbase_path_from_strip(seqbase: &[Strip], strip_id: u64) -> Option<Vec<u64>> {
    for s in seqbase {
        if s.id == strip_id { return Some(Vec::new()); }
        if let Some(mut path) = get_seqbase_path_from_strip(&s.seqbase, strip_id) {
            path.insert(0, s.id);
            return Some(path);
        }
    }
    None
}
pub fn strip_from_strip_elem(seqbase: &[Strip], elem_owner: u64) -> Option<u64> {
    seqbase.iter().find(|s| s.id == elem_owner).map(|s| s.id)
}
pub fn active_mask_get(seqbase: &[Strip], active_strip: Option<u64>) -> Option<u64> {
    let id = active_strip?;
    seqbase.iter().find(|s| s.id == id && s.strip_type == STRIP_TYPE_MASK).map(|s| s.id)
}
pub fn alpha_mode_from_file_extension(filename: &str) -> i32 {
    let lower = filename.to_ascii_lowercase();
    if [".png", ".tga", ".exr", ".tif", ".tiff"].iter().any(|e| lower.ends_with(e)) {
        1 // premultiplied alpha
    } else {
        0 // straight / none
    }
}
pub fn strip_has_valid_data(strip: &Strip, has_source: bool) -> bool {
    match strip.strip_type {
        t if strip.is_effect() => strip.input1.is_some()
            || matches!(t, STRIP_TYPE_COLOR | STRIP_TYPE_TEXT | STRIP_TYPE_ADJUSTMENT
                        | STRIP_TYPE_COMPOSITOR),
        STRIP_TYPE_META => !strip.seqbase.is_empty(),
        _ => has_source,
    }
}
/// Scale-to-fit/fill/stretch factors for an image in a preview.
pub fn set_scale_to_fit(image_width: i32, image_height: i32, preview_width: i32,
                        preview_height: i32, fit_method: i32) -> [f32; 2] {
    if image_width <= 0 || image_height <= 0 { return [1.0, 1.0]; }
    let sx = preview_width as f32 / image_width as f32;
    let sy = preview_height as f32 / image_height as f32;
    match fit_method {
        SEQ_SCALE_TO_FIT => { let s = sx.min(sy); [s, s] }
        SEQ_SCALE_TO_FILL => { let s = sx.max(sy); [s, s] }
        _ => [sx, sy],
    }
}
#[derive(Clone, Debug, Default)]
pub struct MediaPresence {
    pub missing_by_strip: Vec<(u64, bool)>,
    pub missing_by_sound: Vec<(u64, bool)>,
}
impl MediaPresence {
    pub fn is_missing(&self, strip_id: u64, probe: impl Fn() -> bool) -> bool {
        self.missing_by_strip.iter().find(|(id, _)| *id == strip_id)
            .map(|(_, m)| *m).unwrap_or_else(probe)
    }
    pub fn set_missing(&mut self, strip_id: u64, missing: bool) {
        match self.missing_by_strip.iter_mut().find(|(id, _)| *id == strip_id) {
            Some(entry) => entry.1 = missing,
            None => self.missing_by_strip.push((strip_id, missing)),
        }
    }
    pub fn invalidate_strip(&mut self, strip_id: u64) {
        self.missing_by_strip.retain(|(id, _)| *id != strip_id);
    }
    pub fn invalidate_sound(&mut self, sound_id: u64) {
        self.missing_by_sound.retain(|(id, _)| *id != sound_id);
    }
    pub fn free(&mut self) {
        self.missing_by_strip.clear();
        self.missing_by_sound.clear();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_and_fit() {
        let mut base = vec![Strip::new(1, "Clip", STRIP_TYPE_MOVIE, 0.0, 1, 10.0),
                            Strip::new(2, "Clip", STRIP_TYPE_MOVIE, 0.0, 2, 10.0)];
        strip_unique_name_set(&mut base, 2);
        assert_eq!(base[1].name, "Clip.001");
        assert_eq!(set_scale_to_fit(100, 100, 200, 100, SEQ_SCALE_TO_FIT), [1.0, 1.0]);
        assert_eq!(set_scale_to_fit(100, 100, 200, 100, SEQ_STRETCH_TO_FILL), [2.0, 1.0]);
        assert_eq!(alpha_mode_from_file_extension("a.PNG"), 1);
    }
}
