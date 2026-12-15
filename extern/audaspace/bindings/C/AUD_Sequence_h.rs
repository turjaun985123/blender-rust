//! Rust counterpart of audaspace C-binding header `AUD_Sequence.h`.
//! Audaspace © Jörg Müller, Apache-2.0.
//!
//! A sequence is a sound made of timed entries (other sounds placed
//! at begin/end/skip times) — Blender's sequencer audio strips. Both
//! the sequence and each entry carry 3D-source parameters, and
//! properties can be animated per frame: `setAnimationData` writes
//! one frame's value, `setConstantRangeAnimationData` fills a frame
//! range with one value. Animated properties are identified by
//! `AUD_AnimateablePropertyType` (from `AUD_Types.h`).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Sequence.h";
pub const ORIGINAL_LINES: u32 = 338;
pub const STATUS: &str = "written";

/// `AUD_AnimateablePropertyType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum AnimateablePropertyType {
    Volume = 0,
    Panning = 1,
    Pitch = 2,
    Location = 3,
    Orientation = 4,
    TimeStretch = 5,
    PitchScale = 6,
}

impl AnimateablePropertyType {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::Volume,
            1 => Self::Panning,
            2 => Self::Pitch,
            3 => Self::Location,
            4 => Self::Orientation,
            5 => Self::TimeStretch,
            6 => Self::PitchScale,
            _ => return None,
        })
    }

    /// Floats per frame in the animation data array: scalars are 1,
    /// location is a vec3, orientation a quaternion.
    pub fn component_count(self) -> usize {
        match self {
            Self::Location => 3,
            Self::Orientation => 4,
            _ => 1,
        }
    }
}

/// `AUD_DistanceModel` (declared in `AUD_Device.h`, used here).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum DistanceModel {
    #[default]
    Invalid = 0,
    Inverse = 1,
    InverseClamped = 2,
    Linear = 3,
    LinearClamped = 4,
    Exponent = 5,
    ExponentClamped = 6,
}

/// `AUD_Specs` (rate + channel count as plain values).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs {
    pub rate: f64,
    pub channels: i32,
}

/// One frame of animation data for a property.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationKey {
    pub frame: i32,
    pub values: Vec<f32>,
    /// C `char animated`: whether this frame is keyframed (vs. held).
    pub animated: bool,
}

/// A property's animation curve: keys sorted by frame, evaluated by
/// holding the previous key (audiospace sequence data is per-frame
/// baked, so evaluation is a lookup, not interpolation — but a
/// linear mode is provided for sparse keys).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AnimationCurve {
    pub property: Option<AnimateablePropertyType>,
    pub keys: Vec<AnimationKey>,
}

impl AnimationCurve {
    pub fn new(property: AnimateablePropertyType) -> Self {
        Self { property: Some(property), keys: Vec::new() }
    }

    /// `setAnimationData`: write one frame, replacing any existing
    /// key at that frame. Data is truncated/padded to the property's
    /// component count.
    pub fn set_frame(&mut self, frame: i32, data: &[f32], animated: bool) {
        let n = self.property.map(|p| p.component_count()).unwrap_or(1);
        let mut values = vec![0.0; n];
        for (dst, src) in values.iter_mut().zip(data.iter()) {
            *dst = if src.is_finite() { *src } else { 0.0 };
        }
        match self.keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(i) => self.keys[i] = AnimationKey { frame, values, animated },
            Err(i) => self.keys.insert(i, AnimationKey { frame, values, animated }),
        }
    }

    /// `setConstantRangeAnimationData`: same value for every frame in
    /// `[frame_start, frame_end]`; reversed ranges are swapped.
    pub fn set_constant_range(&mut self, frame_start: i32, frame_end: i32, data: &[f32]) {
        let (lo, hi) = if frame_start <= frame_end {
            (frame_start, frame_end)
        } else {
            (frame_end, frame_start)
        };
        for frame in lo..=hi {
            self.set_frame(frame, data, true);
        }
    }

    /// Value at a frame: exact key, else the most recent earlier key,
    /// else the first key, else `None` (property not animated).
    pub fn value_at(&self, frame: i32) -> Option<&[f32]> {
        if self.keys.is_empty() {
            return None;
        }
        match self.keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(i) => Some(&self.keys[i].values),
            Err(0) => Some(&self.keys[0].values),
            Err(i) => Some(&self.keys[i - 1].values),
        }
    }

    /// Linearly interpolated value between surrounding keys.
    pub fn value_at_interpolated(&self, frame: f64) -> Option<Vec<f32>> {
        let first = self.keys.first()?;
        if frame <= first.frame as f64 {
            return Some(first.values.clone());
        }
        let last = self.keys.last()?;
        if frame >= last.frame as f64 {
            return Some(last.values.clone());
        }
        let i = self.keys.partition_point(|k| (k.frame as f64) <= frame);
        let (a, b) = (&self.keys[i - 1], &self.keys[i]);
        let t = ((frame - a.frame as f64) / (b.frame - a.frame) as f64) as f32;
        Some(
            a.values
                .iter()
                .zip(b.values.iter())
                .map(|(x, y)| x + t * (y - x))
                .collect(),
        )
    }
}

/// Opaque sound handle (`AUD_Sound*`); a sequence itself is a sound.
pub trait SoundRef {}

/// Entry placement: plays `sound` from `begin` to `end` seconds on
/// the sequence timeline, starting `skip` seconds into the sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntryTiming {
    pub begin: f64,
    pub end: f64,
    pub skip: f64,
}

