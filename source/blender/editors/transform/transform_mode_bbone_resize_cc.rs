//! Rust equivalent of Blender `transform_mode_bbone_resize.cc` (ScaleB):
//! scale B-bone segment size on X/Z while preserving the Y (length) size,
//! through element matrices and the optional constraint size callback.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_bbone_resize.cc";
pub const ORIGINAL_LINES: u32 = 189;
pub const STATUS: &str = "written-partial: header unit formatting reduced to plain numbers";

pub const TD_SKIP: u32 = 1 << 7;
pub const CON_APPLY: u32 = 1 << 0;
pub const CON_AXIS0: u32 = 1 << 1;

pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn mul_m3_m3m3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[0][j] * b[i][0] + a[1][j] * b[i][1] + a[2][j] * b[i][2];
        }
    }
    r
}
pub fn size_to_mat3(size: [f32; 3]) -> Mat3 {
    [[size[0], 0.0, 0.0], [0.0, size[1], 0.0], [0.0, 0.0, size[2]]]
}
/// Column lengths of a matrix (Blender `mat3_to_size`).
pub fn mat3_to_size(m: &Mat3) -> [f32; 3] {
    let mut s = [0.0; 3];
    for i in 0..3 {
        s[i] = (m[i][0] * m[i][0] + m[i][1] * m[i][1] + m[i][2] * m[i][2]).sqrt();
    }
    s
}

#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub flag: u32,
    pub loc: [f32; 3],
    pub iloc: [f32; 3],
    pub mtx: Mat3,
    pub smtx: Mat3,
}
impl Default for TransData {
    fn default() -> Self {
        Self { flag: 0, loc: [1.0; 3], iloc: [1.0; 3], mtx: IDENTITY3, smtx: IDENTITY3 }
    }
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
    pub mat: Mat3,
    pub con_mode: u32,
    pub input_is_values_final: bool,
    pub snap_increment: bool,
    pub increment: f32,
    pub num_input: Option<[f32; 3]>,
    pub proptext: &'static str,
    pub con_text: &'static str,
}
impl TransInfo {
    fn new() -> Self {
        Self { mat: IDENTITY3, increment: 0.1, ..Default::default() }
    }
}

/// Element step: build the scaled size matrix in element space, let the
/// constraint callback adjust it, then read sizes back keeping Y untouched.
pub fn element_bone_size<F: FnMut(&mut Mat3)>(td: &mut TransData, mat: &Mat3, mut apply_size: Option<F>) {
    let smat = mul_m3_m3m3(mat, &td.mtx);
    let mut tmat = mul_m3_m3m3(&td.smtx, &smat);
    if let Some(f) = apply_size.as_mut() {
        f(&mut tmat);
    }
    let old_y = td.iloc[1];
    // Compose with initial size so identity input restores initial sizes.
    let sizemat = size_to_mat3(td.iloc);
    let composed = mul_m3_m3m3(&tmat, &sizemat);
    td.loc = mat3_to_size(&composed);
    td.loc[1] = old_y;
}

pub fn header_bone_size(t: &TransInfo, vec: [f32; 3], num_active: bool, num_idx_max: i32) -> String {
    if num_active {
        return format!("ScaleB: {:.4} {:.4} {:.4} {}", vec[0], vec[1], vec[2], t.proptext);
    }
    if t.con_mode & CON_APPLY != 0 && num_idx_max == 0 {
        format!("ScaleB: {:.4}{} {}", vec[0], t.con_text, t.proptext)
    } else {
        format!("ScaleB X: {:.4} Y: {:.4} Z: {:.4}{} {}", vec[0], vec[1], vec[2], t.con_text, t.proptext)
    }
}

/// Apply ScaleB. `apply_size_global` mirrors `t->con.applySize` on the mode
/// matrix; constrained-out axes are reset to 1 in `values_final`.
pub fn apply_bone_size<F: FnMut(&mut Mat3)>(
    t: &mut TransInfo,
    containers: &mut [TransDataContainer],
    mut apply_size_global: Option<F>,
) -> String {
    if t.input_is_values_final {
        t.values_final = t.values;
    } else {
        let ratio = t.values[0];
        for i in 0..3 {
            t.values_final[i] = ratio + t.values_modal_offset[i];
        }
        if t.snap_increment && t.increment.abs() > f32::EPSILON {
            for i in 0..3 {
                t.values_final[i] = (t.values_final[i] / t.increment).round() * t.increment;
            }
        }
        if let Some(num) = t.num_input {
            t.values_final[..3].copy_from_slice(&num);
        }
    }
    let mut mat = size_to_mat3([t.values_final[0], t.values_final[1], t.values_final[2]]);
    if let Some(f) = apply_size_global.as_mut() {
        f(&mut mat);
        if t.con_mode & CON_APPLY != 0 {
            for i in 0..3 {
                if t.con_mode & (CON_AXIS0 << i) == 0 {
                    t.values_final[i] = 1.0;
                }
            }
        }
    }
    t.mat = mat;
    let header = header_bone_size(t, [t.values_final[0], t.values_final[1], t.values_final[2]], t.num_input.is_some(), 2);
    for tc in containers.iter_mut() {
        for td in tc.data.iter_mut() {
            if td.flag & TD_SKIP != 0 {
                continue;
            }
            element_bone_size(td, &mat, None::<fn(&mut Mat3)>);
        }
    }
    header
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseInputMode {
    SpringFlip,
}
#[derive(Clone, Copy, Debug)]
pub struct BoneSizeInit {
    pub input_mode: MouseInputMode,
    pub idx_max: i32,
    pub num_null_one: [bool; 3],
    pub num_affect_all: bool,
    pub increment: f32,
    pub increment_precision: f32,
}
pub fn init_bone_size() -> BoneSizeInit {
    BoneSizeInit {
        input_mode: MouseInputMode::SpringFlip,
        idx_max: 2,
        num_null_one: [true; 3],
        num_affect_all: true,
        increment: 0.1,
        increment_precision: 0.1,
    }
}
pub fn default_trans_info() -> TransInfo {
    TransInfo::new()
}

pub struct TransModeInfo {
    pub flags: u32,
    pub has_snap_distance: bool,
    pub has_snap_apply: bool,
    pub has_draw: bool,
}
pub const TRANS_MODE_BBONERESIZE: TransModeInfo = TransModeInfo {
    flags: 0,
    has_snap_distance: false,
    has_snap_apply: false,
    has_draw: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scales_xz_keeps_y() {
        let mut t = default_trans_info();
        t.values[0] = 2.0;
        let mut cs = vec![TransDataContainer { data: vec![TransData {
            iloc: [0.5, 3.0, 0.25],
            loc: [0.5, 3.0, 0.25],
            ..Default::default()
        }]}];
        let header = apply_bone_size(&mut t, &mut cs, None::<fn(&mut Mat3)>);
        assert!(header.starts_with("ScaleB"));
        assert!((cs[0].data[0].loc[0] - 1.0).abs() < 1e-6);
        assert_eq!(cs[0].data[0].loc[1], 3.0);
        assert!((cs[0].data[0].loc[2] - 0.5).abs() < 1e-6);
    }
    #[test]
    fn constraint_resets_unselected_axes() {
        let mut t = default_trans_info();
        t.values[0] = 2.0;
        t.con_mode = CON_APPLY | CON_AXIS0;
        apply_bone_size(&mut t, &mut [], Some(|_m: &mut Mat3| {}));
        assert_eq!(t.values_final[0], 2.0);
        assert_eq!(t.values_final[1], 1.0);
        assert_eq!(t.values_final[2], 1.0);
    }
}
