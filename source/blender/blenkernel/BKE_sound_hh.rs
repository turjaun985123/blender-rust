//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_sound.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Sound system/scene/strip API surface. Omissions: Audaspace device,
//! sequencer and JACK internals; channel specs, waveform and scene
//! state logic are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_sound.hh";
pub const ORIGINAL_LINES: u32 = 398;
pub const STATUS: &str = "written-partial";


pub const SOUND_WAVE_SAMPLES_PER_SECOND: i32 = 250;
pub const SOUND_ANIMATION_FRAMES_AHEAD: i32 = 3;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i32)]
pub enum SoundChannels {
    #[default] Invalid = 0, Mono = 1, Stereo = 2, StereoLfe = 3, Surround4 = 4,
    Surround5 = 5, Surround51 = 6, Surround61 = 7, Surround71 = 8,
}
impl SoundChannels {
    pub fn count(self) -> i32 { self as i32 }
    pub fn from_count(n: i32) -> Self {
        match n { 1=>Self::Mono,2=>Self::Stereo,3=>Self::StereoLfe,4=>Self::Surround4,
            5=>Self::Surround5,6=>Self::Surround51,7=>Self::Surround61,8=>Self::Surround71,
            _=>Self::Invalid }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SoundSpecs { pub channels: SoundChannels, pub samplerate: i32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct SoundInfo { pub specs: SoundSpecs, pub length: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct SoundStreamInfo { pub duration: f64, pub start: f64 }
#[derive(Clone, Debug, Default)]
pub struct BSound {
    pub filepath: String, pub stream_index: i16, pub info: Option<SoundInfo>,
    pub waveform: Vec<f32>, pub waveform_loading: bool, pub packed: bool,
}
impl BSound {
    pub fn new_file(filepath: &str, stream_index: i16) -> Self {
        Self { filepath: filepath.into(), stream_index, ..Default::default() }
    }
    pub fn length(&self) -> f32 { self.info.map(|i| i.length).unwrap_or(0.0) }
    /// Downsample absolute peaks to SOUND_WAVE_SAMPLES_PER_SECOND.
    pub fn read_waveform(&mut self, samples: &[f32], samplerate: i32) {
        self.waveform.clear();
        if samplerate <= 0 { return; }
        let per = (samplerate / SOUND_WAVE_SAMPLES_PER_SECOND).max(1) as usize;
        for chunk in samples.chunks(per) {
            self.waveform.push(chunk.iter().fold(0.0f32, |m, s| m.max(s.abs())));
        }
    }
    pub fn start_waveform_loading(&mut self) -> bool {
        if self.waveform_loading { false } else { self.waveform_loading = true; true }
    }
    pub fn clear_waveform_loading_tag(&mut self) { self.waveform_loading = false; }
}
#[derive(Clone, Debug, Default)]
pub struct SceneSound {
    pub strip_name: String, pub muted: bool, pub volume: f32,
    pub start_frame: i32, pub end_frame: i32,
}
#[derive(Clone, Debug)]
pub struct SceneAudio {
    pub muted: bool, pub volume: f32, pub fps: f32, pub playing: bool,
    pub current_frame: i32, pub sounds: Vec<SceneSound>, pub device: Option<String>,
}
impl Default for SceneAudio {
    fn default() -> Self { Self { muted: false, volume: 1.0, fps: 24.0, playing: false,
        current_frame: 0, sounds: Vec::new(), device: None } }
}
impl SceneAudio {
    pub fn add_scene_sound(&mut self, s: SceneSound) -> usize { self.sounds.push(s); self.sounds.len() - 1 }
    pub fn remove_scene_sound(&mut self, handle: usize) {
        if handle < self.sounds.len() { self.sounds.remove(handle); }
    }
    pub fn mute_scene_sound(&mut self, handle: usize, mute: bool) {
        if let Some(s) = self.sounds.get_mut(handle) { s.muted = mute; }
    }
    pub fn set_volume(&mut self, volume: f32) { self.volume = volume.clamp(0.0, 1.0); }
    pub fn play(&mut self) { self.playing = true; }
    pub fn stop(&mut self) { self.playing = false; }
    pub fn seek(&mut self, frame: i32) { self.current_frame = frame; }
    /// Seconds corresponding to the current frame (sync position).
    pub fn sync_time(&self) -> f64 {
        if self.fps > 0.0 { self.current_frame as f64 / self.fps as f64 } else { 0.0 }
    }
    pub fn audible_at(&self, frame: i32) -> usize {
        if self.muted { return 0; }
        self.sounds.iter().filter(|s| !s.muted && frame >= s.start_frame && frame < s.end_frame).count()
    }
}
pub type SoundJackSyncCallback = fn(mode: i32, time: f64);
#[derive(Default)]
pub struct SoundSystem { pub initialized: bool, pub forced_device: Option<String>,
    pub jack_callback: Option<SoundJackSyncCallback>, pub locked: bool }
impl SoundSystem {
    pub fn init_once(&mut self) { self.initialized = true; }
    pub fn exit_once(&mut self) { self.initialized = false; self.locked = false; }
    pub fn force_device(&mut self, device: &str) { self.forced_device = Some(device.into()); }
    pub fn lock(&mut self) { self.locked = true; }
    pub fn unlock(&mut self) { self.locked = false; }
    pub fn jack_scene_update(&self, mode: i32, time: f64) {
        if let Some(cb) = self.jack_callback { cb(mode, time); }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn waveform_and_scene() {
        let mut s = BSound::new_file("a.wav", 0);
        s.read_waveform(&vec![0.5f32; 2500], 2500);
        assert_eq!(s.waveform.len(), 250);
        let mut scene = SceneAudio::default();
        let h = scene.add_scene_sound(SceneSound { strip_name: "s".into(), volume: 1.0,
            start_frame: 0, end_frame: 24, muted: false });
        assert_eq!(scene.audible_at(10), 1);
        scene.mute_scene_sound(h, true);
        assert_eq!(scene.audible_at(10), 0);
        assert_eq!(SoundChannels::from_count(6), SoundChannels::Surround51);
    }
}
