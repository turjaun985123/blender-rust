//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sound_info.cc` (upstream 7d892b4e).
//! Sound Info: duration (seconds) and sample rate of a sound data-block.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sound_info.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Sound Info"];
pub const UI_DESCRIPTION: &str = "Retrieve information about a sound file";
pub const IDNAMES: &[&str] = &["GeometryNodeSoundInfo"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_INPUT"];
pub const DEFAULT_WIDTH: u32 = 180;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[

];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Sound", identifier: "Sound", socket_type: "Sound", structure_type: "Single", default_value: "", min: "", max: "", flags: "optional_label", description: "Sound file to collect information from" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Duration", identifier: "Duration", socket_type: "Float", structure_type: "Single", default_value: "", min: "", max: "", flags: "subtype=PROP_TIME_ABSOLUTE", description: "The duration of the sound file in seconds" },
    SocketDef { name: "Sample Rate", identifier: "Sample Rate", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "The sample rate of the sound file" },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundStandIn { pub sample_count: i64, pub sample_rate: i32, pub channels: i32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoundInfo { pub duration: f32, pub sample_rate: i32 }
/// Missing sound or missing audio info yields default outputs (0, 0).
pub fn execute(sound: Option<SoundStandIn>) -> SoundInfo {
    match sound {
        Some(s) if s.sample_rate > 0 => SoundInfo {
            duration: s.sample_count as f32 / s.sample_rate as f32,
            sample_rate: s.sample_rate,
        },
        _ => SoundInfo::default(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn duration() {
        let info = execute(Some(SoundStandIn { sample_count: 96_000, sample_rate: 48_000, channels: 2 }));
        assert_eq!(info, SoundInfo { duration: 2.0, sample_rate: 48_000 });
        assert_eq!(execute(None), SoundInfo::default());
    }
}
