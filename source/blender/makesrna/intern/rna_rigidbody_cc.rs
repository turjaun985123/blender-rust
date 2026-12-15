//! RNA definitions and accessors for rigid-body world, object and constraint.
//!
//! Property metadata and enum items are tabulated below; setters update
//! local DNA stand-ins and record the physics calls the host would make.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_rigidbody.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 1659;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: Bullet physics objects/shapes/constraints, point-cache resets, collection validation and depsgraph/notifier delivery are host effects recorded as events; DNA field updates, flag logic and convex-sweep decision logic are implemented locally";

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

/// Enum items from `rna_enum_rigidbody_object_type_items_data`.
pub const RNA_ENUM_RIGIDBODY_OBJECT_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "RBO_TYPE_ACTIVE", identifier: "ACTIVE", icon: "", name: "Active", description: "Object is directly controlled by simulation results" },
    EnumItem { value: Some(1), value_expr: "RBO_TYPE_PASSIVE", identifier: "PASSIVE", icon: "", name: "Passive", description: "Object is directly controlled by animation system" },
];

/// Enum items from `rna_enum_rigidbody_object_shape_items_data`.
pub const RNA_ENUM_RIGIDBODY_OBJECT_SHAPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "RB_SHAPE_BOX", identifier: "BOX", icon: "ICON_MESH_CUBE", name: "Box", description: "Box-like shapes (i.e. cubes), including planes (i.e. ground planes)" },
    EnumItem { value: Some(1), value_expr: "RB_SHAPE_SPHERE", identifier: "SPHERE", icon: "ICON_MESH_UVSPHERE", name: "Sphere", description: "" },
    EnumItem { value: Some(2), value_expr: "RB_SHAPE_CAPSULE", identifier: "CAPSULE", icon: "ICON_MESH_CAPSULE", name: "Capsule", description: "" },
    EnumItem { value: Some(3), value_expr: "RB_SHAPE_CYLINDER", identifier: "CYLINDER", icon: "ICON_MESH_CYLINDER", name: "Cylinder", description: "" },
    EnumItem { value: Some(4), value_expr: "RB_SHAPE_CONE", identifier: "CONE", icon: "ICON_MESH_CONE", name: "Cone", description: "" },
    EnumItem { value: Some(5), value_expr: "RB_SHAPE_CONVEXH", identifier: "CONVEX_HULL", icon: "ICON_MESH_ICOSPHERE", name: "Convex Hull", description: "A mesh-like surface encompassing (i.e. shrinkwrap over) all vertices (best results with fewer vertices)" },
    EnumItem { value: Some(6), value_expr: "RB_SHAPE_TRIMESH", identifier: "MESH", icon: "ICON_MESH_MONKEY", name: "Mesh", description: "Mesh consisting of triangles only, allowing for more detailed interactions than convex hulls" },
    EnumItem { value: Some(7), value_expr: "RB_SHAPE_COMPOUND", identifier: "COMPOUND", icon: "ICON_MESH_DATA", name: "Compound Parent", description: "Combines all of its direct rigid body children into one rigid object" },
];

/// Enum items from `rna_enum_rigidbody_constraint_type_items_data`.
pub const RNA_ENUM_RIGIDBODY_CONSTRAINT_TYPE_ITEMS_DATA: &[EnumItem] = &[
    EnumItem { value: Some(8), value_expr: "RBC_TYPE_FIXED", identifier: "FIXED", icon: "ICON_NONE", name: "Fixed", description: "Glue rigid bodies together" },
    EnumItem { value: Some(0), value_expr: "RBC_TYPE_POINT", identifier: "POINT", icon: "ICON_NONE", name: "Point", description: "Constrain rigid bodies to move around common pivot point" },
    EnumItem { value: Some(1), value_expr: "RBC_TYPE_HINGE", identifier: "HINGE", icon: "ICON_NONE", name: "Hinge", description: "Restrict rigid body rotation to one axis" },
    EnumItem { value: Some(3), value_expr: "RBC_TYPE_SLIDER", identifier: "SLIDER", icon: "ICON_NONE", name: "Slider", description: "Restrict rigid body translation to one axis" },
    EnumItem { value: Some(9), value_expr: "RBC_TYPE_PISTON", identifier: "PISTON", icon: "ICON_NONE", name: "Piston", description: "Restrict rigid body translation and rotation to one axis" },
    EnumItem { value: Some(5), value_expr: "RBC_TYPE_6DOF", identifier: "GENERIC", icon: "ICON_NONE", name: "Generic", description: "Restrict translation and rotation to specified axes" },
    EnumItem { value: Some(6), value_expr: "RBC_TYPE_6DOF_SPRING", identifier: "GENERIC_SPRING", icon: "ICON_NONE", name: "Generic Spring", description: "Restrict translation and rotation to specified axes with springs" },
    EnumItem { value: Some(11), value_expr: "RBC_TYPE_MOTOR", identifier: "MOTOR", icon: "ICON_NONE", name: "Motor", description: "Drive rigid body around or along an axis" },
];

/// Enum items from `rna_enum_rigidbody_constraint_spring_type_items`.
pub const RNA_ENUM_RIGIDBODY_CONSTRAINT_SPRING_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "RBC_SPRING_TYPE1", identifier: "SPRING1", icon: "ICON_NONE", name: "Blender 2.7", description: "Spring implementation used in Blender 2.7. Damping is capped at 1.0" },
    EnumItem { value: Some(1), value_expr: "RBC_SPRING_TYPE2", identifier: "SPRING2", icon: "ICON_NONE", name: "Blender 2.8", description: "New implementation available since 2.8" },
];

/// Enum items from `rigidbody_mesh_source_items`.
pub const RIGIDBODY_MESH_SOURCE_ITEMS: &[EnumItem] = &[
    EnumItem { value: Some(0), value_expr: "RBO_MESH_BASE", identifier: "BASE", icon: "", name: "Base", description: "Base mesh" },
    EnumItem { value: Some(1), value_expr: "RBO_MESH_DEFORM", identifier: "DEFORM", icon: "", name: "Deform", description: "Deformations (shape keys, deform modifiers)" },
    EnumItem { value: Some(2), value_expr: "RBO_MESH_FINAL", identifier: "FINAL", icon: "", name: "Final", description: "All modifiers" },
];

