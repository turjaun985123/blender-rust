//! Private NLA evaluation data types and snapshot blending.
//!
//! Channels accumulate values for one RNA property each; snapshots
//! hold a value set per channel plus bitmasks saying which array
//! elements participate in blending or keyframe remapping.  The
//! blend/inversion math and strip time conversion declared by the
//! header are implemented here over owned vectors instead of the
//! upstream over-allocated C structs.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/nla_private.h";
pub const ORIGINAL_LINES: usize = 313;
pub const STATUS: &str = "written-partial: RNA pointer/property resolution, F-Curve sampling and AnimData/action evaluation are caller-supplied values; channel/snapshot types, blend and inversion math, and strip time conversion implemented";

use std::collections::{HashMap, HashSet};

/// Which end of a strip is being evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum NlaEvalStripMode {
    TimeBefore = -1,
    TimeWithin = 0,
    TimeAfter = 1,
    TimeTransitionStart = 2,
    TimeTransitionEnd = 3,
}

/// How a channel's values combine when blending.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NlaEvalChannelMixMode {
    Add,
    Multiply,
    Quaternion,
    AxisAngle,
}

/// Strip blend modes, verified in `DNA_anim_enums.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum NlaStripBlendMode {
    Replace = 0,
    Add = 1,
    Subtract = 2,
    Multiply = 3,
    Combine = 4,
}

pub const NLASTRIP_FLAG_REVERSE: i32 = 1 << 11;
pub const NLASTRIP_TYPE_CLIP: i16 = 0;
pub const NLASTRIP_TYPE_TRANSITION: i16 = 1;
pub const NLASTRIP_TYPE_META: i16 = 2;
pub const NLASTRIP_TYPE_SOUND: i16 = 3;

/// Strip-time conversion modes, verified in `BKE_nla.hh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i16)]
pub enum NlaTimeConvertMode {
    Eval = 0,
    Unmap = 1,
    Map = 2,
}

/// How a strip evaluation interacts with the stack below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NlaStripEvaluateMode {
    Blend,
    BlendGetInvertedLowerSnapshot,
    NoBlend,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NlaStrip {
    pub name: String,
    pub influence: f32,
    pub strip_time: f32,
    pub start: f32,
    pub end: f32,
    pub actstart: f32,
    pub actend: f32,
    pub repeat: f32,
    pub scale: f32,
    pub blendin: f32,
    pub blendout: f32,
    pub blendmode: NlaStripBlendMode,
    pub strip_type: i16,
    pub flag: i32,
}

