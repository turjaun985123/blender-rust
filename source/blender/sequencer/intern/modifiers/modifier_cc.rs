//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/modifier.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/modifier.cc";
pub const ORIGINAL_LINES: u32 = 734;
pub const STATUS: &str = "written-partial: panel/UI drawing modelled as plans; blend file IO modelled as record plans; mask rendering modelled as caller-supplied plan";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}

pub const SEQ_MODIFIER_TYPE_NONE: u32 = 0;
pub const SEQ_MODIFIER_TYPE_COLOR_BALANCE: u32 = 1;
pub const SEQ_MODIFIER_TYPE_CURVES: u32 = 2;
pub const SEQ_MODIFIER_TYPE_HUE_CORRECT: u32 = 3;
pub const SEQ_MODIFIER_TYPE_BRIGHT_CONTRAST: u32 = 4;
pub const SEQ_MODIFIER_TYPE_MASK: u32 = 5;
pub const SEQ_MODIFIER_TYPE_WHITE_BALANCE: u32 = 6;
pub const SEQ_MODIFIER_TYPE_TONEMAP: u32 = 7;
pub const SEQ_MODIFIER_TYPE_SOUND_EQUALIZER: u32 = 8;
pub const SEQ_MODIFIER_TYPE_COMPOSITOR: u32 = 9;
pub const SEQ_MODIFIER_TYPE_PITCH: u32 = 10;
pub const SEQ_MODIFIER_TYPE_ECHO: u32 = 11;
pub const SEQ_MODIFIER_TYPE_COMPRESSOR: u32 = 12;
pub const NUM_STRIP_MODIFIER_TYPES: u32 = 13;

pub const STRIP_MODIFIER_FLAG_NONE: u32 = 0;
pub const STRIP_MODIFIER_FLAG_MUTE: u32 = 1 << 0;
pub const STRIP_MODIFIER_FLAG_EXPANDED: u32 = 1 << 1;
pub const STRIP_MODIFIER_FLAG_ACTIVE: u32 = 1 << 2;
pub const STRIP_MODIFIER_FLAG_SHOW_PREVIEW: u32 = 1 << 3;

pub const STRIP_MASK_INPUT_STRIP: u32 = 0;
pub const STRIP_MASK_INPUT_ID: u32 = 1;
pub const STRIP_MASK_TIME_RELATIVE: u32 = 0;
pub const STRIP_MASK_TIME_ABSOLUTE: u32 = 1;

pub const STRIP_TYPE_SOUND: u32 = 4;
pub const STRIP_TYPE_SOUND_HD: u32 = 5;
pub const STRIP_MODIFIER_TYPE_PANEL_PREFIX: &str = "STRIPMOD_PT_";

