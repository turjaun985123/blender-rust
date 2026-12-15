//! Rust counterpart of audaspace `AUD_Device.cpp`
//! (Apache-2.0, © Jörg Müller).
//!
//! The C++ body: spec conversion helpers (`convCToSpec`/
//! `convCToDSpec`), `AUD_Device_open` with its defaulting rules
//! (invalid channels→stereo, format→float32, rate→48000, buffer
//! <128→default, null type→default device, `"read"`→offline read
//! device, otherwise a named factory), forwarding of listener/3D
//! parameters to the `IDevice`/`I3DDevice`, and the global
//! synchronizer. A null device pointer means the current device.
//! Here: an in-memory device + synchronizer with the same rules.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_Device.cpp";
pub const ORIGINAL_LINES: u32 = 321;
pub const STATUS: &str =
    "written-partial: aud::DeviceManager factories and real device backends (OpenAL/SDL/JACK/...) not ported; open/defaulting, listener state, read-device and synchronizer logic provided";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum Channels {
    #[default]
    Invalid = 0,
    Mono = 1,
    Stereo = 2,
    StereoLfe = 3,
    Surround4 = 4,
    Surround5 = 5,
    Surround51 = 6,
    Surround61 = 7,
    Surround71 = 8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum SampleFormat {
    #[default]
    Invalid = 0x00,
    U8 = 0x01,
    S16 = 0x12,
    S24 = 0x13,
    S32 = 0x14,
    Float32 = 0x24,
    Float64 = 0x28,
}

impl SampleFormat {
    pub fn bytes_per_sample(self) -> usize {
        (self as i32 & 0x0f) as usize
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

/// `AUD_Specs` / `AUD_DeviceSpecs` and their conversions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Specs {
    pub rate: f64,
    pub channels: Channels,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeviceSpecs {
    pub format: SampleFormat,
    pub specs: Specs,
}

/// `AUD_DEFAULT_BUFFER_SIZE` substituted for buffers under 128.
pub const DEFAULT_BUFFER_SIZE: i32 = 1024;
pub const MIN_BUFFER_SIZE: i32 = 128;

/// The defaulting `AUD_Device_open` applies before touching a
/// factory. Returns the effective specs and buffer size.
pub fn normalize_open(specs: DeviceSpecs, buffersize: i32) -> (DeviceSpecs, i32) {
    let mut specs = specs;
    if specs.specs.channels == Channels::Invalid {
        specs.specs.channels = Channels::Stereo;
    }
    if specs.format == SampleFormat::Invalid {
        specs.format = SampleFormat::Float32;
    }
    if specs.specs.rate == 0.0 || !specs.specs.rate.is_finite() {
        specs.specs.rate = 48000.0;
    }
    let buffersize = if buffersize < MIN_BUFFER_SIZE {
        DEFAULT_BUFFER_SIZE
    } else {
        buffersize
    };
    (specs, buffersize)
}

/// Which device `AUD_Device_open(type, ...)` asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceKind {
    /// Null type: the current/default device.
    Default,
    /// `"read"`: offline rendering device read via `AUD_Device_read`.
    Read,
    /// Empty string: default factory; other names: named factory.
    Factory(String),
}

pub fn device_kind(type_name: Option<&str>) -> DeviceKind {
    match type_name {
        None => DeviceKind::Default,
        Some("read") => DeviceKind::Read,
        Some(name) => DeviceKind::Factory(name.to_string()),
    }
}

/// One playing handle as tracked by the device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayingHandle {
    pub sound_id: u64,
    pub keep: bool,
    pub playing: bool,
}

/// In-memory device (`AUD_Device` object).
#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    kind: DeviceKind,
    specs: DeviceSpecs,
    buffersize: i32,
    name: String,
    lock_count: u32,
    handles: Vec<PlayingHandle>,
    distance_model: DistanceModel,
    doppler_factor: f32,
    speed_of_sound: f32,
    volume: f32,
    listener_location: [f32; 3],
    listener_orientation: [f32; 4],
    listener_velocity: [f32; 3],
    /// Samples queued for the read device, interleaved floats.
    read_queue: Vec<f32>,
    read_pos: usize,
}

impl Device {
    /// `AUD_Device_open`. Named factories are accepted as in-memory
    /// devices here (real backends unported, see STATUS); an
    /// explicitly empty factory name means the default factory.
    pub fn open(
        type_name: Option<&str>,
        specs: DeviceSpecs,
        buffersize: i32,
        name: Option<&str>,
    ) -> Option<Self> {
        let (specs, buffersize) = normalize_open(specs, buffersize);
        Some(Self {
            kind: device_kind(type_name),
            specs,
            buffersize,
            name: name.unwrap_or("").to_string(),
            lock_count: 0,
            handles: Vec::new(),
            distance_model: DistanceModel::InverseClamped,
            doppler_factor: 1.0,
            speed_of_sound: 343.3,
            volume: 1.0,
            listener_location: [0.0; 3],
            listener_orientation: [1.0, 0.0, 0.0, 0.0],
            listener_velocity: [0.0; 3],
            read_queue: Vec::new(),
            read_pos: 0,
        })
    }

