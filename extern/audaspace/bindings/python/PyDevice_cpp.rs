//! Python Device: output device specs, listener state, playback and locking.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyDevice.cpp` (800 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyDevice.cpp";
pub const ORIGINAL_LINES: u32 = 800;
pub const STATUS: &str = "written-partial: CPython object glue (argument parsing, refcounting, NumPy arrays) and underlying audaspace engine object not ported; state and validation logic implemented";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum DistanceModel { Invalid=0, Inverse=1, InverseClamped=2, Linear=3,
    LinearClamped=4, Exponent=5, ExponentClamped=6 }
impl DistanceModel {
    pub fn from_i32(v: i32) -> Option<Self> {
        Some(match v { 0=>Self::Invalid,1=>Self::Inverse,2=>Self::InverseClamped,
            3=>Self::Linear,4=>Self::LinearClamped,5=>Self::Exponent,6=>Self::ExponentClamped,_=>return None })
    }
    /// Gain at `distance` given reference/maximum distance and attenuation.
    pub fn gain(self, distance: f32, reference: f32, maximum: f32, attenuation: f32) -> f32 {
        let d = distance.max(0.0); let r = reference.max(f32::EPSILON);
        match self {
            Self::Invalid => 1.0,
            Self::Inverse => r / (r + attenuation * (d - r).max(0.0)),
            Self::InverseClamped => { let d = d.clamp(r, maximum.max(r));
                r / (r + attenuation * (d - r)) }
            Self::Linear => (1.0 - attenuation * (d - r) / (maximum - r).max(f32::EPSILON)).max(0.0),
            Self::LinearClamped => { let d = d.clamp(r, maximum.max(r));
                (1.0 - attenuation * (d - r) / (maximum - r).max(f32::EPSILON)).max(0.0) }
            Self::Exponent => (d.max(r) / r).powf(-attenuation),
            Self::ExponentClamped => (d.clamp(r, maximum.max(r)) / r).powf(-attenuation),
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceArgs {
    pub device_type: Option<String>, pub name: Option<String>,
    pub rate: f64, pub channels: i32, pub format: i32, pub buffer_size: i32,
}
impl Default for DeviceArgs {
    fn default() -> Self { Self { device_type: None, name: None, rate: 48000.0,
        channels: 2, format: 0x24, buffer_size: 1024 } }
}
#[derive(Debug, Clone, PartialEq)]
pub struct PyDevice {
    args: DeviceArgs,
    volume: f32,
    pub listener_location: [f32; 3],
    pub listener_orientation: [f32; 4],
    pub listener_velocity: [f32; 3],
    pub distance_model: DistanceModel,
    pub doppler_factor: f32,
    pub speed_of_sound: f32,
    lock_count: u32,
    playing: Vec<u64>,
    next_handle: u64,
}
impl PyDevice {
    pub fn new(args: DeviceArgs) -> Result<Self, String> {
        if !(args.rate > 0.0) { return Err("rate must be > 0".into()); }
        if !(1..=8).contains(&args.channels) { return Err("channels must be in 1..=8".into()); }
        if args.buffer_size < 1 { return Err("buffer_size must be >= 1".into()); }
        Ok(Self { args, volume: 1.0, listener_location: [0.0;3],
            listener_orientation: [0.0,0.0,-1.0,0.0], listener_velocity: [0.0;3],
            distance_model: DistanceModel::InverseClamped, doppler_factor: 1.0,
            speed_of_sound: 343.3, lock_count: 0, playing: Vec::new(), next_handle: 0 })
    }
    pub fn device_type(&self) -> &str { self.args.device_type.as_deref().unwrap_or("") }
    pub fn name(&self) -> &str { self.args.name.as_deref().unwrap_or("") }
    pub fn rate(&self) -> f64 { self.args.rate }
    pub fn channels(&self) -> i32 { self.args.channels }
    pub fn format(&self) -> i32 { self.args.format }
    pub fn buffer_size(&self) -> i32 { self.args.buffer_size }
    pub fn volume(&self) -> f32 { self.volume }
    pub fn set_volume(&mut self, v: f32) { if v.is_finite() { self.volume = v.max(0.0); } }
    pub fn set_speed_of_sound(&mut self, v: f32) -> Result<(), String> {
        if !(v > 0.0) { return Err("speed_of_sound must be > 0".into()); }
        self.speed_of_sound = v; Ok(())
    }
    /// play(sound, keep=False): starts a handle; returns its id.
    pub fn play(&mut self, sound_id: u64, _keep: bool) -> Result<u64, String> {
        if sound_id == 0 { return Err("cannot play an empty sound".into()); }
        self.next_handle += 1;
        self.playing.push(self.next_handle);
        Ok(self.next_handle)
    }
    pub fn stop_all(&mut self) { self.playing.clear(); }
    pub fn playing_count(&self) -> usize { self.playing.len() }
    /// lock()/unlock() nest; the device stays locked while count > 0.
    pub fn lock(&mut self) { self.lock_count += 1; }
    pub fn unlock(&mut self) { self.lock_count = self.lock_count.saturating_sub(1); }
    pub fn is_locked(&self) -> bool { self.lock_count > 0 }
    /// Doppler pitch factor for a source moving towards/away from listener.
    pub fn doppler_pitch(&self, radial_velocity: f32) -> f32 {
        let v = radial_velocity * self.doppler_factor;
        (self.speed_of_sound / (self.speed_of_sound - v).max(1.0)).clamp(0.1, 10.0)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn device_state() {
        let mut d = PyDevice::new(DeviceArgs::default()).unwrap();
        let h = d.play(5, false).unwrap();
        assert!(h > 0 && d.playing_count() == 1);
        assert!(d.play(0, false).is_err());
        d.lock(); d.lock(); d.unlock();
        assert!(d.is_locked());
        d.stop_all(); assert_eq!(d.playing_count(), 0);
        assert!(DistanceModel::InverseClamped.gain(10.0, 1.0, 100.0, 1.0) < 0.2);
        assert_eq!(DistanceModel::LinearClamped.gain(100.0, 1.0, 100.0, 1.0), 0.0);
        assert!(d.doppler_pitch(10.0) > 1.0);
    }
}
