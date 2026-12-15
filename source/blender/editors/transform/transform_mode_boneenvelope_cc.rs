//! Rust equivalent of Blender `transform_mode_boneenvelope.cc`: scale bone
//! envelope distance by one ratio (spring mouse / numeric input, increment
//! snapping).

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_boneenvelope.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written";

pub const T_NO_CONSTRAINT: u32 = 1 << 2;
pub const T_NO_PROJECT: u32 = 1 << 14;
pub const TD_SKIP: u32 = 1 << 7;

#[derive(Clone, Copy, Debug, Default)]
pub struct TransData {
    pub flag: u32,
    pub val: Option<f32>,
    pub ival: f32,
}
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TransInfo {
    pub values: [f32; 4],
    pub values_modal_offset: [f32; 4],
    pub values_final: [f32; 4],
    pub increment: f32,
    pub snap_increment: bool,
    pub num_input: Option<f32>,
}

pub fn snap_increment(value: f32, increment: f32, enabled: bool) -> f32 {
    if enabled && increment.abs() > f32::EPSILON {
        (value / increment).round() * increment
    } else {
        value
    }
}

pub fn apply_bone_envelope(t: &mut TransInfo, containers: &mut [TransDataContainer]) -> String {
    let mut ratio = t.values[0] + t.values_modal_offset[0];
    ratio = snap_increment(ratio, t.increment, t.snap_increment);
    if let Some(num) = t.num_input {
        ratio = num;
    }
    t.values_final[0] = ratio;
    for tc in containers.iter_mut() {
        for td in tc.data.iter_mut() {
            if td.flag & TD_SKIP != 0 {
                continue;
            }
            if td.val.is_some() {
                td.val = Some(if td.ival != 0.0 { td.ival * ratio } else { ratio });
            }
        }
    }
    format!("Bone Envelope: {ratio:.4}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseInputMode {
    Spring,
}
#[derive(Clone, Copy, Debug)]
pub struct BoneEnvelopeInit {
    pub input_mode: MouseInputMode,
    pub idx_max: i32,
    pub increment: f32,
    pub increment_precision: f32,
}
pub fn init_bone_envelope() -> BoneEnvelopeInit {
    BoneEnvelopeInit { input_mode: MouseInputMode::Spring, idx_max: 0, increment: 0.1, increment_precision: 0.1 }
}

pub struct TransModeInfo {
    pub flags: u32,
    pub has_snap_distance: bool,
    pub has_snap_apply: bool,
    pub has_draw: bool,
}
pub const TRANS_MODE_BONEENVELOPE: TransModeInfo = TransModeInfo {
    flags: T_NO_CONSTRAINT | T_NO_PROJECT,
    has_snap_distance: false,
    has_snap_apply: false,
    has_draw: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scales_envelope_and_zero_initial() {
        let mut t = TransInfo { values: [1.5, 0.0, 0.0, 0.0], increment: 0.1, ..Default::default() };
        let mut cs = vec![TransDataContainer { data: vec![
            TransData { flag: 0, val: Some(2.0), ival: 2.0 },
            TransData { flag: 0, val: Some(0.0), ival: 0.0 },
            TransData { flag: TD_SKIP, val: Some(5.0), ival: 5.0 },
            TransData { flag: 0, val: None, ival: 1.0 },
        ]}];
        apply_bone_envelope(&mut t, &mut cs);
        assert_eq!(cs[0].data[0].val, Some(3.0));
        assert_eq!(cs[0].data[1].val, Some(1.5));
        assert_eq!(cs[0].data[2].val, Some(5.0));
        assert_eq!(t.values_final[0], 1.5);
    }
    #[test]
    fn numeric_input_overrides_and_snapping() {
        let mut t = TransInfo { values: [1.27, 0.0, 0.0, 0.0], increment: 0.1, snap_increment: true, ..Default::default() };
        apply_bone_envelope(&mut t, &mut []);
        assert!((t.values_final[0] - 1.3).abs() < 1e-6);
        t.num_input = Some(2.25);
        apply_bone_envelope(&mut t, &mut []);
        assert_eq!(t.values_final[0], 2.25);
    }
}
