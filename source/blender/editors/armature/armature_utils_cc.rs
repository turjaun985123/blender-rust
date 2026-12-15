//! Armature edit-mode utilities: edit-bone list surgery, selection flag
//! handling, mirrored-bone lookup, bone matrix conversion, and the
//! edit<->rest pose conversion (`make_boneList`, `ED_armature_from_edit`,
//! `ED_armature_to_edit`). Depsgraph/RNA tagging is recorded as actions.
pub const ORIGINAL_PATH: &str = "source/blender/editors/armature/armature_utils.cc";
pub const ORIGINAL_LINES: u32 = 1008;
pub const STATUS: &str =
    "written-partial: depsgraph/ID user-count tagging, pose-channel and \
     constraint rebuild in from_edit, and BKE armature matrix internals \
     recorded as actions";

pub mod bone_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const ROOTSEL: u32 = 1 << 1;
    pub const TIPSEL: u32 = 1 << 2;
    pub const CONNECTED: u32 = 1 << 4;
    pub const HIDDEN_P: u32 = 1 << 6;
    pub const HIDDEN_A: u32 = 1 << 10;
    /// Selection bits proper (cleared when a bone is hidden).
    pub const SELECT_MASK: u32 = SELECTED | ROOTSEL | TIPSEL;
}
use bone_flag::*;

