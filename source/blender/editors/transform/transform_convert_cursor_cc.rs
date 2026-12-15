//! Rust conversion of `transform_convert_cursor.cc`.
//!
//! Transform backends for the three cursors: image editor, sequencer preview
//! and the 3D view cursor (euler / axis-angle / quaternion rotation modes,
//! values from DNA `ROT_MODE_*`).

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_cursor.cc";
pub const ORIGINAL_LINES: u32 = 211;
pub const STATUS: &str =
    "written-partial: DEG tagging and linked-data reporting are caller hooks";

pub mod tflag {
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_2D_EDIT: i32 = 1 << 8;
}
pub const TD_SELECTED: i32 = 1 << 0;

pub mod rot_mode {
    pub const AXISANGLE: i16 = -1;
    pub const QUAT: i16 = 0;
    pub const XYZ: i16 = 1;
    pub const XZY: i16 = 2;
    pub const YXZ: i16 = 3;
    pub const YZX: i16 = 4;
    pub const ZXY: i16 = 5;
    pub const ZYX: i16 = 6;
}

pub const SEQ_DRAW_IMG_IMBUF: i32 = 1;

#[derive(Clone, Debug)]
pub struct TransData {
    pub flag: i32,
    pub center: [f32; 3],
    pub iloc: [f32; 3],
    pub loc: [f32; 3],
    pub mtx: [[f32; 3]; 3],
    pub axismtx: [[f32; 3]; 3],
    pub smtx: [[f32; 3]; 3],
}

