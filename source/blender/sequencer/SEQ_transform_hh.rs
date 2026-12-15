//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_transform.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: overlap resolution simplified to shuffle/ripple state moves; image transform math ported.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_transform.hh";
pub const ORIGINAL_LINES: u32 = 169;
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

pub const SEQ_OVERLAP_RIPPLE: i32 = 0;
pub const SEQ_OVERLAP_OVERWRITE: i32 = 1;
pub const SEQ_OVERLAP_SHUFFLE: i32 = 2;
pub const SEQ_RIPPLE_ALL_CHANNELS: i32 = 1 << 0;
pub const SEQ_RIPPLE_MARKERS: i32 = 1 << 1;
pub const SEQ_RIPPLE_INSERT: i32 = 1 << 2;
pub const SEQ_RIPPLE_CLEAR_RANGES: i32 = 1 << 3;

pub fn transform_strip_can_be_translated(strip: &Strip) -> bool { !strip.locked }
pub fn transform_single_image_check(strip: &Strip) -> bool {
    strip.strip_type == STRIP_TYPE_IMAGE && strip.length <= 1.0
}
pub fn transform_test_overlap_pair(a: &Strip, b: &Strip) -> bool {
    a.id != b.id && a.channel == b.channel
        && a.content_start() < b.content_end() && b.content_start() < a.content_end()
}
pub fn transform_test_overlap(seqbase: &[Strip], test: &Strip) -> bool {
    seqbase.iter().any(|s| transform_test_overlap_pair(s, test))
}
pub fn transform_translate_strip(strip: &mut Strip, delta: i32) {
    strip.start += delta as f32;
}
/// Move strips vertically until no overlap on their channels (shuffle up).
pub fn transform_shuffle_vertical(seqbase: &mut SeqBase, strip_ids: &[u64],
                                  channel_delta: i32) {
    for &id in strip_ids {
        loop {
            let Some(i) = seqbase.iter().position(|s| s.id == id) else { break };
            let test = seqbase[i].clone();
            if !transform_test_overlap(seqbase, &test) { break; }
            seqbase[i].channel += channel_delta;
            if seqbase[i].channel > 128 { break; }
        }
    }
}
pub fn transform_strips_after_frame(seqbase: &mut SeqBase, timeline_frame: i32, delta: i32) {
    for s in seqbase.iter_mut() {
        if s.content_start() >= timeline_frame as f32 {
            s.start += delta as f32;
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChannelLock { pub index: i32, pub locked: bool }
pub fn transform_is_locked(channels: &[ChannelLock], strip: &Strip) -> bool {
    strip.locked || channels.iter().find(|c| c.index == strip.channel)
        .map_or(false, |c| c.locked)
}
pub fn strip_int_bounds_get(strip: &Strip) -> [i32; 4] {
    [strip.content_start().floor() as i32, strip.channel,
     strip.content_end().ceil() as i32, strip.channel + 1]
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RippleRange {
    pub start: i32,
    pub end: i32,
    pub channels: Vec<i32>,
}
pub fn transform_ripple_ranges_get(seqbase: &[Strip], strip_ids: &[u64]) -> Vec<RippleRange> {
    let mut ranges: Vec<RippleRange> = Vec::new();
    for s in seqbase.iter().filter(|s| strip_ids.contains(&s.id)) {
        let start = s.content_start() as i32;
        let end = s.content_end() as i32;
        match ranges.iter_mut().find(|r| start <= r.end && end >= r.start) {
            Some(r) => {
                r.start = r.start.min(start);
                r.end = r.end.max(end);
                if !r.channels.contains(&s.channel) { r.channels.push(s.channel); }
            }
            None => ranges.push(RippleRange { start, end, channels: vec![s.channel] }),
        }
    }
    ranges
}
pub fn transform_strip_is_on_rippled_channel(range: &RippleRange, strip: &Strip,
                                             all_channels: bool) -> bool {
    all_channels || range.channels.contains(&strip.channel)
}
/// Overlap handling: shuffle moves source strips up; ripple shifts later
/// strips on rippled channels; overwrite trims overlapped neighbours.
pub fn transform_handle_overlap(seqbase: &mut SeqBase, source_ids: &[u64],
                                overlap_mode: i32, ripple_flag: i32) {
    match overlap_mode {
        SEQ_OVERLAP_SHUFFLE => transform_shuffle_vertical(seqbase, source_ids, 1),
        SEQ_OVERLAP_RIPPLE => {
            let ranges = transform_ripple_ranges_get(seqbase, source_ids);
            let all = ripple_flag & SEQ_RIPPLE_ALL_CHANNELS != 0;
            for range in &ranges {
                let delta = range.end - range.start;
                for s in seqbase.iter_mut() {
                    if !source_ids.contains(&s.id)
                        && s.content_start() >= range.start as f32
                        && transform_strip_is_on_rippled_channel(range, s, all) {
                        s.start += delta as f32;
                    }
                }
            }
        }
        SEQ_OVERLAP_OVERWRITE => {
            let sources: Vec<Strip> = seqbase.iter()
                .filter(|s| source_ids.contains(&s.id)).cloned().collect();
            seqbase.retain(|s| source_ids.contains(&s.id)
                || !sources.iter().any(|src| transform_test_overlap_pair(src, s)));
        }
        _ => {}
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImageTransform {
    pub translation: [f32; 2],
    pub scale: [f32; 2],
    pub rotation: f32,
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub origin: [f32; 2],
}
pub fn image_transform_mirror_factor_get(t: &ImageTransform) -> [f32; 2] {
    [if t.mirror_x { -1.0 } else { 1.0 }, if t.mirror_y { -1.0 } else { 1.0 }]
}
pub fn image_transform_origin_get(t: &ImageTransform, preview_size: [f32; 2]) -> [f32; 2] {
    [preview_size[0] * 0.5 + t.origin[0], preview_size[1] * 0.5 + t.origin[1]]
}
pub fn image_transform_origin_preview_offset_get(t: &ImageTransform) -> [f32; 2] {
    t.translation
}
/// 3x3 row-major matrix: translate * rotate * scale * mirror about origin.
pub fn image_transform_matrix_get(t: &ImageTransform, preview_size: [f32; 2],
                                  apply_rotation: bool) -> [[f32; 3]; 3] {
    let mirror = image_transform_mirror_factor_get(t);
    let sx = t.scale[0] * mirror[0];
    let sy = t.scale[1] * mirror[1];
    let rot = if apply_rotation { t.rotation } else { 0.0 };
    let (sin, cos) = rot.sin_cos();
    let origin = image_transform_origin_get(t, preview_size);
    let a = cos * sx;
    let b = -sin * sy;
    let c = sin * sx;
    let d = cos * sy;
    [[a, b, origin[0] + t.translation[0] - (a * origin[0] + b * origin[1])],
     [c, d, origin[1] + t.translation[1] - (c * origin[0] + d * origin[1])],
     [0.0, 0.0, 1.0]]
}
pub fn image_transform_box_size_get(t: &ImageTransform, image_size: [i32; 2]) -> [i32; 2] {
    [(image_size[0] as f32 * t.scale[0].abs()).round() as i32,
     (image_size[1] as f32 * t.scale[1].abs()).round() as i32]
}
pub fn image_transform_quad_get(t: &ImageTransform, preview_size: [f32; 2],
                                image_size: [i32; 2], apply_rotation: bool) -> [[f32; 2]; 4] {
    let m = image_transform_matrix_get(t, preview_size, apply_rotation);
    let corners = [[0.0, 0.0], [image_size[0] as f32, 0.0],
                   [image_size[0] as f32, image_size[1] as f32],
                   [0.0, image_size[1] as f32]];
    corners.map(|[x, y]| [m[0][0] * x + m[0][1] * y + m[0][2],
                          m[1][0] * x + m[1][1] * y + m[1][2]])
}
pub fn image_preview_unit_to_px(co: [f32; 2], preview_size: [f32; 2]) -> [f32; 2] {
    [co[0] * preview_size[0], co[1] * preview_size[1]]
}
pub fn image_preview_unit_from_px(co: [f32; 2], preview_size: [f32; 2]) -> [f32; 2] {
    [if preview_size[0] != 0.0 { co[0] / preview_size[0] } else { 0.0 },
     if preview_size[1] != 0.0 { co[1] / preview_size[1] } else { 0.0 }]
}
pub fn image_transform_bounding_box_from_strips_get(quads: &[[[f32; 2]; 4]])
    -> Option<([f32; 2], [f32; 2])> {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for quad in quads {
        for p in quad {
            min[0] = min[0].min(p[0]); min[1] = min[1].min(p[1]);
            max[0] = max[0].max(p[0]); max[1] = max[1].max(p[1]);
        }
    }
    if min[0].is_finite() { Some((min, max)) } else { None }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlap_shuffle_and_matrix() {
        let mut base = vec![Strip::new(1, "a", STRIP_TYPE_MOVIE, 0.0, 1, 50.0),
                            Strip::new(2, "b", STRIP_TYPE_MOVIE, 10.0, 1, 50.0)];
        transform_handle_overlap(&mut base, &[2], SEQ_OVERLAP_SHUFFLE, 0);
        assert_eq!(base[1].channel, 2);
        let t = ImageTransform { scale: [2.0, 2.0], ..Default::default() };
        let m = image_transform_matrix_get(&t, [100.0, 100.0], true);
        assert_eq!(m[0][0], 2.0);
        assert_eq!(image_preview_unit_from_px([50.0, 25.0], [100.0, 100.0]), [0.5, 0.25]);
    }
}