#[derive(Clone, Debug, PartialEq)]
pub struct EditBone {
    pub name: String,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub parent: Option<usize>,
    pub flag: u32,
    pub rad_head: f32,
    pub rad_tail: f32,
    pub dist: f32,
    pub collections: Vec<String>,
    /// Temp tag used by mirrored-selection walks (`BONE_TEMP_TAG` role).
    pub temp_tag: bool,
}
impl EditBone {
    pub fn new(name: &str, head: [f32; 3], tail: [f32; 3]) -> Self {
        Self { name: name.into(), head, tail, roll: 0.0, parent: None, flag: 0,
               rad_head: 0.1, rad_tail: 0.1, dist: 0.25, collections: vec![], temp_tag: false }
    }
    pub fn length(&self) -> f32 {
        let d = [self.tail[0]-self.head[0], self.tail[1]-self.head[1], self.tail[2]-self.head[2]];
        (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt()
    }
    pub fn is_selected(&self) -> bool { self.flag & SELECTED != 0 }
    pub fn is_hidden(&self) -> bool { self.flag & HIDDEN_A != 0 }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    TagDepsgraph { what: &'static str },
    FreeBone { name: String },
    RebuildPoseChannels,
    RebuildConstraints,
    SyncSelection,
}

/// `ED_armature_edit_sync_selection`: a bone counts selected when either
/// joint is selected; root/tip bits are then made consistent with it —
/// selecting a joint selects the bone, deselecting both clears it.
pub fn ed_armature_edit_sync_selection(edbo: &mut [EditBone]) {
    for b in edbo.iter_mut() {
        if b.flag & (ROOTSEL | TIPSEL) != 0 {
            b.flag |= SELECTED;
        } else if b.flag & SELECTED == 0 {
            // Nothing selected: joint bits already clear.
        }
        if b.flag & SELECTED != 0 && b.flag & (ROOTSEL | TIPSEL) == 0 {
            b.flag |= ROOTSEL | TIPSEL;
        }
    }
}

/// `bone_looper`: walk bones (children after parents as stored), stop and
/// propagate on the first nonzero callback result.
pub fn bone_looper<F: FnMut(&EditBone) -> i32>(bones: &[EditBone], mut f: F) -> i32 {
    for b in bones { let r = f(b); if r != 0 { return r; } }
    0
}

/// `ED_armature_ebone_remove_ex`: unlink children (they keep their head
/// position; connected children are disconnected first when asked), then
/// remove the bone, fixing parent indices. Returns recorded actions.
pub fn ed_armature_ebone_remove_ex(edbo: &mut Vec<EditBone>, index: usize,
                                   clear_connected: bool) -> Vec<Action> {
    let removed = edbo[index].name.clone();
    for b in edbo.iter_mut() {
        if b.parent == Some(index) {
            b.parent = None;
            if clear_connected { b.flag &= !CONNECTED; }
        } else if let Some(p) = b.parent {
            if p > index { b.parent = Some(p - 1); }
        }
    }
    edbo.remove(index);
    vec![Action::FreeBone { name: removed }, Action::TagDepsgraph { what: "armature" }]
}
pub fn ed_armature_ebone_remove(edbo: &mut Vec<EditBone>, index: usize) -> Vec<Action> {
    ed_armature_ebone_remove_ex(edbo, index, true)
}

/// `bone_free`: release of collections/properties, recorded.
pub fn bone_free(bone: &EditBone) -> Action { Action::FreeBone { name: bone.name.clone() } }

/// `ED_armature_ebone_is_child_recursive`.
pub fn ed_armature_ebone_is_child_recursive(edbo: &[EditBone], parent: usize, child: usize) -> bool {
    let mut cur = edbo[child].parent;
    while let Some(p) = cur {
        if p == parent { return true; }
        cur = edbo[p].parent;
    }
    false
}

/// Ancestor chain including the bone itself, nearest first.
pub fn ancestors(edbo: &[EditBone], mut index: usize) -> Vec<usize> {
    let mut out = vec![index];
    while let Some(p) = edbo[index].parent { out.push(p); index = p; }
    out
}

/// `ED_armature_ebone_find_shared_parent`: deepest bone ancestral to all
/// given bones (a bone counts as its own ancestor here), or None.
pub fn ed_armature_ebone_find_shared_parent(edbo: &[EditBone], children: &[usize]) -> Option<usize> {
    let (first, rest) = children.split_first()?;
    for cand in ancestors(edbo, *first) {
        if rest.iter().all(|c| *c == cand || ed_armature_ebone_is_child_recursive(edbo, cand, *c)) {
            return Some(cand);
        }
    }
    None
}

fn sub(a: [f32;3], b: [f32;3]) -> [f32;3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn cross(a: [f32;3], b: [f32;3]) -> [f32;3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn dot(a: [f32;3], b: [f32;3]) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn normalize(v: [f32;3]) -> [f32;3] {
    let l = dot(v, v).sqrt();
    if l == 0.0 { v } else { [v[0]/l, v[1]/l, v[2]/l] }
}

/// `ED_armature_ebone_to_mat3`: Y axis along head->tail, X/Z from roll.
/// Returns columns [x, y, z] as rows of the basis vectors.
pub fn ed_armature_ebone_to_mat3(bone: &EditBone) -> [[f32; 3]; 3] {
    let y = normalize(sub(bone.tail, bone.head));
    // Reference axis least parallel to Y, as in the BKE bone matrix code.
    let reference = if y[2].abs() < 0.999 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x0 = normalize(cross(y, reference));
    let z0 = cross(x0, y);
    let (s, c) = bone.roll.sin_cos();
    let x = [x0[0]*c + z0[0]*s, x0[1]*c + z0[1]*s, x0[2]*c + z0[2]*s];
    let z = [z0[0]*c - x0[0]*s, z0[1]*c - x0[1]*s, z0[2]*c - x0[2]*s];
    [x, y, z]
}
pub fn ed_armature_ebone_to_mat4(bone: &EditBone) -> [[f32; 4]; 4] {
    let m = ed_armature_ebone_to_mat3(bone);
    [[m[0][0], m[0][1], m[0][2], 0.0],
     [m[1][0], m[1][1], m[1][2], 0.0],
     [m[2][0], m[2][1], m[2][2], 0.0],
     [bone.head[0], bone.head[1], bone.head[2], 1.0]]
}

/// `ED_armature_ebone_from_mat3`: recover roll from a basis whose Y axis
/// is the bone direction; head/tail length is preserved.
pub fn ed_armature_ebone_from_mat3(bone: &mut EditBone, mat: [[f32; 3]; 3]) {
    let len = bone.length();
    let y = normalize(mat[1]);
    bone.tail = [bone.head[0] + y[0]*len, bone.head[1] + y[1]*len, bone.head[2] + y[2]*len];
    let reference = if y[2].abs() < 0.999 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let x0 = normalize(cross(y, reference));
    let z0 = cross(x0, y);
    bone.roll = dot(mat[0], z0).atan2(dot(mat[0], x0));
}
pub fn ed_armature_ebone_from_mat4(bone: &mut EditBone, mat: [[f32; 4]; 4]) {
    bone.head = [mat[3][0], mat[3][1], mat[3][2]];
    ed_armature_ebone_from_mat3(bone, [[mat[0][0], mat[0][1], mat[0][2]],
                                       [mat[1][0], mat[1][1], mat[1][2]],
                                       [mat[2][0], mat[2][1], mat[2][2]]]);
}

pub fn ed_armature_ebone_find_name(edbo: &[EditBone], name: &str) -> Option<usize> {
    edbo.iter().position(|b| b.name == name)
}

/// Mirrored counterpart name: flip the side suffix/prefix (.L<->.R,
/// _L<->_R, left<->right), as `BKE_armature_bone_name_mirrored` does.
pub fn mirrored_name(name: &str) -> Option<String> {
    for (a, b) in [(".L", ".R"), (".R", ".L"), ("_L", "_R"), ("_R", "_L"),
                   (".l", ".r"), (".r", ".l"), ("Left", "Right"), ("Right", "Left"),
                   ("left", "right"), ("right", "left")] {
        if let Some(stem) = name.strip_suffix(a) {
            return Some(format!("{stem}{b}"));
        }
    }
    for (a, b) in [("L.", "R."), ("R.", "L."), ("L_", "R_"), ("R_", "L_")] {
        if let Some(stem) = name.strip_prefix(a) {
            return Some(format!("{b}{stem}"));
        }
    }
    None
}

/// `ED_armature_ebone_get_mirrored`.
pub fn ed_armature_ebone_get_mirrored(edbo: &[EditBone], index: usize) -> Option<usize> {
    let name = mirrored_name(&edbo[index].name)?;
    ed_armature_ebone_find_name(edbo, &name)
}

/// `armature_select_mirrored_ex`: select the mirror of every bone carrying
/// `flag`; returns how many mirrors were newly selected.
pub fn armature_select_mirrored_ex(edbo: &mut [EditBone], flag: u32) -> usize {
    let sources: Vec<usize> = edbo.iter().enumerate()
        .filter(|(_, b)| b.flag & flag != 0).map(|(i, _)| i).collect();
    let mut changed = 0;
    for src in sources {
        if let Some(m) = ed_armature_ebone_get_mirrored(edbo, src) {
            if edbo[m].flag & SELECT_MASK != SELECT_MASK {
                edbo[m].flag |= SELECT_MASK;
                changed += 1;
            }
        }
    }
    changed
}
pub fn armature_select_mirrored(edbo: &mut [EditBone]) -> usize {
    armature_select_mirrored_ex(edbo, SELECTED)
}

/// `armature_tag_select_mirrored`: tag mirrors of selected bones without
/// changing selection yet (transform mirror update consumes the tags).
pub fn armature_tag_select_mirrored(edbo: &mut [EditBone]) {
    for b in edbo.iter_mut() { b.temp_tag = false; }
    let sources: Vec<usize> = edbo.iter().enumerate()
        .filter(|(_, b)| b.is_selected()).map(|(i, _)| i).collect();
    for src in sources {
        if let Some(m) = ed_armature_ebone_get_mirrored(edbo, src) {
            edbo[m].temp_tag = true;
        }
    }
}

/// `armature_tag_unselect`: clear selection on tagged bones, then untag.
pub fn armature_tag_unselect(edbo: &mut [EditBone]) {
    for b in edbo.iter_mut() {
        if b.temp_tag { b.flag &= !SELECT_MASK; b.temp_tag = false; }
    }
}

/// `ED_armature_ebone_transform_mirror_update`: copy the mirrored
/// transform (X negated, roll negated) onto the counterpart; with
/// `check_select`, only when the counterpart is tagged/selected.
pub fn ed_armature_ebone_transform_mirror_update(edbo: &mut [EditBone], index: usize,
                                                 check_select: bool) -> bool {
    let Some(m) = ed_armature_ebone_get_mirrored(edbo, index) else { return false };
    if check_select && !edbo[m].temp_tag && !edbo[m].is_selected() { return false; }
    let src = edbo[index].clone();
    let dst = &mut edbo[m];
    dst.head = [-src.head[0], src.head[1], src.head[2]];
    dst.tail = [-src.tail[0], src.tail[1], src.tail[2]];
    dst.roll = -src.roll;
    dst.rad_head = src.rad_head;
    dst.rad_tail = src.rad_tail;
    true
}

/// `ED_armature_edit_transform_mirror_update`: apply the above to every
/// selected bone.
pub fn ed_armature_edit_transform_mirror_update(edbo: &mut [EditBone]) -> usize {
    let selected: Vec<usize> = edbo.iter().enumerate()
        .filter(|(_, b)| b.is_selected()).map(|(i, _)| i).collect();
    selected.iter().filter(|i| ed_armature_ebone_transform_mirror_update(edbo, **i, true)).count()
}

/// Rest-pose bone produced by `make_boneList` (recursive, parent first).
#[derive(Clone, Debug, PartialEq)]
pub struct RestBone {
    pub name: String,
    pub parent: Option<usize>,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub roll: f32,
    pub flag: u32,
    pub collections: Vec<String>,
    pub is_active: bool,
}

/// `make_boneList`: build the rest bone list from edit bones in tree
/// order (roots in list order, children recursively), copying collection
/// membership; returns the list and the active bone's new index.
pub fn make_bone_list(edbo: &[EditBone], active: Option<usize>) -> (Vec<RestBone>, Option<usize>) {
    fn walk(edbo: &[EditBone], parent: Option<usize>, out: &mut Vec<RestBone>,
            active: Option<usize>, r_active: &mut Option<usize>) {
        for (i, b) in edbo.iter().enumerate() {
            if b.parent != parent { continue; }
            let new_index = out.len();
            if active == Some(i) { *r_active = Some(new_index); }
            out.push(RestBone {
                name: b.name.clone(), parent, head: b.head, tail: b.tail, roll: b.roll,
                flag: b.flag & !SELECT_MASK, collections: b.collections.clone(),
                is_active: active == Some(i),
            });
            // Children record the new parent index via a second pass below.
            walk(edbo, Some(i), out, active, r_active);
            let _ = new_index;
        }
    }
    let mut out = Vec::new();
    let mut r_active = None;
    walk(edbo, None, &mut out, active, &mut r_active);
    // Remap parent edit indices to rest indices by name (names are unique).
    let edit_parent_name: Vec<Option<String>> = out.iter()
        .map(|rb| edbo.iter().find(|b| b.name == rb.name)
            .and_then(|b| b.parent).map(|p| edbo[p].name.clone())).collect();
    for (i, pname) in edit_parent_name.iter().enumerate() {
        out[i].parent = pname.as_ref()
            .and_then(|n| out.iter().position(|rb| &rb.name == n));
    }
    (out, r_active)
}

/// `ED_armature_from_edit`: rest pose rebuilt from edit bones; pose
/// channel/constraint rebuild recorded.
pub fn ed_armature_from_edit(edbo: &[EditBone], active: Option<usize>)
    -> (Vec<RestBone>, Option<usize>, Vec<Action>) {
    let (bones, act) = make_bone_list(edbo, active);
    (bones, act, vec![Action::RebuildPoseChannels, Action::RebuildConstraints,
                      Action::TagDepsgraph { what: "armature" }])
}

/// `ED_armature_to_edit`: edit bones created from the rest pose.
pub fn ed_armature_to_edit(rest: &[RestBone]) -> Vec<EditBone> {
    rest.iter().map(|rb| {
        let mut b = EditBone::new(&rb.name, rb.head, rb.tail);
        b.roll = rb.roll; b.parent = rb.parent; b.flag = rb.flag;
        b.collections = rb.collections.clone();
        b
    }).collect()
}

/// `ED_armature_edit_free` / listbase free & copy & temp-clear.
pub fn ed_armature_edit_free(edbo: &mut Vec<EditBone>) -> Vec<Action> {
    let actions = edbo.iter().map(bone_free).collect();
    edbo.clear();
    actions
}
pub fn ed_armature_ebone_listbase_copy(src: &[EditBone]) -> Vec<EditBone> { src.to_vec() }
pub fn ed_armature_ebone_listbase_temp_clear(edbo: &mut [EditBone]) {
    for b in edbo.iter_mut() { b.temp_tag = false; }
}

/// Selection flag accessors (`ED_armature_ebone_selectflag_*`,
/// `ED_armature_ebone_select_set`): hidden bones refuse selection.
pub fn ed_armature_ebone_selectflag_get(bone: &EditBone) -> u32 { bone.flag & SELECT_MASK }
pub fn ed_armature_ebone_selectflag_set(bone: &mut EditBone, flag: u32) {
    bone.flag = (bone.flag & !SELECT_MASK) | (flag & SELECT_MASK);
}
pub fn ed_armature_ebone_selectflag_enable(bone: &mut EditBone, flag: u32) {
    bone.flag |= flag & SELECT_MASK;
}
pub fn ed_armature_ebone_selectflag_disable(bone: &mut EditBone, flag: u32) {
    bone.flag &= !(flag & SELECT_MASK);
}
pub fn ed_armature_ebone_select_set(bone: &mut EditBone, select: bool) {
    if select && !bone.is_hidden() { bone.flag |= SELECT_MASK; }
    else if !select { bone.flag &= !SELECT_MASK; }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chain() -> Vec<EditBone> {
        let mut a = EditBone::new("root", [0.0,0.0,0.0], [0.0,1.0,0.0]);
        a.flag = SELECTED;
        let mut b = EditBone::new("arm.L", [0.0,1.0,0.0], [1.0,1.0,0.0]);
        b.parent = Some(0);
        let mut c = EditBone::new("arm.R", [0.0,1.0,0.0], [-1.0,1.0,0.0]);
        c.parent = Some(0);
        let mut d = EditBone::new("hand.L", [1.0,1.0,0.0], [2.0,1.0,0.0]);
        d.parent = Some(1); d.flag = CONNECTED;
        vec![a, b, c, d]
    }
    #[test]
    fn hierarchy_queries() {
        let edbo = chain();
        assert!(ed_armature_ebone_is_child_recursive(&edbo, 0, 3));
        assert!(!ed_armature_ebone_is_child_recursive(&edbo, 1, 2));
        assert_eq!(ed_armature_ebone_find_shared_parent(&edbo, &[3, 2]), Some(0));
        assert_eq!(ed_armature_ebone_find_shared_parent(&edbo, &[3, 1]), Some(1));
        assert_eq!(ed_armature_ebone_find_shared_parent(&edbo, &[]), None);
    }
    #[test]
    fn remove_reparents_and_disconnects() {
        let mut edbo = chain();
        ed_armature_ebone_remove(&mut edbo, 1);
        assert_eq!(edbo.len(), 3);
        let hand = edbo.iter().find(|b| b.name == "hand.L").unwrap();
        assert_eq!(hand.parent, None);
        assert_eq!(hand.flag & CONNECTED, 0);
    }
    #[test]
    fn mirror_lookup_and_select() {
        let mut edbo = chain();
        edbo[1].flag |= SELECT_MASK;
        assert_eq!(ed_armature_ebone_get_mirrored(&edbo, 1), Some(2));
        assert_eq!(mirrored_name("L_arm"), Some("R_arm".into()));
        assert_eq!(mirrored_name("spine"), None);
        assert_eq!(armature_select_mirrored(&mut edbo), 1);
        assert!(edbo[2].is_selected());
        armature_tag_select_mirrored(&mut edbo);
        assert!(edbo[1].temp_tag && edbo[2].temp_tag);
        armature_tag_unselect(&mut edbo);
        assert!(!edbo[1].is_selected() && !edbo[2].is_selected());
    }
    #[test]
    fn mat3_roundtrip_roll() {
        let mut b = EditBone::new("b", [0.0,0.0,0.0], [0.0,0.0,2.0]);
        b.roll = 0.7;
        let m = ed_armature_ebone_to_mat3(&b);
        let mut b2 = EditBone::new("b", [0.0,0.0,0.0], [0.0,0.0,2.0]);
        ed_armature_ebone_from_mat3(&mut b2, m);
        assert!((b2.roll - 0.7).abs() < 1e-5, "roll {}", b2.roll);
        assert!((b2.length() - 2.0).abs() < 1e-5);
    }
    #[test]
    fn make_bone_list_tree_order() {
        let edbo = chain();
        let (rest, active) = make_bone_list(&edbo, Some(3));
        let names: Vec<_> = rest.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["root", "arm.L", "hand.L", "arm.R"]);
        assert_eq!(active, Some(2));
        assert_eq!(rest[2].parent, Some(1));
        assert_eq!(rest[0].flag & SELECT_MASK, 0);
        let back = ed_armature_to_edit(&rest);
        assert_eq!(back[2].parent, Some(1));
    }
    #[test]
    fn sync_selection_and_hidden_refusal() {
        let mut edbo = chain();
        edbo[1].flag = ROOTSEL;
        ed_armature_edit_sync_selection(&mut edbo);
        assert!(edbo[1].is_selected());
        let mut h = EditBone::new("h", [0.0;3], [0.0,1.0,0.0]);
        h.flag = HIDDEN_A;
        ed_armature_ebone_select_set(&mut h, true);
        assert!(!h.is_selected());
    }
}
