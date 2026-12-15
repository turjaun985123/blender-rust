//! Bridge between C++ sound references and Python Sound objects.
//!
//! Third-party license: Apache-2.0 (Audaspace, Copyright Jörg Müller and contributors); reimplemented in Rust, no verbatim C/C++ copied.
//! Original: `extern/audaspace/bindings/python/PyAPI.h` (45 lines).

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/python/PyAPI.h";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

pub const FUNCTION_NAMES: [&str; 3] = ["PyInit_aud", "AUD_getPythonSound", "AUD_getSoundFromPython"];
/// Registry standing in for the CPython object identity map: each live Python
/// Sound object wraps one sound reference id.
#[derive(Debug, Default)]
pub struct PythonSoundBridge {
    next_object: u64,
    objects: std::collections::BTreeMap<u64, u64>, // python object id -> sound id
}
impl PythonSoundBridge {
    /// `AUD_getPythonSound`: wrap a sound reference in a new Python object.
    /// A null sound yields no object (None / error in the original).
    pub fn get_python_sound(&mut self, sound_id: u64) -> Option<u64> {
        if sound_id == 0 { return None; }
        self.next_object += 1;
        self.objects.insert(self.next_object, sound_id);
        Some(self.next_object)
    }
    /// `AUD_getSoundFromPython`: unwrap, failing for foreign objects.
    pub fn get_sound_from_python(&self, object_id: u64) -> Option<u64> {
        self.objects.get(&object_id).copied()
    }
    pub fn release(&mut self, object_id: u64) -> bool { self.objects.remove(&object_id).is_some() }
    pub fn live_objects(&self) -> usize { self.objects.len() }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() {
        let mut b = PythonSoundBridge::default();
        assert!(b.get_python_sound(0).is_none());
        let obj = b.get_python_sound(42).unwrap();
        assert_eq!(b.get_sound_from_python(obj), Some(42));
        assert!(b.release(obj));
        assert_eq!(b.get_sound_from_python(obj), None);
    }
}
