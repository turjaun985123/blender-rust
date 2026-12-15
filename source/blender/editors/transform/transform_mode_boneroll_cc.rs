//! Rust equivalent of Blender `transform_mode_boneroll.cc`: adjust edit-bone
//! roll by an angle (angle mouse / numeric input, angle increment snapping).
//! Stored roll is `ival - final`, as upstream.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_boneroll.cc";
pub const ORIGINAL_LINES: u32 = 108;
pub const STATUS: &str = "written";

pub const T_NO_CONSTRAINT: u32 = 1 << 2;
pub const T_NO_PROJECT: u32 = 1 << 14;
pub const TD_SKIP: u32 = 1 << 7;
pub const DEFAULT_ANGLE_INCREMENT: f32 = 0.087_266_46; // 5 degrees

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
    pub use_radians: bool,
}

pub fn snap_increment(value: f32, increment: f32, enabled: bool) -> f32 {
    if enabled && increment.abs() > f32::EPSILON {
        (value / increment).round() * increment
    } else {
        value
    }
}

pub fn apply_bone_roll(t: &mut TransInfo, containers: &mut [TransDataContainer]) -> String {
    let mut final_angle = t.values[0] + t.values_modal_offset[0];
    final_angle = snap_increment(final_angle, t.increment, t.snap_increment);
    if let Some(num) = t.num_input {
        final_angle = num;
    }
    t.values_final[0] = final_angle;
    for tc in containers.iter_mut() {
        for td in tc.data.iter_mut() {
            if td.flag & TD_SKIP != 0 {
                continue;
            }
            if td.val.is_some() {
                td.val = Some(td.ival - final_angle);
            }
        }
    }
    if t.use_radians {
        format!("Bone Roll: {final_angle:.4}")
    } else {
        format!("Bone Roll: {:.2}", final_angle.to_degrees())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseInputMode {
    Angle,
}
#[derive(Clone, Copy, Debug)]
pub struct BoneRollInit {
    pub input_mode: MouseInputMode,
    pub idx_max: i32,
    pub increment: f32,
    pub unit_is_rotation: bool,
    pub use_radians: bool,
}
pub fn init_bone_roll(use_radians: bool) -> BoneRollInit {
    BoneRollInit {
        input_mode: MouseInputMode::Angle,
        idx_max: 0,
        increment: DEFAULT_ANGLE_INCREMENT,
        unit_is_rotation: true,
        use_radians,
    }
}

pub struct TransModeInfo {
    pub flags: u32,
    pub has_snap_distance: bool,
    pub has_snap_apply: bool,
    pub has_draw: bool,
}
pub const TRANS_MODE_BONEROLL: TransModeInfo = TransModeInfo {
    flags: T_NO_CONSTRAINT | T_NO_PROJECT,
    has_snap_distance: false,
    has_snap_apply: false,
    has_draw: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roll_is_initial_minus_final() {
        let mut t = TransInfo { values: [0.5, 0.0, 0.0, 0.0], ..Default::default() };
        let mut cs = vec![TransDataContainer { data: vec![
            TransData { flag: 0, val: Some(1.0), ival: 1.0 },
            TransData { flag: TD_SKIP, val: Some(1.0), ival: 1.0 },
        ]}];
        let header = apply_bone_roll(&mut t, &mut cs);
        assert_eq!(cs[0].data[0].val, Some(0.5));
        assert_eq!(cs[0].data[1].val, Some(1.0));
        assert!(header.starts_with("Bone Roll: 28.65"), "{header}");
    }
    #[test]
    fn angle_snapping() {
        let mut t = TransInfo {
            values: [0.10, 0.0, 0.0, 0.0],
            increment: DEFAULT_ANGLE_INCREMENT,
            snap_increment: true,
            use_radians: true,
            ..Default::default()
        };
        apply_bone_roll(&mut t, &mut []);
        assert!((t.values_final[0] - DEFAULT_ANGLE_INCREMENT).abs() < 1e-6);
    }
}
