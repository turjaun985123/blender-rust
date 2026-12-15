//! Rust conversion of `transform_convert_armature.cc`.
//!
//! Edit-mode bone vertices and pose-mode bone transform data: temporary
//! targetless-IK for grab-with-IK, mirror pose bookkeeping, transflag
//! updates, autokey RNA paths and motion-path update decisions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_convert_armature.cc";
pub const ORIGINAL_LINES: u32 = 1804;
pub const STATUS: &str = "written-partial: depsgraph IK solving, pose evaluation and autokey insertion are caller hooks";

pub mod tflag {
    pub const T_EDIT: i32 = 1 << 0;
    pub const T_POINTS: i32 = 1 << 1;
    pub const T_PROP_EDIT: i32 = 1 << 4;
    pub const T_AUTOIK: i32 = 1 << 10;
}
pub const TD_SELECTED: i32 = 1 << 0;
pub const TD_USEQUAT: i32 = 1 << 1;
pub const TD_SINGLE_SCALE: i32 = 1 << 3;
pub const TD_INDIVIDUAL_SCALE: i32 = 1 << 4;
pub const TD_PBONE_LOCAL_MTX_P: i32 = 1 << 17;
pub const TD_PBONE_LOCAL_MTX_C: i32 = 1 << 18;
pub const SELECT: i32 = 1;
pub const BONE_SELECTED: i32 = 1 << 0;
pub const BONE_ROOTSEL: i32 = 1 << 1;
pub const BONE_TIPSEL: i32 = 1 << 2;
pub const BONE_CONNECTED: i32 = 1 << 4;
pub const BONE_HIDDEN_P: i32 = 1 << 5;
pub const PCHAN_HAS_IK: i32 = 1 << 0;
pub const PCHAN_HAS_NO_TARGET: i32 = 1 << 1;
pub const MOTIONPATH_BAKE_HAS_PATHS: i32 = 1 << 0;
pub const V3D_AROUND_LOCAL_ORIGINS: i16 = 2;

pub mod ik_flag {
    pub const TIP: i32 = 1 << 0;
    pub const TEMP: i32 = 1 << 1;
    pub const AUTO: i32 = 1 << 2;
    pub const POS: i32 = 1 << 3;
}

