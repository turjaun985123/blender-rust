//! Rust conversion of `source/blender/editors/object/object_constraint.cc`
//! (upstream commit 7d892b4e): constraint stack editing operators for
//! objects and pose bones, plus constraint-specific reset/inverse ops.
//! Operator definitions are data tables; stack logic runs over stand-ins.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_constraint.cc";
pub const ORIGINAL_LINES: u32 = 2842;
pub const STATUS: &str =
    "written-partial: DNA constraint data, RNA property editing, depsgraph relations and pose evaluation omitted";

pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
const RU: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperatorDef { pub name: &'static str, pub idname: &'static str, pub description: &'static str, pub flags: u32 }
const fn op(name: &'static str, idname: &'static str, description: &'static str) -> OperatorDef {
    OperatorDef { name, idname, description, flags: RU }
}
pub const OPERATORS: &[OperatorDef] = &[
    op("Reset Original Length", "CONSTRAINT_OT_stretchto_reset", "Reset original length of bone for Stretch To Constraint"),
    op("Reset Distance", "CONSTRAINT_OT_limitdistance_reset", "Reset limiting distance for Limit Distance Constraint"),
    op("Set Inverse", "CONSTRAINT_OT_childof_set_inverse", "Set inverse correction for Child Of constraint"),
    op("Clear Inverse", "CONSTRAINT_OT_childof_clear_inverse", "Clear inverse correction for Child Of constraint"),
    op("Auto Animate Path", "CONSTRAINT_OT_followpath_path_animate", "Add default animation for path used by constraint if it isn't animated already"),
    op("Set Inverse", "CONSTRAINT_OT_objectsolver_set_inverse", "Set inverse correction for Object Solver constraint"),
    op("Clear Inverse", "CONSTRAINT_OT_objectsolver_clear_inverse", "Clear inverse correction for Object Solver constraint"),
    op("Delete Constraint", "CONSTRAINT_OT_delete", "Remove constraint from constraint stack"),
    op("Apply Constraint", "CONSTRAINT_OT_apply", "Apply constraint and remove from the stack"),
    op("Duplicate Constraint", "CONSTRAINT_OT_copy", "Duplicate constraint at the same position in the stack"),
    op("Copy Constraint To Selected", "CONSTRAINT_OT_copy_to_selected", "Copy constraint to other selected objects/bones"),
    op("Move Constraint Down", "CONSTRAINT_OT_move_down", "Move constraint down in constraint stack"),
    op("Move Constraint Up", "CONSTRAINT_OT_move_up", "Move constraint up in constraint stack"),
    op("Move Constraint to Index", "CONSTRAINT_OT_move_to_index", "Change the constraint's position in the list so it evaluates after the set number of others"),
    op("Clear Pose Constraints", "POSE_OT_constraints_clear", "Clear all constraints from the selected bones"),
    op("Clear Object Constraints", "OBJECT_OT_constraints_clear", "Clear all constraints from the selected objects"),
    op("Copy Constraints to Selected Bones", "POSE_OT_constraints_copy", "Copy constraints to other selected bones"),
    op("Copy Constraints to Selected Objects", "OBJECT_OT_constraints_copy", "Copy constraints to other selected objects"),
    op("Add Constraint", "OBJECT_OT_constraint_add", "Add a constraint to the active object"),
    op("Add Constraint (with Targets)", "OBJECT_OT_constraint_add_with_targets", "Add a constraint to the active object, with target set to the selected objects/bones"),
    op("Add Constraint", "POSE_OT_constraint_add", "Add a constraint to the active bone"),
    op("Add Constraint (with Targets)", "POSE_OT_constraint_add_with_targets", "Add a constraint to the active bone, with target set to the selected Objects/Bones"),
    op("Add IK to Bone", "POSE_OT_ik_add", "Add an IK Constraint to the active Bone. The target can be a selected bone or object"),
    op("Remove IK", "POSE_OT_ik_clear", "Remove all IK Constraints from selected bones"),
];

/// `constraint_owner_items`: which stack an edit operator addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintOwner { Object, Bone }
impl ConstraintOwner {
    pub fn identifier(self) -> &'static str { match self { Self::Object => "OBJECT", Self::Bone => "BONE" } }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintType {
    ChildOf, FollowPath, LimitDistance, ObjectSolver, StretchTo, Ik, CopyLocation,
    CopyRotation, CopyScale, CopyTransforms, DampedTrack, TrackTo, LockedTrack,
    LimitLocation, LimitRotation, LimitScale, MaintainVolume, Action, Armature,
    CameraSolver, Floor, Pivot, Shrinkwrap, SplineIk, Transformation, Other,
}
impl ConstraintType {
    pub fn needs_target(self) -> bool {
        !matches!(self, Self::LimitLocation | Self::LimitRotation | Self::LimitScale | Self::Other)
    }
    pub fn identifier(self) -> &'static str {
        match self {
            Self::ChildOf => "CHILD_OF", Self::FollowPath => "FOLLOW_PATH",
            Self::LimitDistance => "LIMIT_DISTANCE", Self::ObjectSolver => "OBJECT_SOLVER",
            Self::StretchTo => "STRETCH_TO", Self::Ik => "IK",
            Self::CopyLocation => "COPY_LOCATION", Self::CopyRotation => "COPY_ROTATION",
            Self::CopyScale => "COPY_SCALE", Self::CopyTransforms => "COPY_TRANSFORMS",
            Self::DampedTrack => "DAMPED_TRACK", Self::TrackTo => "TRACK_TO",
            Self::LockedTrack => "LOCKED_TRACK", Self::LimitLocation => "LIMIT_LOCATION",
            Self::LimitRotation => "LIMIT_ROTATION", Self::LimitScale => "LIMIT_SCALE",
            Self::MaintainVolume => "MAINTAIN_VOLUME", Self::Action => "ACTION",
            Self::Armature => "ARMATURE", Self::CameraSolver => "CAMERA_SOLVER",
            Self::Floor => "FLOOR", Self::Pivot => "PIVOT", Self::Shrinkwrap => "SHRINKWRAP",
            Self::SplineIk => "SPLINE_IK", Self::Transformation => "TRANSFORM", Self::Other => "OTHER",
        }
    }
}

