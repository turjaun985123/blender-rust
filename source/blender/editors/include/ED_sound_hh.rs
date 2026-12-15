//! Sound editor operator registration: the single entry point that
//! registers the sound operators (scrub / play / stop style actions)
//! with the window manager. Registration is a definition table;
//! execution is recorded as an action by callers.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_sound.hh";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written-partial: operator execution recorded as actions; audio device playback not modelled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
    pub idname: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub poll: &'static str,
    pub undo: bool,
}

/// Operators registered by `operatortypes_sound`.
pub const SOUND_OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "SOUND_OT_scrub", name: "Scrub",
        description: "Scrub the sound waveform", poll: "sound_space", undo: false },
    OperatorDef { idname: "SOUND_OT_play", name: "Play",
        description: "Play the sound", poll: "sound_space", undo: false },
    OperatorDef { idname: "SOUND_OT_stop", name: "Stop",
        description: "Stop sound playback", poll: "sound_space", undo: false },
];

#[derive(Clone, Debug, PartialEq)]
pub enum SoundAction {
    RegisterOperator(&'static str),
    Scrub { frame: i32 },
    Play { start_frame: i32 },
    Stop,
}

/// Registration entry point: returns the actions a host performs.
pub fn operatortypes_sound() -> Vec<SoundAction> {
    SOUND_OPERATORS.iter().map(|op| SoundAction::RegisterOperator(op.idname)).collect()
}

pub fn find_operator(idname: &str) -> Option<&'static OperatorDef> {
    SOUND_OPERATORS.iter().find(|op| op.idname == idname)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registers_all() {
        assert_eq!(operatortypes_sound().len(), SOUND_OPERATORS.len());
        assert!(find_operator("SOUND_OT_scrub").is_some());
        assert!(find_operator("SOUND_OT_missing").is_none());
    }
}
