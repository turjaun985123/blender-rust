//! Rust port of `source/blender/nodes/intern/geometry_nodes_physics_bundles.cc`
//! (upstream 7d892b4e). Flat bundle type declarations for physics bundles:
//! socket name/type/default/min/subtype/structure per bundle, in order.

pub const ORIGINAL_PATH: &str =
    "source/blender/nodes/intern/geometry_nodes_physics_bundles.cc";
pub const ORIGINAL_LINES: u32 = 217;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SocketKind {
    String,
    Geometry,
    Float,
    Bool,
    Vector,
    Rotation,
    Closure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subtype {
    None,
    Distance,
    Angle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StructureType {
    Single,
    Field,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefaultValue {
    None,
    Float(f32),
    Bool(bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BundleSocketDecl {
    pub name: &'static str,
    pub kind: SocketKind,
    pub default: DefaultValue,
    pub min: Option<f32>,
    pub subtype: Subtype,
    pub structure: StructureType,
}

const fn decl(name: &'static str, kind: SocketKind) -> BundleSocketDecl {
    BundleSocketDecl {
        name,
        kind,
        default: DefaultValue::None,
        min: None,
        subtype: Subtype::None,
        structure: StructureType::Single,
    }
}
const fn float_min(name: &'static str, min: f32) -> BundleSocketDecl {
    BundleSocketDecl { min: Some(min), ..decl(name, SocketKind::Float) }
}
const fn field(d: BundleSocketDecl) -> BundleSocketDecl {
    BundleSocketDecl { structure: StructureType::Field, ..d }
}
const fn error_threshold(default: f32, subtype: Subtype) -> BundleSocketDecl {
    BundleSocketDecl {
        default: DefaultValue::Float(default),
        min: Some(1e-5),
        subtype,
        ..decl("error_threshold", SocketKind::Float)
    }
}
const fn compliance(default: Option<f32>, is_field: bool) -> BundleSocketDecl {
    let d = BundleSocketDecl {
        default: match default {
            Some(v) => DefaultValue::Float(v),
            None => DefaultValue::None,
        },
        min: Some(0.0),
        ..decl("compliance", SocketKind::Float)
    };
    if is_field { field(d) } else { d }
}

/// Every bundle except CustomWorldEffector starts with the string "filter".
pub const FILTER: BundleSocketDecl = decl("filter", SocketKind::String);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BundleTypeDecl {
    pub name: &'static str,
    pub sockets: &'static [BundleSocketDecl],
}

pub const MESH_COLLIDER: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Collider.Mesh",
    sockets: &[
        FILTER,
        decl("geometry", SocketKind::Geometry),
        BundleSocketDecl { subtype: Subtype::Distance, ..float_min("margin", 0.0) },
        float_min("friction", 0.0),
        compliance(None, false),
        BundleSocketDecl { default: DefaultValue::Bool(false), ..decl("deforming", SocketKind::Bool) },
        BundleSocketDecl { default: DefaultValue::Bool(false), ..decl("use_edge_contacts", SocketKind::Bool) },
        BundleSocketDecl { default: DefaultValue::Bool(false), ..decl("is_boundary", SocketKind::Bool) },
        error_threshold(1e-3, Subtype::Distance),
    ],
};

pub const DAMPING: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Damping",
    sockets: &[FILTER, float_min("linear_damping", 0.0), float_min("angular_damping", 0.0)],
};

pub const PIN_POSITION: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Constraint.PinPosition",
    sockets: &[
        FILTER,
        field(BundleSocketDecl {
            default: DefaultValue::Bool(true),
            ..decl("selection", SocketKind::Bool)
        }),
        field(decl("position", SocketKind::Vector)),
        compliance(None, true),
        error_threshold(1e-3, Subtype::Distance),
        decl("lambda_attribute", SocketKind::String),
    ],
};

pub const PIN_ROTATION: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Constraint.PinRotation",
    sockets: &[
        FILTER,
        field(BundleSocketDecl {
            default: DefaultValue::Bool(true),
            ..decl("selection", SocketKind::Bool)
        }),
        field(decl("rotation", SocketKind::Rotation)),
        compliance(None, true),
        error_threshold(1e-2, Subtype::Angle),
    ],
};

pub const COLLISION_CONTACTS: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.CollisionContacts",
    sockets: &[FILTER],
};