impl EntryTiming {
    pub fn duration(&self) -> f64 {
        (self.end - self.begin).max(0.0)
    }
    /// Is the entry audible at sequence time `t`, and at what offset
    /// into its sound?
    pub fn offset_at(&self, t: f64) -> Option<f64> {
        if t >= self.begin && t < self.end {
            Some(self.skip + (t - self.begin))
        } else {
            None
        }
    }
    pub fn is_valid(&self) -> bool {
        self.begin.is_finite() && self.end.is_finite() && self.skip.is_finite()
            && self.end >= self.begin && self.skip >= 0.0
    }
}

/// The `AUD_Sequence_*` surface (sequence-level).
pub trait Sequence {
    type Sound: SoundRef;
    type Entry;

    /// `AUD_Sequence_create(fps, muted)`.
    fn create(fps: f32, muted: bool) -> Self
    where
        Self: Sized;
    /// `AUD_Sequence_add` — returns the entry handle.
    fn add(&mut self, sound: Self::Sound, timing: EntryTiming) -> Option<Self::Entry>;
    fn remove(&mut self, entry: &Self::Entry);
    fn set_animation_data(&mut self, property: AnimateablePropertyType, frame: i32, data: &[f32], animated: bool);

    fn distance_model(&self) -> DistanceModel;
    fn set_distance_model(&mut self, value: DistanceModel);
    fn doppler_factor(&self) -> f32;
    fn set_doppler_factor(&mut self, value: f32);
    fn fps(&self) -> f32;
    fn set_fps(&mut self, value: f32);
    fn muted(&self) -> bool;
    fn set_muted(&mut self, value: bool);
    fn specs(&self) -> Specs;
    fn set_specs(&mut self, value: Specs);
    fn speed_of_sound(&self) -> f32;
    fn set_speed_of_sound(&mut self, value: f32);
}

/// The `AUD_SequenceEntry_*` surface (entry-level 3D parameters).
pub trait SequenceEntry {
    type Sound: SoundRef;

    fn move_to(&mut self, timing: EntryTiming);
    fn set_animation_data(&mut self, property: AnimateablePropertyType, frame: i32, data: &[f32], animated: bool);
    fn set_constant_range_animation_data(
        &mut self,
        property: AnimateablePropertyType,
        frame_start: i32,
        frame_end: i32,
        data: &[f32],
    );

    fn attenuation(&self) -> f32;
    fn set_attenuation(&mut self, value: f32);
    fn cone_angle_inner(&self) -> f32;
    fn set_cone_angle_inner(&mut self, value: f32);
    fn cone_angle_outer(&self) -> f32;
    fn set_cone_angle_outer(&mut self, value: f32);
    fn cone_volume_outer(&self) -> f32;
    fn set_cone_volume_outer(&mut self, value: f32);
    fn distance_maximum(&self) -> f32;
    fn set_distance_maximum(&mut self, value: f32);
    fn distance_reference(&self) -> f32;
    fn set_distance_reference(&mut self, value: f32);
    fn muted(&self) -> bool;
    fn set_muted(&mut self, value: bool);
    fn relative(&self) -> bool;
    fn set_relative(&mut self, value: bool);
    fn sound(&self) -> Option<&Self::Sound>;
    fn set_sound(&mut self, value: Self::Sound);
    fn volume_maximum(&self) -> f32;
    fn set_volume_maximum(&mut self, value: f32);
    fn volume_minimum(&self) -> f32;
    fn set_volume_minimum(&mut self, value: f32);
}

/// Frame <-> seconds conversion at the sequence frame rate; fps must
/// be positive (a zero fps sequence would divide by zero in C).
pub fn frame_to_seconds(frame: i32, fps: f32) -> f64 {
    if fps > 0.0 && fps.is_finite() {
        frame as f64 / fps as f64
    } else {
        0.0
    }
}

pub fn seconds_to_frame(seconds: f64, fps: f32) -> i32 {
    if fps > 0.0 && fps.is_finite() && seconds.is_finite() {
        (seconds * fps as f64).round() as i32
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_counts() {
        assert_eq!(AnimateablePropertyType::Volume.component_count(), 1);
        assert_eq!(AnimateablePropertyType::Location.component_count(), 3);
        assert_eq!(AnimateablePropertyType::Orientation.component_count(), 4);
        assert_eq!(AnimateablePropertyType::from_i32(99), None);
    }

    #[test]
    fn curve_holds_and_interpolates() {
        let mut c = AnimationCurve::new(AnimateablePropertyType::Volume);
        c.set_frame(10, &[1.0], true);
        c.set_frame(0, &[0.0], true);
        assert_eq!(c.value_at(5), Some(&[0.0][..]));
        assert_eq!(c.value_at(99), Some(&[1.0][..]));
        assert_eq!(c.value_at_interpolated(5.0), Some(vec![0.5]));
        c.set_constant_range(20, 18, &[0.25]); // reversed range
        assert_eq!(c.value_at(19), Some(&[0.25][..]));
    }

    #[test]
    fn entry_timing_offsets() {
        let t = EntryTiming { begin: 2.0, end: 5.0, skip: 1.0 };
        assert_eq!(t.duration(), 3.0);
        assert_eq!(t.offset_at(3.0), Some(2.0));
        assert_eq!(t.offset_at(5.0), None);
        assert!(t.is_valid());
        assert!(!EntryTiming { begin: 5.0, end: 2.0, skip: 0.0 }.is_valid());
    }

    #[test]
    fn frame_conversion_round_trips() {
        assert_eq!(seconds_to_frame(frame_to_seconds(48, 24.0), 24.0), 48);
        assert_eq!(frame_to_seconds(48, 0.0), 0.0);
    }
}