#[derive(Clone, Debug, PartialEq)]
pub struct StripModifierData {
    pub modifier_type: u32,
    pub flag: u32,
    pub name: String,
    pub mask_input_type: u32,
    pub mask_time: u32,
    pub mask_strip: Option<String>,
    pub mask_id: Option<String>,
    pub mask_id_sfra: i32,
    pub persistent_uid: i32,
    pub layout_panel_open_flag: u16,
    pub ui_expand_flag: u16,
    pub has_system_properties: bool,
    pub node_group: Option<String>,
    /// Mask strip validity inputs for skip checks.
    pub mask_strip_has_valid_data: bool,
    pub mask_strip_media_missing: bool,
    pub mask_strip_intersects_frame: bool,
}
impl StripModifierData {
    pub fn is_type_sound(&self) -> bool {
        matches!(self.modifier_type, SEQ_MODIFIER_TYPE_SOUND_EQUALIZER
            | SEQ_MODIFIER_TYPE_PITCH | SEQ_MODIFIER_TYPE_ECHO
            | SEQ_MODIFIER_TYPE_COMPRESSOR)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub start: i32,
    pub modifiers: Vec<StripModifierData>,
    pub sound_modifiers_count: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StripModifierTypeInfo {
    pub modifier_type: u32,
    pub idname: &'static str,
    pub name: &'static str,
    pub struct_name: &'static str,
    pub has_init_data: bool,
    pub has_free_data: bool,
    pub has_copy_data: bool,
    pub has_apply: bool,
    pub has_panel_register: bool,
    pub has_blend_write: bool,
    pub has_blend_read: bool,
}

const fn info(modifier_type: u32, idname: &'static str, name: &'static str,
              struct_name: &'static str, init: bool, free: bool, copy: bool,
              apply: bool, panel: bool, write: bool, read: bool)
    -> StripModifierTypeInfo {
    StripModifierTypeInfo { modifier_type, idname, name, struct_name,
        has_init_data: init, has_free_data: free, has_copy_data: copy,
        has_apply: apply, has_panel_register: panel,
        has_blend_write: write, has_blend_read: read }
}

pub const MODIFIER_TYPES: [StripModifierTypeInfo; NUM_STRIP_MODIFIER_TYPES as usize] = [
    info(0, "None", "None", "StripModifierData",
         false, false, false, false, false, false, false),
    info(1, "ColorBalance", "Color Balance", "ColorBalanceModifierData",
         true, false, false, true, true, false, false),
    info(2, "Curves", "Curves", "CurvesModifierData",
         true, true, true, true, true, true, true),
    info(3, "HueCorrect", "Hue Correct", "HueCorrectModifierData",
         true, true, true, true, true, true, true),
    info(4, "BrightContrast", "Brightness/Contrast", "BrightContrastModifierData",
         false, false, false, true, true, false, false),
    info(5, "Mask", "Mask", "SequencerMaskModifierData",
         false, false, false, true, true, false, false),
    info(6, "WhiteBalance", "White Balance", "WhiteBalanceModifierData",
         true, false, false, true, true, false, false),
    info(7, "Tonemap", "Tonemap", "SequencerTonemapModifierData",
         true, false, false, true, true, false, false),
    info(8, "SoundEqualizer", "Equalizer", "SoundEqualizerModifierData",
         true, true, true, false, true, true, true),
    info(9, "Compositor", "Compositor", "SequencerCompositorModifierData",
         true, false, false, true, true, false, false),
    info(10, "Pitch", "Pitch", "PitchModifierData",
         true, false, false, false, true, false, false),
    info(11, "Echo", "Echo", "EchoModifierData",
         true, false, false, false, true, false, false),
    info(12, "Compressor", "Compressor", "CompressorModifierData",
         true, false, false, false, true, false, false),
];

pub fn modifiers_init() -> &'static [StripModifierTypeInfo] {
    &MODIFIER_TYPES
}

/// None for type 0 and out-of-range types, as upstream.
pub fn modifier_type_info_get(modifier_type: u32) -> Option<&'static StripModifierTypeInfo> {
    if modifier_type == 0 || modifier_type >= NUM_STRIP_MODIFIER_TYPES {
        return None;
    }
    Some(&MODIFIER_TYPES[modifier_type as usize])
}

fn modifier_has_persistent_uid(strip: &Strip, uid: i32) -> bool {
    strip.modifiers.iter().any(|m| m.persistent_uid == uid)
}

/// Deterministic stand-in for the name-hash-seeded RNG upstream.
fn hash_name(name: &str) -> u32 {
    let mut hash: u32 = 2166136261;
    for byte in name.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(16777619);
    }
    hash
}

pub fn modifier_persistent_uid_init(strip: &Strip, smd: &mut StripModifierData) {
    let mut state = hash_name(&smd.name).max(1);
    loop {
        // xorshift32
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let uid = (state & 0x7fff_ffff) as i32;
        if uid <= 0 || modifier_has_persistent_uid(strip, uid) {
            continue;
        }
        smd.persistent_uid = uid;
        break;
    }
}

pub fn modifier_persistent_uids_are_valid(strip: &Strip) -> bool {
    let mut uids: Vec<i32> = Vec::new();
    for smd in &strip.modifiers {
        if smd.persistent_uid <= 0 {
            return false;
        }
        if uids.contains(&smd.persistent_uid) {
            return false;
        }
        uids.push(smd.persistent_uid);
    }
    uids.len() == strip.modifiers.len()
}

