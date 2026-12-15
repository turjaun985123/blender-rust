//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_effects.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: effect data allocation, compositor node interface and font rasterisation omitted; text layout records ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_effects.hh";
pub const ORIGINAL_LINES: u32 = 98;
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

pub fn strip_type_is_effect(strip_type: u32) -> bool {
    matches!(strip_type, 8..=16 | 25..=31 | 40..=42)
}
/// Minimum inputs per effect type (0 = generator, 1 = single-input, 2 = blend/transition).
pub fn effect_type_get_min_num_inputs(strip_type: u32) -> i32 {
    match strip_type {
        STRIP_TYPE_COLOR | STRIP_TYPE_TEXT | STRIP_TYPE_ADJUSTMENT
        | STRIP_TYPE_COMPOSITOR => 0,
        STRIP_TYPE_GLOW | STRIP_TYPE_SPEED | STRIP_TYPE_MULTICAM
        | STRIP_TYPE_GAUSSIAN_BLUR | STRIP_TYPE_TRANSFORM_LEGACY => 1,
        t if strip_type_is_effect(t) => 2,
        _ => 0,
    }
}
pub fn effect_is_transition(strip_type: u32) -> bool {
    matches!(strip_type, STRIP_TYPE_CROSS | STRIP_TYPE_GAMCROSS | STRIP_TYPE_WIPE)
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EffectState {
    pub initialized: bool,
    pub font_id: Option<u64>,
    pub compositor_inputs_used: Vec<bool>,
    pub compositor_inputs_visible: Vec<bool>,
}
pub fn effect_ensure_initialized(state: &mut EffectState) { state.initialized = true; }
pub fn effect_free(state: &mut EffectState) { *state = EffectState::default(); }
pub fn compositor_effect_nodes_update_interface(state: &mut EffectState, input_count: usize) {
    state.compositor_inputs_used = vec![false; input_count];
    state.compositor_inputs_visible = vec![true; input_count];
}
pub fn compositor_effect_nodes_input_usages(state: &EffectState) -> (Vec<bool>, Vec<bool>) {
    (state.compositor_inputs_used.clone(), state.compositor_inputs_visible.clone())
}
pub fn effect_text_font_set(state: &mut EffectState, font_id: Option<u64>) {
    state.font_id = font_id;
}
pub fn effects_can_render_text(strip: &Strip) -> bool { strip.strip_type == STRIP_TYPE_TEXT }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CharInfo {
    pub index: i32,
    pub offset: i32,
    pub byte_length: i32,
    pub position: [f32; 2],
    pub advance_x: i32,
    pub do_wrap: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineInfo { pub characters: Vec<CharInfo>, pub width: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextVars {
    pub text: String,
    pub text_size: f32,
    pub wrap_width: f32,
    pub font_id: Option<u64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextVarsRuntime {
    pub lines: Vec<LineInfo>,
    pub image_size: [i32; 2],
    pub text_boundbox: [i32; 4],
    pub line_height: i32,
    pub font_descender: i32,
    pub character_count: i32,
    pub font: i32,
    pub font_size: f32,
}
/// Simplified layout: monospace advance = 0.6 * font size, wrap at wrap_width.
pub fn text_effect_update_runtime(text: &TextVars, image_size: [i32; 2],
                                  render_scale: f32) -> TextVarsRuntime {
    let font_size = text.text_size * render_scale;
    let advance = ((font_size * 0.6).round() as i32).max(1);
    let max_width = if text.wrap_width > 0.0 { (text.wrap_width * image_size[0] as f32) as i32 }
                    else { image_size[0] };
    let mut lines = vec![LineInfo::default()];
    let mut byte_offset = 0i32;
    for (i, ch) in text.text.chars().enumerate() {
        if ch == '\n' { lines.push(LineInfo::default()); byte_offset += 1; continue; }
        let line = lines.last_mut().unwrap();
        let wrap = line.width + advance > max_width && !line.characters.is_empty();
        if wrap { lines.push(LineInfo::default()); }
        let y = (lines.len() - 1) as f32 * font_size;
        let line = lines.last_mut().unwrap();
        let x = line.width;
        line.characters.push(CharInfo { index: i as i32, offset: byte_offset,
            byte_length: ch.len_utf8() as i32,
            position: [x as f32, y],
            advance_x: advance, do_wrap: wrap });
        line.width += advance;
        byte_offset += ch.len_utf8() as i32;
    }
    let width = lines.iter().map(|l| l.width).max().unwrap_or(0);
    let line_height = font_size.round() as i32;
    TextVarsRuntime { character_count: text.text.chars().count() as i32,
        text_boundbox: [0, 0, width, line_height * lines.len() as i32],
        lines, image_size, line_height, font_descender: (font_size * 0.25) as i32,
        font: text.font_id.map(|_| 1).unwrap_or(0), font_size }
}
pub fn text_effect_adjust_relative(text: &mut TextVars, old_size: [i32; 2], new_size: [i32; 2]) {
    if old_size[1] > 0 {
        text.text_size *= new_size[1] as f32 / old_size[1] as f32;
    }
}
pub fn text_effect_font_get(runtime: &TextVarsRuntime) -> i32 { runtime.font }
/// Upstream guards text runtime with a recursive mutex; state flag stand-in.
#[derive(Clone, Debug, Default)]
pub struct TextRuntimeMutex { pub locked_by: Option<u64> }
impl TextRuntimeMutex {
    pub fn try_lock(&mut self, owner: u64) -> bool {
        if self.locked_by.is_none() || self.locked_by == Some(owner) {
            self.locked_by = Some(owner); true
        } else { false }
    }
    pub fn unlock(&mut self, owner: u64) {
        if self.locked_by == Some(owner) { self.locked_by = None; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inputs_and_text() {
        assert_eq!(effect_type_get_min_num_inputs(STRIP_TYPE_CROSS), 2);
        assert_eq!(effect_type_get_min_num_inputs(STRIP_TYPE_TEXT), 0);
        assert!(effect_is_transition(STRIP_TYPE_WIPE));
        let rt = text_effect_update_runtime(
            &TextVars { text: "ab\ncd".into(), text_size: 20.0, ..Default::default() },
            [1920, 1080], 1.0);
        assert_eq!(rt.lines.len(), 2);
        assert_eq!(rt.character_count, 5);
    }
}
