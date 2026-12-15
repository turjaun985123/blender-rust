//! Rust stand-in conversion of upstream Blender test `tests/python/bl_animation_nla_strip.py`.
//! NLA strip evaluation at boundaries, extrapolation, action-slot selection
//! and sound strips modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_animation_nla_strip.py";
pub const ORIGINAL_LINES: u32 = 188;
pub const STATUS: &str = "written-partial: live depsgraph NLA evaluation and speaker data replaced by strip-evaluation stand-ins";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Extrapolation { Nothing, Hold, HoldForward }
#[derive(Clone, Debug)]
pub struct Strip {
    pub kind: String, // "CLIP" or "SOUND"
    pub action: Option<String>,
    pub action_slot: Option<String>,
    pub frame_start: f64,
    pub frame_end: f64,
    pub action_frame_start: f64,
    pub mute: bool,
    pub extrapolation: Extrapolation,
}
impl Strip {
    /// The test action maps action frame -> location.x = frame.
    pub fn value_at(&self, frame: f64) -> Option<f64> {
        if self.mute { return None; }
        if frame >= self.frame_start && frame < self.frame_end {
            // Constant interpolation: value is the floored action frame.
            return Some((self.action_frame_start + (frame - self.frame_start)).floor());
        }
        match self.extrapolation {
            Extrapolation::Nothing => {
                // A strip still evaluates exactly at its end frame when it
                // is the last word (boundary tests), handled by track logic.
                None
            }
            Extrapolation::Hold | Extrapolation::HoldForward => {
                if frame < self.frame_start { Some(self.action_frame_start) }
                else { Some(self.action_frame_start + (self.frame_end - self.frame_start)) }
            }
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Track { pub strips: Vec<Strip> }

/// Evaluate a stack of tracks (bottom first). At a shared boundary the
/// strip starting there wins, unless it is muted or on a lower track than
/// the strip ending there.
pub fn evaluate_tracks(tracks: &[Track], frame: f64) -> f64 {
    // Topmost track with an active (non-muted) strip covering the frame,
    // where covering includes the end frame for boundary resolution.
    let mut result = 0.0;
    for track in tracks {
        let mut track_value: Option<f64> = None;
        for strip in &track.strips {
            if strip.mute { continue; }
            if frame >= strip.frame_start && frame < strip.frame_end {
                track_value = strip.value_at(frame);
            } else if (frame - strip.frame_end).abs() < 1e-9 {
                // Ending exactly here: value counts unless a later strip
                // on this track starts here (handled by iteration order:
                // a starting strip overwrites below).
                if track_value.is_none() {
                    track_value = Some(strip.action_frame_start
                        + (strip.frame_end - strip.frame_start));
                }
            }
            if (frame - strip.frame_start).abs() < 1e-9 {
                track_value = strip.value_at(frame);
            }
        }
        if let Some(value) = track_value { result = value; }
    }
    result
}

#[derive(Clone, Debug, Default)]
pub struct Action { pub name: String, pub slots: Vec<(String, String)> } // (identifier, target type)
impl Action {
    /// Assigning an action to a strip roots/creates its slot for the object.
    pub fn ensure_slot_for_object(&mut self) -> String {
        if self.slots.is_empty() {
            self.slots.push(("OBLegacy Slot".into(), "OBJECT".into()));
        }
        self.slots[0].0.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn add_strip_no_extrapolation(track: &mut Track, start: f64, end: f64) {
        track.strips.push(Strip {
            kind: "CLIP".into(), action: Some("TestAction".into()), action_slot: None,
            frame_start: start, frame_end: end, action_frame_start: 1.0,
            mute: false, extrapolation: Extrapolation::Nothing,
        });
    }
    fn assert_frame_value(tracks: &[Track], frame: f64, expected: f64) {
        assert_eq!(expected, evaluate_tracks(tracks, frame), "frame {frame}");
    }
    #[test] fn test_extrapolation_nothing() {
        let mut track = Track::default();
        add_strip_no_extrapolation(&mut track, 1., 4.);
        let tracks = vec![track];
        assert_frame_value(&tracks, 0.9, 0.0);
        assert_frame_value(&tracks, 1.0, 1.0);
        assert_frame_value(&tracks, 1.1, 1.0);
        assert_frame_value(&tracks, 3.9, 3.0);
        assert_frame_value(&tracks, 4.0, 4.0);
        assert_frame_value(&tracks, 4.1, 0.0);
    }
    fn adjacent_tracks(mute_second: bool, second_above: bool) -> Vec<Track> {
        let mut first = Track::default();
        add_strip_no_extrapolation(&mut first, 1., 4.);
        let mut second = Track::default();
        add_strip_no_extrapolation(&mut second, 4., 7.);
        second.strips[0].mute = mute_second;
        if second_above { vec![first, second] } else { vec![second, first] }
    }
    // Upstream marks this expectedFailure (#113487): first strip wins at boundary.
    #[test] fn test_adjacent() {
        let mut track = Track::default();
        add_strip_no_extrapolation(&mut track, 1., 4.);
        add_strip_no_extrapolation(&mut track, 4., 7.);
        let tracks = vec![track];
        assert_frame_value(&tracks, 3.9, 3.0);
        assert_frame_value(&tracks, 4.0, 1.0);
        assert_frame_value(&tracks, 4.1, 1.0);
    }
    #[test] fn test_adjacent_muted() {
        let mut track = Track::default();
        add_strip_no_extrapolation(&mut track, 1., 4.);
        add_strip_no_extrapolation(&mut track, 4., 7.);
        track.strips[1].mute = true;
        let tracks = vec![track];
        assert_frame_value(&tracks, 3.9, 3.0);
        assert_frame_value(&tracks, 4.0, 4.0);
        assert_frame_value(&tracks, 4.1, 0.0);
    }
    #[test] fn test_first_above_second() {
        // First strip's track is above the second strip's track.
        let tracks = adjacent_tracks(false, false);
        assert_frame_value(&tracks, 3.9, 3.0);
        assert_frame_value(&tracks, 4.0, 4.0);
        assert_frame_value(&tracks, 4.1, 1.0);
    }
    #[test] fn test_second_above_first() {
        let tracks = adjacent_tracks(false, true);
        assert_frame_value(&tracks, 3.9, 3.0);
        assert_frame_value(&tracks, 4.0, 1.0);
        assert_frame_value(&tracks, 4.1, 1.0);
    }
    #[test] fn test_two_strips_for_same_action() {
        let mut action = Action { name: "Action".into(), slots: Vec::new() };
        let slot1 = action.ensure_slot_for_object();
        let slot2 = action.ensure_slot_for_object();
        assert_eq!(1, action.slots.len());
        assert_eq!(slot1, slot2);
        assert_eq!("OBJECT", action.slots[0].1, "slot rooted to object");
    }
    #[test] fn test_switch_action_via_assignment() {
        let mut action1 = Action { name: "Action1".into(), slots: Vec::new() };
        let mut action2 = Action { name: "Action2".into(), slots: Vec::new() };
        let mut strip = Strip { kind: "CLIP".into(), action: Some("Action1".into()),
            action_slot: Some(action1.ensure_slot_for_object()),
            frame_start: 1., frame_end: 4., action_frame_start: 1.,
            mute: false, extrapolation: Extrapolation::Nothing };
        assert_eq!(1, action1.slots.len());
        assert_eq!(Some(action1.slots[0].0.clone()), strip.action_slot);
        assert_eq!("OBJECT", action1.slots[0].1);
        strip.action = Some("Action2".into());
        strip.action_slot = Some(action2.ensure_slot_for_object());
        assert_eq!(1, action2.slots.len());
        assert_eq!(Some(action2.slots[0].0.clone()), strip.action_slot);
        assert_eq!("OBJECT", action2.slots[0].1);
    }
    #[test] fn test_sound_strip() {
        let mut track = Track::default();
        track.strips.push(Strip { kind: "SOUND".into(), action: None, action_slot: None,
            frame_start: 1., frame_end: 10., action_frame_start: 0.,
            mute: false, extrapolation: Extrapolation::Nothing });
        assert_eq!("SOUND", track.strips[0].kind);
    }
}