/// All RNA structs defined by this file, in source order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "RigidBodyWorld",
        base: None,
        label: "Rigid Body World",
        description: "Self-contained rigid body simulation environment and settings",
        sdna: "RigidBodyWorld",
        icon: "",
        refine_func: "",
        path_func: "rna_RigidBodyWorld_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "collection",
                kind: "pointer",
                label: "Collection",
                description: "Collection containing objects participating in this simulation",
                sdna: "group",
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
                flags: &["editable(true)", "id_self_check", "id_refcount", "overridable_library"],
                funcs: &[],
                update: "NC_SCENE, rna_RigidBodyWorld_objects_collection_update",
                enum_items: "",
                struct_type: "Collection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "constraints",
                kind: "pointer",
                label: "Constraints",
                description: "Collection containing rigid body constraint objects",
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
                flags: &["editable(true)", "id_self_check", "id_refcount", "overridable_library"],
                funcs: &[],
                update: "NC_SCENE, rna_RigidBodyWorld_constraints_collection_update",
                enum_items: "",
                struct_type: "Collection",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "enabled",
                kind: "bool",
                label: "Enabled",
                description: "Simulation will be evaluated",
                sdna: "flag",
                sdna_flag: "RBW_FLAG_MUTED",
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
                flags: &["sdna_negative"],
                funcs: &[],
                update: "NC_SCENE",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "time_scale",
                kind: "float",
                label: "Time Scale",
                description: "Change the speed of the simulation",
                sdna: "time_scale",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.0, 100.0)),
                range_raw: "0.0f, 100.0f",
                soft_range: Some((0.0, 10.0)),
                soft_range_raw: "0.0f, 10.0f",
                default_raw: "1.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_SCENE, rna_RigidBodyWorld_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "substeps_per_frame",
                kind: "int",
                label: "Substeps Per Frame",
                description: "Number of simulation steps taken per frame (higher values are more accurate but slower)",
                sdna: "substeps_per_frame",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "1, SHRT_MAX",
                soft_range: Some((1.0, 1000.0)),
                soft_range_raw: "1, 1000",
                default_raw: "10",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_SCENE, rna_RigidBodyWorld_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "solver_iterations",
                kind: "int",
                label: "Solver Iterations",
                description: "Number of constraint solver iterations made per simulation step (higher values are more accurate but slower)",
                sdna: "num_solver_iterations",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 1000.0)),
                range_raw: "1, 1000",
                soft_range: Some((10.0, 100.0)),
                soft_range_raw: "10, 100",
                default_raw: "10",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyWorld_num_solver_iterations_set"],
                update: "NC_SCENE, rna_RigidBodyWorld_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_split_impulse",
                kind: "bool",
                label: "Split Impulse",
                description: "Reduce extra velocity that can build up when objects collide (lowers simulation stability a little so use only when necessary)",
                sdna: "flag",
                sdna_flag: "RBW_FLAG_USE_SPLIT_IMPULSE",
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
                funcs: &["", "rna_RigidBodyWorld_split_impulse_set"],
                update: "NC_SCENE, rna_RigidBodyWorld_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "point_cache",
                kind: "pointer",
                label: "Point Cache",
                description: "",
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
                flags: &["never_null"],
                funcs: &["rna_RigidBodyWorld_PointCache_get"],
                update: "",
                enum_items: "",
                struct_type: "PointCache",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "effector_weights",
                kind: "pointer",
                label: "Effector Weights",
                description: "",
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
                flags: &["editable(false)", "overridable_library"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "EffectorWeights",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
            FuncDef {
                identifier: "convex_sweep_test",
                call: "rna_RigidBodyWorld_convex_sweep_test",
                description: "Sweep test convex rigidbody against the current rigidbody world",
                flags: &["use_reports"],
                params: &[
                    PropDef {
                        identifier: "object",
                        kind: "pointer",
                        label: "",
                        description: "Rigidbody object with a convex collision shape",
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
                        flags: &["never_null", "required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Object",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "start",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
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
                        identifier: "end",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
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
                        identifier: "object_location",
                        kind: "float_array",
                        label: "Location",
                        description: "The hit location of this sweep test",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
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
                        identifier: "hitpoint",
                        kind: "float_array",
                        label: "Hitpoint",
                        description: "The hit location of this sweep test",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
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
                        identifier: "normal",
                        kind: "float_array",
                        label: "Normal",
                        description: "The face normal at the sweep test hit location",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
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
                        identifier: "has_hit",
                        kind: "int",
                        label: "",
                        description: "If the function has found collision point, value is 1, otherwise 0",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: Some((0.0, 0.0)),
                        soft_range_raw: "0, 0",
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
        ],
    },
    StructDef {
        name: "RigidBodyObject",
        base: None,
        label: "Rigid Body Object",
        description: "Settings for object participating in Rigid Body Simulation",
        sdna: "RigidBodyOb",
        icon: "",
        refine_func: "",
        path_func: "rna_RigidBodyOb_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "Role of object in Rigid Body Simulations",
                sdna: "type",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_RigidBodyOb_type_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "rna_enum_rigidbody_object_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "mesh_source",
                kind: "enum",
                label: "Mesh Source",
                description: "Source of the mesh used to create collision shape",
                sdna: "mesh_source",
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
                flags: &["animatable(false)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_mesh_source_update",
                enum_items: "rigidbody_mesh_source_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "enabled",
                kind: "bool",
                label: "Enabled",
                description: "Rigid Body actively participates to the simulation",
                sdna: "flag",
                sdna_flag: "RBO_FLAG_DISABLED",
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
                flags: &["sdna_negative"],
                funcs: &["", "rna_RigidBodyOb_disabled_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "collision_shape",
                kind: "enum",
                label: "Collision Shape",
                description: "Collision Shape of object in Rigid Body Simulations",
                sdna: "shape",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_RigidBodyOb_shape_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_shape_update",
                enum_items: "rna_enum_rigidbody_object_shape_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "kinematic",
                kind: "bool",
                label: "Kinematic",
                description: "Allow rigid body to be controlled by the animation system",
                sdna: "flag",
                sdna_flag: "RBO_FLAG_KINEMATIC",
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
                funcs: &["", "rna_RigidBodyOb_kinematic_state_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_deform",
                kind: "bool",
                label: "Deforming",
                description: "Rigid body deforms during simulation",
                sdna: "flag",
                sdna_flag: "RBO_FLAG_USE_DEFORM",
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
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "mass",
                kind: "float",
                label: "Mass",
                description: "How much the object 'weighs' irrespective of gravity",
                sdna: "mass",
                sdna_flag: "",
                subtype: "PROP_MASS",
                array_dims: "",
                range: None,
                range_raw: "0.001f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_mass_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_deactivation",
                kind: "bool",
                label: "Enable Deactivation",
                description: "Enable deactivation of resting rigid bodies (increases performance and stability but can cause glitches)",
                sdna: "flag",
                sdna_flag: "RBO_FLAG_USE_DEACTIVATION",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "true",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_activation_state_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_start_deactivated",
                kind: "bool",
                label: "Start Deactivated",
                description: "Deactivate rigid body at the start of the simulation",
                sdna: "flag",
                sdna_flag: "RBO_FLAG_START_DEACTIVATED",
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
                flags: &["animatable(false)"],
                funcs: &[],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "deactivate_linear_velocity",
                kind: "float",
                label: "Linear Velocity Deactivation Threshold",
                description: "Linear Velocity below which simulation stops simulating object",
                sdna: "lin_sleep_thresh",
                sdna_flag: "",
                subtype: "PROP_UNIT_VELOCITY",
                array_dims: "",
                range: None,
                range_raw: "FLT_MIN, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.4f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_linear_sleepThresh_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "deactivate_angular_velocity",
                kind: "float",
                label: "Angular Velocity Deactivation Threshold",
                description: "Angular Velocity below which simulation stops simulating object",
                sdna: "ang_sleep_thresh",
                sdna_flag: "",
                subtype: "PROP_UNIT_VELOCITY",
                array_dims: "",
                range: None,
                range_raw: "FLT_MIN, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_angular_sleepThresh_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "linear_damping",
                kind: "float",
                label: "Linear Damping",
                description: "Amount of linear velocity that is lost over time",
                sdna: "lin_damping",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.04f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_linear_damping_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "angular_damping",
                kind: "float",
                label: "Angular Damping",
                description: "Amount of angular velocity that is lost over time",
                sdna: "ang_damping",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.1f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_angular_damping_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "friction",
                kind: "float",
                label: "Friction",
                description: "Resistance of object to movement",
                sdna: "friction",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "0.5f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_friction_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "restitution",
                kind: "float",
                label: "Bounciness",
                description: "Tendency of object to bounce after colliding with another (0 = stays still, 1 = perfectly elastic)",
                sdna: "restitution",
                sdna_flag: "",
                subtype: "PROP_FACTOR",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1.0)),
                soft_range_raw: "0.0f, 1.0f",
                default_raw: "0.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_restitution_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_margin",
                kind: "bool",
                label: "Collision Margin",
                description: "Use custom collision margin (some shapes will have a visible gap around them)",
                sdna: "flag",
                sdna_flag: "RBO_FLAG_USE_MARGIN",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "false",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_shape_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "collision_margin",
                kind: "float",
                label: "Collision Margin",
                description: "Threshold of distance near surface where collisions are still considered (best results when non-zero)",
                sdna: "margin",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: Some((0.0, 1.0)),
                range_raw: "0.0f, 1.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.04f",
                step: "0.01",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyOb_collision_margin_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_shape_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "collision_collections",
                kind: "bool_array",
                label: "Collision Collections",
                description: "Collision collections rigid body belongs to",
                sdna: "col_groups",
                sdna_flag: "1 << 0",
                subtype: "PROP_LAYER_MEMBER",
                array_dims: "20",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["sdna_bitset", "library_editable"],
                funcs: &["", "rna_RigidBodyOb_collision_collections_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
    StructDef {
        name: "RigidBodyConstraint",
        base: None,
        label: "Rigid Body Constraint",
        description: "Constraint influencing Objects inside Rigid Body Simulation",
        sdna: "RigidBodyCon",
        icon: "",
        refine_func: "",
        path_func: "rna_RigidBodyCon_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "type",
                kind: "enum",
                label: "Type",
                description: "Type of Rigid Body Constraint",
                sdna: "type",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_RigidBodyCon_type_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "rna_enum_rigidbody_constraint_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_type",
                kind: "enum",
                label: "Spring Type",
                description: "Which implementation of spring to use",
                sdna: "spring_type",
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
                flags: &["animatable(false)"],
                funcs: &["", "rna_RigidBodyCon_spring_type_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "rna_enum_rigidbody_constraint_spring_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "enabled",
                kind: "bool",
                label: "Enabled",
                description: "Enable this constraint",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_ENABLED",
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
                funcs: &["", "rna_RigidBodyCon_enabled_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "disable_collisions",
                kind: "bool",
                label: "Disable Collisions",
                description: "Disable collisions between constrained rigid bodies",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_DISABLE_COLLISIONS",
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
                funcs: &["", "rna_RigidBodyCon_disable_collisions_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "object1",
                kind: "pointer",
                label: "Object 1",
                description: "First Rigid Body Object to be constrained",
                sdna: "ob1",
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
                flags: &["editable(true)", "overridable_library"],
                funcs: &[],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "object2",
                kind: "pointer",
                label: "Object 2",
                description: "Second Rigid Body Object to be constrained",
                sdna: "ob2",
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
                flags: &["editable(true)", "overridable_library"],
                funcs: &[],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_breaking",
                kind: "bool",
                label: "Breakable",
                description: "Constraint can be broken if it receives an impulse above the threshold",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_BREAKING",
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
                funcs: &["", "rna_RigidBodyCon_use_breaking_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "breaking_threshold",
                kind: "float",
                label: "Breaking Threshold",
                description: "Impulse threshold that must be reached for the constraint to break",
                sdna: "breaking_threshold",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 1000.0)),
                soft_range_raw: "0.0f, 1000.0f",
                default_raw: "10.0f",
                step: "100.0",
                precision: "2",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_breaking_threshold_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_override_solver_iterations",
                kind: "bool",
                label: "Override Solver Iterations",
                description: "Override the number of solver iterations for this constraint",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS",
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
                funcs: &["", "rna_RigidBodyCon_override_solver_iterations_set"],
                update: "NC_OBJECT | ND_POINTCACHE, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "solver_iterations",
                kind: "int",
                label: "Solver Iterations",
                description: "Number of constraint solver iterations made per simulation step (higher values are more accurate but slower)",
                sdna: "num_solver_iterations",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 1000.0)),
                range_raw: "1, 1000",
                soft_range: Some((1.0, 100.0)),
                soft_range_raw: "1, 100",
                default_raw: "10",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_num_solver_iterations_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_limit_lin_x",
                kind: "bool",
                label: "X Axis",
                description: "Limit translation on X axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_LIMIT_LIN_X",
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
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_limit_lin_y",
                kind: "bool",
                label: "Y Axis",
                description: "Limit translation on Y axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_LIMIT_LIN_Y",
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
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_limit_lin_z",
                kind: "bool",
                label: "Z Axis",
                description: "Limit translation on Z axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_LIMIT_LIN_Z",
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
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_limit_ang_x",
                kind: "bool",
                label: "X Angle",
                description: "Limit rotation around X axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_LIMIT_ANG_X",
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
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_limit_ang_y",
                kind: "bool",
                label: "Y Angle",
                description: "Limit rotation around Y axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_LIMIT_ANG_Y",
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
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_limit_ang_z",
                kind: "bool",
                label: "Z Angle",
                description: "Limit rotation around Z axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_LIMIT_ANG_Z",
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
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_spring_x",
                kind: "bool",
                label: "X Spring",
                description: "Enable spring on X axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_SPRING_X",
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
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_spring_y",
                kind: "bool",
                label: "Y Spring",
                description: "Enable spring on Y axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_SPRING_Y",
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
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_spring_z",
                kind: "bool",
                label: "Z Spring",
                description: "Enable spring on Z axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_SPRING_Z",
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
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_spring_ang_x",
                kind: "bool",
                label: "X Angle Spring",
                description: "Enable spring on X rotational axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_SPRING_ANG_X",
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
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_spring_ang_y",
                kind: "bool",
                label: "Y Angle Spring",
                description: "Enable spring on Y rotational axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_SPRING_ANG_Y",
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
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_spring_ang_z",
                kind: "bool",
                label: "Z Angle Spring",
                description: "Enable spring on Z rotational axis",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_SPRING_ANG_Z",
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
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_motor_lin",
                kind: "bool",
                label: "Linear Motor",
                description: "Enable linear motor",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_MOTOR_LIN",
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
                funcs: &["", "rna_RigidBodyCon_use_motor_lin_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_motor_ang",
                kind: "bool",
                label: "Angular Motor",
                description: "Enable angular motor",
                sdna: "flag",
                sdna_flag: "RBC_FLAG_USE_MOTOR_ANG",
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
                funcs: &["", "rna_RigidBodyCon_use_motor_ang_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_lin_x_lower",
                kind: "float",
                label: "Lower X Limit",
                description: "Lower limit of X axis translation",
                sdna: "limit_lin_x_lower",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_lin_x_upper",
                kind: "float",
                label: "Upper X Limit",
                description: "Upper limit of X axis translation",
                sdna: "limit_lin_x_upper",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_lin_y_lower",
                kind: "float",
                label: "Lower Y Limit",
                description: "Lower limit of Y axis translation",
                sdna: "limit_lin_y_lower",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_lin_y_upper",
                kind: "float",
                label: "Upper Y Limit",
                description: "Upper limit of Y axis translation",
                sdna: "limit_lin_y_upper",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_lin_z_lower",
                kind: "float",
                label: "Lower Z Limit",
                description: "Lower limit of Z axis translation",
                sdna: "limit_lin_z_lower",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_lin_z_upper",
                kind: "float",
                label: "Upper Z Limit",
                description: "Upper limit of Z axis translation",
                sdna: "limit_lin_z_upper",
                sdna_flag: "",
                subtype: "PROP_UNIT_LENGTH",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "1.0f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_ang_x_lower",
                kind: "float",
                label: "Lower X Angle Limit",
                description: "Lower limit of X axis rotation",
                sdna: "limit_ang_x_lower",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI * 2, M_PI * 2",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-M_PI_4",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_ang_x_upper",
                kind: "float",
                label: "Upper X Angle Limit",
                description: "Upper limit of X axis rotation",
                sdna: "limit_ang_x_upper",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI * 2, M_PI * 2",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "M_PI_4",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_ang_y_lower",
                kind: "float",
                label: "Lower Y Angle Limit",
                description: "Lower limit of Y axis rotation",
                sdna: "limit_ang_y_lower",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI * 2, M_PI * 2",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-M_PI_4",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_ang_y_upper",
                kind: "float",
                label: "Upper Y Angle Limit",
                description: "Upper limit of Y axis rotation",
                sdna: "limit_ang_y_upper",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI * 2, M_PI * 2",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "M_PI_4",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_ang_z_lower",
                kind: "float",
                label: "Lower Z Angle Limit",
                description: "Lower limit of Z axis rotation",
                sdna: "limit_ang_z_lower",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI * 2, M_PI * 2",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "-M_PI_4",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "limit_ang_z_upper",
                kind: "float",
                label: "Upper Z Angle Limit",
                description: "Upper limit of Z axis rotation",
                sdna: "limit_ang_z_upper",
                sdna_flag: "",
                subtype: "PROP_ANGLE",
                array_dims: "",
                range: None,
                range_raw: "-M_PI * 2, M_PI * 2",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "M_PI_4",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "NC_OBJECT | ND_DRAW, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_stiffness_x",
                kind: "float",
                label: "X Axis Stiffness",
                description: "Stiffness on the X axis",
                sdna: "spring_stiffness_x",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "10.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_stiffness_x_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_stiffness_y",
                kind: "float",
                label: "Y Axis Stiffness",
                description: "Stiffness on the Y axis",
                sdna: "spring_stiffness_y",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "10.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_stiffness_y_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_stiffness_z",
                kind: "float",
                label: "Z Axis Stiffness",
                description: "Stiffness on the Z axis",
                sdna: "spring_stiffness_z",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "10.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_stiffness_z_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_stiffness_ang_x",
                kind: "float",
                label: "X Angle Stiffness",
                description: "Stiffness on the X rotational axis",
                sdna: "spring_stiffness_ang_x",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "10.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_stiffness_ang_x_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_stiffness_ang_y",
                kind: "float",
                label: "Y Angle Stiffness",
                description: "Stiffness on the Y rotational axis",
                sdna: "spring_stiffness_ang_y",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "10.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_stiffness_ang_y_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_stiffness_ang_z",
                kind: "float",
                label: "Z Angle Stiffness",
                description: "Stiffness on the Z rotational axis",
                sdna: "spring_stiffness_ang_z",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "10.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_stiffness_ang_z_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_damping_x",
                kind: "float",
                label: "Damping X",
                description: "Damping on the X axis",
                sdna: "spring_damping_x",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_damping_x_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_damping_y",
                kind: "float",
                label: "Damping Y",
                description: "Damping on the Y axis",
                sdna: "spring_damping_y",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_damping_y_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_damping_z",
                kind: "float",
                label: "Damping Z",
                description: "Damping on the Z axis",
                sdna: "spring_damping_z",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_damping_z_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_damping_ang_x",
                kind: "float",
                label: "Damping X Angle",
                description: "Damping on the X rotational axis",
                sdna: "spring_damping_ang_x",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_damping_ang_x_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_damping_ang_y",
                kind: "float",
                label: "Damping Y Angle",
                description: "Damping on the Y rotational axis",
                sdna: "spring_damping_ang_y",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_damping_ang_y_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "spring_damping_ang_z",
                kind: "float",
                label: "Damping Z Angle",
                description: "Damping on the Z rotational axis",
                sdna: "spring_damping_ang_z",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "0.5f",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_spring_damping_ang_z_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "motor_lin_target_velocity",
                kind: "float",
                label: "Target Velocity",
                description: "Target linear motor velocity",
                sdna: "motor_lin_target_velocity",
                sdna_flag: "",
                subtype: "PROP_UNIT_VELOCITY",
                array_dims: "",
                range: None,
                range_raw: "-FLT_MAX, FLT_MAX",
                soft_range: Some((-100.0, 100.0)),
                soft_range_raw: "-100.0f, 100.0f",
                default_raw: "1.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_motor_lin_target_velocity_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "motor_lin_max_impulse",
                kind: "float",
                label: "Max Impulse",
                description: "Maximum linear motor impulse",
                sdna: "motor_lin_max_impulse",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "1.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_motor_lin_max_impulse_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "motor_ang_target_velocity",
                kind: "float",
                label: "Target Velocity",
                description: "Target angular motor velocity",
                sdna: "motor_ang_target_velocity",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "-FLT_MAX, FLT_MAX",
                soft_range: Some((-100.0, 100.0)),
                soft_range_raw: "-100.0f, 100.0f",
                default_raw: "1.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_motor_ang_target_velocity_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "motor_ang_max_impulse",
                kind: "float",
                label: "Max Impulse",
                description: "Maximum angular motor impulse",
                sdna: "motor_ang_max_impulse",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "0.0f, FLT_MAX",
                soft_range: Some((0.0, 100.0)),
                soft_range_raw: "0.0f, 100.0f",
                default_raw: "1.0f",
                step: "1",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_RigidBodyCon_motor_ang_max_impulse_set"],
                update: "NC_OBJECT, rna_RigidBodyOb_reset",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[
        ],
    },
];

// ---------------------------------------------------------------------------
// Local stand-in model for RigidBodyWorld / RigidBodyObject /
// RigidBodyConstraint. Bullet physics objects are host state: setters
// update the DNA fields here and record the Bullet calls upstream would
// make when a physics object/shape/constraint exists. Cache resets and
// collection validation are recorded as events.
// ---------------------------------------------------------------------------

/// World flags (DNA_rigidbody_types.h).
pub const RBW_FLAG_MUTED: i32 = 1 << 0;
pub const RBW_FLAG_USE_SPLIT_IMPULSE: i32 = 1 << 2;
/// Object types.
pub const RBO_TYPE_ACTIVE: i32 = 0;
pub const RBO_TYPE_PASSIVE: i32 = 1;
/// Object flags.
pub const RBO_FLAG_KINEMATIC: i32 = 1 << 0;
pub const RBO_FLAG_NEEDS_VALIDATE: i32 = 1 << 1;
pub const RBO_FLAG_NEEDS_RESHAPE: i32 = 1 << 2;
pub const RBO_FLAG_USE_DEACTIVATION: i32 = 1 << 3;
pub const RBO_FLAG_START_DEACTIVATED: i32 = 1 << 4;
pub const RBO_FLAG_DISABLED: i32 = 1 << 5;
pub const RBO_FLAG_USE_MARGIN: i32 = 1 << 6;
/// Collision shapes.
pub const RB_SHAPE_BOX: i32 = 0;
pub const RB_SHAPE_SPHERE: i32 = 1;
pub const RB_SHAPE_CAPSULE: i32 = 2;
pub const RB_SHAPE_CYLINDER: i32 = 3;
pub const RB_SHAPE_CONE: i32 = 4;
pub const RB_SHAPE_CONVEXH: i32 = 5;
pub const RB_SHAPE_TRIMESH: i32 = 6;
pub const RB_SHAPE_COMPOUND: i32 = 7;
/// Mesh sources.
pub const RBO_MESH_BASE: i32 = 0;
pub const RBO_MESH_DEFORM: i32 = 1;
pub const RBO_MESH_FINAL: i32 = 2;
/// Constraint types.
pub const RBC_TYPE_POINT: i32 = 0;
pub const RBC_TYPE_HINGE: i32 = 1;
pub const RBC_TYPE_SLIDER: i32 = 3;
pub const RBC_TYPE_6DOF: i32 = 5;
pub const RBC_TYPE_6DOF_SPRING: i32 = 6;
pub const RBC_TYPE_FIXED: i32 = 8;
pub const RBC_TYPE_PISTON: i32 = 9;
pub const RBC_TYPE_MOTOR: i32 = 11;
/// Spring implementations.
pub const RBC_SPRING_TYPE1: i32 = 0;
pub const RBC_SPRING_TYPE2: i32 = 1;
/// Constraint flags.
pub const RBC_FLAG_ENABLED: i32 = 1 << 0;
pub const RBC_FLAG_NEEDS_VALIDATE: i32 = 1 << 1;
pub const RBC_FLAG_DISABLE_COLLISIONS: i32 = 1 << 2;
pub const RBC_FLAG_USE_BREAKING: i32 = 1 << 3;
pub const RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS: i32 = 1 << 4;
pub const RBC_FLAG_USE_SPRING_X: i32 = 1 << 11;
pub const RBC_FLAG_USE_SPRING_Y: i32 = 1 << 12;
pub const RBC_FLAG_USE_SPRING_Z: i32 = 1 << 13;
pub const RBC_FLAG_USE_MOTOR_LIN: i32 = 1 << 14;
pub const RBC_FLAG_USE_MOTOR_ANG: i32 = 1 << 15;
pub const RBC_FLAG_USE_SPRING_ANG_X: i32 = 1 << 16;
pub const RBC_FLAG_USE_SPRING_ANG_Y: i32 = 1 << 17;
pub const RBC_FLAG_USE_SPRING_ANG_Z: i32 = 1 << 18;
/// Bullet limit axis indices (`RB_LIMIT_*`).
pub const RB_LIMIT_LIN_X: i32 = 0;
pub const RB_LIMIT_LIN_Y: i32 = 1;
pub const RB_LIMIT_LIN_Z: i32 = 2;
pub const RB_LIMIT_ANG_X: i32 = 3;
pub const RB_LIMIT_ANG_Y: i32 = 4;
pub const RB_LIMIT_ANG_Z: i32 = 5;

fn set_flag(flag: &mut i32, value: bool, bit: i32) {
    if value {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

/// Stand-in for DNA `RigidBodyWorld`.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyWorld {
    pub flag: i32,
    pub num_solver_iterations: i32,
    pub collection: Option<String>,
    pub constraints_collection: Option<String>,
    /// Whether the Bullet dynamics world exists yet.
    pub has_physics_world: bool,
    pub has_pointcache: bool,
    pub events: Vec<String>,
}

impl Default for RigidBodyWorld {
    fn default() -> Self {
        Self {
            flag: 0,
            num_solver_iterations: 10,
            collection: None,
            constraints_collection: None,
            has_physics_world: false,
            has_pointcache: true,
            events: Vec::new(),
        }
    }
}

impl RigidBodyWorld {
    /// `rna_RigidBodyWorld_path`.
    pub fn path() -> &'static str {
        "rigidbody_world"
    }

    /// `rna_RigidBodyWorld_reset`.
    pub fn reset(&mut self) {
        self.events.push("BKE_rigidbody_cache_reset".to_string());
    }

    /// `rna_RigidBodyWorld_num_solver_iterations_set`.
    pub fn set_num_solver_iterations(&mut self, value: i32) {
        self.num_solver_iterations = value;
        if self.has_physics_world {
            self.events.push(format!("RB_dworld_set_solver_iterations({value})"));
        }
    }

    /// `rna_RigidBodyWorld_split_impulse_set`.
    pub fn set_split_impulse(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBW_FLAG_USE_SPLIT_IMPULSE);
        if self.has_physics_world {
            self.events.push(format!("RB_dworld_set_split_impulse({value})"));
        }
    }
    pub fn split_impulse(&self) -> bool {
        self.flag & RBW_FLAG_USE_SPLIT_IMPULSE != 0
    }

    /// Collection update callbacks: validate membership, then reset.
    pub fn objects_collection_update(&mut self) {
        self.events.push("BKE_rigidbody_objects_collection_validate".to_string());
        self.reset();
    }
    pub fn constraints_collection_update(&mut self) {
        self.events.push("BKE_rigidbody_constraints_collection_validate".to_string());
        self.reset();
    }

    /// `rna_RigidBodyWorld_PointCache_get`.
    pub fn has_pointcache(&self) -> bool {
        self.has_pointcache
    }
}

/// Stand-in for DNA `RigidBodyOb`.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyObject {
    pub object_type: i32,
    pub shape: i32,
    pub mesh_source: i32,
    pub flag: i32,
    pub mass: f32,
    pub friction: f32,
    pub restitution: f32,
    pub margin: f32,
    pub col_groups: i32,
    pub lin_sleep_thresh: f32,
    pub ang_sleep_thresh: f32,
    pub lin_damping: f32,
    pub ang_damping: f32,
    /// Whether Bullet body/shape exist for this object.
    pub has_physics_object: bool,
    pub has_physics_shape: bool,
    pub events: Vec<String>,
}

impl Default for RigidBodyObject {
    fn default() -> Self {
        Self {
            object_type: RBO_TYPE_ACTIVE,
            shape: RB_SHAPE_BOX,
            mesh_source: RBO_MESH_FINAL,
            flag: 0,
            mass: 1.0,
            friction: 0.5,
            restitution: 0.0,
            margin: 0.04,
            col_groups: 1,
            lin_sleep_thresh: 0.4,
            ang_sleep_thresh: 0.5,
            lin_damping: 0.04,
            ang_damping: 0.1,
            has_physics_object: false,
            has_physics_shape: false,
            events: Vec::new(),
        }
    }
}

impl RigidBodyObject {
    /// `rna_RigidBodyOb_path`.
    pub fn path() -> &'static str {
        "rigid_body"
    }

    fn effective_mass(&self) -> f32 {
        // RBO_GET_MASS: passive/disabled bodies report zero mass to Bullet.
        if self.object_type == RBO_TYPE_PASSIVE || self.flag & RBO_FLAG_DISABLED != 0 {
            0.0
        } else {
            self.mass
        }
    }

    /// `rna_RigidBodyOb_reset` (scene world cache) and shape updates.
    pub fn reset_world(world: Option<&mut RigidBodyWorld>) {
        if let Some(world) = world {
            world.reset();
        }
    }
    pub fn shape_update(&mut self, world: Option<&mut RigidBodyWorld>) {
        Self::reset_world(world);
        self.events.push("DEG_relations_tag_update".to_string());
        self.events.push("WM_main_add_notifier(NC_OBJECT|ND_DRAW)".to_string());
    }
    /// `rna_RigidBodyOb_shape_reset`: reshape only when a shape exists.
    pub fn shape_reset(&mut self, world: Option<&mut RigidBodyWorld>) {
        Self::reset_world(world);
        if self.has_physics_shape {
            self.flag |= RBO_FLAG_NEEDS_RESHAPE;
        }
    }
    pub fn mesh_source_update(&mut self, world: Option<&mut RigidBodyWorld>) {
        self.shape_update(world);
    }

    /// Type/shape setters mark the object for revalidation.
    pub fn set_type(&mut self, value: i32) {
        self.object_type = value;
        self.flag |= RBO_FLAG_NEEDS_VALIDATE;
    }
    pub fn set_shape(&mut self, value: i32) {
        self.shape = value;
        self.flag |= RBO_FLAG_NEEDS_VALIDATE;
    }

    /// `rna_RigidBodyOb_disabled_set`: the RNA property is the inverse
    /// of the DNA flag; active bodies also update Bullet mass/kinematic.
    pub fn set_disabled(&mut self, value: bool) {
        set_flag(&mut self.flag, !value, RBO_FLAG_DISABLED);
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_mass({})", self.effective_mass()));
            self.events.push(format!("RB_body_set_kinematic_state({})", !value));
            self.flag |= RBO_FLAG_NEEDS_VALIDATE;
        }
    }
    pub fn disabled(&self) -> bool {
        self.flag & RBO_FLAG_DISABLED == 0
    }

    pub fn set_mass(&mut self, value: f32) {
        self.mass = value;
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_mass({})", self.effective_mass()));
        }
    }
    pub fn set_friction(&mut self, value: f32) {
        self.friction = value;
        if self.has_physics_object {
            self.events.push(format!("RB_body_set_friction({value})"));
        }
    }
    pub fn set_restitution(&mut self, value: f32) {
        self.restitution = value;
        if self.has_physics_object {
            self.events.push(format!("RB_body_set_restitution({value})"));
        }
    }
    pub fn set_collision_margin(&mut self, value: f32) {
        self.margin = value;
        if self.has_physics_shape {
            let effective = if self.flag & RBO_FLAG_USE_MARGIN != 0 { value } else { 0.04 };
            self.events.push(format!("RB_shape_set_margin({effective})"));
        }
    }

    /// `rna_RigidBodyOb_collision_collections_set`: 20 layer booleans
    /// packed into the collision group bitmask.
    pub fn set_collision_collections(&mut self, values: &[bool; 20]) {
        for (i, value) in values.iter().enumerate() {
            if *value {
                self.col_groups |= 1 << i;
            } else {
                self.col_groups &= !(1 << i);
            }
        }
        self.flag |= RBO_FLAG_NEEDS_VALIDATE;
    }
    pub fn collision_collections(&self) -> [bool; 20] {
        let mut out = [false; 20];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.col_groups & (1 << i) != 0;
        }
        out
    }

    pub fn set_kinematic(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBO_FLAG_KINEMATIC);
        if self.has_physics_object {
            self.events.push(format!("RB_body_set_mass({})", self.effective_mass()));
            self.events.push(format!("RB_body_set_kinematic_state({value})"));
            self.flag |= RBO_FLAG_NEEDS_VALIDATE;
        }
    }
    pub fn set_activation_state(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBO_FLAG_USE_DEACTIVATION);
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_activation_state({value})"));
        }
    }
    pub fn set_linear_sleep_thresh(&mut self, value: f32) {
        self.lin_sleep_thresh = value;
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_linear_sleep_thresh({value})"));
        }
    }
    pub fn set_angular_sleep_thresh(&mut self, value: f32) {
        self.ang_sleep_thresh = value;
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_angular_sleep_thresh({value})"));
        }
    }
    pub fn set_linear_damping(&mut self, value: f32) {
        self.lin_damping = value;
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_linear_damping({value})"));
        }
    }
    pub fn set_angular_damping(&mut self, value: f32) {
        self.ang_damping = value;
        if self.has_physics_object && self.object_type == RBO_TYPE_ACTIVE {
            self.events.push(format!("RB_body_set_angular_damping({value})"));
        }
    }
}

