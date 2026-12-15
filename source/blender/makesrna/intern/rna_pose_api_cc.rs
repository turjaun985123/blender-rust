//! RNA functions added to Pose and PoseBone.
//!
//! Function/parameter metadata is tabulated below; envelope evaluation,
//! B-Bone segment lookup, pose apply/blend and backup lifecycle are
//! implemented over a local model.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_pose_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 375;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: action evaluation, depsgraph tagging and notifier delivery are host effects; envelope/B-Bone/blend/backup logic runs over local bone and channel structs instead of live armature data";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA/RNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable(false)", "never_null",
    /// "function_output", "lib_overridable_define".
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// All RNA structs defined by this file, in source order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Pose",
        base: None,
        label: "",
        description: "",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
        ],
        functions: &[
            FuncDef {
                identifier: "apply_pose_from_action",
                call: "rna_Pose_apply_pose_from_action",
                description: "Apply the given action to this pose by evaluating it at a specific time. Only updates the pose of selected bones, or all bones if none are selected.",
                flags: &["use_self_id", "use_context", "no_self"],
                params: &[
                    PropDef {
                        identifier: "action",
                        kind: "pointer",
                        label: "Action",
                        description: "The Action containing the pose",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Action",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "evaluation_time",
                        kind: "float",
                        label: "Evaluation Time",
                        description: "Time at which the given action is evaluated to obtain the pose",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "blend_pose_from_action",
                call: "rna_Pose_blend_pose_from_action",
                description: "Blend the given action into this pose by evaluating it at a specific time. Only updates the pose of selected bones, or all bones if none are selected.",
                flags: &["use_self_id", "use_context", "no_self"],
                params: &[
                    PropDef {
                        identifier: "action",
                        kind: "pointer",
                        label: "Action",
                        description: "The Action containing the pose",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Action",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "blend_factor",
                        kind: "float",
                        label: "Blend Factor",
                        description: "How much the given Action affects the final pose",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: Some((0.0, 1.0)),
                        range_raw: "0.0f, 1.0f",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "1.0f",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "evaluation_time",
                        kind: "float",
                        label: "Evaluation Time",
                        description: "Time at which the given action is evaluated to obtain the pose",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "backup_create",
                call: "rna_Pose_backup_create",
                description: "Create a backup of the current pose. Only those bones that are animated in the Action are backed up. The object owns the backup, and each object can have only one backup at a time. When you no longer need it, it must be freed use ``backup_clear()``.",
                flags: &["use_self_id", "no_self"],
                params: &[
                    PropDef {
                        identifier: "action",
                        kind: "pointer",
                        label: "Action",
                        description: "An Action with animation data for the bones. Only the animated bones will be included in the backup.",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Action",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "backup_restore",
                call: "rna_Pose_backup_restore",
                description: "Restore the previously made pose backup. This can be called multiple times. See ``Pose.backup_create()`` for more info.",
                flags: &["use_self_id", "use_context", "no_self"],
                params: &[
                    PropDef {
                        identifier: "success",
                        kind: "bool",
                        label: "",
                        description: "``True`` when the backup was restored, ``False`` if there was no backup to restore",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_return"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "backup_clear",
                call: "rna_Pose_backup_clear",
                description: "Free a previously made pose backup. See ``Pose.backup_create()`` for more info.",
                flags: &["use_self_id", "no_self"],
                params: &[
                ],
            },
        ],
    },
    StructDef {
        name: "PoseBone",
        base: None,
        label: "",
        description: "",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
        ],
        functions: &[
            FuncDef {
                identifier: "evaluate_envelope",
                call: "rna_PoseBone_do_envelope",
                description: "Calculate bone envelope at given point",
                flags: &["use_self_id"],
                params: &[
                    PropDef {
                        identifier: "point",
                        kind: "float_array",
                        label: "Point",
                        description: "Position in 3d space to evaluate",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ_LENGTH",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "factor",
                        kind: "float",
                        label: "Factor",
                        description: "Envelope factor",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_return"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "bbone_segment_index",
                call: "rna_PoseBone_bbone_segment_index",
                description: "Retrieve the index and blend factor of the B-Bone segments based on vertex position",
                flags: &["use_reports", "use_self_id"],
                params: &[
                    PropDef {
                        identifier: "point",
                        kind: "float_array",
                        label: "Point",
                        description: "Vertex position in armature pose space",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ_LENGTH",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "index",
                        kind: "int",
                        label: "",
                        description: "The index of the first segment joint affecting the point",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "blend_next",
                        kind: "float",
                        label: "",
                        description: "The blend factor between the given and the following joint",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "bbone_segment_matrix",
                call: "rna_PoseBone_bbone_segment_matrix",
                description: "Retrieve the matrix of the joint between B-Bone segments if available",
                flags: &["use_reports", "use_self_id"],
                params: &[
                    PropDef {
                        identifier: "matrix_return",
                        kind: "float_array",
                        label: "",
                        description: "The resulting matrix in bone local space",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_MATRIX",
                        array_dims: "{4, 4}",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "index",
                        kind: "int",
                        label: "",
                        description: "Index of the segment endpoint",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "0, INT_MAX",
                        soft_range: Some((0.0, 10000.0)),
                        soft_range_raw: "0, 10000",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "rest",
                        kind: "bool",
                        label: "",
                        description: "Return the rest pose matrix",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "compute_bbone_handles",
                call: "rna_PoseBone_compute_bbone_handles",
                description: "Retrieve the vectors and rolls coming from B-Bone custom handles",
                flags: &["use_reports", "use_self_id"],
                params: &[
                    PropDef {
                        identifier: "handle1",
                        kind: "float_array",
                        label: "",
                        description: "The direction vector of the start handle in bone local space",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "roll1",
                        kind: "float",
                        label: "",
                        description: "Roll of the start handle",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "handle2",
                        kind: "float_array",
                        label: "",
                        description: "The direction vector of the end handle in bone local space",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "roll2",
                        kind: "float",
                        label: "",
                        description: "Roll of the end handle",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "rest",
                        kind: "bool",
                        label: "",
                        description: "Return the rest pose state",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "ease",
                        kind: "bool",
                        label: "",
                        description: "Apply scale from ease values",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "offsets",
                        kind: "bool",
                        label: "",
                        description: "Apply roll and curve offsets from bone properties",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
];

// ---------------------------------------------------------------------------
// Local stand-in model for the Pose / PoseBone RNA functions.
// Action evaluation, depsgraph tagging and notifiers are host effects;
// envelope math, B-Bone segment lookup, pose blending and the backup
// lifecycle are implemented here over local bone/channel structs.
// ---------------------------------------------------------------------------

/// `BONE_MULT_VG_ENV` (DNA_armature_types.h): envelope radii and falloff
/// are scaled by the bone weight.
pub const BONE_MULT_VG_ENV: i32 = 1 << 11;

/// Stand-in for the DNA `Bone` fields these functions read.
#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    pub name: String,
    pub flag: i32,
    pub weight: f32,
    pub rad_head: f32,
    pub rad_tail: f32,
    /// Envelope falloff distance (`dist`).
    pub dist: f32,
    /// B-Bone segment count; 1 means not a B-Bone.
    pub segments: i32,
}

impl Default for Bone {
    fn default() -> Self {
        Self {
            name: String::new(),
            flag: 0,
            weight: 1.0,
            rad_head: 0.1,
            rad_tail: 0.1,
            dist: 0.0,
            segments: 1,
        }
    }
}

/// One pose channel transform (location / quaternion / scale).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChannelTransform {
    pub location: [f32; 3],
    /// Quaternion in (w, x, y, z) order, as in DNA `quat`.
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
}

impl Default for ChannelTransform {
    fn default() -> Self {
        Self { location: [0.0; 3], rotation: [1.0, 0.0, 0.0, 0.0], scale: [1.0; 3] }
    }
}

impl ChannelTransform {
    /// Blend towards `other` by `factor` (0 = keep, 1 = take other).
    pub fn blended(&self, other: &ChannelTransform, factor: f32) -> ChannelTransform {
        let lerp3 = |a: [f32; 3], b: [f32; 3]| {
            [
                a[0] + (b[0] - a[0]) * factor,
                a[1] + (b[1] - a[1]) * factor,
                a[2] + (b[2] - a[2]) * factor,
            ]
        };
        // Normalized lerp with hemisphere fix, adequate for pose blending.
        let sign = if self.rotation.iter().zip(other.rotation).map(|(a, b)| a * b).sum::<f32>() < 0.0 {
            -1.0
        } else {
            1.0
        };
        let mut rotation = [0.0; 4];
        for i in 0..4 {
            rotation[i] = self.rotation[i] + (sign * other.rotation[i] - self.rotation[i]) * factor;
        }
        let len = rotation.iter().map(|v| v * v).sum::<f32>().sqrt();
        if len > 0.0 {
            for v in &mut rotation {
                *v /= len;
            }
        }
        ChannelTransform {
            location: lerp3(self.location, other.location),
            rotation,
            scale: lerp3(self.scale, other.scale),
        }
    }
}

/// Stand-in for a DNA `bPoseChannel`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PoseChannel {
    pub name: String,
    pub transform: ChannelTransform,
    pub pose_head: [f32; 3],
    pub pose_tail: [f32; 3],
    pub selected: bool,
    /// B-Bone segment count the runtime data was built for; a mismatch
    /// with the bone means stale segment data.
    pub runtime_bbone_segments: i32,
    /// Segment joint matrices (column-major 4x4), `segments + 1` entries.
    pub bbone_rest_mats: Vec<[f32; 16]>,
    pub bbone_pose_mats: Vec<[f32; 16]>,
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Envelope falloff: full weight inside the radius, quadratic decay to
/// zero at radius + falloff distance.
fn bone_envelope_falloff(distance_squared: f32, closest_radius: f32, falloff_distance: f32) -> f32 {
    if distance_squared < closest_radius * closest_radius {
        return 1.0;
    }
    if falloff_distance == 0.0
        || distance_squared >= (closest_radius + falloff_distance).powi(2)
    {
        return 0.0;
    }
    let dist_envelope = distance_squared.sqrt() - closest_radius;
    1.0 - (dist_envelope * dist_envelope) / (falloff_distance * falloff_distance)
}

/// `distfactor_to_bone`: envelope factor of a point around the
/// head-tail segment with interpolated radius.
pub fn distfactor_to_bone(
    position: [f32; 3],
    head: [f32; 3],
    tail: [f32; 3],
    radius_head: f32,
    radius_tail: f32,
    falloff_distance: f32,
) -> f32 {
    let axis = sub(tail, head);
    let bone_length = dot(axis, axis).sqrt();
    let bone_axis = if bone_length > 0.0 {
        [axis[0] / bone_length, axis[1] / bone_length, axis[2] / bone_length]
    } else {
        [0.0; 3]
    };
    let height = dot(sub(position, head), bone_axis);
    if height < 0.0 {
        let d = sub(position, head);
        return bone_envelope_falloff(dot(d, d), radius_head, falloff_distance);
    }
    if height > bone_length {
        let d = sub(tail, position);
        return bone_envelope_falloff(dot(d, d), radius_tail, falloff_distance);
    }
    let d = sub(position, head);
    let distance_squared = dot(d, d) - height * height;
    let closest_radius = if bone_length != 0.0 {
        radius_head + (radius_tail - radius_head) * (height / bone_length)
    } else {
        radius_head
    };
    bone_envelope_falloff(distance_squared, closest_radius, falloff_distance)
}

/// `rna_PoseBone_do_envelope` (`evaluate_envelope`): radii and falloff
/// scale by the bone weight only when `BONE_MULT_VG_ENV` is set.
pub fn evaluate_envelope(bone: &Bone, channel: &PoseChannel, point: [f32; 3]) -> f32 {
    let scale = if bone.flag & BONE_MULT_VG_ENV == BONE_MULT_VG_ENV { bone.weight } else { 1.0 };
    distfactor_to_bone(
        point,
        channel.pose_head,
        channel.pose_tail,
        bone.rad_head * scale,
        bone.rad_tail * scale,
        bone.dist * scale,
    )
}

/// Errors reported through `ReportList` by the B-Bone functions.
#[derive(Debug, Clone, PartialEq)]
pub enum BboneError {
    NotABbone(String),
    StaleSegmentData(String),
    InvalidIndex(i32, String),
}

impl BboneError {
    pub fn message(&self) -> String {
        match self {
            BboneError::NotABbone(name) => format!("Bone '{name}' is not a B-Bone!"),
            BboneError::StaleSegmentData(name) => format!(
                "Bone '{name}' has out of date B-Bone segment data - depsgraph update required!"
            ),
            BboneError::InvalidIndex(index, name) => {
                format!("Invalid index {index} for B-Bone segments of '{name}'!")
            }
        }
    }
}

fn check_bbone(bone: Option<&Bone>, channel: &PoseChannel, need_fresh: bool) -> Result<(), BboneError> {
    match bone {
        None => Err(BboneError::NotABbone(channel.name.clone())),
        Some(bone) if bone.segments <= 1 => Err(BboneError::NotABbone(channel.name.clone())),
        Some(bone) if need_fresh && channel.runtime_bbone_segments != bone.segments => {
            Err(BboneError::StaleSegmentData(channel.name.clone()))
        }
        Some(_) => Ok(()),
    }
}

fn mat_translation(mat: &[f32; 16]) -> [f32; 3] {
    [mat[12], mat[13], mat[14]]
}

/// `rna_PoseBone_bbone_segment_index`: find the segment joint pair the
/// point projects onto, returning (first joint index, blend to next).
/// Joint positions come from the pose segment matrices.
pub fn bbone_segment_index(
    bone: Option<&Bone>,
    channel: &PoseChannel,
    point: [f32; 3],
) -> Result<(i32, f32), BboneError> {
    check_bbone(bone, channel, true)?;
    let joints: Vec<[f32; 3]> = channel.bbone_pose_mats.iter().map(mat_translation).collect();
    if joints.len() < 2 {
        return Ok((0, 0.0));
    }
    let mut best = (0i32, 0.0f32, f32::INFINITY);
    for i in 0..joints.len() - 1 {
        let a = joints[i];
        let ab = sub(joints[i + 1], a);
        let len2 = dot(ab, ab);
        let t = if len2 > 0.0 { (dot(sub(point, a), ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
        let closest = [a[0] + ab[0] * t, a[1] + ab[1] * t, a[2] + ab[2] * t];
        let d = sub(point, closest);
        let dist2 = dot(d, d);
        if dist2 < best.2 {
            best = (i as i32, t, dist2);
        }
    }
    Ok((best.0, best.1))
}

/// `rna_PoseBone_bbone_segment_matrix`: joint matrix by index, rest or
/// pose. Indices run 0..=segments.
pub fn bbone_segment_matrix(
    bone: Option<&Bone>,
    channel: &PoseChannel,
    index: i32,
    rest: bool,
) -> Result<[f32; 16], BboneError> {
    check_bbone(bone, channel, true)?;
    if index < 0 || index > channel.runtime_bbone_segments {
        return Err(BboneError::InvalidIndex(index, channel.name.clone()));
    }
    let mats = if rest { &channel.bbone_rest_mats } else { &channel.bbone_pose_mats };
    Ok(mats.get(index as usize).copied().unwrap_or([0.0; 16]))
}

/// Custom B-Bone handle inputs for `compute_bbone_handles`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BboneHandles {
    /// Direction of the start handle in bone local space, before ease.
    pub handle1: [f32; 3],
    pub roll1: f32,
    pub handle2: [f32; 3],
    pub roll2: f32,
    /// Ease-in/out scale factors applied when `ease` is requested.
    pub ease1: f32,
    pub ease2: f32,
    /// Roll/curve offsets applied when `offsets` is requested.
    pub roll_offset1: f32,
    pub roll_offset2: f32,
}

/// `rna_PoseBone_compute_bbone_handles`: upstream passes
/// `ease || offsets` as the ease switch and `offsets` separately; the
/// spline parameter gathering is the host's, the adjustment is here.
pub fn compute_bbone_handles(
    bone: Option<&Bone>,
    channel: &PoseChannel,
    handles: &BboneHandles,
    ease: bool,
    offsets: bool,
) -> Result<BboneHandles, BboneError> {
    check_bbone(bone, channel, false)?;
    let mut out = *handles;
    if ease || offsets {
        for v in &mut out.handle1 {
            *v *= handles.ease1;
        }
        for v in &mut out.handle2 {
            *v *= handles.ease2;
        }
    }
    if offsets {
        out.roll1 += handles.roll_offset1;
        out.roll2 += handles.roll_offset2;
    }
    Ok(out)
}

/// A pose action evaluated at one time: channel transforms by bone name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PoseAction {
    pub slot_count: usize,
    pub channels: Vec<(String, ChannelTransform)>,
}

/// Stand-in pose owner (the object holding the pose).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PoseOwner {
    pub channels: Vec<PoseChannel>,
    backup: Option<Vec<(String, ChannelTransform)>>,
    /// Recorded host effects, in order.
    pub events: Vec<String>,
}

impl PoseOwner {
    fn apply_action(&mut self, action: &PoseAction, blend_factor: f32) {
        let any_selected = self.channels.iter().any(|c| c.selected);
        for channel in &mut self.channels {
            if any_selected && !channel.selected {
                continue;
            }
            if let Some((_, transform)) = action.channels.iter().find(|(name, _)| *name == channel.name) {
                channel.transform = channel.transform.blended(transform, blend_factor);
            }
        }
        // Geometry only: tagging animation would overwrite the pose.
        self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)".to_string());
        self.events.push("WM_event_add_notifier(NC_OBJECT|ND_POSE)".to_string());
    }

    /// `rna_Pose_apply_pose_from_action`: full-strength application.
    pub fn apply_pose_from_action(&mut self, action: &PoseAction, _evaluation_time: f32) {
        self.apply_action(action, 1.0);
    }

    /// `rna_Pose_blend_pose_from_action`.
    pub fn blend_pose_from_action(
        &mut self,
        action: &PoseAction,
        blend_factor: f32,
        _evaluation_time: f32,
    ) {
        self.apply_action(action, blend_factor);
    }

    /// `rna_Pose_backup_create`: only bones animated in the action are
    /// backed up; an action without slots backs up nothing. One backup
    /// per object, replacing any previous one.
    pub fn backup_create(&mut self, action: &PoseAction) {
        if action.slot_count == 0 {
            return;
        }
        self.backup = Some(
            self.channels
                .iter()
                .filter(|c| action.channels.iter().any(|(name, _)| *name == c.name))
                .map(|c| (c.name.clone(), c.transform))
                .collect(),
        );
    }

    /// `rna_Pose_backup_restore`: false when there is no backup. The
    /// backup is kept, so restore can be called repeatedly.
    pub fn backup_restore(&mut self) -> bool {
        let Some(backup) = self.backup.clone() else {
            return false;
        };
        for channel in &mut self.channels {
            if let Some((_, transform)) = backup.iter().find(|(name, _)| *name == channel.name) {
                channel.transform = *transform;
            }
        }
        self.events.push("DEG_id_tag_update(ID_RECALC_GEOMETRY)".to_string());
        self.events.push("WM_event_add_notifier(NC_OBJECT|ND_POSE)".to_string());
        true
    }

    /// `rna_Pose_backup_clear`.
    pub fn backup_clear(&mut self) {
        self.backup = None;
    }

    pub fn has_backup(&self) -> bool {
        self.backup.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn channel(name: &str) -> PoseChannel {
        PoseChannel { name: name.to_string(), ..Default::default() }
    }

    #[test]
    fn function_definitions() {
        let pose = struct_def("Pose").unwrap();
        let names: Vec<&str> = pose.functions.iter().map(|f| f.identifier).collect();
        assert_eq!(
            names,
            ["apply_pose_from_action", "blend_pose_from_action", "backup_create", "backup_restore", "backup_clear"]
        );
        let blend = &pose.functions[1];
        let factor = blend.params.iter().find(|p| p.identifier == "blend_factor").unwrap();
        assert_eq!(factor.default_raw, "1.0f");
        assert_eq!(factor.range, Some((0.0, 1.0)));
        let bone = struct_def("PoseBone").unwrap();
        assert_eq!(bone.functions.len(), 4);
        assert_eq!(bone.functions[0].identifier, "evaluate_envelope");
    }

    #[test]
    fn envelope_inside_falloff_and_outside() {
        let bone = Bone { rad_head: 0.5, rad_tail: 0.5, dist: 1.0, ..Default::default() };
        let mut chan = channel("Bone");
        chan.pose_head = [0.0, 0.0, 0.0];
        chan.pose_tail = [0.0, 2.0, 0.0];
        assert_eq!(evaluate_envelope(&bone, &chan, [0.0, 1.0, 0.0]), 1.0);
        // 0.5 beyond the radius over a 1.0 falloff: 1 - 0.25 = 0.75.
        assert!((evaluate_envelope(&bone, &chan, [1.0, 1.0, 0.0]) - 0.75).abs() < 1e-6);
        assert_eq!(evaluate_envelope(&bone, &chan, [2.0, 1.0, 0.0]), 0.0);
        // Weight scaling only with the flag.
        let weighted = Bone { flag: BONE_MULT_VG_ENV, weight: 2.0, ..bone.clone() };
        assert_eq!(evaluate_envelope(&weighted, &chan, [0.9, 1.0, 0.0]), 1.0);
        let unweighted = Bone { weight: 2.0, ..bone };
        assert!(evaluate_envelope(&unweighted, &chan, [0.9, 1.0, 0.0]) < 1.0);
    }

    #[test]
    fn bbone_errors_and_lookup() {
        let mut chan = channel("Spine");
        chan.runtime_bbone_segments = 2;
        let joint = |y: f32| {
            let mut m = [0.0; 16];
            m[0] = 1.0;
            m[5] = 1.0;
            m[10] = 1.0;
            m[15] = 1.0;
            m[13] = y;
            m
        };
        chan.bbone_pose_mats = vec![joint(0.0), joint(1.0), joint(2.0)];
        chan.bbone_rest_mats = chan.bbone_pose_mats.clone();
        let bone = Bone { segments: 2, ..Default::default() };
        assert_eq!(bbone_segment_index(Some(&bone), &chan, [0.0, 1.25, 0.0]).unwrap(), (1, 0.25));
        assert_eq!(bbone_segment_matrix(Some(&bone), &chan, 2, false).unwrap()[13], 2.0);
        assert!(matches!(
            bbone_segment_matrix(Some(&bone), &chan, 3, false),
            Err(BboneError::InvalidIndex(3, _))
        ));
        let plain = Bone { segments: 1, ..Default::default() };
        assert!(matches!(
            bbone_segment_index(Some(&plain), &chan, [0.0; 3]),
            Err(BboneError::NotABbone(_))
        ));
        let stale = Bone { segments: 3, ..Default::default() };
        assert!(matches!(
            bbone_segment_index(Some(&stale), &chan, [0.0; 3]),
            Err(BboneError::StaleSegmentData(_))
        ));
    }

    #[test]
    fn apply_blend_and_backup() {
        let mut owner = PoseOwner { channels: vec![channel("A"), channel("B")], ..Default::default() };
        owner.channels[0].selected = true;
        let target = ChannelTransform { location: [2.0, 0.0, 0.0], ..Default::default() };
        let action = PoseAction {
            slot_count: 1,
            channels: vec![("A".to_string(), target), ("B".to_string(), target)],
        };
        owner.backup_create(&action);
        assert!(owner.has_backup());
        owner.blend_pose_from_action(&action, 0.5, 0.0);
        // Only the selected bone blends.
        assert_eq!(owner.channels[0].transform.location, [1.0, 0.0, 0.0]);
        assert_eq!(owner.channels[1].transform.location, [0.0, 0.0, 0.0]);
        assert!(owner.backup_restore());
        assert_eq!(owner.channels[0].transform.location, [0.0, 0.0, 0.0]);
        owner.apply_pose_from_action(&action, 0.0);
        assert_eq!(owner.channels[0].transform.location, [2.0, 0.0, 0.0]);
        owner.backup_clear();
        assert!(!owner.backup_restore());
        // Slotless action creates no backup.
        owner.backup_create(&PoseAction::default());
        assert!(!owner.has_backup());
    }
}