pub fn identity4() -> [f32; 16] {
    let mut m = [0.0; 16];
    m[0] = 1.0; m[5] = 1.0; m[10] = 1.0; m[15] = 1.0;
    m
}

#[derive(Debug, Clone, PartialEq)]
pub struct Constraint {
    pub name: String,
    pub kind: ConstraintType,
    pub influence: f32,
    pub enabled: bool,
    pub target: Option<String>,
    pub subtarget: String,
    pub inverse: [f32; 16],
    pub rest_value: f32,
    pub is_active: bool,
}
impl Constraint {
    pub fn new(kind: ConstraintType) -> Self {
        Self { name: kind.identifier().to_string(), kind, influence: 1.0, enabled: true,
               target: None, subtarget: String::new(), inverse: identity4(),
               rest_value: 0.0, is_active: false }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConstraintStack {
    pub owner_name: String,
    pub owner: Option<ConstraintOwner>,
    pub constraints: Vec<Constraint>,
}
impl ConstraintStack {
    pub fn new(owner_name: &str, owner: ConstraintOwner) -> Self {
        Self { owner_name: owner_name.to_string(), owner: Some(owner), constraints: Vec::new() }
    }
    pub fn active_index(&self) -> Option<usize> { self.constraints.iter().position(|c| c.is_active) }
    pub fn active(&self) -> Option<&Constraint> { self.constraints.iter().find(|c| c.is_active) }
    pub fn constraint_active_set(&mut self, index: usize) -> bool {
        if index >= self.constraints.len() { return false; }
        for (i, c) in self.constraints.iter_mut().enumerate() { c.is_active = i == index; }
        true
    }
    fn unique_name(&self, base: &str) -> String {
        if !self.constraints.iter().any(|c| c.name == base) { return base.to_string(); }
        let mut n = 1;
        loop {
            let candidate = format!("{base}.{n:03}");
            if !self.constraints.iter().any(|c| c.name == candidate) { return candidate; }
            n += 1;
        }
    }
    pub fn add(&mut self, mut constraint: Constraint) -> usize {
        constraint.name = self.unique_name(&constraint.name);
        self.constraints.push(constraint);
        let idx = self.constraints.len() - 1;
        self.constraint_active_set(idx);
        idx
    }
}

/// edit_constraint_poll_generic
pub fn edit_constraint_poll(stack: Option<&ConstraintStack>, editable: bool, required: Option<ConstraintType>) -> bool {
    if !editable { return false; }
    let Some(stack) = stack else { return false };
    match (stack.active(), required) {
        (Some(c), Some(kind)) => c.kind == kind,
        (Some(_), None) => true,
        _ => false,
    }
}
pub fn edit_constraint_liboverride_allowed_poll(stack: Option<&ConstraintStack>, allowed: bool) -> bool {
    allowed && stack.is_some_and(|s| s.active().is_some())
}
pub fn test_constraint<'a>(stack: &'a ConstraintStack, name: &str) -> Option<&'a Constraint> {
    stack.constraints.iter().find(|c| c.name == name)
}
pub fn constraint_type_get(stack: &ConstraintStack, name: &str) -> Option<ConstraintType> {
    test_constraint(stack, name).map(|c| c.kind)
}
pub fn set_constraint_nth_target(constraint: &mut Constraint, nth: usize, target: Option<String>, subtarget: &str) -> bool {
    if nth != 0 || !constraint.kind.needs_target() { return false; }
    constraint.target = target;
    constraint.subtarget = subtarget.to_string();
    true
}