/// Stand-in for DNA `RigidBodyCon`.
#[derive(Debug, Clone, PartialEq)]
pub struct RigidBodyConstraint {
    pub constraint_type: i32,
    pub spring_type: i32,
    pub flag: i32,
    pub breaking_threshold: f32,
    pub num_solver_iterations: i32,
    pub spring_stiffness: [f32; 6],
    pub spring_damping: [f32; 6],
    pub motor_lin_max_impulse: f32,
    pub motor_ang_max_impulse: f32,
    pub motor_lin_target_velocity: f32,
    pub motor_ang_target_velocity: f32,
    pub has_physics_constraint: bool,
    pub events: Vec<String>,
}

impl Default for RigidBodyConstraint {
    fn default() -> Self {
        Self {
            constraint_type: RBC_TYPE_FIXED,
            spring_type: RBC_SPRING_TYPE2,
            flag: RBC_FLAG_ENABLED,
            breaking_threshold: 10.0,
            num_solver_iterations: 10,
            spring_stiffness: [10.0; 6],
            spring_damping: [0.5; 6],
            motor_lin_max_impulse: 0.0,
            motor_ang_max_impulse: 0.0,
            motor_lin_target_velocity: 0.0,
            motor_ang_target_velocity: 0.0,
            has_physics_constraint: false,
            events: Vec::new(),
        }
    }
}

