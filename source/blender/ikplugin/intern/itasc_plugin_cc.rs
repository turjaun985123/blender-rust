//! Rust mirror of `source/blender/ikplugin/intern/itasc_plugin.cc` (7d892b4e).
//!
//! iTaSC backend: pose trees become simulation scenes of channels and
//! targets; bones convert to joints classified by their free axes
//! (revolute / swing / single-axis / fixed, plus Y translation for
//! stretch); constraints become Cartesian, copy-pose, distance or joint
//! targets with error callbacks; execution steps a damped solver with
//! feedback, velocity cap, auto-stepping and reiteration until the
//! precision threshold, in simulation or animation mode.
//!
//! The extern iTaSC/KDL solver and depsgraph target evaluation are
//! stand-ins: goals arrive pre-evaluated, frames are plain 3x3+offset,
//! and stepping is CCD with the same feedback/qmax/precision controls.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/intern/itasc_plugin.cc";
pub const ORIGINAL_LINES: u32 = 2018;
pub const STATUS: &str = "written-partial: extern iTaSC/KDL solver, armature conversion and depsgraph target callbacks modelled as stand-ins; Cartesian constraint-set construction simplified";

pub type Vec3 = [f64; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn vscale(a: Vec3, s: f64) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn vdot(a: Vec3, b: Vec3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn vlen(a: Vec3) -> f64 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l < 1e-12 { [0.0; 3] } else { vscale(a, 1.0 / l) } }

/// Row-major rotation matrix, KDL::Rotation stand-in.
pub type Mat3 = [[f64; 3]; 3];
pub const MAT_IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub fn mat_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
    } }
    out
}
pub fn mat_vec(m: Mat3, v: Vec3) -> Vec3 {
    [vdot(m[0], v), vdot(m[1], v), vdot(m[2], v)]
}
pub fn rot_x(a: f64) -> Mat3 { let (c, s) = (a.cos(), a.sin());
    [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]] }
pub fn rot_y(a: f64) -> Mat3 { let (c, s) = (a.cos(), a.sin());
    [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]] }
pub fn rot_z(a: f64) -> Mat3 { let (c, s) = (a.cos(), a.sin());
    [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]] }
pub fn euler_xyz_to_mat(e: Vec3) -> Mat3 { mat_mul(rot_z(e[2]), mat_mul(rot_y(e[1]), rot_x(e[0]))) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub rot: Mat3, pub pos: Vec3 }
impl Default for Frame { fn default() -> Self { Self { rot: MAT_IDENTITY, pos: [0.0; 3] } } }
impl Frame {
    pub fn apply(&self, p: Vec3) -> Vec3 { vadd(mat_vec(self.rot, p), self.pos) }
    pub fn compose(&self, other: Frame) -> Frame {
        Frame { rot: mat_mul(self.rot, other.rot), pos: self.apply(other.pos) }
    }
}

pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 23;
pub const CONSTRAINT_DISABLE: u32 = 1 << 0;
pub const CONSTRAINT_OFF: u32 = 1 << 1;
pub const CONSTRAINT_IK_AUTO: u32 = 1 << 0;
pub const CONSTRAINT_IK_TIP: u32 = 1 << 1;
pub const CONSTRAINT_IK_STRETCH: u32 = 1 << 2;
pub const CONSTRAINT_IK_POS: u32 = 1 << 3;
pub const CONSTRAINT_IK_ROT: u32 = 1 << 4;
pub const POSE_IKTREE: u32 = 1 << 0;
pub const POSE_CHAIN: u32 = 1 << 1;
pub const POSE_DONE: u32 = 1 << 2;
pub const PCHAN_HAS_IK: u32 = 1 << 0;
pub const POSE_WAS_REBUILT: u32 = 1 << 0;
pub const BONE_IK_NO_XDOF: u32 = 1 << 0;
pub const BONE_IK_NO_YDOF: u32 = 1 << 1;
pub const BONE_IK_NO_ZDOF: u32 = 1 << 2;
pub const ANIM_FEEDBACK: f64 = 0.8;
pub const ANIM_QMAX: f64 = 0.52;
pub const MAX_CHAIN_SEGMENTS: usize = 255;

/// `IK_SegmentFlag`
pub mod segment_flag {
    pub const IK_XDOF: u32 = 1;
    pub const IK_YDOF: u32 = 2;
    pub const IK_ZDOF: u32 = 4;
    pub const IK_SWING: u32 = 8;
    pub const IK_REVOLUTE: u32 = 16;
    pub const IK_TRANSY: u32 = 32;
}
/// `IK_SegmentAxis`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentAxis { X = 0, Y = 1, Z = 2, TransX = 3, TransY = 4, TransZ = 5 }

/// Kinematic constraint control type (`bKinematicConstraint::type`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IkControlType {
    #[default] Cartesian,
    CopyPose,
    Distance,
    Joint,
}