// Type-specific resets / inverses
pub fn stretchto_reset(stack: &mut ConstraintStack, current_length: f32) -> bool {
    match stack.constraints.iter_mut().find(|c| c.is_active && c.kind == ConstraintType::StretchTo) {
        Some(c) => { c.rest_value = current_length; true } None => false,
    }
}
pub fn limitdistance_reset(stack: &mut ConstraintStack, current_distance: f32) -> bool {
    match stack.constraints.iter_mut().find(|c| c.is_active && c.kind == ConstraintType::LimitDistance) {
        Some(c) => { c.rest_value = current_distance; true } None => false,
    }
}
fn set_inverse(stack: &mut ConstraintStack, kind: ConstraintType, inverse: [f32; 16]) -> bool {
    match stack.constraints.iter_mut().find(|c| c.is_active && c.kind == kind) {
        Some(c) => { c.inverse = inverse; true } None => false,
    }
}
pub fn childof_set_inverse(stack: &mut ConstraintStack, inverse: [f32; 16]) -> bool {
    set_inverse(stack, ConstraintType::ChildOf, inverse)
}
pub fn childof_clear_inverse(stack: &mut ConstraintStack) -> bool {
    set_inverse(stack, ConstraintType::ChildOf, identity4())
}
pub fn childof_clear_inverse_poll(stack: Option<&ConstraintStack>) -> bool {
    edit_constraint_poll(stack, true, Some(ConstraintType::ChildOf))
}
pub fn objectsolver_set_inverse(stack: &mut ConstraintStack, inverse: [f32; 16]) -> bool {
    set_inverse(stack, ConstraintType::ObjectSolver, inverse)
}
pub fn objectsolver_clear_inverse(stack: &mut ConstraintStack) -> bool {
    set_inverse(stack, ConstraintType::ObjectSolver, identity4())
}
pub fn objectsolver_clear_inverse_poll(stack: Option<&ConstraintStack>) -> bool {
    edit_constraint_poll(stack, true, Some(ConstraintType::ObjectSolver))
}

#[derive(Debug, Clone, PartialEq)]
pub struct PathAnimation { pub frame_start: i32, pub frame_end: i32, pub offset_keys: Vec<(i32, f32)> }
pub fn followpath_path_animate(already_animated: bool, frame_start: i32, frame_end: i32) -> Option<PathAnimation> {
    if already_animated || frame_end <= frame_start { return None; }
    Some(PathAnimation { frame_start, frame_end, offset_keys: vec![(frame_start, 0.0), (frame_end, 1.0)] })
}

