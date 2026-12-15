//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/orientation.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/orientation.cc";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written-partial: RNA enum get/set replaced by stand-in AxisPair record";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum IoAxis { X = 0, Y = 1, Z = 2, NegativeX = 3, NegativeY = 4, NegativeZ = 5 }
impl IoAxis {
    pub fn from_int(v: i32) -> Option<Self> {
        Some(match v {
            0 => Self::X, 1 => Self::Y, 2 => Self::Z,
            3 => Self::NegativeX, 4 => Self::NegativeY, 5 => Self::NegativeZ,
            _ => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}
pub const IO_TRANSFORM_AXIS: &[EnumPropertyItem] = &[
    EnumPropertyItem { value: 0, identifier: "X", icon: 0, name: "X", description: "Positive X axis" },
    EnumPropertyItem { value: 1, identifier: "Y", icon: 0, name: "Y", description: "Positive Y axis" },
    EnumPropertyItem { value: 2, identifier: "Z", icon: 0, name: "Z", description: "Positive Z axis" },
    EnumPropertyItem { value: 3, identifier: "NEGATIVE_X", icon: 0, name: "-X", description: "Negative X axis" },
    EnumPropertyItem { value: 4, identifier: "NEGATIVE_Y", icon: 0, name: "-Y", description: "Negative Y axis" },
    EnumPropertyItem { value: 5, identifier: "NEGATIVE_Z", icon: 0, name: "-Z", description: "Negative Z axis" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxisPair { pub forward_axis: IoAxis, pub up_axis: IoAxis }

/// Both axes cannot lie along the same direction: when the forward
/// axis is edited onto the up axis's base direction, advance up.
pub fn io_ui_forward_axis_update(pair: &mut AxisPair) {
    let forward = pair.forward_axis as i32;
    let up = pair.up_axis as i32;
    if forward % 3 == up % 3 {
        pair.up_axis = IoAxis::from_int((up + 1) % 6).unwrap();
    }
}
/// Mirror image: editing up onto forward's base direction advances forward.
pub fn io_ui_up_axis_update(pair: &mut AxisPair) {
    let forward = pair.forward_axis as i32;
    let up = pair.up_axis as i32;
    if forward % 3 == up % 3 {
        pair.forward_axis = IoAxis::from_int((forward + 1) % 6).unwrap();
    }
}
