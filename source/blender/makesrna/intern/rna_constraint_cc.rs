//! RNA constraints: the `Constraint` base struct, every concrete
//! constraint type, and multi-target (`ArmatureConstraint`) targets.
//!
//! Type refinement, name uniquification, RNA paths, space item
//! selection, and the special setters (IK type, deprecated use-offset,
//! action mix mode, shrinkwrap face culling, camera/depth polls) are
//! implemented over local models. Per-type property definitions for
//! all 29 constraint structs are in the tables below.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_constraint.cc";
pub const ORIGINAL_LINES: usize = 4044;
pub const STATUS: &str = "written-partial: action/slot assignment via animrig generic helpers modelled as stored names/handles; animation-path and dynamic-override rename fixups returned as rename records; depsgraph tagging returned as effect flags; constraint evaluation is not part of this file";

// Shared local stand-ins for the RNA builder surface. Each converted file
// carries its own copy; module wiring and deduplication are a later phase.

/// One entry of an RNA enum property item table. Headings and separators
/// keep `kind` set accordingly and carry no identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    /// Icon constant name as written upstream (`"0"` when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// `"item"`, `"heading"` or `"separator"`.
    pub kind: &'static str,
}

/// An RNA struct definition (`add_struct` plus its chained calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub path_func: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
}

/// An RNA property definition, or a function parameter when nested in a
/// [`FunctionDef`]. Empty strings mean the builder call was not made;
/// ranges/defaults keep the exact upstream expression text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Builder kind: bool/int/float/enum/string/pointer/collection/array.
    pub kind: &'static str,
    /// `PROP_*` subtype, empty when none was given.
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA binding, e.g. `sdna:flag,PROF_USE_CLIP` or `sdna_negative:...`.
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Name of the enum item table in [`ENUM_TABLES`], when static.
    pub enum_items: &'static str,
    /// Getter/setter/item-function callback names, verbatim.
    pub funcs: &'static str,
    /// Update callback / notifier expression, verbatim.
    pub update: &'static str,
    pub editable: &'static str,
    pub struct_type: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
    /// Extra positional builder arguments (array size, subtype, ...).
    pub args: &'static str,
}

/// An RNA function definition (`add_function`) with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub flags: &'static str,
    pub params: &'static [PropDef],
}

/// Look up a property definition by owning struct and identifier.
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

/// Look up a struct definition by name.
pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look up a static enum item table by its upstream variable name.
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, items)| *items)
}

/// Identifier for an enum value, skipping headings/separators.
pub fn enum_identifier(table: &str, value: i32) -> Option<&'static str> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.value == value)
        .map(|i| i.identifier)
}

/// Value for an enum identifier, skipping headings/separators.
pub fn enum_value(table: &str, identifier: &str) -> Option<i32> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.identifier == identifier)
        .map(|i| i.value)
}


/// Constraint types (`eBConstraint_Types`; order is file-format stable).
pub const CONSTRAINT_TYPE_NULL: i32 = 0;
pub const CONSTRAINT_TYPE_CHILDOF: i32 = 1;
pub const CONSTRAINT_TYPE_TRACKTO: i32 = 2;
pub const CONSTRAINT_TYPE_KINEMATIC: i32 = 3;
pub const CONSTRAINT_TYPE_FOLLOWPATH: i32 = 4;
pub const CONSTRAINT_TYPE_ROTLIMIT: i32 = 5;
pub const CONSTRAINT_TYPE_LOCLIMIT: i32 = 6;
pub const CONSTRAINT_TYPE_SIZELIMIT: i32 = 7;
pub const CONSTRAINT_TYPE_ROTLIKE: i32 = 8;
pub const CONSTRAINT_TYPE_LOCLIKE: i32 = 9;
pub const CONSTRAINT_TYPE_SIZELIKE: i32 = 10;
pub const CONSTRAINT_TYPE_ACTION: i32 = 12;
pub const CONSTRAINT_TYPE_LOCKTRACK: i32 = 13;
pub const CONSTRAINT_TYPE_DISTLIMIT: i32 = 14;
pub const CONSTRAINT_TYPE_STRETCHTO: i32 = 15;
pub const CONSTRAINT_TYPE_MINMAX: i32 = 16;
pub const CONSTRAINT_TYPE_CLAMPTO: i32 = 18;
pub const CONSTRAINT_TYPE_TRANSFORM: i32 = 19;
pub const CONSTRAINT_TYPE_SHRINKWRAP: i32 = 20;
pub const CONSTRAINT_TYPE_DAMPTRACK: i32 = 21;
pub const CONSTRAINT_TYPE_SPLINEIK: i32 = 22;
pub const CONSTRAINT_TYPE_TRANSLIKE: i32 = 23;
pub const CONSTRAINT_TYPE_SAMEVOL: i32 = 24;
pub const CONSTRAINT_TYPE_PIVOT: i32 = 25;
pub const CONSTRAINT_TYPE_FOLLOWTRACK: i32 = 26;
pub const CONSTRAINT_TYPE_CAMERASOLVER: i32 = 27;
pub const CONSTRAINT_TYPE_OBJECTSOLVER: i32 = 28;
pub const CONSTRAINT_TYPE_TRANSFORM_CACHE: i32 = 29;
pub const CONSTRAINT_TYPE_ARMATURE: i32 = 30;
pub const CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE: i32 = 31;
/// Spaces (`eBConstraint_SpaceTypes`).
pub const CONSTRAINT_SPACE_WORLD: i32 = 0;
pub const CONSTRAINT_SPACE_LOCAL: i32 = 1;
pub const CONSTRAINT_SPACE_POSE: i32 = 2;
pub const CONSTRAINT_SPACE_PARLOCAL: i32 = 3;
pub const CONSTRAINT_SPACE_CUSTOM: i32 = 5;
pub const CONSTRAINT_SPACE_OWNLOCAL: i32 = 6;
/// Flags and misc constants.
pub const CONSTRAINT_TAR_CUSTOM_SPACE: i32 = 1 << 1;
pub const CHILDOF_SET_INVERSE: i32 = 1 << 9;
pub const CONSTRAINT_IK_COPYPOSE: i32 = 0;
pub const CONSTRAINT_IK_DISTANCE: i32 = 1;
pub const ROTLIKE_MIX_REPLACE: i32 = 0;
pub const ROTLIKE_MIX_OFFSET: i32 = 1;
pub const ACTCON_MIX_AFTER_FULL: i32 = 0;
pub const ACTCON_MIX_AFTER: i32 = 1;
pub const ACTCON_MIX_BEFORE: i32 = 2;
pub const ACTCON_MIX_BEFORE_FULL: i32 = 3;
pub const ACTCON_MIX_AFTER_SPLIT: i32 = 4;
pub const ACTCON_MIX_BEFORE_SPLIT: i32 = 5;
pub const ACTCON_MIX_REPLACE: i32 = 6;
pub const CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE: i32 = 1 << 3;
pub const CON_SHRINKWRAP_PROJECT_CULL_BACKFACE: i32 = 1 << 4;
pub const CON_SHRINKWRAP_PROJECT_CULL_MASK: i32 =
    CON_SHRINKWRAP_PROJECT_CULL_FRONTFACE | CON_SHRINKWRAP_PROJECT_CULL_BACKFACE;
/// Object types used by polls/setters.
pub const OB_MESH: i32 = 1;
pub const OB_CAMERA: i32 = 11;
pub const OB_ARMATURE: i32 = 25;

/// Refined RNA struct name for a constraint type.
pub fn constraint_type_refine(constraint_type: i32) -> &'static str {
    match constraint_type {
        CONSTRAINT_TYPE_CHILDOF => "ChildOfConstraint",
        CONSTRAINT_TYPE_TRACKTO => "TrackToConstraint",
        CONSTRAINT_TYPE_KINEMATIC => "KinematicConstraint",
        CONSTRAINT_TYPE_FOLLOWPATH => "FollowPathConstraint",
        CONSTRAINT_TYPE_ROTLIKE => "CopyRotationConstraint",
        CONSTRAINT_TYPE_LOCLIKE => "CopyLocationConstraint",
        CONSTRAINT_TYPE_SIZELIKE => "CopyScaleConstraint",
        CONSTRAINT_TYPE_SAMEVOL => "MaintainVolumeConstraint",
        CONSTRAINT_TYPE_ARMATURE => "ArmatureConstraint",
        CONSTRAINT_TYPE_ACTION => "ActionConstraint",
        CONSTRAINT_TYPE_LOCKTRACK => "LockedTrackConstraint",
        CONSTRAINT_TYPE_STRETCHTO => "StretchToConstraint",
        CONSTRAINT_TYPE_MINMAX => "FloorConstraint",
        CONSTRAINT_TYPE_CLAMPTO => "ClampToConstraint",
        CONSTRAINT_TYPE_TRANSFORM => "TransformConstraint",
        CONSTRAINT_TYPE_ROTLIMIT => "LimitRotationConstraint",
        CONSTRAINT_TYPE_LOCLIMIT => "LimitLocationConstraint",
        CONSTRAINT_TYPE_SIZELIMIT => "LimitScaleConstraint",
        CONSTRAINT_TYPE_DISTLIMIT => "LimitDistanceConstraint",
        CONSTRAINT_TYPE_SHRINKWRAP => "ShrinkwrapConstraint",
        CONSTRAINT_TYPE_DAMPTRACK => "DampedTrackConstraint",
        CONSTRAINT_TYPE_SPLINEIK => "SplineIKConstraint",
        CONSTRAINT_TYPE_TRANSLIKE => "CopyTransformsConstraint",
        CONSTRAINT_TYPE_PIVOT => "PivotConstraint",
        CONSTRAINT_TYPE_FOLLOWTRACK => "FollowTrackConstraint",
        CONSTRAINT_TYPE_CAMERASOLVER => "CameraSolverConstraint",
        CONSTRAINT_TYPE_OBJECTSOLVER => "ObjectSolverConstraint",
        CONSTRAINT_TYPE_TRANSFORM_CACHE => "TransformCacheConstraint",
        CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE => "GeometryAttributeConstraint",
        _ => "UnknownType",
    }
}

/// Escape a name for embedding in an RNA path string literal.
pub fn escape_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// RNA path of a constraint on an object, or on a pose bone.
pub fn constraint_path(bone_name: Option<&str>, constraint_name: &str) -> String {
    match bone_name {
        Some(bone) => format!(
            "pose.bones[\"{}\"].constraints[\"{}\"]",
            escape_path_name(bone),
            escape_path_name(constraint_name)
        ),
        None => format!("constraints[\"{}\"]", escape_path_name(constraint_name)),
    }
}