pub const ROD_STRETCH_SHEAR: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Constraint.RodStretchShear",
    sockets: &[
        FILTER,
        field(float_min("rest_length", 0.0)),
        compliance(Some(1e-4), false),
        error_threshold(1e-3, Subtype::Distance),
        decl("lambda_position_attribute", SocketKind::String),
        decl("lambda_rotation_attribute", SocketKind::String),
    ],
};

pub const ROD_BEND_TWIST: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Constraint.RodBendTwist",
    sockets: &[
        FILTER,
        field(decl("rest_bend_rotation", SocketKind::Rotation)),
        compliance(Some(1e-4), false),
        error_threshold(1e-2, Subtype::Angle),
    ],
};

pub const EDGE_LENGTH_CONSTRAINT: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Constraint.EdgeLength",
    sockets: &[
        FILTER,
        field(float_min("rest_length", 0.0)),
        compliance(Some(1e-4), false),
        error_threshold(1e-3, Subtype::Distance),
    ],
};

pub const CROSS_EDGE_LENGTH_CONSTRAINT: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Constraint.CrossEdgeLength",
    sockets: &[
        FILTER,
        field(decl("rest_position", SocketKind::Vector)),
        compliance(Some(1e-4), false),
        error_threshold(1e-3, Subtype::Distance),
    ],
};

pub const FORCE: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.Force",
    sockets: &[FILTER, decl("closure", SocketKind::Closure)],
};

pub const CUSTOM_GEOMETRY_EFFECTOR: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.CustomEffector.Geometry",
    sockets: &[FILTER, decl("stage", SocketKind::String), decl("closure", SocketKind::Closure)],
};

/// Note: no "filter" socket here, unlike all other bundles.
pub const CUSTOM_WORLD_EFFECTOR: BundleTypeDecl = BundleTypeDecl {
    name: "Blender.CustomEffector.World",
    sockets: &[decl("stage", SocketKind::String), decl("closure", SocketKind::Closure)],
};

pub const ALL_BUNDLES: &[BundleTypeDecl] = &[
    MESH_COLLIDER,
    DAMPING,
    PIN_POSITION,
    PIN_ROTATION,
    COLLISION_CONTACTS,
    ROD_STRETCH_SHEAR,
    ROD_BEND_TWIST,
    EDGE_LENGTH_CONSTRAINT,
    CROSS_EDGE_LENGTH_CONSTRAINT,
    FORCE,
    CUSTOM_GEOMETRY_EFFECTOR,
    CUSTOM_WORLD_EFFECTOR,
];

/// Registry stand-in: bundle types are registered on first construction upstream.
pub fn get_bundle_type(name: &str) -> Option<&'static BundleTypeDecl> {
    ALL_BUNDLES.iter().find(|b| b.name == name)
}

pub fn socket<'a>(bundle: &'a BundleTypeDecl, name: &str) -> Option<&'a BundleSocketDecl> {
    bundle.sockets.iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn twelve_bundles_filter_first_except_world() {
        assert_eq!(ALL_BUNDLES.len(), 12);
        for b in ALL_BUNDLES {
            if b.name == "Blender.CustomEffector.World" {
                assert_eq!(b.sockets[0].name, "stage");
            } else {
                assert_eq!(b.sockets[0].name, "filter", "{}", b.name);
            }
        }
    }
    #[test]
    fn constants_verified() {
        let et = socket(&MESH_COLLIDER, "error_threshold").unwrap();
        assert_eq!(et.default, DefaultValue::Float(1e-3));
        assert_eq!(et.min, Some(1e-5));
        assert_eq!(et.subtype, Subtype::Distance);
        let et = socket(&PIN_ROTATION, "error_threshold").unwrap();
        assert_eq!(et.default, DefaultValue::Float(1e-2));
        assert_eq!(et.subtype, Subtype::Angle);
        assert_eq!(
            socket(&ROD_STRETCH_SHEAR, "compliance").unwrap().default,
            DefaultValue::Float(1e-4)
        );
        assert_eq!(socket(&PIN_POSITION, "selection").unwrap().structure, StructureType::Field);
        assert_eq!(COLLISION_CONTACTS.sockets.len(), 1);
        assert!(get_bundle_type("Blender.Force").is_some());
        assert!(get_bundle_type("Nope").is_none());
    }
}
