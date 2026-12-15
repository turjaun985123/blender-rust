//! Rust mirror of `source/blender/ikplugin/intern/iksolver_plugin.cc` (7d892b4e).
//!
//! Legacy IK backend: find kinematic constraints, build pose trees
//! (merging overlapping chains into one tree with several targets),
//! convert channels to solver segments (DOF locks, limits, stiffness,
//! stretch), solve toward position/orientation goals with an optional
//! pole vector, then write basis changes back and free the tree.
//!
//! The extern Jacobian solver (`intern/iksolver`) and depsgraph matrix
//! evaluation are stand-ins: goals arrive pre-evaluated on the
//! constraint, and iteration is CCD over joint positions honouring the
//! same DOF/limit/stiffness/stretch/pole/enforce inputs.

pub const ORIGINAL_PATH: &str = "source/blender/ikplugin/intern/iksolver_plugin.cc";
pub const ORIGINAL_LINES: u32 = 696;
pub const STATUS: &str = "written-partial: extern IK_Solver Jacobian iteration replaced by CCD stand-in; depsgraph constraint-matrix evaluation and pose_mat write-back modelled as data";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn vdot(a: Vec3, b: Vec3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn vlen(a: Vec3) -> f32 { vdot(a, a).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 {
    let l = vlen(a);
    if l < 1e-9 { [0.0; 3] } else { vscale(a, 1.0 / l) }
}
/// Rodrigues rotation of `p` around unit `axis` through `origin`.
pub fn rotate_about(p: Vec3, origin: Vec3, axis: Vec3, angle: f32) -> Vec3 {
    let v = vsub(p, origin);
    let (c, s) = (angle.cos(), angle.sin());
    let term = vadd(vadd(vscale(v, c), vscale(vcross(axis, v), s)),
                    vscale(axis, vdot(axis, v) * (1.0 - c)));
    vadd(origin, term)
}

pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 23;
pub const CONSTRAINT_DISABLE: u32 = 1 << 0;
pub const CONSTRAINT_OFF: u32 = 1 << 1;
pub const CONSTRAINT_IK_AUTO: u32 = 1 << 0;
pub const CONSTRAINT_IK_TIP: u32 = 1 << 1;
pub const CONSTRAINT_IK_STRETCH: u32 = 1 << 2;
pub const CONSTRAINT_IK_POS: u32 = 1 << 3;
pub const CONSTRAINT_IK_ROT: u32 = 1 << 4;
pub const CONSTRAINT_IK_SETANGLE: u32 = 1 << 5;
pub const CONSTRAINT_IK_GETANGLE: u32 = 1 << 6;
pub const POSE_IKTREE: u32 = 1 << 0;
pub const POSE_CHAIN: u32 = 1 << 1;
pub const POSE_DONE: u32 = 1 << 2;
pub const PCHAN_HAS_IK: u32 = 1 << 0;
pub const POSE_WAS_REBUILT: u32 = 1 << 0;
pub const BONE_IK_NO_XDOF: u32 = 1 << 0;
pub const BONE_IK_NO_YDOF: u32 = 1 << 1;
pub const BONE_IK_NO_ZDOF: u32 = 1 << 2;
pub const BONE_IK_XLIMIT: u32 = 1 << 3;
pub const BONE_IK_YLIMIT: u32 = 1 << 4;
pub const BONE_IK_ZLIMIT: u32 = 1 << 5;
pub const BONE_IK_NO_XDOF_TEMP: u32 = 1 << 6;
pub const BONE_IK_NO_YDOF_TEMP: u32 = 1 << 7;
pub const BONE_IK_NO_ZDOF_TEMP: u32 = 1 << 8;
pub const IK_XDOF: u32 = 1;
pub const IK_YDOF: u32 = 2;
pub const IK_ZDOF: u32 = 4;
pub const IK_TRANS_YDOF: u32 = 8;
pub const MAX_CHAIN_SEGMENTS: usize = 255;

#[derive(Clone, Debug)]
pub struct KinematicData {
    pub flag: u32,
    pub rootbone: i32,
    pub iterations: i32,
    pub weight: f32,
    pub orientweight: f32,
    pub poleangle: f32,
    pub has_target: bool,
    pub target_is_armature: bool,
    pub subtarget_empty: bool,
    pub has_pole_target: bool,
    /// Pre-evaluated goal (depsgraph matrix translation upstream).
    pub goal_pos: Vec3,
    pub pole_pos: Vec3,
    /// Goal orientation as euler XYZ, used when CONSTRAINT_IK_ROT.
    pub goal_euler: Vec3,
}
impl Default for KinematicData {
    fn default() -> Self {
        Self { flag: CONSTRAINT_IK_POS, rootbone: 0, iterations: 500, weight: 1.0,
               orientweight: 0.0, poleangle: 0.0, has_target: false,
               target_is_armature: false, subtarget_empty: true,
               has_pole_target: false, goal_pos: [0.0; 3], pole_pos: [0.0; 3],
               goal_euler: [0.0; 3] }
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
    /// `BKE_constraint_has_influence`: enabled and enforce > 0.
    pub fn has_influence(&self) -> bool {
        self.flag & (CONSTRAINT_DISABLE | CONSTRAINT_OFF) == 0 && self.enforce > 0.0
    }
    pub fn influence(&self) -> f32 {
        if self.flag & CONSTRAINT_OFF != 0 { 0.0 } else { self.enforce.clamp(0.0, 1.0) }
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
    pub ikstretch: f32,
    pub bone_length: f32,
    /// Joint head in armature space (pose_mat translation upstream).
    pub head: Vec3,
    /// Current euler rotation; solver writes basis change into this.
    pub euler: Vec3,
    pub constraints: Vec<bConstraint>,
}
impl Default for bPoseChannel {
    fn default() -> Self {
        Self { name: String::new(), parent: None, flag: 0, constflag: 0, ikflag: 0,
               limitmin: [-std::f32::consts::PI; 3], limitmax: [std::f32::consts::PI; 3],
               stiffness: [0.0; 3], ikstretch: 0.0, bone_length: 1.0,
               head: [0.0; 3], euler: [0.0; 3], constraints: Vec::new() }
    }
}

#[derive(Clone, Debug)]
pub struct PoseTarget {
    /// (channel index, constraint index) identifying the constraint.
    pub con_channel: usize,
    pub con_index: usize,
    /// Index into the tree's channel list of the effector.
    pub tip: usize,
}

#[derive(Clone, Debug)]
pub struct PoseTree {
    pub tree_type: i32,
    pub root_channel: usize,
    /// Channel indices root..tip (branches appended after shared prefix).
    pub channels: Vec<usize>,
    pub parents: Vec<i32>,
    pub targets: Vec<PoseTarget>,
    pub iterations: i32,
    pub stretch: bool,
    /// Per-channel euler basis change produced by solving.
    pub basis_change: Vec<Vec3>,
    pub stretch_factors: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct bPose {
    pub channels: Vec<bPoseChannel>,
    pub trees: Vec<PoseTree>,
    pub flag: u32,
}
#[derive(Clone, Debug, Default)] pub struct Depsgraph { pub frame_current: f32 }
#[derive(Clone, Debug, Default)] pub struct Scene { pub frame_current: f32 }
#[derive(Clone, Debug, Default)]
pub struct Object { pub name: String, pub pose: bPose }

/// `find_ik_constraints`: auto-IK always counts; otherwise a target is
/// required, armature targets need a subtarget, disabled are skipped.
pub fn find_ik_constraints(pchan: &bPoseChannel) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, con) in pchan.constraints.iter().enumerate() {
        if con.constraint_type != CONSTRAINT_TYPE_KINEMATIC { continue; }
        let d = &con.data;
        if d.flag & CONSTRAINT_IK_AUTO != 0 { out.push(i); continue; }
        if !d.has_target { continue; }
        if d.target_is_armature && d.subtarget_empty { continue; }
        if con.flag & CONSTRAINT_DISABLE != 0 { continue; }
        out.push(i);
    }
    out
}

/// Walk tip->root honouring tip exclusion, rootbone and the 255 cap.
/// Returns channel indices tip-first, as upstream `chanlist`.
pub fn collect_chain(pose: &bPose, tip: usize, data: &KinematicData) -> Vec<usize> {
    let mut cur = tip;
    if data.flag & CONSTRAINT_IK_TIP == 0 {
        if let Some(p) = pose.channels[cur].parent { cur = p; }
    }
    let mut list = Vec::new();
    loop {
        list.push(cur);
        if list.len() as i32 == data.rootbone || list.len() > MAX_CHAIN_SEGMENTS { break; }
        match pose.channels[cur].parent {
            Some(p) => cur = p,
            None => break,
        }
    }
    list
}

/// `initialize_posetree` for one tip channel: create or merge trees.
/// Merging: iterations take the max, stretch survives only if neither
/// constraint forbids it (upstream's asymmetric rule), shared prefix
/// channels are not duplicated, new branch channels append with their
/// parent linked into the existing tree. One influential constraint per
/// bone ends the loop; inactive ones are still registered.
pub fn initialize_posetree(pose: &mut bPose, tip: usize) {
    for con_index in find_ik_constraints(&pose.channels[tip].clone()) {
        let data = pose.channels[tip].constraints[con_index].data.clone();
        let chanlist = collect_chain(pose, tip, &data);
        if chanlist.is_empty() { continue; }
        let root = *chanlist.last().unwrap();
        for &c in &chanlist { pose.channels[c].flag |= POSE_CHAIN; }
        pose.channels[tip].flag &= !POSE_CHAIN;
        let segcount = chanlist.len();
        // Existing tree on this root whose targets all lie in this chain
        // is merged into; otherwise a fresh tree is created.
        let merge_at = pose.trees.iter().position(|t| {
            t.root_channel == root && t.tree_type == CONSTRAINT_TYPE_KINEMATIC
                && t.targets.iter().all(|tg| chanlist.contains(&t.channels[tg.tip]))
        });
        let target_tip;
        if let Some(ti) = merge_at {
            let tree = &mut pose.trees[ti];
            tree.iterations = tree.iterations.max(data.iterations);
            tree.stretch = tree.stretch && data.flag & CONSTRAINT_IK_STRETCH == 0;
            // Skip the common root-first prefix.
            let root_first: Vec<usize> = chanlist.iter().rev().copied().collect();
            let mut common = 0;
            while common < root_first.len().min(tree.channels.len())
                && tree.channels[common] == root_first[common] { common += 1; }
            let new_channels = &root_first[common..];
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
            tree.targets.push(PoseTarget { con_channel: tip, con_index, tip: target_tip });
            // Move merged tree to the end for evaluation order.
            let tree = pose.trees.remove(ti);
            pose.trees.push(tree);
        } else {
            let channels: Vec<usize> = chanlist.iter().rev().copied().collect();
            let parents: Vec<i32> = (0..segcount).map(|a| a as i32 - 1).collect();
            target_tip = segcount - 1;
            pose.trees.push(PoseTree {
                tree_type: CONSTRAINT_TYPE_KINEMATIC, root_channel: root, channels, parents,
                targets: vec![PoseTarget { con_channel: tip, con_index, tip: target_tip }],
                iterations: data.iterations,
                stretch: data.flag & CONSTRAINT_IK_STRETCH != 0,
                basis_change: Vec::new(), stretch_factors: Vec::new(),
            });
        }
        pose.channels[root].flag |= POSE_IKTREE;
        if pose.channels[tip].constraints[con_index].has_influence() { break; }
    }
}

/// Segment DOF mask from bone IK locks (+ stretch translation DOF).
pub fn segment_dof(pchan: &bPoseChannel, tree_stretch: bool) -> u32 {
    let mut flag = 0;
    if pchan.ikflag & (BONE_IK_NO_XDOF | BONE_IK_NO_XDOF_TEMP) == 0 { flag |= IK_XDOF; }
    if pchan.ikflag & (BONE_IK_NO_YDOF | BONE_IK_NO_YDOF_TEMP) == 0 { flag |= IK_YDOF; }
    if pchan.ikflag & (BONE_IK_NO_ZDOF | BONE_IK_NO_ZDOF_TEMP) == 0 { flag |= IK_ZDOF; }
    if tree_stretch && pchan.ikstretch > 0.0 { flag |= IK_TRANS_YDOF; }
    flag
}

/// Stretch stiffness handed to the solver: `1 - ikstretch^2`.
pub fn stretch_stiffness(ikstretch: f32) -> f32 { 1.0 - ikstretch * ikstretch }

#[derive(Clone, Debug)]
pub struct IkSegment {
    pub channel: usize,
    pub dof: u32,
    pub limits: [Option<(f32, f32)>; 3],
    pub stiffness: Vec3,
    pub length: f32,
    pub stretch_stiffness: Option<f32>,
}
pub fn make_segment(pchan: &bPoseChannel, channel: usize, tree_stretch: bool) -> IkSegment {
    let lim = |flag: u32, axis: usize| {
        if pchan.ikflag & flag != 0 { Some((pchan.limitmin[axis], pchan.limitmax[axis])) } else { None }
    };
    IkSegment {
        channel,
        dof: segment_dof(pchan, tree_stretch),
        limits: [lim(BONE_IK_XLIMIT, 0), lim(BONE_IK_YLIMIT, 1), lim(BONE_IK_ZLIMIT, 2)],
        stiffness: pchan.stiffness,
        length: pchan.bone_length,
        stretch_stiffness: if tree_stretch && pchan.ikstretch > 0.0 {
            Some(stretch_stiffness(pchan.ikstretch))
        } else { None },
    }
}

/// `make_dmats` stand-in: delta of a channel relative to its parent.
pub fn make_dmat(pose: &bPose, channel: usize) -> Vec3 {
    let ch = &pose.channels[channel];
    match ch.parent {
        Some(p) => vsub(ch.head, pose.channels[p].head),
        None => ch.head,
    }
}

pub struct SolveResult {
    pub joint_positions: Vec<Vec3>,
    pub effector: Vec3,
    pub error: f32,
    pub iterations_used: i32,
    pub pole_angle: f32,
}

/// CCD iteration for one tree/target. Joint positions start at channel
/// heads plus a tip point one bone-length past the last head. Each
/// sweep rotates every joint (tip-ward first) toward the goal, scaled
/// by weight and per-axis stiffness, with locked axes removed from the
/// rotation axis and euler limits clamping accumulated rotation.
/// Stretch lengthens segments (capped by ikstretch) when the goal is
/// out of reach; the pole pass then swings the chain plane toward the
/// pole target, offset by poleangle.
pub fn solve_chain(pose: &bPose, tree: &PoseTree, target: &PoseTarget) -> SolveResult {
    let con = &pose.channels[target.con_channel].constraints[target.con_index];
    let data = &con.data;
    let chain: Vec<usize> = tree.channels[..=target.tip].to_vec();
    let segments: Vec<IkSegment> = chain.iter()
        .map(|&c| make_segment(&pose.channels[c], c, tree.stretch)).collect();
    let mut pos: Vec<Vec3> = chain.iter().map(|&c| pose.channels[c].head).collect();
    // Effector point past the tip head along the last segment direction.
    let last_dir = if pos.len() >= 2 {
        vnorm(vsub(pos[pos.len() - 1], pos[pos.len() - 2]))
    } else { [0.0, 1.0, 0.0] };
    let tip_len = segments.last().map(|s| s.length).unwrap_or(0.0);
    pos.push(vadd(*pos.last().unwrap(), vscale(last_dir, tip_len)));
    let rest_lengths: Vec<f32> = (0..pos.len() - 1)
        .map(|i| vlen(vsub(pos[i + 1], pos[i]))).collect();
    let goal = data.goal_pos;
    let enforce = con.influence();
    let start_pos = pos.clone();

    // Stretch: scale lengths toward reach, capped per-bone by ikstretch.
    if tree.stretch {
        let reach: f32 = rest_lengths.iter().sum();
        let dist = vlen(vsub(goal, pos[0]));
        if dist > reach && reach > 1e-9 {
            let want = dist / reach;
            for i in 0..rest_lengths.len() {
                let cap = 1.0 + pose.channels[chain[i]].ikstretch.max(0.0);
                let f = want.min(cap.max(1.0));
                let dir = vnorm(vsub(pos[i + 1], pos[i]));
                let delta = vscale(dir, rest_lengths[i] * (f - 1.0));
                for p in pos.iter_mut().skip(i + 1) { *p = vadd(*p, delta); }
            }
        }
    }

    let mut euler_acc = vec![[0.0f32; 3]; chain.len()];
    let iterations = tree.iterations.max(0);
    let mut used = 0;
    let solve_pos = data.flag & CONSTRAINT_IK_POS != 0 && data.weight != 0.0;
    if solve_pos && data.flag & CONSTRAINT_IK_SETANGLE == 0 {
        for it in 0..iterations {
            used = it + 1;
            if vlen(vsub(*pos.last().unwrap(), goal)) < 1e-5 { break; }
            for j in (0..chain.len()).rev() {
                let seg = &segments[j];
                if seg.dof & (IK_XDOF | IK_YDOF | IK_ZDOF) == 0 { continue; }
                let to_eff = vsub(*pos.last().unwrap(), pos[j]);
                let to_goal = vsub(goal, pos[j]);
                if vlen(to_eff) < 1e-9 || vlen(to_goal) < 1e-9 { continue; }
                let mut axis = vcross(vnorm(to_eff), vnorm(to_goal));
                // Remove locked axes; weight by (1 - stiffness).
                let locks = [IK_XDOF, IK_YDOF, IK_ZDOF];
                for a in 0..3 {
                    if seg.dof & locks[a] == 0 { axis[a] = 0.0; }
                    axis[a] *= 1.0 - seg.stiffness[a].clamp(0.0, 1.0);
                }
                let axis_len = vlen(axis);
                if axis_len < 1e-9 { continue; }
                let cosang = vdot(vnorm(to_eff), vnorm(to_goal)).clamp(-1.0, 1.0);
                let mut angle = cosang.acos() * data.weight.clamp(0.0, 1.0);
                // Euler limits clamp accumulated rotation per axis.
                let axis_u = vscale(axis, 1.0 / axis_len);
                for a in 0..3 {
                    if let Some((lo, hi)) = seg.limits[a] {
                        let projected = euler_acc[j][a] + axis_u[a] * angle;
                        if projected > hi && axis_u[a] > 1e-6 {
                            angle = angle.min((hi - euler_acc[j][a]) / axis_u[a]);
                        } else if projected < lo && axis_u[a] < -1e-6 {
                            angle = angle.min((lo - euler_acc[j][a]) / axis_u[a]);
                        }
                    }
                }
                if angle <= 1e-9 { continue; }
                let origin = pos[j];
                for p in pos.iter_mut().skip(j + 1) {
                    *p = rotate_about(*p, origin, axis_u, angle);
                }
                for a in 0..3 { euler_acc[j][a] += axis_u[a] * angle; }
            }
        }
    }

    // Pole vector: rotate mid joints around root->effector axis so the
    // chain plane faces the pole, then apply poleangle offset.
    let mut pole_angle = data.poleangle;
    if data.has_pole_target && pos.len() > 2 {
        let root = pos[0];
        let axis = vnorm(vsub(*pos.last().unwrap(), root));
        if vlen(axis) > 1e-9 {
            let mid = pos[pos.len() / 2];
            let proj = |p: Vec3| {
                let v = vsub(p, root);
                vsub(v, vscale(axis, vdot(v, axis)))
            };
            let (a, b) = (proj(mid), proj(data.pole_pos));
            if vlen(a) > 1e-9 && vlen(b) > 1e-9 {
                let ang = vdot(vnorm(a), vnorm(b)).clamp(-1.0, 1.0).acos()
                    * if vdot(vcross(a, b), axis) < 0.0 { -1.0 } else { 1.0 };
                pole_angle = ang;
                let total = ang + data.poleangle;
                for p in pos.iter_mut().skip(1).take(pos.len() - 2) {
                    *p = rotate_about(*p, root, axis, total);
                }
            }
        }
    }

    // Enforce blending against the unsolved pose.
    if enforce < 1.0 {
        for (p, s) in pos.iter_mut().zip(start_pos.iter()) {
            *p = vadd(vscale(*s, 1.0 - enforce), vscale(*p, enforce));
        }
        for e in euler_acc.iter_mut() { *e = vscale(*e, enforce); }
    }
    // Orientation goal blends tip euler toward goal_euler.
    if data.flag & CONSTRAINT_IK_ROT != 0 && data.orientweight != 0.0
        && data.flag & CONSTRAINT_IK_AUTO == 0 {
        if let Some(last) = euler_acc.last_mut() {
            let w = data.orientweight.clamp(0.0, 1.0) * enforce;
            for a in 0..3 { last[a] += (data.goal_euler[a] - last[a]) * w; }
        }
    }
    let effector = *pos.last().unwrap();
    SolveResult {
        joint_positions: pos, effector,
        error: vlen(vsub(effector, goal)),
        iterations_used: used, pole_angle,
    }
}

/// `execute_posetree`: solve every target, store basis changes and
/// per-channel stretch (relative to parent stretch, as upstream), and
/// honour GETANGLE by writing the measured pole angle back.
pub fn execute_posetree(pose: &mut bPose, tree_index: usize) {
    let tree = pose.trees[tree_index].clone();
    let mut basis = vec![[0.0f32; 3]; tree.channels.len()];
    let mut stretch = vec![1.0f32; tree.channels.len()];
    for target in &tree.targets {
        let result = solve_chain(pose, &tree, target);
        // Basis change approximated from joint displacement direction:
        // euler delta that swings each segment to its solved direction.
        for j in 0..=target.tip {
            let solved_dir = vnorm(vsub(result.joint_positions[j + 1], result.joint_positions[j]));
            let rest_dir = {
                let head = pose.channels[tree.channels[j]].head;
                let next = if j + 1 < tree.channels.len() {
                    pose.channels[tree.channels[j + 1]].head
                } else {
                    vadd(head, [0.0, pose.channels[tree.channels[j]].bone_length, 0.0])
                };
                vnorm(vsub(next, head))
            };
            let axis = vcross(rest_dir, solved_dir);
            if vlen(axis) > 1e-9 {
                let ang = vdot(rest_dir, solved_dir).clamp(-1.0, 1.0).acos();
                basis[j] = vadd(basis[j], vscale(vnorm(axis), ang));
            }
            if tree.stretch && pose.channels[tree.channels[j]].ikstretch > 0.0 {
                let len = vlen(vsub(result.joint_positions[j + 1], result.joint_positions[j]));
                let rest = pose.channels[tree.channels[j]].bone_length;
                stretch[j] = if rest == 0.0 { 1.0 } else { len / rest };
            }
        }
        let con = &mut pose.channels[target.con_channel].constraints[target.con_index];
        if con.data.flag & CONSTRAINT_IK_GETANGLE != 0 {
            con.data.poleangle = result.pole_angle;
            con.data.flag &= !CONSTRAINT_IK_GETANGLE;
        }
    }
    // Convert absolute stretch to parent-relative, scaling basis rows
    // upstream; here the factor itself is what callers consume.
    let mut relative = stretch.clone();
    for a in 0..tree.channels.len() {
        let parent_stretch = if tree.parents[a] >= 0 { stretch[tree.parents[a] as usize] } else { 1.0 };
        relative[a] = if parent_stretch == 0.0 { 1.0 } else { stretch[a] / parent_stretch };
    }
    pose.trees[tree_index].basis_change = basis;
    pose.trees[tree_index].stretch_factors = relative;
}

/// `where_is_ik_bone` stand-in: apply basis change, mark POSE_DONE.
pub fn where_is_ik_bone(pose: &mut bPose, channel: usize, basis_change: Vec3) {
    let ch = &mut pose.channels[channel];
    ch.euler = vadd(ch.euler, basis_change);
    ch.flag |= POSE_DONE;
}

pub fn free_posetree(tree: PoseTree) -> usize { tree.channels.len() }

pub fn iksolver_initialize_tree(_dg: &mut Depsgraph, _scene: &mut Scene, ob: &mut Object, _ctime: f32) {
    let tips: Vec<usize> = ob.pose.channels.iter().enumerate()
        .filter(|(_, c)| c.constflag & PCHAN_HAS_IK != 0).map(|(i, _)| i).collect();
    for tip in tips { initialize_posetree(&mut ob.pose, tip); }
    ob.pose.flag &= !POSE_WAS_REBUILT;
}

/// Execute all trees rooted at `root`; stops at the first non-kinematic
/// tree, skips solving when no target has influence (channels still get
/// POSE_CHAIN/POSE_DONE), frees each tree after use.
pub fn iksolver_execute_tree(_dg: &mut Depsgraph, _scene: &mut Scene, ob: &mut Object,
                             root: usize, _ctime: f32) {
    loop {
        let Some(ti) = ob.pose.trees.iter().position(|t| t.root_channel == root) else { break };
        if ob.pose.trees[ti].tree_type != CONSTRAINT_TYPE_KINEMATIC { return; }
        let has_influence = ob.pose.trees[ti].targets.iter().any(|tg| {
            ob.pose.channels[tg.con_channel].constraints[tg.con_index].has_influence()
        });
        let channels = ob.pose.trees[ti].channels.clone();
        for &c in &channels {
            ob.pose.channels[c].flag |= POSE_CHAIN;
            if !has_influence { ob.pose.channels[c].flag |= POSE_DONE; }
        }
        if has_influence {
            execute_posetree(&mut ob.pose, ti);
            let basis = ob.pose.trees[ti].basis_change.clone();
            for (a, &c) in channels.iter().enumerate() {
                let _ = make_dmat(&ob.pose, c);
                where_is_ik_bone(&mut ob.pose, c, basis.get(a).copied().unwrap_or([0.0; 3]));
            }
        }
        let tree = ob.pose.trees.remove(ti);
        free_posetree(tree);
    }
}

pub fn iksolver_release_tree(_scene: &mut Scene, ob: &mut Object, _ctime: f32) {
    iksolver_clear_data(&mut ob.pose);
}
pub fn iksolver_clear_data(pose: &mut bPose) {
    let roots: Vec<usize> = pose.channels.iter().enumerate()
        .filter(|(_, c)| c.flag & POSE_IKTREE != 0).map(|(i, _)| i).collect();
    for root in roots {
        loop {
            let Some(ti) = pose.trees.iter().position(|t| t.root_channel == root) else { break };
            if pose.trees[ti].tree_type != CONSTRAINT_TYPE_KINEMATIC { break; }
            let tree = pose.trees.remove(ti);
            free_posetree(tree);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain_pose(goal: Vec3) -> Object {
        let mut channels = Vec::new();
        for i in 0..3 {
            channels.push(bPoseChannel {
                name: format!("b{i}"),
                parent: if i == 0 { None } else { Some(i - 1) },
                head: [i as f32, 0.0, 0.0],
                bone_length: 1.0,
                constflag: if i == 2 { PCHAN_HAS_IK } else { 0 },
                constraints: if i == 2 { vec![bConstraint {
                    constraint_type: CONSTRAINT_TYPE_KINEMATIC, enforce: 1.0,
                    data: KinematicData { flag: CONSTRAINT_IK_POS | CONSTRAINT_IK_TIP,
                        has_target: true, goal_pos: goal, iterations: 100, ..Default::default() },
                    ..Default::default() }] } else { vec![] },
                ..Default::default()
            });
        }
        Object { pose: bPose { channels, flag: POSE_WAS_REBUILT, ..Default::default() },
                 ..Default::default() }
    }
    #[test]
    fn find_constraints_rules() {
        let mut ch = bPoseChannel::default();
        let mk = |flag: u32, tar: bool, arm: bool, sub_empty: bool, cflag: u32| bConstraint {
            constraint_type: CONSTRAINT_TYPE_KINEMATIC, flag: cflag, enforce: 1.0,
            data: KinematicData { flag, has_target: tar, target_is_armature: arm,
                                  subtarget_empty: sub_empty, ..Default::default() },
            ..Default::default() };
        ch.constraints = vec![
            mk(CONSTRAINT_IK_AUTO, false, false, true, CONSTRAINT_DISABLE), // auto wins
            mk(0, false, false, true, 0),                                    // no target
            mk(0, true, true, true, 0),                                      // armature, no sub
            mk(0, true, false, true, CONSTRAINT_DISABLE),                    // disabled
            mk(0, true, true, false, 0),                                     // ok
        ];
        assert_eq!(find_ik_constraints(&ch), vec![0, 4]);
    }
    #[test]
    fn solves_to_reachable_goal() {
        let mut ob = chain_pose([1.5, 1.5, 0.0]);
        iksolver_initialize_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0.0);
        assert_eq!(ob.pose.trees.len(), 1);
        assert_eq!(ob.pose.trees[0].channels, vec![0, 1, 2]);
        let tree = ob.pose.trees[0].clone();
        let r = solve_chain(&ob.pose, &tree, &tree.targets[0]);
        assert!(r.error < 0.05, "error {}", r.error);
    }
    #[test]
    fn execute_frees_tree_and_marks_done() {
        let mut ob = chain_pose([2.0, 1.0, 0.0]);
        iksolver_initialize_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0.0);
        iksolver_execute_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0, 0.0);
        assert!(ob.pose.trees.is_empty());
        assert!(ob.pose.channels.iter().all(|c| c.flag & POSE_DONE != 0));
    }
    #[test]
    fn rootbone_and_tip_exclusion() {
        let mut ob = chain_pose([0.0; 3]);
        ob.pose.channels[2].constraints[0].data.flag = CONSTRAINT_IK_POS; // no TIP
        ob.pose.channels[2].constraints[0].data.rootbone = 1;
        let list = collect_chain(&ob.pose, 2, &ob.pose.channels[2].constraints[0].data.clone());
        assert_eq!(list, vec![1]);
    }
    #[test]
    fn dof_and_stretch_stiffness() {
        let mut ch = bPoseChannel { ikflag: BONE_IK_NO_XDOF | BONE_IK_NO_ZDOF_TEMP,
                                    ikstretch: 0.5, ..Default::default() };
        assert_eq!(segment_dof(&ch, true), IK_YDOF | IK_TRANS_YDOF);
        ch.ikstretch = 0.0;
        assert_eq!(segment_dof(&ch, true), IK_YDOF);
        assert_eq!(stretch_stiffness(0.5), 0.75);
    }
    #[test]
    fn zero_enforce_skips_solve() {
        let mut ob = chain_pose([1.0, 2.0, 0.0]);
        ob.pose.channels[2].constraints[0].enforce = 0.0;
        iksolver_initialize_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0.0);
        iksolver_execute_tree(&mut Depsgraph::default(), &mut Scene::default(), &mut ob, 0, 0.0);
        assert!(ob.pose.channels.iter().all(|c| c.euler == [0.0; 3]));
    }
}
