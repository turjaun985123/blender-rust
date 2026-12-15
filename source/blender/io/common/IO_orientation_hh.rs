//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_orientation.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_orientation.hh";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: RNA property access replaced by stand-in axis-pair records (see orientation.cc)";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum IoAxis {
    X = 0,
    Y = 1,
    Z = 2,
    NegativeX = 3,
    NegativeY = 4,
    NegativeZ = 5,
}
impl IoAxis {
    pub fn from_int(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::X,
            1 => Self::Y,
            2 => Self::Z,
            3 => Self::NegativeX,
            4 => Self::NegativeY,
            5 => Self::NegativeZ,
            _ => return None,
        })
    }
    /// Axis direction ignoring sign: 0=X, 1=Y, 2=Z.
    pub fn base(self) -> i32 { self as i32 % 3 }
    pub fn is_negative(self) -> bool { self as i32 >= 3 }
    /// Next axis in the enum, wrapping from -Z back to X.
    pub fn next(self) -> Self { Self::from_int((self as i32 + 1) % 6).unwrap() }
}

/// One row of the RNA enum table for axis selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumPropertyItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: i32,
    pub name: &'static str,
    pub description: &'static str,
}

/// Stand-in for the scene RNA properties the update callbacks edit.
/// `io_ui_forward_axis_update` / `io_ui_up_axis_update` (orientation.cc)
/// keep forward and up off the same base axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AxisPair {
    pub forward_axis: IoAxis,
    pub up_axis: IoAxis,
}