impl Default for NlaStrip {
    fn default() -> Self {
        Self {
            name: String::new(),
            influence: 1.0,
            strip_time: 0.0,
            start: 0.0,
            end: 0.0,
            actstart: 0.0,
            actend: 0.0,
            repeat: 1.0,
            scale: 1.0,
            blendin: 0.0,
            blendout: 0.0,
            blendmode: NlaStripBlendMode::Replace,
            strip_type: NLASTRIP_TYPE_CLIP,
            flag: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NlaTrack {
    pub name: String,
    pub index: i32,
    pub strips: Vec<NlaStrip>,
}

/// A strip selected for accumulation at the current time.
#[derive(Debug, Clone, PartialEq)]
pub struct NlaEvalStrip {
    pub track_index: i16,
    pub strip_index: usize,
    pub strip_mode: NlaEvalStripMode,
    pub strip_time: f32,
}

/// Identity of an RNA property: owning data id plus property name.
/// Equality and hashing use exactly those two parts, as upstream.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NlaEvalChannelKey {
    pub data_id: u64,
    pub property: String,
}

/// Bitmask of array indices, stored inline for the common small case.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NlaValidMask {
    words: Vec<u64>,
}

impl NlaValidMask {
    pub fn new(length: usize) -> Self {
        Self { words: vec![0; length.div_ceil(64)] }
    }
    pub fn set(&mut self, index: usize, value: bool) {
        let word = index / 64;
        if word >= self.words.len() {
            self.words.resize(word + 1, 0);
        }
        if value {
            self.words[word] |= 1u64 << (index % 64);
        } else {
            self.words[word] &= !(1u64 << (index % 64));
        }
    }
    pub fn get(&self, index: usize) -> bool {
        self.words
            .get(index / 64)
            .map(|word| word & (1u64 << (index % 64)) != 0)
            .unwrap_or(false)
    }
    pub fn set_all(&mut self, length: usize) {
        *self = Self::new(length);
        for index in 0..length {
            self.set(index, true);
        }
    }
    pub fn clear_all(&mut self) {
        for word in &mut self.words {
            *word = 0;
        }
    }
    pub fn any(&self) -> bool {
        self.words.iter().any(|word| *word != 0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NlaEvalChannelSnapshot {
    pub channel_index: usize,
    pub blend_domain: NlaValidMask,
    pub remap_domain: NlaValidMask,
    pub is_base: bool,
    pub values: Vec<f32>,
}

impl NlaEvalChannelSnapshot {
    pub fn new(channel_index: usize, length: usize, is_base: bool) -> Self {
        Self {
            channel_index,
            blend_domain: NlaValidMask::new(length),
            remap_domain: NlaValidMask::new(length),
            is_base,
            values: vec![0.0; length],
        }
    }
    pub fn length(&self) -> usize {
        self.values.len()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NlaEvalChannel {
    pub rna_path: String,
    pub key: NlaEvalChannelKey,
    pub index: usize,
    pub is_array: bool,
    pub mix_mode: NlaEvalChannelMixMode,
    pub domain: NlaValidMask,
    pub base_snapshot: NlaEvalChannelSnapshot,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct NlaEvalSnapshot {
    pub has_base: bool,
    pub channels: Vec<Option<NlaEvalChannelSnapshot>>,
}

impl NlaEvalSnapshot {
    pub fn size(&self) -> usize {
        self.channels.len()
    }
}

#[derive(Debug, Default)]
pub struct NlaEvalData {
    pub channels: Vec<NlaEvalChannel>,
    path_hash: HashMap<String, usize>,
    key_hash: HashMap<NlaEvalChannelKey, usize>,
    pub base_snapshot: NlaEvalSnapshot,
    pub eval_snapshot: NlaEvalSnapshot,
    /// When set, channels are only created for these RNA paths.
    pub rna_path_filter: Option<HashSet<String>>,
}

impl NlaEvalData {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn num_channels(&self) -> usize {
        self.channels.len()
    }

    /// Find or create the channel for a path/key, honouring the path
    /// filter.  Returns the channel index.
    pub fn channel_ensure(
        &mut self,
        rna_path: &str,
        key: NlaEvalChannelKey,
        length: usize,
        mix_mode: NlaEvalChannelMixMode,
        base_values: &[f32],
    ) -> Option<usize> {
        if let Some(filter) = &self.rna_path_filter {
            if !filter.contains(rna_path) {
                return None;
            }
        }
        if let Some(&index) = self.key_hash.get(&key) {
            return Some(index);
        }
        let index = self.channels.len();
        let mut base_snapshot = NlaEvalChannelSnapshot::new(index, length, true);
        for (dst, src) in base_snapshot.values.iter_mut().zip(base_values.iter()) {
            *dst = *src;
        }
        let mut domain = NlaValidMask::new(length);
        domain.set_all(length);
        self.channels.push(NlaEvalChannel {
            rna_path: rna_path.to_string(),
            key: key.clone(),
            index,
            is_array: length > 1,
            mix_mode,
            domain,
            base_snapshot,
        });
        self.path_hash.insert(rna_path.to_string(), index);
        self.key_hash.insert(key, index);
        Some(index)
    }

    pub fn channel_by_path(&self, rna_path: &str) -> Option<&NlaEvalChannel> {
        self.path_hash.get(rna_path).map(|&index| &self.channels[index])
    }

    /// Size a snapshot to hold one entry per channel, seeding new
    /// entries from each channel's base values.
    pub fn snapshot_ensure_channels(&self, snapshot: &mut NlaEvalSnapshot) {
        snapshot.channels.resize_with(self.channels.len(), || None);
        for (index, channel) in self.channels.iter().enumerate() {
            if snapshot.channels[index].is_none() {
                let mut entry = channel.base_snapshot.clone();
                entry.is_base = false;
                snapshot.channels[index] = Some(entry);
            }
        }
    }

    /// Write accumulated values out by RNA path.
    pub fn flush_channels(&self, snapshot: &NlaEvalSnapshot) -> HashMap<String, Vec<f32>> {
        let mut out = HashMap::new();
        for channel in &self.channels {
            if let Some(Some(entry)) = snapshot.channels.get(channel.index) {
                out.insert(channel.rna_path.clone(), entry.values.clone());
            }
        }
        out
    }
}

/// Context for keyframing into a tweaked strip.
#[derive(Debug, Clone, PartialEq)]
pub struct NlaKeyframingContext {
    pub anim_data_id: u64,
    pub strip: NlaStrip,
    pub eval_strip: Option<NlaEvalStrip>,
    pub action_track_strip: NlaStrip,
    pub upper_estrips: Vec<NlaEvalStrip>,
}

pub fn snapshot_enable_all_blend_domain(snapshot: &mut NlaEvalSnapshot) {
    for entry in snapshot.channels.iter_mut().flatten() {
        let length = entry.length();
        entry.blend_domain.set_all(length);
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn quat_normalize(q: [f32; 4]) -> [f32; 4] {
    let length = q.iter().map(|v| v * v).sum::<f32>().sqrt();
    if length == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        std::array::from_fn(|i| q[i] / length)
    }
}

fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}

fn quat_conjugate(q: [f32; 4]) -> [f32; 4] {
    [q[0], -q[1], -q[2], -q[3]]
}

/// Blend one channel's values.  Only indices in the upper blend
/// domain are touched; quaternion/axis-angle channels blend as units
/// when their first element is in the domain.
fn blend_values(
    mix_mode: NlaEvalChannelMixMode,
    mode: NlaStripBlendMode,
    influence: f32,
    lower: &[f32],
    upper: &[f32],
    blend_domain: &NlaValidMask,
    out: &mut [f32],
) {
    out.copy_from_slice(lower);
    match mix_mode {
        NlaEvalChannelMixMode::Quaternion if lower.len() >= 4 && blend_domain.get(0) => {
            let lower_q = quat_normalize(std::array::from_fn(|i| lower[i]));
            let mut upper_q = quat_normalize(std::array::from_fn(|i| upper[i]));
            // Take the shortest arc.
            if lower_q.iter().zip(upper_q.iter()).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
                upper_q = upper_q.map(|v| -v);
            }
            let result = match mode {
                NlaStripBlendMode::Replace => {
                    quat_normalize(std::array::from_fn(|i| lerp(lower_q[i], upper_q[i], influence)))
                }
                NlaStripBlendMode::Combine | NlaStripBlendMode::Add => {
                    let partial = quat_normalize(std::array::from_fn(|i| {
                        lerp(if i == 0 { 1.0 } else { 0.0 }, upper_q[i], influence)
                    }));
                    quat_normalize(quat_mul(partial, lower_q))
                }
                NlaStripBlendMode::Subtract => {
                    let partial = quat_normalize(std::array::from_fn(|i| {
                        lerp(if i == 0 { 1.0 } else { 0.0 }, quat_conjugate(upper_q)[i], influence)
                    }));
                    quat_normalize(quat_mul(partial, lower_q))
                }
                NlaStripBlendMode::Multiply => {
                    quat_normalize(std::array::from_fn(|i| lerp(lower_q[i], upper_q[i], influence)))
                }
            };
            out[..4].copy_from_slice(&result);
        }
        NlaEvalChannelMixMode::AxisAngle if lower.len() >= 4 && blend_domain.get(0) => {
            // Axis from the upper value when replacing, angle blended.
            for i in 0..3 {
                out[i] = match mode {
                    NlaStripBlendMode::Replace => lerp(lower[i], upper[i], influence),
                    _ => lower[i],
                };
            }
            out[3] = match mode {
                NlaStripBlendMode::Replace => lerp(lower[3], upper[3], influence),
                NlaStripBlendMode::Add | NlaStripBlendMode::Combine => {
                    lower[3] + upper[3] * influence
                }
                NlaStripBlendMode::Subtract => lower[3] - upper[3] * influence,
                NlaStripBlendMode::Multiply => {
                    lower[3] * lerp(1.0, upper[3], influence)
                }
            };
        }
        _ => {
            for i in 0..lower.len().min(upper.len()) {
                if !blend_domain.get(i) {
                    continue;
                }
                out[i] = match mode {
                    NlaStripBlendMode::Replace => lerp(lower[i], upper[i], influence),
                    NlaStripBlendMode::Add | NlaStripBlendMode::Combine => {
                        lower[i] + upper[i] * influence
                    }
                    NlaStripBlendMode::Subtract => lower[i] - upper[i] * influence,
                    NlaStripBlendMode::Multiply => {
                        lower[i] * lerp(1.0, upper[i], influence)
                    }
                };
            }
        }
    }
}

/// Blend `upper` over `lower` into `blended`, per channel.
pub fn snapshot_blend(
    eval_data: &NlaEvalData,
    lower: &NlaEvalSnapshot,
    upper: &NlaEvalSnapshot,
    upper_blendmode: NlaStripBlendMode,
    upper_influence: f32,
    blended: &mut NlaEvalSnapshot,
) {
    eval_data.snapshot_ensure_channels(blended);
    for channel in &eval_data.channels {
        let index = channel.index;
        let lower_entry = lower.channels.get(index).and_then(|entry| entry.as_ref());
        let upper_entry = upper.channels.get(index).and_then(|entry| entry.as_ref());
        let out_entry = blended.channels[index].as_mut().expect("ensured");
        match (lower_entry, upper_entry) {
            (Some(lower_entry), Some(upper_entry)) => {
                let mut values = vec![0.0; lower_entry.length()];
                blend_values(
                    channel.mix_mode,
                    upper_blendmode,
                    upper_influence,
                    &lower_entry.values,
                    &upper_entry.values,
                    &upper_entry.blend_domain,
                    &mut values,
                );
                out_entry.values = values;
            }
            (Some(lower_entry), None) => {
                out_entry.values.clone_from(&lower_entry.values);
            }
            _ => {}
        }
    }
}

/// Solve for the upper values that produced `blended` over `lower`.
/// Failed inversions clear the corresponding remap-domain bits.
pub fn snapshot_blend_get_inverted_upper(
    eval_data: &NlaEvalData,
    lower: &NlaEvalSnapshot,
    blended: &NlaEvalSnapshot,
    upper_blendmode: NlaStripBlendMode,
    upper_influence: f32,
    upper: &mut NlaEvalSnapshot,
) {
    eval_data.snapshot_ensure_channels(upper);
    for channel in &eval_data.channels {
        let index = channel.index;
        let (Some(lower_entry), Some(blended_entry)) = (
            lower.channels.get(index).and_then(|e| e.as_ref()),
            blended.channels.get(index).and_then(|e| e.as_ref()),
        ) else {
            continue;
        };
        let out = upper.channels[index].as_mut().expect("ensured");
        for i in 0..out.length().min(lower_entry.length()) {
            if !out.remap_domain.get(i) {
                continue;
            }
            let solved = invert_upper_value(
                upper_blendmode,
                upper_influence,
                lower_entry.values[i],
                blended_entry.values[i],
            );
            match solved {
                Some(value) => out.values[i] = value,
                None => out.remap_domain.set(i, false),
            }
        }
    }
}

fn invert_upper_value(
    mode: NlaStripBlendMode,
    influence: f32,
    lower: f32,
    blended: f32,
) -> Option<f32> {
    if influence == 0.0 {
        return None;
    }
    match mode {
        NlaStripBlendMode::Replace => Some(lower + (blended - lower) / influence),
        NlaStripBlendMode::Add | NlaStripBlendMode::Combine => {
            Some((blended - lower) / influence)
        }
        NlaStripBlendMode::Subtract => Some((lower - blended) / influence),
        NlaStripBlendMode::Multiply => {
            if lower == 0.0 {
                None
            } else {
                Some(1.0 + (blended / lower - 1.0) / influence)
            }
        }
    }
}

/// Solve for the lower values given `blended` and `upper`; remap
/// success is written back into the upper snapshot's remap domain.
pub fn snapshot_blend_get_inverted_lower(
    eval_data: &NlaEvalData,
    blended: &NlaEvalSnapshot,
    upper: &mut NlaEvalSnapshot,
    upper_blendmode: NlaStripBlendMode,
    upper_influence: f32,
    lower: &mut NlaEvalSnapshot,
) {
    eval_data.snapshot_ensure_channels(lower);
    for channel in &eval_data.channels {
        let index = channel.index;
        let (Some(blended_entry), Some(upper_entry)) = (
            blended.channels.get(index).and_then(|e| e.as_ref()),
            upper.channels.get(index).and_then(|e| e.as_ref()),
        ) else {
            continue;
        };
        let blended_values = blended_entry.values.clone();
        let upper_values = upper_entry.values.clone();
        let blend_domain = upper_entry.blend_domain.clone();
        let mut remap_success = upper_entry.remap_domain.clone();
        let out = lower.channels[index].as_mut().expect("ensured");
        for i in 0..out.length().min(blended_values.len()) {
            if !remap_success.get(i) {
                continue;
            }
            if !blend_domain.get(i) {
                // Blended value came straight from the lower stack.
                out.values[i] = blended_values[i];
                continue;
            }
            let solved = invert_lower_value(
                upper_blendmode,
                upper_influence,
                upper_values[i],
                blended_values[i],
            );
            match solved {
                Some(value) => out.values[i] = value,
                None => remap_success.set(i, false),
            }
        }
        if let Some(entry) = upper.channels[index].as_mut() {
            entry.remap_domain = remap_success;
        }
    }
}

fn invert_lower_value(
    mode: NlaStripBlendMode,
    influence: f32,
    upper: f32,
    blended: f32,
) -> Option<f32> {
    match mode {
        NlaStripBlendMode::Replace => {
            if influence == 1.0 {
                None
            } else {
                Some((blended - upper * influence) / (1.0 - influence))
            }
        }
        NlaStripBlendMode::Add | NlaStripBlendMode::Combine => {
            Some(blended - upper * influence)
        }
        NlaStripBlendMode::Subtract => Some(blended + upper * influence),
        NlaStripBlendMode::Multiply => {
            let factor = lerp(1.0, upper, influence);
            if factor == 0.0 {
                None
            } else {
                Some(blended / factor)
            }
        }
    }
}

/// Convert between strip-local action time and global time without
/// clipping.  `Eval` wraps repeats, `Map`/`Unmap` are the raw
/// affine conversions used by editors.
pub fn nlastrip_get_frame(strip: &mut NlaStrip, cframe: f32, mode: NlaTimeConvertMode) -> f32 {
    if strip.strip_type == NLASTRIP_TYPE_TRANSITION {
        let length = strip.end - strip.start;
        if length == 0.0 {
            return strip.start;
        }
        if strip.flag & NLASTRIP_FLAG_REVERSE != 0 {
            return match mode {
                NlaTimeConvertMode::Map => strip.end - length * cframe,
                _ => (strip.end - cframe) / length,
            };
        }
        return match mode {
            NlaTimeConvertMode::Map => length * cframe + strip.start,
            _ => (cframe - strip.start) / length,
        };
    }
    if strip.repeat == 0.0 {
        strip.repeat = 1.0;
    }
    if strip.scale == 0.0 {
        strip.scale = 1.0;
    }
    let scale = strip.scale.abs();
    let actlength = (strip.actend - strip.actstart).abs().max(f32::EPSILON);
    let reversed = strip.flag & NLASTRIP_FLAG_REVERSE != 0;
    match mode {
        NlaTimeConvertMode::Map => {
            if reversed {
                strip.end - scale * (cframe - strip.actstart)
            } else {
                strip.start + scale * (cframe - strip.actstart)
            }
        }
        NlaTimeConvertMode::Unmap => {
            if reversed {
                (strip.end + (strip.actstart * scale - cframe)) / scale
            } else {
                strip.actstart + (cframe - strip.start) / scale
            }
        }
        NlaTimeConvertMode::Eval => {
            // Whole-number repeats ending exactly at the strip end
            // must not snap back to the repeat start.
            if cframe == strip.end && strip.repeat == strip.repeat.floor() {
                return if reversed { strip.actstart } else { strip.actend };
            }
            if reversed {
                strip.actend - (cframe - strip.start).rem_euclid(actlength * scale) / scale
            } else {
                strip.actstart + (cframe - strip.start).rem_euclid(actlength * scale) / scale
            }
        }
    }
}

/// Pick the strip active at `cframe` from a track, classifying the
/// evaluation mode and computing strip time.  Meta/sound strips and
/// transition neighbours are the caller's concern.
pub fn nlastrips_ctime_get_strip(
    track: &NlaTrack,
    track_index: i16,
    cframe: f32,
) -> Option<NlaEvalStrip> {
    for (index, strip) in track.strips.iter().enumerate() {
        if cframe >= strip.start && cframe <= strip.end {
            let mut strip_copy = strip.clone();
            return Some(NlaEvalStrip {
                track_index,
                strip_index: index,
                strip_mode: NlaEvalStripMode::TimeWithin,
                strip_time: nlastrip_get_frame(
                    &mut strip_copy,
                    cframe,
                    NlaTimeConvertMode::Eval,
                ),
            });
        }
    }
    // Outside every strip: nearest end determines before/after.
    let first = track.strips.first()?;
    if cframe < first.start {
        let mut strip_copy = first.clone();
        return Some(NlaEvalStrip {
            track_index,
            strip_index: 0,
            strip_mode: NlaEvalStripMode::TimeBefore,
            strip_time: nlastrip_get_frame(&mut strip_copy, cframe, NlaTimeConvertMode::Eval),
        });
    }
    let last_index = track.strips.len() - 1;
    let mut strip_copy = track.strips[last_index].clone();
    Some(NlaEvalStrip {
        track_index,
        strip_index: last_index,
        strip_mode: NlaEvalStripMode::TimeAfter,
        strip_time: nlastrip_get_frame(&mut strip_copy, cframe, NlaTimeConvertMode::Eval),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval_data_with_channel(mix_mode: NlaEvalChannelMixMode, length: usize) -> NlaEvalData {
        let mut data = NlaEvalData::new();
        data.channel_ensure(
            "location",
            NlaEvalChannelKey { data_id: 1, property: "location".to_string() },
            length,
            mix_mode,
            &vec![0.0; length],
        );
        data
    }

    fn snapshot_with(data: &NlaEvalData, values: Vec<f32>) -> NlaEvalSnapshot {
        let mut snapshot = NlaEvalSnapshot::default();
        data.snapshot_ensure_channels(&mut snapshot);
        let entry = snapshot.channels[0].as_mut().expect("entry");
        entry.values = values;
        let length = entry.length();
        entry.blend_domain.set_all(length);
        entry.remap_domain.set_all(length);
        snapshot
    }

    #[test]
    fn valid_mask_bits() {
        let mut mask = NlaValidMask::new(130);
        mask.set(0, true);
        mask.set(129, true);
        assert!(mask.get(0) && mask.get(129) && !mask.get(64));
        mask.set(0, false);
        assert!(!mask.get(0));
        mask.set_all(3);
        assert!(mask.get(2) && !mask.get(129));
    }

    #[test]
    fn channel_filter_and_dedupe() {
        let mut data = NlaEvalData::new();
        data.rna_path_filter = Some(HashSet::from(["location".to_string()]));
        let key = NlaEvalChannelKey { data_id: 1, property: "location".to_string() };
        assert_eq!(
            data.channel_ensure("location", key.clone(), 3, NlaEvalChannelMixMode::Add, &[0.0; 3]),
            Some(0)
        );
        assert_eq!(
            data.channel_ensure("location", key, 3, NlaEvalChannelMixMode::Add, &[0.0; 3]),
            Some(0)
        );
        assert_eq!(
            data.channel_ensure(
                "rotation",
                NlaEvalChannelKey { data_id: 1, property: "rotation".to_string() },
                3,
                NlaEvalChannelMixMode::Add,
                &[0.0; 3],
            ),
            None
        );
        assert_eq!(data.num_channels(), 1);
    }

    #[test]
    fn blend_modes_and_domain() {
        let data = eval_data_with_channel(NlaEvalChannelMixMode::Add, 3);
        let lower = snapshot_with(&data, vec![1.0, 2.0, 3.0]);
        let mut upper = snapshot_with(&data, vec![10.0, 20.0, 30.0]);
        upper.channels[0].as_mut().expect("entry").blend_domain.set(1, false);
        let mut blended = NlaEvalSnapshot::default();
        snapshot_blend(&data, &lower, &upper, NlaStripBlendMode::Replace, 0.5, &mut blended);
        assert_eq!(blended.channels[0].as_ref().expect("entry").values, vec![5.5, 2.0, 16.5]);
        snapshot_blend(&data, &lower, &upper, NlaStripBlendMode::Add, 1.0, &mut blended);
        assert_eq!(blended.channels[0].as_ref().expect("entry").values, vec![11.0, 2.0, 33.0]);
    }

    #[test]
    fn blend_inversion_round_trip() {
        let data = eval_data_with_channel(NlaEvalChannelMixMode::Add, 2);
        let lower = snapshot_with(&data, vec![1.0, 2.0]);
        let upper = snapshot_with(&data, vec![5.0, 7.0]);
        let mut blended = NlaEvalSnapshot::default();
        snapshot_blend(&data, &lower, &upper, NlaStripBlendMode::Replace, 0.25, &mut blended);
        let mut solved_upper = snapshot_with(&data, vec![0.0, 0.0]);
        snapshot_blend_get_inverted_upper(
            &data,
            &lower,
            &blended,
            NlaStripBlendMode::Replace,
            0.25,
            &mut solved_upper,
        );
        assert_eq!(solved_upper.channels[0].as_ref().expect("entry").values, vec![5.0, 7.0]);
        let mut upper_copy = upper.clone();
        let mut solved_lower = NlaEvalSnapshot::default();
        snapshot_blend_get_inverted_lower(
            &data,
            &blended,
            &mut upper_copy,
            NlaStripBlendMode::Replace,
            0.25,
            &mut solved_lower,
        );
        assert_eq!(solved_lower.channels[0].as_ref().expect("entry").values, vec![1.0, 2.0]);
    }

    #[test]
    fn quaternion_replace_blend_normalizes() {
        let data = eval_data_with_channel(NlaEvalChannelMixMode::Quaternion, 4);
        let lower = snapshot_with(&data, vec![1.0, 0.0, 0.0, 0.0]);
        let upper = snapshot_with(&data, vec![0.0, 1.0, 0.0, 0.0]);
        let mut blended = NlaEvalSnapshot::default();
        snapshot_blend(&data, &lower, &upper, NlaStripBlendMode::Replace, 0.5, &mut blended);
        let values = &blended.channels[0].as_ref().expect("entry").values;
        let length = values.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((length - 1.0).abs() < 1e-6);
        assert!((values[0] - values[1]).abs() < 1e-6);
    }

    #[test]
    fn strip_time_conversion() {
        let mut strip = NlaStrip {
            start: 10.0,
            end: 30.0,
            actstart: 1.0,
            actend: 11.0,
            repeat: 2.0,
            scale: 1.0,
            ..NlaStrip::default()
        };
        assert_eq!(nlastrip_get_frame(&mut strip, 15.0, NlaTimeConvertMode::Eval), 6.0);
        // Second repeat wraps to the same action time.
        assert_eq!(nlastrip_get_frame(&mut strip, 25.0, NlaTimeConvertMode::Eval), 6.0);
        // Exact end with whole repeats stays at the action end.
        assert_eq!(nlastrip_get_frame(&mut strip, 30.0, NlaTimeConvertMode::Eval), 11.0);
        assert_eq!(nlastrip_get_frame(&mut strip, 6.0, NlaTimeConvertMode::Map), 15.0);
        assert_eq!(nlastrip_get_frame(&mut strip, 15.0, NlaTimeConvertMode::Unmap), 6.0);
        strip.flag |= NLASTRIP_FLAG_REVERSE;
        assert_eq!(nlastrip_get_frame(&mut strip, 15.0, NlaTimeConvertMode::Eval), 6.0);
    }
}