/// Make `name` unique within `siblings` by appending `.001`, `.002`, ...
/// (the constraint being renamed is excluded by index).
pub fn unique_constraint_name(name: &str, siblings: &[String], self_index: usize) -> String {
    let taken = |candidate: &str| {
        siblings.iter().enumerate().any(|(i, s)| i != self_index && s == candidate)
    };
    if !taken(name) {
        return name.to_owned();
    }
    for suffix in 1..1000 {
        let candidate = format!("{name}.{suffix:03}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    name.to_owned()
}

/// Record of a rename, for animation-path fixups upstream performs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameRecord {
    pub old_name: String,
    pub new_name: String,
}

/// One constraint target (also the bone-target variant).
#[derive(Debug, Clone, PartialEq)]
pub struct ConstraintTarget {
    pub target_object: Option<String>,
    pub target_object_type: i32,
    pub subtarget: String,
    pub weight: f32,
    pub flag: i32,
}

impl Default for ConstraintTarget {
    fn default() -> Self {
        Self { target_object: None, target_object_type: 0, subtarget: String::new(), weight: 1.0, flag: 0 }
    }
}

impl ConstraintTarget {
    /// Bone targets only accept armature objects (or clearing).
    pub fn set_bone_target(&mut self, object: Option<(String, i32)>) {
        match object {
            None => self.target_object = None,
            Some((name, object_type)) => {
                if object_type == OB_ARMATURE {
                    self.target_object = Some(name);
                    self.target_object_type = object_type;
                }
            }
        }
    }
}

/// Local stand-in for `bConstraint` plus the per-type data the special
/// setters in this file touch.
#[derive(Debug, Clone, PartialEq)]
pub struct Constraint {
    pub name: String,
    pub constraint_type: i32,
    pub owner_space: i32,
    pub target_space: i32,
    pub influence: f32,
    pub flag: i32,
    pub targets: Vec<ConstraintTarget>,
    // ChildOf.
    pub childof_flag: i32,
    pub inverse_matrix: [f32; 16],
    // Kinematic.
    pub ik_type: i32,
    // CopyRotation (deprecated use_offset view over mix_mode).
    pub rotlike_mix_mode: i32,
    // Action.
    pub action_mix_mode: i32,
    pub action: Option<String>,
    pub action_slot_handle: i32,
    pub action_slot_name: Option<String>,
    pub action_transform_channel: i32,
    // SplineIK joint bindings.
    pub spline_ik_points: Vec<f32>,
    // Shrinkwrap.
    pub shrinkwrap_flag: i32,
    // FollowTrack / ObjectSolver.
    pub camera_object: Option<String>,
    pub depth_object: Option<String>,
    pub owner_object_name: String,
    // Effect flags.
    pub update_tagged: bool,
    pub dependency_tagged: bool,
}

impl Default for Constraint {
    fn default() -> Self {
        Self {
            name: String::new(),
            constraint_type: CONSTRAINT_TYPE_NULL,
            owner_space: CONSTRAINT_SPACE_WORLD,
            target_space: CONSTRAINT_SPACE_WORLD,
            influence: 1.0,
            flag: 0,
            targets: Vec::new(),
            childof_flag: 0,
            inverse_matrix: [0.0; 16],
            ik_type: CONSTRAINT_IK_COPYPOSE,
            rotlike_mix_mode: ROTLIKE_MIX_REPLACE,
            action_mix_mode: ACTCON_MIX_REPLACE,
            action: None,
            action_slot_handle: 0,
            action_slot_name: None,
            action_transform_channel: 0,
            spline_ik_points: Vec::new(),
            shrinkwrap_flag: 0,
            camera_object: None,
            depth_object: None,
            owner_object_name: String::new(),
            update_tagged: false,
            dependency_tagged: false,
        }
    }
}

impl Constraint {
    pub fn refined_struct(&self) -> &'static str {
        constraint_type_refine(self.constraint_type)
    }

    pub fn update(&mut self) {
        self.update_tagged = true;
    }
    pub fn dependency_update(&mut self) {
        self.dependency_tagged = true;
    }

    /// Rename with uniquification against the sibling list; returns the
    /// record animation fixups need.
    pub fn set_name(&mut self, value: &str, siblings: &[String], self_index: usize) -> RenameRecord {
        let old_name = self.name.clone();
        self.name = unique_constraint_name(value, siblings, self_index);
        RenameRecord { old_name, new_name: self.name.clone() }
    }

    /// Writing the inverse matrix clears the set-inverse request flag.
    pub fn inverse_matrix_update(&mut self) {
        self.childof_flag &= !CHILDOF_SET_INVERSE;
        self.update();
    }

    pub fn set_ik_type(&mut self, value: i32) {
        if self.ik_type != value {
            self.ik_type = value;
        }
    }

    /// Deprecated `use_offset`: any non-replace mix mode reads as true;
    /// writing only flips between replace and offset when it changes.
    pub fn rotlike_use_offset(&self) -> bool {
        self.rotlike_mix_mode != ROTLIKE_MIX_REPLACE
    }
    pub fn set_rotlike_use_offset(&mut self, value: bool) {
        if self.rotlike_use_offset() != value {
            self.rotlike_mix_mode = if value { ROTLIKE_MIX_OFFSET } else { ROTLIKE_MIX_REPLACE };
        }
    }

    /// Owner-space items: pose-bone constraints get the full list,
    /// object constraints the reduced one.
    pub fn owner_space_table(on_pose_bone: bool) -> &'static str {
        if on_pose_bone {
            "owner_space_pchan_items"
        } else {
            "owner_space_object_items"
        }
    }

    /// Target-space items: full list when any target is an armature
    /// without custom-space flag, reduced list otherwise.
    pub fn target_space_table(&self) -> &'static str {
        let has_armature_target = self.targets.iter().any(|t| {
            t.target_object.is_some()
                && t.target_object_type == OB_ARMATURE
                && t.flag & CONSTRAINT_TAR_CUSTOM_SPACE == 0
        });
        if has_armature_target {
            "target_space_pchan_items"
        } else {
            "target_space_object_items"
        }
    }

    // ArmatureConstraint target collection.
    pub fn target_new(&mut self) -> usize {
        self.targets.push(ConstraintTarget { weight: 1.0, ..Default::default() });
        self.dependency_update();
        self.targets.len() - 1
    }

    pub fn target_remove(&mut self, index: usize) -> Result<(), &'static str> {
        if index >= self.targets.len() {
            return Err("Target is not in the constraint target list");
        }
        self.targets.remove(index);
        self.dependency_update();
        Ok(())
    }

    pub fn target_clear(&mut self) {
        self.targets.clear();
        self.dependency_update();
    }

    pub fn target_path(&self, bone_name: Option<&str>, index: usize) -> Option<String> {
        if self.constraint_type != CONSTRAINT_TYPE_ARMATURE || index >= self.targets.len() {
            return None;
        }
        Some(format!("{}.targets[{index}]", constraint_path(bone_name, &self.name)))
    }

    /// Action mix mode also forces the owner space: after modes run in
    /// world space, before/split modes need local space.
    pub fn set_action_mix_mode(&mut self, value: i32) {
        self.action_mix_mode = value;
        self.owner_space = if matches!(value, ACTCON_MIX_AFTER | ACTCON_MIX_AFTER_FULL) {
            CONSTRAINT_SPACE_WORLD
        } else {
            CONSTRAINT_SPACE_LOCAL
        };
    }

    /// Min/max range for the action transform channel: rotation
    /// channels (0, 1, 2) are degrees, everything else is wide.
    pub fn action_minmax_range(&self) -> (f32, f32) {
        if matches!(self.action_transform_channel, 0 | 1 | 2) {
            (-180.0, 180.0)
        } else {
            (-1000.0, 1000.0)
        }
    }

    /// Assign an action; a lone suitable slot is auto-selected (the
    /// extra fallback the constraint gets over the generic code).
    pub fn set_action(&mut self, action: Option<String>, suitable_slots: &[String]) {
        match action {
            None => {
                self.action = None;
                self.action_slot_handle = 0;
                self.action_slot_name = None;
            }
            Some(name) => {
                self.action = Some(name);
                if self.action_slot_handle == 0 && suitable_slots.len() == 1 {
                    self.action_slot_name = Some(suitable_slots[0].clone());
                    self.action_slot_handle = 1;
                }
            }
        }
    }

    pub fn set_action_slot(&mut self, slot: Option<String>) {
        self.action_slot_name = slot;
        self.action_slot_handle = if self.action_slot_name.is_some() { 1 } else { 0 };
    }

    // SplineIK joint bindings: fixed-length float array.
    pub fn joint_bindings_length(&self) -> usize {
        self.spline_ik_points.len()
    }
    pub fn joint_bindings(&self) -> &[f32] {
        &self.spline_ik_points
    }
    pub fn set_joint_bindings(&mut self, values: &[f32]) {
        let count = self.spline_ik_points.len().min(values.len());
        self.spline_ik_points[..count].copy_from_slice(&values[..count]);
    }

    // Shrinkwrap face culling is a masked view over the flag word.
    pub fn shrinkwrap_face_cull(&self) -> i32 {
        self.shrinkwrap_flag & CON_SHRINKWRAP_PROJECT_CULL_MASK
    }
    pub fn set_shrinkwrap_face_cull(&mut self, value: i32) {
        self.shrinkwrap_flag =
            (self.shrinkwrap_flag & !CON_SHRINKWRAP_PROJECT_CULL_MASK) | value;
    }

    /// Camera poll: a camera object other than the owner.
    pub fn camera_poll(&self, object: Option<(&str, i32)>) -> bool {
        matches!(object, Some((name, OB_CAMERA)) if name != self.owner_object_name)
    }

    pub fn set_follow_track_camera(&mut self, object: Option<(String, i32)>) {
        match object {
            None => self.camera_object = None,
            Some((name, object_type)) => {
                if self.camera_poll(Some((&name, object_type))) {
                    self.camera_object = Some(name);
                }
            }
        }
    }

    pub fn depth_object_poll(&self, object: Option<(&str, i32)>) -> bool {
        matches!(object, Some((name, OB_MESH)) if name != self.owner_object_name)
    }

    pub fn set_follow_track_depth_object(&mut self, object: Option<(String, i32)>) {
        match object {
            None => self.depth_object = None,
            Some((name, object_type)) => {
                if self.depth_object_poll(Some((&name, object_type))) {
                    self.depth_object = Some(name);
                }
            }
        }
    }

    pub fn set_object_solver_camera(&mut self, object: Option<(String, i32)>) {
        self.set_follow_track_camera(object);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_all_types() {
        assert_eq!(constraint_type_refine(CONSTRAINT_TYPE_CHILDOF), "ChildOfConstraint");
        assert_eq!(constraint_type_refine(CONSTRAINT_TYPE_ARMATURE), "ArmatureConstraint");
        assert_eq!(constraint_type_refine(CONSTRAINT_TYPE_GEOMETRY_ATTRIBUTE), "GeometryAttributeConstraint");
        assert_eq!(constraint_type_refine(0), "UnknownType");
        assert_eq!(constraint_type_refine(11), "UnknownType"); // deprecated slot
        // Every refined name exists as a defined struct.
        for value in 1..=31 {
            let name = constraint_type_refine(value);
            if name != "UnknownType" {
                assert!(find_struct(name).is_some(), "missing struct {name}");
            }
        }
    }

    #[test]
    fn paths_and_unique_names() {
        assert_eq!(constraint_path(None, "Copy \"Loc\""), "constraints[\"Copy \\\"Loc\\\"\"]");
        assert_eq!(
            constraint_path(Some("Bone"), "IK"),
            "pose.bones[\"Bone\"].constraints[\"IK\"]"
        );
        let siblings = vec!["IK".to_owned(), "IK.001".to_owned(), "Other".to_owned()];
        assert_eq!(unique_constraint_name("IK", &siblings, 2), "IK.002");
        assert_eq!(unique_constraint_name("IK", &siblings, 0), "IK");
        let mut con = Constraint { name: "Old".into(), ..Default::default() };
        let record = con.set_name("IK", &siblings, 2);
        assert_eq!(record.old_name, "Old");
        assert_eq!(con.name, "IK.002");
    }

    #[test]
    fn special_setters() {
        let mut con = Constraint::default();
        con.childof_flag = CHILDOF_SET_INVERSE;
        con.inverse_matrix_update();
        assert_eq!(con.childof_flag & CHILDOF_SET_INVERSE, 0);
        assert!(con.update_tagged);

        assert!(!con.rotlike_use_offset());
        con.set_rotlike_use_offset(true);
        assert_eq!(con.rotlike_mix_mode, ROTLIKE_MIX_OFFSET);
        con.rotlike_mix_mode = 4; // some other mix mode reads as offset
        con.set_rotlike_use_offset(true);
        assert_eq!(con.rotlike_mix_mode, 4); // unchanged
        con.set_rotlike_use_offset(false);
        assert_eq!(con.rotlike_mix_mode, ROTLIKE_MIX_REPLACE);

        con.set_action_mix_mode(ACTCON_MIX_AFTER);
        assert_eq!(con.owner_space, CONSTRAINT_SPACE_WORLD);
        con.set_action_mix_mode(ACTCON_MIX_BEFORE_SPLIT);
        assert_eq!(con.owner_space, CONSTRAINT_SPACE_LOCAL);
        con.action_transform_channel = 1;
        assert_eq!(con.action_minmax_range(), (-180.0, 180.0));
        con.action_transform_channel = 3;
        assert_eq!(con.action_minmax_range(), (-1000.0, 1000.0));

        con.shrinkwrap_flag = 1;
        con.set_shrinkwrap_face_cull(CON_SHRINKWRAP_PROJECT_CULL_BACKFACE);
        assert_eq!(con.shrinkwrap_face_cull(), CON_SHRINKWRAP_PROJECT_CULL_BACKFACE);
        assert_eq!(con.shrinkwrap_flag & 1, 1); // other bits preserved
    }

    #[test]
    fn targets_and_spaces() {
        let mut con = Constraint {
            name: "Armature".into(),
            constraint_type: CONSTRAINT_TYPE_ARMATURE,
            ..Default::default()
        };
        assert_eq!(con.target_space_table(), "target_space_object_items");
        let idx = con.target_new();
        assert_eq!(con.targets[idx].weight, 1.0);
        con.targets[idx].set_bone_target(Some(("Cube".into(), OB_MESH)));
        assert!(con.targets[idx].target_object.is_none()); // not an armature
        con.targets[idx].set_bone_target(Some(("Rig".into(), OB_ARMATURE)));
        assert_eq!(con.target_space_table(), "target_space_pchan_items");
        con.targets[idx].flag |= CONSTRAINT_TAR_CUSTOM_SPACE;
        assert_eq!(con.target_space_table(), "target_space_object_items");
        assert_eq!(con.target_path(None, idx).unwrap(), "constraints[\"Armature\"].targets[0]");
        assert!(con.target_remove(9).is_err());
        assert!(con.target_remove(idx).is_ok());
        con.target_new();
        con.target_clear();
        assert!(con.targets.is_empty());
        assert_eq!(Constraint::owner_space_table(true), "owner_space_pchan_items");
        assert_eq!(Constraint::owner_space_table(false), "owner_space_object_items");
    }

    #[test]
    fn camera_and_depth_polls() {
        let mut con = Constraint { owner_object_name: "Owner".into(), ..Default::default() };
        assert!(con.camera_poll(Some(("Cam", OB_CAMERA))));
        assert!(!con.camera_poll(Some(("Owner", OB_CAMERA))));
        assert!(!con.camera_poll(Some(("Cube", OB_MESH))));
        assert!(!con.camera_poll(None));
        con.set_follow_track_camera(Some(("Cube".into(), OB_MESH)));
        assert!(con.camera_object.is_none());
        con.set_follow_track_camera(Some(("Cam".into(), OB_CAMERA)));
        assert_eq!(con.camera_object.as_deref(), Some("Cam"));
        con.set_follow_track_camera(None);
        assert!(con.camera_object.is_none());
        assert!(con.depth_object_poll(Some(("Mesh", OB_MESH))));
        con.set_follow_track_depth_object(Some(("Mesh".into(), OB_MESH)));
        assert_eq!(con.depth_object.as_deref(), Some("Mesh"));
    }

    #[test]
    fn action_slot_fallback_and_joint_bindings() {
        let mut con = Constraint::default();
        con.set_action(Some("Walk".into()), &["OBSlot".to_owned()]);
        assert_eq!(con.action_slot_name.as_deref(), Some("OBSlot"));
        con.set_action(None, &[]);
        assert!(con.action.is_none() && con.action_slot_name.is_none());
        con.spline_ik_points = vec![0.0; 3];
        con.set_joint_bindings(&[0.25, 0.5, 0.75, 1.0]);
        assert_eq!(con.joint_bindings(), &[0.25, 0.5, 0.75]);
        assert_eq!(con.joint_bindings_length(), 3);
    }

    #[test]
    fn definition_tables() {
        assert_eq!(STRUCTS.len(), 33);
        assert!(PROPERTIES.len() > 300);
        let influence = find_property("Constraint", "influence").unwrap();
        assert_eq!(influence.sdna, "sdna:enforce");
        assert_eq!(enum_value("rna_enum_constraint_type_items", "IK"), Some(CONSTRAINT_TYPE_KINEMATIC));
        assert_eq!(enum_value("owner_space_pchan_items", "LOCAL_OWNER_ORIENT"), None);
        assert_eq!(enum_value("target_space_pchan_items", "LOCAL_OWNER_ORIENT"), Some(CONSTRAINT_SPACE_OWNLOCAL));
        // Head/tail and target common props expanded into users.
        assert!(find_property("TrackToConstraint", "head_tail").is_some());
        assert!(find_property("CopyLocationConstraint", "target").is_some());
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "ConstraintTarget", base: "", label: "Constraint Target", description: "Target object for multi-target constraints", sdna: "sdna:bConstraintTarget", icon: "", path_func: "rna_ConstraintTarget_path", flags: "" },
    StructDef { name: "ConstraintTargetBone", base: "", label: "Constraint Target Bone", description: "Target bone for multi-target constraints", sdna: "sdna:bConstraintTarget", icon: "", path_func: "rna_ConstraintTarget_path", flags: "" },
    StructDef { name: "ChildOfConstraint", base: "Constraint", label: "Child Of Constraint", description: "Create constraint-based parent-child relationship", sdna: "sdna_from:bChildOfConstraint,data", icon: "ICON_CON_CHILDOF", path_func: "", flags: "" },
    StructDef { name: "ArmatureConstraintTargets", base: "", label: "Armature Deform Constraint Targets", description: "Collection of target bones and weights", sdna: "sdna:bConstraint", icon: "ICON_CON_ARMATURE", path_func: "", flags: "" },
    StructDef { name: "ArmatureConstraint", base: "Constraint", label: "Armature Constraint", description: "Applies transformations done by the Armature modifier", sdna: "sdna_from:bArmatureConstraint,data", icon: "ICON_CON_ARMATURE", path_func: "", flags: "" },
    StructDef { name: "KinematicConstraint", base: "Constraint", label: "Kinematic Constraint", description: "Inverse Kinematics", sdna: "sdna_from:bKinematicConstraint,data", icon: "ICON_CON_KINEMATIC", path_func: "", flags: "" },
    StructDef { name: "TrackToConstraint", base: "Constraint", label: "Track To Constraint", description: "Aim the constrained object toward the target", sdna: "sdna_from:bTrackToConstraint,data", icon: "ICON_CON_TRACKTO", path_func: "", flags: "" },
    StructDef { name: "CopyLocationConstraint", base: "Constraint", label: "Copy Location Constraint", description: "Copy the location of the target", sdna: "sdna_from:bLocateLikeConstraint,data", icon: "ICON_CON_LOCLIKE", path_func: "", flags: "" },
    StructDef { name: "CopyRotationConstraint", base: "Constraint", label: "Copy Rotation Constraint", description: "Copy the rotation of the target", sdna: "sdna_from:bRotateLikeConstraint,data", icon: "ICON_CON_ROTLIKE", path_func: "", flags: "" },
    StructDef { name: "CopyScaleConstraint", base: "Constraint", label: "Copy Scale Constraint", description: "Copy the scale of the target", sdna: "sdna_from:bSizeLikeConstraint,data", icon: "ICON_CON_SIZELIKE", path_func: "", flags: "" },
    StructDef { name: "MaintainVolumeConstraint", base: "Constraint", label: "Maintain Volume Constraint", description: "Maintain a constant volume along a single scaling axis", sdna: "sdna_from:bSameVolumeConstraint,data", icon: "ICON_CON_SAMEVOL", path_func: "", flags: "" },
    StructDef { name: "CopyTransformsConstraint", base: "Constraint", label: "Copy Transforms Constraint", description: "Copy all the transforms of the target", sdna: "sdna_from:bTransLikeConstraint,data", icon: "ICON_CON_TRANSLIKE", path_func: "", flags: "" },
    StructDef { name: "FloorConstraint", base: "Constraint", label: "Floor Constraint", description: "Use the target object for location limitation", sdna: "sdna_from:bMinMaxConstraint,data", icon: "ICON_CON_FLOOR", path_func: "", flags: "" },
    StructDef { name: "ActionConstraint", base: "Constraint", label: "Action Constraint", description: "Map an action to the transform axes of a bone", sdna: "sdna_from:bActionConstraint,data", icon: "ICON_CON_ACTION", path_func: "", flags: "" },
    StructDef { name: "LockedTrackConstraint", base: "Constraint", label: "Locked Track Constraint", description: "Point toward the target along the track axis, while locking the other axis", sdna: "sdna_from:bLockTrackConstraint,data", icon: "ICON_CON_LOCKTRACK", path_func: "", flags: "" },
    StructDef { name: "FollowPathConstraint", base: "Constraint", label: "Follow Path Constraint", description: "Lock motion to the target path", sdna: "sdna_from:bFollowPathConstraint,data", icon: "ICON_CON_FOLLOWPATH", path_func: "", flags: "" },
    StructDef { name: "StretchToConstraint", base: "Constraint", label: "Stretch To Constraint", description: "Stretch to meet the target object", sdna: "sdna_from:bStretchToConstraint,data", icon: "ICON_CON_STRETCHTO", path_func: "", flags: "" },
    StructDef { name: "ClampToConstraint", base: "Constraint", label: "Clamp To Constraint", description: "Constrain an object's location to the nearest point along the target path", sdna: "sdna_from:bClampToConstraint,data", icon: "ICON_CON_CLAMPTO", path_func: "", flags: "" },
    StructDef { name: "TransformConstraint", base: "Constraint", label: "Transformation Constraint", description: "Map transformations of the target to the object", sdna: "sdna_from:bTransformConstraint,data", icon: "ICON_CON_TRANSFORM", path_func: "", flags: "" },
    StructDef { name: "LimitLocationConstraint", base: "Constraint", label: "Limit Location Constraint", description: "Limit the location of the constrained object", sdna: "sdna_from:bLocLimitConstraint,data", icon: "ICON_CON_LOCLIMIT", path_func: "", flags: "" },
    StructDef { name: "LimitRotationConstraint", base: "Constraint", label: "Limit Rotation Constraint", description: "Limit the rotation of the constrained object", sdna: "sdna_from:bRotLimitConstraint,data", icon: "ICON_CON_ROTLIMIT", path_func: "", flags: "" },
    StructDef { name: "LimitScaleConstraint", base: "Constraint", label: "Limit Size Constraint", description: "Limit the scaling of the constrained object", sdna: "sdna_from:bSizeLimitConstraint,data", icon: "ICON_CON_SIZELIMIT", path_func: "", flags: "" },
    StructDef { name: "LimitDistanceConstraint", base: "Constraint", label: "Limit Distance Constraint", description: "Limit the distance from target object", sdna: "sdna_from:bDistLimitConstraint,data", icon: "ICON_CON_DISTLIMIT", path_func: "", flags: "" },
    StructDef { name: "ShrinkwrapConstraint", base: "Constraint", label: "Shrinkwrap Constraint", description: "Create constraint-based shrinkwrap relationship", sdna: "sdna_from:bShrinkwrapConstraint,data", icon: "ICON_CON_SHRINKWRAP", path_func: "", flags: "" },
    StructDef { name: "DampedTrackConstraint", base: "Constraint", label: "Damped Track Constraint", description: "Point toward target by taking the shortest rotation path", sdna: "sdna_from:bDampTrackConstraint,data", icon: "ICON_CON_TRACKTO", path_func: "", flags: "" },
    StructDef { name: "SplineIKConstraint", base: "Constraint", label: "Spline IK Constraint", description: "Align 'n' bones along a curve", sdna: "sdna_from:bSplineIKConstraint,data", icon: "ICON_CON_SPLINEIK", path_func: "", flags: "" },
    StructDef { name: "PivotConstraint", base: "Constraint", label: "Pivot Constraint", description: "Rotate around a different point", sdna: "sdna_from:bPivotConstraint,data", icon: "ICON_CON_PIVOT", path_func: "", flags: "" },
    StructDef { name: "FollowTrackConstraint", base: "Constraint", label: "Follow Track Constraint", description: "Lock motion to the target motion track", sdna: "sdna_from:bFollowTrackConstraint,data", icon: "ICON_CON_FOLLOWTRACK", path_func: "", flags: "" },
    StructDef { name: "CameraSolverConstraint", base: "Constraint", label: "Camera Solver Constraint", description: "Lock motion to the reconstructed camera movement", sdna: "sdna_from:bCameraSolverConstraint,data", icon: "ICON_CON_CAMERASOLVER", path_func: "", flags: "" },
    StructDef { name: "ObjectSolverConstraint", base: "Constraint", label: "Object Solver Constraint", description: "Lock motion to the reconstructed object movement", sdna: "sdna_from:bObjectSolverConstraint,data", icon: "ICON_CON_OBJECTSOLVER", path_func: "", flags: "" },
    StructDef { name: "TransformCacheConstraint", base: "Constraint", label: "Transform Cache Constraint", description: "Look up transformation from an external file", sdna: "sdna_from:bTransformCacheConstraint,data", icon: "ICON_CON_TRANSFORM_CACHE", path_func: "", flags: "" },
    StructDef { name: "GeometryAttributeConstraint", base: "Constraint", label: "Geometry Attribute Constraint", description: "Create a constraint-based relationship with an attribute from geometry", sdna: "sdna_from:bGeometryAttributeConstraint,data", icon: "ICON_CON_GEOMETRYATTRIBUTE", path_func: "", flags: "" },
    StructDef { name: "Constraint", base: "", label: "Constraint", description: "Constraint modifying the transformation of objects and bones", sdna: "sdna:bConstraint", icon: "ICON_CONSTRAINT", path_func: "rna_Constraint_path", flags: "refine_func(\"rna_ConstraintType_refine\")" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "ConstraintTarget", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_ConstraintTarget_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ConstraintTarget", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_ConstraintTarget_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ConstraintTargetBone", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target armature", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_ConstraintTargetBone_target_set\", nullptr, \"rna_Armature_object_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_ConstraintTarget_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ConstraintTargetBone", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Target armature bone", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_ConstraintTarget_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ConstraintTargetBone", identifier: "weight", kind: "float", subtype: "PROP_FACTOR", label: "Blend Weight", description: "Blending weight of this bone", sdna: "sdna:weight", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_ConstraintTarget_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_location_x", kind: "bool", subtype: "", label: "Location X", description: "Use X Location of Parent", sdna: "sdna:flag,CHILDOF_LOCX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_location_y", kind: "bool", subtype: "", label: "Location Y", description: "Use Y Location of Parent", sdna: "sdna:flag,CHILDOF_LOCY", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_location_z", kind: "bool", subtype: "", label: "Location Z", description: "Use Z Location of Parent", sdna: "sdna:flag,CHILDOF_LOCZ", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_rotation_x", kind: "bool", subtype: "", label: "Rotation X", description: "Use X Rotation of Parent", sdna: "sdna:flag,CHILDOF_ROTX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_rotation_y", kind: "bool", subtype: "", label: "Rotation Y", description: "Use Y Rotation of Parent", sdna: "sdna:flag,CHILDOF_ROTY", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_rotation_z", kind: "bool", subtype: "", label: "Rotation Z", description: "Use Z Rotation of Parent", sdna: "sdna:flag,CHILDOF_ROTZ", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_scale_x", kind: "bool", subtype: "", label: "Scale X", description: "Use X Scale of Parent", sdna: "sdna:flag,CHILDOF_SIZEX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_scale_y", kind: "bool", subtype: "", label: "Scale Y", description: "Use Y Scale of Parent", sdna: "sdna:flag,CHILDOF_SIZEY", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "use_scale_z", kind: "bool", subtype: "", label: "Scale Z", description: "Use Z Scale of Parent", sdna: "sdna:flag,CHILDOF_SIZEZ", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "set_inverse_pending", kind: "bool", subtype: "", label: "Set Inverse Pending", description: "Set to true to request recalculation of the inverse matrix", sdna: "sdna:flag,CHILDOF_SET_INVERSE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ChildOfConstraint", identifier: "inverse_matrix", kind: "float_array", subtype: "PROP_MATRIX", label: "Inverse Matrix", description: "Transformation matrix to apply before", sdna: "sdna:invmat", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_childof_inverse_matrix_update\"", editable: "", struct_type: "", flags: "animatable(false)", args: "{4, 4}, PROP_MATRIX" },
    PropDef { struct_name: "ArmatureConstraint", identifier: "targets", kind: "collection", subtype: "", label: "Targets", description: "Target Bones", sdna: "sdna:targets", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "ConstraintTargetBone", flags: "", args: "" },
    PropDef { struct_name: "ArmatureConstraint", identifier: "use_deform_preserve_volume", kind: "bool", subtype: "", label: "Preserve Volume", description: "Deform rotation interpolation with quaternions", sdna: "sdna:flag,CONSTRAINT_ARMATURE_QUATERNION", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ArmatureConstraint", identifier: "use_bone_envelopes", kind: "bool", subtype: "", label: "Use Envelopes", description: "Multiply weights by envelope for all bones, instead of acting like Vertex Group based blending. The specified weights are still used, and only the listed bones are considered.", sdna: "sdna:flag,CONSTRAINT_ARMATURE_ENVELOPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ArmatureConstraint", identifier: "use_current_location", kind: "bool", subtype: "", label: "Use Current Location", description: "Use the current bone location for envelopes and choosing B-Bone segments instead of rest position", sdna: "sdna:flag,CONSTRAINT_ARMATURE_CUR_LOCATION", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "iterations", kind: "int", subtype: "", label: "Iterations", description: "Maximum number of solving iterations", sdna: "", range: "0, 10000", soft_range: "", default_value: "500", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "pole_target", kind: "pointer", subtype: "", label: "Pole Target", description: "Object for pole rotation", sdna: "sdna:poletar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "pole_subtarget", kind: "string", subtype: "", label: "Pole Sub-Target", description: "", sdna: "sdna:polesubtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "pole_angle", kind: "float", subtype: "PROP_ANGLE", label: "Pole Angle", description: "Pole rotation offset", sdna: "sdna:poleangle", range: "-M_PI, M_PI", soft_range: "", default_value: "", step: "", precision: "4", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "KinematicConstraint", identifier: "weight", kind: "float", subtype: "", label: "Weight", description: "For Tree-IK: Weight of position control for this target", sdna: "", range: "0.01, 1.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "orient_weight", kind: "float", subtype: "", label: "Orientation Weight", description: "For Tree-IK: Weight of orientation control for this target", sdna: "sdna:orientweight", range: "0.01, 1.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "chain_count", kind: "int", subtype: "", label: "Chain Length", description: "How many bones are included in the IK effect - 0 uses all bones", sdna: "sdna:rootbone", range: "0, 255", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "use_tail", kind: "bool", subtype: "", label: "Use Tail", description: "Include bone's tail as last element in chain", sdna: "sdna:flag,CONSTRAINT_IK_TIP", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "reference_axis", kind: "enum", subtype: "", label: "Axis Reference", description: "Constraint axis Lock options relative to Bone or Target reference", sdna: "sdna_bitflag:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "constraint_ik_axisref_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "use_location", kind: "bool", subtype: "", label: "Position", description: "Chain follows position of target", sdna: "sdna:flag,CONSTRAINT_IK_POS", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "lock_location_x", kind: "bool", subtype: "", label: "Lock X Pos", description: "Constraint position along X axis", sdna: "sdna_negative:flag,CONSTRAINT_IK_NO_POS_X", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_POSE, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "lock_location_y", kind: "bool", subtype: "", label: "Lock Y Pos", description: "Constraint position along Y axis", sdna: "sdna_negative:flag,CONSTRAINT_IK_NO_POS_Y", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_POSE, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "lock_location_z", kind: "bool", subtype: "", label: "Lock Z Pos", description: "Constraint position along Z axis", sdna: "sdna_negative:flag,CONSTRAINT_IK_NO_POS_Z", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_POSE, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "use_rotation", kind: "bool", subtype: "", label: "Rotation", description: "Chain follows rotation of target", sdna: "sdna:flag,CONSTRAINT_IK_ROT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "lock_rotation_x", kind: "bool", subtype: "", label: "Lock X Rotation", description: "Constraint rotation along X axis", sdna: "sdna_negative:flag,CONSTRAINT_IK_NO_ROT_X", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_POSE, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "lock_rotation_y", kind: "bool", subtype: "", label: "Lock Y Rotation", description: "Constraint rotation along Y axis", sdna: "sdna_negative:flag,CONSTRAINT_IK_NO_ROT_Y", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_POSE, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "lock_rotation_z", kind: "bool", subtype: "", label: "Lock Z Rotation", description: "Constraint rotation along Z axis", sdna: "sdna_negative:flag,CONSTRAINT_IK_NO_ROT_Z", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_POSE, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "use_stretch", kind: "bool", subtype: "", label: "Stretch", description: "Enable IK Stretching", sdna: "sdna:flag,CONSTRAINT_IK_STRETCH", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "ik_type", kind: "enum", subtype: "", label: "IK Type", description: "", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "constraint_ik_type_items", funcs: "nullptr, \"rna_Constraint_ik_type_set\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "limit_mode", kind: "enum", subtype: "", label: "Limit Mode", description: "Distances in relation to sphere of influence to allow", sdna: "sdna:mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "constraint_distance_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "KinematicConstraint", identifier: "distance", kind: "float", subtype: "", label: "Distance", description: "Radius of limiting sphere", sdna: "sdna:dist", range: "0.0, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TrackToConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "TrackToConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TrackToConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TrackToConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TrackToConstraint", identifier: "track_axis", kind: "enum", subtype: "", label: "Track Axis", description: "Axis that points to the target object", sdna: "sdna:reserved1", range: "", soft_range: "", default_value: "TRACK_nZ", step: "", precision: "", enum_items: "track_axis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TrackToConstraint", identifier: "up_axis", kind: "enum", subtype: "", label: "Up Axis", description: "Axis that points upward", sdna: "sdna:reserved2", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "up_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TrackToConstraint", identifier: "use_target_z", kind: "bool", subtype: "", label: "Target Z", description: "Target's Z axis, not World Z axis, will constrain the Up direction", sdna: "sdna:flags,TARGET_Z_UP", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "use_x", kind: "bool", subtype: "", label: "Copy X", description: "Copy the target's X location", sdna: "sdna:flag,LOCLIKE_X", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "use_y", kind: "bool", subtype: "", label: "Copy Y", description: "Copy the target's Y location", sdna: "sdna:flag,LOCLIKE_Y", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "use_z", kind: "bool", subtype: "", label: "Copy Z", description: "Copy the target's Z location", sdna: "sdna:flag,LOCLIKE_Z", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "invert_x", kind: "bool", subtype: "", label: "Invert X", description: "Invert the X location", sdna: "sdna:flag,LOCLIKE_X_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "invert_y", kind: "bool", subtype: "", label: "Invert Y", description: "Invert the Y location", sdna: "sdna:flag,LOCLIKE_Y_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "invert_z", kind: "bool", subtype: "", label: "Invert Z", description: "Invert the Z location", sdna: "sdna:flag,LOCLIKE_Z_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyLocationConstraint", identifier: "use_offset", kind: "bool", subtype: "", label: "Offset", description: "Add original location into copied location", sdna: "sdna:flag,LOCLIKE_OFFSET", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "use_x", kind: "bool", subtype: "", label: "Copy X", description: "Copy the target's X rotation", sdna: "sdna:flag,ROTLIKE_X", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "use_y", kind: "bool", subtype: "", label: "Copy Y", description: "Copy the target's Y rotation", sdna: "sdna:flag,ROTLIKE_Y", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "use_z", kind: "bool", subtype: "", label: "Copy Z", description: "Copy the target's Z rotation", sdna: "sdna:flag,ROTLIKE_Z", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "invert_x", kind: "bool", subtype: "", label: "Invert X", description: "Invert the X rotation", sdna: "sdna:flag,ROTLIKE_X_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "invert_y", kind: "bool", subtype: "", label: "Invert Y", description: "Invert the Y rotation", sdna: "sdna:flag,ROTLIKE_Y_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "invert_z", kind: "bool", subtype: "", label: "Invert Z", description: "Invert the Z rotation", sdna: "sdna:flag,ROTLIKE_Z_INVERT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "euler_order", kind: "enum", subtype: "", label: "Euler Order", description: "Explicitly specify the euler rotation order", sdna: "sdna:euler_order", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "euler_order_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "mix_mode", kind: "enum", subtype: "", label: "Mix Mode", description: "Specify how the copied and existing rotations are combined", sdna: "sdna:mix_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mix_mode_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyRotationConstraint", identifier: "use_offset", kind: "bool", subtype: "", label: "Offset", description: "DEPRECATED: Add original rotation into copied rotation", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Constraint_RotLike_use_offset_get\", \"rna_Constraint_RotLike_use_offset_set\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "use_x", kind: "bool", subtype: "", label: "Copy X", description: "Copy the target's X scale", sdna: "sdna:flag,SIZELIKE_X", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "use_y", kind: "bool", subtype: "", label: "Copy Y", description: "Copy the target's Y scale", sdna: "sdna:flag,SIZELIKE_Y", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "use_z", kind: "bool", subtype: "", label: "Copy Z", description: "Copy the target's Z scale", sdna: "sdna:flag,SIZELIKE_Z", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "power", kind: "float", subtype: "", label: "Power", description: "Raise the target's scale to the specified power", sdna: "sdna:power", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "1.0f", step: "1", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_CONSTRAINT)", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "use_make_uniform", kind: "bool", subtype: "", label: "Make Uniform", description: "Redistribute the copied change in volume equally between the three axes of the owner", sdna: "sdna:flag,SIZELIKE_UNIFORM", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "use_offset", kind: "bool", subtype: "", label: "Offset", description: "Combine original scale with copied scale", sdna: "sdna:flag,SIZELIKE_OFFSET", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyScaleConstraint", identifier: "use_add", kind: "bool", subtype: "", label: "Additive", description: "Use addition instead of multiplication to combine scale (2.7 compatibility)", sdna: "sdna_negative:flag,SIZELIKE_MULTIPLY", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_CONSTRAINT)", args: "" },
    PropDef { struct_name: "MaintainVolumeConstraint", identifier: "free_axis", kind: "enum", subtype: "", label: "Free Axis", description: "The free scaling axis of the object", sdna: "sdna:free_axis", range: "", soft_range: "", default_value: "SAMEVOL_Y", step: "", precision: "", enum_items: "axis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "MaintainVolumeConstraint", identifier: "mode", kind: "enum", subtype: "", label: "Mode", description: "The way the constraint treats original non-free axis scaling", sdna: "sdna:mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mode_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "MaintainVolumeConstraint", identifier: "volume", kind: "float", subtype: "", label: "Volume", description: "Volume of the bone at rest", sdna: "", range: "0.0f, FLT_MAX", soft_range: "0.001f, 100.0f", default_value: "1.0f", step: "1", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyTransformsConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "CopyTransformsConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyTransformsConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyTransformsConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyTransformsConstraint", identifier: "remove_target_shear", kind: "bool", subtype: "", label: "Remove Target Shear", description: "Remove shear from the target transformation before combining", sdna: "sdna:flag,TRANSLIKE_REMOVE_TARGET_SHEAR", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CopyTransformsConstraint", identifier: "mix_mode", kind: "enum", subtype: "", label: "Mix Mode", description: "Specify how the copied and existing transformations are combined", sdna: "sdna:mix_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mix_mode_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FloorConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FloorConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FloorConstraint", identifier: "floor_location", kind: "enum", subtype: "", label: "Floor Location", description: "Location of target that object will not pass through", sdna: "sdna:minmaxflag", range: "", soft_range: "", default_value: "TRACK_Z", step: "", precision: "", enum_items: "minmax_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FloorConstraint", identifier: "use_rotation", kind: "bool", subtype: "", label: "Use Rotation", description: "Use the target's rotation to determine floor", sdna: "sdna:flag,MINMAX_USEROT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FloorConstraint", identifier: "offset", kind: "float", subtype: "PROP_DISTANCE", label: "Offset", description: "Offset of floor from object origin", sdna: "", range: "", soft_range: "-100.0f, 100.0f", default_value: "", step: "1", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "ActionConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "mix_mode", kind: "enum", subtype: "", label: "Mix Mode", description: "Specify how existing transformations and the action channels are combined", sdna: "sdna:mix_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mix_mode_items", funcs: "nullptr, \"rna_ActionConstraint_mix_mode_set\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "transform_channel", kind: "enum", subtype: "", label: "Transform Channel", description: "Transformation channel from the target that is used to key the Action", sdna: "sdna:type", range: "", soft_range: "", default_value: "20", step: "", precision: "", enum_items: "transform_channel_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "action", kind: "pointer", subtype: "", label: "Action", description: "The constraining action", sdna: "sdna:act", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_ActionConstraint_action_set\", nullptr, \"rna_Action_id_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "action_slot_handle", kind: "int", subtype: "", label: "Action Slot Handle", description: "A number that identifies which sub-set of the Action is considered to be for this Action Constraint", sdna: "sdna:action_slot_handle", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_ActionConstraint_action_slot_handle_set\"", update: "NC_ANIMATION | ND_NLA_ACTCHANGE, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "overridable_library; override_funcs(\"rna_ActionConstraint_action_slot_handle_override_diff\", nullptr, nullptr)", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "last_slot_identifier", kind: "string", subtype: "", label: "Last Action Slot Identifier", description: "The identifier of the most recently assigned action slot. The slot identifies which sub-set of the Action is considered to be for this constraint, and its identifier is used to find the right slot when assigning an Action.", sdna: "sdna:last_slot_identifier", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "action_slot", kind: "pointer", subtype: "", label: "Action Slot", description: "The slot identifies which sub-set of the Action is considered to be for this strip, and its name is used to find the right slot when assigning another Action", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_ActionConstraint_action_slot_get\", \"rna_ActionConstraint_action_slot_set\"", update: "NC_ANIMATION | ND_NLA_ACTCHANGE, \"rna_Constraint_update\"", editable: "true", struct_type: "ActionSlot", flags: "animatable(false); override_ignore", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "action_suitable_slots", kind: "collection", subtype: "", label: "Action Slots", description: "The list of action slots suitable for this NLA strip", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_iterator_ActionConstraint_action_suitable_slots_begin\", \"rna_iterator_array_next\", \"rna_iterator_array_end\", \"rna_iterator_array_dereference_get\"", update: "", editable: "", struct_type: "ActionSlot", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "use_bone_object_action", kind: "bool", subtype: "", label: "Object Action", description: "Bones only: apply the object's transformation channels of the action to the constrained bone, instead of bone's channels", sdna: "sdna:flag,ACTCON_BONE_USE_OBJECT_ACTION", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "frame_start", kind: "int", subtype: "PROP_TIME", label: "Start Frame", description: "First frame of the Action to use", sdna: "sdna:start", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_TIME" },
    PropDef { struct_name: "ActionConstraint", identifier: "frame_end", kind: "int", subtype: "PROP_TIME", label: "End Frame", description: "Last frame of the Action to use", sdna: "sdna:end", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_TIME" },
    PropDef { struct_name: "ActionConstraint", identifier: "max", kind: "float", subtype: "", label: "Maximum", description: "Maximum value for target channel range", sdna: "sdna:max", range: "-1000.0f, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_ActionConstraint_minmax_range\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "min", kind: "float", subtype: "", label: "Minimum", description: "Minimum value for target channel range", sdna: "sdna:min", range: "-1000.0f, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_ActionConstraint_minmax_range\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ActionConstraint", identifier: "eval_time", kind: "float", subtype: "PROP_FACTOR", label: "Evaluation Time", description: "Interpolates between Action Start and End frames", sdna: "sdna:eval_time", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "ActionConstraint", identifier: "use_eval_time", kind: "bool", subtype: "", label: "Use Evaluation Time", description: "Interpolate between Action Start and End frames, with the Evaluation Time slider instead of the Target object/bone", sdna: "sdna:flag,ACTCON_USE_EVAL_TIME", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LockedTrackConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "LockedTrackConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LockedTrackConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LockedTrackConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LockedTrackConstraint", identifier: "track_axis", kind: "enum", subtype: "", label: "Track Axis", description: "Axis that points to the target object", sdna: "sdna:trackflag", range: "", soft_range: "", default_value: "TRACK_Y", step: "", precision: "", enum_items: "track_axis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LockedTrackConstraint", identifier: "lock_axis", kind: "enum", subtype: "", label: "Locked Axis", description: "Axis that points upward", sdna: "sdna:lockflag", range: "", soft_range: "", default_value: "LOCK_Z", step: "", precision: "", enum_items: "lock_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target Curve object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, \"rna_Curve_object_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "offset", kind: "float", subtype: "PROP_TIME", label: "Offset", description: "Offset from the position corresponding to the time frame", sdna: "", range: "MINAFRAME, MAXFRAME", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_TIME" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "offset_factor", kind: "float", subtype: "PROP_FACTOR", label: "Offset Factor", description: "Percentage value defining target position along length of curve", sdna: "sdna:offset_fac", range: "-FLT_MAX, FLT_MAX", soft_range: "0.0f, 1.0f", default_value: "", step: "0.01", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "forward_axis", kind: "enum", subtype: "", label: "Forward Axis", description: "Axis that points forward along the path", sdna: "sdna:trackflag", range: "", soft_range: "", default_value: "TRACK_Y", step: "", precision: "", enum_items: "forwardpath_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "up_axis", kind: "enum", subtype: "", label: "Up Axis", description: "Axis that points upward", sdna: "sdna:upflag", range: "", soft_range: "", default_value: "UP_Z", step: "", precision: "", enum_items: "pathup_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "use_curve_follow", kind: "bool", subtype: "", label: "Follow Curve", description: "Object will follow the heading and banking of the curve", sdna: "sdna:followflag,FOLLOWPATH_FOLLOW", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "use_fixed_location", kind: "bool", subtype: "", label: "Fixed Position", description: "Object will stay locked to a single point somewhere along the length of the curve regardless of time", sdna: "sdna:followflag,FOLLOWPATH_STATIC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowPathConstraint", identifier: "use_curve_radius", kind: "bool", subtype: "", label: "Curve Radius", description: "Object is scaled by the curve radius", sdna: "sdna:followflag,FOLLOWPATH_RADIUS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "StretchToConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "volume", kind: "enum", subtype: "", label: "Maintain Volume", description: "Maintain the object's volume as it stretches", sdna: "sdna:volmode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "volume_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "keep_axis", kind: "enum", subtype: "", label: "Keep Axis", description: "The rotation type and axis order to use", sdna: "sdna:plane", range: "", soft_range: "", default_value: "SWING_Y", step: "", precision: "", enum_items: "plane_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "rest_length", kind: "float", subtype: "PROP_DISTANCE", label: "Original Length", description: "Length at rest position", sdna: "sdna:orglength", range: "0.0f, 1000.0f", soft_range: "0, 100.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "StretchToConstraint", identifier: "bulge", kind: "float", subtype: "", label: "Volume Variation", description: "Factor between volume variation and stretching", sdna: "", range: "0.0, 100.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "use_bulge_min", kind: "bool", subtype: "", label: "Use Volume Variation Minimum", description: "Use lower limit for volume variation", sdna: "sdna:flag,STRETCHTOCON_USE_BULGE_MIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "use_bulge_max", kind: "bool", subtype: "", label: "Use Volume Variation Maximum", description: "Use upper limit for volume variation", sdna: "sdna:flag,STRETCHTOCON_USE_BULGE_MAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "bulge_min", kind: "float", subtype: "", label: "Volume Variation Minimum", description: "Minimum volume stretching factor", sdna: "", range: "0.0, 1.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "bulge_max", kind: "float", subtype: "", label: "Volume Variation Maximum", description: "Maximum volume stretching factor", sdna: "", range: "1.0, 100.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "StretchToConstraint", identifier: "bulge_smooth", kind: "float", subtype: "PROP_FACTOR", label: "Volume Variation Smoothness", description: "Strength of volume stretching clamping", sdna: "", range: "0.0, 1.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "ClampToConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target Object (Curves only)", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, \"rna_Curve_object_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ClampToConstraint", identifier: "main_axis", kind: "enum", subtype: "", label: "Main Axis", description: "Main axis of movement", sdna: "sdna:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "clamp_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ClampToConstraint", identifier: "use_cyclic", kind: "bool", subtype: "", label: "Cyclic", description: "Treat curve as cyclic curve (no clamping to curve bounding box)", sdna: "sdna:flag2,CLAMPTO_CYCLIC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "map_from", kind: "enum", subtype: "", label: "Map From", description: "The transformation type to use from the target", sdna: "sdna:from", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "transform_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "map_to", kind: "enum", subtype: "", label: "Map To", description: "The transformation type to affect on the constrained object", sdna: "sdna:to", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "transform_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "map_to_x_from", kind: "enum", subtype: "", label: "Map To X From", description: "The source axis constrained object's X axis uses", sdna: "sdna:map[0]", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_axis_xyz_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "map_to_y_from", kind: "enum", subtype: "", label: "Map To Y From", description: "The source axis constrained object's Y axis uses", sdna: "sdna:map[1]", range: "", soft_range: "", default_value: "1", step: "", precision: "", enum_items: "rna_enum_axis_xyz_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "map_to_z_from", kind: "enum", subtype: "", label: "Map To Z From", description: "The source axis constrained object's Z axis uses", sdna: "sdna:map[2]", range: "", soft_range: "", default_value: "2", step: "", precision: "", enum_items: "rna_enum_axis_xyz_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "use_motion_extrapolate", kind: "bool", subtype: "", label: "Extrapolate Motion", description: "Extrapolate ranges", sdna: "sdna:expo,CLAMPTO_CYCLIC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_rotation_mode", kind: "enum", subtype: "", label: "From Mode", description: "Specify the type of rotation channels to use", sdna: "sdna:from_rotation_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_driver_target_rotation_mode_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_euler_order", kind: "enum", subtype: "", label: "To Order", description: "Explicitly specify the output euler rotation order", sdna: "sdna:to_euler_order", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "euler_order_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_x", kind: "float", subtype: "PROP_DISTANCE", label: "From Minimum X", description: "Bottom range of X axis source motion", sdna: "sdna:from_min[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_y", kind: "float", subtype: "PROP_DISTANCE", label: "From Minimum Y", description: "Bottom range of Y axis source motion", sdna: "sdna:from_min[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_z", kind: "float", subtype: "PROP_DISTANCE", label: "From Minimum Z", description: "Bottom range of Z axis source motion", sdna: "sdna:from_min[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_x", kind: "float", subtype: "PROP_DISTANCE", label: "From Maximum X", description: "Top range of X axis source motion", sdna: "sdna:from_max[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_y", kind: "float", subtype: "PROP_DISTANCE", label: "From Maximum Y", description: "Top range of Y axis source motion", sdna: "sdna:from_max[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_z", kind: "float", subtype: "PROP_DISTANCE", label: "From Maximum Z", description: "Top range of Z axis source motion", sdna: "sdna:from_max[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_x", kind: "float", subtype: "PROP_DISTANCE", label: "To Minimum X", description: "Bottom range of X axis destination motion", sdna: "sdna:to_min[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_y", kind: "float", subtype: "PROP_DISTANCE", label: "To Minimum Y", description: "Bottom range of Y axis destination motion", sdna: "sdna:to_min[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_z", kind: "float", subtype: "PROP_DISTANCE", label: "To Minimum Z", description: "Bottom range of Z axis destination motion", sdna: "sdna:to_min[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_x", kind: "float", subtype: "PROP_DISTANCE", label: "To Maximum X", description: "Top range of X axis destination motion", sdna: "sdna:to_max[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_y", kind: "float", subtype: "PROP_DISTANCE", label: "To Maximum Y", description: "Top range of Y axis destination motion", sdna: "sdna:to_max[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_z", kind: "float", subtype: "PROP_DISTANCE", label: "To Maximum Z", description: "Top range of Z axis destination motion", sdna: "sdna:to_max[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "TransformConstraint", identifier: "mix_mode", kind: "enum", subtype: "", label: "Location Mix Mode", description: "Specify how to combine the new location with original", sdna: "sdna:mix_mode_loc", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mix_mode_loc_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_x_rot", kind: "float", subtype: "PROP_ANGLE", label: "From Minimum X", description: "Bottom range of X axis source motion", sdna: "sdna:from_min_rot[0]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_y_rot", kind: "float", subtype: "PROP_ANGLE", label: "From Minimum Y", description: "Bottom range of Y axis source motion", sdna: "sdna:from_min_rot[1]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_z_rot", kind: "float", subtype: "PROP_ANGLE", label: "From Minimum Z", description: "Bottom range of Z axis source motion", sdna: "sdna:from_min_rot[2]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_x_rot", kind: "float", subtype: "PROP_ANGLE", label: "From Maximum X", description: "Top range of X axis source motion", sdna: "sdna:from_max_rot[0]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_y_rot", kind: "float", subtype: "PROP_ANGLE", label: "From Maximum Y", description: "Top range of Y axis source motion", sdna: "sdna:from_max_rot[1]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_z_rot", kind: "float", subtype: "PROP_ANGLE", label: "From Maximum Z", description: "Top range of Z axis source motion", sdna: "sdna:from_max_rot[2]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_x_rot", kind: "float", subtype: "PROP_ANGLE", label: "To Minimum X", description: "Bottom range of X axis destination motion", sdna: "sdna:to_min_rot[0]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_y_rot", kind: "float", subtype: "PROP_ANGLE", label: "To Minimum Y", description: "Bottom range of Y axis destination motion", sdna: "sdna:to_min_rot[1]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_z_rot", kind: "float", subtype: "PROP_ANGLE", label: "To Minimum Z", description: "Bottom range of Z axis destination motion", sdna: "sdna:to_min_rot[2]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_x_rot", kind: "float", subtype: "PROP_ANGLE", label: "To Maximum X", description: "Top range of X axis destination motion", sdna: "sdna:to_max_rot[0]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_y_rot", kind: "float", subtype: "PROP_ANGLE", label: "To Maximum Y", description: "Top range of Y axis destination motion", sdna: "sdna:to_max_rot[1]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_z_rot", kind: "float", subtype: "PROP_ANGLE", label: "To Maximum Z", description: "Top range of Z axis destination motion", sdna: "sdna:to_max_rot[2]", range: "", soft_range: "DEG2RADF(-180.0f), DEG2RADF(180.0f)", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "TransformConstraint", identifier: "mix_mode_rot", kind: "enum", subtype: "", label: "Rotation Mix Mode", description: "Specify how to combine the new rotation with original", sdna: "sdna:mix_mode_rot", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mix_mode_rot_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_x_scale", kind: "float", subtype: "", label: "From Minimum X", description: "Bottom range of X axis source motion", sdna: "sdna:from_min_scale[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_y_scale", kind: "float", subtype: "", label: "From Minimum Y", description: "Bottom range of Y axis source motion", sdna: "sdna:from_min_scale[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_min_z_scale", kind: "float", subtype: "", label: "From Minimum Z", description: "Bottom range of Z axis source motion", sdna: "sdna:from_min_scale[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_x_scale", kind: "float", subtype: "", label: "From Maximum X", description: "Top range of X axis source motion", sdna: "sdna:from_max_scale[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_y_scale", kind: "float", subtype: "", label: "From Maximum Y", description: "Top range of Y axis source motion", sdna: "sdna:from_max_scale[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "from_max_z_scale", kind: "float", subtype: "", label: "From Maximum Z", description: "Top range of Z axis source motion", sdna: "sdna:from_max_scale[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_x_scale", kind: "float", subtype: "", label: "To Minimum X", description: "Bottom range of X axis destination motion", sdna: "sdna:to_min_scale[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_y_scale", kind: "float", subtype: "", label: "To Minimum Y", description: "Bottom range of Y axis destination motion", sdna: "sdna:to_min_scale[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_min_z_scale", kind: "float", subtype: "", label: "To Minimum Z", description: "Bottom range of Z axis destination motion", sdna: "sdna:to_min_scale[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_x_scale", kind: "float", subtype: "", label: "To Maximum X", description: "Top range of X axis destination motion", sdna: "sdna:to_max_scale[0]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_y_scale", kind: "float", subtype: "", label: "To Maximum Y", description: "Top range of Y axis destination motion", sdna: "sdna:to_max_scale[1]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "to_max_z_scale", kind: "float", subtype: "", label: "To Maximum Z", description: "Top range of Z axis destination motion", sdna: "sdna:to_max_scale[2]", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformConstraint", identifier: "mix_mode_scale", kind: "enum", subtype: "", label: "Scale Mix Mode", description: "Specify how to combine the new scale with original", sdna: "sdna:mix_mode_scale", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "mix_mode_scale_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_min_x", kind: "bool", subtype: "", label: "Minimum X", description: "Use the minimum X value", sdna: "sdna:flag,LIMIT_XMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_min_y", kind: "bool", subtype: "", label: "Minimum Y", description: "Use the minimum Y value", sdna: "sdna:flag,LIMIT_YMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_min_z", kind: "bool", subtype: "", label: "Minimum Z", description: "Use the minimum Z value", sdna: "sdna:flag,LIMIT_ZMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_max_x", kind: "bool", subtype: "", label: "Maximum X", description: "Use the maximum X value", sdna: "sdna:flag,LIMIT_XMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_max_y", kind: "bool", subtype: "", label: "Maximum Y", description: "Use the maximum Y value", sdna: "sdna:flag,LIMIT_YMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_max_z", kind: "bool", subtype: "", label: "Maximum Z", description: "Use the maximum Z value", sdna: "sdna:flag,LIMIT_ZMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "min_x", kind: "float", subtype: "PROP_DISTANCE", label: "Minimum X", description: "Lowest X value to allow", sdna: "sdna:xmin", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "min_y", kind: "float", subtype: "PROP_DISTANCE", label: "Minimum Y", description: "Lowest Y value to allow", sdna: "sdna:ymin", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "min_z", kind: "float", subtype: "PROP_DISTANCE", label: "Minimum Z", description: "Lowest Z value to allow", sdna: "sdna:zmin", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "max_x", kind: "float", subtype: "PROP_DISTANCE", label: "Maximum X", description: "Highest X value to allow", sdna: "sdna:xmax", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "max_y", kind: "float", subtype: "PROP_DISTANCE", label: "Maximum Y", description: "Highest Y value to allow", sdna: "sdna:ymax", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "max_z", kind: "float", subtype: "PROP_DISTANCE", label: "Maximum Z", description: "Highest Z value to allow", sdna: "sdna:zmax", range: "", soft_range: "-1000.0f, 1000.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitLocationConstraint", identifier: "use_transform_limit", kind: "bool", subtype: "", label: "Affect Transform", description: "Transform tools are affected by this constraint as well", sdna: "sdna:flag2,LIMIT_TRANSFORM", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "use_limit_x", kind: "bool", subtype: "", label: "Limit X", description: "Use the minimum X value", sdna: "sdna:flag,LIMIT_XROT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "use_limit_y", kind: "bool", subtype: "", label: "Limit Y", description: "Use the minimum Y value", sdna: "sdna:flag,LIMIT_YROT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "use_limit_z", kind: "bool", subtype: "", label: "Limit Z", description: "Use the minimum Z value", sdna: "sdna:flag,LIMIT_ZROT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "min_x", kind: "float", subtype: "PROP_ANGLE", label: "Minimum X", description: "Lower X angle bound", sdna: "sdna:xmin", range: "-1000.0, 1000.0f", soft_range: "-2 * M_PI, 2 * M_PI", default_value: "", step: "", precision: "1.0f", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "min_y", kind: "float", subtype: "PROP_ANGLE", label: "Minimum Y", description: "Lower Y angle bound", sdna: "sdna:ymin", range: "-1000.0, 1000.0f", soft_range: "-2 * M_PI, 2 * M_PI", default_value: "", step: "", precision: "1.0f", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "min_z", kind: "float", subtype: "PROP_ANGLE", label: "Minimum Z", description: "Lower Z angle bound", sdna: "sdna:zmin", range: "-1000.0, 1000.0f", soft_range: "-2 * M_PI, 2 * M_PI", default_value: "", step: "", precision: "1.0f", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "max_x", kind: "float", subtype: "PROP_ANGLE", label: "Maximum X", description: "Upper X angle bound", sdna: "sdna:xmax", range: "-1000.0, 1000.0f", soft_range: "-2 * M_PI, 2 * M_PI", default_value: "", step: "", precision: "1.0f", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "max_y", kind: "float", subtype: "PROP_ANGLE", label: "Maximum Y", description: "Upper Y angle bound", sdna: "sdna:ymax", range: "-1000.0, 1000.0f", soft_range: "-2 * M_PI, 2 * M_PI", default_value: "", step: "", precision: "1.0f", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "max_z", kind: "float", subtype: "PROP_ANGLE", label: "Maximum Z", description: "Upper Z angle bound", sdna: "sdna:zmax", range: "-1000.0, 1000.0f", soft_range: "-2 * M_PI, 2 * M_PI", default_value: "", step: "", precision: "1.0f", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_ANGLE" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "euler_order", kind: "enum", subtype: "", label: "Euler Order", description: "Explicitly specify the euler rotation order", sdna: "sdna:euler_order", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "euler_order_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "use_transform_limit", kind: "bool", subtype: "", label: "Affect Transform", description: "Transform tools are affected by this constraint as well", sdna: "sdna:flag2,LIMIT_TRANSFORM", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitRotationConstraint", identifier: "use_legacy_behavior", kind: "bool", subtype: "", label: "Legacy Behavior", description: "Use the old semi-broken behavior that does not understand that rotations loop around", sdna: "sdna:flag,LIMIT_ROT_LEGACY_BEHAVIOR", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_min_x", kind: "bool", subtype: "", label: "Minimum X", description: "Use the minimum X value", sdna: "sdna:flag,LIMIT_XMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_min_y", kind: "bool", subtype: "", label: "Minimum Y", description: "Use the minimum Y value", sdna: "sdna:flag,LIMIT_YMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_min_z", kind: "bool", subtype: "", label: "Minimum Z", description: "Use the minimum Z value", sdna: "sdna:flag,LIMIT_ZMIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_max_x", kind: "bool", subtype: "", label: "Maximum X", description: "Use the maximum X value", sdna: "sdna:flag,LIMIT_XMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_max_y", kind: "bool", subtype: "", label: "Maximum Y", description: "Use the maximum Y value", sdna: "sdna:flag,LIMIT_YMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_max_z", kind: "bool", subtype: "", label: "Maximum Z", description: "Use the maximum Z value", sdna: "sdna:flag,LIMIT_ZMAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "min_x", kind: "float", subtype: "", label: "Minimum X", description: "Lowest X value to allow", sdna: "sdna:xmin", range: "-1000.0, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "min_y", kind: "float", subtype: "", label: "Minimum Y", description: "Lowest Y value to allow", sdna: "sdna:ymin", range: "-1000.0, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "min_z", kind: "float", subtype: "", label: "Minimum Z", description: "Lowest Z value to allow", sdna: "sdna:zmin", range: "-1000.0, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "max_x", kind: "float", subtype: "", label: "Maximum X", description: "Highest X value to allow", sdna: "sdna:xmax", range: "-1000.0, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "max_y", kind: "float", subtype: "", label: "Maximum Y", description: "Highest Y value to allow", sdna: "sdna:ymax", range: "-1000.0, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "max_z", kind: "float", subtype: "", label: "Maximum Z", description: "Highest Z value to allow", sdna: "sdna:zmax", range: "-1000.0, 1000.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitScaleConstraint", identifier: "use_transform_limit", kind: "bool", subtype: "", label: "Affect Transform", description: "Transform tools are affected by this constraint as well", sdna: "sdna:flag2,LIMIT_TRANSFORM", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "distance", kind: "float", subtype: "PROP_DISTANCE", label: "Distance", description: "Radius of limiting sphere", sdna: "sdna:dist", range: "", soft_range: "0.0f, 100.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "limit_mode", kind: "enum", subtype: "", label: "Limit Mode", description: "Distances in relation to sphere of influence to allow", sdna: "sdna:mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "constraint_distance_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "LimitDistanceConstraint", identifier: "use_transform_limit", kind: "bool", subtype: "", label: "Affect Transform", description: "Transforms are affected by this constraint as well", sdna: "sdna:flag,LIMITDIST_TRANSFORM", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target Mesh object", sdna: "sdna:target", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, \"rna_Mesh_object_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "shrinkwrap_type", kind: "enum", subtype: "", label: "Shrinkwrap Type", description: "Select type of shrinkwrap algorithm for target position", sdna: "sdna:shrinkType", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "type_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "wrap_mode", kind: "enum", subtype: "", label: "Snap Mode", description: "Select how to constrain the object to the target surface", sdna: "sdna:shrinkMode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_modifier_shrinkwrap_mode_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "distance", kind: "float", subtype: "PROP_DISTANCE", label: "Distance", description: "Distance to Target", sdna: "sdna:dist", range: "0.0f, FLT_MAX", soft_range: "0.0f, 100.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "project_axis", kind: "enum", subtype: "", label: "Project Axis", description: "Axis constrain to", sdna: "sdna:projAxis", range: "", soft_range: "", default_value: "OB_POSZ", step: "", precision: "", enum_items: "rna_enum_object_axis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "project_axis_space", kind: "enum", subtype: "", label: "Axis Space", description: "Space for the projection axis", sdna: "sdna:projAxisSpace", range: "", soft_range: "", default_value: "CONSTRAINT_SPACE_LOCAL", step: "", precision: "", enum_items: "owner_space_pchan_items", funcs: "nullptr, nullptr, \"rna_Constraint_owner_space_itemf\"", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "project_limit", kind: "float", subtype: "PROP_DISTANCE", label: "Project Distance", description: "Limit the distance used for projection (zero disables)", sdna: "sdna:projLimit", range: "0.0f, FLT_MAX", soft_range: "0.0f, 100.0f", default_value: "", step: "", precision: "RNA_TRANSLATION_PREC_DEFAULT", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_DISTANCE" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "use_project_opposite", kind: "bool", subtype: "", label: "Project Opposite", description: "Project in both specified and opposite directions", sdna: "sdna:flag,CON_SHRINKWRAP_PROJECT_OPPOSITE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "cull_face", kind: "enum", subtype: "", label: "Face Cull", description: "Stop vertices from projecting to a face on the target when facing towards/away", sdna: "sdna:flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "shrink_face_cull_items", funcs: "\"rna_ShrinkwrapConstraint_face_cull_get\", \"rna_ShrinkwrapConstraint_face_cull_set\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "use_invert_cull", kind: "bool", subtype: "", label: "Invert Cull", description: "When projecting in the opposite direction invert the face cull mode", sdna: "sdna:flag,CON_SHRINKWRAP_PROJECT_INVERT_CULL", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "use_track_normal", kind: "bool", subtype: "", label: "Align Axis To Normal", description: "Align the specified axis to the surface normal", sdna: "sdna:flag,CON_SHRINKWRAP_TRACK_NORMAL", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ShrinkwrapConstraint", identifier: "track_axis", kind: "enum", subtype: "", label: "Track Axis", description: "Axis that is aligned to the normal", sdna: "sdna:trackAxis", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "track_axis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "DampedTrackConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "DampedTrackConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "DampedTrackConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target object", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "DampedTrackConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "DampedTrackConstraint", identifier: "track_axis", kind: "enum", subtype: "", label: "Track Axis", description: "Axis that points to the target object", sdna: "sdna:trackflag", range: "", soft_range: "", default_value: "TRACK_Y", step: "", precision: "", enum_items: "track_axis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Curve that controls this relationship", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, nullptr, \"rna_Curve_object_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "chain_count", kind: "int", subtype: "", label: "Chain Length", description: "How many bones are included in the chain", sdna: "sdna:chainlen", range: "1, 255", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "animatable(false)", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "joint_bindings", kind: "float_array", subtype: "PROP_FACTOR", label: "Joint Bindings", description: "(EXPERIENCED USERS ONLY) The relative positions of the joints along the chain, as percentages", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_SplineIKConstraint_joint_bindings_get\", \"rna_SplineIKConstraint_joint_bindings_set\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "dynamic(\"rna_SplineIKConstraint_joint_bindings_get_length\")", args: "32, PROP_FACTOR" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "use_chain_offset", kind: "bool", subtype: "", label: "Chain Offset", description: "Offset the entire chain relative to the root joint", sdna: "sdna:flag,CONSTRAINT_SPLINEIK_NO_ROOT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "use_even_divisions", kind: "bool", subtype: "", label: "Even Divisions", description: "Ignore the relative lengths of the bones when fitting to the curve", sdna: "sdna:flag,CONSTRAINT_SPLINEIK_EVENSPLITS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "use_curve_radius", kind: "bool", subtype: "", label: "Use Curve Radius", description: "Average radius of the endpoints is used to tweak the X and Z Scaling of the bones, on top of XZ Scale mode", sdna: "sdna_negative:flag,CONSTRAINT_SPLINEIK_NO_CURVERAD", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "xz_scale_mode", kind: "enum", subtype: "", label: "XZ Scale Mode", description: "Method used for determining the scaling of the X and Z axes of the bones", sdna: "sdna:xzScaleMode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "splineik_xz_scale_mode", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "y_scale_mode", kind: "enum", subtype: "", label: "Y Scale Mode", description: "Method used for determining the scaling of the Y axis of the bones, on top of the shape and scaling of the curve itself", sdna: "sdna:yScaleMode", range: "", soft_range: "", default_value: "CONSTRAINT_SPLINEIK_YS_FIT_CURVE", step: "", precision: "", enum_items: "splineik_y_scale_mode", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "use_original_scale", kind: "bool", subtype: "", label: "Use Original Scale", description: "Apply volume preservation over the original scaling", sdna: "sdna:flag,CONSTRAINT_SPLINEIK_USE_ORIGINAL_SCALE", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "bulge", kind: "float", subtype: "", label: "Volume Variation", description: "Factor between volume variation and stretching", sdna: "", range: "0.0, 100.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "use_bulge_min", kind: "bool", subtype: "", label: "Use Volume Variation Minimum", description: "Use lower limit for volume variation", sdna: "sdna:flag,CONSTRAINT_SPLINEIK_USE_BULGE_MIN", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "use_bulge_max", kind: "bool", subtype: "", label: "Use Volume Variation Maximum", description: "Use upper limit for volume variation", sdna: "sdna:flag,CONSTRAINT_SPLINEIK_USE_BULGE_MAX", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "bulge_min", kind: "float", subtype: "", label: "Volume Variation Minimum", description: "Minimum volume stretching factor", sdna: "", range: "0.0, 1.0f", soft_range: "", default_value: "1.0f", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "bulge_max", kind: "float", subtype: "", label: "Volume Variation Maximum", description: "Maximum volume stretching factor", sdna: "", range: "1.0, 100.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "SplineIKConstraint", identifier: "bulge_smooth", kind: "float", subtype: "PROP_FACTOR", label: "Volume Variation Smoothness", description: "Strength of volume stretching clamping", sdna: "", range: "0.0, 1.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "PivotConstraint", identifier: "head_tail", kind: "float", subtype: "PROP_FACTOR", label: "Head/Tail", description: "Target along length of bone: Head is 0, Tail is 1", sdna: "sdna_struct:bConstraint,headtail", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "PivotConstraint", identifier: "use_bbone_shape", kind: "bool", subtype: "", label: "Follow B-Bone", description: "Follow shape of B-Bone segments when calculating Head/Tail position", sdna: "sdna_struct:bConstraint,flag,CONSTRAINT_BBONE_SHAPE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "PivotConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target Object, defining the position of the pivot when defined", sdna: "sdna:tar", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "PivotConstraint", identifier: "subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "", sdna: "sdna:subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "PivotConstraint", identifier: "use_relative_location", kind: "bool", subtype: "", label: "Use Relative Offset", description: "Offset will be an absolute point in space instead of relative to the target", sdna: "sdna_negative:flag,PIVOTCON_FLAG_OFFSET_ABS", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "PivotConstraint", identifier: "offset", kind: "float_array", subtype: "PROP_TRANSLATION", label: "Offset", description: "Offset of pivot from target (when set), or from owner's location (when Fixed Position is off), or the absolute pivot point", sdna: "sdna:offset", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "3, PROP_TRANSLATION" },
    PropDef { struct_name: "PivotConstraint", identifier: "rotation_range", kind: "enum", subtype: "", label: "Enabled Rotation Range", description: "Rotation range on which pivoting should occur", sdna: "sdna:rotAxis", range: "", soft_range: "", default_value: "PIVOTCON_AXIS_X_NEG", step: "", precision: "", enum_items: "pivot_rotAxis_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "clip", kind: "pointer", subtype: "", label: "Movie Clip", description: "Movie Clip to get tracking data from", sdna: "sdna:clip", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "track", kind: "string", subtype: "", label: "Track", description: "Movie tracking track to follow", sdna: "sdna:track", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "translation_context(BLT_I18NCONTEXT_ID_MOVIECLIP)", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "use_active_clip", kind: "bool", subtype: "", label: "Active Clip", description: "Use active clip defined in scene", sdna: "sdna:flag,FOLLOWTRACK_ACTIVECLIP", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "use_3d_position", kind: "bool", subtype: "", label: "3D Position", description: "Use 3D position of track to parent to", sdna: "sdna:flag,FOLLOWTRACK_USE_3D_POSITION", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "object", kind: "string", subtype: "", label: "Object", description: "Movie tracking object to follow (if empty, camera object is used)", sdna: "sdna:object", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "camera", kind: "pointer", subtype: "", label: "Camera", description: "Camera to which motion is parented (if empty active scene camera is used)", sdna: "sdna:camera", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_Constraint_followTrack_camera_set\", nullptr, \"rna_Constraint_cameraObject_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "depth_object", kind: "pointer", subtype: "", label: "Depth Object", description: "Object used to define depth in camera space by projecting onto surface of this object", sdna: "sdna:depth_ob", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_Constraint_followTrack_depthObject_set\", nullptr, \"rna_Constraint_followTrack_depthObject_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "frame_method", kind: "enum", subtype: "", label: "Frame Method", description: "How the footage fits in the camera frame", sdna: "sdna_bitflag:frame_method", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "frame_method_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "FollowTrackConstraint", identifier: "use_undistorted_position", kind: "bool", subtype: "", label: "Undistort", description: "Parent to undistorted position of 2D track", sdna: "sdna:flag,FOLLOWTRACK_USE_UNDISTORTION", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CameraSolverConstraint", identifier: "clip", kind: "pointer", subtype: "", label: "Movie Clip", description: "Movie Clip to get tracking data from", sdna: "sdna:clip", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "CameraSolverConstraint", identifier: "use_active_clip", kind: "bool", subtype: "", label: "Active Clip", description: "Use active clip defined in scene", sdna: "sdna:flag,CAMERASOLVER_ACTIVECLIP", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ObjectSolverConstraint", identifier: "clip", kind: "pointer", subtype: "", label: "Movie Clip", description: "Movie Clip to get tracking data from", sdna: "sdna:clip", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ObjectSolverConstraint", identifier: "use_active_clip", kind: "bool", subtype: "", label: "Active Clip", description: "Use active clip defined in scene", sdna: "sdna:flag,CAMERASOLVER_ACTIVECLIP", range: "", soft_range: "", default_value: "true", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ObjectSolverConstraint", identifier: "set_inverse_pending", kind: "bool", subtype: "", label: "Set Inverse Pending", description: "Set to true to request recalculation of the inverse matrix", sdna: "sdna:flag,OBJECTSOLVER_SET_INVERSE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ObjectSolverConstraint", identifier: "object", kind: "string", subtype: "", label: "Object", description: "Movie tracking object to follow", sdna: "sdna:object", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "ObjectSolverConstraint", identifier: "camera", kind: "pointer", subtype: "", label: "Camera", description: "Camera to which motion is parented (if empty active scene camera is used)", sdna: "sdna:camera", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, \"rna_Constraint_objectSolver_camera_set\", nullptr, \"rna_Constraint_cameraObject_poll\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "TransformCacheConstraint", identifier: "cache_file", kind: "pointer", subtype: "", label: "Cache File", description: "", sdna: "sdna:cache_file", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Constraint_dependency_update\"", editable: "true", struct_type: "CacheFile", flags: "id_self_check", args: "" },
    PropDef { struct_name: "TransformCacheConstraint", identifier: "object_path", kind: "string", subtype: "", label: "Object Path", description: "Path to the object in the Alembic archive used to lookup the transform matrix", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "\"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "target", kind: "pointer", subtype: "", label: "Target", description: "Target geometry object", sdna: "sdna:target", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "attribute_name", kind: "string", subtype: "", label: "Attribute Name", description: "Name of the attribute to retrieve the transform from", sdna: "sdna:attribute_name", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "true", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "domain", kind: "enum", subtype: "", label: "Domain Type", description: "Attribute domain", sdna: "sdna:domain", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "domain_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "apply_target_transform", kind: "bool", subtype: "", label: "Target Transform", description: "Apply the target object's world transform on top of the attribute's transform", sdna: "sdna:apply_target_transform,1", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "data_type", kind: "enum", subtype: "", label: "Data Type", description: "Select data type of attribute", sdna: "sdna:data_type", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "type_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "sample_index", kind: "int", subtype: "", label: "Sample Index", description: "Sample Index", sdna: "sdna:sample_index", range: "0, INT_MAX", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "mix_loc", kind: "bool", subtype: "", label: "Mix Location", description: "Mix Location", sdna: "sdna:flags,MIX_LOC", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "mix_rot", kind: "bool", subtype: "", label: "Mix Rotation", description: "Mix Rotation", sdna: "sdna:flags,MIX_ROT", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "mix_scl", kind: "bool", subtype: "", label: "Mix Scale", description: "Mix Scale", sdna: "sdna:flags,MIX_SCALE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "GeometryAttributeConstraint", identifier: "mix_mode", kind: "enum", subtype: "", label: "Mix Mode", description: "Specify how the copied and existing transformations are combined", sdna: "sdna:mix_mode", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "attribute_mix_mode_items", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "name", kind: "string", subtype: "", label: "Name", description: "Constraint name", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "nullptr, nullptr, \"rna_Constraint_name_set\"", update: "NC_OBJECT | ND_CONSTRAINT | NA_RENAME", editable: "", struct_type: "", flags: "name_property", args: "" },
    PropDef { struct_name: "Constraint", identifier: "type", kind: "enum", subtype: "", label: "Type", description: "", sdna: "sdna:type", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_constraint_type_items", funcs: "", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "is_override_data", kind: "bool", subtype: "", label: "Override Constraint", description: "In a local override object, whether this constraint comes from the linked reference object, or is local to the override", sdna: "sdna_negative:flag,CONSTRAINT_OVERRIDE_LIBRARY_LOCAL", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "owner_space", kind: "enum", subtype: "", label: "Owner Space", description: "Space that owner is evaluated in", sdna: "sdna:ownspace", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "owner_space_pchan_items", funcs: "nullptr, nullptr, \"rna_Constraint_owner_space_itemf\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "target_space", kind: "enum", subtype: "", label: "Target Space", description: "Space that target is evaluated in", sdna: "sdna:tarspace", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "target_space_pchan_items", funcs: "nullptr, nullptr, \"rna_Constraint_target_space_itemf\"", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "space_object", kind: "pointer", subtype: "", label: "Object", description: "Object for Custom Space", sdna: "sdna:space_object", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "true", struct_type: "", flags: "overridable_library", args: "" },
    PropDef { struct_name: "Constraint", identifier: "space_subtarget", kind: "string", subtype: "", label: "Sub-Target", description: "Armature bone, mesh or lattice vertex group, ...", sdna: "sdna:space_subtarget", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_dependency_update\"", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "mute", kind: "bool", subtype: "", label: "Disable", description: "Enable/Disable Constraint", sdna: "sdna:flag,CONSTRAINT_OFF", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "icon(ICON_HIDE_OFF, -1)", args: "" },
    PropDef { struct_name: "Constraint", identifier: "enabled", kind: "bool", subtype: "", label: "Enabled", description: "Use the results of this constraint", sdna: "sdna_negative:flag,CONSTRAINT_OFF", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "icon(ICON_HIDE_ON, 1)", args: "" },
    PropDef { struct_name: "Constraint", identifier: "show_expanded", kind: "bool", subtype: "", label: "Expanded", description: "Constraint's panel is expanded in UI", sdna: "sdna:ui_expand_flag", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "no_deg_update; icon(ICON_RIGHTARROW, 1)", args: "" },
    PropDef { struct_name: "Constraint", identifier: "is_valid", kind: "bool", subtype: "", label: "Valid", description: "Constraint has valid settings and can be evaluated", sdna: "sdna_negative:flag,CONSTRAINT_DISABLE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "active", kind: "bool", subtype: "", label: "Active", description: "Constraint is the one being edited", sdna: "sdna:flag,CONSTRAINT_ACTIVE", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "influence", kind: "float", subtype: "PROP_FACTOR", label: "Influence", description: "Amount of influence constraint will have on the final solution", sdna: "sdna:enforce", range: "0.0f, 1.0f", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "NC_OBJECT | ND_CONSTRAINT, \"rna_Constraint_update\"", editable: "", struct_type: "", flags: "", args: "PROP_FACTOR" },
    PropDef { struct_name: "Constraint", identifier: "error_location", kind: "float", subtype: "", label: "Lin error", description: "Amount of residual error in Blender space unit for constraints that work on position", sdna: "sdna:lin_error", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Constraint", identifier: "error_rotation", kind: "float", subtype: "", label: "Rotation error", description: "Amount of residual error in radians for constraints that work on orientation", sdna: "sdna:rot_error", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "false", struct_type: "", flags: "", args: "" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "ArmatureConstraintTargets", identifier: "new", callback: "rna_ArmatureConstraint_target_new", description: "Add a new target to the constraint", flags: "use_self_id; use_main", params: &[
        PropDef { struct_name: "ArmatureConstraintTargets", identifier: "target", kind: "pointer", subtype: "", label: "", description: "New target bone", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "ConstraintTargetBone", flags: "never_null; function_return", args: "" },
    ] },
    FunctionDef { struct_name: "ArmatureConstraintTargets", identifier: "remove", callback: "rna_ArmatureConstraint_target_remove", description: "Delete target from the constraint", flags: "use_self_id; use_main; use_reports", params: &[
        PropDef { struct_name: "ArmatureConstraintTargets", identifier: "target", kind: "pointer", subtype: "", label: "", description: "Target to remove", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "ConstraintTargetBone", flags: "never_null; required; rna_pointer_ref", args: "" },
    ] },
    FunctionDef { struct_name: "ArmatureConstraintTargets", identifier: "clear", callback: "rna_ArmatureConstraint_target_clear", description: "Delete all targets from object", flags: "use_self_id; use_main", params: &[
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("attribute_mix_mode_items", &[
        EnumItem { value: 0, identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace the original transformation with the transform from the attribute", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "", description: "", kind: "separator" },
        EnumItem { value: 3, identifier: "BEFORE_FULL", icon: "0", name: "Before Original (Full)", description: "Apply copied transformation before original, using simple matrix multiplication as if the constraint target is a parent in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale.", kind: "item" },
        EnumItem { value: 1, identifier: "BEFORE_SPLIT", icon: "0", name: "Before Original (Split Channels)", description: "Apply copied transformation before original, handling location, rotation and scale separately, similar to a sequence of three Copy constraints", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "", description: "", kind: "separator" },
        EnumItem { value: 4, identifier: "AFTER_FULL", icon: "0", name: "After Original (Full)", description: "Apply copied transformation after original, using simple matrix multiplication as if the constraint target is a child in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale.", kind: "item" },
        EnumItem { value: 2, identifier: "AFTER_SPLIT", icon: "0", name: "After Original (Split Channels)", description: "Apply copied transformation after original, handling location, rotation and scale separately, similar to a sequence of three Copy constraints", kind: "item" },
    ]),
    ("axis_items", &[
        EnumItem { value: 0, identifier: "SAMEVOL_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "SAMEVOL_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "SAMEVOL_Z", icon: "0", name: "Z", description: "", kind: "item" },
    ]),
    ("clamp_items", &[
        EnumItem { value: 0, identifier: "CLAMPTO_AUTO", icon: "0", name: "Auto", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "CLAMPTO_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "CLAMPTO_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "CLAMPTO_Z", icon: "0", name: "Z", description: "", kind: "item" },
    ]),
    ("constraint_distance_items", &[
        EnumItem { value: 0, identifier: "LIMITDIST_INSIDE", icon: "0", name: "Inside", description: "The object is constrained inside a virtual sphere around the target object, with a radius defined by the limit distance", kind: "item" },
        EnumItem { value: 1, identifier: "LIMITDIST_OUTSIDE", icon: "0", name: "Outside", description: "The object is constrained outside a virtual sphere around the target object, with a radius defined by the limit distance", kind: "item" },
        EnumItem { value: 2, identifier: "LIMITDIST_ONSURFACE", icon: "0", name: "On Surface", description: "The object is constrained on the surface of a virtual sphere around the target object, with a radius defined by the limit distance", kind: "item" },
    ]),
    ("constraint_ik_axisref_items", &[
        EnumItem { value: 0, identifier: "BONE", icon: "0", name: "Bone", description: "", kind: "item" },
        EnumItem { value: 16384, identifier: "TARGET", icon: "0", name: "Target", description: "", kind: "item" },
    ]),
    ("constraint_ik_type_items", &[
        EnumItem { value: 0, identifier: "COPY_POSE", icon: "0", name: "Copy Pose", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "DISTANCE", icon: "0", name: "Distance", description: "", kind: "item" },
    ]),
    ("domain_items", &[
        EnumItem { value: 0, identifier: "POINT", icon: "0", name: "Point", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "EDGE", icon: "0", name: "Edge", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "FACE", icon: "0", name: "Face", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "FACE_CORNER", icon: "0", name: "Face Corner", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "CURVE", icon: "0", name: "Spline", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "INSTANCE", icon: "0", name: "Instance", description: "", kind: "item" },
    ]),
    ("euler_order_items", &[
        EnumItem { value: 0, identifier: "AUTO", icon: "0", name: "Default", description: "Euler using the default rotation order", kind: "item" },
        EnumItem { value: 1, identifier: "XYZ", icon: "0", name: "XYZ Euler", description: "Euler using the XYZ rotation order", kind: "item" },
        EnumItem { value: 2, identifier: "XZY", icon: "0", name: "XZY Euler", description: "Euler using the XZY rotation order", kind: "item" },
        EnumItem { value: 3, identifier: "YXZ", icon: "0", name: "YXZ Euler", description: "Euler using the YXZ rotation order", kind: "item" },
        EnumItem { value: 4, identifier: "YZX", icon: "0", name: "YZX Euler", description: "Euler using the YZX rotation order", kind: "item" },
        EnumItem { value: 5, identifier: "ZXY", icon: "0", name: "ZXY Euler", description: "Euler using the ZXY rotation order", kind: "item" },
        EnumItem { value: 6, identifier: "ZYX", icon: "0", name: "ZYX Euler", description: "Euler using the ZYX rotation order", kind: "item" },
    ]),
    ("forwardpath_items", &[
        EnumItem { value: 0, identifier: "FORWARD_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "FORWARD_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "FORWARD_Z", icon: "0", name: "Z", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "TRACK_NEGATIVE_X", icon: "0", name: "-X", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "TRACK_NEGATIVE_Y", icon: "0", name: "-Y", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "TRACK_NEGATIVE_Z", icon: "0", name: "-Z", description: "", kind: "item" },
    ]),
    ("frame_method_items", &[
        EnumItem { value: 0, identifier: "STRETCH", icon: "0", name: "Stretch", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "FIT", icon: "0", name: "Fit", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "CROP", icon: "0", name: "Crop", description: "", kind: "item" },
    ]),
    ("lock_items", &[
        EnumItem { value: 0, identifier: "LOCK_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "LOCK_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "LOCK_Z", icon: "0", name: "Z", description: "", kind: "item" },
    ]),
    ("minmax_items", &[
        EnumItem { value: 0, identifier: "FLOOR_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "FLOOR_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "FLOOR_Z", icon: "0", name: "Z", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "FLOOR_NEGATIVE_X", icon: "0", name: "-X", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "FLOOR_NEGATIVE_Y", icon: "0", name: "-Y", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "FLOOR_NEGATIVE_Z", icon: "0", name: "-Z", description: "", kind: "item" },
    ]),
    ("mix_mode_items", &[
        EnumItem { value: 6, identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace the original transformation with the action channels", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "", description: "", kind: "separator" },
        EnumItem { value: 3, identifier: "BEFORE_FULL", icon: "0", name: "Before Original (Full)", description: "Apply the action channels before the original transformation, as if applied to an imaginary parent in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale.", kind: "item" },
        EnumItem { value: 2, identifier: "BEFORE", icon: "0", name: "Before Original (Aligned)", description: "Apply the action channels before the original transformation, as if applied to an imaginary parent in Aligned Inherit Scale mode. This effectively uses Full for location and Split Channels for rotation and scale.", kind: "item" },
        EnumItem { value: 5, identifier: "BEFORE_SPLIT", icon: "0", name: "Before Original (Split Channels)", description: "Apply the action channels before the original transformation, handling location, rotation and scale separately", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "", description: "", kind: "separator" },
        EnumItem { value: 0, identifier: "AFTER_FULL", icon: "0", name: "After Original (Full)", description: "Apply the action channels after the original transformation, as if applied to an imaginary child in Full Inherit Scale mode. Will create shear when combining rotation and non-uniform scale.", kind: "item" },
        EnumItem { value: 1, identifier: "AFTER", icon: "0", name: "After Original (Aligned)", description: "Apply the action channels after the original transformation, as if applied to an imaginary child in Aligned Inherit Scale mode. This effectively uses Full for location and Split Channels for rotation and scale.", kind: "item" },
        EnumItem { value: 4, identifier: "AFTER_SPLIT", icon: "0", name: "After Original (Split Channels)", description: "Apply the action channels after the original transformation, handling location, rotation and scale separately", kind: "item" },
    ]),
    ("mix_mode_loc_items", &[
        EnumItem { value: 1, identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace component values", kind: "item" },
        EnumItem { value: 0, identifier: "ADD", icon: "0", name: "Add", description: "Add component values together", kind: "item" },
    ]),
    ("mix_mode_rot_items", &[
        EnumItem { value: 1, identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace component values", kind: "item" },
        EnumItem { value: 0, identifier: "ADD", icon: "0", name: "Add", description: "Add component values together", kind: "item" },
        EnumItem { value: 2, identifier: "BEFORE", icon: "0", name: "Before Original", description: "Apply new rotation before original, as if it was on a parent", kind: "item" },
        EnumItem { value: 3, identifier: "AFTER", icon: "0", name: "After Original", description: "Apply new rotation after original, as if it was on a child", kind: "item" },
    ]),
    ("mix_mode_scale_items", &[
        EnumItem { value: 0, identifier: "REPLACE", icon: "0", name: "Replace", description: "Replace component values", kind: "item" },
        EnumItem { value: 1, identifier: "MULTIPLY", icon: "0", name: "Multiply", description: "Multiply component values together", kind: "item" },
    ]),
    ("mode_items", &[
        EnumItem { value: 0, identifier: "STRICT", icon: "0", name: "Strict", description: "Volume is strictly preserved, overriding the scaling of non-free axes", kind: "item" },
        EnumItem { value: 1, identifier: "UNIFORM", icon: "0", name: "Uniform", description: "Volume is preserved when the object is scaled uniformly. Deviations from uniform scale on non-free axes are passed through.", kind: "item" },
        EnumItem { value: 2, identifier: "SINGLE_AXIS", icon: "0", name: "Single Axis", description: "Volume is preserved when the object is scaled only on the free axis. Non-free axis scaling is passed through.", kind: "item" },
    ]),
    ("owner_space_object_items", &[
        EnumItem { value: 0, identifier: "WORLD", icon: "0", name: "World Space", description: "The constraint is applied relative to the world coordinate system", kind: "item" },
        EnumItem { value: 5, identifier: "CUSTOM", icon: "0", name: "Custom Space", description: "The constraint is applied in local space of a custom object/bone/vertex group", kind: "item" },
        EnumItem { value: 1, identifier: "LOCAL", icon: "0", name: "Local Space", description: "The constraint is applied relative to the local coordinate system of the object", kind: "item" },
    ]),
    ("owner_space_pchan_items", &[
        EnumItem { value: 0, identifier: "WORLD", icon: "0", name: "World Space", description: "The constraint is applied relative to the world coordinate system", kind: "item" },
        EnumItem { value: 5, identifier: "CUSTOM", icon: "0", name: "Custom Space", description: "The constraint is applied in local space of a custom object/bone/vertex group", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "", description: "", kind: "separator" },
        EnumItem { value: 2, identifier: "POSE", icon: "0", name: "Pose Space", description: "The constraint is applied in Pose Space, the object transformation is ignored", kind: "item" },
        EnumItem { value: 3, identifier: "LOCAL_WITH_PARENT", icon: "0", name: "Local With Parent", description: "The constraint is applied relative to the rest pose local coordinate system of the bone, thus including the parent-induced transformation", kind: "item" },
        EnumItem { value: 1, identifier: "LOCAL", icon: "0", name: "Local Space", description: "The constraint is applied relative to the local coordinate system of the object", kind: "item" },
    ]),
    ("pathup_items", &[
        EnumItem { value: 0, identifier: "UP_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "UP_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "UP_Z", icon: "0", name: "Z", description: "", kind: "item" },
    ]),
    ("pivot_rotAxis_items", &[
        EnumItem { value: -1, identifier: "ALWAYS_ACTIVE", icon: "0", name: "Always", description: "Use the pivot point in every rotation", kind: "item" },
        EnumItem { value: 0, identifier: "NX", icon: "0", name: "-X Rotation", description: "Use the pivot point in the negative rotation range around the X-axis", kind: "item" },
        EnumItem { value: 1, identifier: "NY", icon: "0", name: "-Y Rotation", description: "Use the pivot point in the negative rotation range around the Y-axis", kind: "item" },
        EnumItem { value: 2, identifier: "NZ", icon: "0", name: "-Z Rotation", description: "Use the pivot point in the negative rotation range around the Z-axis", kind: "item" },
        EnumItem { value: 3, identifier: "X", icon: "0", name: "X Rotation", description: "Use the pivot point in the positive rotation range around the X-axis", kind: "item" },
        EnumItem { value: 4, identifier: "Y", icon: "0", name: "Y Rotation", description: "Use the pivot point in the positive rotation range around the Y-axis", kind: "item" },
        EnumItem { value: 5, identifier: "Z", icon: "0", name: "Z Rotation", description: "Use the pivot point in the positive rotation range around the Z-axis", kind: "item" },
    ]),
    ("plane_items", &[
        EnumItem { value: 0, identifier: "PLANE_X", icon: "0", name: "XZ", description: "Rotate around local X, then Z", kind: "item" },
        EnumItem { value: 2, identifier: "PLANE_Z", icon: "0", name: "ZX", description: "Rotate around local Z, then X", kind: "item" },
        EnumItem { value: 1, identifier: "SWING_Y", icon: "0", name: "Swing", description: "Use the smallest single axis rotation, similar to Damped Track", kind: "item" },
    ]),
    ("rna_enum_axis_xyz_items", &[
        EnumItem { value: 0, identifier: "X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "Z", icon: "0", name: "Z", description: "", kind: "item" },
    ]),
    ("rna_enum_constraint_type_items", &[
        EnumItem { value: 0, identifier: "", icon: "0", name: "Motion Tracking", description: "", kind: "heading" },
        EnumItem { value: 27, identifier: "CAMERA_SOLVER", icon: "ICON_CON_CAMERASOLVER", name: "Camera Solver", description: "", kind: "item" },
        EnumItem { value: 26, identifier: "FOLLOW_TRACK", icon: "ICON_CON_FOLLOWTRACK", name: "Follow Track", description: "", kind: "item" },
        EnumItem { value: 28, identifier: "OBJECT_SOLVER", icon: "ICON_CON_OBJECTSOLVER", name: "Object Solver", description: "", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "Transform", description: "", kind: "heading" },
        EnumItem { value: 9, identifier: "COPY_LOCATION", icon: "ICON_CON_LOCLIKE", name: "Copy Location", description: "Copy the location of a target (with an optional offset), so that they move together", kind: "item" },
        EnumItem { value: 8, identifier: "COPY_ROTATION", icon: "ICON_CON_ROTLIKE", name: "Copy Rotation", description: "Copy the rotation of a target (with an optional offset), so that they rotate together", kind: "item" },
        EnumItem { value: 10, identifier: "COPY_SCALE", icon: "ICON_CON_SIZELIKE", name: "Copy Scale", description: "Copy the scale factors of a target (with an optional offset), so that they are scaled by the same amount", kind: "item" },
        EnumItem { value: 23, identifier: "COPY_TRANSFORMS", icon: "ICON_CON_TRANSLIKE", name: "Copy Transforms", description: "Copy all the transformations of a target, so that they move together", kind: "item" },
        EnumItem { value: 14, identifier: "LIMIT_DISTANCE", icon: "ICON_CON_DISTLIMIT", name: "Limit Distance", description: "Restrict movements to within a certain distance of a target (at the time of constraint evaluation only)", kind: "item" },
        EnumItem { value: 6, identifier: "LIMIT_LOCATION", icon: "ICON_CON_LOCLIMIT", name: "Limit Location", description: "Restrict movement along each axis within given ranges", kind: "item" },
        EnumItem { value: 5, identifier: "LIMIT_ROTATION", icon: "ICON_CON_ROTLIMIT", name: "Limit Rotation", description: "Restrict rotation along each axis within given ranges", kind: "item" },
        EnumItem { value: 7, identifier: "LIMIT_SCALE", icon: "ICON_CON_SIZELIMIT", name: "Limit Scale", description: "Restrict scaling along each axis with given ranges", kind: "item" },
        EnumItem { value: 24, identifier: "MAINTAIN_VOLUME", icon: "ICON_CON_SAMEVOL", name: "Maintain Volume", description: "Compensate for scaling one axis by applying suitable scaling to the other two axes", kind: "item" },
        EnumItem { value: 19, identifier: "TRANSFORM", icon: "ICON_CON_TRANSFORM", name: "Transformation", description: "Use one transform property from target to control another (or same) property on owner", kind: "item" },
        EnumItem { value: 29, identifier: "TRANSFORM_CACHE", icon: "ICON_CON_TRANSFORM_CACHE", name: "Transform Cache", description: "Look up the transformation matrix from an external file", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "Tracking", description: "", kind: "heading" },
        EnumItem { value: 18, identifier: "CLAMP_TO", icon: "ICON_CON_CLAMPTO", name: "Clamp To", description: "Restrict movements to lie along a curve by remapping location along curve's longest axis", kind: "item" },
        EnumItem { value: 21, identifier: "DAMPED_TRACK", icon: "ICON_CON_TRACKTO", name: "Damped Track", description: "Point towards a target by performing the smallest rotation necessary", kind: "item" },
        EnumItem { value: 3, identifier: "IK", icon: "ICON_CON_KINEMATIC", name: "Inverse Kinematics", description: "Control a chain of bones by specifying the endpoint target (Bones only)", kind: "item" },
        EnumItem { value: 13, identifier: "LOCKED_TRACK", icon: "ICON_CON_LOCKTRACK", name: "Locked Track", description: "Rotate around the specified ('locked') axis to point towards a target", kind: "item" },
        EnumItem { value: 22, identifier: "SPLINE_IK", icon: "ICON_CON_SPLINEIK", name: "Spline IK", description: "Align chain of bones along a curve (Bones only)", kind: "item" },
        EnumItem { value: 15, identifier: "STRETCH_TO", icon: "ICON_CON_STRETCHTO", name: "Stretch To", description: "Stretch along Y-Axis to point towards a target", kind: "item" },
        EnumItem { value: 2, identifier: "TRACK_TO", icon: "ICON_CON_TRACKTO", name: "Track To", description: "Legacy tracking constraint prone to twisting artifacts", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "Relationship", description: "", kind: "heading" },
        EnumItem { value: 12, identifier: "ACTION", icon: "ICON_CON_ACTION", name: "Action", description: "Use transform property of target to look up pose for owner from an Action", kind: "item" },
        EnumItem { value: 30, identifier: "ARMATURE", icon: "ICON_CON_ARMATURE", name: "Armature", description: "Apply weight-blended transformation from multiple bones like the Armature modifier", kind: "item" },
        EnumItem { value: 1, identifier: "CHILD_OF", icon: "ICON_CON_CHILDOF", name: "Child Of", description: "Make target the 'detachable' parent of owner", kind: "item" },
        EnumItem { value: 16, identifier: "FLOOR", icon: "ICON_CON_FLOOR", name: "Floor", description: "Use position (and optionally rotation) of target to define a 'wall' or 'floor' that the owner cannot cross", kind: "item" },
        EnumItem { value: 4, identifier: "FOLLOW_PATH", icon: "ICON_CON_FOLLOWPATH", name: "Follow Path", description: "Use to animate an object/bone following a path", kind: "item" },
        EnumItem { value: 31, identifier: "GEOMETRY_ATTRIBUTE", icon: "ICON_CON_GEOMETRYATTRIBUTE", name: "Geometry Attribute", description: "Retrieve transform from target geometry attribute data", kind: "item" },
        EnumItem { value: 25, identifier: "PIVOT", icon: "ICON_CON_PIVOT", name: "Pivot", description: "Change pivot point for transforms (buggy)", kind: "item" },
        EnumItem { value: 20, identifier: "SHRINKWRAP", icon: "ICON_CON_SHRINKWRAP", name: "Shrinkwrap", description: "Restrict movements to surface of target mesh", kind: "item" },
    ]),
    ("rna_enum_driver_target_rotation_mode_items", &[
        EnumItem { value: 0, identifier: "AUTO", icon: "0", name: "Auto Euler", description: "Euler using the rotation order of the target", kind: "item" },
        EnumItem { value: 1, identifier: "XYZ", icon: "0", name: "XYZ Euler", description: "Euler using the XYZ rotation order", kind: "item" },
        EnumItem { value: 2, identifier: "XZY", icon: "0", name: "XZY Euler", description: "Euler using the XZY rotation order", kind: "item" },
        EnumItem { value: 3, identifier: "YXZ", icon: "0", name: "YXZ Euler", description: "Euler using the YXZ rotation order", kind: "item" },
        EnumItem { value: 4, identifier: "YZX", icon: "0", name: "YZX Euler", description: "Euler using the YZX rotation order", kind: "item" },
        EnumItem { value: 5, identifier: "ZXY", icon: "0", name: "ZXY Euler", description: "Euler using the ZXY rotation order", kind: "item" },
        EnumItem { value: 6, identifier: "ZYX", icon: "0", name: "ZYX Euler", description: "Euler using the ZYX rotation order", kind: "item" },
        EnumItem { value: 7, identifier: "QUATERNION", icon: "0", name: "Quaternion", description: "Quaternion rotation", kind: "item" },
        EnumItem { value: 8, identifier: "SWING_TWIST_X", icon: "0", name: "Swing and X Twist", description: "Decompose into a swing rotation to aim the X axis, followed by twist around it", kind: "item" },
        EnumItem { value: 9, identifier: "SWING_TWIST_Y", icon: "0", name: "Swing and Y Twist", description: "Decompose into a swing rotation to aim the Y axis, followed by twist around it", kind: "item" },
        EnumItem { value: 10, identifier: "SWING_TWIST_Z", icon: "0", name: "Swing and Z Twist", description: "Decompose into a swing rotation to aim the Z axis, followed by twist around it", kind: "item" },
    ]),
    ("rna_enum_modifier_shrinkwrap_mode_items", &[
        EnumItem { value: 0, identifier: "ON_SURFACE", icon: "0", name: "On Surface", description: "The point is constrained to the surface of the target object, with distance offset towards the original point location", kind: "item" },
        EnumItem { value: 1, identifier: "INSIDE", icon: "0", name: "Inside", description: "The point is constrained to be inside the target object", kind: "item" },
        EnumItem { value: 2, identifier: "OUTSIDE", icon: "0", name: "Outside", description: "The point is constrained to be outside the target object", kind: "item" },
        EnumItem { value: 3, identifier: "OUTSIDE_SURFACE", icon: "0", name: "Outside Surface", description: "The point is constrained to the surface of the target object, with distance offset always to the outside, towards or away from the original location", kind: "item" },
        EnumItem { value: 4, identifier: "ABOVE_SURFACE", icon: "0", name: "Above Surface", description: "The point is constrained to the surface of the target object, with distance offset applied exactly along the target normal", kind: "item" },
    ]),
    ("rna_enum_object_axis_items", &[
        EnumItem { value: 0, identifier: "POS_X", icon: "0", name: "+X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "POS_Y", icon: "0", name: "+Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "POS_Z", icon: "0", name: "+Z", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "NEG_X", icon: "0", name: "-X", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "NEG_Y", icon: "0", name: "-Y", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "NEG_Z", icon: "0", name: "-Z", description: "", kind: "item" },
    ]),
    ("shrink_face_cull_items", &[
        EnumItem { value: 0, identifier: "OFF", icon: "0", name: "Off", description: "No culling", kind: "item" },
        EnumItem { value: 8, identifier: "FRONT", icon: "0", name: "Front", description: "No projection when in front of the face", kind: "item" },
        EnumItem { value: 16, identifier: "BACK", icon: "0", name: "Back", description: "No projection when behind the face", kind: "item" },
    ]),
    ("splineik_xz_scale_mode", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "Don't scale the X and Z axes", kind: "item" },
        EnumItem { value: 1, identifier: "BONE_ORIGINAL", icon: "0", name: "Bone Original", description: "Use the original scaling of the bones", kind: "item" },
        EnumItem { value: 2, identifier: "INVERSE_PRESERVE", icon: "0", name: "Inverse Scale", description: "Scale of the X and Z axes is the inverse of the Y-Scale", kind: "item" },
        EnumItem { value: 3, identifier: "VOLUME_PRESERVE", icon: "0", name: "Volume Preservation", description: "Scale of the X and Z axes are adjusted to preserve the volume of the bones", kind: "item" },
    ]),
    ("splineik_y_scale_mode", &[
        EnumItem { value: 0, identifier: "NONE", icon: "0", name: "None", description: "Don't scale in the Y axis", kind: "item" },
        EnumItem { value: 1, identifier: "FIT_CURVE", icon: "0", name: "Fit Curve", description: "Scale the bones to fit the entire length of the curve", kind: "item" },
        EnumItem { value: 2, identifier: "BONE_ORIGINAL", icon: "0", name: "Bone Original", description: "Use the original Y scale of the bone", kind: "item" },
    ]),
    ("target_space_object_items", &[
        EnumItem { value: 0, identifier: "WORLD", icon: "0", name: "World Space", description: "The transformation of the target is evaluated relative to the world coordinate system", kind: "item" },
        EnumItem { value: 5, identifier: "CUSTOM", icon: "0", name: "Custom Space", description: "The transformation of the target is evaluated relative to a custom object/bone/vertex group", kind: "item" },
        EnumItem { value: 1, identifier: "LOCAL", icon: "0", name: "Local Space", description: "The transformation of the target is evaluated relative to its local coordinate system", kind: "item" },
    ]),
    ("target_space_pchan_items", &[
        EnumItem { value: 0, identifier: "WORLD", icon: "0", name: "World Space", description: "The transformation of the target is evaluated relative to the world coordinate system", kind: "item" },
        EnumItem { value: 5, identifier: "CUSTOM", icon: "0", name: "Custom Space", description: "The transformation of the target is evaluated relative to a custom object/bone/vertex group", kind: "item" },
        EnumItem { value: 0, identifier: "", icon: "0", name: "", description: "", kind: "separator" },
        EnumItem { value: 2, identifier: "POSE", icon: "0", name: "Pose Space", description: "The transformation of the target is only evaluated in the Pose Space, the target armature object transformation is ignored", kind: "item" },
        EnumItem { value: 3, identifier: "LOCAL_WITH_PARENT", icon: "0", name: "Local With Parent", description: "The transformation of the target bone is evaluated relative to its rest pose local coordinate system, thus including the parent-induced transformation", kind: "item" },
        EnumItem { value: 1, identifier: "LOCAL", icon: "0", name: "Local Space", description: "The transformation of the target is evaluated relative to its local coordinate system", kind: "item" },
        EnumItem { value: 6, identifier: "LOCAL_OWNER_ORIENT", icon: "0", name: "Local Space (Owner Orientation)", description: "The transformation of the target bone is evaluated relative to its local coordinate system, followed by a correction for the difference in target and owner rest pose orientations. When applied as local transform to the owner produces the same global motion as the target if the parents are still in rest pose.", kind: "item" },
    ]),
    ("track_axis_items", &[
        EnumItem { value: 0, identifier: "TRACK_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "TRACK_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "TRACK_Z", icon: "0", name: "Z", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "TRACK_NEGATIVE_X", icon: "0", name: "-X", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "TRACK_NEGATIVE_Y", icon: "0", name: "-Y", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "TRACK_NEGATIVE_Z", icon: "0", name: "-Z", description: "", kind: "item" },
    ]),
    ("transform_channel_items", &[
        EnumItem { value: 20, identifier: "LOCATION_X", icon: "0", name: "X Location", description: "", kind: "item" },
        EnumItem { value: 21, identifier: "LOCATION_Y", icon: "0", name: "Y Location", description: "", kind: "item" },
        EnumItem { value: 22, identifier: "LOCATION_Z", icon: "0", name: "Z Location", description: "", kind: "item" },
        EnumItem { value: 0, identifier: "ROTATION_X", icon: "0", name: "X Rotation", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "ROTATION_Y", icon: "0", name: "Y Rotation", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "ROTATION_Z", icon: "0", name: "Z Rotation", description: "", kind: "item" },
        EnumItem { value: 10, identifier: "SCALE_X", icon: "0", name: "X Scale", description: "", kind: "item" },
        EnumItem { value: 11, identifier: "SCALE_Y", icon: "0", name: "Y Scale", description: "", kind: "item" },
        EnumItem { value: 12, identifier: "SCALE_Z", icon: "0", name: "Z Scale", description: "", kind: "item" },
    ]),
    ("transform_items", &[
        EnumItem { value: 0, identifier: "LOCATION", icon: "0", name: "Location", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "ROTATION", icon: "0", name: "Rotation", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "SCALE", icon: "0", name: "Scale", description: "", kind: "item" },
    ]),
    ("type_items", &[
        EnumItem { value: 0, identifier: "VECTOR", icon: "0", name: "Vector", description: "Vector data type, affects position", kind: "item" },
        EnumItem { value: 1, identifier: "QUATERNION", icon: "0", name: "Quaternion", description: "Quaternion data type, affects rotation", kind: "item" },
        EnumItem { value: 2, identifier: "FLOAT4X4", icon: "0", name: "4x4 Matrix", description: "4x4 Matrix data type, affects transform", kind: "item" },
    ]),
    ("up_items", &[
        EnumItem { value: 0, identifier: "UP_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "UP_Y", icon: "0", name: "Y", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "UP_Z", icon: "0", name: "Z", description: "", kind: "item" },
    ]),
    ("volume_items", &[
        EnumItem { value: 0, identifier: "VOLUME_XZX", icon: "0", name: "XZ", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "VOLUME_X", icon: "0", name: "X", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "VOLUME_Z", icon: "0", name: "Z", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "NO_VOLUME", icon: "0", name: "None", description: "", kind: "item" },
    ]),
];
