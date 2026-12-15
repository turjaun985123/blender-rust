//! Rust counterpart of audaspace `AUD_DynamicMusic.cpp`
//! (Apache-2.0, © Jörg Müller).
//!
//! The C++ body forwards to `aud::DynamicMusic`, wrapping each call
//! in try/catch and returning 0/-1 on exception. The state machine
//! forwarded to is reproduced here: scenes, pairwise transitions,
//! cross-fade timing, transport and volume. Sound identity is an
//! opaque id; actual mixing on a device is the unported part.

pub const ORIGINAL_PATH: &str = "extern/audaspace/bindings/C/AUD_DynamicMusic.cpp";
pub const ORIGINAL_LINES: u32 = 144;
pub const STATUS: &str =
    "written-partial: aud::DynamicMusic device mixing/cross-fade rendering not ported; scene/transition state machine provided";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Status {
    Invalid = 0,
    Playing = 1,
    Paused = 2,
    Stopped = 3,
}

/// What a scene switch will do, decided by
/// [`DynamicMusic::plan_switch`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SwitchPlan {
    /// No such scene.
    Invalid,
    /// Already on that scene; nothing to do.
    AlreadyThere,
    /// Play this transition sound, then start the scene.
    Transition { sound_id: u64 },
    /// Cross-fade over this many seconds (0 = hard cut).
    CrossFade { seconds: f32 },
}

/// `AUD_DynamicMusic` object.
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicMusic {
    scenes: Vec<u64>,
    transitions: Vec<(i32, i32, u64)>,
    current_scene: i32,
    fade_time: f32,
    volume: f32,
    status: Status,
    position: f64,
}

impl Default for DynamicMusic {
    fn default() -> Self {
        Self::new()
    }
}

impl DynamicMusic {
    /// `AUD_DynamicMusic_create` (device binding omitted; see STATUS).
    pub fn new() -> Self {
        Self {
            scenes: Vec::new(),
            transitions: Vec::new(),
            current_scene: -1,
            fade_time: 0.0,
            volume: 1.0,
            status: Status::Stopped,
            position: 0.0,
        }
    }

    /// `AUD_DynamicMusic_addScene` — returns the scene index.
    pub fn add_scene(&mut self, sound_id: u64) -> i32 {
        self.scenes.push(sound_id);
        (self.scenes.len() - 1) as i32
    }

    pub fn scene_count(&self) -> usize {
        self.scenes.len()
    }

    fn valid_scene(&self, scene: i32) -> bool {
        scene >= 0 && (scene as usize) < self.scenes.len()
    }

    /// `AUD_DynamicMusic_addTransition`: re-adding the same pair
    /// replaces its transition sound.
    pub fn add_transition(&mut self, from: i32, to: i32, sound_id: u64) -> bool {
        if !self.valid_scene(from) || !self.valid_scene(to) || from == to {
            return false;
        }
        if let Some(t) = self.transitions.iter_mut().find(|(f, t, _)| *f == from && *t == to) {
            t.2 = sound_id;
        } else {
            self.transitions.push((from, to, sound_id));
        }
        true
    }

    pub fn transition_for(&self, from: i32, to: i32) -> Option<u64> {
        self.transitions
            .iter()
            .find(|(f, t, _)| *f == from && *t == to)
            .map(|(_, _, id)| *id)
    }

    /// Decide how switching to `scene` would proceed from the
    /// current state, without changing anything.
    pub fn plan_switch(&self, scene: i32) -> SwitchPlan {
        if !self.valid_scene(scene) {
            return SwitchPlan::Invalid;
        }
        if scene == self.current_scene && self.status == Status::Playing {
            return SwitchPlan::AlreadyThere;
        }
        if let Some(id) = self.transition_for(self.current_scene, scene) {
            return SwitchPlan::Transition { sound_id: id };
        }
        SwitchPlan::CrossFade { seconds: self.fade_time }
    }

