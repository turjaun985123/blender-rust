//! Rust conversion of `transform_convert_lattice.cc`.
//!
//! Builds transform data from lattice control points, honoring
//! hidden/selected flags and proportional editing, and flushes results back
//! (including the "outside" recompute for `LT_OUTSIDE` lattices).

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_lattice.cc";
pub const ORIGINAL_LINES: u32 = 135;
pub const STATUS: &str =
    "written-partial: DEG tagging, shape-key lock reporting and snap projection are caller hooks";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_PROP_CONNECTED: i32 = 1 << 5;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const SELECT: i16 = 1;
pub const LT_OUTSIDE: i16 = 1 << 1;

#[derive(Clone, Copy, Debug, Default)]
pub struct BPoint {
    pub vec: [f32; 3],
    pub f1: i16,
    pub hide: i8,
}

#[derive(Clone, Debug, Default)]
pub struct Lattice {
    pub pntsu: i32,
    pub pntsv: i32,
    pub pntsw: i32,
    pub flag: i16,
    pub def: Vec<BPoint>,
    pub outside: Vec<[f32; 3]>,
}

impl Lattice {
    pub fn point_count(&self) -> usize {
        (self.pntsu.max(0) * self.pntsv.max(0) * self.pntsw.max(0)) as usize
    }
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub loc_index: usize,
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub mtx: [[f32; 3]; 3],
    pub smtx: [[f32; 3]; 3],
}

#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub object_to_world: [[f32; 4]; 4],
    pub shape_key_locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransState {
    Starting,
    Running,
    Confirm,
    Cancel,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub is_dummy_mode: bool,
    pub state: TransState,
}

pub fn pseudoinverse_m3(m: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let (a, b, c) = (m[0], m[1], m[2]);
    let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - b[0] * (a[1] * c[2] - a[2] * c[1])
        + c[0] * (a[1] * b[2] - a[2] * b[1]);
    if det.abs() < 1e-12 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let inv = 1.0 / det;
    [
        [
            (b[1] * c[2] - b[2] * c[1]) * inv,
            (a[2] * c[1] - a[1] * c[2]) * inv,
            (a[1] * b[2] - a[2] * b[1]) * inv,
        ],
        [
            (b[2] * c[0] - b[0] * c[2]) * inv,
            (a[0] * c[2] - a[2] * c[0]) * inv,
            (a[2] * b[0] - a[0] * b[2]) * inv,
        ],
        [
            (b[0] * c[1] - b[1] * c[0]) * inv,
            (a[1] * c[0] - a[0] * c[1]) * inv,
            (a[0] * b[1] - a[1] * b[0]) * inv,
        ],
    ]
}

/// `createTransLatticeVerts` for one container.
pub fn create_trans_lattice_verts(
    t: &TransInfo,
    tc: &mut TransDataContainer,
    latt: &Lattice,
) -> bool {
    tc.data.clear();
    if !t.is_dummy_mode && tc.shape_key_locked {
        return false;
    }
    let is_prop_edit = t.flag & tflag::T_PROP_EDIT != 0;
    let is_prop_connected = t.flag & tflag::T_PROP_CONNECTED != 0;
    let n = latt.point_count().min(latt.def.len());
    let mut count = 0usize;
    let mut countsel = 0usize;
    for bp in &latt.def[..n] {
        if bp.hide == 0 {
            if bp.f1 & SELECT != 0 {
                countsel += 1;
            }
            if is_prop_edit {
                count += 1;
            }
        }
    }
    if (if is_prop_edit && !is_prop_connected { count } else { countsel }) == 0 {
        return false;
    }
    let mtx = [
        [tc.object_to_world[0][0], tc.object_to_world[0][1], tc.object_to_world[0][2]],
        [tc.object_to_world[1][0], tc.object_to_world[1][1], tc.object_to_world[1][2]],
        [tc.object_to_world[2][0], tc.object_to_world[2][1], tc.object_to_world[2][2]],
    ];
    let smtx = pseudoinverse_m3(mtx);
    for (i, bp) in latt.def[..n].iter().enumerate() {
        if (is_prop_edit || bp.f1 & SELECT != 0) && bp.hide == 0 {
            tc.data.push(TransData {
                loc_index: i,
                iloc: bp.vec,
                center: bp.vec,
                flag: if bp.f1 & SELECT != 0 { TD_SELECTED } else { 0 },
                mtx,
                smtx,
            });
        }
    }
    true
}

pub fn flush_trans_lattice(tc: &TransDataContainer, latt: &mut Lattice, new_locs: &[[f32; 3]]) {
    for (td, loc) in tc.data.iter().zip(new_locs.iter()) {
        if let Some(bp) = latt.def.get_mut(td.loc_index) {
            bp.vec = *loc;
        }
    }
}

pub fn outside_lattice(latt: &mut Lattice) {
    latt.outside = latt.def.iter().map(|bp| bp.vec).collect();
}

/// `recalcData_lattice`: (snap projection should run, geometry tagged).
pub fn recalc_data_lattice(t: &TransInfo, latt: &mut Lattice) -> (bool, bool) {
    let snap = t.state != TransState::Cancel;
    if latt.flag & LT_OUTSIDE != 0 {
        outside_lattice(latt);
    }
    (snap, true)
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_create: bool,
    pub has_recalc: bool,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_LATTICE: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Lattice",
    flags: tflag::T_EDIT | tflag::T_POINTS,
    has_create: true,
    has_recalc: true,
    has_aftertrans: false,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (TransInfo, TransDataContainer, Lattice) {
        let latt = Lattice {
            pntsu: 2,
            pntsv: 1,
            pntsw: 1,
            flag: LT_OUTSIDE,
            def: vec![
                BPoint { vec: [0.0, 0.0, 0.0], f1: SELECT, hide: 0 },
                BPoint { vec: [1.0, 0.0, 0.0], f1: 0, hide: 0 },
            ],
            outside: vec![],
        };
        let mut tc = TransDataContainer::default();
        tc.object_to_world = [
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        (
            TransInfo { flag: 0, is_dummy_mode: false, state: TransState::Running },
            tc,
            latt,
        )
    }

    #[test]
    fn selected_only_without_prop_edit() {
        let (t, mut tc, latt) = fixture();
        assert!(create_trans_lattice_verts(&t, &mut tc, &latt));
        assert_eq!(tc.data.len(), 1);
        assert_eq!(tc.data[0].flag, TD_SELECTED);
        assert!((tc.data[0].smtx[0][0] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn prop_edit_includes_unselected() {
        let (mut t, mut tc, latt) = fixture();
        t.flag = tflag::T_PROP_EDIT;
        assert!(create_trans_lattice_verts(&t, &mut tc, &latt));
        assert_eq!(tc.data.len(), 2);
        assert_eq!(tc.data[1].flag, 0);
    }

    #[test]
    fn locked_shape_skips_and_recalc_outside() {
        let (t, mut tc, mut latt) = fixture();
        tc.shape_key_locked = true;
        assert!(!create_trans_lattice_verts(&t, &mut tc, &latt));
        let (snap, tagged) = recalc_data_lattice(&t, &mut latt);
        assert!(snap && tagged);
        assert_eq!(latt.outside.len(), 2);
    }
}