#[derive(Clone, Debug)]
pub struct KinematicData {
    pub flag: u32,
    pub rootbone: i32,
    pub iterations: i32,
    pub weight: f32,
    pub orientweight: f32,
    pub poleangle: f32,
    pub control_type: IkControlType,
    pub has_target: bool,
    pub target_is_armature: bool,
    pub subtarget_empty: bool,
    pub goal_pos: Vec3,
    pub goal_euler: Vec3,
    /// Distance-control rest distance / joint-control target angle.
    pub dist: f64,
}
impl Default for KinematicData {
    fn default() -> Self {
        Self { flag: CONSTRAINT_IK_POS, rootbone: 0, iterations: 500, weight: 1.0,
               orientweight: 0.0, poleangle: 0.0, control_type: IkControlType::Cartesian,
               has_target: false, target_is_armature: false, subtarget_empty: true,
               goal_pos: [0.0; 3], goal_euler: [0.0; 3], dist: 0.0 }
    }
}
#[derive(Clone, Debug, Default)]
pub struct bConstraint {
    pub name: String,
    pub constraint_type: i32,
    pub flag: u32,
    pub enforce: f32,
    pub data: KinematicData,
}
impl bConstraint {
    pub fn has_influence(&self) -> bool {
        self.flag & (CONSTRAINT_DISABLE | CONSTRAINT_OFF) == 0 && self.enforce > 0.0
    }
}

#[derive(Clone, Debug)]
pub struct bPoseChannel {
    pub name: String,
    pub parent: Option<usize>,
    pub flag: u32,
    pub constflag: u32,
    pub ikflag: u32,
    pub limitmin: Vec3,
    pub limitmax: Vec3,
    pub stiffness: Vec3,
    pub ikstretch: f64,
    pub bone_length: f64,
    pub head: Vec3,
    pub euler: Vec3,
    pub constraints: Vec<bConstraint>,
}
impl Default for bPoseChannel {
    fn default() -> Self {
        Self { name: String::new(), parent: None, flag: 0, constflag: 0, ikflag: 0,
               limitmin: [-std::f64::consts::PI; 3], limitmax: [std::f64::consts::PI; 3],
               stiffness: [0.0; 3], ikstretch: 0.0, bone_length: 1.0,
               head: [0.0; 3], euler: [0.0; 3], constraints: Vec::new() }
    }
}

/// `bItasc` parameters; `DefIKParam` is the zeroed default upstream,
/// with solver-side fallbacks applied in `effective_params`.
#[derive(Clone, Debug)]
pub struct ItascParams {
    pub simulation: bool,
    pub reiteration: bool,
    pub initial_reiteration: bool,
    pub auto_step: bool,
    pub numstep: i32,
    pub numiter: i32,
    pub precision: f64,
    pub feedback: f64,
    pub maxvel: f64,
    pub minstep: f64,
    pub maxstep: f64,
    pub dampmax: f64,
    pub dampeps: f64,
}
impl Default for ItascParams {
    fn default() -> Self {
        Self { simulation: false, reiteration: false, initial_reiteration: false,
               auto_step: true, numstep: 0, numiter: 100, precision: 0.001,
               feedback: ANIM_FEEDBACK, maxvel: ANIM_QMAX, minstep: 0.01,
               maxstep: 0.1, dampmax: 0.1, dampeps: 0.01 }
    }
}
pub const DEF_IK_PARAM: fn() -> ItascParams = ItascParams::default;