const SPRING_FLAGS: [i32; 6] = [
    RBC_FLAG_USE_SPRING_X,
    RBC_FLAG_USE_SPRING_Y,
    RBC_FLAG_USE_SPRING_Z,
    RBC_FLAG_USE_SPRING_ANG_X,
    RBC_FLAG_USE_SPRING_ANG_Y,
    RBC_FLAG_USE_SPRING_ANG_Z,
];
const SPRING_AXES: [i32; 6] = [
    RB_LIMIT_LIN_X,
    RB_LIMIT_LIN_Y,
    RB_LIMIT_LIN_Z,
    RB_LIMIT_ANG_X,
    RB_LIMIT_ANG_Y,
    RB_LIMIT_ANG_Z,
];

impl RigidBodyConstraint {
    /// `rna_RigidBodyCon_path`.
    pub fn path() -> &'static str {
        "rigid_body_constraint"
    }

    pub fn set_type(&mut self, value: i32) {
        self.constraint_type = value;
        self.flag |= RBC_FLAG_NEEDS_VALIDATE;
    }
    pub fn set_spring_type(&mut self, value: i32) {
        self.spring_type = value;
        self.flag |= RBC_FLAG_NEEDS_VALIDATE;
    }
    pub fn set_enabled(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBC_FLAG_ENABLED);
        if self.has_physics_constraint {
            self.events.push(format!("RB_constraint_set_enabled({value})"));
        }
    }
    pub fn set_disable_collisions(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBC_FLAG_DISABLE_COLLISIONS);
        self.flag |= RBC_FLAG_NEEDS_VALIDATE;
    }

    /// `rna_RigidBodyCon_use_breaking_set`: disabling breaking pushes
    /// an infinite threshold to Bullet.
    pub fn set_use_breaking(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBC_FLAG_USE_BREAKING);
        if self.has_physics_constraint {
            let threshold = if value { self.breaking_threshold } else { f32::MAX };
            self.events.push(format!("RB_constraint_set_breaking_threshold({threshold})"));
        }
    }
    pub fn set_breaking_threshold(&mut self, value: f32) {
        self.breaking_threshold = value;
        if self.has_physics_constraint && self.flag & RBC_FLAG_USE_BREAKING != 0 {
            self.events.push(format!("RB_constraint_set_breaking_threshold({value})"));
        }
    }

    /// Solver iteration override: disabling restores the default (-1).
    pub fn set_override_solver_iterations(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS);
        if self.has_physics_constraint {
            let iterations = if value { self.num_solver_iterations } else { -1 };
            self.events.push(format!("RB_constraint_set_solver_iterations({iterations})"));
        }
    }
    pub fn set_num_solver_iterations(&mut self, value: i32) {
        self.num_solver_iterations = value;
        if self.has_physics_constraint && self.flag & RBC_FLAG_OVERRIDE_SOLVER_ITERATIONS != 0 {
            self.events.push(format!("RB_constraint_set_solver_iterations({value})"));
        }
    }

    fn spring_event(&mut self, kind: &str, axis_index: usize, value: f32) {
        if self.has_physics_constraint
            && self.constraint_type == RBC_TYPE_6DOF_SPRING
            && self.flag & SPRING_FLAGS[axis_index] != 0
        {
            let suffix = if self.spring_type == RBC_SPRING_TYPE1 { "" } else { "2" };
            self.events.push(format!(
                "RB_constraint_set_{kind}_6dof_spring{suffix}({}, {value})",
                SPRING_AXES[axis_index]
            ));
        }
    }

    /// Spring stiffness setters, axis order x/y/z/ang-x/ang-y/ang-z.
    pub fn set_spring_stiffness(&mut self, axis_index: usize, value: f32) {
        self.spring_stiffness[axis_index] = value;
        self.spring_event("stiffness", axis_index, value);
    }
    pub fn set_spring_damping(&mut self, axis_index: usize, value: f32) {
        self.spring_damping[axis_index] = value;
        self.spring_event("damping", axis_index, value);
    }

    fn motor_impulse_event(&mut self) {
        if self.has_physics_constraint && self.constraint_type == RBC_TYPE_MOTOR {
            self.events.push(format!(
                "RB_constraint_set_max_impulse_motor({}, {})",
                self.motor_lin_max_impulse, self.motor_ang_max_impulse
            ));
        }
    }
    fn motor_velocity_event(&mut self) {
        if self.has_physics_constraint && self.constraint_type == RBC_TYPE_MOTOR {
            self.events.push(format!(
                "RB_constraint_set_target_velocity_motor({}, {})",
                self.motor_lin_target_velocity, self.motor_ang_target_velocity
            ));
        }
    }
    fn motor_enable_event(&mut self) {
        if self.has_physics_constraint {
            self.events.push(format!(
                "RB_constraint_set_enable_motor({}, {})",
                self.flag & RBC_FLAG_USE_MOTOR_LIN != 0,
                self.flag & RBC_FLAG_USE_MOTOR_ANG != 0
            ));
        }
    }

    pub fn set_motor_lin_max_impulse(&mut self, value: f32) {
        self.motor_lin_max_impulse = value;
        self.motor_impulse_event();
    }
    pub fn set_motor_ang_max_impulse(&mut self, value: f32) {
        self.motor_ang_max_impulse = value;
        self.motor_impulse_event();
    }
    pub fn set_motor_lin_target_velocity(&mut self, value: f32) {
        self.motor_lin_target_velocity = value;
        self.motor_velocity_event();
    }
    pub fn set_motor_ang_target_velocity(&mut self, value: f32) {
        self.motor_ang_target_velocity = value;
        self.motor_velocity_event();
    }
    pub fn set_use_motor_lin(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBC_FLAG_USE_MOTOR_LIN);
        self.motor_enable_event();
    }
    pub fn set_use_motor_ang(&mut self, value: bool) {
        set_flag(&mut self.flag, value, RBC_FLAG_USE_MOTOR_ANG);
        self.motor_enable_event();
    }
}

