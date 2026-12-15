//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_sound_echo.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_sound_echo.cc";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written-partial: panel drawing modelled as a property plan; audio DSP lives outside this file upstream too (apply is null)";

//! Sound echo modifier: data defaults and panel layout.

pub const SEQ_MODIFIER_TYPE_ECHO: u32 = 11;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EchoModifierData {
    pub delay: f32,
    pub feedback: f32,
    pub mix: f32,
}
impl Default for EchoModifierData {
    fn default() -> Self { Self { delay: 1.0, feedback: 0.5, mix: 0.5 } }
}
pub fn echomodifier_init_data() -> EchoModifierData { EchoModifierData::default() }

pub fn echomodifier_draw() -> Vec<&'static str> {
    vec!["delay", "feedback", "mix"]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub idname: &'static str, pub name: &'static str, pub struct_name: &'static str,
    pub has_init_data: bool, pub has_apply: bool, pub has_panel_register: bool,
}
pub const SEQ_MODIFIER_TYPE_ECHO_INFO: TypeInfo = TypeInfo {
    idname: "Echo", name: "Echo", struct_name: "EchoModifierData",
    has_init_data: true, has_apply: false, has_panel_register: true,
};
pub fn echomodifier_register() -> u32 { SEQ_MODIFIER_TYPE_ECHO }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults() {
        let d = echomodifier_init_data();
        assert_eq!((d.delay, d.feedback, d.mix), (1.0, 0.5, 0.5));
        assert_eq!(echomodifier_draw(), ["delay", "feedback", "mix"]);
    }
}
