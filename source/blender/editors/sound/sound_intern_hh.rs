//! Internal sound-editor header: upstream declares no symbols (pragma once only).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sound/sound_intern.hh";
pub const ORIGINAL_LINES: u32 = 9;
pub const STATUS: &str = "written";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SoundIntern;
#[cfg(test)]
mod tests { use super::*; #[test] fn marker() { assert_eq!(SoundIntern, SoundIntern::default()); assert_eq!(ORIGINAL_LINES, 9); } }
