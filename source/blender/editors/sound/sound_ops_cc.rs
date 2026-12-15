// Sound operators: open (mono), animation-flag update/bake, mixdown job
// planning with container/codec/format rules, pack/unpack.
pub const ORIGINAL_PATH: &str = "source/blender/editors/sound/sound_ops.cc";
pub const ORIGINAL_LINES: u32 = 1046;
pub const STATUS: &str = "written-partial: Audaspace decode/mixdown, DNA bSound/Scene access, file selector, WM jobs, packfile IO";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub register: bool, pub undo: bool }
const fn op(idname: &'static str, name: &'static str, description: &'static str, undo: bool) -> OperatorDef {
    OperatorDef { idname, name, description, register: true, undo }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("SOUND_OT_open", "Open Sound", "Load a sound file", true),
    op("SOUND_OT_open_mono", "Open Sound Mono", "Load a sound file as mono", true),
    op("SOUND_OT_mixdown", "Mixdown", "Mix the scene's audio to a sound file", false),
    op("SOUND_OT_pack", "Pack Sound", "Pack the sound into the current blend file", true),
    op("SOUND_OT_unpack", "Unpack Sound", "Unpack the sound to the samples filename", true),
    op("SOUND_OT_update_animation_flags", "Update Animation", "Update animation flags", false),
    op("SOUND_OT_bake_animation", "Update Animation Cache", "Update the audio animation cache", false),
];
pub const SND_EXT_SOUND: &[&str] = &[".ac3", ".flac", ".mkv", ".mp2", ".mp3", ".ogg", ".wav", ".aac"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Container { Aac, Ac3, #[default] Flac, Matroska, Mp2, Mp3, Ogg, Wav }
impl Container {
    pub fn identifier(&self) -> &'static str {
        match self { Container::Aac => "AAC", Container::Ac3 => "AC3",
            Container::Flac => "FLAC", Container::Matroska => "MATROSKA",
            Container::Mp2 => "MP2", Container::Mp3 => "MP3",
            Container::Ogg => "OGG", Container::Wav => "WAV" }
    }
    pub fn label(&self) -> &'static str {
        match self { Container::Matroska => "MKV", c => c.identifier() }
    }
    pub fn requires_ffmpeg(&self) -> bool {
        matches!(self, Container::Aac | Container::Ac3 | Container::Matroska
            | Container::Mp2 | Container::Mp3)
    }
}
pub const CONTAINER_ITEMS: &[Container] = &[Container::Aac, Container::Ac3, Container::Flac,
    Container::Matroska, Container::Mp2, Container::Mp3, Container::Ogg, Container::Wav];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Codec { Aac, Ac3, #[default] Flac, Mp2, Mp3, Opus, Pcm, Vorbis }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SampleFormat { U8, #[default] S16, S24, S32, Float32 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Channels { Mono, #[default] Stereo, Surround51, Surround71 }
impl Channels { pub fn count(&self) -> u32 {
    match self { Channels::Mono => 1, Channels::Stereo => 2,
        Channels::Surround51 => 6, Channels::Surround71 => 8 } } }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SoundData {
    pub name: String, pub filepath: String, pub cache: bool, pub mono: bool,
    pub packed: bool, pub exists: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SoundOpenState { pub sounds: Vec<SoundData>, pub active: Option<usize> }
pub fn sound_open_exec(state: &mut SoundOpenState, filepath: &str, cache: bool,
                       mono: bool, file_exists: bool) -> OpStatus {
    if filepath.is_empty() || !file_exists { return OpStatus::Cancelled; }
    let name = filepath.rsplit('/').next().unwrap_or(filepath).to_string();
    state.sounds.push(SoundData { name, filepath: filepath.to_string(), cache, mono,
        packed: false, exists: true });
    state.active = Some(state.sounds.len() - 1);
    OpStatus::Finished
}
pub fn sound_open_invoke(state: &mut SoundOpenState, filepath: Option<&str>, cache: bool,
                         mono: bool, file_exists: bool) -> OpStatus {
    match filepath {
        Some(path) => sound_open_exec(state, path, cache, mono, file_exists),
        None => OpStatus::RunningModal, // file selector would open
    }
}
pub fn sound_open_mono_exec(state: &mut SoundOpenState, filepath: &str, cache: bool,
                            file_exists: bool) -> OpStatus {
    sound_open_exec(state, filepath, cache, true, file_exists)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StripAnim { pub has_sound: bool, pub animation_flag: bool }
pub fn sound_update_animation_flags_fn(strip: &mut StripAnim) -> bool {
    let new = strip.has_sound;
    let changed = strip.animation_flag != new;
    strip.animation_flag = new; changed
}
pub fn sound_update_animation_flags(strips: &mut [StripAnim]) -> usize {
    let mut n = 0;
    for s in strips.iter_mut() {
        if sound_update_animation_flags_fn(s) { n += 1; }
    }
    n
}
pub fn sound_update_animation_flags_exec(strips: &mut [StripAnim]) -> OpStatus {
    sound_update_animation_flags(strips); OpStatus::Finished
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnimationCache { pub baked_frames: Vec<i32>, pub valid: bool }
pub fn sound_bake_animation_exec(cache: &mut AnimationCache, start: i32, end: i32,
                                 has_audio_animation: bool) -> OpStatus {
    if !has_audio_animation || end < start { return OpStatus::Cancelled; }
    cache.baked_frames = (start..=end).collect();
    cache.valid = true;
    OpStatus::Finished
}

#[derive(Clone, Debug, PartialEq)]
pub struct MixdownProps {
    pub filepath: String, pub accuracy: i32, pub container: Container,
    pub codec: Codec, pub channels: Channels, pub format: SampleFormat,
    pub mixrate: i32, pub bitrate_kbps: i32, pub split_channels: bool,
}
impl Default for MixdownProps {
    fn default() -> Self { Self { filepath: String::new(), accuracy: 1024,
        container: Container::Flac, codec: Codec::Flac, channels: Channels::Stereo,
        format: SampleFormat::S16, mixrate: 48000, bitrate_kbps: 192,
        split_channels: false } }
}
impl MixdownProps {
    pub fn clamped(&self) -> Self {
        let mut p = self.clone();
        p.accuracy = p.accuracy.clamp(1, 16_777_216);
        p.mixrate = p.mixrate.clamp(8000, 192000);
        p.bitrate_kbps = p.bitrate_kbps.clamp(32, 512);
        p
    }
    pub fn bitrate(&self) -> i32 { self.bitrate_kbps * 1000 }
}
/// Container-driven codec/format defaults from the mixdown draw callback.
pub fn mixdown_draw_defaults(container: Container, codec: Codec, with_sndfile: bool)
                             -> (Codec, SampleFormat, bool, bool) {
    // Returns (codec, format, codec_visible, format_visible).
    match container {
        Container::Aac => (Codec::Aac, SampleFormat::Float32, true, false),
        Container::Ac3 => (Codec::Ac3, SampleFormat::Float32, true, false),
        Container::Flac => (Codec::Flac,
            if with_sndfile { SampleFormat::S16 } else { SampleFormat::S16 },
            true, with_sndfile),
        Container::Mp3 => (Codec::Mp3, SampleFormat::S16, true, true),
        Container::Ogg => (match codec { Codec::Flac | Codec::Opus | Codec::Vorbis => codec,
            _ => Codec::Vorbis }, SampleFormat::S16, true, false),
        Container::Wav => (Codec::Pcm, SampleFormat::S16, true, true),
        Container::Matroska => (codec, match codec {
            Codec::Mp3 | Codec::Pcm => SampleFormat::S16,
            _ => SampleFormat::Float32 }, true, matches!(codec, Codec::Mp3 | Codec::Pcm)),
        Container::Mp2 => (Codec::Mp2, SampleFormat::S16, true, false),
    }
}
pub fn sound_mixdown_draw_check_prop(prop_id: &str) -> bool {
    !matches!(prop_id, "filepath" | "directory" | "filename")
}
fn extension_of(path: &str) -> Option<String> {
    path.rsplit('/').next()?.rsplit_once('.').map(|(_, e)| format!(".{}", e.to_lowercase()))
}
/// Force the filepath extension to match the container (check callback).
pub fn sound_mixdown_check(filepath: &str, container: Container) -> Option<String> {
    let ext = SND_EXT_SOUND.iter()
        .find(|e| e[1..].eq_ignore_ascii_case(container.identifier()))?;
    match extension_of(filepath) {
        Some(cur) if SND_EXT_SOUND.contains(&cur.as_str()) => {
            Some(format!("{}{}", &filepath[..filepath.len() - cur.len()], ext))
        }
        _ => Some(format!("{filepath}{ext}")),
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MixdownJob {
    pub props: MixdownProps, pub start_frame: i32, pub end_frame: i32,
    pub fps: f64, pub progress: f32, pub succeeded: bool, pub error: Option<String>,
    pub interface_locked: bool,
}
impl MixdownJob {
    pub fn start_sample(&self) -> f64 {
        self.start_frame as f64 * self.props.mixrate as f64 / self.fps
    }
    pub fn sample_count(&self) -> f64 {
        (self.end_frame - self.start_frame + 1) as f64 * self.props.mixrate as f64 / self.fps
    }
}
pub fn sound_mixdown_progress(job: &mut MixdownJob, progress: f32) -> bool {
    job.progress = progress.clamp(0.0, 1.0);
    job.progress < 1.0
}
pub fn sound_mixdown_startjob(job: &mut MixdownJob, render_ok: bool) {
    job.succeeded = render_ok && job.end_frame >= job.start_frame && job.fps > 0.0;
    if !job.succeeded { job.error = Some("Audio mixdown failed".to_string()); }
    job.progress = 1.0;
}
pub fn sound_mixdown_endjob(job: &mut MixdownJob) -> Option<String> {
    job.interface_locked = false;
    if job.succeeded { None } else { job.error.clone() }
}
pub fn sound_mixdown_exec(props: &MixdownProps, with_audaspace: bool, bake_ok: bool,
                          start: i32, end: i32, fps: f64, lock_interface: bool)
                          -> (OpStatus, Option<MixdownJob>) {
    if !with_audaspace { return (OpStatus::Finished, None); }
    if props.filepath.is_empty() || !bake_ok { return (OpStatus::Cancelled, None); }
    let job = MixdownJob { props: props.clamped(), start_frame: start, end_frame: end,
        fps, progress: 0.0, succeeded: false, error: None,
        interface_locked: lock_interface };
    (OpStatus::Finished, Some(job))
}
pub fn sound_mixdown_invoke(props: &MixdownProps, filepath_is_set: bool) -> OpStatus {
    if filepath_is_set && !props.filepath.is_empty() { OpStatus::Finished }
    else { OpStatus::RunningModal }
}

pub fn sound_poll(has_sound: bool) -> bool { has_sound }
pub fn sound_pack_exec(sound: Option<&mut SoundData>) -> OpStatus {
    match sound { Some(s) => { s.packed = true; OpStatus::Finished } None => OpStatus::Cancelled }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnpackMethod { #[default] UseLocal, WriteLocal, UseOriginal, WriteOriginal }
pub fn sound_unpack_exec(sound: Option<&mut SoundData>, _method: UnpackMethod,
                         write_ok: bool) -> OpStatus {
    match sound {
        Some(s) if s.packed && write_ok => { s.packed = false; OpStatus::Finished }
        _ => OpStatus::Cancelled,
    }
}
pub fn sound_unpack_invoke(has_sound: bool) -> OpStatus {
    if has_sound { OpStatus::RunningModal } else { OpStatus::Cancelled }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn open_and_pack() {
        let mut s = SoundOpenState::default();
        assert_eq!(sound_open_invoke(&mut s, None, false, false, true), OpStatus::RunningModal);
        assert_eq!(sound_open_mono_exec(&mut s, "/tmp/a.wav", true, true), OpStatus::Finished);
        assert!(s.sounds[0].mono && s.sounds[0].cache);
        assert_eq!(sound_pack_exec(s.sounds.get_mut(0)), OpStatus::Finished);
        assert!(s.sounds[0].packed);
        assert_eq!(sound_unpack_exec(s.sounds.get_mut(0), UnpackMethod::UseLocal, true),
            OpStatus::Finished);
    }
    #[test] fn mixdown_defaults_and_extension() {
        let p = MixdownProps::default();
        assert_eq!((p.accuracy, p.mixrate, p.bitrate()), (1024, 48000, 192000));
        assert_eq!(mixdown_draw_defaults(Container::Mp3, Codec::Flac, false).0, Codec::Mp3);
        assert_eq!(sound_mixdown_check("out.wav", Container::Flac).as_deref(), Some("out.flac"));
        assert_eq!(sound_mixdown_check("out", Container::Ogg).as_deref(), Some("out.ogg"));
        assert_eq!(sound_mixdown_check("out.wav", Container::Matroska), None);
        let (st, job) = sound_mixdown_exec(&MixdownProps { filepath: "o.flac".into(), ..p },
            true, true, 1, 25, 25.0, true);
        assert_eq!(st, OpStatus::Finished);
        assert_eq!(job.unwrap().sample_count(), 48000.0);
    }
    #[test] fn flags_and_table() {
        let mut strips = [StripAnim { has_sound: true, animation_flag: false },
                          StripAnim::default()];
        assert_eq!(sound_update_animation_flags(&mut strips), 1);
        assert!(strips[0].animation_flag);
        assert_eq!(OPERATORS.len(), 7);
        assert_eq!(SND_EXT_SOUND.len(), 8);
    }
}
