//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_modifiertypes.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: extern type-info symbols as name table.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_modifiertypes.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

pub const MODIFIER_TYPE_SYMBOLS: &[&str] = &[
    "seqModifierType_None", "seqModifierType_BrightContrast", "seqModifierType_ColorBalance",
    "seqModifierType_Compositor", "seqModifierType_Curves", "seqModifierType_HueCorrect",
    "seqModifierType_Mask", "seqModifierType_SoundEqualizer", "seqModifierType_Pitch",
    "seqModifierType_Echo", "seqModifierType_Compressor", "seqModifierType_Tonemap",
    "seqModifierType_WhiteBalance"];
/// DNA eStripModifierType values in declaration order of the header symbols
/// is not numeric order; map symbol -> DNA type value.
pub fn modifier_type_value(symbol: &str) -> Option<u32> {
    Some(match symbol {
        "seqModifierType_None" => 0,
        "seqModifierType_ColorBalance" => 1,
        "seqModifierType_Curves" => 2,
        "seqModifierType_HueCorrect" => 3,
        "seqModifierType_BrightContrast" => 4,
        "seqModifierType_Mask" => 5,
        "seqModifierType_WhiteBalance" => 6,
        "seqModifierType_Tonemap" => 7,
        "seqModifierType_SoundEqualizer" => 8,
        "seqModifierType_Compositor" => 9,
        "seqModifierType_Pitch" => 10,
        "seqModifierType_Echo" => 11,
        "seqModifierType_Compressor" => 12,
        _ => return None,
    })
}
pub fn modifier_type_symbol(value: u32) -> Option<&'static str> {
    MODIFIER_TYPE_SYMBOLS.iter().copied().find(|s| modifier_type_value(s) == Some(value))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        assert_eq!(MODIFIER_TYPE_SYMBOLS.len(), 13);
        for s in MODIFIER_TYPE_SYMBOLS {
            assert_eq!(modifier_type_symbol(modifier_type_value(s).unwrap()), Some(*s));
        }
    }
}