/// An axis-aligned obstacle for the local sweep-test model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepObstacle {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Result of `convex_sweep_test`, mirroring its output parameters.
/// `hit` is the obstacle index, -1 for no hit / uninitialized world,
/// and -2 for a non-convex shape, as upstream.
#[derive(Debug, Clone, PartialEq)]
pub struct SweepResult {
    pub location: [f32; 3],
    pub hitpoint: [f32; 3],
    pub normal: [f32; 3],
    pub hit: i32,
    pub report: Option<String>,
}

/// `rna_RigidBodyWorld_convex_sweep_test` over local AABB obstacles:
/// the swept shape is approximated by its bounding sphere radius, so
/// obstacles grow by that radius before the ray test.
pub fn convex_sweep_test(
    world_initialized: bool,
    object: &RigidBodyObject,
    shape_radius: f32,
    obstacles: &[SweepObstacle],
    ray_start: [f32; 3],
    ray_end: [f32; 3],
) -> SweepResult {
    let mut result = SweepResult {
        location: ray_end,
        hitpoint: ray_end,
        normal: [0.0; 3],
        hit: -1,
        report: None,
    };
    if !world_initialized || !object.has_physics_object {
        result.report = Some(
            "Rigidbody world was not properly initialized, need to step the simulation first"
                .to_string(),
        );
        return result;
    }
    if object.shape == RB_SHAPE_TRIMESH {
        result.hit = -2;
        result.report = Some(
            "A non convex collision shape was passed to the function, use only convex collision shapes"
                .to_string(),
        );
        return result;
    }
    let dir = [
        ray_end[0] - ray_start[0],
        ray_end[1] - ray_start[1],
        ray_end[2] - ray_start[2],
    ];
    let mut best_t = f32::INFINITY;
    for (index, obstacle) in obstacles.iter().enumerate() {
        let mut t_min = 0.0f32;
        let mut t_max = 1.0f32;
        let mut hit_axis = 0usize;
        let mut hit_sign = 0.0f32;
        let mut ok = true;
        for axis in 0..3 {
            let lo = obstacle.min[axis] - shape_radius;
            let hi = obstacle.max[axis] + shape_radius;
            if dir[axis].abs() < 1e-9 {
                if ray_start[axis] < lo || ray_start[axis] > hi {
                    ok = false;
                    break;
                }
            } else {
                let inv = 1.0 / dir[axis];
                let mut t1 = (lo - ray_start[axis]) * inv;
                let mut t2 = (hi - ray_start[axis]) * inv;
                let mut sign = -1.0;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                    sign = 1.0;
                }
                if t1 > t_min {
                    t_min = t1;
                    hit_axis = axis;
                    hit_sign = sign;
                }
                t_max = t_max.min(t2);
                if t_min > t_max {
                    ok = false;
                    break;
                }
            }
        }
        if ok && t_min < best_t {
            best_t = t_min;
            result.hit = index as i32;
            result.location = [
                ray_start[0] + dir[0] * t_min,
                ray_start[1] + dir[1] * t_min,
                ray_start[2] + dir[2] * t_min,
            ];
            result.hitpoint = result.location;
            result.normal = [0.0; 3];
            result.normal[hit_axis] = hit_sign;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_and_enums() {
        let names: Vec<&str> = STRUCTS.iter().map(|s| s.name).collect();
        assert_eq!(names, ["RigidBodyWorld", "RigidBodyObject", "RigidBodyConstraint"]);
        assert_eq!(struct_def("RigidBodyWorld").unwrap().path_func, "rna_RigidBodyWorld_path");
        assert_eq!(
            enum_item(RNA_ENUM_RIGIDBODY_OBJECT_SHAPE_ITEMS_DATA, "CONVEX_HULL").unwrap().value,
            Some(RB_SHAPE_CONVEXH)
        );
        assert_eq!(
            enum_item(RNA_ENUM_RIGIDBODY_CONSTRAINT_TYPE_ITEMS_DATA, "GENERIC_SPRING").unwrap().value,
            Some(RBC_TYPE_6DOF_SPRING)
        );
        assert_eq!(enum_item(RIGIDBODY_MESH_SOURCE_ITEMS, "FINAL").unwrap().value, Some(2));
        let mass = property_def("RigidBodyObject", "mass").unwrap();
        assert_eq!(mass.funcs, ["", "rna_RigidBodyOb_mass_set"]);
    }

    #[test]
    fn world_setters() {
        let mut world = RigidBodyWorld::default();
        world.set_num_solver_iterations(20);
        assert!(world.events.is_empty());
        world.has_physics_world = true;
        world.set_num_solver_iterations(30);
        world.set_split_impulse(true);
        assert!(world.split_impulse());
        assert_eq!(world.events.len(), 2);
        world.objects_collection_update();
        assert!(world.events.iter().any(|e| e.contains("cache_reset")));
    }

    #[test]
    fn object_setters_and_collections() {
        let mut object = RigidBodyObject { has_physics_object: true, has_physics_shape: true, ..Default::default() };
        object.set_type(RBO_TYPE_PASSIVE);
        assert!(object.flag & RBO_FLAG_NEEDS_VALIDATE != 0);
        object.set_mass(5.0);
        // Passive bodies do not push mass to Bullet.
        assert!(object.events.is_empty());
        object.set_type(RBO_TYPE_ACTIVE);
        object.set_mass(5.0);
        assert_eq!(object.events, ["RB_body_set_mass(5)"]);
        object.set_disabled(false);
        assert!(object.flag & RBO_FLAG_DISABLED != 0);
        assert!(!object.disabled());
        let mut layers = [false; 20];
        layers[0] = true;
        layers[19] = true;
        object.set_collision_collections(&layers);
        assert_eq!(object.col_groups, 1 | (1 << 19));
        assert_eq!(object.collision_collections(), layers);
        object.shape_reset(None);
        assert!(object.flag & RBO_FLAG_NEEDS_RESHAPE != 0);
    }

    #[test]
    fn constraint_setters() {
        let mut con = RigidBodyConstraint {
            constraint_type: RBC_TYPE_6DOF_SPRING,
            flag: RBC_FLAG_ENABLED | RBC_FLAG_USE_SPRING_X,
            has_physics_constraint: true,
            ..Default::default()
        };
        con.set_spring_stiffness(0, 42.0);
        con.set_spring_stiffness(1, 42.0); // spring Y not enabled: no event
        assert_eq!(con.events.len(), 1);
        assert!(con.events[0].contains("stiffness_6dof_spring2(0, 42)"));
        con.set_use_breaking(true);
        con.set_breaking_threshold(3.0);
        con.set_use_breaking(false);
        assert!(con.events.iter().any(|e| e.contains("breaking_threshold(3)")));
        assert!(con.events.iter().any(|e| e.contains(&f32::MAX.to_string())));
        con.set_override_solver_iterations(true);
        con.set_num_solver_iterations(7);
        con.set_override_solver_iterations(false);
        assert!(con.events.iter().any(|e| e == "RB_constraint_set_solver_iterations(-1)"));
        con.set_type(RBC_TYPE_MOTOR);
        con.set_motor_lin_max_impulse(1.0);
        con.set_use_motor_lin(true);
        assert!(con.events.iter().any(|e| e.contains("max_impulse_motor(1, 0)")));
        assert!(con.events.iter().any(|e| e.contains("enable_motor(true, false)")));
    }

    #[test]
    fn sweep_test_cases() {
        let object = RigidBodyObject { has_physics_object: true, ..Default::default() };
        let obstacles = [SweepObstacle { min: [2.0, -1.0, -1.0], max: [3.0, 1.0, 1.0] }];
        let hit = convex_sweep_test(true, &object, 0.5, &obstacles, [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
        assert_eq!(hit.hit, 0);
        assert!((hit.location[0] - 1.5).abs() < 1e-6);
        assert_eq!(hit.normal, [-1.0, 0.0, 0.0]);
        let miss = convex_sweep_test(true, &object, 0.5, &obstacles, [0.0, 5.0, 0.0], [10.0, 5.0, 0.0]);
        assert_eq!(miss.hit, -1);
        let uninit = convex_sweep_test(false, &object, 0.5, &obstacles, [0.0; 3], [1.0, 0.0, 0.0]);
        assert_eq!(uninit.hit, -1);
        assert!(uninit.report.is_some());
        let trimesh = RigidBodyObject { shape: RB_SHAPE_TRIMESH, ..object };
        let non_convex = convex_sweep_test(true, &trimesh, 0.5, &obstacles, [0.0; 3], [1.0, 0.0, 0.0]);
        assert_eq!(non_convex.hit, -2);
    }
}
