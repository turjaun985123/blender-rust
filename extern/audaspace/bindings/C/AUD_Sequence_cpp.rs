//! Rust counterpart of audaspace `AUD_Sequence.cpp`
//! (Apache-2.0, © Jörg Müller).
//!
//! The C++ body forwards to `aud::Sequence`/`SequenceEntry`:
//! create a sequence sound at a frame rate, add/remove entries,
//! write per-frame animation data (single frame or constant range),
//! and get/set sequence- and entry-level 3D parameters. The
//! sequence/entry state and animation evaluation are reproduced
//! here; rendering entries into a mix is the unported part.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Sequence.cpp";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str =
    "written-partial: aud::Sequence rendering/mixing of entries (SequenceReader) not ported; sequence/entry/animation state provided";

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
    pub fn component_count(self) -> usize {
        match self {
            Self::Location => 3,
            Self::Orientation => 4,
            _ => 1,
        }
    }
    fn index(self) -> usize {
        self as usize
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs {
    pub rate: f64,
    pub channels: i32,
}

impl Default for Specs {
    fn default() -> Self {
        Self { rate: 48000.0, channels: 2 }
    }
}

/// Per-property animation data: frame -> values, kept sorted.
#[derive(Debug, Clone, Default, PartialEq)]
struct AnimationData {
    curves: [Vec<(i32, Vec<f32>)>; 7],
}

impl AnimationData {
    fn set(&mut self, property: AnimateablePropertyType, frame: i32, data: &[f32]) {
        let n = property.component_count();
        let mut values = vec![0.0; n];
        for (dst, src) in values.iter_mut().zip(data.iter()) {
            *dst = if src.is_finite() { *src } else { 0.0 };
        }
        let curve = &mut self.curves[property.index()];
        match curve.binary_search_by_key(&frame, |(f, _)| *f) {
            Ok(i) => curve[i].1 = values,
            Err(i) => curve.insert(i, (frame, values)),
        }
    }

    fn set_constant_range(
        &mut self,
        property: AnimateablePropertyType,
        frame_start: i32,
        frame_end: i32,
        data: &[f32],
    ) {
        let (lo, hi) = if frame_start <= frame_end {
            (frame_start, frame_end)
        } else {
            (frame_end, frame_start)
        };
        for frame in lo..=hi {
            self.set(property, frame, data);
        }
    }

    /// Held value at a frame (baked per-frame data in audaspace).
    fn value_at(&self, property: AnimateablePropertyType, frame: i32) -> Option<&[f32]> {
        let curve = &self.curves[property.index()];
        if curve.is_empty() {
            return None;
        }
        match curve.binary_search_by_key(&frame, |(f, _)| *f) {
            Ok(i) => Some(&curve[i].1),
            Err(0) => Some(&curve[0].1),
            Err(i) => Some(&curve[i - 1].1),
        }
    }
}

/// 3D parameters shared by sequence entries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntryParams {
    pub attenuation: f32,
    pub cone_angle_inner: f32,
    pub cone_angle_outer: f32,
    pub cone_volume_outer: f32,
    pub distance_maximum: f32,
    pub distance_reference: f32,
    pub muted: bool,
    pub relative: bool,
    pub volume_maximum: f32,
    pub volume_minimum: f32,
}

impl Default for EntryParams {
    fn default() -> Self {
        Self {
            attenuation: 1.0,
            cone_angle_inner: 360.0,
            cone_angle_outer: 360.0,
            cone_volume_outer: 0.0,
            distance_maximum: f32::MAX,
            distance_reference: 1.0,
            muted: false,
            relative: false,
            volume_maximum: 1.0,
            volume_minimum: 0.0,
        }
    }
}

/// One entry: a sound placed on the timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceEntry {
    pub sound_id: u64,
    pub begin: f64,
    pub end: f64,
    pub skip: f64,
    pub params: EntryParams,
    animation: AnimationData,
}

impl SequenceEntry {
    /// `AUD_SequenceEntry_move`.
    pub fn move_to(&mut self, begin: f64, end: f64, skip: f64) {
        if begin.is_finite() && end.is_finite() && skip.is_finite() {
            self.begin = begin;
            self.end = end.max(begin);
            self.skip = skip.max(0.0);
        }
    }