#[derive(Clone, Debug, Default)]
pub struct KinematicConstraint {
    pub flag: i32,
    pub chain_count: i32,
    pub has_target: bool,
    pub target_is_armature_without_subtarget: bool,
    pub disabled: bool,
    pub enforce: f32,
    pub temporary: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PoseChannel {
    pub name: String,
    pub bone_index: usize,
    pub loc: [f32; 3],
    pub rot_euler: [f32; 3],
    pub rot_quat: [f32; 4],
    pub scale: [f32; 3],
    pub rot_mode: i16,
    pub constflag: i32,
    pub constraints: Vec<KinematicConstraint>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub transflag: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Bone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub flag: i32,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub layer_visible: bool,
}

#[derive(Clone, Debug, Default)]
pub struct EditBone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub rad_head: f32,
    pub rad_tail: f32,
    pub roll: f32,
    pub dist: f32,
    pub xwidth: f32,
    pub zwidth: f32,
    pub flag: i32,
    pub parent: Option<usize>,
    pub connected: bool,
    pub hidden: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BoneInitData {
    pub bone_index: usize,
    pub tail: [f32; 3],
    pub rad_head: f32,
    pub rad_tail: f32,
    pub roll: f32,
    pub head: [f32; 3],
    pub dist: f32,
    pub xwidth: f32,
    pub zwidth: f32,
}

impl BoneInitData {
    pub fn capture(index: usize, eb: &EditBone) -> Self {
        Self {
            bone_index: index,
            tail: eb.tail,
            rad_head: eb.rad_head,
            rad_tail: eb.rad_tail,
            roll: eb.roll,
            head: eb.head,
            dist: eb.dist,
            xwidth: eb.xwidth,
            zwidth: eb.zwidth,
        }
    }
    pub fn restore(&self, eb: &mut EditBone) {
        eb.tail = self.tail;
        eb.rad_head = self.rad_head;
        eb.rad_tail = self.rad_tail;
        eb.roll = self.roll;
        eb.head = self.head;
        eb.dist = self.dist;
        eb.xwidth = self.xwidth;
        eb.zwidth = self.zwidth;
    }
}

#[derive(Clone, Debug, Default)]
pub struct PoseInitDataMirror {
    pub pchan_index: usize,
    pub mirror_index: Option<usize>,
    pub loc: [f32; 3],
    pub rot_quat: [f32; 4],
    pub scale: [f32; 3],
}

pub fn motionpath_need_update_pose(autokey_can_key: bool, path_bakeflag: i32) -> bool {
    autokey_can_key && path_bakeflag & MOTIONPATH_BAKE_HAS_PATHS != 0
}

pub fn has_targetless_ik(pchan: &PoseChannel) -> Option<usize> {
    pchan.constraints.iter().position(|con| {
        !con.disabled
            && con.enforce != 0.0
            && (!con.has_target || con.target_is_armature_without_subtarget)
    })
}

pub fn add_temporary_ik_constraint(
    pchan: &mut PoseChannel,
    targetless: Option<&KinematicConstraint>,
) -> usize {
    pchan.constflag |= PCHAN_HAS_IK | PCHAN_HAS_NO_TARGET;
    let mut data = targetless.cloned().unwrap_or(KinematicConstraint {
        flag: ik_flag::TIP,
        enforce: 1.0,
        ..Default::default()
    });
    data.flag |= ik_flag::TEMP | ik_flag::AUTO | ik_flag::POS;
    data.temporary = true;
    data.disabled = false;
    if data.enforce == 0.0 {
        data.enforce = 1.0;
    }
    pchan.constraints.push(data);
    pchan.constraints.len() - 1
}

/// Grab-with-IK: a selected bone without targetless IK gets a temporary
/// one so translation drags the chain. Returns 1 when added.
pub fn pose_grab_with_ik_add(pchans: &mut [PoseChannel], index: usize) -> i16 {
    if has_targetless_ik(&pchans[index]).is_some() {
        return 0;
    }
    add_temporary_ik_constraint(&mut pchans[index], None);
    1
}

pub fn pose_grab_with_ik_children(
    pchans: &mut [PoseChannel],
    bones: &[Bone],
    bone_index: usize,
) -> i16 {
    let mut added = 0;
    for &child in &bones[bone_index].children.clone() {
        if bones[child].flag & BONE_SELECTED != 0 {
            if let Some(pi) = pchans.iter().position(|p| p.bone_index == child) {
                added += pose_grab_with_ik_add(pchans, pi);
            }
        }
        added += pose_grab_with_ik_children(pchans, bones, child);
    }
    added
}

pub fn pose_grab_with_ik(pchans: &mut [PoseChannel], bones: &[Bone]) -> i16 {
    let mut added = 0;
    for (bi, bone) in bones.iter().enumerate() {
        if bone.parent.is_none() {
            if bone.flag & BONE_SELECTED != 0 {
                if let Some(pi) = pchans.iter().position(|p| p.bone_index == bi) {
                    added += pose_grab_with_ik_add(pchans, pi);
                }
            }
            added += pose_grab_with_ik_children(pchans, bones, bi);
        }
    }
    added
}

pub fn pose_grab_with_ik_clear(pchans: &mut [PoseChannel]) {
    for pchan in pchans.iter_mut() {
        pchan.constraints.retain(|c| !c.temporary);
        if has_targetless_ik(pchan).is_none() {
            pchan.constflag &= !(PCHAN_HAS_IK | PCHAN_HAS_NO_TARGET);
        }
    }
}

/// Mirror counterpart by `.L`/`.R` (also `_L`/`_R`, `Left`/`Right`) naming.
pub fn mirror_bone_name(name: &str) -> Option<String> {
    for (a, b) in [
        (".L", ".R"),
        (".R", ".L"),
        ("_L", "_R"),
        ("_R", "_L"),
        ("Left", "Right"),
        ("Right", "Left"),
        (".l", ".r"),
        (".r", ".l"),
    ] {
        if let Some(stem) = name.strip_suffix(a) {
            return Some(format!("{stem}{b}"));
        }
    }
    None
}

pub fn pose_mirror_info_init(pchans: &[PoseChannel]) -> Vec<PoseInitDataMirror> {
    pchans
        .iter()
        .enumerate()
        .map(|(i, p)| PoseInitDataMirror {
            pchan_index: i,
            mirror_index: mirror_bone_name(&p.name)
                .and_then(|n| pchans.iter().position(|q| q.name == n)),
            loc: p.loc,
            rot_quat: p.rot_quat,
            scale: p.scale,
        })
        .collect()
}

pub fn pose_mirror_info_restore(pid: &[PoseInitDataMirror], pchans: &mut [PoseChannel]) {
    for entry in pid {
        if let Some(p) = pchans.get_mut(entry.pchan_index) {
            p.loc = entry.loc;
            p.rot_quat = entry.rot_quat;
            p.scale = entry.scale;
        }
    }
}

/// Mirror a pose channel across the local X axis.
pub fn mirror_pose_channel(src: &PoseChannel, dst: &mut PoseChannel) {
    dst.loc = [-src.loc[0], src.loc[1], src.loc[2]];
    dst.rot_quat = [src.rot_quat[0], src.rot_quat[1], -src.rot_quat[2], -src.rot_quat[3]];
    dst.rot_euler = [src.rot_euler[0], -src.rot_euler[1], -src.rot_euler[2]];
    dst.scale = src.scale;
}

pub fn pose_transform_mirror_update(
    pid: &[PoseInitDataMirror],
    pchans: &mut [PoseChannel],
    selected: &[bool],
) {
    for entry in pid {
        if !selected.get(entry.pchan_index).copied().unwrap_or(false) {
            continue;
        }
        if let Some(mi) = entry.mirror_index {
            if mi != entry.pchan_index {
                let src = pchans[entry.pchan_index].clone();
                mirror_pose_channel(&src, &mut pchans[mi]);
            }
        }
    }
}

pub fn restore_mirror_pose_bones(pid: &[PoseInitDataMirror], pchans: &mut [PoseChannel]) {
    pose_mirror_info_restore(pid, pchans);
}

#[derive(Clone, Debug)]
pub struct TransData {
    pub pchan_index: usize,
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub ival: f32,
}

#[derive(Clone, Debug, Default)]
pub struct TransDataContainer {
    pub data: Vec<TransData>,
    pub bone_init: Vec<BoneInitData>,
    pub mirror_init: Vec<PoseInitDataMirror>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TfmMode {
    Translation,
    Rotation,
    Resize,
    BoneEnvelope,
    BoneRoll,
    Other,
}

#[derive(Clone, Debug)]
pub struct TransInfo {
    pub flag: i32,
    pub mode: TfmMode,
    pub around: i16,
    pub mirror_pose: bool,
    pub auto_ik: bool,
    pub state_cancel: bool,
    pub containers: Vec<TransDataContainer>,
}

impl Default for TransInfo {
    fn default() -> Self {
        Self {
            flag: 0,
            mode: TfmMode::Translation,
            around: 0,
            mirror_pose: false,
            auto_ik: false,
            state_cancel: false,
            containers: Vec::new(),
        }
    }
}

pub fn add_pose_transdata(
    tc: &mut TransDataContainer,
    pchan_index: usize,
    pchan: &PoseChannel,
    bone: &Bone,
    mode: TfmMode,
) {
    let mut flag = TD_SELECTED;
    if pchan.rot_mode == 0 {
        flag |= TD_USEQUAT;
    }
    if mode == TfmMode::Resize {
        flag |= TD_INDIVIDUAL_SCALE;
    }
    tc.data.push(TransData {
        pchan_index,
        iloc: pchan.loc,
        center: bone.head,
        flag,
        ival: 0.0,
    });
}

pub fn free_pose_transdata(tc: &mut TransDataContainer) {
    tc.data.clear();
    tc.mirror_init.clear();
}

/// `createTransPose` for one armature object.
pub fn create_trans_pose(
    t: &mut TransInfo,
    pchans: &mut [PoseChannel],
    bones: &[Bone],
) -> usize {
    let mut tc = TransDataContainer::default();
    if t.mode == TfmMode::Translation && t.auto_ik {
        pose_grab_with_ik(pchans, bones);
    }
    if t.mirror_pose {
        tc.mirror_init = pose_mirror_info_init(pchans);
    }
    for (pi, pchan) in pchans.iter().enumerate() {
        if let Some(bone) = bones.get(pchan.bone_index) {
            if bone.flag & BONE_SELECTED != 0 && bone.flag & BONE_HIDDEN_P == 0 {
                add_pose_transdata(&mut tc, pi, pchan, bone, t.mode);
            }
        }
    }
    let n = tc.data.len();
    t.containers = vec![tc];
    n
}

pub fn free_bone_init_data(tc: &mut TransDataContainer) {
    tc.bone_init.clear();
}

/// Edit-mode entries: head and/or tail per selected bone part.
#[derive(Clone, Debug)]
pub struct EditTransData {
    pub bone_index: usize,
    pub is_tail: bool,
    pub iloc: [f32; 3],
    pub center: [f32; 3],
    pub flag: i32,
    pub ival: f32,
}

pub fn create_trans_armature_verts(
    t: &TransInfo,
    edit_bones: &[EditBone],
) -> (Vec<EditTransData>, Vec<BoneInitData>) {
    let mut out = Vec::new();
    let mut init = Vec::new();
    for (i, eb) in edit_bones.iter().enumerate() {
        if eb.hidden {
            continue;
        }
        let root_sel = eb.flag & BONE_ROOTSEL != 0;
        let tip_sel = eb.flag & BONE_TIPSEL != 0;
        let whole = eb.flag & BONE_SELECTED != 0;
        if !root_sel && !tip_sel && !whole {
            continue;
        }
        init.push(BoneInitData::capture(i, eb));
        let center = if t.around == V3D_AROUND_LOCAL_ORIGINS {
            eb.head
        } else {
            [
                (eb.head[0] + eb.tail[0]) * 0.5,
                (eb.head[1] + eb.tail[1]) * 0.5,
                (eb.head[2] + eb.tail[2]) * 0.5,
            ]
        };
        let ival = match t.mode {
            TfmMode::BoneEnvelope => eb.dist,
            TfmMode::BoneRoll => eb.roll,
            _ => 0.0,
        };
        if root_sel || whole {
            out.push(EditTransData {
                bone_index: i,
                is_tail: false,
                iloc: eb.head,
                center,
                flag: TD_SELECTED,
                ival,
            });
        }
        if tip_sel || whole {
            out.push(EditTransData {
                bone_index: i,
                is_tail: true,
                iloc: eb.tail,
                center,
                flag: TD_SELECTED,
                ival,
            });
        }
    }
    (out, init)
}

pub fn restore_bones(init: &[BoneInitData], edit_bones: &mut [EditBone]) {
    for entry in init {
        if let Some(eb) = edit_bones.get_mut(entry.bone_index) {
            entry.restore(eb);
        }
    }
}

/// Flush edit-bone positions; connected children follow the parent tail.
pub fn recalc_data_edit_armature(
    data: &[EditTransData],
    new_locs: &[[f32; 3]],
    edit_bones: &mut [EditBone],
) {
    for (td, loc) in data.iter().zip(new_locs.iter()) {
        if let Some(eb) = edit_bones.get_mut(td.bone_index) {
            if td.is_tail {
                eb.tail = *loc;
            } else {
                eb.head = *loc;
            }
        }
    }
    // Connected bones keep head == parent tail.
    for i in 0..edit_bones.len() {
        if edit_bones[i].connected {
            if let Some(parent) = edit_bones[i].parent {
                let tail = edit_bones[parent].tail;
                edit_bones[i].head = tail;
            }
        }
    }
}

/// RNA paths autokey should key for a mode, per selected channel.
pub fn get_affected_rna_paths_from_transform_mode(
    mode: TfmMode,
    pchan_name: &str,
    rot_mode: i16,
) -> Vec<String> {
    let base = format!("pose.bones[\"{pchan_name}\"]");
    match mode {
        TfmMode::Translation => vec![format!("{base}.location")],
        TfmMode::Rotation => {
            if rot_mode == 0 {
                vec![format!("{base}.rotation_quaternion")]
            } else if rot_mode == -1 {
                vec![
                    format!("{base}.rotation_axis_angle"),
                ]
            } else {
                vec![format!("{base}.rotation_euler")]
            }
        }
        TfmMode::Resize => vec![format!("{base}.scale")],
        _ => vec![
            format!("{base}.location"),
            format!("{base}.rotation_quaternion"),
            format!("{base}.scale"),
        ],
    }
}

pub fn autokeyframe_pose(
    t: &TransInfo,
    pchans: &[PoseChannel],
    bones: &[Bone],
) -> Vec<String> {
    let mut paths = Vec::new();
    for pchan in pchans {
        if bones
            .get(pchan.bone_index)
            .map(|b| b.flag & BONE_SELECTED != 0)
            .unwrap_or(false)
        {
            paths.extend(get_affected_rna_paths_from_transform_mode(
                t.mode,
                &pchan.name,
                pchan.rot_mode,
            ));
        }
    }
    paths
}

/// Flush pose locations and mirror update.
pub fn recalc_data_pose(t: &mut TransInfo, pchans: &mut [PoseChannel], new_locs: &[[f32; 3]]) {
    let selected: Vec<bool> = {
        let mut sel = vec![false; pchans.len()];
        for tc in &t.containers {
            for td in &tc.data {
                if td.pchan_index < sel.len() {
                    sel[td.pchan_index] = true;
                }
            }
        }
        sel
    };
    let mut iter = new_locs.iter();
    for tc in &t.containers {
        for td in &tc.data {
            if let (Some(loc), Some(p)) = (iter.next(), pchans.get_mut(td.pchan_index)) {
                p.loc = *loc;
            }
        }
    }
    if t.mirror_pose {
        if let Some(tc) = t.containers.first() {
            let pid = tc.mirror_init.clone();
            pose_transform_mirror_update(&pid, pchans, &selected);
        }
    }
}

pub fn pose_channel_children_clear_transflag(pchans: &mut [PoseChannel], index: usize) {
    let children = pchans[index].children.clone();
    for child in children {
        pchans[child].transflag = 0;
        pose_channel_children_clear_transflag(pchans, child);
    }
}

/// Mark which channels the transform touches (selected plus descendants for
/// rotation/scale around local origins).
pub fn transform_convert_pose_transflags_update(
    pchans: &mut [PoseChannel],
    bones: &[Bone],
    mode: TfmMode,
    around: i16,
) {
    for p in pchans.iter_mut() {
        p.transflag = 0;
    }
    for (pi, pchan) in pchans.iter().enumerate() {
        let _ = pi;
        let _ = pchan;
    }
    let selected: Vec<usize> = pchans
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            bones
                .get(p.bone_index)
                .map(|b| b.flag & BONE_SELECTED != 0)
                .unwrap_or(false)
        })
        .map(|(i, _)| i)
        .collect();
    for pi in selected {
        pchans[pi].transflag |= TD_SELECTED;
        if mode != TfmMode::Translation || around == V3D_AROUND_LOCAL_ORIGINS {
            fn mark(pchans: &mut [PoseChannel], index: usize) {
                for child in pchans[index].children.clone() {
                    pchans[child].transflag |= TD_PBONE_LOCAL_MTX_C;
                    mark(pchans, child);
                }
            }
            mark(pchans, pi);
        }
    }
}

