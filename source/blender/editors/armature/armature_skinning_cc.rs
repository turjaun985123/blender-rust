//! Automatic skinning: create vertex groups from an armature by name,
//! by bone envelopes, or by heat weighting (`ED_object_vgroup_calc_from_armature`).
//! Heat diffusion itself lives in meshlaplacian.cc and is recorded here.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_skinning.cc";
pub const ORIGINAL_LINES: u32 = 512;
pub const STATUS: &str =
    "written-partial: heat-weight diffusion (meshlaplacian), bbone spline \
     setup, subdiv limit positions and x-mirror vertex lookup recorded as \
     actions/inputs";

pub const BONE_NO_DEFORM: u32 = 1 << 11;
pub const DG_LOCK_WEIGHT: u32 = 1 << 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupsMode { Name, Envelope, Auto }
impl GroupsMode {
    /// `ARM_GROUPS_*` values as passed by the parenting operator.
    pub fn from_int(mode: i32) -> Option<Self> {
        match mode { 1 => Some(Self::Name), 2 => Some(Self::Envelope),
                     3 => Some(Self::Auto), _ => None }
    }
    pub fn is_heat(&self) -> bool { matches!(self, GroupsMode::Auto) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SkinBone {
    pub name: String,
    pub flag: u32,
    pub segments: usize,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub rad_head: f32,
    pub rad_tail: f32,
    pub dist: f32,
    /// Pose channel state; None when the bone has no pose channel.
    pub pose: Option<PoseState>,
    pub in_visible_collection: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoseState { pub hidden: bool, pub selected: bool }
impl SkinBone {
    pub fn new(name: &str, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), flag: 0, segments: 1, head, tail,
               rad_head: 0.1, rad_tail: 0.1, dist: 0.25,
               pose: Some(PoseState { hidden: false, selected: true }),
               in_visible_collection: true }
    }
    pub fn deform(&self) -> bool { self.flag & BONE_NO_DEFORM == 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeformGroup {
    pub name: String,
    pub flag: u32,
    /// (vertex index, weight) memberships.
    pub weights: Vec<(usize, f32)>,
}
impl DeformGroup {
    pub fn new(name: &str) -> Self { Self { name: name.into(), flag: 0, weights: vec![] } }
    pub fn locked(&self) -> bool { self.flag & DG_LOCK_WEIGHT != 0 }
    /// `vgroup_vert_add` with WEIGHT_REPLACE.
    pub fn vert_add_replace(&mut self, vert: usize, weight: f32) {
        if let Some(w) = self.weights.iter_mut().find(|(v, _)| *v == vert) {
            w.1 = weight;
        } else {
            self.weights.push((vert, weight));
        }
    }
    pub fn vert_remove(&mut self, vert: usize) {
        self.weights.retain(|(v, _)| *v != vert);
    }
    pub fn weight_of(&self, vert: usize) -> f32 {
        self.weights.iter().find(|(v, _)| *v == vert).map(|w| w.1).unwrap_or(0.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SkinAction {
    CreateGroup { name: String },
    ClampGroupDataRange { previous_count: usize },
    RebuildPose,
    HeatWeight { bones: Vec<String> },
    Report { message: String },
}

/// `bone_skinnable_cb`: count of list slots this bone occupies — its
/// bbone segment count under heat weighting, else 1; 0 when not
/// skinnable (no pose channel, no-deform, or hidden in weight paint).
pub fn bone_skinnable_cb(bone: &SkinBone, heat: bool, is_weight_paint: bool) -> usize {
    let Some(pose) = bone.pose else { return 0 };
    if is_weight_paint && pose.hidden { return 0; }
    if !bone.deform() { return 0; }
    if heat { bone.segments.max(1) } else { 1 }
}

/// `vgroup_add_unique_bone_cb`: create an empty group for each deform
/// bone that lacks one. Returns how many were added.
pub fn vgroup_add_unique_bone_cb(bone: &SkinBone, groups: &mut Vec<DeformGroup>) -> usize {
    if bone.deform() && !groups.iter().any(|g| g.name == bone.name) {
        groups.push(DeformGroup::new(&bone.name));
        1
    } else { 0 }
}

/// `dgroup_skinnable_cb`: resolve (creating if needed) the deform group
/// for a bone; locked groups and, in weight paint, unselected/invisible
/// bones resolve to None so their weights are left alone.
pub fn dgroup_skinnable_cb(bone: &SkinBone, groups: &mut Vec<DeformGroup>,
                           heat: bool, is_weight_paint: bool) -> Option<usize> {
    if !bone.deform() { return None; }
    let pose = bone.pose?;
    if is_weight_paint && pose.hidden { return None; }
    let _ = heat; // segment expansion handled by the caller's slot list
    if !is_weight_paint || (bone.in_visible_collection && pose.selected) {
        let idx = match groups.iter().position(|g| g.name == bone.name) {
            Some(i) => i,
            None => { groups.push(DeformGroup::new(&bone.name)); groups.len() - 1 }
        };
        if groups[idx].locked() { return None; }
        Some(idx)
    } else {
        None
    }
}

/// Distance factor of a point to a bone envelope (`distfactor_to_bone`):
/// 1 inside the head/tail radius blend, falling to 0 at `dist` beyond it.
pub fn distfactor_to_bone(co: [f32; 3], root: [f32; 3], tip: [f32; 3],
                          rad_head: f32, rad_tail: f32, dist: f32) -> f32 {
    let axis = [tip[0]-root[0], tip[1]-root[1], tip[2]-root[2]];
    let len2 = axis[0]*axis[0] + axis[1]*axis[1] + axis[2]*axis[2];
    let t = if len2 == 0.0 { 0.0 } else {
        let rel = [co[0]-root[0], co[1]-root[1], co[2]-root[2]];
        ((rel[0]*axis[0] + rel[1]*axis[1] + rel[2]*axis[2]) / len2).clamp(0.0, 1.0)
    };
    let closest = [root[0]+axis[0]*t, root[1]+axis[1]*t, root[2]+axis[2]*t];
    let d = ((co[0]-closest[0]).powi(2) + (co[1]-closest[1]).powi(2)
             + (co[2]-closest[2]).powi(2)).sqrt();
    let radius = rad_head + (rad_tail - rad_head) * t;
    if d <= radius { 1.0 }
    else if dist <= 0.0 || d >= radius + dist { 0.0 }
    else { 1.0 - (d - radius) / dist }
}

/// One expanded skinnable slot: a bone, or one bbone segment of it.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneSlot {
    pub bone: usize,
    pub root: [f32; 3],
    pub tip: [f32; 3],
    pub group: Option<usize>,
    pub selected: bool,
}

/// Build the slot list (`add_verts_to_dgroups` first half): skinnable
/// bones expanded by segment under heat, groups resolved, selection
/// gating applied in weight-paint mode.
pub fn build_bone_slots(bones: &[SkinBone], groups: &mut Vec<DeformGroup>,
                        heat: bool, is_weight_paint: bool) -> Vec<BoneSlot> {
    let mut slots = Vec::new();
    for (i, bone) in bones.iter().enumerate() {
        let count = bone_skinnable_cb(bone, heat, is_weight_paint);
        if count == 0 { continue; }
        let group = dgroup_skinnable_cb(bone, groups, heat, is_weight_paint);
        let selected = if is_weight_paint {
            bone.in_visible_collection
                && bone.pose.map(|p| p.selected).unwrap_or(false)
        } else { true };
        for seg in 0..count {
            let (t0, t1) = (seg as f32 / count as f32, (seg + 1) as f32 / count as f32);
            let lerp = |t: f32| [bone.head[0] + (bone.tail[0]-bone.head[0]) * t,
                                  bone.head[1] + (bone.tail[1]-bone.head[1]) * t,
                                  bone.head[2] + (bone.tail[2]-bone.head[2]) * t];
            slots.push(BoneSlot { bone: i, root: lerp(t0), tip: lerp(t1), group, selected });
        }
    }
    slots
}

/// `envelope_bone_weighting`: for each vertex, replace/remove its weight
/// in each selected bone's group by envelope factor; mirrored vertices
/// (supplied by caller, -1 for none) get the same weight in the flipped
/// group. `mask` restricts to selected verts in weight paint.
#[allow(clippy::too_many_arguments)]
pub fn envelope_bone_weighting(verts: &[[f32; 3]], bones: &[SkinBone],
                               slots: &[BoneSlot], groups: &mut [DeformGroup],
                               flip_groups: &[Option<usize>],
                               mirror_verts: &[i32], mask: Option<&[bool]>,
                               scale: f32) {
    for (vi, co) in verts.iter().enumerate() {
        if let Some(mask) = mask {
            if !mask.get(vi).copied().unwrap_or(false) { continue; }
        }
        let iflip = mirror_verts.get(vi).copied().unwrap_or(-1);
        for (si, slot) in slots.iter().enumerate() {
            if !slot.selected { continue; }
            let bone = &bones[slot.bone];
            let factor = distfactor_to_bone(*co, slot.root, slot.tip,
                bone.rad_head * scale, bone.rad_tail * scale, bone.dist * scale);
            if let Some(gi) = slot.group {
                if factor != 0.0 { groups[gi].vert_add_replace(vi, factor); }
                else { groups[gi].vert_remove(vi); }
            }
            if iflip >= 0 {
                if let Some(Some(fg)) = flip_groups.get(si) {
                    if factor != 0.0 { groups[*fg].vert_add_replace(iflip as usize, factor); }
                    else { groups[*fg].vert_remove(iflip as usize); }
                }
            }
        }
    }
}

/// Flipped group index per slot (`dgroupflip`): group whose name is the
/// side-flipped bone name, when mirroring.
pub fn flip_group_indices(slots: &[BoneSlot], bones: &[SkinBone],
                          groups: &[DeformGroup], mirror: bool) -> Vec<Option<usize>> {
    slots.iter().map(|slot| {
        if !mirror || slot.group.is_none() { return None; }
        let flipped = flip_side_name(&bones[slot.bone].name);
        if flipped == bones[slot.bone].name { None }
        else { groups.iter().position(|g| g.name == flipped) }
    }).collect()
}

fn flip_side_name(name: &str) -> String {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L")] {
        if let Some(stem) = name.strip_suffix(a) { return format!("{stem}{b}"); }
    }
    name.to_string()
}

/// `ED_object_vgroup_calc_from_armature`.
pub fn ed_object_vgroup_calc_from_armature(mode: GroupsMode, bones: &[SkinBone],
                                           verts: &[[f32; 3]],
                                           groups: &mut Vec<DeformGroup>,
                                           mirror: bool, is_weight_paint: bool,
                                           mirror_verts: &[i32],
                                           mask: Option<&[bool]>)
    -> Vec<SkinAction> {
    let mut actions = Vec::new();
    match mode {
        GroupsMode::Name => {
            let previous = groups.len();
            let mut added = 0;
            for bone in bones {
                let n = vgroup_add_unique_bone_cb(bone, groups);
                if n > 0 { actions.push(SkinAction::CreateGroup { name: bone.name.clone() }); }
                added += n;
            }
            if added > 0 {
                // Stale weights beyond the old group count are clamped away.
                actions.push(SkinAction::ClampGroupDataRange { previous_count: previous });
            }
        }
        GroupsMode::Envelope | GroupsMode::Auto => {
            let heat = mode.is_heat();
            let slots = build_bone_slots(bones, groups, heat, is_weight_paint);
            if slots.is_empty() { return actions; }
            if heat {
                actions.push(SkinAction::HeatWeight {
                    bones: slots.iter().map(|s| bones[s.bone].name.clone()).collect(),
                });
            } else {
                let flips = flip_group_indices(&slots, bones, groups, mirror);
                envelope_bone_weighting(verts, bones, &slots, groups, &flips,
                                        mirror_verts, mask, 1.0);
            }
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bones() -> Vec<SkinBone> {
        let mut a = SkinBone::new("arm.L", [0.0,0.0,0.0], [0.0,1.0,0.0]);
        a.rad_head = 0.2; a.rad_tail = 0.2; a.dist = 0.3;
        let mut b = SkinBone::new("arm.R", [1.0,0.0,0.0], [1.0,1.0,0.0]);
        b.rad_head = 0.2; b.rad_tail = 0.2; b.dist = 0.3;
        let mut c = SkinBone::new("ctrl", [0.0,0.0,0.0], [0.0,1.0,0.0]);
        c.flag = BONE_NO_DEFORM;
        vec![a, b, c]
    }
    #[test]
    fn name_mode_creates_groups_for_deform_only() {
        let mut groups = vec![DeformGroup::new("arm.L")];
        let actions = ed_object_vgroup_calc_from_armature(
            GroupsMode::Name, &bones(), &[], &mut groups, false, false, &[], None);
        assert_eq!(groups.len(), 2);
        assert!(actions.contains(&SkinAction::ClampGroupDataRange { previous_count: 1 }));
    }
    #[test]
    fn envelope_weights_and_mirror() {
        let bones = bones();
        let mut groups = Vec::new();
        // Vert 0 on arm.L axis, vert 1 far away; mirror of 0 is 2.
        let verts = [[0.0,0.5,0.0], [5.0,5.0,5.0], [1.0,0.5,0.0]];
        ed_object_vgroup_calc_from_armature(
            GroupsMode::Envelope, &bones, &verts, &mut groups, true, false,
            &[2, -1, 0], None);
        let gl = groups.iter().find(|g| g.name == "arm.L").unwrap();
        let gr = groups.iter().find(|g| g.name == "arm.R").unwrap();
        assert_eq!(gl.weight_of(0), 1.0);
        assert_eq!(gl.weight_of(1), 0.0);
        assert_eq!(gr.weight_of(2), 1.0); // mirrored weight landed in flipped group
        assert!(groups.iter().all(|g| g.name != "ctrl"));
    }
    #[test]
    fn distfactor_falloff() {
        let root = [0.0,0.0,0.0]; let tip = [0.0,1.0,0.0];
        assert_eq!(distfactor_to_bone([0.1,0.5,0.0], root, tip, 0.2, 0.2, 0.3), 1.0);
        let mid = distfactor_to_bone([0.35,0.5,0.0], root, tip, 0.2, 0.2, 0.3);
        assert!((mid - 0.5).abs() < 1e-6);
        assert_eq!(distfactor_to_bone([0.6,0.5,0.0], root, tip, 0.2, 0.2, 0.3), 0.0);
    }
    #[test]
    fn skinnable_gating_and_segments() {
        let mut b = SkinBone::new("bbone", [0.0;3], [0.0,1.0,0.0]);
        b.segments = 4;
        assert_eq!(bone_skinnable_cb(&b, true, false), 4);
        assert_eq!(bone_skinnable_cb(&b, false, false), 1);
        b.pose = Some(PoseState { hidden: true, selected: true });
        assert_eq!(bone_skinnable_cb(&b, true, true), 0);
        assert_eq!(bone_skinnable_cb(&b, true, false), 4);
        b.pose = None;
        assert_eq!(bone_skinnable_cb(&b, true, false), 0);
    }
    #[test]
    fn locked_group_resolves_none() {
        let bones = bones();
        let mut groups = vec![DeformGroup { name: "arm.L".into(),
                                            flag: DG_LOCK_WEIGHT, weights: vec![] }];
        assert_eq!(dgroup_skinnable_cb(&bones[0], &mut groups, false, false), None);
    }
}