    pub fn set_animation_data(
        &mut self,
        property: AnimateablePropertyType,
        frame: i32,
        data: &[f32],
        _animated: bool,
    ) {
        self.animation.set(property, frame, data);
    }

    pub fn set_constant_range_animation_data(
        &mut self,
        property: AnimateablePropertyType,
        frame_start: i32,
        frame_end: i32,
        data: &[f32],
    ) {
        self.animation.set_constant_range(property, frame_start, frame_end, data);
    }

    pub fn animation_value(&self, property: AnimateablePropertyType, frame: i32) -> Option<&[f32]> {
        self.animation.value_at(property, frame)
    }

    /// Offset into the entry's sound at sequence time `t`, if audible.
    pub fn offset_at(&self, t: f64) -> Option<f64> {
        if !self.params.muted && t >= self.begin && t < self.end {
            Some(self.skip + (t - self.begin))
        } else {
            None
        }
    }

    /// Animated volume at a frame, clamped to [minimum, maximum];
    /// falls back to maximum (unity by default) when unanimated.
    pub fn volume_at_frame(&self, frame: i32) -> f32 {
        let raw = self
            .animation_value(AnimateablePropertyType::Volume, frame)
            .map(|v| v[0])
            .unwrap_or(self.params.volume_maximum);
        let hi = self.params.volume_maximum.max(self.params.volume_minimum);
        raw.clamp(self.params.volume_minimum, hi)
    }
}

/// The sequence sound (`AUD_Sequence_create` result).
#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    fps: f32,
    muted: bool,
    entries: Vec<SequenceEntry>,
    animation: AnimationData,
    distance_model: DistanceModel,
    doppler_factor: f32,
    specs: Specs,
    speed_of_sound: f32,
}

impl Sequence {
    /// `AUD_Sequence_create(fps, muted)`. Non-positive fps falls
    /// back to 24 (Blender's default) instead of dividing by zero.
    pub fn create(fps: f32, muted: bool) -> Self {
        Self {
            fps: if fps.is_finite() && fps > 0.0 { fps } else { 24.0 },
            muted,
            entries: Vec::new(),
            animation: AnimationData::default(),
            distance_model: DistanceModel::InverseClamped,
            doppler_factor: 1.0,
            specs: Specs::default(),
            speed_of_sound: 343.3,
        }
    }

    /// `AUD_Sequence_add` — returns the entry index (the C entry
    /// pointer), or `None` for an invalid placement.
    pub fn add(&mut self, sound_id: u64, begin: f64, end: f64, skip: f64) -> Option<usize> {
        if !begin.is_finite() || !end.is_finite() || !skip.is_finite() || end < begin || skip < 0.0
        {
            return None;
        }
        self.entries.push(SequenceEntry {
            sound_id,
            begin,
            end,
            skip,
            params: EntryParams::default(),
            animation: AnimationData::default(),
        });
        Some(self.entries.len() - 1)
    }

    /// `AUD_Sequence_remove` by entry index.
    pub fn remove(&mut self, entry: usize) {
        if entry < self.entries.len() {
            self.entries.remove(entry);
        }
    }

    pub fn entries(&self) -> &[SequenceEntry] {
        &self.entries
    }
    pub fn entry_mut(&mut self, entry: usize) -> Option<&mut SequenceEntry> {
        self.entries.get_mut(entry)
    }

    /// Entries audible at sequence time `t`, with sound offsets.
    /// A muted sequence has none.
    pub fn audible_at(&self, t: f64) -> Vec<(usize, f64)> {
        if self.muted {
            return Vec::new();
        }
        self.entries
            .iter()
            .enumerate()
            .filter_map(|(i, e)| e.offset_at(t).map(|off| (i, off)))
            .collect()
    }

    /// Sequence length: the latest entry end (0 when empty).
    pub fn length(&self) -> f64 {
        self.entries.iter().map(|e| e.end).fold(0.0, f64::max)
    }

    pub fn set_animation_data(
        &mut self,
        property: AnimateablePropertyType,
        frame: i32,
        data: &[f32],
        _animated: bool,
    ) {
        self.animation.set(property, frame, data);
    }