/// Extra-operators menu plan for a modifier panel.
pub fn modifier_ops_extra_draw(smd: &StripModifierData, index: usize, count: usize)
    -> Vec<(&'static str, bool)>
{
    let mut ops = vec![
        ("SEQUENCER_OT_strip_modifier_duplicate", true),
        ("SEQUENCER_OT_strip_modifier_copy", true),
        ("SEQUENCER_OT_strip_modifier_move_to_index:first", index > 0),
        ("SEQUENCER_OT_strip_modifier_move_to_index:last", index + 1 < count),
    ];
    if smd.modifier_type == SEQ_MODIFIER_TYPE_COMPOSITOR {
        ops.push(("show_group_selector", true));
    }
    ops
}

/// Header plan: buttons shown and whether the name field fits.
pub fn modifier_panel_header(smd: &StripModifierData, panel_width_units: f32)
    -> (Vec<&'static str>, bool)
{
    let mut buttons = Vec::new();
    if !smd.is_type_sound() {
        buttons.push("show_preview");
    }
    buttons.push("enable");
    buttons.push("extra_operators_menu");
    buttons.push("remove");
    let display_name = panel_width_units - buttons.len() as f32 > 5.0
        || panel_width_units == 0.0;
    (buttons, display_name)
}

pub fn draw_mask_input_type_settings(smd: &StripModifierData) -> Vec<&'static str> {
    let mut rows = vec!["input_mask_type"];
    if smd.mask_input_type == STRIP_MASK_INPUT_STRIP {
        rows.push("input_mask_strip");
    } else {
        rows.extend(["input_mask_id", "mask_time"]);
    }
    rows
}

pub fn modifier_ui_poll(has_active_strip: bool) -> bool {
    has_active_strip
}

/// Reorder request plan: operator + target index.
pub fn modifier_reorder(new_index: i32) -> (&'static str, i32) {
    ("SEQUENCER_OT_strip_modifier_move_to_index", new_index)
}
pub fn get_strip_modifier_expand_flag(smd: &StripModifierData) -> u16 {
    smd.ui_expand_flag
}
pub fn set_strip_modifier_expand_flag(smd: &mut StripModifierData, expand_flag: u16) {
    smd.ui_expand_flag = expand_flag;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelTypePlan {
    pub idname: String,
    pub label: &'static str,
    pub active_property: &'static str,
    pub context: &'static str,
    pub header_expand: bool,
    pub instanced: bool,
}
pub fn modifier_type_panel_id(modifier_type: u32) -> String {
    let idname = modifier_type_info_get(modifier_type).map_or("", |i| i.idname);
    format!("{STRIP_MODIFIER_TYPE_PANEL_PREFIX}{idname}")
}
pub fn modifier_panel_register(modifier_type: u32) -> PanelTypePlan {
    PanelTypePlan {
        idname: modifier_type_panel_id(modifier_type),
        label: "",
        active_property: "is_active",
        context: "strip_modifier",
        header_expand: true,
        instanced: true,
    }
}

// Pixel load/store helpers (premultiplied and raw flavours).
pub fn load_pixel_premul_byte(ptr: &[u8]) -> [f32; 4] {
    let a = ptr[3] as f32 / 255.0;
    [ptr[0] as f32 / 255.0 * a, ptr[1] as f32 / 255.0 * a,
     ptr[2] as f32 / 255.0 * a, a]
}
pub fn load_pixel_premul_float(ptr: &[f32]) -> [f32; 4] {
    [ptr[0], ptr[1], ptr[2], ptr[3]]
}
pub fn store_pixel_premul_byte(pix: [f32; 4], dst: &mut [u8]) {
    let a = pix[3].clamp(0.0, 1.0);
    for c in 0..3 {
        let v = if a > 0.0 { pix[c] / a } else { 0.0 };
        dst[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    dst[3] = (a * 255.0 + 0.5) as u8;
}
pub fn store_pixel_premul_float(pix: [f32; 4], dst: &mut [f32]) {
    dst[..4].copy_from_slice(&pix);
}
pub fn load_pixel_raw_byte(ptr: &[u8]) -> [f32; 4] {
    [ptr[0] as f32 / 255.0, ptr[1] as f32 / 255.0,
     ptr[2] as f32 / 255.0, ptr[3] as f32 / 255.0]
}
pub fn load_pixel_raw_float(ptr: &[f32]) -> [f32; 4] {
    [ptr[0], ptr[1], ptr[2], ptr[3]]
}
pub fn store_pixel_raw_byte(pix: [f32; 4], dst: &mut [u8]) {
    for c in 0..4 {
        dst[c] = (pix[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
}
pub fn store_pixel_raw_float(pix: [f32; 4], dst: &mut [f32]) {
    dst[..4].copy_from_slice(&pix);
}

/// What mask rendering would fetch for a modifier.
#[derive(Clone, Debug, PartialEq)]
pub enum MaskInputPlan {
    None,
    FromStrip { strip: String, timeline_frame: f32 },
    FromMaskId { mask: String, frame: f32 },
}
pub fn modifier_render_mask_input(
    smd: &StripModifierData, strip_start: i32, timeline_frame: f32,
) -> MaskInputPlan {
    if smd.mask_input_type == STRIP_MASK_INPUT_STRIP {
        match &smd.mask_strip {
            Some(strip) => MaskInputPlan::FromStrip {
                strip: strip.clone(), timeline_frame,
            },
            None => MaskInputPlan::None,
        }
    } else if smd.mask_input_type == STRIP_MASK_INPUT_ID {
        let frame_offset = if smd.mask_time == STRIP_MASK_TIME_RELATIVE {
            strip_start
        } else {
            smd.mask_id_sfra
        };
        match &smd.mask_id {
            Some(mask) => MaskInputPlan::FromMaskId {
                mask: mask.clone(),
                frame: timeline_frame - frame_offset as f32,
            },
            None => MaskInputPlan::FromMaskId {
                mask: String::new(),
                frame: timeline_frame - frame_offset as f32,
            },
        }
    } else {
        MaskInputPlan::None
    }
}

pub fn modifier_unique_name(strip: &Strip, smd: &mut StripModifierData) {
    let base = modifier_type_info_get(smd.modifier_type)
        .map_or("Strip Modifier", |i| i.name);
    if smd.name.is_empty() {
        smd.name = base.to_owned();
    }
    if strip.modifiers.iter().any(|m| m.name == smd.name) {
        let mut suffix = 1;
        loop {
            let candidate = format!("{}.{suffix:03}", smd.name);
            if !strip.modifiers.iter().any(|m| m.name == candidate) {
                smd.name = candidate;
                break;
            }
            suffix += 1;
        }
    }
}

pub fn modifier_new(
    strip: &mut Strip, name: Option<&str>, modifier_type: u32,
) -> Option<usize> {
    let type_info = modifier_type_info_get(modifier_type)?;
    let mut smd = StripModifierData {
        modifier_type,
        flag: STRIP_MODIFIER_FLAG_EXPANDED | STRIP_MODIFIER_FLAG_SHOW_PREVIEW,
        name: match name {
            Some(n) if !n.is_empty() => n.to_owned(),
            _ => type_info.name.to_owned(),
        },
        mask_input_type: STRIP_MASK_INPUT_STRIP,
        mask_time: STRIP_MASK_TIME_RELATIVE,
        mask_strip: None,
        mask_id: None,
        mask_id_sfra: 0,
        persistent_uid: 0,
        layout_panel_open_flag: 0,
        ui_expand_flag: 1, // UI_PANEL_DATA_EXPAND_ROOT
        has_system_properties: false,
        node_group: None,
        mask_strip_has_valid_data: true,
        mask_strip_media_missing: false,
        mask_strip_intersects_frame: true,
    };
    modifier_unique_name(strip, &mut smd);
    strip.modifiers.push(smd);
    if matches!(strip.strip_type, STRIP_TYPE_SOUND | STRIP_TYPE_SOUND_HD) {
        strip.sound_modifiers_count += 1;
    }
    let index = strip.modifiers.len() - 1;
    modifier_set_active(strip, Some(index));
    Some(index)
}

pub fn modifier_set_active(strip: &mut Strip, index: Option<usize>) {
    for smd in &mut strip.modifiers {
        smd.flag &= !STRIP_MODIFIER_FLAG_ACTIVE;
    }
    if let Some(i) = index {
        if let Some(smd) = strip.modifiers.get_mut(i) {
            smd.flag |= STRIP_MODIFIER_FLAG_ACTIVE;
        }
    }
}
pub fn modifier_get_active(strip: &Strip) -> Option<usize> {
    strip.modifiers.iter()
        .position(|m| m.flag & STRIP_MODIFIER_FLAG_ACTIVE != 0)
}

pub fn modifier_remove(strip: &mut Strip, index: usize) -> bool {
    if index >= strip.modifiers.len() {
        return false;
    }
    let was_active = strip.modifiers[index].flag & STRIP_MODIFIER_FLAG_ACTIVE != 0;
    strip.modifiers.remove(index);
    if was_active && !strip.modifiers.is_empty() {
        // Prefer next, else previous.
        let new_active = index.min(strip.modifiers.len() - 1);
        modifier_set_active(strip, Some(new_active));
    }
    true
}

pub fn modifier_free(smd: &mut StripModifierData) {
    smd.has_system_properties = false;
    smd.mask_strip = None;
    smd.mask_id = None;
}
pub fn modifier_clear(strip: &mut Strip) {
    for smd in &mut strip.modifiers {
        modifier_free(smd);
    }
    strip.modifiers.clear();
}

pub fn modifier_find_by_name<'a>(strip: &'a Strip, name: &str)
    -> Option<&'a StripModifierData>
{
    strip.modifiers.iter().find(|m| m.name == name)
}

fn skip_modifier(smd: &StripModifierData) -> bool {
    if smd.mask_strip.is_none() {
        return false;
    }
    let strip_has_ended = smd.mask_input_type == STRIP_MASK_INPUT_STRIP
        && smd.mask_time == STRIP_MASK_TIME_RELATIVE
        && !smd.mask_strip_intersects_frame;
    let missing_data = !smd.mask_strip_has_valid_data
        || smd.mask_strip_media_missing;
    strip_has_ended || missing_data
}

/// Names of modifiers that would apply, in stack order.
pub fn modifier_apply_stack(strip: &Strip, render: bool) -> Vec<String> {
    if strip.modifiers.is_empty() {
        return Vec::new();
    }
    let mut applied = Vec::new();
    for smd in &strip.modifiers {
        let Some(type_info) = modifier_type_info_get(smd.modifier_type) else {
            continue;
        };
        let show_preview = smd.flag & STRIP_MODIFIER_FLAG_SHOW_PREVIEW != 0;
        let show_render = smd.flag & STRIP_MODIFIER_FLAG_MUTE == 0;
        if render && !show_render {
            continue;
        }
        if !render && !show_preview {
            continue;
        }
        if type_info.has_apply && !skip_modifier(smd) {
            applied.push(smd.name.clone());
        }
    }
    applied
}

pub fn modifier_copy(strip_dst: &mut Strip, mod_src: &StripModifierData) -> usize {
    let mut mod_new = mod_src.clone();
    // System properties are deep-copied upstream; presence carries over.
    strip_dst.modifiers.push(mod_new.clone());
    let index = strip_dst.modifiers.len() - 1;
    // Uniquename against the destination list (excluding itself).
    let others: Vec<String> = strip_dst.modifiers[..index]
        .iter().map(|m| m.name.clone()).collect();
    if others.contains(&mod_new.name) {
        let mut suffix = 1;
        loop {
            let candidate = format!("{}.{suffix:03}", mod_new.name);
            if !others.contains(&candidate) {
                mod_new.name = candidate;
                break;
            }
            suffix += 1;
        }
        strip_dst.modifiers[index].name = mod_new.name;
    }
    index
}

pub fn modifier_list_copy(strip_new: &mut Strip, strip: &Strip) {
    for smd in &strip.modifiers.clone() {
        modifier_copy(strip_new, smd);
    }
}

pub fn strip_supports_modifiers(strip: &Strip) -> bool {
    strip.strip_type != STRIP_TYPE_SOUND
}

pub fn modifier_move_to_index(strip: &mut Strip, index: usize, new_index: usize) -> bool {
    if index >= strip.modifiers.len() || new_index >= strip.modifiers.len() {
        return false;
    }
    let smd = strip.modifiers.remove(index);
    strip.modifiers.insert(new_index, smd);
    true
}

/// ID references held by modifiers (mask IDs, compositor node groups).
pub fn foreach_strip_modifier_id(strip: &Strip) -> Vec<String> {
    let mut ids = Vec::new();
    for smd in &strip.modifiers {
        if let Some(mask) = &smd.mask_id {
            ids.push(mask.clone());
        }
        if smd.modifier_type == SEQ_MODIFIER_TYPE_COMPOSITOR {
            if let Some(group) = &smd.node_group {
                ids.push(group.clone());
            }
        }
    }
    ids
}

/// Blend write plan: struct name per modifier (+ system properties first).
pub fn modifier_blend_write(strip: &Strip) -> Vec<String> {
    let mut plan = Vec::new();
    for smd in &strip.modifiers {
        match modifier_type_info_get(smd.modifier_type) {
            Some(type_info) => {
                if smd.has_system_properties {
                    plan.push("IDProperty".to_owned());
                }
                plan.push(type_info.struct_name.to_owned());
                if type_info.has_blend_write {
                    plan.push(format!("{}:blend_write", type_info.idname));
                }
            }
            None => plan.push("StripModifierData".to_owned()),
        }
    }
    plan
}

/// Blend read: rebuild modifier shells from written struct names.
pub fn modifier_blend_read_data(struct_names: &[&str]) -> Vec<StripModifierData> {
    struct_names.iter().filter_map(|name| {
        MODIFIER_TYPES.iter().find(|t| t.struct_name == *name).map(|t| {
            StripModifierData {
                modifier_type: t.modifier_type,
                flag: STRIP_MODIFIER_FLAG_NONE,
                name: t.name.to_owned(),
                mask_input_type: STRIP_MASK_INPUT_STRIP,
                mask_time: STRIP_MASK_TIME_RELATIVE,
                mask_strip: None,
                mask_id: None,
                mask_id_sfra: 0,
                persistent_uid: 0,
                layout_panel_open_flag: 0,
                ui_expand_flag: 0,
                has_system_properties: false,
                node_group: None,
                mask_strip_has_valid_data: true,
                mask_strip_media_missing: false,
                mask_strip_intersects_frame: true,
            }
        })
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_modifier_defaults_and_unique_names() {
        let mut strip = Strip::default();
        let a = modifier_new(&mut strip, None, SEQ_MODIFIER_TYPE_CURVES).unwrap();
        let b = modifier_new(&mut strip, None, SEQ_MODIFIER_TYPE_CURVES).unwrap();
        assert_eq!(strip.modifiers[a].name, "Curves");
        assert_eq!(strip.modifiers[b].name, "Curves.001");
        assert_eq!(modifier_get_active(&strip), Some(b));
        assert!(strip.modifiers[a].flag & STRIP_MODIFIER_FLAG_EXPANDED != 0);
        assert!(modifier_new(&mut strip, None, 0).is_none());
        assert!(modifier_type_info_get(99).is_none());
    }
    #[test]
    fn remove_active_promotes_neighbor() {
        let mut strip = Strip::default();
        modifier_new(&mut strip, Some("a"), SEQ_MODIFIER_TYPE_MASK);
        modifier_new(&mut strip, Some("b"), SEQ_MODIFIER_TYPE_MASK);
        assert!(modifier_remove(&mut strip, 1));
        assert_eq!(modifier_get_active(&strip), Some(0));
        assert!(!modifier_remove(&mut strip, 5));
    }
    #[test]
    fn apply_stack_respects_mute_and_preview() {
        let mut strip = Strip::default();
        modifier_new(&mut strip, Some("a"), SEQ_MODIFIER_TYPE_CURVES);
        modifier_new(&mut strip, Some("b"), SEQ_MODIFIER_TYPE_CURVES);
        strip.modifiers[0].flag |= STRIP_MODIFIER_FLAG_MUTE;
        assert_eq!(modifier_apply_stack(&strip, true), ["b"]);
        assert_eq!(modifier_apply_stack(&strip, false), ["a", "b"]);
        strip.modifiers[1].flag &= !STRIP_MODIFIER_FLAG_SHOW_PREVIEW;
        assert_eq!(modifier_apply_stack(&strip, false), ["a"]);
    }
    #[test]
    fn persistent_uids() {
        let mut strip = Strip::default();
        modifier_new(&mut strip, Some("a"), SEQ_MODIFIER_TYPE_MASK);
        modifier_new(&mut strip, Some("b"), SEQ_MODIFIER_TYPE_MASK);
        assert!(!modifier_persistent_uids_are_valid(&strip));
        let mut first = strip.modifiers[0].clone();
        modifier_persistent_uid_init(&strip, &mut first);
        strip.modifiers[0].persistent_uid = first.persistent_uid;
        let mut second = strip.modifiers[1].clone();
        modifier_persistent_uid_init(&strip, &mut second);
        strip.modifiers[1].persistent_uid = second.persistent_uid;
        assert!(modifier_persistent_uids_are_valid(&strip));
    }
    #[test]
    fn panel_id_and_mask_plan() {
        assert_eq!(modifier_type_panel_id(SEQ_MODIFIER_TYPE_CURVES),
                   "STRIPMOD_PT_Curves");
        let mut strip = Strip::default();
        modifier_new(&mut strip, Some("m"), SEQ_MODIFIER_TYPE_MASK);
        strip.modifiers[0].mask_input_type = STRIP_MASK_INPUT_ID;
        strip.modifiers[0].mask_id = Some("mask".into());
        strip.modifiers[0].mask_id_sfra = 5;
        strip.modifiers[0].mask_time = STRIP_MASK_TIME_ABSOLUTE;
        assert_eq!(modifier_render_mask_input(&strip.modifiers[0], 10, 20.0),
                   MaskInputPlan::FromMaskId { mask: "mask".into(), frame: 15.0 });
    }
}
