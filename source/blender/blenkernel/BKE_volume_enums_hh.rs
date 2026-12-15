//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_enums.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified).
//! Volume grid element types.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_enums.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)] #[repr(i8)]
pub enum VolumeGridType {
    #[default] Unknown = 0, Boolean, Float, Double, Int, Int64, Mask,
    VectorFloat, VectorDouble, VectorInt, Points,
}
impl VolumeGridType {
    pub fn channels_num(self) -> i32 {
        match self {
            Self::Unknown | Self::Mask => 0,
            Self::VectorFloat | Self::VectorDouble | Self::VectorInt | Self::Points => 3,
            _ => 1,
        }
    }
    pub fn is_vector(self) -> bool {
        matches!(self, Self::VectorFloat | Self::VectorDouble | Self::VectorInt)
    }
    pub fn from_i8(v: i8) -> Self {
        match v { 1=>Self::Boolean,2=>Self::Float,3=>Self::Double,4=>Self::Int,
            5=>Self::Int64,6=>Self::Mask,7=>Self::VectorFloat,8=>Self::VectorDouble,
            9=>Self::VectorInt,10=>Self::Points,_=>Self::Unknown }
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn channels() {
        assert_eq!(VolumeGridType::VectorFloat.channels_num(), 3);
        assert_eq!(VolumeGridType::Float.channels_num(), 1);
        assert_eq!(VolumeGridType::from_i8(2), VolumeGridType::Float);
    }
}