// Stack editing
pub fn constraint_remove(stack: &mut ConstraintStack, index: usize) -> Option<Constraint> {
    if index >= stack.constraints.len() { return None; }
    let removed = stack.constraints.remove(index);
    if removed.is_active && !stack.constraints.is_empty() {
        let next = index.min(stack.constraints.len() - 1);
        stack.constraint_active_set(next);
    }
    Some(removed)
}
pub fn constraint_delete_exec(stack: &mut ConstraintStack) -> bool {
    stack.active_index().is_some_and(|i| constraint_remove(stack, i).is_some())
}
pub fn constraint_apply_exec(stack: &mut ConstraintStack) -> Option<Constraint> {
    stack.active_index().and_then(|i| constraint_remove(stack, i))
}
pub fn constraint_copy_exec(stack: &mut ConstraintStack) -> bool {
    let Some(idx) = stack.active_index() else { return false };
    let mut copy = stack.constraints[idx].clone();
    copy.name = stack.unique_name(&copy.name);
    copy.is_active = false;
    stack.constraints.insert(idx + 1, copy);
    stack.constraint_active_set(idx + 1);
    true
}
pub fn constraint_move_to_index(stack: &mut ConstraintStack, from: usize, to: usize) -> bool {
    if from >= stack.constraints.len() || to >= stack.constraints.len() { return false; }
    let c = stack.constraints.remove(from);
    stack.constraints.insert(to, c);
    true
}
pub fn constraint_move_up_exec(stack: &mut ConstraintStack) -> bool {
    match stack.active_index() { Some(i) if i > 0 => constraint_move_to_index(stack, i, i - 1), _ => false }
}
pub fn constraint_move_down_exec(stack: &mut ConstraintStack) -> bool {
    match stack.active_index() {
        Some(i) if i + 1 < stack.constraints.len() => constraint_move_to_index(stack, i, i + 1),
        _ => false,
    }
}
pub fn constraint_remove_all(stack: &mut ConstraintStack) -> usize {
    let n = stack.constraints.len();
    stack.constraints.clear();
    n
}
pub fn constraint_copy_to_selected(source: &ConstraintStack, targets: &mut [ConstraintStack]) -> usize {
    let Some(active) = source.active().cloned() else { return 0 };
    let mut count = 0;
    for t in targets.iter_mut() {
        if t.owner_name == source.owner_name && t.owner == source.owner { continue; }
        let mut copy = active.clone();
        copy.is_active = false;
        t.add(copy);
        count += 1;
    }
    count
}
pub fn constraints_copy(source: &ConstraintStack, targets: &mut [ConstraintStack]) -> usize {
    let mut count = 0;
    for t in targets.iter_mut() {
        if t.owner_name == source.owner_name && t.owner == source.owner { continue; }
        for c in &source.constraints {
            let mut copy = c.clone();
            copy.is_active = false;
            t.add(copy);
        }
        count += 1;
    }
    count
}
pub fn get_new_constraint_target(owner: &str, selected: &[String]) -> Option<String> {
    selected.iter().find(|s| s.as_str() != owner).cloned()
}
pub fn constraint_add_exec(stack: &mut ConstraintStack, kind: ConstraintType, with_targets: bool, selected: &[String]) -> usize {
    let mut c = Constraint::new(kind);
    if with_targets && kind.needs_target() {
        c.target = get_new_constraint_target(&stack.owner_name, selected);
    }
    stack.add(c)
}
pub fn pose_ik_add_exec(stack: &mut ConstraintStack, selected: &[String]) -> usize {
    constraint_add_exec(stack, ConstraintType::Ik, true, selected)
}
pub fn pose_ik_clear_exec(stacks: &mut [ConstraintStack]) -> usize {
    let mut removed = 0;
    for s in stacks.iter_mut() {
        let before = s.constraints.len();
        s.constraints.retain(|c| c.kind != ConstraintType::Ik);
        removed += before - s.constraints.len();
        if s.active_index().is_none() && !s.constraints.is_empty() { s.constraint_active_set(0); }
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stack() -> ConstraintStack {
        let mut s = ConstraintStack::new("Cube", ConstraintOwner::Object);
        s.add(Constraint::new(ConstraintType::CopyLocation));
        s.add(Constraint::new(ConstraintType::ChildOf));
        s
    }
    #[test]
    fn move_copy_delete() {
        let mut s = stack();
        assert!(constraint_move_up_exec(&mut s));
        assert_eq!(s.constraints[0].kind, ConstraintType::ChildOf);
        assert!(constraint_copy_exec(&mut s));
        assert_eq!(s.constraints.len(), 3);
        assert!(constraint_delete_exec(&mut s));
        assert_eq!(s.constraints.len(), 2);
    }
    #[test]
    fn inverse_and_target() {
        let mut s = stack();
        assert!(childof_clear_inverse(&mut s));
        assert_eq!(s.active().unwrap().inverse, identity4());
        assert_eq!(get_new_constraint_target("Cube", &["Cube".into(), "Empty".into()]).as_deref(), Some("Empty"));
    }
    #[test]
    fn ik_clear() {
        let mut s = ConstraintStack::new("Bone", ConstraintOwner::Bone);
        pose_ik_add_exec(&mut s, &[]);
        assert_eq!(pose_ik_clear_exec(&mut [s]), 1);
    }
}
