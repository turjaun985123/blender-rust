//! Rust port of `intern/cycles/hydra/volume.h`: declaration of the volume
//! rprim binding OpenVDB fields into a Cycles volume geometry.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/volume.h";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: HdVolume/Volume bases are stand-ins";

pub const PRIM_TYPE: &str = "volume";
pub const CYCLES_GEOMETRY: &str = "Volume";
pub const FIELD_BPRIM_TYPE: &str = "openvdbAsset";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VolumeDirty { pub volume_field: bool, pub base: bool }
impl VolumeDirty {
    pub const INITIAL: Self = Self { volume_field: true, base: true };
    pub const CLEAN: Self = Self { volume_field: false, base: false };
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HdCyclesVolume {
    pub id: String,
    pub dirty: VolumeDirty,
    pub object_space: bool,
    pub finalized: bool,
}
impl HdCyclesVolume {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), dirty: VolumeDirty::INITIAL,
               object_space: false, finalized: false }
    }
    pub fn initial_dirty_bits_mask(&self) -> VolumeDirty { VolumeDirty::INITIAL }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initial_mask_includes_field() {
        let v = HdCyclesVolume::new("/smoke");
        assert!(v.initial_dirty_bits_mask().volume_field);
        assert_eq!(FIELD_BPRIM_TYPE, "openvdbAsset");
    }
}
