//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_speaker.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Speaker ID creation. Omissions: DNA/Main storage; the add operation
//! is modelled over a name registry with unique naming.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_speaker.hh";
pub const ORIGINAL_LINES: u32 = 19;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Debug, Default)]
pub struct Speaker { pub name: String, pub volume: f32, pub pitch: f32,
    pub attenuation: f32, pub distance_max: f32, pub distance_reference: f32 }
impl Speaker {
    pub fn new(name: &str) -> Self { Self { name: name.into(), volume: 1.0, pitch: 1.0,
        attenuation: 1.0, distance_max: 0.0, distance_reference: 1.0 } }
    /// Distance attenuation factor (inverse model, clamped by max distance).
    pub fn gain_at(&self, distance: f32) -> f32 {
        if self.distance_max > 0.0 && distance >= self.distance_max { return 0.0; }
        let d = distance.max(self.distance_reference);
        self.volume * (self.distance_reference / d).powf(self.attenuation)
    }
}
#[derive(Default)]
pub struct SpeakerRegistry { speakers: Vec<Speaker> }
impl SpeakerRegistry {
    /// BKE_speaker_add: create with a unique name, return its index.
    pub fn add(&mut self, name: &str) -> usize {
        let mut unique = name.to_string();
        let mut i = 1;
        while self.speakers.iter().any(|s| s.name == unique) {
            unique = format!("{name}.{i:03}"); i += 1;
        }
        self.speakers.push(Speaker::new(&unique));
        self.speakers.len() - 1
    }
    pub fn get(&self, index: usize) -> Option<&Speaker> { self.speakers.get(index) }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn add_unique_and_gain() {
        let mut r = SpeakerRegistry::default();
        assert_eq!(r.add("Speaker"), 0); assert_eq!(r.add("Speaker"), 1);
        assert_eq!(r.get(1).unwrap().name, "Speaker.001");
        assert!((Speaker::new("s").gain_at(2.0) - 0.5).abs() < 1e-6);
    }
}