impl Default for TransData {
    fn default() -> Self {
        let unit = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        Self {
            flag: 0,
            center: [0.0; 3],
            iloc: [0.0; 3],
            loc: [0.0; 3],
            mtx: unit,
            axismtx: unit,
            smtx: unit,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct TransData2D {
    pub loc: [f32; 3],
    pub cursor: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct TransDataExtension {
    pub rot: Option<[f32; 3]>,
    pub rot_axis: Option<[f32; 3]>,
    pub rot_angle: Option<f32>,
    pub quat: Option<[f32; 4]>,
    pub irot: [f32; 3],
    pub irot_axis: [f32; 3],
    pub irot_angle: f32,
    pub iquat: [f32; 4],
    pub rot_order: i16,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub aspect: [f32; 3],
    pub data: Vec<TransData>,
    pub data_2d: Vec<TransData2D>,
    pub data_ext: Vec<TransDataExtension>,
    pub scene_editable: bool,
    pub report: Option<&'static str>,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            aspect: [1.0, 1.0, 1.0],
            data: Vec::new(),
            data_2d: Vec::new(),
            data_ext: Vec::new(),
            scene_editable: true,
            report: None,
        }
    }
}

fn normalize_m3(m: &mut [[f32; 3]; 3]) {
    for col in m.iter_mut() {
        let len = (col[0] * col[0] + col[1] * col[1] + col[2] * col[2]).sqrt();
        if len > 0.0 {
            col.iter_mut().for_each(|v| *v /= len);
        }
    }
}

/// Shared 2D cursor creation: working location is aspect-scaled.
pub fn create_trans_cursor_2d_impl(t: &mut TransInfo, cursor_location: [f32; 2]) {
    let mut td2d = TransData2D::default();
    td2d.cursor = cursor_location;
    td2d.loc = [
        cursor_location[0] * t.aspect[0],
        cursor_location[1] * t.aspect[1],
        0.0,
    ];
    let mut td = TransData::default();
    td.flag = TD_SELECTED;
    td.center = td2d.loc;
    td.loc = td2d.loc;
    td.iloc = td2d.loc;
    t.data = vec![td];
    t.data_2d = vec![td2d];
}

pub fn recalc_data_cursor_2d_impl(t: &mut TransInfo) -> [f32; 2] {
    let loc = t.data.first().map(|td| td.loc).unwrap_or([0.0; 3]);
    let out = [loc[0] / t.aspect[0], loc[1] / t.aspect[1]];
    if let Some(td2d) = t.data_2d.first_mut() {
        td2d.cursor = out;
    }
    out
}

pub fn create_trans_cursor_image(t: &mut TransInfo, sima_cursor: [f32; 2]) {
    create_trans_cursor_2d_impl(t, sima_cursor);
}
pub fn recalc_data_cursor_image(t: &mut TransInfo) -> [f32; 2] {
    recalc_data_cursor_2d_impl(t)
}

pub fn create_trans_cursor_sequencer(t: &mut TransInfo, mainb: i32, cursor: [f32; 2]) -> bool {
    if mainb != SEQ_DRAW_IMG_IMBUF {
        return false;
    }
    create_trans_cursor_2d_impl(t, cursor);
    true
}
pub fn recalc_data_cursor_sequencer(t: &mut TransInfo) -> [f32; 2] {
    recalc_data_cursor_2d_impl(t)
}

#[derive(Clone, Debug)]
pub struct View3DCursor {
    pub location: [f32; 3],
    pub matrix: [[f32; 3]; 3],
    pub rotation_mode: i16,
    pub rotation_euler: [f32; 3],
    pub rotation_axis: [f32; 3],
    pub rotation_angle: f32,
    pub rotation_quaternion: [f32; 4],
}

impl Default for View3DCursor {
    fn default() -> Self {
        Self {
            location: [0.0; 3],
            matrix: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            rotation_mode: rot_mode::XYZ,
            rotation_euler: [0.0; 3],
            rotation_axis: [0.0, 0.0, 1.0],
            rotation_angle: 0.0,
            rotation_quaternion: [1.0, 0.0, 0.0, 0.0],
        }
    }
}

pub fn create_trans_cursor_view3d(t: &mut TransInfo, cursor: &View3DCursor) -> bool {
    if !t.scene_editable {
        t.report = Some("Cannot create transform on linked data");
        return false;
    }
    let mut td = TransData::default();
    td.flag = TD_SELECTED;
    td.center = cursor.location;
    td.axismtx = cursor.matrix;
    normalize_m3(&mut td.axismtx);
    td.loc = cursor.location;
    td.iloc = cursor.location;

    let mut ext = TransDataExtension::default();
    if cursor.rotation_mode > 0 {
        ext.rot = Some(cursor.rotation_euler);
        ext.irot = cursor.rotation_euler;
    } else if cursor.rotation_mode == rot_mode::AXISANGLE {
        ext.rot_axis = Some(cursor.rotation_axis);
        ext.rot_angle = Some(cursor.rotation_angle);
        ext.irot_angle = cursor.rotation_angle;
        ext.irot_axis = cursor.rotation_axis;
    } else {
        ext.quat = Some(cursor.rotation_quaternion);
        ext.iquat = cursor.rotation_quaternion;
    }
    ext.rot_order = cursor.rotation_mode;
    t.data = vec![td];
    t.data_ext = vec![ext];
    true
}

pub fn recalc_data_cursor_view3d(_t: &TransInfo) -> bool {
    true
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_CURSOR_IMAGE: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "CursorImage",
    flags: tflag::T_POINTS | tflag::T_2D_EDIT,
    has_aftertrans: false,
};
pub const TRANS_CONVERT_TYPE_CURSOR_SEQUENCER: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "CursorSequencer",
    flags: tflag::T_POINTS | tflag::T_2D_EDIT,
    has_aftertrans: false,
};
pub const TRANS_CONVERT_TYPE_CURSOR_3D: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Cursor3D",
    flags: 0,
    has_aftertrans: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aspect_round_trip() {
        let mut t = TransInfo { aspect: [2.0, 0.5, 1.0], ..Default::default() };
        create_trans_cursor_image(&mut t, [0.25, 0.75]);
        assert_eq!(t.data[0].loc, [0.5, 0.375, 0.0]);
        t.data[0].loc = [1.0, 0.5, 0.0];
        assert_eq!(recalc_data_cursor_image(&mut t), [0.5, 1.0]);
    }

    #[test]
    fn sequencer_mode_gate() {
        let mut t = TransInfo::default();
        assert!(!create_trans_cursor_sequencer(&mut t, 0, [0.0, 0.0]));
        assert!(create_trans_cursor_sequencer(&mut t, SEQ_DRAW_IMG_IMBUF, [1.0, 2.0]));
    }

    #[test]
    fn view3d_rotation_modes() {
        let mut t = TransInfo::default();
        let mut c = View3DCursor {
            rotation_mode: rot_mode::AXISANGLE,
            rotation_angle: 1.5,
            ..Default::default()
        };
        assert!(create_trans_cursor_view3d(&mut t, &c));
        assert_eq!(t.data_ext[0].rot_angle, Some(1.5));
        c.rotation_mode = rot_mode::QUAT;
        assert!(create_trans_cursor_view3d(&mut t, &c));
        assert!(t.data_ext[0].quat.is_some());
        t.scene_editable = false;
        assert!(!create_trans_cursor_view3d(&mut t, &c));
        assert!(t.report.is_some());
    }
}