    pub fn kind(&self) -> &DeviceKind {
        &self.kind
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn buffersize(&self) -> i32 {
        self.buffersize
    }
    pub fn channels(&self) -> Channels {
        self.specs.specs.channels
    }
    pub fn format(&self) -> SampleFormat {
        self.specs.format
    }
    pub fn rate(&self) -> f64 {
        self.specs.specs.rate
    }

    /// `AUD_Device_lock`/`unlock`: nestable; the mixing thread in
    /// C++ blocks while the count is non-zero.
    pub fn lock(&mut self) {
        self.lock_count += 1;
    }
    pub fn unlock(&mut self) {
        self.lock_count = self.lock_count.saturating_sub(1);
    }
    pub fn is_locked(&self) -> bool {
        self.lock_count > 0
    }

    /// `AUD_Device_play`: returns a handle index, or `None` where
    /// C returns null. Playing the same sound twice gives two
    /// independent handles.
    pub fn play(&mut self, sound_id: u64, keep: bool) -> Option<usize> {
        self.handles.push(PlayingHandle { sound_id, keep, playing: true });
        Some(self.handles.len() - 1)
    }

    /// `AUD_Device_stopAll`: non-kept handles are dropped, kept
    /// handles remain stopped.
    pub fn stop_all(&mut self) {
        for h in self.handles.iter_mut() {
            h.playing = false;
        }
        self.handles.retain(|h| h.keep);
    }

    pub fn handles(&self) -> &[PlayingHandle] {
        &self.handles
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
    pub fn speed_of_sound(&self) -> f32 {
        self.speed_of_sound
    }
    pub fn set_speed_of_sound(&mut self, value: f32) {
        if value.is_finite() && value > 0.0 {
            self.speed_of_sound = value;
        }
    }
    pub fn volume(&self) -> f32 {
        self.volume
    }
    pub fn set_volume(&mut self, value: f32) {
        if value.is_finite() && value >= 0.0 {
            self.volume = value;
        }
    }
    pub fn listener_location(&self) -> [f32; 3] {
        self.listener_location
    }
    pub fn set_listener_location(&mut self, value: [f32; 3]) {
        if value.iter().all(|c| c.is_finite()) {
            self.listener_location = value;
        }
    }
    pub fn listener_orientation(&self) -> [f32; 4] {
        self.listener_orientation
    }
    pub fn set_listener_orientation(&mut self, value: [f32; 4]) {
        let len2: f32 = value.iter().map(|c| c * c).sum();
        if len2.is_finite() && len2 > f32::EPSILON {
            let inv = 1.0 / len2.sqrt();
            self.listener_orientation =
                [value[0] * inv, value[1] * inv, value[2] * inv, value[3] * inv];
        }
    }
    pub fn listener_velocity(&self) -> [f32; 3] {
        self.listener_velocity
    }
    pub fn set_listener_velocity(&mut self, value: [f32; 3]) {
        if value.iter().all(|c| c.is_finite()) {
            self.listener_velocity = value;
        }
    }

    /// Queue rendered samples for the read device (the mixer's job
    /// in C++).
    pub fn queue_samples(&mut self, samples: &[f32]) {
        self.read_queue.extend_from_slice(samples);
    }

    /// `AUD_Device_read`: copy up to `buffer.len()` bytes of queued
    /// samples in the device format; returns bytes written. Only
    /// meaningful for the read device; other kinds return 0.
    pub fn read(&mut self, buffer: &mut [u8]) -> i32 {
        if self.kind != DeviceKind::Read {
            return 0;
        }
        let bytes_per = self.specs.format.bytes_per_sample().max(1);
        let mut written = 0usize;
        while written + bytes_per <= buffer.len() && self.read_pos < self.read_queue.len() {
            let sample = self.read_queue[self.read_pos].clamp(-1.0, 1.0);
            self.read_pos += 1;
            let chunk = &mut buffer[written..written + bytes_per];
            match self.specs.format {
                SampleFormat::U8 => chunk[0] = ((sample * 0.5 + 0.5) * 255.0) as u8,
                SampleFormat::S16 => {
                    chunk.copy_from_slice(&((sample * 32767.0) as i16).to_le_bytes())
                }
                SampleFormat::S32 => {
                    chunk.copy_from_slice(&((sample * 2147483647.0) as i32).to_le_bytes())
                }
                SampleFormat::Float64 => {
                    chunk.copy_from_slice(&(sample as f64).to_le_bytes())
                }
                SampleFormat::S24 => {
                    let v = (sample * 8388607.0) as i32;
                    chunk.copy_from_slice(&v.to_le_bytes()[..3]);
                }
                _ => chunk.copy_from_slice(&sample.to_le_bytes()),
            }
            written += bytes_per;
        }
        written as i32
    }
}

/// The global synchronizer (`AUD_seekSynchronizer` etc.): a clock
/// audio playback follows, with a callback fired on state changes.
#[derive(Debug, Default)]
pub struct Synchronizer {
    position: f64,
    playing: bool,
    callback: Option<Box<dyn FnMut(i32, f32)>>,
}

impl Synchronizer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn set_callback(&mut self, callback: impl FnMut(i32, f32) + 'static) {
        self.callback = Some(Box::new(callback));
    }
    fn fire(&mut self) {
        if let Some(cb) = self.callback.as_mut() {
            cb(self.playing as i32, self.position as f32);
        }
    }
    pub fn seek(&mut self, time: f64) {
        if time.is_finite() && time >= 0.0 {
            self.position = time;
            self.fire();
        }
    }
    pub fn position(&self) -> f64 {
        self.position
    }
    pub fn play(&mut self) {
        self.playing = true;
        self.fire();
    }
    pub fn stop(&mut self) {
        self.playing = false;
        self.fire();
    }
    pub fn is_playing(&self) -> bool {
        self.playing
    }
    /// Advance the clock (called by the device in C++).
    pub fn advance(&mut self, seconds: f64) {
        if self.playing && seconds.is_finite() && seconds > 0.0 {
            self.position += seconds;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invalid_specs() -> DeviceSpecs {
        DeviceSpecs {
            format: SampleFormat::Invalid,
            specs: Specs { rate: 0.0, channels: Channels::Invalid },
        }
    }

    #[test]
    fn open_applies_defaults() {
        let d = Device::open(None, invalid_specs(), 16, None).unwrap();
        assert_eq!(d.channels(), Channels::Stereo);
        assert_eq!(d.format(), SampleFormat::Float32);
        assert_eq!(d.rate(), 48000.0);
        assert_eq!(d.buffersize(), DEFAULT_BUFFER_SIZE);
        assert_eq!(d.kind(), &DeviceKind::Default);
        assert_eq!(d.name(), "");
    }

    #[test]
    fn device_kind_selection() {
        assert_eq!(device_kind(Some("read")), DeviceKind::Read);
        assert_eq!(device_kind(Some("")), DeviceKind::Factory(String::new()));
        assert_eq!(device_kind(Some("OpenAL")), DeviceKind::Factory("OpenAL".into()));
    }

    #[test]
    fn play_stop_all_and_locking() {
        let mut d = Device::open(None, invalid_specs(), 1024, None).unwrap();
        d.lock();
        d.lock();
        d.unlock();
        assert!(d.is_locked());
        d.unlock();
        assert!(!d.is_locked());
        d.play(1, false);
        d.play(2, true);
        d.stop_all();
        assert_eq!(d.handles().len(), 1);
        assert_eq!(d.handles()[0].sound_id, 2);
        assert!(!d.handles()[0].playing);
    }

    #[test]
    fn read_device_renders_queued_samples() {
        let specs = DeviceSpecs {
            format: SampleFormat::S16,
            specs: Specs { rate: 48000.0, channels: Channels::Mono },
        };
        let mut d = Device::open(Some("read"), specs, 1024, None).unwrap();
        d.queue_samples(&[0.0, 1.0, -1.0]);
        let mut buf = [0u8; 6];
        assert_eq!(d.read(&mut buf), 6);
        assert_eq!(i16::from_le_bytes([buf[0], buf[1]]), 0);
        assert_eq!(i16::from_le_bytes([buf[2], buf[3]]), 32767);
        assert_eq!(i16::from_le_bytes([buf[4], buf[5]]), -32767);
        // Non-read devices render nothing.
        let mut d2 = Device::open(None, specs, 1024, None).unwrap();
        assert_eq!(d2.read(&mut buf), 0);
    }

    #[test]
    fn synchronizer_clock_and_callback() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = events.clone();
        let mut s = Synchronizer::new();
        s.set_callback(move |playing, t| sink.borrow_mut().push((playing, t)));
        s.seek(2.0);
        s.play();
        s.advance(0.5);
        assert_eq!(s.position(), 2.5);
        s.stop();
        s.advance(1.0);
        assert_eq!(s.position(), 2.5);
        assert_eq!(*events.borrow(), vec![(0, 2.0), (1, 2.0), (0, 2.5)]);
    }
}