/// Apply targetless IK result back to channel locations (stand-in: the
/// solver hook supplies solved locations).
pub fn apply_targetless_ik(
    pchans: &mut [PoseChannel],
    solved: &[(usize, [f32; 3])],
) -> i16 {
    let mut applied = 0;
    for &(index, loc) in solved {
        if let Some(p) = pchans.get_mut(index) {
            if has_targetless_ik(p).is_some()
                || p.constraints.iter().any(|c| c.temporary)
            {
                p.loc = loc;
                applied += 1;
            }
        }
    }
    applied
}

/// After-transform: clear temporary IK, decide motion-path update.
pub fn special_aftertrans_update_pose(
    t: &TransInfo,
    pchans: &mut [PoseChannel],
    autokey_can_key: bool,
    path_bakeflag: i32,
) -> bool {
    pose_grab_with_ik_clear(pchans);
    !t.state_cancel && motionpath_need_update_pose(autokey_can_key, path_bakeflag)
}

#[derive(Clone, Copy, Debug)]
pub struct TransConvertTypeInfo {
    pub name: &'static str,
    pub flags: i32,
    pub has_aftertrans: bool,
}

pub const TRANS_CONVERT_TYPE_EDIT_ARMATURE: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "EditArmature",
    flags: tflag::T_EDIT | tflag::T_POINTS,
    has_aftertrans: false,
};
pub const TRANS_CONVERT_TYPE_POSE: TransConvertTypeInfo = TransConvertTypeInfo {
    name: "Pose",
    flags: 0,
    has_aftertrans: true,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Vec<PoseChannel>, Vec<Bone>) {
        let bones = vec![
            Bone {
                name: "Arm.L".into(),
                head: [0.0; 3],
                tail: [1.0, 0.0, 0.0],
                flag: BONE_SELECTED,
                parent: None,
                children: vec![1],
                layer_visible: true,
            },
            Bone {
                name: "Arm.R".into(),
                head: [0.0; 3],
                tail: [-1.0, 0.0, 0.0],
                flag: 0,
                parent: Some(0),
                children: vec![],
                layer_visible: true,
            },
        ];
        let pchans = vec![
            PoseChannel {
                name: "Arm.L".into(),
                bone_index: 0,
                rot_quat: [1.0, 0.0, 0.0, 0.0],
                scale: [1.0; 3],
                children: vec![1],
                ..Default::default()
            },
            PoseChannel {
                name: "Arm.R".into(),
                bone_index: 1,
                rot_quat: [1.0, 0.0, 0.0, 0.0],
                scale: [1.0; 3],
                parent: Some(0),
                ..Default::default()
            },
        ];
        (pchans, bones)
    }

    #[test]
    fn grab_with_ik_adds_and_clears_temp() {
        let (mut pchans, bones) = fixture();
        assert_eq!(pose_grab_with_ik(&mut pchans, &bones), 1);
        assert!(pchans[0].constraints.iter().any(|c| c.temporary));
        pose_grab_with_ik_clear(&mut pchans);
        assert!(pchans[0].constraints.is_empty());
        assert_eq!(pchans[0].constflag & PCHAN_HAS_IK, 0);
    }

    #[test]
    fn mirror_name_and_update() {
        assert_eq!(mirror_bone_name("Arm.L").as_deref(), Some("Arm.R"));
        let (mut pchans, _bones) = fixture();
        pchans[0].loc = [1.0, 2.0, 3.0];
        let pid = pose_mirror_info_init(&pchans);
        pose_transform_mirror_update(&pid, &mut pchans, &[true, false]);
        assert_eq!(pchans[1].loc, [-1.0, 2.0, 3.0]);
    }

    #[test]
    fn edit_verts_and_connected_flush() {
        let t = TransInfo::default();
        let mut ebs = vec![
            EditBone {
                name: "A".into(),
                head: [0.0; 3],
                tail: [1.0, 0.0, 0.0],
                flag: BONE_SELECTED,
                ..Default::default()
            },
            EditBone {
                name: "B".into(),
                head: [1.0, 0.0, 0.0],
                tail: [2.0, 0.0, 0.0],
                parent: Some(0),
                connected: true,
                ..Default::default()
            },
        ];
        let (data, init) = create_trans_armature_verts(&t, &ebs);
        assert_eq!(data.len(), 2);
        recalc_data_edit_armature(&data, &[[0.0; 3], [1.5, 0.0, 0.0]], &mut ebs);
        assert_eq!(ebs[1].head, [1.5, 0.0, 0.0]);
        restore_bones(&init, &mut ebs);
        assert_eq!(ebs[0].tail, [1.0, 0.0, 0.0]);
    }

    #[test]
    fn rna_paths_by_mode() {
        assert_eq!(
            get_affected_rna_paths_from_transform_mode(TfmMode::Translation, "Arm.L", 0),
            vec!["pose.bones[\"Arm.L\"].location".to_string()]
        );
        assert!(motionpath_need_update_pose(true, MOTIONPATH_BAKE_HAS_PATHS));
        assert!(!motionpath_need_update_pose(false, MOTIONPATH_BAKE_HAS_PATHS));
    }
}