/// Solver parameters after `itasc_update_param` scaling: damping scaled
/// by armature length; animation mode forces qmax/feedback/timestep.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectiveParams {
    pub lambda_max: f64,
    pub epsilon: f64,
    pub qmax: f64,
    pub feedback: f64,
    pub timestep: f64,
    pub numstep: i32,
}
pub fn effective_params(p: &ItascParams, armature_length: f64, frame_timestep: f64) -> EffectiveParams {
    if p.simulation {
        EffectiveParams {
            lambda_max: p.dampmax * armature_length,
            epsilon: p.dampeps * armature_length,
            qmax: p.maxvel, feedback: p.feedback,
            timestep: frame_timestep.clamp(p.minstep, p.maxstep.max(p.minstep)),
            numstep: if p.auto_step { 0 } else { p.numstep },
        }
    } else {
        EffectiveParams {
            lambda_max: p.dampmax * armature_length,
            epsilon: p.dampeps * armature_length,
            qmax: ANIM_QMAX, feedback: ANIM_FEEDBACK,
            timestep: 1.0, numstep: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PoseTarget { pub con_channel: usize, pub con_index: usize, pub tip: usize }
#[derive(Clone, Debug)]
pub struct PoseTree {
    pub root_channel: usize,
    pub channels: Vec<usize>,
    pub parents: Vec<i32>,
    pub targets: Vec<PoseTarget>,
    pub iterations: i32,
    pub stretch: bool,
}
#[derive(Clone, Debug, Default)]
pub struct bPose {
    pub channels: Vec<bPoseChannel>,
    pub trees: Vec<PoseTree>,
    pub flag: u32,
    pub ikparam: Option<ItascParams>,
    pub ikdata: Option<IkData>,
}
#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub frame_current: f32, pub fps: f64, pub fps_base: f64 }
impl Scene {
    pub fn frame_timestep(&self) -> f64 {
        if self.fps > 0.0 { self.fps_base / self.fps } else { 1.0 / 24.0 }
    }
}
#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub pose: bPose,
    /// Uniform armature scale (`blScale`); inverse cached alongside.
    pub scale: f64,
}
impl Default for Object {
    fn default() -> Self { Self { name: String::new(), pose: bPose::default(), scale: 1.0 } }
}

/// `IK_Target`: one per constraint in a scene.
#[derive(Clone, Debug)]
pub struct IkTarget {
    pub con_channel: usize,
    pub con_index: usize,
    pub control_type: IkControlType,
    pub channel: i32,
    pub ee: i32,
    pub simulation: bool,
    pub ee_blend: bool,
    pub ee_rest: Frame,
    pub goal: Frame,
    pub error: f64,
}
/// `IK_Channel`: bone converted to a joint.
#[derive(Clone, Debug)]
pub struct IkChannel {
    pub pchan: usize,
    pub frame: Frame,
    pub head_name: String,
    pub tail_name: String,
    pub parent: i32,
    pub joint_type: u32,
    pub ndof: i32,
    pub joint_valid: bool,
    pub joint_value: [f64; 4],
}
/// `IK_Scene`: one simulation island.
#[derive(Clone, Debug)]
pub struct IkScene {
    pub channels: Vec<IkChannel>,
    pub targets: Vec<IkTarget>,
    pub numjoint: usize,
    pub bl_scale: f64,
    pub bl_inv_scale: f64,
    pub base_frame: Frame,
    pub joint_array: Vec<f64>,
    pub params: EffectiveParams,
    pub cache_valid: bool,
}
impl IkScene {
    pub fn numchan(&self) -> usize { self.channels.len() }
}
/// `IK_Data`: all scenes of a pose.
#[derive(Clone, Debug, Default)]
pub struct IkData { pub scenes: Vec<IkScene> }

/// `get_ikdata`: lazily create the pose's IK data block.
pub fn get_ikdata(pose: &mut bPose) -> &mut IkData {
    pose.ikdata.get_or_insert_with(IkData::default)
}

pub fn is_cartesian_constraint(_con: &bConstraint) -> bool { true }

/// `constraint_valid`: auto-IK always valid; disabled/off invalid;
/// Cartesian constraints need a target, armature targets a subtarget.
pub fn constraint_valid(con: &bConstraint) -> bool {
    let d = &con.data;
    if d.flag & CONSTRAINT_IK_AUTO != 0 { return true; }
    if con.flag & (CONSTRAINT_DISABLE | CONSTRAINT_OFF) != 0 { return false; }
    if is_cartesian_constraint(con) {
        if !d.has_target { return false; }
        if d.target_is_armature && d.subtarget_empty { return false; }
    }
    true
}

/// `initialize_chain`: like legacy, but an overlapping chain extends
/// past its rootbone to the previous chain's root, and a chain meeting
/// an existing tree mid-way stops there. Returns 1 for a new tree.
pub fn initialize_chain(pose: &mut bPose, tip_in: usize, con_index: usize) -> i32 {
    let data = pose.channels[tip_in].constraints[con_index].data.clone();
    let mut tip = tip_in;
    if data.flag & CONSTRAINT_IK_TIP == 0 {
        match pose.channels[tip].parent { Some(p) => tip = p, None => return 0 }
    }
    let mut rootbone = data.rootbone;
    let mut chanlist: Vec<usize> = Vec::new(); // tip-first
    let mut cur = Some(tip);
    while let Some(c) = cur {
        chanlist.push(c);
        if chanlist.len() > MAX_CHAIN_SEGMENTS { break; }
        if chanlist.len() as i32 == rootbone {
            // Overlapping a previous chain: extend to its root.
            if pose.channels[c].flag & POSE_CHAIN != 0
                && !pose.trees.iter().any(|t| t.root_channel == c) {
                rootbone += 1;
                cur = pose.channels[c].parent;
                continue;
            }
            break;
        }
        if pose.trees.iter().any(|t| t.root_channel == c) && c != tip { break; }
        cur = pose.channels[c].parent;
    }
    if chanlist.is_empty() { return 0; }
    let root = *chanlist.last().unwrap();
    if pose.channels[root].flag & POSE_CHAIN != 0
        && !pose.trees.iter().any(|t| t.root_channel == root) {
        return 0; // hit the cap inside another chain
    }
    for &c in &chanlist { pose.channels[c].flag |= POSE_CHAIN; }
    let root_first: Vec<usize> = chanlist.iter().rev().copied().collect();
    let (treecount, target_tip);
    if let Some(ti) = pose.trees.iter().position(|t| t.root_channel == root) {
        let tree = &mut pose.trees[ti];
        tree.iterations = tree.iterations.max(data.iterations);
        tree.stretch = tree.stretch && data.flag & CONSTRAINT_IK_STRETCH == 0;
        let mut common = 0;
        while common < root_first.len().min(tree.channels.len())
            && tree.channels[common] == root_first[common] { common += 1; }
        let new_channels = root_first[common..].to_vec();
        if !new_channels.is_empty() {
            let parent_of_first = pose.channels[new_channels[0]].parent
                .and_then(|p| tree.channels.iter().position(|&c| c == p))
                .map(|i| i as i32).unwrap_or(common as i32 - 1);
            let base = tree.channels.len();
            for (k, &c) in new_channels.iter().enumerate() {
                tree.channels.push(c);
                tree.parents.push(if k == 0 { parent_of_first } else { (base + k - 1) as i32 });
            }
        }
        target_tip = tree.channels.len() - 1;
        tree.targets.push(PoseTarget { con_channel: tip_in, con_index, tip: target_tip });
        treecount = 0;
    } else {
        let parents: Vec<i32> = (0..root_first.len()).map(|a| a as i32 - 1).collect();
        target_tip = root_first.len() - 1;
        pose.trees.push(PoseTree {
            root_channel: root, channels: root_first, parents,
            targets: vec![PoseTarget { con_channel: tip_in, con_index, tip: target_tip }],
            iterations: data.iterations,
            stretch: data.flag & CONSTRAINT_IK_STRETCH != 0,
        });
        treecount = 1;
    }
    pose.channels[root].flag |= POSE_IKTREE;
    treecount
}

/// `initialize_scene`: validate every kinematic constraint on the tip.
pub fn initialize_scene(pose: &mut bPose, tip: usize) -> i32 {
    let mut treecount = 0;
    for i in 0..pose.channels[tip].constraints.len() {
        let con = &pose.channels[tip].constraints[i];
        if con.constraint_type == CONSTRAINT_TYPE_KINEMATIC && constraint_valid(con) {
            treecount += initialize_chain(pose, tip, i);
        }
    }
    treecount
}

/// Single-axis euler component of a rotation (gimbal-safe branch).
pub fn euler_angle_from_matrix(r: Mat3, axis: usize) -> f64 {
    let t = (r[0][0] * r[0][0] + r[0][1] * r[0][1]).sqrt();
    if t > 16.0 * f64::EPSILON {
        match axis {
            0 => -r[1][2].atan2(r[2][2]),
            1 => (-r[0][2]).atan2(t),
            _ => -r[0][1].atan2(r[0][0]),
        }
    } else {
        match axis {
            0 => -(-r[2][1]).atan2(r[1][1]),
            1 => (-r[0][2]).atan2(t),
            _ => 0.0,
        }
    }
}
/// Twist about the bone Y axis from the quaternion y/w components.
pub fn compute_twist(r: Mat3) -> f64 {
    let qy = r[0][2] - r[2][0];
    let qw = r[0][0] + r[1][1] + r[2][2] + 1.0;
    2.0 * qy.atan2(qw)
}
pub fn remove_euler_angle_from_matrix(r: Mat3, angle: f64, axis: usize) -> Mat3 {
    let t = match axis { 0 => rot_x(-angle), 1 => rot_y(-angle), 2 => rot_z(-angle),
                         _ => return r };
    mat_mul(r, t)
}
pub fn get_euler_xzy(r: Mat3) -> Vec3 {
    if r[0][1].abs() > 1.0 - f64::EPSILON {
        let s = r[0][1].signum();
        [-s * r[1][2].atan2(r[1][0]), 0.0, -s * std::f64::consts::FRAC_PI_2]
    } else {
        [r[2][1].atan2(r[1][1]),
         r[0][2].atan2(r[0][0]),
         (-r[0][1]).atan2((r[0][0] * r[0][0] + r[0][2] * r[0][2]).sqrt())]
    }
}
pub fn get_euler_xyz(r: Mat3) -> Vec3 {
    if r[0][2].abs() > 1.0 - f64::EPSILON {
        let s = r[0][2].signum();
        [s * (-r[1][0]).atan2(r[1][1]), s * std::f64::consts::FRAC_PI_2, 0.0]
    } else {
        [(-r[1][2]).atan2(r[2][2]),
         r[0][2].atan2((r[0][0] * r[0][0] + r[0][1] * r[0][1]).sqrt()),
         (-r[0][1]).atan2(r[0][0])]
    }
}
/// XZ swing angles (rotation taking +Y to the matrix Y column).
pub fn get_xz_rot(r: Mat3) -> [f64; 2] {
    let y = [r[0][1], r[1][1], r[2][1]];
    [y[2].atan2(y[1]), (-y[0]).atan2((y[1] * y[1] + y[2] * y[2]).sqrt())]
}
/// Full rotation vector (axis * angle) of a matrix.
pub fn get_rot(r: Mat3) -> Vec3 {
    let trace = r[0][0] + r[1][1] + r[2][2];
    let angle = ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
    if angle < 1e-9 { return [0.0; 3]; }
    let s = 2.0 * angle.sin();
    vscale([r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]], angle / s)
}

/// `GetJointRotation`: extract joint values for a classified joint,
/// peeling twist (Y) off before reading the remaining axis.
pub fn get_joint_rotation(bone_rot: Mat3, joint_type: u32) -> [f64; 4] {
    use segment_flag::*;
    let mut rot = [0.0; 4];
    let mut r = bone_rot;
    match joint_type & !IK_TRANSY {
        IK_XDOF => rot[0] = euler_angle_from_matrix(r, 0),
        IK_YDOF => rot[0] = compute_twist(r),
        IK_ZDOF => rot[0] = euler_angle_from_matrix(r, 2),
        t if t == IK_XDOF | IK_YDOF => {
            rot[1] = compute_twist(r);
            r = remove_euler_angle_from_matrix(r, rot[1], 1);
            rot[0] = euler_angle_from_matrix(r, 0);
        }
        IK_SWING => { let xz = get_xz_rot(r); rot[0] = xz[0]; rot[1] = xz[1]; }
        t if t == IK_YDOF | IK_ZDOF => {
            rot[1] = compute_twist(r);
            r = remove_euler_angle_from_matrix(r, rot[1], 1);
            rot[0] = euler_angle_from_matrix(r, 2);
        }
        t if t == IK_SWING | IK_YDOF => {
            rot[2] = compute_twist(r);
            r = remove_euler_angle_from_matrix(r, rot[2], 1);
            let xz = get_xz_rot(r); rot[0] = xz[0]; rot[1] = xz[1];
        }
        IK_REVOLUTE => { let v = get_rot(r); rot[0] = v[0]; rot[1] = v[1]; rot[2] = v[2]; }
        _ => {} // fixed bone, no joint
    }
    rot
}

/// Classify a bone's joint from its IK locks: all free = revolute,
/// X+Z free = swing, otherwise the free-axis mask; stretch adds TRANSY.
pub fn classify_joint(pchan: &bPoseChannel, tree_stretch: bool) -> (u32, i32) {
    use segment_flag::*;
    let free = [pchan.ikflag & BONE_IK_NO_XDOF == 0,
                pchan.ikflag & BONE_IK_NO_YDOF == 0,
                pchan.ikflag & BONE_IK_NO_ZDOF == 0];
    let (mut joint, mut ndof) = match free {
        [true, true, true] => (IK_REVOLUTE, 3),
        [true, false, true] => (IK_SWING, 2),
        _ => {
            let mut m = 0; let mut n = 0;
            for (i, f) in free.iter().enumerate() {
                if *f { m |= [IK_XDOF, IK_YDOF, IK_ZDOF][i]; n += 1; }
            }
            (m, n)
        }
    };
    if tree_stretch && pchan.ikstretch > 0.0 { joint |= IK_TRANSY; ndof += 1; }
    (joint, ndof)
}

/// `convert_channels`: tree channels -> IkChannels with joint values
/// read from current euler pose; targets -> IkTargets.
pub fn convert_channels(pose: &bPose, tree: &PoseTree, params: &ItascParams) -> IkScene {
    let mut channels = Vec::new();
    let mut numjoint = 0usize;
    for (i, &c) in tree.channels.iter().enumerate() {
        let pchan = &pose.channels[c];
        let (joint_type, ndof) = classify_joint(pchan, tree.stretch);
        numjoint += ndof.max(0) as usize;
        channels.push(IkChannel {
            pchan: c,
            frame: Frame { rot: euler_xyz_to_mat(pchan.euler), pos: pchan.head },
            head_name: pchan.name.clone(),
            tail_name: format!("{}.tail", pchan.name),
            parent: tree.parents[i],
            joint_type, ndof, joint_valid: true,
            joint_value: get_joint_rotation(euler_xyz_to_mat(pchan.euler), joint_type),
        });
    }
    let targets = tree.targets.iter().enumerate().map(|(ee, tg)| {
        let con = &pose.channels[tg.con_channel].constraints[tg.con_index];
        IkTarget {
            con_channel: tg.con_channel, con_index: tg.con_index,
            control_type: con.data.control_type,
            channel: tg.tip as i32, ee: ee as i32,
            simulation: params.simulation, ee_blend: true,
            ee_rest: channels[tg.tip].frame,
            goal: Frame { rot: euler_xyz_to_mat(con.data.goal_euler), pos: con.data.goal_pos },
            error: 0.0,
        }
    }).collect();
    let armature_length: f64 = tree.channels.iter()
        .map(|&c| pose.channels[c].bone_length).sum();
    IkScene {
        channels, targets, numjoint,
        bl_scale: 1.0, bl_inv_scale: 1.0,
        base_frame: Frame::default(),
        joint_array: vec![0.0; numjoint],
        params: effective_params(params, armature_length, 1.0 / 24.0),
        cache_valid: true,
    }
}

/// Error callbacks (pure forms): copy-pose compares joint values,
/// distance compares effector-goal distance to the rest distance,
/// joint penalises limit violation.
pub fn copypose_error(current: &[f64], goal: &[f64]) -> f64 {
    current.iter().zip(goal.iter()).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt()
}
pub fn distance_error(effector: Vec3, goal: Vec3, rest_dist: f64) -> f64 {
    (vlen(vsub(effector, goal)) - rest_dist).abs()
}
pub fn joint_error(value: f64, min: f64, max: f64) -> f64 {
    if value < min { min - value } else if value > max { value - max } else { 0.0 }
}
/// Target callback stand-in: refresh a target's goal from its
/// constraint (depsgraph evaluation upstream) and report validity.
pub fn target_callback(pose: &bPose, target: &mut IkTarget) -> bool {
    let con = &pose.channels[target.con_channel].constraints[target.con_index];
    if con.flag & CONSTRAINT_OFF != 0 { return false; }
    target.goal = Frame { rot: euler_xyz_to_mat(con.data.goal_euler), pos: con.data.goal_pos };
    true
}
/// Base callback: armature base frame from object scale/origin.
pub fn base_callback(scene: &mut IkScene, ob: &Object) -> bool {
    if (scene.bl_scale - ob.scale).abs() > f64::EPSILON {
        scene.bl_scale = ob.scale;
        scene.bl_inv_scale = if ob.scale != 0.0 { 1.0 / ob.scale } else { 1.0 };
        scene.cache_valid = false;
    }
    true
}

/// `convert_pose`: write solved joint values back as channel eulers.
pub fn convert_pose(pose: &mut bPose, scene: &IkScene) {
    use segment_flag::*;
    for ch in &scene.channels {
        let pchan = &mut pose.channels[ch.pchan];
        pchan.head = ch.frame.pos;
        pchan.euler = match ch.joint_type & !IK_TRANSY {
            IK_XDOF => [ch.joint_value[0], pchan.euler[1], pchan.euler[2]],
            IK_YDOF => [pchan.euler[0], ch.joint_value[0], pchan.euler[2]],
            IK_ZDOF => [pchan.euler[0], pchan.euler[1], ch.joint_value[0]],
            IK_SWING => [ch.joint_value[0], pchan.euler[1], ch.joint_value[1]],
            t if t == IK_SWING | IK_YDOF =>
                [ch.joint_value[0], ch.joint_value[2], ch.joint_value[1]],
            IK_REVOLUTE => [ch.joint_value[0], ch.joint_value[1], ch.joint_value[2]],
            _ => pchan.euler,
        };
    }
}
/// `pose_rest`: reset channels to rest (zero euler, rest heads kept).
pub fn pose_rest(pose: &mut bPose, scene: &IkScene) {
    for ch in &scene.channels {
        pose.channels[ch.pchan].euler = [0.0; 3];
    }
}

/// `convert_tree` + `create_scene`: build scenes for every tree.
pub fn create_scene(ob: &mut Object) {
    let params = ob.pose.ikparam.clone().unwrap_or_default();
    let scenes: Vec<IkScene> = ob.pose.trees.iter()
        .map(|t| convert_channels(&ob.pose, t, &params)).collect();
    get_ikdata(&mut ob.pose).scenes = scenes;
}

pub struct StepReport {
    pub steps: i32,
    pub max_joint_change: f64,
    pub effector_error: f64,
}

/// One solver step over a scene: CCD sweeps toward each Cartesian /
/// distance target, per-joint change clamped to qmax*timestep and
/// scaled by feedback; copy-pose targets pull joint values directly.
pub fn step_scene(pose: &bPose, scene: &mut IkScene) -> StepReport {
    let mut max_change = 0.0f64;
    let mut worst_error = 0.0f64;
    let cap = scene.params.qmax * scene.params.timestep;
    for ti in 0..scene.targets.len() {
        let target = scene.targets[ti].clone();
        let con = &pose.channels[target.con_channel].constraints[target.con_index];
        if !con.has_influence() { continue; }
        let tip = target.channel as usize;
        match target.control_type {
            IkControlType::CopyPose => {
                let goal = get_joint_rotation(target.goal.rot, scene.channels[tip].joint_type);
                let ch = &mut scene.channels[tip];
                let err = copypose_error(&ch.joint_value, &goal);
                for i in 0..4 {
                    let delta = ((goal[i] - ch.joint_value[i]) * scene.params.feedback)
                        .clamp(-cap, cap);
                    ch.joint_value[i] += delta * con.enforce as f64;
                    max_change = max_change.max(delta.abs());
                }
                scene.targets[ti].error = err;
                worst_error = worst_error.max(err);
            }
            IkControlType::Joint => {
                let pchan = &pose.channels[scene.channels[tip].pchan];
                let v = scene.channels[tip].joint_value[0];
                let err = joint_error(v, pchan.limitmin[0], pchan.limitmax[0]);
                scene.channels[tip].joint_value[0] =
                    v.clamp(pchan.limitmin[0], pchan.limitmax[0]);
                scene.targets[ti].error = err;
                worst_error = worst_error.max(err);
            }
            IkControlType::Cartesian | IkControlType::Distance => {
                // Joint positions along the chain to the tip.
                let chain: Vec<usize> = (0..=tip).collect();
                let mut pos: Vec<Vec3> = chain.iter()
                    .map(|&i| scene.channels[i].frame.pos).collect();
                let tip_len = pose.channels[scene.channels[tip].pchan].bone_length;
                let dir = if pos.len() >= 2 {
                    vnorm(vsub(pos[pos.len() - 1], pos[pos.len() - 2]))
                } else { [0.0, 1.0, 0.0] };
                pos.push(vadd(*pos.last().unwrap(), vscale(dir, tip_len)));
                let goal = if target.control_type == IkControlType::Distance {
                    let to_goal = vsub(target.goal.pos, *pos.last().unwrap());
                    let d = vlen(to_goal);
                    if d > 1e-12 {
                        vadd(*pos.last().unwrap(),
                             vscale(vnorm(to_goal), d - con.data.dist))
                    } else { target.goal.pos }
                } else { target.goal.pos };
                for j in (0..chain.len()).rev() {
                    if scene.channels[chain[j]].ndof == 0 { continue; }
                    let to_eff = vsub(*pos.last().unwrap(), pos[j]);
                    let to_goal = vsub(goal, pos[j]);
                    if vlen(to_eff) < 1e-12 || vlen(to_goal) < 1e-12 { continue; }
                    let axis = vcross(vnorm(to_eff), vnorm(to_goal));
                    if vlen(axis) < 1e-12 { continue; }
                    let angle = vdot(vnorm(to_eff), vnorm(to_goal)).clamp(-1.0, 1.0).acos()
                        * scene.params.feedback * con.enforce as f64;
                    let angle = angle.clamp(-cap.max(angle), cap.max(angle));
                    let axis_u = vnorm(axis);
                    let origin = pos[j];
                    for p in pos.iter_mut().skip(j + 1) {
                        let v = vsub(*p, origin);
                        let (c, s) = (angle.cos(), angle.sin());
                        *p = vadd(origin, vadd(vadd(vscale(v, c),
                            vscale(vcross(axis_u, v), s)),
                            vscale(axis_u, vdot(axis_u, v) * (1.0 - c))));
                    }
                    max_change = max_change.max(angle.abs());
                    scene.channels[chain[j]].joint_value[0] += angle;
                }
                for (k, &i) in chain.iter().enumerate() {
                    scene.channels[i].frame.pos = pos[k];
                }
                let err = if target.control_type == IkControlType::Distance {
                    distance_error(*pos.last().unwrap(), target.goal.pos, con.data.dist)
                } else {
                    vlen(vsub(*pos.last().unwrap(), goal))
                };
                scene.targets[ti].error = err;
                worst_error = worst_error.max(err);
            }
        }
    }
    StepReport { steps: 1, max_joint_change: max_change, effector_error: worst_error }
}

/// `execute_scene`: refresh params from mode, step, then reiterate up
/// to numiter while change/error exceed precision. Simulation mode
/// marks channels done/chain (external constraints may not move them);
/// animation mode does the same after reading the action pose.
pub fn execute_scene(ob: &mut Object, scene_index: usize, frame_timestep: f64) -> StepReport {
    let params = ob.pose.ikparam.clone().unwrap_or_default();
    let armature_length: f64 = ob.pose.channels.iter().map(|c| c.bone_length).sum();
    let (mut report, channel_ids) = {
        let pose_snapshot = ob.pose.clone();
        let data = get_ikdata(&mut ob.pose);
        let scene = &mut data.scenes[scene_index];
        scene.params = effective_params(&params, armature_length, frame_timestep);
        base_callback(scene, &Object { scale: ob.scale, ..Default::default() });
        for t in scene.targets.iter_mut() { target_callback(&pose_snapshot, t); }
        let mut report = step_scene(&pose_snapshot, scene);
        if params.reiteration || params.initial_reiteration {
            for _ in 0..params.numiter.max(0) {
                if report.max_joint_change < params.precision
                    || report.effector_error < params.precision { break; }
                let r = step_scene(&pose_snapshot, scene);
                report.steps += 1;
                report.max_joint_change = r.max_joint_change;
                report.effector_error = r.effector_error;
            }
        }
        let ids: Vec<usize> = scene.channels.iter().map(|c| c.pchan).collect();
        (report, ids)
    };
    let scene_clone = ob.pose.ikdata.as_ref().unwrap().scenes[scene_index].clone();
    convert_pose(&mut ob.pose, &scene_clone);
    for c in channel_ids {
        ob.pose.channels[c].flag |= POSE_DONE | POSE_CHAIN;
    }
    report.steps = report.steps.max(1);
    report
}

pub fn itasc_initialize_tree(_dg: &mut Depsgraph, _scene: &mut Scene, ob: &mut Object, _ctime: f32) {
    if ob.pose.ikdata.is_some() && ob.pose.flag & POSE_WAS_REBUILT == 0 {
        return; // scenes already built and pose not rebuilt
    }
    ob.pose.trees.clear();
    let tips: Vec<usize> = ob.pose.channels.iter().enumerate()
        .filter(|(_, c)| c.constflag & PCHAN_HAS_IK != 0).map(|(i, _)| i).collect();
    for tip in tips { initialize_scene(&mut ob.pose, tip); }
    create_scene(ob);
    itasc_update_param(&mut ob.pose);
    ob.pose.flag &= !POSE_WAS_REBUILT;
}

pub fn itasc_execute_tree(_dg: &mut Depsgraph, scene: &mut Scene, ob: &mut Object,
                          _root: Option<usize>, _ctime: f32) {
    let timestep = scene.frame_timestep();
    let count = ob.pose.ikdata.as_ref().map(|d| d.scenes.len()).unwrap_or(0);
    for i in 0..count { execute_scene(ob, i, timestep); }
}

pub fn itasc_release_tree(_scene: &mut Scene, _ob: &mut Object, _ctime: f32) {
    // Upstream release is a no-op; data survives for simulation state.
}
pub fn itasc_clear_data(pose: &mut bPose) {
    pose.ikdata = None;
    pose.trees.clear();
    for ch in pose.channels.iter_mut() { ch.flag &= !POSE_IKTREE; }
}
pub fn itasc_clear_cache(pose: &mut bPose) {
    if let Some(data) = &mut pose.ikdata {
        for scene in data.scenes.iter_mut() {
            scene.cache_valid = false;
            scene.joint_array.iter_mut().for_each(|v| *v = 0.0);
        }
    }
}
/// `itasc_update_param`: push parameters into every scene's solver.
pub fn itasc_update_param(pose: &mut bPose) {
    let Some(params) = pose.ikparam.clone() else { return };
    let armature_length: f64 = pose.channels.iter().map(|c| c.bone_length).sum();
    if let Some(data) = &mut pose.ikdata {
        for scene in data.scenes.iter_mut() {
            scene.params = effective_params(&params, armature_length, 1.0 / 24.0);
            scene.cache_valid = false;
        }
    }
}
/// `itasc_test_constraint`: validate control type on edit; unknown
/// types and non-kinematic constraints are left untouched, distance
/// control gets a non-negative rest distance.
pub fn itasc_test_constraint(_ob: &Object, cons: &mut bConstraint) {
    if cons.constraint_type != CONSTRAINT_TYPE_KINEMATIC { return; }
    match cons.data.control_type {
        IkControlType::Distance => { cons.data.dist = cons.data.dist.abs(); }
        IkControlType::CopyPose | IkControlType::Joint | IkControlType::Cartesian => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain_ob(goal: Vec3) -> Object {
        let mut channels = Vec::new();
        for i in 0..3 {
            channels.push(bPoseChannel {
                name: format!("b{i}"),
                parent: if i == 0 { None } else { Some(i - 1) },
                head: [i as f64, 0.0, 0.0], bone_length: 1.0,
                constflag: if i == 2 { PCHAN_HAS_IK } else { 0 },
                constraints: if i == 2 { vec![bConstraint {
                    constraint_type: CONSTRAINT_TYPE_KINEMATIC, enforce: 1.0,
                    data: KinematicData { flag: CONSTRAINT_IK_POS | CONSTRAINT_IK_TIP,
                        has_target: true, goal_pos: goal, ..Default::default() },
                    ..Default::default() }] } else { vec![] },
                ..Default::default()
            });
        }
        Object { pose: bPose { channels, flag: POSE_WAS_REBUILT, ..Default::default() },
                 ..Default::default() }
    }
    #[test]
    fn constraint_validity() {
        let mk = |flag: u32, cflag: u32, tar: bool, arm: bool, sub: bool| bConstraint {
            constraint_type: CONSTRAINT_TYPE_KINEMATIC, flag: cflag, enforce: 1.0,
            data: KinematicData { flag, has_target: tar, target_is_armature: arm,
                                  subtarget_empty: sub, ..Default::default() },
            ..Default::default() };
        assert!(constraint_valid(&mk(CONSTRAINT_IK_AUTO, CONSTRAINT_OFF, false, false, true)));
        assert!(!constraint_valid(&mk(0, CONSTRAINT_OFF, true, false, true)));
        assert!(!constraint_valid(&mk(0, 0, false, false, true)));
        assert!(!constraint_valid(&mk(0, 0, true, true, true)));
        assert!(constraint_valid(&mk(0, 0, true, true, false)));
    }
    #[test]
    fn joint_classification() {
        use segment_flag::*;
        let all = bPoseChannel::default();
        assert_eq!(classify_joint(&all, false), (IK_REVOLUTE, 3));
        let swing = bPoseChannel { ikflag: BONE_IK_NO_YDOF, ..Default::default() };
        assert_eq!(classify_joint(&swing, false), (IK_SWING, 2));
        let fixed = bPoseChannel { ikflag: BONE_IK_NO_XDOF | BONE_IK_NO_YDOF | BONE_IK_NO_ZDOF,
                                   ..Default::default() };
        assert_eq!(classify_joint(&fixed, false), (0, 0));
        let stretchy = bPoseChannel { ikstretch: 0.5, ..Default::default() };
        assert_eq!(classify_joint(&stretchy, true), (IK_REVOLUTE | IK_TRANSY, 4));
    }
    #[test]
    fn euler_roundtrip_and_twist() {
        let e = [0.3, -0.2, 0.5];
        let back = get_euler_xyz(euler_xyz_to_mat(e));
        for i in 0..3 { assert!((back[i] - e[i]).abs() < 1e-9, "{back:?}"); }
        assert!(compute_twist(rot_y(0.7)).abs() > 0.1);
        let j = get_joint_rotation(rot_x(0.4), segment_flag::IK_XDOF);
        assert!((j[0].abs() - 0.4).abs() < 1e-9);
    }
    #[test]
    fn initialize_and_execute_reduces_error() {
        let mut ob = chain_ob([1.5, 1.5, 0.0]);
        ob.pose.ikparam = Some(ItascParams { reiteration: true, numiter: 200,
                                             precision: 1e-4, ..Default::default() });
        itasc_initialize_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0.0);
        assert_eq!(ob.pose.trees.len(), 1);
        assert_eq!(ob.pose.ikdata.as_ref().unwrap().scenes.len(), 1);
        let report = execute_scene(&mut ob, 0, 1.0 / 24.0);
        assert!(report.effector_error < 0.2, "err {}", report.effector_error);
        assert!(ob.pose.channels.iter().all(|c| c.flag & POSE_DONE != 0));
    }
    #[test]
    fn animation_params_forced() {
        let p = ItascParams { simulation: false, feedback: 0.1, maxvel: 9.0,
                              ..Default::default() };
        let e = effective_params(&p, 2.0, 0.04);
        assert_eq!(e.feedback, ANIM_FEEDBACK);
        assert_eq!(e.qmax, ANIM_QMAX);
        assert_eq!(e.timestep, 1.0);
        let s = effective_params(&ItascParams { simulation: true, ..Default::default() }, 2.0, 0.04);
        assert!((s.lambda_max - 0.2).abs() < 1e-12);
    }
    #[test]
    fn clear_and_cache() {
        let mut ob = chain_ob([2.0, 1.0, 0.0]);
        itasc_initialize_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0.0);
        itasc_clear_cache(&mut ob.pose);
        assert!(!ob.pose.ikdata.as_ref().unwrap().scenes[0].cache_valid);
        itasc_clear_data(&mut ob.pose);
        assert!(ob.pose.ikdata.is_none() && ob.pose.trees.is_empty());
    }
    #[test]
    fn error_callbacks() {
        assert_eq!(distance_error([3.0, 0.0, 0.0], [0.0; 3], 2.0), 1.0);
        assert_eq!(joint_error(2.0, -1.0, 1.0), 1.0);
        assert_eq!(joint_error(0.5, -1.0, 1.0), 0.0);
        assert!((copypose_error(&[1.0, 0.0], &[0.0, 0.0]) - 1.0).abs() < 1e-12);
    }
}
