//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_sound_types.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Audaspace shared-pointer type aliases (opaque when Audaspace is off)
//! and the NLA strip runtime speaker handle.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_sound_types.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";


use std::sync::Arc;
/// Opaque Audaspace objects; identity is all callers need here.
#[derive(Clone, Debug, Default)]
pub struct AudObject { pub id: u64, pub name: String }
pub type AudDevice = Arc<AudObject>;
pub type AudHandle = Arc<AudObject>;
pub type AudSequence = Arc<AudObject>;
pub type AudSound = Arc<AudObject>;
pub type AudSequenceEntry = Arc<AudObject>;
pub fn aud_object(id: u64, name: &str) -> AudObject { AudObject { id, name: name.into() } }
#[derive(Clone, Default)]
pub struct NlaStripRuntime { pub speaker_handle: Option<AudSequenceEntry> }
impl NlaStripRuntime {
    pub fn has_speaker(&self) -> bool { self.speaker_handle.is_some() }
    pub fn clear(&mut self) { self.speaker_handle = None; }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn runtime_handle() {
        let mut r = NlaStripRuntime::default();
        assert!(!r.has_speaker());
        r.speaker_handle = Some(Arc::new(aud_object(1, "spk")));
        assert!(r.has_speaker());
        r.clear(); assert!(!r.has_speaker());
    }
}