    /// `AUD_DynamicMusic_setSecene` (upstream spelling). Starts the
    /// new scene from its beginning; playback state is preserved
    /// (switching while paused stays paused at position 0).
    pub fn set_scene(&mut self, scene: i32) -> bool {
        match self.plan_switch(scene) {
            SwitchPlan::Invalid => false,
            SwitchPlan::AlreadyThere => true,
            _ => {
                self.current_scene = scene;
                self.position = 0.0;
                if self.status == Status::Stopped {
                    self.status = Status::Playing;
                }
                true
            }
        }
    }

    /// `AUD_DynamicMusic_getScene`.
    pub fn scene(&self) -> i32 {
        self.current_scene
    }

    pub fn set_fade_time(&mut self, seconds: f32) {
        self.fade_time = if seconds.is_finite() { seconds.clamp(0.0, 60.0) } else { 0.0 };
    }
    pub fn fade_time(&self) -> f32 {
        self.fade_time
    }

    pub fn resume(&mut self) -> bool {
        if self.current_scene < 0 {
            return false;
        }
        self.status = Status::Playing;
        true
    }

    pub fn pause(&mut self) -> bool {
        if self.status != Status::Playing {
            return false;
        }
        self.status = Status::Paused;
        true
    }

    pub fn stop(&mut self) -> bool {
        if self.status == Status::Stopped {
            return false;
        }
        self.status = Status::Stopped;
        self.position = 0.0;
        true
    }

    pub fn seek(&mut self, position: f64) -> bool {
        if self.current_scene < 0 || !position.is_finite() || position < 0.0 {
            return false;
        }
        self.position = position;
        true
    }

    pub fn position(&self) -> f64 {
        self.position
    }

    /// Advance playback time (the mixing thread's job in C++).
    pub fn advance(&mut self, seconds: f64) {
        if self.status == Status::Playing && seconds.is_finite() && seconds > 0.0 {
            self.position += seconds;
        }
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn set_volume(&mut self, volume: f32) -> bool {
        if !volume.is_finite() || volume < 0.0 {
            return false;
        }
        self.volume = volume;
        true
    }

    pub fn status(&self) -> Status {
        if self.scenes.is_empty() {
            Status::Invalid
        } else {
            self.status
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_switching_and_transitions() {
        let mut m = DynamicMusic::new();
        assert_eq!(m.status(), Status::Invalid);
        let calm = m.add_scene(10);
        let combat = m.add_scene(20);
        assert_eq!((calm, combat), (0, 1));
        assert!(m.add_transition(calm, combat, 99));
        assert!(!m.add_transition(calm, calm, 1));
        assert!(!m.add_transition(calm, 7, 1));
        assert!(m.set_scene(calm));
        assert_eq!(m.plan_switch(combat), SwitchPlan::Transition { sound_id: 99 });
        assert!(m.set_scene(combat));
        assert_eq!(m.scene(), combat);
        // No transition back: cross-fade with the fade time.
        m.set_fade_time(2.0);
        assert_eq!(m.plan_switch(calm), SwitchPlan::CrossFade { seconds: 2.0 });
        assert_eq!(m.plan_switch(7), SwitchPlan::Invalid);
        assert!(!m.set_scene(7));
    }

    #[test]
    fn transport_state_machine() {
        let mut m = DynamicMusic::new();
        assert!(!m.resume()); // no scene yet
        m.add_scene(1);
        assert!(m.set_scene(0));
        m.advance(1.5);
        assert_eq!(m.position(), 1.5);
        assert!(m.pause());
        m.advance(1.0);
        assert_eq!(m.position(), 1.5); // paused: no advance
        assert!(m.seek(0.25));
        assert!(!m.seek(-1.0));
        assert!(m.resume());
        assert!(m.stop());
        assert_eq!(m.position(), 0.0);
        assert!(!m.stop());
    }

    #[test]
    fn volume_and_fade_validation() {
        let mut m = DynamicMusic::new();
        assert!(m.set_volume(0.5));
        assert!(!m.set_volume(f32::NAN));
        assert_eq!(m.volume(), 0.5);
        m.set_fade_time(-3.0);
        assert_eq!(m.fade_time(), 0.0);
    }
}
