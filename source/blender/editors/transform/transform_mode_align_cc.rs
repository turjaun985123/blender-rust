//! Rust equivalent of Blender `transform_mode_align.cc`: align selected
//! elements' rotation to the transform space matrix, over stand-in types
//! with real matrix math.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_mode_align.cc";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written-partial: ElementRotation pose/object side effects reduced to orientation update on stand-ins";

pub const T_NO_CONSTRAINT: u32 = 1 << 2;
pub const TD_SKIP: u32 = 1 << 7;
pub const CTX_OBJECT: u32 = 1 << 6;
pub const CTX_POSE_BONE: u32 = 1 << 8;
pub const SCE_SELECT_FACE: u32 = 1 << 2;

pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Column-major 3x3 multiply: `a * b`.
pub fn mul_m3_m3m3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[0][j] * b[i][0] + a[1][j] * b[i][1] + a[2][j] * b[i][2];
        }
    }
    r
}
pub fn invert_m3(m: &Mat3) -> Option<Mat3> {
    let (a, b, c) = (m[0][0], m[1][0], m[2][0]);
    let (d, e, f) = (m[0][1], m[1][1], m[2][1]);
    let (g, h, i) = (m[0][2], m[1][2], m[2][2]);
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    if det.abs() < 1e-12 {
        return None;
    }
    let s = 1.0 / det;
    Some([
        [(e * i - f * h) * s, (f * g - d * i) * s, (d * h - e * g) * s],
        [(c * h - b * i) * s, (a * i - c * g) * s, (b * g - a * h) * s],
        [(b * f - c * e) * s, (c * d - a * f) * s, (a * e - b * d) * s],
    ])
}

#[derive(Clone, Copy, Debug)]
pub struct TransData {
    pub flag: u32,
    pub center: [f32; 3],
    pub axismtx: Mat3,
    pub orientation: Mat3,
}
impl Default for TransData {
    fn default() -> Self {
        Self { flag: 0, center: [0.0; 3], axismtx: IDENTITY3, orientation: IDENTITY3 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub center_local: [f32; 3],
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TransInfo {
    pub options: u32,
    pub selectmode: u32,
    pub spacemtx: Mat3,
    pub around: i32,
}

/// Each non-skipped element rotates by `spacemtx * inverse(axismtx)`.
/// Object/pose/face-select pivots temporarily become the element center;
/// the container center is restored afterwards, as upstream.
pub fn apply_align(t: &TransInfo, containers: &mut [TransDataContainer]) -> &'static str {
    for tc in containers.iter_mut() {
        let saved_center = tc.center_local;
        for td in tc.data.iter_mut() {
            if td.flag & TD_SKIP != 0 {
                continue;
            }
            if t.options & (CTX_OBJECT | CTX_POSE_BONE) != 0 || t.selectmode & SCE_SELECT_FACE != 0 {
                tc.center_local = td.center;
            }
            if let Some(inv) = invert_m3(&td.axismtx) {
                let mat = mul_m3_m3m3(&t.spacemtx, &inv);
                td.orientation = mul_m3_m3m3(&mat, &td.axismtx);
            }
        }
        tc.center_local = saved_center;
    }
    "Align"
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseInputMode {
    None,
}
pub fn init_align() -> MouseInputMode {
    MouseInputMode::None
}

pub struct TransModeInfo {
    pub flags: u32,
    pub has_snap_distance: bool,
    pub has_snap_apply: bool,
    pub has_draw: bool,
}
pub const TRANS_MODE_ALIGN: TransModeInfo = TransModeInfo {
    flags: T_NO_CONSTRAINT,
    has_snap_distance: false,
    has_snap_apply: false,
    has_draw: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aligns_element_axes_to_space() {
        let rot_z90: Mat3 = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let t = TransInfo { spacemtx: IDENTITY3, ..Default::default() };
        let mut cs = vec![TransDataContainer {
            data: vec![TransData { axismtx: rot_z90, ..Default::default() }],
            center_local: [9.0; 3],
        }];
        assert_eq!(apply_align(&t, &mut cs), "Align");
        let o = cs[0].data[0].orientation;
        for i in 0..3 {
            for j in 0..3 {
                assert!((o[i][j] - IDENTITY3[i][j]).abs() < 1e-6, "{o:?}");
            }
        }
        assert_eq!(cs[0].center_local, [9.0; 3]);
    }
    #[test]
    fn skipped_elements_untouched() {
        let t = TransInfo { spacemtx: IDENTITY3, ..Default::default() };
        let mut cs = vec![TransDataContainer {
            data: vec![TransData { flag: TD_SKIP, orientation: [[2.0; 3]; 3], ..Default::default() }],
            center_local: [0.0; 3],
        }];
        apply_align(&t, &mut cs);
        assert_eq!(cs[0].data[0].orientation, [[2.0; 3]; 3]);
    }
}