    pub fn animation_value(&self, property: AnimateablePropertyType, frame: i32) -> Option<&[f32]> {
        self.animation.value_at(property, frame)
    }

    pub fn frame_at(&self, seconds: f64) -> i32 {
        (seconds * self.fps as f64).round() as i32
    }
    pub fn seconds_at_frame(&self, frame: i32) -> f64 {
        frame as f64 / self.fps as f64
    }

    pub fn distance_model(&self) -> DistanceModel {
        self.distance_model
    }
    pub fn set_distance_model(&mut self, value: DistanceModel) {
        self.distance_model = value;
    }
    pub fn doppler_factor(&self) -> f32 {
        self.doppler_factor
    }
    pub fn set_doppler_factor(&mut self, value: f32) {
        if value.is_finite() && value >= 0.0 {
            self.doppler_factor = value;
        }
    }
    pub fn fps(&self) -> f32 {
        self.fps
    }
    pub fn set_fps(&mut self, value: f32) {
        if value.is_finite() && value > 0.0 {
            self.fps = value;
        }
    }
    pub fn muted(&self) -> bool {
        self.muted
    }
    pub fn set_muted(&mut self, value: bool) {
        self.muted = value;
    }
    pub fn specs(&self) -> Specs {
        self.specs
    }
    pub fn set_specs(&mut self, value: Specs) {
        if value.rate > 0.0 && value.channels > 0 {
            self.specs = value;
        }
    }
    pub fn speed_of_sound(&self) -> f32 {
        self.speed_of_sound
    }
    pub fn set_speed_of_sound(&mut self, value: f32) {
        if value.is_finite() && value > 0.0 {
            self.speed_of_sound = value;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_remove_and_audibility() {
        let mut s = Sequence::create(24.0, false);
        let a = s.add(1, 0.0, 2.0, 0.5).unwrap();
        let _b = s.add(2, 1.0, 3.0, 0.0).unwrap();
        assert!(s.add(3, 5.0, 4.0, 0.0).is_none()); // end < begin
        assert_eq!(s.length(), 3.0);
        assert_eq!(s.audible_at(1.5), vec![(0, 2.0), (1, 0.5)]);
        s.remove(a);
        assert_eq!(s.entries().len(), 1);
        s.set_muted(true);
        assert!(s.audible_at(1.5).is_empty());
    }

    #[test]
    fn entry_animation_and_volume_clamp() {
        let mut s = Sequence::create(25.0, false);
        let i = s.add(1, 0.0, 4.0, 0.0).unwrap();
        let e = s.entry_mut(i).unwrap();
        e.set_animation_data(AnimateablePropertyType::Volume, 0, &[0.0], true);
        e.set_constant_range_animation_data(AnimateablePropertyType::Volume, 25, 50, &[2.0]);
        assert_eq!(e.volume_at_frame(0), 0.0);
        assert_eq!(e.volume_at_frame(30), 1.0); // clamped to maximum
        e.params.volume_maximum = 3.0;
        assert_eq!(e.volume_at_frame(30), 2.0);
        e.set_animation_data(AnimateablePropertyType::Location, 0, &[1.0, 2.0], true);
        assert_eq!(
            e.animation_value(AnimateablePropertyType::Location, 0),
            Some(&[1.0, 2.0, 0.0][..])
        );
    }

    #[test]
    fn fps_guards_and_conversion() {
        let mut s = Sequence::create(0.0, false);
        assert_eq!(s.fps(), 24.0);
        s.set_fps(-1.0);
        assert_eq!(s.fps(), 24.0);
        assert_eq!(s.frame_at(2.0), 48);
        assert_eq!(s.seconds_at_frame(48), 2.0);
    }

    #[test]
    fn entry_move_clamps() {
        let mut s = Sequence::create(24.0, false);
        let i = s.add(1, 0.0, 1.0, 0.0).unwrap();
        s.entry_mut(i).unwrap().move_to(2.0, 1.0, -5.0);
        let e = &s.entries()[i];
        assert_eq!((e.begin, e.end, e.skip), (2.0, 2.0, 0.0));
    }
}
